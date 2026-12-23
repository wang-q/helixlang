//! Data visualization in a local plot rectangle.
use crate::compile::{
    Compiler,
    emit::grid::GRID_MAX,
    layout::content::Measure,
    resolve::coords::Xf,
    style::{Ink, Keys},
};
use crate::{
    ast::{Diag, Key, Stmt, Value},
    expr::Value as Input,
    font::{Cut, Face, Font},
    geom,
    ir::{Anchor, Item, P, Paint, Rgba, Style},
    mark, palette,
    parse::Bindings,
    vars,
};

use crate::chart::nice;
fn err(k: &Key, msg: impl Into<String>) -> Diag {
    Diag {
        line: k.line,
        col: k.col,
        msg: msg.into(),
    }
}

fn block(k: &Key) -> Result<Vec<Key>, Diag> {
    if let Some(Value::Keys(v)) = &k.value {
        Ok(v.clone())
    } else {
        Err(err(k, format!("Expected a key group for `{}`", k.name)))
    }
}

fn word(k: &Key) -> Result<&str, Diag> {
    match &k.value {
        Some(Value::Ident(s) | Value::Str(s)) => Ok(s),
        _ => Err(err(
            k,
            format!("Expected a name or string for `{}`", k.name),
        )),
    }
}

fn string(keys: &mut Keys, name: &str) -> Result<Option<String>, Diag> {
    keys.take(name)
        .map(|k| word(&k).map(str::to_owned))
        .transpose()
}

fn number(keys: &mut Keys, name: &str) -> Result<Option<f64>, Diag> {
    keys.take(name)
        .map(|k| match k.value {
            Some(Value::Num(v)) if v.is_finite() => Ok(v),
            _ => Err(err(&k, format!("Expected a finite number for `{name}`"))),
        })
        .transpose()
}

struct Axis {
    logarithmic: bool,
    min: f64,
    max: f64,
    length: f32,
    grid: bool,
    ticks: Vec<(f32, Option<String>)>,
}

impl Axis {
    fn map(&self, v: f64) -> f32 {
        self.position(if self.logarithmic { v.log10() } else { v })
    }

    fn position(&self, v: f64) -> f32 {
        crate::chart::fraction(v, [self.min, self.max]) as f32 * self.length
    }
}

type Sample = (f64, f64, f64);

fn runs(points: &[Sample], gap: f64) -> impl Iterator<Item = &[Sample]> {
    // Decimal samples such as 0.8 and 0.7 can differ by just over 0.1.
    points.chunk_by(move |a, b| {
        let distance = (a.0 - b.0).abs();
        distance <= gap || distance - gap <= gap * 1e-12
    })
}

struct Series {
    bars: Option<Vec<f64>>,
    gap: f64,
    scatter: bool,
    band: Option<Rgba>,
    points: Vec<Sample>,
    style: Style,
    mark: Option<mark::Spec>,
    legend: Option<String>,
}

type Categories = std::collections::BTreeMap<String, usize>;

// A bare name always reads the original host input. An explicit array has
// already captured the lexical environment at this particular series.
fn array<'a>(k: &'a Key, inputs: &'a Bindings) -> Result<&'a [Input], Diag> {
    let values = if let Some(Value::Array(items)) = &k.value {
        items
    } else {
        let name = word(k)?;
        let Some(Input::List(items)) = inputs.get(name) else {
            let what = if k.name == "data" { "table" } else { "column" };
            return Err(err(k, format!("Expected a {what} named `{name}`")));
        };
        items
    };
    if values.is_empty() {
        return Err(err(k, "Chart data is empty"));
    }
    Ok(values)
}

fn column(
    k: &Key,
    table: Option<&[Input]>,
    inputs: &Bindings,
    mut convert: impl FnMut(&Input) -> Option<f64>,
) -> Result<Vec<f64>, Diag> {
    let (values, field) = match table {
        Some(rows) if !matches!(k.value, Some(Value::Array(_))) => {
            (rows, Some(word(k)?))
        }
        _ => (array(k, inputs)?, None),
    };
    if let Some(rows) = table
        && rows.len() != values.len()
    {
        return Err(err(
            k,
            format!(
                "Chart columns must have equal length: table has {}, `{}` has {}",
                rows.len(),
                k.name,
                values.len()
            ),
        ));
    }
    let name = field.unwrap_or(&k.name);
    let detail = if k.name == "error" {
        " (expected a finite nonnegative error)"
    } else {
        ""
    };
    let mut column = Vec::with_capacity(values.len());
    for (index, row) in values.iter().enumerate() {
        let value = match field {
            Some(name) => vars::field(row, name),
            None => Some(row),
        };
        let Some(n) = value.and_then(&mut convert) else {
            let row = index + 1;
            let msg = format!(
                "Missing or invalid value in column `{name}` at data row {row}{detail}"
            );
            return Err(err(k, msg));
        };
        column.push(n);
    }
    Ok(column)
}

