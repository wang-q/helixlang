//! Strokes, rims, and the corner geometry of round and box paths.

use super::coords::{
    At, Corners, Crossable, Reach, Xf, arc_center, bend_curve, bend_on, corner_count,
    corner_of, half_way, numbers_of, same_point,
};
use super::style::Keys;
use super::text::BoxKeys;
use super::{Carry, Compiler, fmt_num};
use crate::ast::{Coord, Diag, Leg, Stmt};
use crate::geom;
use crate::ir::{Item, P, Seg, Style};
use std::collections::HashMap;

const MAX_MEET_SEGMENT_PAIRS: usize = 1_000_000;
const SPOT_CELL_SIZE: f64 = 1e-3;
const SPOT_GRID_LIMIT: f32 = 9_000_000_000_000.0;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum SpotAxis {
    Grid(i64),
    Exact(u32),
}

impl SpotAxis {
    fn of(value: f32) -> Self {
        if value.abs() <= SPOT_GRID_LIMIT {
            Self::Grid((f64::from(value) / SPOT_CELL_SIZE).floor() as i64)
        } else {
            Self::Exact(value.to_bits())
        }
    }

    fn neighbors(self) -> [Self; 3] {
        match self {
            Self::Grid(cell) => {
                [Self::Grid(cell - 1), Self::Grid(cell), Self::Grid(cell + 1)]
            }
            exact => [exact; 3],
        }
    }
}

