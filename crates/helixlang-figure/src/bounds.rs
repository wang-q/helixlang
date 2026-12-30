//! Extents and construction of figures from resolved items and font metrics.

mod pen;

use crate::font::{self, Face, Font};
use crate::ir::{Anchor, Arrow, Bounds, Figure, Item, MathBox, P, Seg, Style, Tip};
use crate::{geom, tips};
use pen::Outline;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A figure from items a caller built itself, bounded the way the parser bounds
/// a file's.
///
/// The bounds are not decoration: the SVG writer makes its `viewBox` from them,
/// and a reader that fits the figure into a slot needs them too. Going through
/// the same pass means a drawn figure and a parsed one are the same kind of
/// object, which is the point of having the IR in the first place.
///
/// This only measures the supplied items; it does not run the source compiler's
/// validation or transformations. The caller must supply valid, resolved IR.
pub fn figure_of(items: Vec<Item>) -> Figure {
    figure_of_with(items, Font::builtin())
}

/// [`figure_of`] using `font` for UI text metrics and retaining it for writers.
/// Serif and mono retain their built-in metrics, as in `compile_with_font`.
pub fn figure_of_with(items: Vec<Item>, font: &Font) -> Figure {
    let bounds = bounds_of(&items, font).unwrap_or(Bounds::point(P::new(0.0, 0.0)));
    Figure {
        items,
        names: BTreeMap::new(),
        bounds,
        splits: Vec::new(),
        // Items a caller built itself have no page behind them, so there is
        // nothing to read back.
        bindings: BTreeMap::new(),
        font: Arc::new(font.clone()),
    }
}

pub fn anchor_span(x: f32, w: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + w),
        Anchor::Center => (x - w * 0.5, x + w * 0.5),
        Anchor::East => (x - w, x),
    }
}

/// A measured box relative to its baseline. Keep the font's own order of
/// operations for the center so pixel rounding agrees with the writers.
#[derive(Clone, Copy)]
pub struct Measure {
    pub width: f32,
    pub up: f32,
    pub down: f32,
    pub half: f32,
}

impl Measure {
    pub fn text(width: f32, face: Face, font: &Font, size: f32) -> Self {
        Self {
            width,
            up: face.ascent(font) * size,
            down: face.descent(font) * size,
            half: face.half(font) * size,
        }
    }

    pub fn formula(m: MathBox) -> Self {
        Self {
            width: m.width,
            up: m.ascent,
            down: m.descent,
            half: (m.ascent - m.descent) * 0.5,
        }
    }
}

/// The box a turned run covers: its four corners swung about its own middle.
///
/// A run turns in place (`rotate` pivots on the middle of the box), so the box
/// is the same box, seen at an angle. The box a reader can draw a frame around
/// is the axis-aligned one that holds it.
pub fn turned(b: Bounds, degrees: f32) -> Bounds {
    if degrees == 0.0 {
        return b;
    }
    let middle = P::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
    turned_about(b, degrees, middle)
}

/// Glyph overhangs use the layout frame's pivot, even when asymmetric.
fn turned_about(b: Bounds, degrees: f32, middle: P) -> Bounds {
    if degrees == 0. {
        return b;
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = |p: P| {
        let (dx, dy) = (p.x - middle.x, p.y - middle.y);
        P::new(
            middle.x + dx * cos - dy * sin,
            middle.y + dx * sin + dy * cos,
        )
    };
    let mut out = Bounds::point(at(b.min));
    for corner in [
        P::new(b.min.x, b.max.y),
        P::new(b.max.x, b.min.y),
        P::new(b.max.x, b.max.y),
    ] {
        out.include(at(corner));
    }
    out
}

/// Measure a slice of resolved items, or return `None` if it has no extent.
pub fn bounds_of(items: &[Item], font: &Font) -> Option<Bounds> {
    measure(items.iter(), font)
}

pub fn measure<'a>(
    items: impl Iterator<Item = &'a Item>,
    font: &Font,
) -> Option<Bounds> {
    items
        .filter_map(|item| item_bounds(item, font))
        .reduce(union)
}