fn samples(
    categories: Option<&mut Categories>,
    data: &Bindings,
    keys: &mut Keys,
    key: &Key,
) -> Result<Vec<Sample>, Diag> {
    let source = keys.take("data");
    let table = source.as_ref().map(|k| array(k, data)).transpose()?;
    let numbers = |k: &Key| {
        column(k, table, data, |v| {
            v.as_f64()
                .filter(|x| x.is_finite() && (k.name != "error" || *x >= 0.))
        })
    };
    let x = keys
        .take("x")
        .ok_or_else(|| err(key, "Missing chart column `x`"))?;
    let y = keys
        .take("y")
        .ok_or_else(|| err(key, "Missing chart column `y`"))?;
    let xs = if let Some(labels) = categories {
        column(&x, table, data, |v| {
            let label = match v {
                Input::Text(s) if !s.trim().is_empty() => s.to_string(),
                Input::Int(n) => n.to_string(),
                Input::Float(n) if n.is_finite() => n.to_string(),
                _ => return None,
            };
            let next = labels.len();
            Some(*labels.entry(label).or_insert(next) as f64)
        })?
    } else {
        numbers(&x)?
    };
    let ys = numbers(&y)?;
    if xs.len() != ys.len() {
        return Err(err(
            &y,
            format!(
                "Chart columns must have equal length: x has {}, y has {}",
                xs.len(),
                ys.len()
            ),
        ));
    }
    let errors = if let Some(k) = keys.take("error") {
        let e = numbers(&k)?;
        if e.len() != xs.len() {
            return Err(err(
                &k,
                format!(
                    "Chart columns must have equal length: x has {}, error has {}",
                    xs.len(),
                    e.len()
                ),
            ));
        }
        for (i, (&y, &delta)) in ys.iter().zip(&e).enumerate() {
            if !(y.abs() + delta).is_finite() {
                return Err(err(
                    &k,
                    format!("Non-finite error endpoint at data row {}", i + 1),
                ));
            }
        }
        e
    } else {
        vec![0.; xs.len()]
    };
    Ok(xs
        .into_iter()
        .zip(ys)
        .zip(errors)
        .map(|((x, y), e)| (x, y, e))
        .collect())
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
            name: "x-axis".into(),
            line,
            col: 1,
            value: Some(Value::Keys(vec![])),
        };
        let axis = match self.chart_axis(&key, 0., duration, options.depth) {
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
            font,
        };
        plot.axis(&axis, 0., true, false);
    }

    fn chart_axis(
        &mut self,
        key: &Key,
        lo: f64,
        hi: f64,
        length: f32,
    ) -> Result<Axis, Diag> {
        let mut keys = Keys::new(block(key)?);
        let pad = if lo == hi {
            (lo.abs() * 0.1).max(1.)
        } else {
            0.
        };
        let logarithmic = keys.flag("logarithmic", &mut self.diags);
        let min = number(&mut keys, "min")?;
        let max = number(&mut keys, "max")?;
        // TikZ logarithmic axes put 1 at zero and 10 at one.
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
        self.report_leftovers(&keys);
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
        let step = step.unwrap_or_else(|| {
            let step = nice((max - min) / about);
            if logarithmic { step.max(1.) } else { step }
        });
        if logarithmic && step.fract() != 0. {
            return Err(err(at, "Logarithmic tick steps must be whole decades"));
        }
        let stride = minor as i64 + 1;
        let unit = step / stride as f64;
        let first = (min / unit - 1e-9).ceil();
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
            _ => return Err(err(at, "Expected `format=sci`")),
        };
        self.report_leftovers(&ticks);
        let mut axis = Axis {
            logarithmic,
            min,
            max,
            length,
            grid,
            ticks: vec![],
        };
        let digits = if automatic {
            (-step.log10() - 1e-10).ceil().max(0.) as usize
        } else {
            step.to_string().split_once('.').map_or(0, |(_, s)| s.len())
        };
        for i in first as i64..=last as i64 {
            let v = i as f64 * unit;
            let label = (i % stride == 0).then(|| {
                let v = if logarithmic {
                    10f64.powf(v.round())
                } else {
                    v
                };
                let text = match (sci, decimals) {
                    (true, Some(d)) => format!("{:.*e}", d as usize, v),
                    (true, None) => vars::printed(v, "sci"),
                    (false, Some(d)) => vars::placed(v, d as usize),
                    (false, None) if logarithmic => v.to_string(),
                    (false, None) => vars::placed(v, digits),
                };
                format!("{prefix}{text}{suffix}")
            });
            axis.ticks.push((axis.position(v).clamp(0., length), label));
        }
        Ok(axis)
    }

    fn chart_series(
        &mut self,
        k: &Key,
        categories: Option<&mut Categories>,
    ) -> Result<Series, Diag> {
        let mut keys = self.keys(block(k)?);
        let has_error = keys.items.iter().any(|k| k.name == "error");
        let categorical = categories.is_some();
        let points = samples(categories, self.data.expect("chart data"), &mut keys, k)?;
        if matches!(k.name.as_str(), "bar" | "histogram") {
            if has_error {
                return Err(err(k, "Bars do not accept error columns"));
            }
            let mut upper = Vec::new();
            if k.name == "bar" {
                if !categorical {
                    return Err(err(k, "Bars require a categorical x-axis"));
                }
                let mut seen = std::collections::BTreeSet::new();
                if points.iter().any(|p| !seen.insert(p.0 as usize)) {
                    return Err(err(k, "Duplicate category in bar series"));
                }
            } else {
                if categorical {
                    return Err(err(k, "Histograms require a numeric x-axis"));
                }
                let mut inputs = self.keys(block(k)?);
                let mut end = keys
                    .take("upper")
                    .ok_or_else(|| err(k, "Missing upper bin column"))?;
                end.name = "x".into();
                inputs.take("x");
                inputs.items.push(end);
                let ends =
                    samples(None, self.data.expect("chart data"), &mut inputs, k)?;
                for ((left, height, _), (right, _, _)) in points.iter().zip(ends) {
                    if *left >= right
                        || *height < 0.
                        || upper.last().is_some_and(|prev| prev > left)
                    {
                        return Err(err(
                            k,
                            "Expected ordered non-overlapping bins with positive widths and nonnegative heights",
                        ));
                    }
                    upper.push(right);
                }
            }
            let legend = string(&mut keys, "legend")?;
            let fill = keys
                .color("fill", &mut self.diags)
                .unwrap_or(Some(palette::text()))
                .ok_or_else(|| err(k, "Bars require a fill"))?;
            self.report_leftovers(&keys);
            return Ok(Series {
                bars: Some(upper),
                gap: f64::INFINITY,
                scatter: false,
                band: None,
                points,
                mark: None,
                legend,
                style: Style {
                    fill: Some(Paint::Solid(fill)),
                    ..Style::default()
                },
            });
        }
        let mut gap = f64::INFINITY;
        let band = if k.name == "line" {
            if let Some(key) = keys.take("gap") {
                match key.value {
                    Some(Value::Num(v)) if v.is_finite() && v > 0. => gap = v,
                    _ => return Err(err(&key, "Expected a positive finite gap")),
                }
            }
            keys.color("fill", &mut self.diags).flatten()
        } else {
            None
        };
        if band.is_some()
            && (!has_error
                || points.len() < 2
                || points.windows(2).any(|p| p[0].0 >= p[1].0))
        {
            return Err(err(
                k,
                "An error band needs an error column and at least two strictly increasing x values",
            ));
        }
        let isolated = runs(&points, gap).any(|run| run.len() == 1);
        if band.is_some() && isolated {
            return Err(err(k, "Each error band segment needs at least two samples"));
        }
        let legend = string(&mut keys, "legend")?;
        let mark = if k.name == "scatter" || isolated {
            let shape = string(&mut keys, "mark")?.unwrap_or_else(|| "Circle".into());
            Some(
                mark::shape(&shape, mark::Position::Fraction(0.))
                    .map_err(|m| err(k, m))?,
            )
        } else {
            None
        };
        if let Some(bad) = keys.items.iter().find(|key| {
            !(matches!(key.name.as_str(), "stroke" | "width")
                || (k.name == "line" && key.name == "dash"))
        }) {
            return Err(err(
                bad,
                format!("Unsupported chart series key `{}`", bad.name),
            ));
        }
        // The fill belongs to the band. Only the remaining keys style the center line.
        let mut keys = Keys::new(keys.items);
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        if style.stroke.is_none() {
            return Err(err(k, "A chart series needs a visible stroke"));
        }
        Ok(Series {
            bars: None,
            gap,
            scatter: k.name == "scatter",
            band,
            points,
            style,
            mark,
            legend,
        })
    }

    pub(super) fn emit_chart(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        if let Err(d) = self.chart(stmt, xf, font) {
            self.diags.push(d)
        }
    }

    fn chart(&mut self, stmt: &Stmt, xf: Xf, font: &Font) -> Result<(), Diag> {
        let Stmt::Chart { a, b, keys, line } = stmt else {
            unreachable!()
        };
        let mut keys = self.keys(keys.clone());
        let mut xkey = keys.take("x-axis");
        let stacked = keys.flag("stacked", &mut self.diags);
        let mut auto = false;
        let mut categories = None;
        if let Some(key) = &mut xkey {
            let mut opts = Keys::new(block(key)?);
            if opts.flag("categorical", &mut self.diags) {
                auto = opts.flag("autorotate", &mut self.diags);
                categories = Some(Categories::new());
                key.value = Some(Value::Keys(opts.items));
            }
        }
        let mut series = vec![];
        for k in keys.marks(&["line", "scatter", "bar", "histogram"]) {
            series.push(self.chart_series(&k, categories.as_mut())?)
        }
        let a = self.local_point(a, xf, *line);
        let b = self.local_point(b, xf, *line);
        let w = (a.x - b.x).abs() * xf.s.abs();
        let h = (a.y - b.y).abs() * xf.s.abs();
        if series.is_empty() || w <= 0. || h <= 0. || !w.is_finite() || !h.is_finite() {
            return Err(Diag {
                line: *line,
                col: 1,
                msg: "A chart needs a nonempty rectangle and at least one series".into(),
            });
        }
        let (mut left, mut right, mut bottom, mut top) = (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        );
        for &(x, y, e) in series.iter().flat_map(|s| &s.points) {
            left = left.min(x);
            right = right.max(x);
            bottom = bottom.min(y - e);
            top = top.max(y + e);
        }
        for edges in series.iter().filter_map(|s| s.bars.as_ref()) {
            bottom = bottom.min(0.);
            top = top.max(0.);
            if let Some(last) = edges.last() {
                right = right.max(*last);
            }
        }
        if stacked {
            let mut sums =
                vec![[0f64; 2]; categories.as_ref().map_or(0, Categories::len)];
            let mut found = false;
            for s in &mut series {
                if !s.bars.as_ref().is_some_and(Vec::is_empty) {
                    continue;
                }
                found = true;
                for (a, b, base) in &mut s.points {
                    let total = &mut sums[*a as usize][usize::from(*b < 0.)];
                    *base = *total;
                    *total += *b;
                    *b = *total;
                    bottom = bottom.min(*total);
                    top = top.max(*total);
                }
            }
            if !found {
                return Err(Diag {
                    line: *line,
                    col: 1,
                    msg: "stacked requires categorical bars".into(),
                });
            }
        }
        let default_axis = |name: &str| Key {
            name: name.into(),
            line: *line,
            col: 1,
            value: Some(Value::Keys(vec![])),
        };
        let xkey = xkey.unwrap_or_else(|| default_axis("x-axis"));
        let categorical = categories.is_some();
        let x = if let Some(labels) = categories {
            let mut opts = Keys::new(block(&xkey)?);
            let grid = opts.flag("grid", &mut self.diags);
            self.report_leftovers(&opts);
            let mut axis = Axis {
                min: -0.5,
                max: labels.len() as f64 - 0.5,
                logarithmic: false,
                length: w,
                grid,
                ticks: vec![],
            };
            for (text, i) in labels {
                axis.ticks.push((axis.map(i as f64), Some(text)));
            }
            axis.ticks.sort_by(|a, b| a.0.total_cmp(&b.0));
            axis
        } else {
            self.chart_axis(&xkey, left, right, w)?
        };
        let y = self.chart_axis(
            &keys
                .take("y-axis")
                .unwrap_or_else(|| default_axis("y-axis")),
            bottom,
            top,
            h,
        )?;
        let size = keys.size("size", &mut self.diags).unwrap_or(11.);
        let color = keys.ink_color("color", palette::text(), &mut self.diags);
        self.report_leftovers(&keys);
        let frame = xf.tree_at(xf.apply(P::new(a.x.min(b.x), a.y.min(b.y))));
        let mut plot = Plot {
            compiler: self,
            frame,
            size,
            color,
            font,
        };
        let mut vertical = false;
        if categorical {
            let mut end = f32::NEG_INFINITY;
            for (at, label) in &x.ticks {
                if let Some(name) = label {
                    let half = plot.measure(name).width * 0.5;
                    if at - half < end {
                        if auto
                            && w / x.ticks.len() as f32
                                >= plot.measure(name).up + plot.measure(name).down + 4.
                        {
                            vertical = true;
                            break;
                        }
                        return Err(err(
                            &xkey,
                            "Category labels overlap; increase chart width or reduce label size",
                        ));
                    }
                    end = at + half + 4.;
                }
            }
        }
        plot.axis(&x, h, true, vertical);
        plot.axis(&y, w, false, false);
        plot.draw(series, &x, &y, stacked);
        Ok(())
    }
}

