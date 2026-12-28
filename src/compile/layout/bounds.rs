//! Ink bounds, regions, and the frames that clip them.

mod pen;

use crate::compile::Compiler;
use crate::compile::layout::content::{Measure, anchor_span};
use crate::compile::resolve::coords::{turned, turned_about};
use pen::Outline;

use crate::ast::Stmt;
use crate::font::Font;
use crate::ir::{Arrow, Bounds, Item, P, Seg, Style, Subpath, Tip};
use crate::shape::{Shape, ShapeKind};
use crate::{geom, tips};

/// Measure a slice of laid-out items without cloning them or building a figure.
///
/// Uses the same logical pixels and font metrics as [`crate::figure_of_with`].
/// Includes stroke widths, arrowheads and rotated text boxes. A clip contributes
/// its region's bounds, even if its children cover only part of that region.
/// Explicit figure framing and trimming do not apply. Returns `None` if no
/// item contributes bounds. This does not validate font coverage for export.
///
/// ```
/// use helixlang::{bounds_of, compile};
/// let fig = compile(r#"draw text([0,0],"Mean GC");"#).unwrap();
/// let label = bounds_of(&fig.items, &fig.font).unwrap();
/// assert_eq!(label.size(), fig.size());
/// ```
pub fn bounds_of(items: &[Item], font: &Font) -> Option<Bounds> {
    measure(items.iter(), font)
}

impl Compiler<'_> {
    pub(in crate::compile) fn measured_from(
        &self,
        start: usize,
        font: &Font,
    ) -> Option<Bounds> {
        measure(
            self.items
                .iter()
                .enumerate()
                .skip(start)
                .filter(|(i, _)| !self.floating.contains(i))
                .map(|(_, item)| item),
            font,
        )
    }
}

fn measure<'a>(items: impl Iterator<Item = &'a Item>, font: &Font) -> Option<Bounds> {
    items
        .filter_map(|item| item_bounds(item, font))
        .reduce(union)
}

