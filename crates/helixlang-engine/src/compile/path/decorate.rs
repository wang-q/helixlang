//! Item-level decorations: shadows, shortened ends, zigzags.

use crate::ast::{Diag, Key, Value};
use crate::compile::Compiler;
use crate::compile::layout::bounds::item_bounds;
use crate::compile::resolve::coords::{Corners, Xf};
use crate::compile::style::{SHADOW_GREY, ZIGZAG_AMP, ZIGZAG_SEG};
use crate::font::Font;
use crate::ir::{Arrow, Item, P, Paint, Seg, Style, Subpath};
use crate::{geom, tips};

/// Moves one of the items a sub-layout produced into the statement's frame.
///
/// `tree` only emits lines and text; anything else would mean a sub-layout grew
/// a new kind of output without this function being told, so it is passed
/// through untouched rather than silently mangled.
pub(in crate::compile) fn mapped(item: Item, xf: Xf, text_angle: f32) -> Item {
    match item {
        Item::Line { pts, closed, style } => Item::Line {
            pts: pts.into_iter().map(|p| xf.apply(p)).collect(),
            closed,
            style,
        },
        Item::Text {
            pos,
            anchor,
            text,
            size,
            color,
            face,
            cut,
            rotate,
            text_length,
        } => Item::Text {
            pos: xf.apply(pos),
            anchor,
            text,
            size,
            color,
            face,
            cut,
            rotate: rotate + text_angle,
            text_length,
        },
        other => other,
    }
}

/// Widens the gaps of a dash pattern so that the pattern fills the path.
///
/// TikZ's `dash expand off` (`tikz.code.tex:154-186`): the dashes keep the
/// length they were written with and the gaps take up the slack, so the last
/// dash is a whole one instead of one cut short by the end of the path. `len`
/// is the path's own length, before the tips are given their share. Both the
/// pattern and the phase come out changed — the pattern starts one dash in —
/// and both are what the writer hands to SVG, so nothing downstream has to
/// know the key was written.
pub(in crate::compile) fn stretched(item: &mut Item, len: f32) {
    let Some(style) = item.style_mut() else {
        return;
    };
    if !style.dashexpand {
        return;
    }
    let Some(dash) = style.dash else {
        return;
    };
    if let Some((dash, phase)) = dash.stretched(len, style.dashphase) {
        style.dash = Some(dash);
        style.dashphase = phase;
    }
}

/// The copy a `shadow` draws under a shape, or `None` when nothing casts one.
///
/// TikZ's `circular drop shadow` is a preaction: the path is walked again, grown
/// about the middle of its own bounding box, shifted down and to the right, and
/// filled with half grey that fades out towards the box's edge
/// (`libraries/tikzlibraryshadows.code.tex:69-81`). The growth and the shift are
/// the whole of the geometry, and both are about the box the path covers, not
/// about a centre the shape was drawn around — which is why a zigzagged circle
/// casts a shadow of the zigzag.
///
/// The face is only read to measure text, and a run of text carries no style to
/// cast a shadow with, so the built-in one answers every question asked here.
pub(in crate::compile) fn shadow_copy(item: &Item) -> Option<Item> {
    let scale = item.style()?.shadow?;
    let b = item_bounds(item, Font::builtin())?;
    let c = P::new((b.min.x + b.max.x) / 2.0, (b.min.y + b.max.y) / 2.0);
    // `.3ex` each way, down and right: the values inside `circular drop shadow`,
    // measured in the default face at the default size.
    let nudge = 0.3 * Font::builtin().x_height() * 12.0;
    let at = |p: P| {
        P::new(
            c.x + (p.x - c.x) * scale + nudge,
            c.y + (p.y - c.y) * scale - nudge,
        )
    };
    let style = Style {
        fill: Some(Paint::Fade(SHADOW_GREY)),
        fillrule: item.style()?.fillrule,
        ..Style::default()
    };
    Some(match item {
        Item::Line { pts, closed, .. } => Item::Line {
            pts: pts.iter().map(|p| at(*p)).collect(),
            closed: *closed,
            style,
        },
        Item::Curve { p0, c1, c2, p3, .. } => Item::Curve {
            p0: at(*p0),
            c1: at(*c1),
            c2: at(*c2),
            p3: at(*p3),
            style,
        },
        // A uniform growth keeps an arc an arc: its centre moves, its radius
        // grows, and the two angles are angles.
        Item::Arc {
            center,
            r,
            from,
            to,
            ..
        } => Item::Arc {
            center: at(*center),
            r: r * scale,
            from: *from,
            to: *to,
            style,
        },
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            ..
        } => Item::Wedge {
            center: at(*center),
            inner: inner * scale,
            outer: outer * scale,
            from: *from,
            to: *to,
            style,
        },
        Item::Rect {
            min, max, radius, ..
        } => Item::Rect {
            min: at(*min),
            max: at(*max),
            radius: radius * scale,
            style,
        },
        Item::Path { subpaths, .. } => Item::Path {
            subpaths: subpaths
                .iter()
                .map(|sub| Subpath {
                    start: at(sub.start),
                    segs: sub
                        .segs
                        .iter()
                        .map(|seg| match seg {
                            Seg::Line(to) => Seg::Line(at(*to)),
                            Seg::Curve { c1, c2, to } => Seg::Curve {
                                c1: at(*c1),
                                c2: at(*c2),
                                to: at(*to),
                            },
                        })
                        .collect(),
                    closed: sub.closed,
                })
                .collect(),
            style,
        },
        Item::Circle { center, r, .. } => Item::Circle {
            center: at(*center),
            r: r * scale,
            style,
        },
        Item::Ellipse { center, rx, ry, .. } => Item::Ellipse {
            center: at(*center),
            rx: rx * scale,
            ry: ry * scale,
            style,
        },
        // Everything else draws no path: `Item::style` has already turned away
        // the runs of text and the clips, and a point is a place, not a shape.
        Item::Text { .. }
        | Item::Math { .. }
        | Item::Point { .. }
        | Item::Markers(_)
        | Item::Opacity { .. }
        | Item::Clip { .. } => {
            return None;
        }
    })
}