// The frame already includes the group's rotation. Its dimensions are in
// output pixels so ticks, marker outlines and label gaps stay the same size.
struct Plot<'a, 'b> {
    compiler: &'a mut Compiler<'b>,
    frame: Xf,
    size: f32,
    color: Rgba,
    font: &'a Font,
}

impl Plot<'_, '_> {
    fn line(&mut self, pts: Vec<P>, style: &Style) {
        self.compiler.push(Item::Line {
            pts: pts.into_iter().map(|p| self.frame.apply(p)).collect(),
            closed: false,
            style: *style,
        });
    }

    fn measure(&self, text: &str) -> Measure {
        Measure::text(
            Face::Ui.width(self.font, Cut::Plain, text, self.size),
            Face::Ui,
            self.font,
            self.size,
        )
    }

    fn label(&mut self, p: P, text: &str, anchor: Anchor) {
        let m = self.measure(text);
        let angle = self.frame.radial_degrees();
        let pivot = self.frame.apply(p);
        let pos = crate::compile::layout::content::turned_text(
            P::new(pivot.x, pivot.y - m.half),
            pivot,
            anchor,
            m.width,
            m.half,
            angle,
        );
        self.compiler.push(Item::Text {
            pos,
            anchor,
            text: text.into(),
            size: self.size,
            color: self.color,
            face: Face::Ui,
            cut: Cut::Plain,
            rotate: angle,
            text_length: None,
        });
    }