pub fn union(mut a: Bounds, b: Bounds) -> Bounds {
    a.include(b.min);
    a.include(b.max);
    a
}

/// The ink one item puts on the page.
///
/// Two parts: the shape itself, and the arrow tips that hang on its ends. A tip
/// is a shape of its own — it is drawn beyond the end the path gave up, and a
/// path with `stroke="none"` draws nothing but its tips — so the box has to take
/// it in as well.
pub fn item_bounds(item: &Item, font: &Font) -> Option<Bounds> {
    let shape = shape_bounds(item, font);
    let heads = item.style().and_then(|s| arrow_bounds(item, s));
    match (shape, heads) {
        (Some(a), Some(b)) => Some(Bounds {
            min: P::new(a.min.x.min(b.min.x), a.min.y.min(b.min.y)),
            max: P::new(a.max.x.max(b.max.x), a.max.y.max(b.max.y)),
        }),
        (a, b) => a.or(b),
    }
}

/// Whether geometry and every drawable extent, including arrow tips inside a
/// clip, remain finite after placement.
pub fn item_drawing_is_finite(item: &Item, font: &Font) -> bool {
    if !item.geometry_is_finite()
        || item_bounds(item, font).is_some_and(|bounds| !bounds.is_finite())
    {
        return false;
    }
    if let Some(style) = item.style()
        && (style.arrow != Arrow::No || style.dashexpand)
        && geom::resolve(item).is_some_and(|path| !geom::length(&path).is_finite())
    {
        return false;
    }
    if let Item::Opacity { items, .. } = item {
        items.iter().all(|i| item_drawing_is_finite(i, font))
    } else if let Item::Clip { region, items } = item {
        item_drawing_is_finite(region, font)
            && items.iter().all(|item| item_drawing_is_finite(item, font))
    } else {
        true
    }
}

/// The ink the tips on this item's ends add, or `None` when it wears none.
///
/// A tip sits beyond the end of the path it hangs on, and an open one is drawn
/// as an outline half a pen wide; both of those reach outside the path. The
/// tips are placed by [`tips::seats`] and shaped by [`tips::placed`], the same
/// two calls the writer makes, so what is drawn and what is measured cannot
/// drift apart.
fn arrow_bounds(item: &Item, style: &Style) -> Option<Bounds> {
    if matches!(style.arrow, Arrow::No) {
        return None;
    }
    let path = geom::resolve(item)?;
    let total = geom::length(&path);
    if !style.heads_drawn(total) {
        return None;
    }
    let ends = geom::arrow_ends(&path)?;
    let (start, end) = if total > 0.0 {
        tips::shortening(&style.heads, style.arrow, style.width)
    } else {
        (0.0, 0.0)
    };
    let mut b: Option<Bounds> = None;
    for (which, end, cut) in [
        (Arrow::End, ends.end, end),
        (Arrow::Start, ends.start, start),
    ] {
        if !matches!(style.arrow, Arrow::Both) && style.arrow != which {
            continue;
        }
        for (tip, seat) in tips::seats(&path, end, which, cut, style) {
            if let Some(ink) = tip_bounds(&tip, seat, style) {
                b = Some(match b {
                    Some(v) => Bounds {
                        min: P::new(v.min.x.min(ink.min.x), v.min.y.min(ink.min.y)),
                        max: P::new(v.max.x.max(ink.max.x), v.max.y.max(ink.max.y)),
                    },
                    None => ink,
                });
            }
        }
    }
    b
}

/// One tip's own box: its outline, and half the pen that draws it.
fn tip_bounds(tip: &Tip, seat: tips::Seat, style: &Style) -> Option<Bounds> {
    let mut pen = Outline::new(
        tips::pen(tip, style).unwrap_or(0.) * 0.5,
        (!tip.join_round).then_some(style.miterlimit),
    );
    let mut at = P::new(0., 0.);
    for cmd in tips::placed(tip, seat, style) {
        match cmd {
            tips::Placed::Move(p) => {
                pen.end(false);
                pen.start(p);
                at = p;
            }
            tips::Placed::Line(b) => {
                pen.segment(geom::Seg::Line { a: at, b });
                at = b;
            }
            tips::Placed::Curve(c1, c2, p3) => {
                pen.segment(geom::Seg::Cubic { p0: at, c1, c2, p3 });
                at = p3;
            }
            tips::Placed::Close => pen.end(true),
        }
    }
    pen.end(false);
    pen.bounds()
}

