//! Numeric and categorical scales, tick selection and tree time axes.

use super::*;

pub(super) fn axis_title(keys: &mut Keys) -> Result<Option<String>, Diag> {
    let Some(key) = keys.take("title") else {
        return Ok(None);
    };
    let Some(Value::Str(title)) = &key.value else {
        return Err(err(&key, "Expected text for `title`"));
    };
    if title.trim().is_empty() || title.chars().any(char::is_control) {
        return Err(err(&key, "Expected a nonempty, single-line axis title"));
    }
    Ok(Some(title.to_owned()))
}

impl Axis {
    pub(super) fn transform(&self, v: f64) -> f64 {
        if self.logarithmic { v.log10() } else { v }
    }

    // The full scale was validated before choosing the visible part.
    fn window(&mut self, key: &Key, data: [f64; 2]) -> Result<[f64; 2], Diag> {
        let invalid = || {
            err(
                key,
                "Expected an increasing finite pair for `window` in axis units",
            )
        };
        let Some(Value::Array(values)) = &key.value else {
            return Err(invalid());
        };
        let [a, b] = values.as_slice() else {
            return Err(invalid());
        };
        let raw = [
            a.as_f64().ok_or_else(invalid)?,
            b.as_f64().ok_or_else(invalid)?,
        ];
        let [min, max] = raw.map(|v| self.transform(v));
        if !(max - min).is_finite()
            || min >= max
            || (self.logarithmic && (min < -323. || max > 308.))
        {
            return Err(invalid());
        }
        self.min = min;
        self.max = max;
        self.windowed = true;
        if data.iter().any(|&v| !self.position(v).is_finite()) {
            return Err(err(
                key,
                "Projection outside `window` exceeds the finite drawing range",
            ));
        }
        Ok(raw)
    }

    pub(super) fn contains(&self, v: f64) -> bool {
        (self.min..=self.max).contains(&self.transform(v))
    }

    // User ticks are in data units, including on logarithmic axes.
    fn explicit_ticks(&mut self, key: &Key, items: &[Input]) -> Result<(), Diag> {
        if items.is_empty() || items.len() > GRID_MAX as usize {
            return Err(err(key, format!("Expected 1 to {GRID_MAX} tick positions")));
        }
        for (i, item) in items.iter().enumerate() {
            let invalid = || {
                err(
                    key,
                    format!(
                        "Expected an increasing in-range tick or [value, label] at tick {}",
                        i + 1
                    ),
                )
            };
            let (value, label) = if let Input::List(pair) = item {
                let [value, Input::Text(label)] = pair.as_slice() else {
                    return Err(invalid());
                };
                if label.trim().is_empty() || label.chars().any(char::is_control) {
                    return Err(invalid());
                }
                (value, Some(label.to_string()))
            } else {
                (item, None)
            };
            let value = value.as_f64().ok_or_else(invalid)?;
            if !self.contains(value) {
                return Err(invalid());
            }
            let at = self.map(value);
            if self.ticks.last().is_some_and(|(prev, _)| at <= *prev) {
                return Err(err(
                    key,
                    format!("Projected tick positions must increase at tick {}", i + 1),
                ));
            }
            self.ticks
                .push((at, Some(label.unwrap_or_else(|| value.to_string()))));
        }
        Ok(())
    }

    pub(super) fn map(&self, v: f64) -> f32 {
        self.position(self.transform(v))
    }

    fn position(&self, v: f64) -> f32 {
        crate::chart::fraction(v, [self.min, self.max]) as f32 * self.length
    }
}

impl Categories {
    pub(super) fn label(v: &Input) -> Option<String> {
        match v {
            Input::Text(s) if !s.trim().is_empty() => Some(s.to_string()),
            Input::Int(n) => Some(n.to_string()),
            Input::Float(n) if n.is_finite() => Some(n.to_string()),
            _ => None,
        }
    }

    pub(super) fn set_order(&mut self, key: &Key) -> Result<(), Diag> {
        let Some(Value::Array(order)) = &key.value else {
            return Err(err(
                key,
                "Expected a boolean or category list for `categorical`",
            ));
        };
        if order.is_empty() {
            return Err(err(key, "Expected a nonempty category list"));
        }
        for (i, value) in order.iter().enumerate() {
            let label = Self::label(value).ok_or_else(|| {
                err(key, format!("Invalid category at item {}", i + 1))
            })?;
            if self.labels.insert(label, i).is_some() {
                return Err(err(key, format!("Duplicate category at item {}", i + 1)));
            }
        }
        self.fixed = true;
        Ok(())
    }

    pub(super) fn index(&mut self, v: &Input) -> Option<f64> {
        let label = Self::label(v)?;
        if self.fixed {
            return self.labels.get(&label).map(|i| *i as f64);
        }
        let next = self.labels.len();
        Some(*self.labels.entry(label).or_insert(next) as f64)
    }