    fn axis(&mut self, axis: &Axis, cross: f32, horizontal: bool, vertical: bool) {
        let point = |a, b| {
            if horizontal {
                P::new(a, b)
            } else {
                P::new(b, a)
            }
        };
        let ink = Style {
            stroke: Some(self.color),
            width: 1.,
            ..Style::default()
        };
        let grid = Style {
            stroke: palette::get("border"),
            width: 0.7,
            ..Style::default()
        };
        let mut end = f32::NEG_INFINITY;
        for (at, text) in &axis.ticks {
            let at = *at;
            if axis.grid && text.is_some() && at > 0. {
                self.line(vec![point(at, 0.), point(at, cross)], &grid)
            }
            self.line(
                vec![
                    point(at, 0.),
                    point(at, if text.is_some() { -5. } else { -2.5 }),
                ],
                &ink,
            );
            if let Some(text) = text {
                let m = self.measure(text);
                let height = m.up + m.down;
                if vertical {
                    let old = self.frame;
                    self.frame =
                        Xf::group(point(at, -9. - m.width * 0.5), 90., 1.).then(old);
                    self.label(P::new(0., 0.), text, Anchor::Center);
                    self.frame = old;
                    continue;
                }
                let half = if horizontal { m.width } else { height } * 0.5;
                if at - half >= end {
                    if horizontal {
                        self.label(point(at, -9. - height * 0.5), text, Anchor::Center)
                    } else {
                        self.label(point(at, -9.), text, Anchor::East)
                    }
                    end = at + half + 4.;
                }
            }
        }
        self.line(vec![point(0., 0.), point(axis.length, 0.)], &ink);
    }

