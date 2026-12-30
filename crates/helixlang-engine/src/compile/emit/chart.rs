//! Data visualization in a local plot rectangle.
mod area;
mod axis;
mod interpolate;
mod mapping;
mod plot;
mod position;
mod series;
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
use axis::axis_title;
use position::{Dodge, Groups, Position};
use series::{array, column};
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
            ..self.style.clone()
        }
    }

    fn solid(&self) -> Style {
        Style {
            dash: None,
            ..self.legend_style()
        }
    }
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

impl Compiler<'_> {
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
        self.usage.symbol_items = self.usage.symbol_items.checked_add(symbols).ok_or_else(|| Diag {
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
    assert_eq!(compiler.usage.symbol_items, 8);
    assert_eq!(
        compiler
            .items
            .iter()
            .filter(|i| matches!(i, Item::Circle { .. }))
            .count(),
        4
    );
}
