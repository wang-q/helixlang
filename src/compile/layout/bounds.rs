//! Ink bounds, regions, and the frames that clip them.

use crate::compile::Compiler;
use crate::compile::layout::content::{Measure, anchor_span};
use crate::compile::resolve::coords::{bezier, turned};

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
/// let fig = compile(r#"text [0,0] "Mean GC";"#).unwrap();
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
    let mut bounds: Option<Bounds> = None;
    for item in items {
        if let Some(b) = item_bounds(item, font) {
            match &mut bounds {
                Some(acc) => {
                    acc.include(b.min);
                    acc.include(b.max);
                }
                None => bounds = Some(b),
            }
        }
    }
    bounds
}

/// The ink one item puts on the page.
///
/// Two parts: the shape itself, and the arrow tips that hang on its ends. A tip
/// is a shape of its own — it is drawn beyond the end the path gave up, and a
/// path with `stroke=none` draws nothing but its tips — so the box has to take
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
///
/// The outline is read through its control points, which is what the writer
/// turns into a cubic — a curve stays inside the hull of those points, so the
/// box is a little larger than the ink and never smaller.
pub(in crate::compile) fn tip_bounds(
    tip: &Tip,
    seat: tips::Seat,
    style: &Style,
) -> Option<Bounds> {
    let mut b: Option<Bounds> = None;
    for cmd in tips::placed(tip, seat, style) {
        let mut add = |p: P| match &mut b {
            Some(v) => v.include(p),
            None => b = Some(Bounds::point(p)),
        };
        match cmd {
            tips::Placed::Move(p) | tips::Placed::Line(p) => add(p),
            tips::Placed::Curve(a, c, p) => {
                add(a);
                add(c);
                add(p);
            }
            tips::Placed::Close => {}
        }
    }
    b.map(|v| v.grow(tips::pen(tip, style).unwrap_or(0.0) * 0.5))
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
        Item::Line { pts, style, .. } => {
            let mut b = Bounds::point(pts.first().copied().unwrap_or(P::new(0.0, 0.0)));
            for p in pts {
                b.include(*p);
            }
            Some(b.grow(style.edge()))
        }
        Item::Curve {
            p0,
            c1,
            c2,
            p3,
            style,
        } => {
            let mut b = Bounds::point(*p0);
            for i in 0..=16 {
                let t = i as f32 / 16.0;
                let q = bezier(*p0, *c1, *c2, *p3, t);
                b.include(q);
            }
            Some(b.grow(style.edge()))
        }
        Item::Arc {
            center,
            r,
            from,
            to,
            style,
        } => {
            // The centre is not on the route a partial arc draws, so it must
            // not widen the box: start at the arc's own first sample.
            let at = |degrees: f32| {
                let a = degrees.to_radians();
                P::new(center.x + r * a.cos(), center.y + r * a.sin())
            };
            let mut b = Bounds::point(at(*from));
            for i in 0..=24 {
                b.include(at(from + (to - from) * i as f32 / 24.0));
            }
            Some(b.grow(style.edge()))
        }
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            style,
        } => {
            // The centre is *not* part of the shape, so it must not widen the
            // box: a wedge on the right of the origin has its left edge at
            // `inner`, not at 0.
            let at = |degrees: f32, r: f32| {
                let a = degrees.to_radians();
                P::new(center.x + r * a.cos(), center.y + r * a.sin())
            };
            let mut b = Bounds::point(at(*from, *inner));
            for i in 0..=24 {
                let degrees = from + (to - from) * i as f32 / 24.0;
                for r in [inner, outer] {
                    b.include(at(degrees, *r));
                }
            }
            Some(b.grow(style.edge()))
        }
        Item::Rect {
            min, max, style, ..
        } => Some(
            Bounds {
                min: *min,
                max: *max,
            }
            .grow(style.edge()),
        ),
        Item::Path { subpaths, style } => {
            // A corner cuts *inside* the polyline it came from, so the box of
            // the vertices still holds the curve — what has to be added is the
            // control points' reach, which `bezier` samples answer.
            let mut b: Option<Bounds> = None;
            for sub in subpaths {
                let mut at = sub.start;
                b = Some(match b {
                    Some(mut b) => {
                        b.include(at);
                        b
                    }
                    None => Bounds::point(at),
                });
                for seg in &sub.segs {
                    match seg {
                        Seg::Line(to) => {
                            b.as_mut().expect("seeded").include(*to);
                            at = *to;
                        }
                        Seg::Curve { c1, c2, to } => {
                            for i in 0..=16 {
                                let p = bezier(at, *c1, *c2, *to, i as f32 / 16.0);
                                b.as_mut().expect("seeded").include(p);
                            }
                            at = *to;
                        }
                    }
                }
            }
            Some(b?.grow(style.edge()))
        }
        Item::Circle {
            center, r, style, ..
        } => Some(
            Bounds {
                min: P::new(center.x - r, center.y - r),
                max: P::new(center.x + r, center.y + r),
            }
            .grow(style.edge()),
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
            .grow(style.edge()),
        ),
        Item::Text { rotate, .. } | Item::Math { rotate, .. } => {
            words_box(item, font).map(|b| turned(b, *rotate))
        }
        Item::Point { pos, dot: true, .. } => Some(Bounds {
            min: P::new(pos.x - 2.0, pos.y - 2.0),
            max: P::new(pos.x + 2.0, pos.y + 2.0),
        }),
        Item::Point { .. } => None,
    }
}

/// The box a run or a formula occupies, before any turn.
///
/// A mark's `draw` strokes this box grown by `inset`, and `name=` hands the same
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
            ..
        } => {
            let width = face.width(font, *cut, text, *size);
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
/// The path is closed whether or not the statement said `close`: a region is a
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
    /// Takes in the items written since the last statement, so `anchor("ink","north")` has
    /// a box to answer with.
    ///
    /// Updated once per statement rather than per coordinate. Pending clips
    /// measure the prefix and outer region; otherwise new items extend the
    /// cached bounds. What a statement draws itself
    /// is not part of its own answer, which is why this runs before the
    /// statement rather than after it.
    pub(in crate::compile) fn grow_ink(&mut self, font: &Font) {
        if !self.ink_wanted {
            return;
        }
        if let Some((at, region, _)) = self.clips.first() {
            // Pending clips have not yet been folded into items.
            // Only the prefix and the outer region contribute to the bounds.
            self.ink = None;
            for b in self.items[..*at]
                .iter()
                .enumerate()
                .filter(|(i, _)| !self.floating.contains(i))
                .filter_map(|(_, item)| item_bounds(item, font))
                .chain(geometry_bounds(region, font))
            {
                match &mut self.ink {
                    Some(ink) => {
                        ink.include(b.min);
                        ink.include(b.max);
                    }
                    None => self.ink = Some(b),
                }
            }
            self.ink_upto = self.items.len();
            return;
        }
        // Removed items invalidate bounds already measured from the list.
        // A folded clip counts its region geometry instead of its children.
        if self.items.len() < self.ink_upto {
            self.ink = None;
            self.ink_upto = 0;
        }
        if self.ink_upto == self.items.len() {
            return;
        }
        for (i, item) in self.items.iter().enumerate().skip(self.ink_upto) {
            if self.floating.contains(&i) {
                continue;
            }
            let Some(b) = item_bounds(item, font) else {
                continue;
            };
            match &mut self.ink {
                Some(ink) => {
                    ink.include(b.min);
                    ink.include(b.max);
                }
                None => self.ink = Some(b),
            }
        }
        self.ink_upto = self.items.len();
    }
}