    fn marker(&mut self, p: P, spec: &mark::Spec, style: &Style) {
        let hit = geom::Hit {
            p: self.frame.apply(p),
            tangent: (self.frame.cos * self.frame.s, self.frame.sin * self.frame.s),
        };
        self.compiler.push(mark::at_point(spec, style, hit).0)
    }

    fn block(&mut self, x0: f32, x1: f32, y0: f32, y1: f32, style: Style) {
        let pts = [
            P::new(x0, y0),
            P::new(x1, y0),
            P::new(x1, y1),
            P::new(x0, y1),
        ]
        .into_iter()
        .map(|p| self.frame.apply(p))
        .collect();
        self.compiler.push(Item::Line {
            pts,
            closed: true,
            style,
        });
    }

    fn draw(&mut self, series: Vec<Series>, x: &Axis, y: &Axis, stacked: bool) {
        let mut legend_y = y.length;
        let groups = series
            .iter()
            .filter(|s| s.bars.as_ref().is_some_and(Vec::is_empty))
            .count();
        let mut group = 0;
        for s in series {
            let solid = Style {
                dash: None,
                ..s.style
            };
            // Like PGF plot stream jumps, a break starts a fresh path, not a new legend.
            let mut has_line = false;
            if let Some(edges) = &s.bars {
                for (i, &(a, b, base)) in s.points.iter().enumerate() {
                    if b == base {
                        continue;
                    }
                    let (l, r) = if edges.is_empty() {
                        let width = x.length / (x.max - x.min) as f32 * 0.8;
                        let start = x.map(a) - width / 2.;
                        let step = if stacked {
                            width
                        } else {
                            width / groups as f32
                        };
                        (
                            start + step * group as f32,
                            start + step * (group + 1) as f32,
                        )
                    } else {
                        (x.map(a), x.map(edges[i]))
                    };
                    self.block(l, r, y.map(base), y.map(b), s.style);
                }
                if edges.is_empty() && !stacked {
                    group += 1;
                }
            } else {
                for run in runs(&s.points, s.gap) {
                    has_line |= !s.scatter && run.len() > 1;
                    if let Some(color) = s.band {
                        let edge = |&(a, b, e): &Sample, sign: f64| {
                            self.frame.apply(P::new(x.map(a), y.map(b + sign * e)))
                        };
                        let pts = run
                            .iter()
                            .map(|p| edge(p, 1.))
                            .chain(run.iter().rev().map(|p| edge(p, -1.)))
                            .collect();
                        self.compiler.push(Item::Line {
                            pts,
                            closed: true,
                            style: Style {
                                stroke: None,
                                fill: Some(Paint::Solid(color)),
                                ..Style::default()
                            },
                        });
                    }
                    let mut pts = Vec::new();
                    for &(a, b, e) in run {
                        let p = P::new(x.map(a), y.map(b));
                        if e > 0. && s.band.is_none() {
                            let lo = y.map(b - e);
                            let hi = y.map(b + e);
                            self.line(vec![P::new(p.x, lo), P::new(p.x, hi)], &solid);
                            for h in [lo, hi] {
                                self.line(
                                    vec![P::new(p.x - 3., h), P::new(p.x + 3., h)],
                                    &solid,
                                )
                            }
                        }
                        if let Some(spec) = &s.mark
                            && (s.scatter || run.len() == 1)
                        {
                            self.marker(p, spec, &solid)
                        } else {
                            pts.push(p)
                        }
                    }
                    if !pts.is_empty() {
                        self.line(pts, &s.style)
                    }
                }
            }
            if let Some(label) = s.legend {
                let m = self.measure(&label);
                let row = (m.up + m.down).max(10.) + 6.;
                let center = legend_y - row * 0.5;
                let left = x.length + 16.;
                if s.bars.is_some() {
                    self.block(left, left + 20., center - 4., center + 4., s.style)
                } else if let Some(spec) = &s.mark
                    && !has_line
                {
                    self.marker(P::new(left + 10., center), spec, &solid)
                } else {
                    self.line(
                        vec![P::new(left, center), P::new(left + 20., center)],
                        &s.style,
                    )
                }
                self.label(P::new(left + 26., center), &label, Anchor::West);
                legend_y -= row;
            }
        }
    }
}