/// Replaces a path with the saw-tooth `zigzag` would put in its place.
///
/// The decoration is not a second drawing laid over the first: TikZ hands the
/// decorated path to the renderer in place of the original, so the stroke, the
/// paint and the tips all land on the teeth. That is why this turns the item
/// into a `Line` of the walked points and keeps the style, rather than emitting
/// a second item. A path of no length keeps its own geometry: there is no
/// direction along it for a tooth to stand on.
pub(in crate::compile) fn zigzagged(item: Item) -> Item {
    let Some(style) = item.style() else {
        return item;
    };
    if !style.zigzag {
        return item;
    }
    let Some(path) = geom::resolve(&item) else {
        return item;
    };
    let Some(pts) = geom::zigzag(&path, ZIGZAG_SEG, ZIGZAG_AMP) else {
        return item;
    };
    Item::Line {
        pts,
        closed: path.closed,
        style: style.clone(),
    }
}

/// Shortens a path by the distances its tips require.
///
/// Filled and open tips both reserve room for their ink. Curved ends follow
/// the original curve unless `quick` requests a tangent displacement; arcs
/// always stay on their circle. `push_open_path` checks the cut limits before
/// this transformation, rejecting cuts beyond an endpoint segment or overlap.
pub(in crate::compile) fn shortened(mut item: Item, wavelength: Option<f32>) -> Item {
    // The path's own length, before the tips are given their share: that is
    // the length TikZ measures the dash pattern against, so a dashed line
    // wearing a tip keeps the pattern it would have had without one.
    let len = geom::resolve(&item).map_or(0.0, |p| geom::length(&p));
    stretched(&mut item, len);
    let (style, closed) = match &item {
        Item::Line { style, closed, .. } => (style, *closed),
        Item::Curve { style, .. } => (style, false),
        Item::Arc { style, .. } => (style, false),
        Item::Path { style, subpaths } => (style, subpaths.iter().any(|s| s.closed)),
        _ => return item,
    };
    if closed || matches!(style.arrow, Arrow::No) {
        return item;
    }
    // A path with no length has nothing to give up — cutting it would only move
    // an arc's angles — and `tips` can drop the heads altogether; either way
    // the geometry stays exactly as written.
    if len <= 0.0 || !style.heads_drawn(len) {
        return item;
    }
    let (start, end) = tips::shortening(&style.heads, style.arrow, style.width);
    if start <= 0.0 && end <= 0.0 {
        return item;
    }
    // Two ways to give up the last few pixels. Following the curve leaves a
    // piece of the same cubic, which is what the tips are measured against and
    // what every curved end here did before `quick` was read: it is the
    // `bending` library's way (`pgfmanual-en-tikz-arrows.tex:1155-1160`).
    // Along the tangent is TikZ's cheaper one, and it does reshape the rest of
    // the curve — the manual calls that "much sharper curvature near its end"
    // (`:1093-1113`). A sampled wave also uses its end tangent by default.
    let quick_start = style.heads.cuts_quickly(Arrow::Start);
    let quick_end = style.heads.cuts_quickly(Arrow::End);
    match &mut item {
        Item::Line { pts, style, .. } => {
            if let Some(period) = wavelength
                && !style.zigzag
                && pts.len() > 2
            {
                let lead = |side, cut: f32| {
                    if cut > 0.0 && style.heads.cuts_quickly(side) {
                        let (heads, _) = style.heads.list(side, style.width);
                        heads[0].length.max(cut)
                    } else {
                        0.0
                    }
                };
                geom::ease_wave_ends(
                    pts,
                    period,
                    lead(Arrow::Start, start),
                    lead(Arrow::End, end),
                );
            }
            if end > 0.0 {
                cut_polyline_end(pts, end, quick_end);
            }
            if start > 0.0 {
                pts.reverse();
                cut_polyline_end(pts, start, quick_start);
                pts.reverse();
            }
        }
        Item::Curve { p0, c1, c2, p3, .. } => {
            let (mut a, mut b, mut c, mut d) = (*p0, *c1, *c2, *p3);
            if end > 0.0 {
                if quick_end {
                    // The end slides back along the line to the second support
                    // point, which is the tangent at the end; the supports stay
                    // where they were, so the tangent keeps its direction and
                    // the curve inside them bends a little more.
                    d = towards(d, c, end);
                } else {
                    (a, b, c, d) = geom::sub_cubic(a, b, c, d, end, true);
                }
            }
            if start > 0.0 {
                if quick_start {
                    a = towards(a, b, start);
                } else {
                    (a, b, c, d) = geom::sub_cubic(a, b, c, d, start, false);
                }
            }
            *p0 = a;
            *c1 = b;
            *c2 = c;
            *p3 = d;
        }
        Item::Arc {
            r,
            from,
            to,
            style: arc_style,
            ..
        } => {
            // An arc's end can only move along the circle it is already on, so
            // there is no tangent to slide it down: a `quick` here cuts the way
            // it always did, and the writer is told so by the flag going away.
            arc_style.heads.quick_start = false;
            arc_style.heads.quick_end = false;
            if *r > 0.0 {
                let sign = if *to < *from { -1.0 } else { 1.0 };
                if start > 0.0 {
                    *from += sign * (start / *r).to_degrees();
                }
                if end > 0.0 {
                    *to -= sign * (end / *r).to_degrees();
                }
                // An arc that swallows itself would be drawn backwards; leave a
                // thousandth of a degree rather than flip the sweep.
                if (*to - *from).abs() < 1e-3 {
                    *to = *from + sign * 1e-3;
                }
            }
        }
        Item::Path { subpaths, .. } => {
            let n = subpaths.len();
            if n == 0 {
                return item;
            }
            if end > 0.0 {
                let last = &mut subpaths[n - 1];
                let segs = last.segs.len();
                if segs > 0 {
                    let prev = if segs >= 2 {
                        seg_end(&last.start, &last.segs[segs - 2])
                    } else {
                        last.start
                    };
                    cut_end(&mut last.segs[segs - 1], prev, end, quick_end);
                }
            }
            if start > 0.0 {
                let first = &mut subpaths[0];
                if !first.segs.is_empty() {
                    let first_end = seg_end(&first.start, &first.segs[0]);
                    first.start = cut_start(
                        first.start,
                        &mut first.segs[0],
                        first_end,
                        start,
                        quick_start,
                    );
                }
            }
        }
        _ => {}
    }
    item
}

