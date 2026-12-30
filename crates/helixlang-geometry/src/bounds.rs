//! Extents from resolved items and font metrics.

mod pen;

use crate::font::{self, Face, Font};
use crate::ir::{Arrow, Bounds, Item, Join, MathBox, P, Seg, Style};
use crate::{geom, tips};
use pen::Outline;

pub use crate::ir::anchor_span;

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
    shape.into_iter().chain(heads).reduce(union)
}

/// Measure a shape with the same arrowheads that will be painted under its mask.
pub fn bounds_with_arrowheads(
    item: &Item,
    font: &Font,
    heads: &[tips::Arrowhead],
) -> Option<Bounds> {
    shape_bounds(item, font)
        .into_iter()
        .chain(heads.iter().filter_map(tip_bounds))
        .reduce(union)
}

/// Non-finite coordinates, drawn extents or arrow path length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NonFinite;

/// Validate the entire subtree and return its contribution to the page.
/// Hidden or excluded children must still be safe to draw.
pub fn checked_item_bounds(
    item: &Item,
    font: &Font,
) -> Result<Option<Bounds>, NonFinite> {
    if !item.geometry_is_finite() {
        return Err(NonFinite);
    }
    checked_extent(item, font)
}

/// Whether geometry and every drawable extent, including arrow tips inside a
/// clip, remain finite after placement.
pub fn item_drawing_is_finite(item: &Item, font: &Font) -> bool {
    checked_item_bounds(item, font).is_ok()
}

// Raw geometry was checked recursively at the root of this subtree.
fn checked_extent(item: &Item, font: &Font) -> Result<Option<Bounds>, NonFinite> {
    let bounds = match item {
        Item::Opacity {
            items, excluded, ..
        } => {
            let mut extent = None;
            for (i, child) in items.iter().enumerate() {
                if let Some(b) = checked_extent(child, font)?
                    && !excluded.contains(&i)
                {
                    extent = Some(extent.map_or(b, |prev| union(prev, b)));
                }
            }
            extent
        }
        Item::Clip { region, items } => {
            checked_extent(region, font)?;
            for child in items {
                checked_extent(child, font)?;
            }
            geometry_bounds(region, font)
        }
        _ => {
            let shape = shape_bounds(item, font);
            let heads = if let Some(style) = item.style()
                && style.arrow != Arrow::No
                && let Some(path) = geom::resolve(item)
            {
                let (length, heads) = tips::measured_arrowheads(&path, style);
                if !length.unwrap_or_else(|| geom::length(&path)).is_finite() {
                    return Err(NonFinite);
                }
                heads.filter_map(|head| tip_bounds(&head)).reduce(union)
            } else {
                None
            };
            shape.into_iter().chain(heads).reduce(union)
        }
    };
    if bounds.is_some_and(|b| !b.is_finite()) {
        Err(NonFinite)
    } else {
        Ok(bounds)
    }
}

/// Use the same placed, painted outlines as the writers, even for an invisible shaft.
fn arrow_bounds(item: &Item, style: &Style) -> Option<Bounds> {
    if style.arrow == Arrow::No {
        return None;
    }
    let path = geom::resolve(item)?;
    tips::arrowheads(&path, style)
        .filter_map(|head| tip_bounds(&head))
        .reduce(union)
}

/// One tip's own box: its outline, and half the pen that draws it.
fn tip_bounds(tip: &tips::Arrowhead) -> Option<Bounds> {
    let mut pen = Outline::new(
        tip.stroke.map_or(0., |s| s.width * 0.5),
        tip.stroke
            .and_then(|s| (s.join == Join::Miter).then_some(s.miterlimit)),
    );
    let mut at = P::new(0., 0.);
    for &cmd in &tip.commands {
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
/// Unless explicitly included, an unpainted path has no extent. PGF counts
/// a path into the picture's box when it is *used*, so one that is only walked
/// leaves the box where it was (`pgfcorepathusage.code.tex:121-127`). That is
/// what makes a figure whose only ink is a tip as small as the tip.
fn shape_bounds(item: &Item, font: &Font) -> Option<Bounds> {
    if matches!(item, Item::Text { size, .. } | Item::Math { size, .. } if *size <= 0.0)
    {
        return None;
    }
    if matches!(item, Item::Point { .. }) {
        item.dot()?;
    }
    if let Some(style) = item.style()
        && style.fill.is_none()
        && !style.include_geometry
        && style.outer_stroke().is_none()
    {
        return None;
    }
    geometry_bounds(item, font)
}

/// The box of one item's geometry, whether or not anything is painted on it.
///
/// A clip's region is read this way: a window that is not drawn is still a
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
            size,
            face,
            cut,
            rotate,
            ..
        } => {
            let placed = item.text_placement(font)?;
            let layout = placed.bounds;
            let mut ink = turned_about(layout, *rotate, placed.center);
            // The advance controls line breaking. Bearings and descenders
            // outside that advance also need room on the output page.
            let Ok(file) = font::outline_font(*face, font, *cut) else {
                return Some(ink);
            };
            let unit = size / f32::from(file.units_per_em());
            for (ch, pos) in placed.positions() {
                if let Some(rect) = file
                    .glyph_index(ch)
                    .and_then(|id| file.glyph_bounding_box(id))
                {
                    let at = |u: i16, v: i16| {
                        P::new(pos.x + f32::from(u) * unit, pos.y + f32::from(v) * unit)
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
                        ink = union(ink, turned_about(glyph, *rotate, placed.center));
                    }
                }
            }
            Some(ink)
        }
        Item::Math {
            pos,
            anchor,
            metrics,
            rotate,
            ..
        } => {
            let placed = metrics.place(*pos, *anchor);
            Some(turned_about(placed.bounds, *rotate, placed.center))
        }
        Item::Point { pos, dot: true, .. } => {
            Some(Bounds::point(*pos).grow(Item::DOT_RADIUS))
        }
        Item::Point { .. } => None,
    }
}

/// The box a run or a formula occupies, before any turn.
///
/// A mark's `outline=true` strokes this box grown by `inset`, and `name` hands the same
/// box out, so the two readers measure the words in one place.
pub fn words_box(item: &Item, font: &Font) -> Option<Bounds> {
    match item {
        Item::Math {
            pos,
            anchor,
            metrics,
            ..
        } => Some(metrics.place(*pos, *anchor).bounds),
        _ => item.text_placement(font).map(|p| p.bounds),
    }
}
