//! Where a box's two corners are: the five ways a statement can give them.

use crate::ast::Coord;
use crate::compile::layout::text::{BoxKeys, Hang};
use crate::compile::resolve::coords::At;
use crate::compile::{Compiler, fmt_num, poly_grow, shape_word};
use crate::ir::{P, Place};
use crate::shape::{ShapeKind, poly};

/// How much bigger an ellipse is than the words it holds: PGF multiplies each
/// half-axis by `1.4142136`, which puts the four corners of the words' frame on
/// the curve (`pgflibraryshapes.geometric.code.tex:39-40`). A circle needs the
/// half diagonal instead, which is why the two shapes have two rules.
pub(in crate::compile) const OVAL_GROW: f32 = std::f32::consts::SQRT_2;

/// Where the ray toward a box's corner leaves a round shape: the same number
/// PGF uses for its diagonal anchors (`pgfmoduleshapes.code.tex:1286`).
pub(in crate::compile) const CORNER_RAY: f32 = std::f32::consts::FRAC_1_SQRT_2;

impl Compiler<'_> {
    /// The two corners a `rect` occupies, in its own space.
    ///
    /// Three ways to know a box, one answer (`docs/DESIGN.md`): two corners
    /// as written, one point plus `size=` and the anchor the box hangs by, or a
    /// list of things to wrap. Which one was meant cannot be decided while
    /// parsing, because `size=` may arrive through a `style=`.
    pub(in crate::compile) fn rect_corners(
        &mut self,
        pts: &[Coord],
        fit: bool,
        k: &BoxKeys,
        at: At,
    ) -> Option<(P, P)> {
        if fit {
            if k.size.is_some() {
                self.note(
                    at,
                    "`size=` and `fit` cannot both be written: `fit` derives its size from what it surrounds".into(),
                );
                return None;
            }
            if k.hang.is_some() {
                self.note(
                    at,
                    "A `fit` box places itself and does not take `anchor=`".into(),
                );
                return None;
            }
            if k.node.is_some() {
                self.note(
                    at,
                    "A `fit` box derives its size and cannot hold text: write the text as a separate `text` statement, or use `size=`".into(),
                );
                return None;
            }
            if k.has_floor() {
                self.note(
                    at,
                    "A `fit` box derives its size and does not take a `min=` floor"
                        .into(),
                );
                return None;
            }
            return self.fit_corners(pts, k.pad.unwrap_or(0.0), at);
        }
        match k.size {
            Some((w, h)) => {
                if k.has_floor() {
                    self.note(
                        at,
                        "`min=` is a floor for a text-sized box, while `size=` already gives the size: writing both makes no sense".into(),
                    );
                    return None;
                }
                if pts.len() != 1 {
                    self.note(
                        at,
                        format!(
                            "`size=` takes exactly one point (`anchor=` says which side of the box sits on it); got {} coordinates",
                            pts.len()
                        ),
                    );
                    return None;
                }
                if w < 0.0 || h < 0.0 {
                    self.note(
                        at,
                        format!(
                            "Negative values in `size=[{},{}]` are not dimensions: width and height must both be ≥ 0",
                            fmt_num(w),
                            fmt_num(h)
                        ),
                    );
                    return None;
                }
                if let Some((tw, th)) = k.node
                    && (tw > w + 1e-3 || th > h + 1e-3)
                {
                    self.note(
                        at,
                        format!(
                            "The text does not fit in a {}×{} box: it needs {}×{} (with `inset=` on every side); change `size=` or reduce `font=`",
                            fmt_num(w),
                            fmt_num(h),
                            fmt_num(tw),
                            fmt_num(th)
                        ),
                    );
                    return None;
                }
                let p = self.local_maybe(&pts[0], at)?;
                // The anchor sits at this fraction of the box, so the box starts
                // that much before it: `west` (sx = -1) starts at the point, and
                // `center` starts half a width before it. A baseline word is the
                // same sum with the fraction the frame gives it.
                let (sx, sy) = k.hang_pair(h);
                let min = P::new(p.x - (sx + 1.0) / 2.0 * w, p.y - (sy + 1.0) / 2.0 * h);
                Some((min, P::new(min.x + w, min.y + h)))
            }
            None => {
                if k.pad.is_some() {
                    self.note(
                        at,
                        "`pad=` is for `fit`: this box has nothing to surround".into(),
                    );
                    return None;
                }
                if k.has_floor() && k.node.is_none() {
                    self.note(
                        at,
                        "`min=` is a floor for a text-sized box: with no text, give the size with `size=` (or two corners)"
                            .into(),
                    );
                    return None;
                }
                // The fourth way to know a box: no size written, but words
                // inside. Then the box *is* the words plus `inset`, and one
                // point says where it hangs — which is all a node is.
                if let Some((tw, th)) = k.node {
                    if pts.len() != 1 {
                        self.note(
                            at,
                            format!(
                                "A text-sized box takes one point (`anchor=` says which side of the box sits on it); got {} coordinates",
                                pts.len()
                            ),
                        );
                        return None;
                    }
                    // `min=` is TikZ's `minimum size`: the box never comes out
                    // smaller than this, which is how a Petri place stays a
                    // readable circle when its label is three characters long.
                    let (tw, th) = (tw.max(k.floor_w()), th.max(k.floor_h()));
                    let p = self.local_maybe(&pts[0], at)?;
                    let (sx, sy) = k.hang_pair(th);
                    let min =
                        P::new(p.x - (sx + 1.0) / 2.0 * tw, p.y - (sy + 1.0) / 2.0 * th);
                    return Some((min, P::new(min.x + tw, min.y + th)));
                }
                if pts.len() != 2 {
                    self.note(
                        at,
                        format!(
                            "`rect` takes two corners, `size=` with one point, or `fit` with things to surround; got {} coordinates",
                            pts.len()
                        ),
                    );
                    return None;
                }
                let a = self.local_maybe(&pts[0], at)?;
                let b = self.local_maybe(&pts[1], at)?;
                Some((a, b))
            }
        }
    }

    /// The box an ellipse is inscribed in, read the way PGF's `ellipse` shape
    /// reads its own: the same three ways to know a box as a `rect`, two
    /// different answers in the corners.
    ///
    /// - **Words grow the ellipse by `√2`, not by half an edge.** PGF multiplies
    ///   each half-axis by `1.4142136`, so the four corners of the words' frame
    ///   lie on the curve; an ellipse built like a `rect` cuts them off. A
    ///   written `size=` is exact, and then the question is whether those corners
    ///   are inside the curve — not whether they are inside the box.
    /// - **A hang word names a point on the border, not a corner of the box.**
    ///   `anchor=north_east` puts the curve's north-east point on the coordinate,
    ///   the same point `anchor("e","north_east")` reads back (`Shape::anchor`), so the two
    ///   readers of that word still agree.
    pub(in crate::compile) fn oval_corners(
        &mut self,
        pts: &[Coord],
        fit: bool,
        k: &BoxKeys,
        at: At,
    ) -> Option<(P, P)> {
        if fit {
            return self.rect_corners(pts, fit, k, at);
        }
        let mut box_keys = *k;
        // With a size written, the words are asked about below, against the
        // curve the size gives; the box test would be a weaker question with a
        // wrong sentence attached.
        box_keys.node = if k.size.is_some() {
            None
        } else {
            k.node.map(|(w, h)| (w * OVAL_GROW, h * OVAL_GROW))
        };
        box_keys.hang = Some(Hang::Corner(0.0, 0.0));
        let (mut a, mut b) = self.rect_corners(pts, false, &box_keys, at)?;
        let (sx, sy) = k.hang_pair(b.y - a.y);
        if sx != 0.0 || sy != 0.0 {
            // A corner hangs the *curve* by that corner, which is outside the
            // frame the corners gave; a side or a baseline hangs by a point
            // that is on the frame already.
            let corner =
                matches!(k.hang, Some(Hang::Corner(cx, cy)) if cx != 0.0 && cy != 0.0);
            let f = if corner { CORNER_RAY } else { 1.0 };
            let dx = sx * f * (b.x - a.x) / 2.0;
            let dy = sy * f * (b.y - a.y) / 2.0;
            a = P::new(a.x - dx, a.y - dy);
            b = P::new(b.x - dx, b.y - dy);
        }
        if let Some((tw, th)) = k.node {
            let (rx, ry) = ((b.x - a.x) / 2.0, (b.y - a.y) / 2.0);
            if rx > 0.0 && ry > 0.0 {
                let (u, v) = (tw / 2.0 / rx, th / 2.0 / ry);
                if u * u + v * v > 1.0 + 1e-4 {
                    self.note(
                        at,
                        format!(
                            "The text does not fit in a {}×{} ellipse: its four corners must fall on the curve, and it needs {}×{} (with `inset=` on every side); change `size=` or reduce `font=`",
                            fmt_num(b.x - a.x),
                            fmt_num(b.y - a.y),
                            fmt_num(tw * OVAL_GROW),
                            fmt_num(th * OVAL_GROW)
                        ),
                    );
                    return None;
                }
            }
        }
        Some((a, b))
    }

    /// The box a polygon stands in: the same three ways to know a box as a
    /// `rect`, with two differences.
    ///
    /// - **Words grow the box by the polygon's own rule** ([`poly_grow`]). A
    ///   written `size=` is exact, and then the question is whether the words
    ///   are inside the polygon, not whether they are inside the box around it.
    /// - **A compass word hangs the box by the border, not by the corner.** The
    ///   corner of the box is outside a diamond and a triangle, so
    ///   `anchor=east` puts where the horizontal ray leaves the slant on the
    ///   coordinate. The baseline and midline words hang by the line they name,
    ///   which is inside the shape and unchanged.
    pub(in crate::compile) fn poly_corners(
        &mut self,
        pts: &[Coord],
        fit: bool,
        k: &BoxKeys,
        kind: ShapeKind,
        at: At,
    ) -> Option<(P, P)> {
        if fit {
            return self.rect_corners(pts, fit, k, at);
        }
        let mut box_keys = *k;
        // A written size asks its own question below; the frame test `rect` does
        // would be a weaker question with a wrong sentence attached.
        box_keys.node = if k.size.is_some() {
            None
        } else {
            k.node.map(|(w, h)| poly_grow(kind, w, h))
        };
        box_keys.hang = Some(Hang::Corner(0.0, 0.0));
        let (mut a, mut b) = self.rect_corners(pts, false, &box_keys, at)?;
        let tilt = k.border.unwrap_or(0.0);
        let half = ((b.x - a.x) / 2.0, (b.y - a.y) / 2.0);
        let (border, n) = poly(kind, half, tilt);
        let (sx, sy) = k.hang_pair(b.y - a.y);
        if sx != 0.0 || sy != 0.0 {
            let (fx, fy) = match k.hang {
                // A baseline or midline word keeps its height and travels
                // sideways, so on a polygon it lands where that horizontal ray
                // leaves the border — the same point `anchor("name","base_east")` is.
                Some(Hang::Base(_)) | Some(Hang::Mid(_)) => {
                    ShapeKind::leave(&border[..n], (0.0, sy), (sx, 0.0))
                        .unwrap_or((sx, sy))
                }
                _ => ShapeKind::reach(&border[..n], (sx, sy)),
            };
            let dx = fx * (b.x - a.x) / 2.0;
            let dy = fy * (b.y - a.y) / 2.0;
            a = P::new(a.x - dx, a.y - dy);
            b = P::new(b.x - dx, b.y - dy);
        }
        if let (Some((tw, th)), Some(_)) = (k.node, k.size) {
            let (rx, ry) = ((b.x - a.x) / 2.0, (b.y - a.y) / 2.0);
            if rx > 0.0 && ry > 0.0 {
                // A hair inside, so a box the author sized to touch still fits.
                // The check is against the border as the box built it, before
                // `borderrotate=` turned it: a turn is a choice about the
                // picture, and what `size=` promises is the box.
                let (flat, m) = poly(kind, half, 0.0);
                let f = 1.0 - 1e-4;
                let inside = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .iter()
                    .all(|&(qx, qy)| {
                        ShapeKind::holds(
                            &flat[..m],
                            (qx * f * tw / 2.0 / rx, qy * f * th / 2.0 / ry),
                        )
                    });
                if !inside {
                    let (nw, nh) = poly_grow(kind, tw, th);
                    self.note(
                        at,
                        format!(
                            "The text does not fit in a {}×{} {}: it needs {}×{} (the smallest box with all four corners inside); change `size=` or reduce `font=`",
                            fmt_num(b.x - a.x),
                            fmt_num(b.y - a.y),
                            shape_word(kind),
                            fmt_num(nw),
                            fmt_num(nh)
                        ),
                    );
                    return None;
                }
            }
        }
        Some((a, b))
    }

    /// The box that wraps a list of places, in the statement's own space.
    ///
    /// Every item contributes the corners it occupies, pulled back through the
    /// frame: a frame inside a turned `group` therefore hugs along the group's
    /// own axes and turns with it (`docs/DESIGN.md`).
    pub(in crate::compile) fn fit_corners(
        &mut self,
        pts: &[Coord],
        pad: f32,
        at: At,
    ) -> Option<(P, P)> {
        let mut b: Option<(P, P)> = None;
        for c in pts {
            for p in self.item_corners(c, at)? {
                match &mut b {
                    None => b = Some((p, p)),
                    Some((lo, hi)) => {
                        lo.x = lo.x.min(p.x);
                        lo.y = lo.y.min(p.y);
                        hi.x = hi.x.max(p.x);
                        hi.y = hi.y.max(p.y);
                    }
                }
            }
        }
        let (mut lo, mut hi) = b?;
        let (w, h) = (hi.x - lo.x, hi.y - lo.y);
        // `pad` is a length, not a coordinate: like `corner` it keeps its number
        // when a group is scaled, so it is divided by the scale to travel in a
        // frame that will multiply it back.
        let d = pad / at.xf.s.abs();
        lo = P::new(lo.x - d, lo.y - d);
        hi = P::new(hi.x + d, hi.y + d);
        if hi.x < lo.x || hi.y < lo.y {
            self.note(
                at,
                format!(
                    "`pad={}` shrinks the box inside out: what it surrounds is only {}×{}",
                    fmt_num(pad),
                    fmt_num(w),
                    fmt_num(h)
                ),
            );
            return None;
        }
        Some((lo, hi))
    }

    /// The corners one `fit` item contributes, in the statement's own space.
    ///
    /// A named shape contributes four; everything else is one point — including
    /// `anchor("name","center")` and `on_path("path",t)`, which are coordinates and not shapes
    /// (`docs/DESIGN.md`).
    pub(in crate::compile) fn item_corners(
        &mut self,
        c: &Coord,
        at: At,
    ) -> Option<Vec<P>> {
        if let Coord::Named(name) = c {
            match self.place_of(name) {
                Some(Place::Shape(s)) => {
                    let (cx, cy) = (s.center.x, s.center.y);
                    // Pull the four corners back one by one: taking their
                    // world axis-aligned box first and unapplying its corners
                    // turns a turned frame's rectangle into a larger square.
                    // A polygon's border can also leave its own box behind
                    // (a tilt, or a trapezium's base), so include its outline
                    // as it is, not as a box around it.
                    let mut corners = Vec::with_capacity(8);
                    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    {
                        corners.push(at.xf.unapply(P::new(
                            cx + sx * s.u.0 + sy * s.v.0,
                            cy + sx * s.u.1 + sy * s.v.1,
                        )));
                    }
                    corners.extend(s.outline().into_iter().map(|p| at.xf.unapply(p)));
                    return Some(corners);
                }
                Some(Place::Point(_)) => {}
                None => {
                    if self.paths.contains_key(name) {
                        self.note(
                            at,
                            format!("`{name}` is a path with no outer box; `fit` surrounds points and shapes"),
                        );
                        return None;
                    }
                    // A name nobody wrote falls through to `local_maybe`, which
                    // says so in the writer's voice.
                }
            }
        }
        let p = self.local_maybe(c, at)?;
        Some(vec![p])
    }
}