/// The box of one item's ink, without the tips on its ends.
///
/// A path with nothing to paint is no ink, and therefore no paper: PGF counts
/// a path into the picture's box when it is *used*, so one that is only walked
/// leaves the box where it was (`pgfcorepathusage.code.tex:121-127`). That is
/// what makes a figure whose only ink is a tip as small as the tip.
fn shape_bounds(item: &Item, font: &Font) -> Option<Bounds> {
    if matches!(item, Item::Text { size, .. } | Item::Math { size, .. } if *size <= 0.0)
    {
        return None;
    }
    let blank = item
        .style()
        .is_some_and(|s| s.stroke.is_none() && s.fill.is_none() && s.shadow.is_none());
    if blank {
        return None;
    }
    geometry_bounds(item, font)
}

/// The box of one item's geometry, whether or not anything is painted on it.
///
/// Only a clip's region is read this way: a window that is not drawn is still a
/// window, and the part of the drawing it shows has to be cut at its edge.
pub fn geometry_bounds(item: &Item, font: &Font) -> Option<Bounds> {
    match item {
        Item::Markers(batch) => bounds_of(&batch.extremes()?, font),
        // A window is as big as the window, not as big as what shows through it:
        // PGF stops counting the picture's size the moment a path is used as a
        // clip (`basiclayer/pgfcorepathusage.code.tex:172`), so everything inside
        // adds nothing and the region's own geometry is what is left. Page 187
        // measures it: that example's clipping circle is 2cm across, is never
        // drawn, and the picture is still 2cm square — while the visible lens is
        // 1cm wide.
        Item::Opacity {
            items, excluded, ..
        } => measure(
            items
                .iter()
                .enumerate()
                .filter(|(i, _)| !excluded.contains(i))
                .map(|(_, item)| item),
            font,
        ),
        Item::Clip { region, .. } => geometry_bounds(region, font),
        Item::Line { pts, closed, style } => {
            let mut pen = Outline::stroke(style);
            pen.start(pts.first().copied().unwrap_or(P::new(0., 0.)));
            for pair in pts.windows(2) {
                pen.segment(geom::Seg::Line {
                    a: pair[0],
                    b: pair[1],
                });
            }
            pen.end(*closed);
            pen.bounds()
        }
        Item::Curve { style, .. }
        | Item::Arc { style, .. }
        | Item::Wedge { style, .. } => {
            let path = geom::resolve(item)?;
            let mut pen = Outline::stroke(style);
            for seg in path.segs {
                pen.segment(seg);
            }
            pen.end(path.closed);
            pen.bounds()
        }
        Item::Rect {
            min,
            max,
            radius,
            style,
        } => Some(
            Bounds {
                min: *min,
                max: *max,
            }
            .grow(if *radius > 0. {
                Outline::stroke(style).pad()
            } else {
                style.edge()
            }),
        ),
        Item::Path { subpaths, style } => {
            let mut pen = Outline::stroke(style);
            for sub in subpaths {
                let mut at = sub.start;
                pen.start(at);
                for &seg in &sub.segs {
                    match seg {
                        Seg::Line(b) => {
                            pen.segment(geom::Seg::Line { a: at, b });
                            at = b;
                        }
                        Seg::Curve { c1, c2, to } => {
                            pen.segment(geom::Seg::Cubic {
                                p0: at,
                                c1,
                                c2,
                                p3: to,
                            });
                            at = to;
                        }
                    }
                }
                pen.end(sub.closed);
            }
            pen.bounds()
        }
        Item::Circle {
            center, r, style, ..
        } => Some(
            Bounds {
                min: P::new(center.x - r, center.y - r),
                max: P::new(center.x + r, center.y + r),
            }
            .grow(Outline::stroke(style).pad()),
        ),
        Item::Ellipse {
            center,
            rx,
            ry,
            style,
            ..
        } => Some(
            Bounds {
                min: P::new(center.x - rx, center.y - ry),
                max: P::new(center.x + rx, center.y + ry),
            }
            .grow(Outline::stroke(style).pad()),
        ),
        Item::Text {
            pos,
            text,
            size,
            face,
            cut,
            rotate,
            text_length,
            ..
        } => {
            let layout = words_box(item, font)?;
            let mut ink = turned(layout, *rotate);
            // The advance controls line breaking. Bearings and descenders
            // outside that advance also need room on the output page.
            let (Ok(file), Ok(metrics)) = (
                font::outline_font(*face, font, *cut),
                font::metrics_font(*face, font, *cut),
            ) else {
                return Some(ink);
            };
            let em = f32::from(file.units_per_em());
            let unit = size / em;
            let pivot = P::new(
                (layout.min.x + layout.max.x) * 0.5,
                pos.y + face.half(font) * size,
            );
            let count = text.chars().count();
            let gap = text_length.filter(|_| count > 1).map_or(0., |width| {
                (width - face.width(font, *cut, text, *size)) / (count - 1) as f32
            });
            let mut offset = 0.;
            for (i, ch) in text.chars().enumerate() {
                let id = file.glyph_index(ch);
                if let Some(rect) = id.and_then(|id| file.glyph_bounding_box(id)) {
                    let x = layout.min.x + offset * size + i as f32 * gap;
                    let at = |u: i16, v: i16| {
                        P::new(x + f32::from(u) * unit, pos.y + f32::from(v) * unit)
                    };
                    let glyph = Bounds {
                        min: at(rect.x_min, rect.y_min),
                        max: at(rect.x_max, rect.y_max),
                    };
                    if glyph.min.x < layout.min.x
                        || glyph.min.y < layout.min.y
                        || glyph.max.x > layout.max.x
                        || glyph.max.y > layout.max.y
                    {
                        ink = union(ink, turned_about(glyph, *rotate, pivot));
                    }
                }
                offset += if *face == crate::Face::Mono {
                    face.advance(font, ch)
                } else if let Some(w) = id.and_then(|id| metrics.glyph_hor_advance(id)) {
                    f32::from(w) / em
                } else {
                    face.width(font, *cut, ch.encode_utf8(&mut [0; 4]), 1.)
                };
            }
            Some(ink)
        }
        Item::Math { rotate, .. } => words_box(item, font).map(|b| turned(b, *rotate)),
        Item::Point { pos, dot: true, .. } => Some(Bounds {
            min: P::new(pos.x - 2.0, pos.y - 2.0),
            max: P::new(pos.x + 2.0, pos.y + 2.0),
        }),
        Item::Point { .. } => None,
    }
}

/// The box a run or a formula occupies, before any turn.
///
/// A mark's `outline=true` strokes this box grown by `inset`, and `name` hands the same
/// box out, so the two readers measure the words in one place.
pub fn words_box(item: &Item, font: &Font) -> Option<Bounds> {
    let (pos, anchor, m) = match item {
        Item::Text {
            pos,
            anchor,
            text,
            size,
            face,
            cut,
            text_length,
            ..
        } => {
            let width = text_length
                .filter(|_| text.chars().nth(1).is_some())
                .unwrap_or_else(|| face.width(font, *cut, text, *size));
            (pos, anchor, Measure::text(width, *face, font, *size))
        }
        Item::Math {
            pos,
            anchor,
            metrics,
            ..
        } => (pos, anchor, Measure::formula(*metrics)),
        _ => return None,
    };
    let (x0, x1) = anchor_span(pos.x, m.width, *anchor);
    Some(Bounds {
        min: P::new(x0, pos.y - m.down),
        max: P::new(x1, pos.y + m.up),
    })
}