/// Where a segment ends, given where it starts.
pub(in crate::compile) fn seg_end(_from: &P, seg: &Seg) -> P {
    match seg {
        Seg::Line(to) => *to,
        Seg::Curve { to, .. } => *to,
    }
}

/// The point `d` along the ray from `from` through `towards`.
pub(in crate::compile) fn towards(from: P, towards: P, d: f32) -> P {
    let (dx, dy) = (towards.x - from.x, towards.y - from.y);
    let len = dx.hypot(dy);
    if len < 1e-6 {
        return from;
    }
    P::new(from.x + dx / len * d, from.y + dy / len * d)
}

/// Shorten along the polyline or, for `quick`, along its last nonzero tangent.
fn cut_polyline_end(pts: &mut Vec<P>, mut d: f32, quick: bool) {
    while pts.len() > 2 {
        let last = pts.len() - 1;
        let (a, b) = (pts[last - 1], pts[last]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = dx.hypot(dy);
        if d < len {
            break;
        }
        if quick && len >= 1e-6 {
            // Moving only b past a would reverse the arrow. Remove the vertices
            // overtaken along the tangent, stopping at a change of direction.
            let end = towards(b, a, d);
            let along = |p: P| ((p.x - end.x) * dx + (p.y - end.y) * dy) / len;
            let mut i = last - 1;
            while i > 1
                && along(pts[i - 1]) >= 0.0
                && (pts[i - 1] == pts[i] || along(pts[i - 1]) < along(pts[i]))
            {
                i -= 1;
            }
            // Preserve a final step on the original tangent. Keep it inside
            // the remaining span if the preceding vertex lies behind the cut.
            let gap = -along(pts[i - 1]);
            let step = if gap > 0.0 { len.min(gap / 2.0) } else { len };
            pts.truncate(i);
            pts.push(towards(b, a, d + step));
            pts.push(end);
            return;
        }
        d -= len;
        pts.pop();
    }
    let last = pts.len() - 1;
    pts[last] = towards(pts[last], pts[last - 1], d);
}

/// Pulls a path segment's end back by `d`, keeping its end tangent.
///
/// The end follows the curve unless `quick` says to slide it along the tangent,
/// which is the same two answers a lone cubic gets above.
pub(in crate::compile) fn cut_end(seg: &mut Seg, prev: P, d: f32, quick: bool) {
    match seg {
        Seg::Line(to) => *to = towards(*to, prev, d),
        Seg::Curve { c1, c2, to } => {
            if quick {
                *to = towards(*to, *c2, d);
                return;
            }
            let (_, b, c, e) = geom::sub_cubic(prev, *c1, *c2, *to, d, true);
            *c1 = b;
            *c2 = c;
            *to = e;
        }
    }
}

/// The same at the start of the path, which is the item's own point.
pub(in crate::compile) fn cut_start(
    p: P,
    seg: &mut Seg,
    to: P,
    d: f32,
    quick: bool,
) -> P {
    match seg {
        Seg::Line(..) => towards(p, to, d),
        Seg::Curve { c1, c2, .. } => {
            if quick {
                return towards(p, *c1, d);
            }
            let (a, b, c, _) = geom::sub_cubic(p, *c1, *c2, to, d, false);
            *c1 = b;
            *c2 = c;
            a
        }
    }
}

impl Compiler<'_> {
    /// Resolves one coordinate. `line` is the statement it came from: a missing
    /// name is reported there, not at a made-up position.
    /// TikZ trims every path that names a node to that node's border, so
    /// `line("a","b")` joins two shapes rather than their middles.
    ///
    /// Only the two ends are trimmed: a shape in the middle of a path would need
    /// both directions satisfied (TikZ bisects them), and no figure has asked
    /// for that yet. An anchored coordinate — `anchor("a","west")` — is a point the author
    /// chose, so it is left where it was put.
    /// A `line` carrying `wave`: PGF's snake.
    ///
    /// Only an open, two-point `line` is a chord to walk. A polyline would need
    /// the decoration to follow its own arc length, and a closed one has no ends
    /// for the head to aim at — both say so instead of drawing something close.
    pub(in crate::compile) fn waved(
        &mut self,
        pts: Vec<P>,
        amp: f32,
        len: f32,
        closed: bool,
        corner: &Corners,
        line: u32,
    ) -> Vec<P> {
        let gripe = if closed {
            Some("A closed `line` has no ends for `wave`: `wave` needs an open line with distinct endpoints".to_string())
        } else if pts.len() != 2 {
            Some(format!(
                "`wave` decorates a single straight segment: this `line` has {} points; split it into two-point lines first",
                pts.len()
            ))
        } else if corner.asked() {
            Some(
                "`wave` and `corner` cannot be combined: a wavy line bends everywhere, so there are no straight edges to round"
                    .to_string(),
            )
        } else {
            None
        };
        if let Some(msg) = gripe {
            self.diags.push(Diag { line, col: 1, msg });
            return pts;
        }
        match geom::wave(pts[0], pts[1], amp, len) {
            Ok(waved) => waved,
            Err(geom::NoWave::NotAPositivePeriod) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`wave` requires two positive numbers (amplitude, wavelength); got `{amp},{len}`"
                    ),
                });
                pts
            }
            Err(geom::NoWave::NonFinite) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "The endpoints, amplitude, wavelength, and result of `wave` must all be finite"
                        .to_string(),
                });
                pts
            }
            Err(geom::NoWave::TooFine) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`wave` wavelength is too fine for the line length: wavelength `{len}` would produce more than 100,000 samples on this line"
                    ),
                });
                pts
            }
        }
    }
}