fn union(mut a: Bounds, b: Bounds) -> Bounds {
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
pub(crate) fn item_bounds(item: &Item, font: &Font) -> Option<Bounds> {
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
pub(in crate::compile) fn item_drawing_is_finite(item: &Item, font: &Font) -> bool {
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
pub(in crate::compile) fn arrow_bounds(item: &Item, style: &Style) -> Option<Bounds> {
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
pub(in crate::compile) fn tip_bounds(
    tip: &Tip,
    seat: tips::Seat,
    style: &Style,
) -> Option<Bounds> {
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
pub(in crate::compile) fn shape_bounds(item: &Item, font: &Font) -> Option<Bounds> {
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
pub(in crate::compile) fn geometry_bounds(item: &Item, font: &Font) -> Option<Bounds> {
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
            let (Ok(file), Ok(metrics)) =
                (face.outline_font(font, *cut), face.svg_font(font, *cut))
            else {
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
pub(in crate::compile) fn words_box(item: &Item, font: &Font) -> Option<Bounds> {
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

/// A mark's frame, turned with the picture the way its words are.
///
/// A `rect` is axis-aligned, so only a frame with nothing to turn is one; a
/// frame inside a turned `group` is four corners joined, which is the same
/// stroke and the same turn the words get.
pub(in crate::compile) fn framed(b: Bounds, turn: f32, style: Style) -> Item {
    if turn == 0.0 {
        return Item::Rect {
            min: b.min,
            max: b.max,
            radius: 0.0,
            style,
        };
    }
    let middle = P::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
    let (sin, cos) = turn.to_radians().sin_cos();
    let at = |p: P| {
        let (dx, dy) = (p.x - middle.x, p.y - middle.y);
        P::new(
            middle.x + dx * cos - dy * sin,
            middle.y + dx * sin + dy * cos,
        )
    };
    Item::Line {
        pts: vec![
            at(b.min),
            at(P::new(b.max.x, b.min.y)),
            at(b.max),
            at(P::new(b.min.x, b.max.y)),
        ],
        closed: true,
        style,
    }
}

/// `polar(30,60)`: degrees counterclockwise from `+x`, on a canvas where y points up.
/// No unit conversion, because the language has one unit — a radius of `60` is
/// the same sixty pixels as a `60` in a pair, and `1cm` was always `60` here.
/// A named shape as a clip region.
///
/// A box is written as four corners rather than as a `rect`, because a `rect` is
/// axis-aligned and a box inside a turned group is not. A circle stays a circle:
/// the group's scale is uniform, so one radius still describes it. Oblique ellipses use four cubic quarters.
pub(in crate::compile) fn region_of_shape(shape: &Shape) -> Item {
    let c = shape.center;
    let (ux, uy) = shape.u;
    let (vx, vy) = shape.v;
    let style = mask_style();
    let flat = 1e-3;
    match shape.kind {
        ShapeKind::Box => {
            let corner = |su: f32, sv: f32| {
                P::new(c.x + su * ux + sv * vx, c.y + su * uy + sv * vy)
            };
            Item::Line {
                pts: vec![
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                closed: true,
                style,
            }
        }
        ShapeKind::Diamond
        | ShapeKind::Triangle
        | ShapeKind::Dart
        | ShapeKind::Trapezium => Item::Line {
            pts: shape.outline(),
            closed: true,
            style,
        },
        ShapeKind::Circle => Item::Circle {
            center: c,
            r: ux.hypot(uy),
            style,
        },
        ShapeKind::Ellipse => {
            // `u` is the half axis drawn along the shape's own x. Upright means
            // it is horizontal; a quarter turn swaps the two, which is still an
            // ellipse, just with the radii the other way round.
            let (rx, ry) = if uy.abs() <= flat {
                (ux.abs(), vy.abs())
            } else if ux.abs() <= flat {
                (vx.abs(), uy.abs())
            } else {
                return Compiler::oval_axes(c, shape.u, shape.v, style);
            };
            Item::Ellipse {
                center: c,
                rx,
                ry,
                style,
            }
        }
    }
}

/// A named path as a clip region.
///
/// The path is closed whether or not the statement said `close=true`: a region is a
/// face. Its segments go into the item as they are, so a clip keeps whatever
/// shape the path has, at the precision the path has.
pub(in crate::compile) fn region_of_path(path: &geom::Path) -> Result<Item, String> {
    let style = mask_style();
    let mut sub = path_subpath(path)
        .ok_or_else(|| "It is empty and encloses no face".to_string())?;
    if sub.segs.iter().all(|seg| matches!(seg, Seg::Line(_))) {
        let mut pts = vec![sub.start];
        for seg in sub.segs {
            if let Seg::Line(to) = seg {
                pts.push(to);
            }
        }
        return Ok(Item::Line {
            pts,
            closed: true,
            style,
        });
    }
    sub.closed = true;
    Ok(Item::Path {
        subpaths: vec![sub],
        style,
    })
}

/// Whether a statement draws exactly one path, so `paths` can take it apart.
///
/// The list is the shapes, not the statements that draw several things: a
/// `grid` is a stack of lines, a `tree` is a tree, a `wedge` is a ring between
/// two arcs, and a `group` is whatever is inside it.
pub(in crate::compile) fn draws_one_path(stmt: &Stmt) -> bool {
    matches!(
        stmt,
        Stmt::Line { .. }
            | Stmt::Curve { .. }
            | Stmt::Spline { .. }
            | Stmt::Bend { .. }
            | Stmt::Parabola { .. }
            | Stmt::Brace { .. }
            | Stmt::Arc { .. }
            | Stmt::Rect { .. }
            | Stmt::Circle { .. }
            | Stmt::Ellipse { .. }
            | Stmt::SvgPath { .. }
            | Stmt::Paths { .. }
    )
}

/// The subpaths one shape contributes to a `paths` block.
///
/// A shape is one subpath, which is the same walk the rest of the compiler
/// reads: `geom::resolve` holds the answer for every kind of item, so nothing
/// here has to know how a circle or a rounded box is built. An arc comes back as
/// the cubics PGF would have handed the renderer (`geom::arc_cubics`).
pub(in crate::compile) fn subpaths_of(item: &Item) -> Option<Vec<Subpath>> {
    // A `paths` inside a `paths` is already in the form wanted; going through
    // `resolve` would put its pieces back together and lose the boundaries.
    if let Item::Path { subpaths, .. } = item {
        return Some(subpaths.clone());
    }
    Some(vec![path_subpath(&geom::resolve(item)?)?])
}

pub(in crate::compile) fn path_subpath(path: &geom::Path) -> Option<Subpath> {
    let mut segs = Vec::new();
    let mut start = None;
    for seg in &path.segs {
        match seg {
            geom::Seg::Line { a, b } => {
                start.get_or_insert(*a);
                segs.push(Seg::Line(*b));
            }
            geom::Seg::Cubic { p0, c1, c2, p3 } => {
                start.get_or_insert(*p0);
                segs.push(Seg::Curve {
                    c1: *c1,
                    c2: *c2,
                    to: *p3,
                });
            }
            geom::Seg::Arc {
                center,
                r,
                from,
                sweep,
            } => {
                for (p0, c1, c2, p3) in geom::arc_cubics(*center, *r, *from, *sweep) {
                    start.get_or_insert(p0);
                    segs.push(Seg::Curve { c1, c2, to: p3 });
                }
            }
        }
    }
    let start = start?;
    Some(Subpath::new(start, segs, path.closed))
}

/// The style of a region: no ink, and no width to pad a bound with.
///
/// A region is geometry. Its width is zero rather than one because the bounds
/// of a clip are read off its region, and a half-width of pretend ink would
/// make the figure a pixel bigger than the thing it shows.
pub(in crate::compile) fn mask_style() -> Style {
    Style {
        stroke: None,
        fill: None,
        width: 0.0,
        ..Style::default()
    }
}

impl Compiler<'_> {
    /// Measure on lookup so a name supplied by a caller or an expression is
    /// indistinguishable from the literal `"ink"`. The cache only describes the
    /// visible prefix. An open clip contributes its outer region separately.
    pub(in crate::compile) fn ink_bounds(&self) -> Option<Bounds> {
        let (font, before) = self.ink_before?;
        let clip = self.clips.first();
        let end = clip.map_or(before, |(at, _, _)| *at);
        let (mut start, mut bounds) = self.ink_cache.get();
        if start > end {
            start = 0;
            bounds = None;
        }
        if start < end {
            let added = self.items[..end]
                .iter()
                .enumerate()
                .skip(start)
                .filter(|(i, _)| !self.floating.contains(i))
                .filter_map(|(_, item)| item_bounds(item, font));
            bounds = bounds.into_iter().chain(added).reduce(union);
            self.ink_cache.set((end, bounds));
        }
        let region = clip.and_then(|(_, region, _)| geometry_bounds(region, font));
        bounds.into_iter().chain(region).reduce(union)
    }
}