    pub(super) fn axis(self, length: f32) -> Axis {
        let mut axis = Axis {
            explicit_at: None,
            windowed: false,
            title: self.title,
            inner: self.inner,
            min: -0.5,
            max: self.labels.len() as f64 - 0.5,
            logarithmic: false,
            length,
            grid: self.grid,
            ticks: Vec::with_capacity(self.labels.len()),
        };
        // Axis labels are measured in increasing physical coordinate order.
        for (text, i) in self.labels {
            let offset = axis.map(i as f64);
            let at = if self.on_y { length - offset } else { offset };
            axis.ticks.push((at, Some(text)));
        }
        axis.ticks.sort_by(|a, b| a.0.total_cmp(&b.0));
        axis
    }
}

impl Compiler<'_> {
    pub(in crate::compile) fn time_axis(
        &mut self,
        nodes: &[crate::tree::Placed],
        options: &crate::tree::Options,
        place: Xf,
        font: &Font,
        line: u32,
    ) {
        let duration = nodes.iter().map(|n| n.cum).fold(0.0, f64::max);
        let size = if options.label > 0. {
            options.label.min(12.)
        } else {
            11.
        };
        if duration <= 0. || options.depth <= 0. {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "A chronogram requires positive duration and depth".into(),
            });
            return;
        }
        let key = Key {
            name: "x_axis".into(),
            line,
            col: 1,
            value: Some(Value::Keys(vec![])),
        };
        let axis =
            match self.chart_axis(&key, Some([0., duration]), options.depth, false) {
                Ok(axis) => axis,
                Err(err) => {
                    self.diags.push(err);
                    return;
                }
            };
        let y = nodes.iter().map(|n| n.y).fold(0., f32::min) - size * 1.6;
        let frame = Xf::group(P::new(0., y), 0., 1.).then(place);
        let mut plot = Plot {
            compiler: self,
            frame,
            size,
            color: options.label_color,
            face: Face::Ui,
            width: 1.,
            grid: default_grid(),
            font,
        };
        plot.axis(&axis, 0., true, false, 0.);
    }

    pub(super) fn chart_axis(
        &mut self,
        key: &Key,
        data: Option<[f64; 2]>,
        length: f32,
        bars: bool,
    ) -> Result<Axis, Diag> {
        let mut keys = Keys::new(block(key)?);
        let title = axis_title(&mut keys)?;
        let inner = keys.flag("inner", &mut self.diags);
        let logarithmic = keys.flag("logarithmic", &mut self.diags);
        let min = number(&mut keys, "min")?;
        let max = number(&mut keys, "max")?;
        let [lo, hi] = match (data, min, max) {
            (Some(range), _, _) => range,
            (None, Some(a), Some(b)) => [a, b],
            _ => {
                return Err(err(
                    key,
                    format!("`axes_only` requires `min` and `max` on `{}`", key.name),
                ));
            }
        };
        let pad = if lo == hi {
            (lo.abs() * 0.1).max(1.)
        } else {
            0.
        };
        if bars
            && (logarithmic
                || min.is_some_and(|v| v > 0.)
                || max.is_some_and(|v| v < 0.))
        {
            return Err(err(
                key,
                format!("Bars require a linear `{}` that includes zero", key.name),
            ));
        }
        // TikZ logarithmic axes put 1 at zero and 10 at one.
        let specified = [min, max];
        let (lo, hi, min, max) = if logarithmic {
            if lo <= 0. || min.is_some_and(|n| n <= 0.) || max.is_some_and(|n| n <= 0.) {
                return Err(err(
                    key,
                    "Logarithmic axes require positive limits, samples and error endpoints",
                ));
            }
            let (a, b) = (lo.log10(), hi.log10());
            let margin = if a == b { 1. } else { 0. };
            (
                a,
                b,
                min.map_or(a.floor() - margin, f64::log10),
                max.map_or(b.ceil() + margin, f64::log10),
            )
        } else {
            (lo, hi, min.unwrap_or(lo - pad), max.unwrap_or(hi + pad))
        };
        if min > lo || max < hi || min >= max || !(max - min).is_finite() {
            return Err(err(
                key,
                "Axis limits must increase and include all data and error bars",
            ));
        }
        if logarithmic && (min < -323. || max > 308.) {
            return Err(err(
                key,
                "Logarithmic axis limits must fit powers from 1e-323 to 1e308",
            ));
        }
        let grid = keys.flag("grid", &mut self.diags);
        let t = keys.take("ticks");
        let window = keys.take("window");
        self.report_leftovers(&keys);
        let mut axis = Axis {
            explicit_at: None,
            windowed: false,
            inner,
            title,
            logarithmic,
            min,
            max,
            length,
            grid,
            ticks: vec![],
        };
        let visible = window.map(|key| axis.window(&key, [lo, hi])).transpose()?;
        let (min, max) = (axis.min, axis.max);
        if let Some(key) = &t
            && let Some(Value::Array(items)) = &key.value
        {
            axis.explicit_ticks(key, items)?;
            axis.explicit_at = Some((key.line, key.col));
            return Ok(axis);
        }
        let mut ticks =
            Keys::new(t.as_ref().map(block).transpose()?.unwrap_or_default());
        let at = t.as_ref().unwrap_or(key);
        let about = number(&mut ticks, "about")?;
        let step = number(&mut ticks, "step")?;
        if step.is_some() && about.is_some() {
            return Err(err(at, "Choose either `step` or `about`"));
        }
        let about = about.unwrap_or(5.);
        let minor = number(&mut ticks, "minor")?.unwrap_or(0.);
        let decimals = number(&mut ticks, "decimals")?;
        if !(1.0..=GRID_MAX as f64).contains(&about)
            || about.fract() != 0.
            || !(0.0..GRID_MAX as f64).contains(&minor)
            || minor.fract() != 0.
            || decimals.is_some_and(|v| !(0.0..=15.).contains(&v) || v.fract() != 0.)
        {
            return Err(err(
                at,
                "Expected positive integer about, nonnegative integer minor and 0 to 15 decimals",
            ));
        }
        let automatic = step.is_none();
        let mut step = step.unwrap_or_else(|| {
            let step = nice((max - min) / about);
            if logarithmic { step.max(1.) } else { step }
        });
        if logarithmic && step.fract() != 0. {
            return Err(err(at, "Logarithmic tick steps must be whole decades"));
        }
        // With fewer than two major ticks, choose values in the original units
        // and still project each value (including minor ticks) logarithmically.
        let sparse = |s: f64| (max / s + 1e-9).floor() <= (min / s - 1e-9).ceil();
        if logarithmic && automatic {
            // Prefer a smaller whole-decade interval when the range permits.
            while step > 1. && sparse(step) {
                step = nice(step * 0.4).max(1.);
            }
        }
        let raw_log = logarithmic && automatic && sparse(step);
        let (min, max, step) = if raw_log {
            let [a, b] = visible.unwrap_or_else(|| {
                [
                    specified[0].unwrap_or_else(|| 10f64.powf(min)),
                    specified[1].unwrap_or_else(|| 10f64.powf(max)),
                ]
            });
            let spacing = |n: f64| nice((b - a) / n).max(f64::from_bits(1));
            let mut interval = spacing(about);
            if (b / interval + 1e-9).floor() <= (a / interval - 1e-9).ceil() {
                interval = spacing(4.);
            }
            (a, b, interval)
        } else {
            (min, max, step)
        };
        let stride = minor as i64 + 1;
        let unit = step / stride as f64;
        let first = (min / unit - 1e-9).ceil();
        let first = if raw_log { first.max(1.) } else { first };
        let last = (max / unit + 1e-9).floor();
        if unit <= 0.
            || !unit.is_finite()
            || first.abs().max(last.abs()) > 4.5e15
            || last - first >= GRID_MAX as f64
        {
            return Err(err(
                at,
                format!(
                    "Use a positive tick step with at most {GRID_MAX} ticks per axis"
                ),
            ));
        }
        let prefix = string(&mut ticks, "prefix")?.unwrap_or_default();
        let suffix = string(&mut ticks, "suffix")?.unwrap_or_default();
        let sci = match string(&mut ticks, "format")?.as_deref() {
            None => false,
            Some("sci") => true,
            _ => return Err(err(at, "Expected `format='sci'`")),
        };
        self.report_leftovers(&ticks);
        let digits = if automatic {
            (-step.log10() - 1e-10).ceil().max(0.) as usize
        } else {
            step.to_string().split_once('.').map_or(0, |(_, s)| s.len())
        };
        let indices = first as i64..=last as i64;
        let format_tick = |i: i64, decimals: Option<usize>| {
            let v = i as f64 * unit;
            let v = if logarithmic && !raw_log {
                10f64.powf(v.round())
            } else {
                v
            };
            match (sci, decimals) {
                (true, Some(d)) => format!("{v:.d$e}"),
                (true, None) => vars::printed(v, "sci"),
                (false, Some(d)) => vars::placed(v, d),
                (false, None) if logarithmic && !raw_log => v.to_string(),
                (false, None) => vars::placed(v, digits),
            }
        };
        let mut decimals = decimals.map(|n| n as usize);
        if sci && decimals.is_none() {
            // Keep the short default whenever it already separates major ticks.
            let distinct = |precision| {
                let mut previous = None;
                indices.clone().filter(|i| i % stride == 0).all(|i| {
                    let text = format_tick(i, precision);
                    let unique = previous.as_ref() != Some(&text);
                    previous = Some(text);
                    unique
                })
            };
            if !distinct(None) {
                decimals = (2..=16).find(|&d| distinct(Some(d)));
                if decimals.is_none() {
                    return Err(err(at, "Use a larger step to distinguish tick values"));
                }
            }
        }
        for i in indices {
            let v = i as f64 * unit;
            let label = (i % stride == 0).then(|| {
                let text = format_tick(i, decimals);
                format!("{prefix}{text}{suffix}")
            });
            let position = if raw_log {
                axis.map(v.clamp(min, max))
            } else {
                axis.position(v)
            };
            axis.ticks.push((position.clamp(0., length), label));
        }
        Ok(axis)
    }
}