/// Read the decoration as a single style value, so a local pattern replaces
/// the whole inherited pattern, including the choice of pitch.
fn pattern(value: Option<&Value>) -> Result<geom::Pattern, String> {
    let Some(Value::Keys(options)) = value else {
        return Err(
            "expected options such as `options(wave=true, amplitude=3, segments=6)`"
                .into(),
        );
    };
    let mut kind = None;
    let mut amplitudes = None;
    let mut pitch = None;
    let (mut start, mut stop, mut connect) = (0.0, 1.0, true);
    for (i, key) in options.iter().enumerate() {
        let name = key.name.as_str();
        if options[..i].iter().any(|prev| prev.name == name) {
            return Err(format!("duplicate option `{name}`"));
        }
        let value = key.value.as_ref();
        let number = || match value {
            Some(Value::Num(n)) if (*n as f32).is_finite() => Ok(*n as f32),
            _ => Err(format!("`{name}` requires a finite number")),
        };
        match name {
            "wave" | "zigzag" | "square" | "coil" => {
                if !key.enabled() {
                    continue;
                }
                if kind.is_some() || value.is_some() {
                    return Err(
                        "choose one of `wave=true`, `zigzag=true`, `square=true` or `coil=true`"
                            .into(),
                    );
                }
                kind = Some(match name {
                    "wave" => geom::PatternKind::Wave,
                    "square" => geom::PatternKind::Square,
                    "coil" => geom::PatternKind::Coil,
                    _ => geom::PatternKind::Zigzag,
                });
            }
            "amplitude" => {
                amplitudes = value.and_then(crate::compile::resolve::coords::numbers_of);
                if amplitudes.as_ref().is_none_or(|a| {
                    a.is_empty() || a.iter().any(|v| !v.is_finite() || *v <= 0.0)
                }) {
                    return Err("`amplitude` requires positive finite numbers".into());
                }
            }
            "segments" | "step" if pitch.is_some() => {
                return Err("choose either `segments` or `step`".into());
            }
            "segments" => {
                let Some(Value::Num(n)) = value else {
                    return Err("`segments` requires a positive integer".into());
                };
                if *n < 1.0 || n.fract() != 0.0 {
                    return Err("`segments` requires a positive integer".into());
                }
                pitch = Some(geom::Pitch::Count(*n as usize));
            }
            "step" => {
                let len = number()?;
                if len <= 0.0 {
                    return Err("`step` must be positive".into());
                }
                pitch = Some(geom::Pitch::Length(len));
            }
            "start" => start = number()?,
            "stop" => stop = number()?,
            "rest" => match value {
                Some(Value::Ident(word)) if word == "line" => connect = true,
                Some(Value::Ident(word)) if word == "none" => connect = false,
                _ => return Err("`rest` requires `line` or `none`".into()),
            },
            _ => return Err(format!("unknown option `{name}`")),
        }
    }
    if start < 0.0 || stop > 1.0 || start >= stop {
        return Err("expected 0 <= start < stop <= 1".into());
    }
    Ok(geom::Pattern {
        kind: kind.ok_or("choose `wave`, `zigzag`, `square` or `coil`")?,
        amplitudes: amplitudes.ok_or("missing `amplitude`")?,
        pitch: pitch.ok_or("missing `segments` or `step`")?,
        start,
        stop,
        connect,
    })
}

pub(in crate::compile) fn decorated(item: &Item, key: &Key) -> Result<Item, String> {
    let pattern = pattern(key.value.as_ref())?;
    let path = geom::resolve(item).ok_or("expected a nonempty path")?;
    let style = item.style().expect("stroke has a style").clone();
    Ok(pattern.sample(&path, style)?)
}
