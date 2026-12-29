//! Data visualization in a local plot rectangle.
mod area;
mod interpolate;
mod mapping;
mod position;
mod zoom;

use self::{area::Area, interpolate::Interpolation};
use crate::compile::{
    Compiler,
    emit::grid::GRID_MAX,
    layout::{
        bounds::{bounds_of, item_bounds},
        content::Measure,
    },
    resolve::coords::Xf,
    style::{Ink, Keys},
};
use crate::{
    ast::{Diag, Key, Stmt, Value},
    chart::nice,
    expr::Value as Input,
    font::{Cut, Face, Font},
    geom,
    ir::{Anchor, Bounds, Item, P, Paint, Rgba, Style},
    mark, palette, vars,
};
use position::{Dodge, Groups, Position};
use std::collections::BTreeMap;

const MAJOR_TICK: f32 = 5.;
const LABEL_GAP: f32 = 4.;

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
        Err(err(
            k,
            format!("Expected an options value for `{}`", k.name),
        ))
    }
}

fn word(k: &Key) -> Result<&str, Diag> {
    match &k.value {
        Some(Value::Ident(s) | Value::Str(s)) => Ok(s),
        Some(Value::Marks(_)) => Err(err(
            k,
            "A scatter series does not accept path marks because their positions come from arc length; use a shape name such as `mark='Diamond'` or an anonymous group for a custom mark.",
        )),
        _ => Err(err(k, format!("Expected text for `{}`", k.name))),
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

fn pen_width(keys: &mut Keys, default: f32, diags: &mut Vec<Diag>) -> f32 {
    let Some(key) = keys.take("width") else {
        return default;
    };
    match crate::compile::style::width_of(&key, diags) {
        Some(w) if w.is_finite() && w > 0. => w,
        Some(_) => {
            diags.push(err(&key, "Expected a positive finite `width`"));
            default
        }
        None => default,
    }
}

fn default_grid() -> Style {
    Style {
        stroke: palette::get("border"),
        width: 0.7,
        ..Style::default()
    }
}

fn axis_title(keys: &mut Keys) -> Result<Option<String>, Diag> {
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

struct Axis {
    explicit_at: Option<(u32, u32)>,
    windowed: bool,
    inner: bool,
    title: Option<String>,
    logarithmic: bool,
    min: f64,
    max: f64,
    length: f32,
    grid: bool,
    ticks: Vec<(f32, Option<String>)>,
}

impl Axis {
    fn transform(&self, v: f64) -> f64 {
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

    fn contains(&self, v: f64) -> bool {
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

    fn map(&self, v: f64) -> f32 {
        self.position(self.transform(v))
    }

    fn position(&self, v: f64) -> f32 {
        crate::chart::fraction(v, [self.min, self.max]) as f32 * self.length
    }
}

// Position, reading, and error magnitude. For areas the latter two are
// the forward and return edges, with zero as the implicit return edge.
type Sample = (f64, f64, f64);

fn runs(points: &[Sample], gap: f64) -> impl Iterator<Item = &[Sample]> {
    // Decimal samples such as 0.8 and 0.7 can differ by just over 0.1.
    points.chunk_by(move |a, b| {
        let distance = (a.0 - b.0).abs();
        distance <= gap || distance - gap <= gap * 1e-12
    })
}

struct PreparedSymbol {
    items: Vec<Item>,
    bounds: Bounds,
    line: u32,
    col: u32,
}

enum SeriesMark {
    Builtin(mark::Spec),
    Symbol(PreparedSymbol),
    Circles(Box<crate::ir::Disks>),
}

struct Tiles {
    upper: Vec<f64>,
    colors: Option<Vec<Rgba>>,
}

struct Series {
    line: u32,
    batch: bool,
    raster: Option<crate::ir::MarkerRaster>,
    dodge: Option<Dodge>,
    labels: Option<Vec<String>>,
    intervals: Option<Vec<(f64, f64)>>,
    bars: Option<Vec<f64>>,
    tiles: Option<Tiles>,
    area: Option<Area>,
    gap: f64,
    interpolation: Interpolation,
    scatter: bool,
    line_sample: bool,
    band: Option<Rgba>,
    points: Vec<Sample>,
    style: Style,
    mark: Option<SeriesMark>,
    legend: Option<Key>,
    legend_key: Option<Key>,
}

impl Series {
    fn has_legend_sample(&self) -> bool {
        self.legend.is_some() || self.legend_key.is_some()
    }

    // A line with only isolated points uses its solid marker in the key.
    fn legend_mark(&self) -> Option<&SeriesMark> {
        self.mark.as_ref().filter(|_| !self.line_sample)
    }

    // A fade is fitted to a data run. Its legend line retains the dash and ink.
    fn legend_style(&self) -> Style {
        Style {
            fading: None,
            ..self.style
        }
    }

    fn solid(&self) -> Style {
        Style {
            dash: None,
            ..self.legend_style()
        }
    }
}

// Only visible paint contributes to a mark's ink and legend slot.
fn visible_paint(item: &mut Item) -> bool {
    let Some(style) = item.style_mut() else {
        return true;
    };
    style.stroke = style.stroke.filter(|c| c.a > 0. && style.width > 0.);
    if matches!(style.fill, Some(Paint::Solid(c)) if c.a == 0.) {
        style.fill = None;
    }
    style.stroke.is_some() || style.fill.is_some()
}

// Prepare a custom mark once per series without touching the main drawing state.
fn prepare_symbol(
    stmts: &[Stmt],
    key: &Key,
    font: &Font,
) -> Result<PreparedSymbol, Diag> {
    let mut items = Vec::new();
    for (index, stmt) in stmts.iter().enumerate() {
        let mut scratch = Compiler::default();
        scratch.emit_all(std::slice::from_ref(stmt), Xf::IDENTITY, font);
        if let Some(diag) = scratch.diags.first() {
            return Err(Diag {
                line: key.line,
                col: key.col,
                msg: format!("in `mark` item {}: {}", index + 1, diag.msg),
            });
        }
        scratch.items.retain_mut(visible_paint);
        for item in &scratch.items {
            if !item.geometry_is_finite()
                || item_bounds(item, font).is_some_and(|bounds| !bounds.is_finite())
            {
                return Err(Diag {
                    line: key.line,
                    col: key.col,
                    msg: format!(
                        "in `mark` item {}: the mark exceeds the finite numeric range",
                        index + 1
                    ),
                });
            }
        }
        items.extend(scratch.items);
    }
    let bounds = bounds_of(&items, font).ok_or_else(|| Diag {
        line: key.line,
        col: key.col,
        msg: "A scatter mark group has no visible drawing".into(),
    })?;
    if !bounds.is_finite() {
        return Err(Diag {
            line: key.line,
            col: key.col,
            msg: "The scatter mark bounds exceed the finite numeric range".into(),
        });
    }
    Ok(PreparedSymbol {
        items,
        bounds,
        line: key.line,
        col: key.col,
    })
}

struct Categories {
    fixed: bool,
    groups: Option<Groups>,
    inner: bool,
    title: Option<String>,
    on_y: bool,
    grid: bool,
    labels: BTreeMap<String, usize>,
}

impl Categories {
    fn label(v: &Input) -> Option<String> {
        match v {
            Input::Text(s) if !s.trim().is_empty() => Some(s.to_string()),
            Input::Int(n) => Some(n.to_string()),
            Input::Float(n) if n.is_finite() => Some(n.to_string()),
            _ => None,
        }
    }

    fn set_order(&mut self, key: &Key) -> Result<(), Diag> {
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

    fn index(&mut self, v: &Input) -> Option<f64> {
        let label = Self::label(v)?;
        if self.fixed {
            return self.labels.get(&label).map(|i| *i as f64);
        }
        let next = self.labels.len();
        Some(*self.labels.entry(label).or_insert(next) as f64)
    }

    fn axis(self, length: f32) -> Axis {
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

// The parser has already evaluated table and column expressions in scope.
fn array(k: &Key) -> Result<&[Input], Diag> {
    let Some(Value::Array(values)) = &k.value else {
        return Err(err(
            k,
            format!(
                "`{}` requires an array. Use `@name` to read a binding or input.",
                k.name
            ),
        ));
    };
    if values.is_empty() {
        return Err(err(k, "Chart data is empty"));
    }
    Ok(values)
}

fn column<'a, T>(
    k: &'a Key,
    table: Option<&'a [Input]>,
    detail: &str,
    mut convert: impl FnMut(&'a Input) -> Option<T>,
) -> Result<Vec<T>, Diag> {
    let (values, field) = match table {
        Some(rows) if !matches!(k.value, Some(Value::Array(_))) => {
            (rows, Some(word(k)?))
        }
        _ => (array(k)?, None),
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
    keys: &mut Keys,
    key: &Key,
    interval: bool,
) -> Result<Vec<Sample>, Diag> {
    let source = keys.take("data");
    let table = source.as_ref().map(array).transpose()?;
    let numbers = |k: &Key| {
        let detail = if k.name == "error" {
            " (expected a finite nonnegative error)"
        } else {
            ""
        };
        column(k, table, detail, |v| {
            v.as_f64()
                .filter(|x| x.is_finite() && (k.name != "error" || *x >= 0.))
        })
    };
    let slots = |k: &Key, c: &mut Categories| {
        let detail = if c.fixed {
            " (expected a category in the `categorical` list)"
        } else {
            ""
        };
        column(k, table, detail, |v| c.index(v))
    };
    let x = keys
        .take("x")
        .ok_or_else(|| err(key, "Missing chart column `x`"))?;
    let value = if interval { "high" } else { "y" };
    let y = keys
        .take(value)
        .ok_or_else(|| err(key, format!("Missing chart column `{value}`")))?;
    let horizontal_bars = categories.as_ref().is_some_and(|c| c.on_y);
    let (xs, ys) = match categories {
        Some(c) if c.on_y => (numbers(&x)?, slots(&y, c)?),
        Some(c) => (slots(&x, c)?, numbers(&y)?),
        None => (numbers(&x)?, numbers(&y)?),
    };
    if xs.len() != ys.len() {
        return Err(err(
            &y,
            format!(
                "Chart columns must have equal length: x has {}, {value} has {}",
                xs.len(),
                ys.len()
            ),
        ));
    }
    // Keep physical column keys for diagnostics. Both bar orientations
    // use (slot, value, base) from here until plot placement.
    let (xs, ys) = if horizontal_bars { (ys, xs) } else { (xs, ys) };
    let third = if interval { "low" } else { "error" };
    let offsets = if let Some(k) = keys.take(third) {
        let e = numbers(&k)?;
        if e.len() != xs.len() {
            return Err(err(
                &k,
                format!(
                    "Chart columns must have equal length: x has {}, {third} has {}",
                    xs.len(),
                    e.len()
                ),
            ));
        }
        for (i, (&top, &delta)) in ys.iter().zip(&e).enumerate() {
            if interval {
                area::check_interval(&y, top, delta, i)?;
            } else if !(top.abs() + delta).is_finite() {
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
        .zip(offsets)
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

    fn chart_axis(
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

    fn numeric_samples(
        &mut self,
        keys: &mut Keys,
        data: &Key,
        name: &str,
        interval: bool,
    ) -> Result<Vec<Sample>, Diag> {
        let Some(crate::Var::Columns(id, columns)) =
            self.inputs.and_then(|vars| vars.get(name))
        else {
            return Err(err(
                data,
                format!(
                    "Unknown numeric table `{name}`. Use --columns or pass an array with `data=@name`."
                ),
            ));
        };
        if id != name {
            return Err(err(data, "Numeric table name must match its input key"));
        }
        let has_error = keys.items.iter().any(|k| k.name == "error");
        let mut select = |field: &str| {
            let k = keys
                .take(field)
                .ok_or_else(|| err(data, format!("Missing chart column `{field}`")))?;
            let column = word(&k)?;
            let values = columns
                .0
                .get(column)
                .ok_or_else(|| err(&k, format!("Missing numeric column `{column}`")))?;
            Ok::<_, Diag>((k, values))
        };
        let (_, xs) = select("x")?;
        let (value, ys) = select(if interval { "high" } else { "y" })?;
        if xs.len() > 1_000_000 - self.column_rows {
            return Err(err(
                data,
                "Numeric chart tables exceed 1000000 rows per figure",
            ));
        }
        self.column_rows += xs.len();
        let offsets = if interval {
            Some(select("low")?)
        } else if has_error {
            Some(select("error")?)
        } else {
            None
        };
        let mut points = Vec::with_capacity(xs.len());
        for (i, (&x, &y)) in xs.iter().zip(ys).enumerate() {
            let mut delta = 0.;
            if let Some((key, values)) = &offsets {
                delta = values[i];
                if interval {
                    area::check_interval(&value, y, delta, i)?;
                } else if delta < 0. || !(y.abs() + delta).is_finite() {
                    return Err(err(
                        key,
                        format!(
                            "Expected a nonnegative error with finite endpoints at data row {}",
                            i + 1
                        ),
                    ));
                }
            }
            points.push((x, y, delta));
        }
        Ok(points)
    }

    fn scatter_raster(
        &mut self,
        series: &Key,
        keys: &mut Keys,
        categorical_or_interval: bool,
        custom_mark: bool,
    ) -> Result<Option<crate::ir::MarkerRaster>, Diag> {
        if series.name != "scatter" {
            return Ok(None);
        }
        let key = keys.take("raster");
        let (source, scale) = match &key {
            Some(k) => {
                let Some(Value::Num(n)) = k.value else {
                    return Err(err(k, "`raster` requires a positive integer"));
                };
                (k, n as u32)
            }
            None => match self.raster_scatter {
                Some(n) => (series, n.get()),
                None => return Ok(None),
            },
        };
        let request = crate::ir::MarkerRaster {
            scale,
            line: source.line,
            col: source.col,
        };
        if !cfg!(feature = "png") {
            return Err(Diag {
                line: request.line,
                col: request.col,
                msg: "Raster scatter requires the `png` feature".into(),
            });
        }
        if categorical_or_interval {
            return Err(err(
                source,
                "Raster scatter requires numeric axes without error intervals",
            ));
        }
        if custom_mark {
            return Err(err(source, "Raster scatter requires a built-in mark"));
        }
        self.has_raster = true;
        Ok(Some(request))
    }

    fn chart_series(
        &mut self,
        k: &Key,
        mut categories: Option<&mut Categories>,
        font: &Font,
    ) -> Result<Series, Diag> {
        if let Some(c) = categories.as_ref()
            && c.on_y
            && k.name != "bar"
            && !(c.groups.is_some() && k.name == "scatter")
        {
            return Err(err(
                k,
                format!(
                    "A categorical `y_axis` requires bars and cannot include `{}`",
                    k.name
                ),
            ));
        }
        let mut keys = self.keys(block(k)?);
        let dodge = Groups::select(categories.as_deref_mut(), k, &mut keys)?;
        let labels = keys.take("labels");
        if let Some(key) = &labels
            && (categories.is_none()
                || !matches!(k.name.as_str(), "bar" | "line" | "scatter"))
        {
            return Err(err(
                key,
                "`labels` requires a categorical bar, line or scatter series",
            ));
        }
        let area = (k.name == "area")
            .then(|| Area::read(&keys, k))
            .transpose()?;
        let tile = k.name == "tile";
        let interval = tile || area.is_some_and(|a| a.interval);
        let interpolation = keys.take("interpolate");
        if let Some(key) = &interpolation
            && !matches!(k.name.as_str(), "line" | "area")
        {
            return Err(err(key, "Only line and area series accept `interpolate`"));
        }
        let legend_key = keys.take("legend_key");
        if let Some(key) = &legend_key
            && !matches!(k.name.as_str(), "line" | "scatter" | "area")
        {
            return Err(err(
                key,
                "Only line, scatter and area series accept `legend_key`",
            ));
        }
        let legend = keys.take("legend");
        if let Some(label) = &legend {
            word(label)?;
        }
        let absolute = k.name == "scatter"
            && keys
                .items
                .iter()
                .any(|k| matches!(k.name.as_str(), "low" | "high"));
        let has_error = keys.items.iter().any(|k| k.name == "error");
        if absolute && has_error {
            return Err(err(
                k,
                "Use either `error` or `low` and `high` for scatter intervals",
            ));
        }
        if tile
            && (categories.is_some()
                || has_error
                || !keys.items.iter().any(|key| key.name == "low"))
        {
            return Err(err(
                k,
                "Tiles require numeric axes, low and high without error",
            ));
        }
        if has_error && matches!(k.name.as_str(), "bar" | "histogram") {
            return Err(err(k, "Bars do not accept error columns"));
        }
        let categorical = categories.is_some();
        let custom_mark = keys
            .items
            .iter()
            .any(|key| key.name == "mark" && matches!(key.value, Some(Value::Array(_))));
        let raster = self.scatter_raster(
            k,
            &mut keys,
            categorical || has_error || absolute,
            custom_mark,
        )?;
        let source = Key::find(&keys.items, "data").cloned();
        let mut batch = raster.is_some();
        let points = if matches!(k.name.as_str(), "scatter" | "area")
            && let Some(data) = keys.items.iter().find(|key| {
                key.name == "data" && matches!(key.value, Some(Value::Str(_)))
            }) {
            if categorical || custom_mark {
                return Err(err(
                    data,
                    "Numeric tables require numeric axes and either area or scatter with a built-in mark",
                ));
            }
            let data = keys.take("data").unwrap();
            batch = k.name == "scatter" && !has_error && !absolute;
            self.numeric_samples(&mut keys, &data, word(&data)?, interval)?
        } else {
            samples(categories, &mut keys, k, interval)?
        };
        let labels = labels
            .as_ref()
            .map(|key| position::labels(key, source.as_ref(), points.len()))
            .transpose()?;
        let intervals = if absolute {
            let cols =
                mapping::Columns::new(source.as_ref(), self.inputs, points.len())?;
            Some(position::intervals(&mut keys, k, cols, &points)?)
        } else {
            None
        };
        if k.name != "scatter"
            && let Some(key) = keys.items.iter().find(|key| {
                key.name == "mark" && matches!(key.value, Some(Value::Array(_)))
            })
        {
            return Err(err(
                key,
                "A custom `group` mark is supported only on `scatter` series",
            ));
        }
        if tile || matches!(k.name.as_str(), "bar" | "histogram") {
            let mut tiles = None;
            let mut upper = Vec::new();
            if tile {
                let cols =
                    mapping::Columns::new(source.as_ref(), self.inputs, points.len())?;
                let key = keys
                    .take("upper")
                    .ok_or_else(|| err(k, "Missing upper tile edge"))?;
                let right = cols.values(&key)?.into_owned();
                for (i, (&(x, hi, lo), &end)) in points.iter().zip(&right).enumerate() {
                    if x >= end || lo >= hi {
                        return Err(err(
                            k,
                            format!(
                                "Expected increasing tile edges at data row {}",
                                i + 1
                            ),
                        ));
                    }
                }
                let colors = cols.colors(&mut keys, k)?;
                if colors.is_some() && legend.is_some() {
                    return Err(err(k, "Mapped tiles require a separate color legend"));
                }
                if colors.is_none() && !keys.items.iter().any(|k| k.name == "fill") {
                    return Err(err(k, "A tile requires fill or tone"));
                }
                tiles = Some(Tiles {
                    upper: right,
                    colors,
                });
            } else if k.name == "bar" {
                if !categorical {
                    return Err(err(k, "Bars require a categorical x-axis or y-axis"));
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
                let ends = samples(None, &mut inputs, k, false)?;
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
            let fill = keys
                .color("fill", &mut self.diags)
                .unwrap_or(Some(palette::text()))
                .ok_or_else(|| err(k, "Bars require a fill"))?;
            self.report_leftovers(&keys);
            return Ok(Series {
                line: k.line,
                batch: false,
                raster: None,
                dodge,
                labels,
                intervals,
                bars: (!tile).then_some(upper),
                tiles,
                area: None,
                gap: f64::INFINITY,
                interpolation: Interpolation::Linear,
                scatter: false,
                line_sample: false,
                band: None,
                points,
                mark: None,
                legend,
                legend_key,
                style: Style {
                    fill: Some(Paint::Solid(fill)),
                    ..Style::default()
                },
            });
        }
        let mut gap = f64::INFINITY;
        if matches!(k.name.as_str(), "line" | "area")
            && let Some(key) = keys.take("gap")
        {
            match key.value {
                Some(Value::Num(v)) if v.is_finite() && v > 0. => gap = v,
                _ => return Err(err(&key, "Expected a positive finite gap")),
            }
        }
        let band = if k.name == "line" {
            keys.color("fill", &mut self.diags).flatten()
        } else {
            None
        };
        let interpolation = match interpolation {
            Some(key) => Interpolation::read(&key, band.is_some())?,
            None => Interpolation::Linear,
        };
        if let Some(area) = area {
            area.check_runs(&points, gap)?;
            let style = self.area_style(keys, k)?;
            return Ok(Series {
                line: k.line,
                batch: false,
                raster: None,
                dodge,
                labels,
                intervals,
                bars: None,
                tiles: None,
                area: Some(area),
                gap,
                interpolation,
                scatter: false,
                line_sample: false,
                band: None,
                points,
                style,
                mark: None,
                legend,
                legend_key,
            });
        }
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
        let scatter = k.name == "scatter";
        let isolated = !scatter && runs(&points, gap).any(|run| run.len() == 1);
        if band.is_some() && isolated {
            return Err(err(k, "Each error band segment needs at least two samples"));
        }
        let line_sample =
            !scatter && (!isolated || runs(&points, gap).any(|run| run.len() > 1));
        let builtin_mark = scatter || isolated;
        let mut mark = match keys.take("mark") {
            None => builtin_mark
                .then(|| {
                    mark::shape("Circle", mark::Position::Fraction(0.))
                        .map(SeriesMark::Builtin)
                        .map_err(|m| err(k, m))
                })
                .transpose()?,
            Some(key) => {
                if let Some(Value::Array(items)) = &key.value {
                    if k.name != "scatter" {
                        return Err(err(
                            &key,
                            "A custom `group` mark is supported only on `scatter` series",
                        ));
                    }
                    let group = crate::expr::Value::List(items.clone());
                    let stmts = crate::parse::symbol(&group, key.line, key.col)
                        .map_err(|msg| err(&key, msg))?;
                    Some(SeriesMark::Symbol(prepare_symbol(&stmts, &key, font)?))
                } else if builtin_mark {
                    let shape = word(&key)?;
                    Some(SeriesMark::Builtin(
                        mark::shape(shape, mark::Position::Fraction(0.))
                            .map_err(|m| err(k, m))?,
                    ))
                } else {
                    return Err(err(
                        &key,
                        format!("Unsupported chart series key `{}`", key.name),
                    ));
                }
            }
        };
        let circles = scatter
            && keys.items.iter().any(|key| {
                matches!(
                    key.name.as_str(),
                    "r" | "fill" | "magnitude" | "max" | "tone" | "domain" | "palette"
                )
            });
        if circles {
            if !matches!(&mark,Some(SeriesMark::Builtin(spec)) if spec.kind==mark::ShapeKind::Circle)
            {
                return Err(err(
                    k,
                    "Mapped sizes, colors and fills require the built-in Circle mark",
                ));
            }
            let columns =
                mapping::Columns::new(source.as_ref(), self.inputs, points.len())?;
            let disks = self.scatter_disks(
                &mut keys,
                k,
                columns,
                legend.as_ref().or(legend_key.as_ref()),
            )?;
            mark = Some(SeriesMark::Circles(Box::new(disks)));
        }
        if let Some(bad) = keys.items.iter().find(|key| {
            !(matches!(key.name.as_str(), "stroke" | "width")
                || (k.name == "line" && matches!(key.name.as_str(), "dash" | "fading")))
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
        if style.stroke.is_none() && (!circles || has_error || absolute) {
            return Err(err(k, "A chart series needs a visible stroke"));
        }
        Ok(Series {
            line: k.line,
            batch,
            raster,
            dodge,
            labels,
            intervals,
            bars: None,
            tiles: None,
            area: None,
            gap,
            interpolation,
            scatter,
            line_sample,
            band,
            points,
            style,
            mark,
            legend,
            legend_key,
        })
    }

    // Index by the series that owns the label. Iterating the series later
    // preserves row order even if an earlier layer contributed a sample.
    fn linked_samples(
        &self,
        series: &[Series],
    ) -> Result<BTreeMap<usize, Vec<usize>>, Diag> {
        let mut groups = BTreeMap::<_, Vec<usize>>::new();
        for (i, s) in series.iter().enumerate() {
            if let Some(key) = &s.legend_key {
                let [Input::Text(mapping), Input::Text(value)] = array(key)? else {
                    unreachable!("validated legend key")
                };
                groups
                    .entry((mapping.as_str(), value.as_str()))
                    .or_default()
                    .push(i);
            }
        }
        let mut linked = BTreeMap::new();
        for ((mapping, value), members) in groups {
            let mut labels = members
                .iter()
                .filter_map(|&i| series[i].legend.as_ref().map(|k| (i, k)));
            let Some((owner, first)) = labels.next() else {
                let i = members[0];
                return Err(err(
                    series[i].legend_key.as_ref().unwrap(),
                    format!(
                        "Series {} with `legend_key` [{mapping:?}, {value:?}] is missing a `legend` label",
                        i + 1
                    ),
                ));
            };
            if let Some((i, second)) = labels.next() {
                return Err(err(
                    second,
                    format!(
                        "Duplicate `legend` for `legend_key` [{mapping:?}, {value:?}] on series {}. The first label is on line {} (series {})",
                        i + 1,
                        self.declaration_line(first.line),
                        owner + 1
                    ),
                ));
            }
            linked.insert(owner, members);
        }
        Ok(linked)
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
        let default_axis = |name: &str| Key {
            name: name.into(),
            line: *line,
            col: 1,
            value: Some(Value::Keys(vec![])),
        };
        let mut xkey = keys
            .take("x_axis")
            .unwrap_or_else(|| default_axis("x_axis"));
        let mut ykey = keys
            .take("y_axis")
            .unwrap_or_else(|| default_axis("y_axis"));
        let axes_only = keys.flag("axes_only", &mut self.diags);
        if axes_only && let Some(key) = keys.take("stacked") {
            return Err(err(&key, "`axes_only` does not accept `stacked`"));
        }
        let stacked = keys.flag("stacked", &mut self.diags);
        let mut auto = false;
        let mut categories = None;
        for key in [&mut xkey, &mut ykey] {
            let mut opts = Keys::new(block(key)?);
            if let Some(order) = opts.take("categorical") {
                if axes_only {
                    return Err(err(
                        &order,
                        "`axes_only` does not accept categorical axes",
                    ));
                }
                if categories.is_some() {
                    return Err(err(
                        key,
                        "Charts cannot have both `x_axis` and `y_axis` categorical",
                    ));
                }
                let on_y = key.name == "y_axis";
                auto = !on_y && opts.flag("autorotate", &mut self.diags);
                let grid = opts.flag("grid", &mut self.diags);
                let title = axis_title(&mut opts)?;
                let inner = opts.flag("inner", &mut self.diags);
                let groups = if let Some(k) = opts.take("dodge") {
                    if stacked {
                        return Err(err(&k, "Cannot combine `dodge` with `stacked`"));
                    }
                    Some(Groups::read(&k)?)
                } else {
                    None
                };
                if let Some(k) = opts.items.iter().find(|k| {
                    matches!(
                        k.name.as_str(),
                        "min"
                            | "max"
                            | "ticks"
                            | "logarithmic"
                            | "autorotate"
                            | "window"
                    )
                }) {
                    return Err(err(
                        k,
                        format!(
                            "Key `{}` cannot be used on a categorical `{}`",
                            k.name, key.name
                        ),
                    ));
                }
                self.report_leftovers(&opts);
                let mut slots = Categories {
                    fixed: false,
                    groups,
                    inner,
                    title,
                    on_y,
                    grid,
                    labels: BTreeMap::new(),
                };
                if order.value.is_some() {
                    slots.set_order(&order)?;
                }
                categories = Some(slots);
            } else if let Some(k) = opts.take("dodge") {
                return Err(err(&k, "`dodge` requires a categorical axis"));
            }
            key.value = Some(Value::Keys(opts.items));
        }
        let layers =
            keys.marks(&["line", "scatter", "bar", "histogram", "tile", "area"]);
        if axes_only && let Some(layer) = layers.first() {
            return Err(err(layer, "`axes_only` does not accept data series"));
        }
        let mut series = vec![];
        for k in layers {
            series.push(self.chart_series(&k, categories.as_mut(), font)?)
        }
        let linked = self.linked_samples(&series)?;
        let mut symbols = 0usize;
        for s in &series {
            if let Some(SeriesMark::Symbol(symbol)) = &s.mark {
                let count = s
                    .points
                    .len()
                    .checked_add(usize::from(s.has_legend_sample()))
                    .and_then(|n| n.checked_mul(symbol.items.len()))
                    .and_then(|n| symbols.checked_add(n))
                    .ok_or_else(|| Diag {
                        line: *line,
                        col: 1,
                        msg: "The chart's custom mark placements exceed the supported drawing size".into(),
                    })?;
                symbols = count;
            }
        }
        self.symbol_items = self.symbol_items.checked_add(symbols).ok_or_else(|| Diag {
            line: *line,
            col: 1,
            msg: "The chart's custom mark placements exceed the supported drawing size".into(),
        })?;
        let a = self.local_point(a, xf, *line);
        let b = self.local_point(b, xf, *line);
        let w = (a.x - b.x).abs() * xf.s.abs();
        let h = (a.y - b.y).abs() * xf.s.abs();
        if (series.is_empty() && !axes_only)
            || w <= 0.
            || h <= 0.
            || !w.is_finite()
            || !h.is_finite()
        {
            return Err(Diag {
                line: *line,
                col: 1,
                msg: if axes_only {
                    "A chart needs a nonempty rectangle".into()
                } else {
                    "A chart needs a nonempty rectangle and at least one series".into()
                },
            });
        }
        // The first range holds category slots for either kind of bar.
        let (mut left, mut right, mut bottom, mut top) = (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        );
        for s in &series {
            if let Some(tile) = &s.tiles {
                right = tile.upper.iter().copied().fold(right, f64::max);
            }
            for (i, &(x, y, e)) in s.points.iter().enumerate() {
                left = left.min(x);
                right = right.max(x);
                let (lo, hi) = s.endpoints(i, y, e);
                bottom = bottom.min(lo);
                top = top.max(hi);
            }
        }
        let mut bars = false;
        for edges in series.iter().filter_map(|s| s.bars.as_ref()) {
            bars = true;
            bottom = bottom.min(0.);
            top = top.max(0.);
            if let Some(last) = edges.last() {
                right = right.max(*last);
            }
        }
        if stacked && categories.is_none() {
            let mut histograms = series.iter_mut().filter(|s| s.bars.is_some());
            let Some(first) = histograms.next() else {
                return Err(Diag {
                    line: *line,
                    col: 1,
                    msg: "stacked requires categorical bars or histograms".into(),
                });
            };
            let mut totals: Vec<_> = first.points.iter().map(|p| p.1).collect();
            for s in histograms {
                if s.bars != first.bars
                    || s.points.iter().zip(&first.points).any(|(a, b)| a.0 != b.0)
                {
                    return Err(Diag {
                        line: s.line,
                        col: 1,
                        msg: "Stacked histograms require identical bin edges".into(),
                    });
                }
                for ((_, height, base), total) in s.points.iter_mut().zip(&mut totals) {
                    *base = *total;
                    *total += *height;
                    if !total.is_finite() {
                        return Err(Diag {
                            line: s.line,
                            col: 1,
                            msg: "Non-finite stacked histogram height".into(),
                        });
                    }
                    *height = *total;
                    top = top.max(*total);
                }
            }
        } else if stacked {
            let mut sums =
                vec![[0f64; 2]; categories.as_ref().map_or(0, |c| c.labels.len())];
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
        let horizontal_bars = categories.as_ref().is_some_and(|c| c.on_y);
        let (domain_key, value_key, span, depth) = if horizontal_bars {
            (&ykey, &xkey, h, w)
        } else {
            (&xkey, &ykey, w, h)
        };
        let categorical = categories.is_some();
        let domain = if let Some(categories) = categories {
            categories.axis(span)
        } else {
            self.chart_axis(
                domain_key,
                (!axes_only).then_some([left, right]),
                span,
                false,
            )?
        };
        let values = self.chart_axis(
            value_key,
            (!axes_only).then_some([bottom, top]),
            depth,
            bars,
        )?;
        let size = keys.size("size", &mut self.diags).unwrap_or(11.);
        let color = keys.ink_color("color", palette::text(), &mut self.diags);
        let face = keys.face(&mut self.diags);
        let width = pen_width(&mut keys, 1., &mut self.diags);
        let mut grid = default_grid();
        if let Some(key) = keys.take("grid_style") {
            let mut pen = Keys::new(block(&key)?);
            grid.width = pen_width(&mut pen, grid.width, &mut self.diags);
            if let Some(stroke) = pen.color("stroke", &mut self.diags) {
                grid.stroke = Some(
                    stroke.ok_or_else(|| err(&key, "Grid `stroke` cannot be none"))?,
                );
            }
            self.report_leftovers(&pen);
        }
        self.report_leftovers(&keys);
        let frame = xf.tree_at(xf.apply(P::new(a.x.min(b.x), a.y.min(b.y))));
        let mut plot = Plot {
            compiler: self,
            frame,
            size,
            color,
            face,
            width,
            grid,
            font,
        };
        let mut vertical = false;
        if categorical && !domain.inner {
            let mut end = f32::NEG_INFINITY;
            for (at, label) in &domain.ticks {
                if let Some(name) = label {
                    let m = plot.measure(name);
                    let half = if horizontal_bars {
                        m.up + m.down
                    } else {
                        m.width
                    } * 0.5;
                    if at - half < end {
                        if auto && w / domain.ticks.len() as f32 >= m.up + m.down + 4. {
                            vertical = true;
                            break;
                        }
                        let dimension = if horizontal_bars { "height" } else { "width" };
                        return Err(err(
                            domain_key,
                            format!(
                                "Category labels overlap; increase chart {dimension} or reduce label size"
                            ),
                        ));
                    }
                    end = at + half + 4.;
                }
            }
        }
        let (x, y) = if horizontal_bars {
            (&values, &domain)
        } else {
            (&domain, &values)
        };
        plot.draw(series, &linked, [x, y], stacked, horizontal_bars, vertical)?;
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
    face: Face,
    width: f32,
    grid: Style,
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
            self.face.width(self.font, Cut::Plain, text, self.size),
            self.face,
            self.font,
            self.size,
        )
    }

    fn label(&mut self, p: P, text: &str, anchor: Anchor, m: Measure) {
        let angle = self.frame.radial_degrees();
        let pivot = self.frame.apply(p);
        self.compiler
            .push(self.text_at(pivot, angle, text, anchor, m));
    }

    fn text_at(
        &self,
        pivot: P,
        angle: f32,
        text: &str,
        anchor: Anchor,
        m: Measure,
    ) -> Item {
        let pos = crate::compile::layout::content::turned_text(
            P::new(pivot.x, pivot.y - m.half),
            pivot,
            anchor,
            m.width,
            m.half,
            angle,
        );
        Item::Text {
            pos,
            anchor,
            text: text.into(),
            size: self.size,
            color: self.color,
            face: self.face,
            cut: Cut::Plain,
            rotate: angle,
            text_length: None,
        }
    }

    fn label_ink(&self, at: P, text: &str, anchor: Anchor, m: Measure) -> Bounds {
        item_bounds(&self.text_at(at, 0., text, anchor, m), self.font)
            .unwrap_or(Bounds::point(at))
    }

    fn axis(
        &mut self,
        axis: &Axis,
        cross: f32,
        horizontal: bool,
        vertical: bool,
        clearance: f32,
    ) {
        // Glyphs such as the last letter of "West" can exceed their advance.
        let mut distance = MAJOR_TICK + LABEL_GAP;
        if !axis.inner && clearance > 0. {
            for text in axis.ticks.iter().filter_map(|(_, t)| t.as_deref()) {
                let m = self.measure(text);
                let (anchor, angle, offset) = if vertical {
                    (Anchor::Center, 90., m.width * 0.5)
                } else if horizontal {
                    (Anchor::Center, 0., (m.up + m.down) * 0.5)
                } else {
                    (Anchor::East, 0., 0.)
                };
                let item = self.text_at(P::new(0., 0.), angle, text, anchor, m);
                if let Some(ink) = item_bounds(&item, self.font) {
                    let reach = if horizontal { ink.max.y } else { ink.max.x };
                    distance = distance.max(clearance + reach - offset);
                }
            }
        }
        let point = |a, b| {
            if horizontal {
                P::new(a, b)
            } else {
                P::new(b, a)
            }
        };
        let ink = Style {
            stroke: Some(self.color),
            width: self.width,
            ..Style::default()
        };
        let grid = self.grid;
        let mut end = f32::NEG_INFINITY;
        let mut extent = 0f32;
        for (index, (at, text)) in axis.ticks.iter().enumerate() {
            let at = *at;
            if axis.grid && text.is_some() && at > 0. {
                self.line(vec![point(at, 0.), point(at, cross)], &grid)
            }
            self.line(
                vec![
                    point(at, 0.),
                    point(
                        at,
                        if text.is_some() {
                            -MAJOR_TICK
                        } else {
                            -MAJOR_TICK * 0.5
                        },
                    ),
                ],
                &ink,
            );
            if let Some(text) = text
                && !axis.inner
            {
                let m = self.measure(text);
                let height = m.up + m.down;
                if vertical {
                    self.vertical_label(point(at, -distance - m.width * 0.5), text, m);
                    extent = extent.max(m.width);
                    continue;
                }
                let half = if horizontal { m.width } else { height } * 0.5;
                if at - half >= end {
                    extent = extent.max(if horizontal { height } else { m.width });
                    if horizontal {
                        self.label(
                            point(at, -distance - height * 0.5),
                            text,
                            Anchor::Center,
                            m,
                        )
                    } else {
                        self.label(point(at, -distance), text, Anchor::East, m)
                    }
                    end = at + half + 4.;
                } else if let Some((line, col)) = axis.explicit_at {
                    let dimension = if horizontal { "width" } else { "height" };
                    self.compiler.diags.push(Diag {
                        line,
                        col,
                        msg: format!(
                            "Labels overlap at tick {}. Increase chart {dimension}, \
                             reduce label size or supply fewer ticks",
                            index + 1
                        ),
                    });
                    return;
                }
            }
        }
        self.line(vec![point(0., 0.), point(axis.length, 0.)], &ink);
        if let Some(title) = &axis.title
            && !axis.inner
        {
            let m = self.measure(title);
            let at = point(
                axis.length / 2.,
                -distance - extent - 5. - (m.up + m.down) * 0.5,
            );
            if horizontal {
                self.label(at, title, Anchor::Center, m);
            } else {
                self.vertical_label(at, title, m);
            }
        }
    }

    fn vertical_label(&mut self, at: P, text: &str, m: Measure) {
        let old = self.frame;
        self.frame = Xf::group(at, 90., 1.).then(old);
        self.label(P::new(0., 0.), text, Anchor::Center, m);
        self.frame = old;
    }

    fn marker(
        &mut self,
        p: P,
        mark: &SeriesMark,
        style: &Style,
        index: usize,
    ) -> Result<(), Diag> {
        match mark {
            SeriesMark::Builtin(spec) => {
                let hit = geom::Hit {
                    p: self.frame.apply(p),
                    tangent: (
                        self.frame.cos * self.frame.s,
                        self.frame.sin * self.frame.s,
                    ),
                };
                self.compiler.push(mark::at_point(spec, style, hit, 1.).0);
                Ok(())
            }
            SeriesMark::Circles(disks) => {
                if disks.radius_at(index) > 0. {
                    self.compiler.push(disks.at(self.frame.apply(p), index));
                }
                Ok(())
            }
            SeriesMark::Symbol(symbol) => self.symbol_marker(p, symbol),
        }
    }

    fn linear(&self, q: P) -> P {
        let x = q.x * self.frame.s;
        let y = q.y * self.frame.s;
        P::new(
            x * self.frame.cos - y * self.frame.sin,
            x * self.frame.sin + y * self.frame.cos,
        )
    }

    fn place(&self, center: P, q: P) -> P {
        let offset = self.linear(q);
        P::new(center.x + offset.x, center.y + offset.y)
    }

    fn symbol_marker(&mut self, p: P, symbol: &PreparedSymbol) -> Result<(), Diag> {
        let center = self.frame.apply(p);
        let mut placed = Vec::with_capacity(symbol.items.len());
        for item in &symbol.items {
            let item = match item {
                Item::Circle {
                    center: c,
                    r,
                    style,
                } => Item::Circle {
                    center: self.place(center, *c),
                    r: *r,
                    style: *style,
                },
                Item::Line { pts, closed, style } => Item::Line {
                    pts: pts.iter().map(|q| self.place(center, *q)).collect(),
                    closed: *closed,
                    style: *style,
                },
                _ => {
                    return Err(Diag {
                        line: symbol.line,
                        col: symbol.col,
                        msg: "A custom mark produced an unsupported drawing item".into(),
                    });
                }
            };
            if !item.geometry_is_finite()
                || item_bounds(&item, self.font).is_some_and(|b| !b.is_finite())
            {
                return Err(Diag {
                    line: symbol.line,
                    col: symbol.col,
                    msg: "The placed custom mark geometry exceeds the finite numeric range"
                        .into(),
                });
            }
            placed.push(item);
        }
        for item in placed {
            let source = self.compiler.active_source.clone();
            self.compiler.push_final(item, source);
        }
        Ok(())
    }

    fn legend_bounds(&self, s: &Series) -> Result<Bounds, Diag> {
        let mut item = match s.legend_mark() {
            Some(SeriesMark::Symbol(symbol)) => return Ok(symbol.bounds),
            Some(SeriesMark::Circles(disks)) => disks.at(P::new(0., 0.), 0),
            Some(SeriesMark::Builtin(spec)) => {
                let hit = geom::Hit {
                    p: P::new(0., 0.),
                    tangent: (1., 0.),
                };
                mark::at_point(spec, &s.solid(), hit, 1.).0
            }
            None if s.bars.is_some() || s.tiles.is_some() || s.area.is_some() => {
                Item::Line {
                    pts: vec![
                        P::new(-10., -4.),
                        P::new(10., -4.),
                        P::new(10., 4.),
                        P::new(-10., 4.),
                    ],
                    closed: true,
                    style: s.style,
                }
            }
            None => Item::Line {
                pts: vec![P::new(-10., 0.), P::new(10., 0.)],
                closed: false,
                style: s.legend_style(),
            },
        };
        if let Some(key) = &s.legend_key
            && !visible_paint(&mut item)
        {
            return Err(err(
                key,
                "A series with `legend_key` needs a visible legend sample",
            ));
        }
        Ok(item_bounds(&item, self.font).unwrap_or(Bounds::ORIGIN))
    }

    fn rectangle(&self, x0: f32, x1: f32, y0: f32, y1: f32, style: Style) -> Item {
        let pts = [
            P::new(x0, y0),
            P::new(x1, y0),
            P::new(x1, y1),
            P::new(x0, y1),
        ]
        .into_iter()
        .map(|p| self.frame.apply(p))
        .collect();
        Item::Line {
            pts,
            closed: true,
            style,
        }
    }

    fn block(&mut self, x0: f32, x1: f32, y0: f32, y1: f32, style: Style) {
        self.compiler.push(self.rectangle(x0, x1, y0, y1, style));
    }

    fn draw(
        &mut self,
        mut series: Vec<Series>,
        linked: &BTreeMap<usize, Vec<usize>>,
        [x, y]: [&Axis; 2],
        stacked: bool,
        horizontal_bars: bool,
        vertical: bool,
    ) -> Result<(), Diag> {
        let groups = series
            .iter()
            .filter(|s| s.bars.as_ref().is_some_and(Vec::is_empty))
            .count();
        let mut group = 0;
        let domain = if horizontal_bars { y } else { x };
        let position = |s: &Series| Position {
            domain,
            values: if horizontal_bars { x } else { y },
            horizontal: horizontal_bars,
            dodge: s.dodge,
        };
        let mut labels = Vec::new();
        for (index, s) in series.iter_mut().enumerate() {
            if s.bars.as_ref().is_some_and(Vec::is_empty) {
                s.dodge.get_or_insert(Dodge {
                    index: group,
                    count: if stacked { 1 } else { groups },
                });
                if !stacked {
                    group += 1;
                }
            }
            self.data_labels(s, index, &position(s), &mut labels)?;
        }
        if let Some(issue) = position::overlap(&labels, &series) {
            self.compiler.label_overlaps.push(issue);
        }
        // Leave the tick marks and grid at the original data coordinates.
        let (mut bottom, mut west) = (0_f32, 0_f32);
        for label in &labels {
            let b = label.bounds;
            if b.max.x >= 0. && b.min.x <= x.length {
                bottom = bottom.max(LABEL_GAP - b.min.y);
            }
            if b.max.y >= 0. && b.min.y <= y.length {
                west = west.max(LABEL_GAP - b.min.x);
            }
        }
        self.axis(x, y.length, true, vertical, bottom);
        self.axis(y, x.length, false, false, west);

        let mut half_heights = Vec::new();
        let (mut max_left, mut max_right) = (10f32, 10f32);
        let mut expand = !linked.is_empty();
        if series.iter().any(Series::has_legend_sample) {
            half_heights.reserve(series.len());
            // All samples share an origin. The column uses every contributor's
            // horizontal reach, but only samples in one row share its height.
            for s in &series {
                if !s.has_legend_sample() {
                    half_heights.push(0.);
                    continue;
                }
                let b = self.legend_bounds(s)?;
                max_left = max_left.max(-b.min.x);
                max_right = max_right.max(b.max.x);
                half_heights.push(b.max.y.max(-b.min.y));
                // Small ordinary samples fit the original column and its 6px gap.
                expand |= max_left.max(max_right) >= 16.
                    || matches!(
                        s.mark,
                        Some(SeriesMark::Symbol(_) | SeriesMark::Circles(_))
                    );
            }
        }
        let mut left = x.length + 16.;
        let mut legend_rows = Vec::new();
        let mut legend_top = y.length;
        for (index, s) in series.iter().enumerate() {
            let Some(label) = &s.legend else { continue };
            let members = linked
                .get(&index)
                .map_or(std::slice::from_ref(&index), Vec::as_slice);
            let m = self.measure(word(label)?);
            let mut half = ((m.up + m.down) * 0.5).max(5.);
            for &i in members {
                half = half.max(half_heights[i]);
            }
            let row = 2. * half + 6.;
            legend_rows.push((legend_top - row * 0.5, m));
            legend_top -= row;
        }
        for label in &labels {
            let b = label.bounds;
            if b.max.y >= legend_top && b.min.y <= y.length {
                left = left
                    .max(b.max.x + LABEL_GAP + if expand { 0. } else { max_left - 10. });
            }
        }
        let mut legend_rows = legend_rows.into_iter();
        let mut labels = labels.into_iter().peekable();
        let sample_x = left + if expand { max_left } else { 10. };
        // Preserve the original floating point addition order for ordinary keys.
        let (x0, x1, label_x) = if expand {
            (sample_x - 10., sample_x + 10., sample_x + max_right + 6.)
        } else {
            (left, left + 20., left + 26.)
        };
        let chart_source = self.compiler.active_source.clone();
        let windowed = x.windowed || y.windowed;
        let defer_guides = windowed || series.iter().any(|s| s.labels.is_some());
        let start = self.compiler.items.len();
        let mut guides = Vec::new();
        let mut guide_sources = Vec::new();
        for index in 0..series.len() {
            // A later row can still need this series' pen and mark, but
            // release the input points as soon as the data layer is drawn.
            let points = std::mem::take(&mut series[index].points);
            let disk_batch = if series[index].batch
                && let Some(SeriesMark::Circles(disks)) = &mut series[index].mark
            {
                Some(Box::new(crate::ir::Disks {
                    radius: disks.radius,
                    radii: disks.radii.take(),
                    colors: disks.colors.take(),
                    style: disks.style,
                }))
            } else {
                None
            };
            let s = &series[index];
            let pos = position(s);
            if defer_guides || s.legend_key.is_some() {
                self.compiler.set_source_line(s.line);
            }
            let solid = s.solid();
            // Like PGF plot stream jumps, a break starts a fresh path, not a new legend.
            if let Some(tile) = &s.tiles {
                for (i, &(x0, hi, lo)) in points.iter().enumerate() {
                    let (Some((l, r)), Some((b, t))) =
                        (x.interval(x0, tile.upper[i]), y.interval(lo, hi))
                    else {
                        continue;
                    };
                    if l >= r || b >= t {
                        if x.outside(x0, tile.upper[i]) || y.outside(lo, hi) {
                            continue;
                        }
                        return Err(Diag {
                            line: s.line,
                            col: 1,
                            msg: format!(
                                "Tile edges coincide after projection at data row {}",
                                i + 1
                            ),
                        });
                    }
                    let mut style = s.style;
                    if let Some(colors) = &tile.colors {
                        style.fill = Some(Paint::Solid(colors[i]));
                    }
                    self.block(l, r, b, t, style);
                }
            } else if let Some(edges) = &s.bars {
                for (i, &(a, b, base)) in points.iter().enumerate() {
                    if b == base {
                        continue;
                    }
                    let Some((start, end)) = pos.values.interval(base, b) else {
                        continue;
                    };
                    let (l, r) = if edges.is_empty() {
                        pos.dodge.expect("categorical bar slot").bounds(domain, a)
                    } else {
                        let Some((left, right)) = x.interval(a, edges[i]) else {
                            continue;
                        };
                        if left >= right {
                            if pos.values.outside(base, b) {
                                continue;
                            }
                            return Err(Diag {
                                line: s.line,
                                col: 1,
                                msg: format!(
                                    "Histogram edges coincide after projection at data row {}",
                                    i + 1
                                ),
                            });
                        }
                        (left, right)
                    };
                    if horizontal_bars {
                        self.block(start, end, y.length - r, y.length - l, s.style);
                    } else {
                        self.block(l, r, start, end, s.style);
                    }
                }
            } else if let Some(area) = s.area {
                self.area(area, s, &points, &pos)?;
            } else if let Some(mut disks) = disk_batch {
                let mut centers = Vec::with_capacity(points.len());
                for (i, &(a, b, _)) in points.iter().enumerate() {
                    let r = disks.radius_at(i);
                    if r == 0. {
                        continue;
                    }
                    if let Some(rs) = &mut disks.radii {
                        rs[centers.len()] = r;
                    }
                    if let Some(cs) = &mut disks.colors {
                        cs[centers.len()] = cs[i];
                    }
                    centers.push(self.frame.apply(P::new(x.map(a), y.map(b))));
                }
                if let Some(rs) = &mut disks.radii {
                    rs.truncate(centers.len());
                }
                if let Some(cs) = &mut disks.colors {
                    cs.truncate(centers.len());
                }
                if !centers.is_empty() {
                    self.compiler
                        .push(Item::Markers(Box::new(crate::ir::Markers {
                            centers,
                            raster: s.raster,
                            mark: crate::ir::MarkerKind::Circles(disks),
                        })));
                }
            } else if s.batch
                && let Some(SeriesMark::Builtin(spec)) = &s.mark
            {
                let centers = points
                    .iter()
                    .map(|&(a, b, _)| self.frame.apply(P::new(x.map(a), y.map(b))))
                    .collect();
                self.compiler
                    .push(Item::Markers(Box::new(crate::ir::Markers {
                        centers,
                        raster: s.raster,
                        mark: crate::ir::MarkerKind::Outline(Box::new(mark::prepare(
                            spec,
                            &solid,
                            (
                                self.frame.cos * self.frame.s,
                                self.frame.sin * self.frame.s,
                            ),
                            1.,
                        ))),
                    })));
            } else {
                let mut row = 0;
                for run in runs(&points, s.gap) {
                    let far = pos.distant(s, run);
                    if far.is_none()
                        && let Some(color) = s.band
                    {
                        let edge = |&(a, b, e): &Sample, sign: f64| {
                            self.frame.apply(P::new(pos.center(a), y.map(b + sign * e)))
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
                        row += 1;
                        let center = pos.center(a);
                        let p = pos.point(center, pos.values.map(b));
                        if (e > 0. || s.intervals.is_some()) && s.band.is_none() {
                            let ends = s.endpoints(row - 1, b, e);
                            if ends.0 < ends.1 {
                                self.error_bar(&pos, center, ends, &solid);
                            }
                        }
                        if far.is_some() {
                            continue;
                        }
                        if let Some(mark) = &s.mark
                            && (s.scatter || run.len() == 1)
                        {
                            self.marker(p, mark, &solid, row - 1)?
                        } else {
                            s.interpolation.append(&mut pts, p, row)?;
                        }
                    }
                    if let Some(i) = far {
                        self.zoom_run(s, run, &pos, row - run.len(), i)?;
                    } else if matches!(s.interpolation, Interpolation::Monotone { .. })
                        && pts.len() > 2
                    {
                        self.monotone(&pts, s.style);
                    } else if !pts.is_empty() {
                        self.line(pts, &s.style)
                    }
                }
            }
            let data_end = self.compiler.items.len();
            if let Some(texts) = &s.labels {
                while let Some(label) = labels.next_if(|l| l.series == index) {
                    self.label(label.at, &texts[label.row], label.anchor, label.measure);
                }
            }
            if let Some(label) = &s.legend {
                let members = linked
                    .get(&index)
                    .map_or(std::slice::from_ref(&index), Vec::as_slice);
                let text = word(label)?;
                let (center, m) = legend_rows.next().expect("measured legend row");
                for &i in members {
                    let sample = &series[i];
                    if sample.legend_key.is_some() {
                        self.compiler.set_source_line(sample.line);
                    }
                    if sample.bars.is_some()
                        || sample.tiles.is_some()
                        || sample.area.is_some()
                    {
                        self.block(x0, x1, center - 4., center + 4., sample.style);
                    } else if let Some(mark) = sample.legend_mark() {
                        self.marker(P::new(sample_x, center), mark, &sample.solid(), 0)?;
                    } else {
                        self.line(
                            vec![P::new(x0, center), P::new(x1, center)],
                            &sample.legend_style(),
                        );
                    }
                }
                if s.legend_key.is_some() {
                    self.compiler.set_source_line(label.line);
                }
                self.label(P::new(label_x, center), text, Anchor::West, m);
            }
            // Keep labels above all data, including later stacked segments.
            // Without labels or a window, preserve the original legend order.
            if defer_guides && self.compiler.items.len() != data_end {
                guides.extend(self.compiler.items.drain(data_end..));
                if let Some(sources) = &mut self.compiler.item_sources {
                    guide_sources.extend(sources.drain(data_end..));
                }
            }
            if defer_guides || s.legend_key.is_some() {
                self.compiler.active_source = chart_source.clone();
            }
        }
        if windowed && self.compiler.items.len() > start {
            let region = self.rectangle(
                0.,
                x.length,
                0.,
                y.length,
                Style {
                    stroke: None,
                    fill: Some(Paint::Solid(self.color)),
                    ..Style::default()
                },
            );
            self.compiler.fold_clip(start, region, chart_source);
        }
        if defer_guides {
            self.compiler.items.extend(guides);
            if let Some(sources) = &mut self.compiler.item_sources {
                sources.extend(guide_sources);
            }
        }
        Ok(())
    }
}

#[test]
fn linked_custom_samples_count_even_when_another_series_supplies_the_label() {
    let program = crate::parse::parse_subset(
        r#"group([circle([0,0],3),line([-2,0],[2,0]),
            circle([0,0],9,fill=alpha("warm",0))]) as @mark;
        draw chart([0,0],[200,100])
            | scatter(x=[1,2],y=[1,2],mark=@mark,legend_key=["run","a"])
            | line(x=[1,2],y=[1,2],legend="A",legend_key=["run","a"])
            | scatter(x=[1],y=[2],mark=@mark);"#,
    )
    .unwrap();
    let mut compiler = Compiler::default();
    compiler.emit_all(&program, Xf::IDENTITY, Font::builtin());
    assert!(compiler.diags.is_empty(), "{:?}", compiler.diags);
    // Two visible items per placement, three points and one sample.
    assert_eq!(compiler.symbol_items, 8);
    assert_eq!(
        compiler
            .items
            .iter()
            .filter(|i| matches!(i, Item::Circle { .. }))
            .count(),
        4
    );
}