impl Compiler<'_> {
    /// The shape a stroke statement draws, with a thrown-away style: geometry
    /// only, for the path table.
    pub(super) fn stroke_item(
        &self,
        stmt: &Stmt,
        xf: Xf,
        carry: Option<Carry>,
    ) -> Option<Item> {
        let style = Style::default();
        match stmt {
            Stmt::Line {
                pts,
                steps,
                closed,
                keys,
                ..
            } => {
                let written = pts;
                let (pts, opened) = self.silent_run(written, xf, carry)?;
                // The opening turn begins where the last stroke stopped, so the
                // previous end is a written vertex and its step is a straight
                // one. Both lists grow at the front to keep the pairing.
                let mut grown = Vec::new();
                let written = if opened {
                    grown.push(Coord::Abs(0.0, 0.0));
                    grown.extend_from_slice(written);
                    grown.as_slice()
                } else {
                    written
                };
                let mut grown_steps = Vec::new();
                let steps = if opened {
                    grown_steps.push(Leg::Line);
                    grown_steps.extend_from_slice(steps);
                    grown_steps.as_slice()
                } else {
                    steps
                };
                let pts = self.trim_ends(&pts, written, steps);
                // A step that says how it is walked — `sin`, `cos`, `-|`, `|-` —
                // is the geometry, so the path table reports it as it is; the
                // corner and the wave below both make the path out of points
                // instead.
                if steps.iter().any(|step| *step != Leg::Line) {
                    return Some(self.curved(pts, steps, *closed, style));
                }
                // A wave changes the geometry the path table reports for the
                // same reason a corner does: a label at `(name, 0.5)` belongs on
                // the line the figure draws, not on the chord under it.
                let pts = match (pts.len(), self.pair_in(keys, "wave", 0)) {
                    (2, Some((amp, len))) if !*closed => {
                        geom::wave(pts[0], pts[1], amp, len).unwrap_or(pts)
                    }
                    _ => pts,
                };
                // A corner changes the geometry the path table reports, so it
                // has to be read here too — otherwise a label at `(name, 0.5)`
                // would sit on the sharp polyline the figure does not draw.
                // A corner that does not fit is left sharp: the emit pass is
                // where it becomes a diagnostic. A line opening with `turn`
                // has one vertex more than it wrote, so its corner list would
                // be numbered off by one; the emit pass refuses that pairing.
                let corner = self.silent_corner(keys);
                if !opened
                    && corner.asked()
                    && let Some(insets) = corner.per_vertex(pts.len(), *closed)
                    && let Ok((start, segs)) = geom::rounded(&pts, *closed, &insets)
                {
                    return Some(Item::path(start, segs, *closed, style));
                }
                Some(Item::Line {
                    pts,
                    closed: *closed,
                    style,
                })
            }
            Stmt::Brace {
                from,
                to,
                amp,
                aspect,
                mirror,
                ..
            } => {
                let a = self.silent_point(from, xf)?;
                let b = self.silent_follow(to, xf, a)?;
                let (start, segs) = geom::brace(a, b, *amp, *aspect, *mirror);
                Some(Item::path(start, segs, false, style))
            }
            Stmt::Curve { pts, .. } => {
                let p = self.silent_curve(pts, xf, carry)?;
                Some(self.curve_item(pts, &p, style))
            }
            Stmt::Spline { pts, closed, .. } => {
                let points = self.silent_spline(pts, xf)?;
                Some(self.spline_item(pts, &points, *closed, style))
            }
            Stmt::Bend {
                from,
                to,
                out_deg,
                in_deg,
                loose_out,
                loose_in,
                min_dist,
                ..
            } => {
                let a = self.silent_point(from, xf)?;
                let b = self.silent_follow(to, xf, a)?;
                let shape_a = self.shape_named(from);
                let shape_b = self.shape_named(to);
                // Two ends on one spot with the same angle at both: the two
                // border points are one point, so there is neither a chord nor
                // a loop to draw. The emit pass is where that speaks; here the
                // path table only has to leave the statement out.
                if a == b && *out_deg == *in_deg {
                    return None;
                }
                let (p0, c1, c2, p3) = bend_curve(
                    a,
                    b,
                    shape_a.as_ref(),
                    shape_b.as_ref(),
                    *out_deg,
                    *in_deg,
                    Reach {
                        near: *loose_out,
                        far: *loose_in,
                        min: *min_dist,
                    },
                );
                Some(Item::Curve {
                    p0,
                    c1,
                    c2,
                    p3,
                    style,
                })
            }
            Stmt::Parabola {
                from,
                to,
                apex,
                at,
                height,
                ..
            } => {
                let a = self.silent_point(from, xf)?;
                let b = self.silent_follow(to, xf, a)?;
                let apex = match apex {
                    Some(c) => self.silent_point(c, xf)?,
                    None => bend_on(a, b, *at, *height, xf.vector(P::new(0.0, 1.0))),
                };
                let a = self.border_of(from, a, half_way(a, apex));
                let b = self.border_of(to, b, half_way(b, apex));
                let (start, segs) = geom::parabola(a, b, apex);
                Some(Item::path(start, segs, false, style))
            }
            Stmt::Arc {
                center,
                r,
                from,
                to,
                ..
            } => {
                let start = *from + xf.radial_degrees();
                let radius = *r * xf.s.abs();
                let c = match center {
                    Some(c) => self.silent_point(c, xf)?,
                    None => arc_center(carry?.end, radius, start),
                };
                Some(Item::Arc {
                    center: c,
                    r: radius,
                    from: start,
                    to: *to + xf.radial_degrees(),
                    style,
                })
            }
            _ => None,
        }
    }

    /// One end of a path, moved to the border of the shape it names — if it
    /// names one.
    pub(super) fn border_of(&self, c: &Coord, at: P, toward: P) -> P {
        match self.shape_named(c) {
            Some(shape) => shape.border(toward),
            None => at,
        }
    }

    /// The centre and radius a `circle` draws, in its own space.
    ///
    /// `fit` takes both from the box it wraps, and the radius is the length of
    /// that box's radius vector — the half diagonal, not half a side: PGF's
    /// `circle` shape is built that way (`pgfmoduleshapes.code.tex:1187-1250`),
    /// so a circle around a wide box clears its corners.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn circle_at(
        &mut self,
        pts: &[Coord],
        r: Option<f32>,
        through: Option<&str>,
        fit: bool,
        k: &BoxKeys,
        at: At,
    ) -> Option<(P, f32)> {
        if fit {
            if let Some(r) = r {
                self.note(
                    at,
                    format!(
                        "`circle fit` derives its radius and does not take `r={}`; to set a radius, surround nothing",
                        fmt_num(r)
                    ),
                );
                return None;
            }
            if let Some(name) = through {
                self.note(
                    at,
                    format!(
                        "`circle fit` derives its radius and does not take `through={name}`; to pass through a point, omit `fit`"
                    ),
                );
                return None;
            }
            if k.size.is_some() || k.hang.is_some() {
                self.note(
                    at,
                    "`circle fit` accepts only `pad=`: both center and radius are derived".into(),
                );
                return None;
            }
            if k.node.is_some() {
                self.note(
                    at,
                    "`circle fit` derives its radius and cannot hold text: write the text as a separate `text`"
                        .into(),
                );
                return None;
            }
            if k.has_floor() {
                self.note(
                    at,
                    "`circle fit` derives its radius and does not take a `min=` floor"
                        .into(),
                );
                return None;
            }
            let (lo, hi) = self.fit_corners(pts, k.pad.unwrap_or(0.0), at)?;
            let (w, h) = (hi.x - lo.x, hi.y - lo.y);
            let c = P::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0);
            let radius = (w * w + h * h).sqrt() / 2.0;
            if !radius.is_finite() || radius <= 0.0 {
                self.note(
                    at,
                    "The derived radius of `circle fit` must be positive".into(),
                );
                return None;
            }
            return Some((c, radius));
        }
        if pts.len() != 1 {
            self.note(
                at,
                format!("`circle` requires one center coordinate; got {}", pts.len()),
            );
            return None;
        }
        if k.pad.is_some() {
            self.note(
                at,
                "`pad=` is for `fit`: this circle has nothing to surround".into(),
            );
            return None;
        }
        let c = self.local_maybe(&pts[0], at)?;
        // `through=B`: the radius is the distance to `B`, read in this frame —
        // a circle drawn inside a turned, scaled group goes through `B` there,
        // and `r * xf.s` on the way out carries it to the page.
        if let Some(name) = through {
            if k.node.is_some() {
                self.note(
                    at,
                    "A text-sized circle and `through=` cannot both be written: the radius is either from the text or the distance to that point"
                        .into(),
                );
                return None;
            }
            if k.has_floor() {
                self.note(
                    at,
                    "`min=` / `minw=` / `minh=` only set a floor for a text-sized circle; `through=` already fixes the radius, so they cannot be combined"
                        .into(),
                );
                return None;
            }
            let t = self.local_maybe(&Coord::Named(name.to_string()), at)?;
            let radius = (t.x - c.x).hypot(t.y - c.y);
            if !radius.is_finite() || radius <= 0.0 {
                self.note(
                    at,
                    "`circle` `through=` must be at a positive distance from the center"
                        .into(),
                );
                return None;
            }
            return Some((c, radius));
        }
        let Some((tw, th)) = k.node else {
            if k.has_floor() {
                self.note(at, "`min=` is a floor for a text-sized circle: with no text, write the radius with `r=`".into());
                return None;
            }
            let radius = r?;
            if !radius.is_finite() || radius <= 0.0 {
                self.note(
                    at,
                    format!("`circle` `r=` requires a positive number; got `{radius}`"),
                );
                return None;
            }
            return Some((c, radius));
        };
        // The radius a node's circle needs is the half diagonal of the frame its
        // words need, the same rule `circle fit` uses. A written `r=` that is
        // smaller is reported with both numbers rather than rounded up.
        if k.has_floor() && r.is_some() {
            self.note(
                at,
                "`min=` is a floor when sized by text, while `r=` already gives the radius: writing both makes no sense".into(),
            );
            return None;
        }
        // PGF holds a circle's radius up against both halves of `minimum
        // width` and `minimum height` (`pgfmoduleshapes.code.tex:1243-1252`);
        // one radius, so the larger floor is the one that counts.
        let floor = k.floor_w().max(k.floor_h());
        let need = ((tw / 2.0).powi(2) + (th / 2.0).powi(2))
            .sqrt()
            .max(floor / 2.0);
        match r {
            Some(r) if r + 1e-3 < need => {
                self.note(
                    at,
                    format!(
                        "The text does not fit in a circle of r={}: it needs r={} (with `inset=` on all sides); change `r=` or reduce `font=`",
                        fmt_num(r),
                        fmt_num(need)
                    ),
                );
                None
            }
            Some(r) if r.is_finite() && r > 0.0 => Some((c, r)),
            Some(r) => {
                self.note(
                    at,
                    format!("`circle` `r=` requires a positive number; got `{r}`"),
                );
                None
            }
            None => Some((c, need)),
        }
    }

    /// Where two named things cross, the one further along `take`.
    ///
    /// TikZ asks its `intersections` library, which walks both paths and finds
    /// every crossing by numbers. These meet in closed form — two rims by the
    /// chord they share, a rim and a straight segment by a quadratic — so the
    /// answer is algebra instead of a search, and exact rather than as good as
    /// the sampling step.
    ///
    /// `take=` is the four direction words `(名字 below 42)` reads, not a count:
    /// which crossing to keep is what the *picture* wants ("the upper one"), not
    /// what the path happens to list first.
    pub(super) fn meet_at(
        &mut self,
        a: &Coord,
        b: &Coord,
        take: Option<(i8, i8)>,
        at: At,
    ) -> Option<P> {
        let (an, bn) = match (a, b) {
            (Coord::Named(a), Coord::Named(b)) => (a, b),
            _ => {
                self.note(
                    at,
                    "`meet` takes two names: two circles, or a circle and a line with `name=`".into(),
                );
                return None;
            }
        };
        let (here, there) = (self.crossable_of(an, at)?, self.crossable_of(bn, at)?);
        let (spots, what) = match (here, there) {
            (
                Crossable::Rim {
                    center: c1,
                    radius: r1,
                },
                Crossable::Rim {
                    center: c2,
                    radius: r2,
                },
            ) => (
                self.rim_rim(an, bn, (c1, r1), (c2, r2), at)?,
                "The two circles",
            ),
            (Crossable::Rim { center, radius }, Crossable::Stroke(path)) => (
                self.rim_stroke(an, bn, center, radius, &path, at)?,
                "The line and the circle",
            ),
            (Crossable::Stroke(path), Crossable::Rim { center, radius }) => (
                self.rim_stroke(bn, an, center, radius, &path, at)?,
                "The line and the circle",
            ),
            (Crossable::Stroke(pa), Crossable::Stroke(pb)) => {
                (self.stroke_stroke(an, bn, &pa, &pb, at)?, "The two lines")
            }
        };
        self.pick(spots, take, at, what)
    }

    /// The two rims' crossings, from the chord they share: `along` from the
    /// first centre, then `h` either side of the chord's middle.
    pub(super) fn rim_rim(
        &mut self,
        an: &str,
        bn: &str,
        (ca, ra): (P, f32),
        (cb, rb): (P, f32),
        at: At,
    ) -> Option<Vec<P>> {
        let d = (cb.x - ca.x).hypot(cb.y - ca.y);
        if d < 1e-6 {
            self.note(at, format!("Both centers coincide (both at `{an}`), so there is no intersection point"));
            return None;
        }
        if d > ra + rb + 1e-4 || d < (ra - rb).abs() - 1e-4 {
            self.note(
                at,
                format!(
                    "`{an}` and `{bn}` do not intersect: center distance {}, radii {} and {}",
                    fmt_num(d),
                    fmt_num(ra),
                    fmt_num(rb)
                ),
            );
            return None;
        }
        let along = (ra * ra - rb * rb + d * d) / (2.0 * d);
        let h = (ra * ra - along * along).max(0.0).sqrt();
        let (ux, uy) = ((cb.x - ca.x) / d, (cb.y - ca.y) / d);
        let base = P::new(ca.x + along * ux, ca.y + along * uy);
        let p = P::new(base.x - h * uy, base.y + h * ux);
        if h < 1e-4 {
            // Rims that touch: one place, whatever `take=` says.
            return Some(vec![p]);
        }
        Some(vec![p, P::new(base.x + h * uy, base.y - h * ux)])
    }

    /// Where a rim crosses a named stroke: every **straight** segment puts its
    /// two roots in, and only the roots that land on the segment count.
    ///
    /// Counting the segment and not the whole line through it is what TikZ does
    /// too — `(B) -- (F)` is the piece that was written — and it is what makes a
    /// circle crossed once need no `take=`.
    ///
    /// A closed stroke brings its closing edge: it is a segment like the rest,
    /// the one TikZ adds when it reads `cycle` as a `--` back to the start.
    pub(super) fn rim_stroke(
        &mut self,
        rim: &str,
        line: &str,
        c: P,
        r: f32,
        path: &geom::Path,
        at: At,
    ) -> Option<Vec<P>> {
        let segs = self.edges_of(line, path, at)?;
        let mut spots: Vec<P> = Vec::new();
        let mut spot_cells = HashMap::<(SpotAxis, SpotAxis), P>::new();
        let mut nearest = f32::INFINITY;
        for (a, b) in &segs {
            let (ex, ey) = (b.x - a.x, b.y - a.y);
            let ee = ex * ex + ey * ey;
            let (dx, dy) = (a.x - c.x, a.y - c.y);
            // How close the segment comes to the centre, for the message when
            // nothing lands: the foot of the perpendicular, clamped to the piece.
            let t = (-(dx * ex + dy * ey) / ee).clamp(0.0, 1.0);
            nearest = nearest.min((a.x + t * ex - c.x).hypot(a.y + t * ey - c.y));
            if ee < 1e-12 {
                continue;
            }
            // |a + t·e − c|² = r², in t.
            let de = dx * ex + dy * ey;
            let dd = dx * dx + dy * dy - r * r;
            let disc = de * de - ee * dd;
            let tol = 1e-6 * (de * de).abs().max((ee * dd).abs()).max(1.0);
            if disc < -tol {
                continue;
            }
            let root = disc.max(0.0).sqrt();
            for t in [(-de - root) / ee, (-de + root) / ee] {
                if !(-1e-5..=1.0 + 1e-5).contains(&t) {
                    continue;
                }
                // Keep roundoff at a segment end, but return the point on the
                // segment rather than the slightly out-of-range root.
                let t = t.clamp(0.0, 1.0);
                let p = P::new(a.x + t * ex, a.y + t * ey);
                // A vertex joins two segments, and both find the same place.
                if !p.x.is_finite() || !p.y.is_finite() {
                    spots.push(p);
                    continue;
                }
                let cell = (SpotAxis::of(p.x), SpotAxis::of(p.y));
                let x_cells = cell.0.neighbors();
                let y_cells = cell.1.neighbors();
                let duplicate = x_cells.iter().any(|x| {
                    y_cells.iter().any(|y| {
                        spot_cells.get(&(*x, *y)).is_some_and(|q| {
                            (q.x - p.x).abs() < 1e-3 && (q.y - p.y).abs() < 1e-3
                        })
                    })
                });
                if !duplicate {
                    spots.push(p);
                    spot_cells.insert(cell, p);
                }
            }
        }
        if spots.is_empty() {
            self.note(
                at,
                format!(
                    "`{rim}` and `{line}` do not intersect: this segment comes nearest to the center at {}, radius {}",
                    fmt_num(nearest),
                    fmt_num(r)
                ),
            );
            return None;
        }
        Some(spots)
    }

    /// The straight edges a named stroke offers, its closing edge included.
    ///
    /// A curve is refused by name: a cubic has no closed form to solve, and
    /// sampling it would make the answer as good as the step, so `meet` says
    /// which stroke it could not read instead.
    pub(super) fn edges_of(
        &mut self,
        name: &str,
        path: &geom::Path,
        at: At,
    ) -> Option<Vec<(P, P)>> {
        let mut segs: Vec<(P, P)> = Vec::new();
        for seg in &path.segs {
            match seg {
                geom::Seg::Line { a, b } => segs.push((*a, *b)),
                _ => {
                    self.note(at, format!("`{name}` contains curves: `meet` currently handles only straight segments"));
                    return None;
                }
            }
        }
        // The closing edge is not in `segs`: a closed path stores it as a flag,
        // not a segment. A loop is a loop at every point, so a `meet` against
        // one has to see the last edge as well.
        if path.closed
            && let (Some(&(_, last)), Some(&(first, _))) = (segs.last(), segs.first())
            && (last.x - first.x).hypot(last.y - first.y) > 1e-9
        {
            segs.push((last, first));
        }
        Some(segs)
    }

    /// Where two named strokes cross.
    ///
    /// Every pair of straight edges meets at most once — two lines solve each
    /// other with one 2×2 — and only a meeting that lands on both pieces counts,
    /// so a crossing of the two lines *through* the pieces but outside them is
    /// not one. Parallel edges are skipped by the same test that finds the
    /// others: the determinant is zero and there is nothing to divide.
    pub(super) fn stroke_stroke(
        &mut self,
        an: &str,
        bn: &str,
        pa: &geom::Path,
        pb: &geom::Path,
        at: At,
    ) -> Option<Vec<P>> {
        let ea = self.edges_of(an, pa, at)?;
        let eb = self.edges_of(bn, pb, at)?;
        if ea
            .len()
            .checked_mul(eb.len())
            .is_none_or(|pairs| pairs > MAX_MEET_SEGMENT_PAIRS)
        {
            self.note(
                at,
                format!(
                    "`meet` compares segment pairs and is limited to {MAX_MEET_SEGMENT_PAIRS} pairs; simplify one or both paths"
                ),
            );
            return None;
        }
        let mut spots: Vec<P> = Vec::new();
        let mut spot_cells = HashMap::<(SpotAxis, SpotAxis), P>::new();
        for (a1, a2) in &ea {
            for (b1, b2) in &eb {
                let (rx, ry) = (a2.x - a1.x, a2.y - a1.y);
                let (sx, sy) = (b2.x - b1.x, b2.y - b1.y);
                let den = rx * sy - ry * sx;
                // Zero means parallel, or the same edge twice, which is not a
                // crossing either. The bound is relative to the two lengths,
                // so a long edge and a short one are judged by the angle
                // between them rather than by the numbers they happen to have.
                if den.abs() <= 1e-9 * (rx.hypot(ry) * sx.hypot(sy)).max(1e-9) {
                    continue;
                }
                let (qx, qy) = (b1.x - a1.x, b1.y - a1.y);
                let t = (qx * sy - qy * sx) / den;
                let u = (qx * ry - qy * rx) / den;
                if !(-1e-5..=1.0 + 1e-5).contains(&t)
                    || !(-1e-5..=1.0 + 1e-5).contains(&u)
                {
                    continue;
                }
                // Snap a tolerated endpoint overrun to that segment's end;
                // when both roots are interior, average their roundoff.
                let tc = t.clamp(0.0, 1.0);
                let uc = u.clamp(0.0, 1.0);
                let pa = P::new(a1.x + tc * rx, a1.y + tc * ry);
                let pb = P::new(b1.x + uc * sx, b1.y + uc * sy);
                let p = if tc != t {
                    pa
                } else if uc != u {
                    pb
                } else {
                    P::new((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0)
                };
                // A vertex joins two edges, and both find the same place.
                if !p.x.is_finite() || !p.y.is_finite() {
                    spots.push(p);
                    continue;
                }
                let cell = (SpotAxis::of(p.x), SpotAxis::of(p.y));
                let x_cells = cell.0.neighbors();
                let y_cells = cell.1.neighbors();
                let duplicate = x_cells.iter().any(|x| {
                    y_cells.iter().any(|y| {
                        spot_cells.get(&(*x, *y)).is_some_and(|q| {
                            (q.x - p.x).abs() < 1e-3 && (q.y - p.y).abs() < 1e-3
                        })
                    })
                });
                if !duplicate {
                    spots.push(p);
                    spot_cells.insert(cell, p);
                }
            }
        }
        if spots.is_empty() {
            self.note(
                at,
                format!("`{an}` and `{bn}` do not intersect: none of the written segments crosses another"),
            );
            return None;
        }
        Some(spots)
    }

    /// Which of the crossings `take=` names, or the message that says why the
    /// statement cannot tell them apart.
    pub(super) fn pick(
        &mut self,
        spots: Vec<P>,
        take: Option<(i8, i8)>,
        at: At,
        what: &str,
    ) -> Option<P> {
        if spots.len() == 1 {
            return spots.first().copied();
        }
        let Some(dir) = take else {
            let count = if spots.len() == 2 {
                "two".to_string()
            } else {
                spots.len().to_string()
            };
            self.note(
                at,
                format!("{what} meet at {count} points: `take=above` (or below / left / right) says which one"),
            );
            return None;
        };
        // The direction is read in the statement's own frame, the same way a
        // relative placement is: a turned group turns "above" with it.
        let dir = {
            let here = at.xf.apply(P::new(0.0, 0.0));
            let step = at.xf.apply(P::new(f32::from(dir.0), f32::from(dir.1)));
            (step.x - here.x, step.y - here.y)
        };
        let mut scored: Vec<(f32, P)> = spots
            .into_iter()
            .map(|p| (p.x * dir.0 + p.y * dir.1, p))
            .collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0));
        if (scored[0].0 - scored[1].0).abs() < 1e-4 {
            self.note(
                at,
                "Some intersection points tie in this direction: choose another `take=` direction".into(),
            );
            return None;
        }
        Some(scored[0].1)
    }

    /// A turned box: four corners in the statement's own space, as one closed
    /// stroke. The two corners are opposite ones, so their min/max would
    /// describe a different, smaller shape (28×28 at 30° came out 10×38).
    pub(super) fn box_path(
        &mut self,
        a: P,
        b: P,
        xf: Xf,
        corner: f32,
        style: Style,
        line: u32,
    ) -> Item {
        let corners = [a, P::new(b.x, a.y), b, P::new(a.x, b.y)];
        let pts: Vec<P> = corners.iter().map(|p| xf.apply(*p)).collect();
        self.stroked(pts, true, Corners::All(corner), style, line)
    }

    /// An ellipse as four cubic quarters, in world space.
    ///
    /// SVG's `<ellipse>` has no rotation, so a turned group cannot keep one:
    /// the same reason a turned `rect` becomes a closed path. The control
    /// points use the same `κ = 0.5522847` as `corner=`, which is the number
    /// that makes a cubic quarter match a quarter circle.
    pub(super) fn oval_path(&self, a: P, b: P, xf: Xf, style: Style) -> Item {
        let center = P::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let (rx, ry) = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
        let c = xf.apply(center);
        let u = {
            let p = xf.apply(P::new(center.x + rx, center.y));
            (p.x - c.x, p.y - c.y)
        };
        let v = {
            let p = xf.apply(P::new(center.x, center.y + ry));
            (p.x - c.x, p.y - c.y)
        };
        Self::oval_axes(c, u, v, style)
    }

    pub(super) fn oval_axes(c: P, u: (f32, f32), v: (f32, f32), style: Style) -> Item {
        let at = |su: f32, sv: f32| {
            P::new(c.x + su * u.0 + sv * v.0, c.y + su * u.1 + sv * v.1)
        };
        let kappa = 0.552_284_7;
        let p0 = at(1.0, 0.0);
        let p1 = at(0.0, 1.0);
        let p2 = at(-1.0, 0.0);
        let p3 = at(0.0, -1.0);
        let segs = [
            (p1, at(1.0, kappa), at(kappa, 1.0)),
            (p2, at(-kappa, 1.0), at(-1.0, kappa)),
            (p3, at(-1.0, -kappa), at(-kappa, -1.0)),
            (p0, at(kappa, -1.0), at(1.0, -kappa)),
        ]
        .into_iter()
        .map(|(to, c1, c2)| Seg::Curve { c1, c2, to })
        .collect();
        Item::path(p0, segs, true, style)
    }

    /// `corner=`: how far each edge is cut back at a vertex — TikZ's *inset*,
    /// not a radius. On a right angle the two are the same number; on any other
    /// angle they are not, and the one that reads "how much of the corner is
    /// gone" is the one an author can measure.
    ///
    /// The number is **not** multiplied by `scale`: TikZ keeps the inset out of
    /// the transformation ("the inset is *not* scaled if you use a scaling
    /// option like `scale=2`", `pgfmanual-en-tikz-paths.tex:393`), so it belongs
    /// with `width` and `size`, not with the coordinates.
    ///
    /// One number rounds every corner; a list rounds them one by one, in the
    /// order the path reaches them — TikZ's `[rounded corners=10pt] … [sharp
    /// corners] … [rounded corners=5pt]`, which changes the number partway
    /// along the same path.
    ///
    /// A negative inset is not a corner anyone can ask for, so it is refused
    /// where it is written rather than read as zero and forgotten.
    pub(super) fn corner(&mut self, keys: &mut Keys) -> Corners {
        let Some(k) = keys.take("corner") else {
            return Corners::All(0.0);
        };
        let Some(nums) = k.value.as_ref().and_then(numbers_of) else {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`corner=` requires a number or a list with one number per corner, such as `corner=(10, 10, 0, 5)`"
                    .into(),
            });
            return Corners::All(0.0);
        };
        if let Some((i, bad)) = nums.iter().enumerate().find(|(_, d)| **d < 0.0) {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "The number {} of `corner=` is {}: the cut cannot be negative; write 0 for a sharp corner",
                    i + 1,
                    fmt_num(*bad)
                ),
            });
            return Corners::All(0.0);
        }
        match nums.len() {
            1 => Corners::All(nums[0]),
            _ => Corners::Each(nums),
        }
    }

    /// The `corner=` of a shape whose four corners are one number by
    /// construction.
    ///
    /// A list is refused rather than read as its first entry: a box with two
    /// round corners is a closed four-point `line`, and saying so is more use
    /// than rounding the wrong two.
    pub(super) fn corner_num(&mut self, keys: &mut Keys, line: u32, shape: &str) -> f32 {
        match self.corner(keys) {
            Corners::All(d) => d,
            Corners::Each(_) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "The four corners of {shape} can only be rounded equally: `corner=` takes one number; for unequal corners, write a closed four-point `line`"
                    ),
                });
                0.0
            }
        }
    }

    /// One stroke, rounded or not.
    ///
    /// `corner = 0` — and every path too short to round — keeps `Item::Line`, so
    /// a figure that never asks for a corner is byte-for-byte what it was
    /// before the key existed. Otherwise the polyline becomes one
    /// `Item::Path`: each vertex replaced by a single cubic, one `cap` at each
    /// real end, one style throughout.
    ///
    /// A corner that cannot fit is reported, not clipped: TikZ warns that
    /// "very short line segments … may cause inadvertent effects"
    /// (`pgfmanual-en-tikz-paths.tex:421`), which is exactly the silent
    /// degradation this language does not do.
    /// A `line` whose steps are not all straight: `sin` and `cos` each make one
    /// cubic between two points, a `-|` or `|-` step two straight pieces through
    /// its corner, and the plain steps stay one straight piece.
    pub(super) fn curved(
        &self,
        pts: Vec<P>,
        steps: &[Leg],
        closed: bool,
        style: Style,
    ) -> Item {
        let mut segs = Vec::with_capacity(steps.len() + 1 + usize::from(closed));
        for (i, step) in steps.iter().enumerate() {
            let (a, b) = (pts[i], pts[i + 1]);
            match step {
                Leg::Line => segs.push(Seg::Line(b)),
                Leg::Sin => segs.push(geom::sine(a, b)),
                Leg::Cos => segs.push(geom::cosine(a, b)),
                // Two straight pieces through the corner. A half that is
                // already no length — the two ends line up — is left out, so a
                // step that is really straight stays one segment.
                Leg::Across | Leg::Down => {
                    let corner = corner_of(a, b, *step);
                    if same_point(corner, b) {
                        segs.push(Seg::Line(b));
                    } else {
                        if !same_point(a, corner) {
                            segs.push(Seg::Line(corner));
                        }
                        segs.push(Seg::Line(b));
                    }
                }
            }
        }
        if closed {
            segs.push(Seg::Line(pts[0]));
        }
        Item::path(pts[0], segs, closed, style)
    }

    pub(super) fn stroked(
        &mut self,
        pts: Vec<P>,
        closed: bool,
        corner: Corners,
        style: Style,
        line: u32,
    ) -> Item {
        if corner.asked() && pts.len() >= 2 {
            let Some(insets) = corner.per_vertex(pts.len(), closed) else {
                let corners = corner_count(pts.len(), closed);
                let given = match &corner {
                    Corners::All(_) => 1,
                    Corners::Each(v) => v.len(),
                };
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`corner=` got {given} numbers, but this polyline has {corners} corners{}; give one number per corner, or one number for all corners",
                        if closed { " (every vertex of a closed line is a corner)" } else { " (the two ends of an open line are not corners)" }
                    ),
                });
                return Item::Line { pts, closed, style };
            };
            match geom::rounded(&pts, closed, &insets) {
                Ok((start, segs)) => {
                    return Item::path(start, segs, closed, style);
                }
                Err(too_short) => {
                    let cuts = if too_short.head == too_short.tail {
                        format!("each end needs a cut of {}", fmt_num(too_short.head))
                    } else {
                        format!(
                            "the two ends need cuts of {} and {}",
                            fmt_num(too_short.head),
                            fmt_num(too_short.tail)
                        )
                    };
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!(
                            "`corner=` does not fit: the segment from vertex ({}, {}) to ({}, {}) has length {}, {cuts}, {} required in total; reduce `corner` or lengthen this segment",
                            fmt_num(too_short.from.x),
                            fmt_num(too_short.from.y),
                            fmt_num(too_short.to.x),
                            fmt_num(too_short.to.y),
                            fmt_num(too_short.len),
                            fmt_num(too_short.need),
                        ),
                    })
                }
            }
        }
        Item::Line { pts, closed, style }
    }
}
