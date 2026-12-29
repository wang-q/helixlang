//! Ink bounds, regions, and the frames that clip them.

use crate::ast::Stmt;
pub(in crate::compile) use crate::bounds::{bounds_of, item_bounds, words_box};
use crate::bounds::{geometry_bounds, measure, union};
use crate::compile::Compiler;
use crate::font::Font;
use crate::geom;
use crate::ir::{Bounds, Item, P, Seg, Style, Subpath};
use crate::shape::{Shape, ShapeKind};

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
