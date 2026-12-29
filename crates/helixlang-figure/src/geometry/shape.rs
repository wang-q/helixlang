//! Named closed shapes and their anchors.

use crate::ir::{Bounds, P};

/// A named closed shape, as the fifteen common anchors see it.
///
/// The frame is carried by vectors rather than by an angle, so a shape drawn
/// inside a turned, scaled `group` reports the anchors it actually has: `u` is
/// half of its own east edge, already in world space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// Middle of the shape, in world space.
    pub center: P,
    /// Half the shape's own width, as a world vector.
    pub u: (f32, f32),
    /// Half the shape's own height, as a world vector.
    pub v: (f32, f32),
    /// Which curve the border follows.
    pub kind: ShapeKind,
    /// Where the shape's baseline sits, as a fraction of `v` along it: `0.0` is
    /// the middle, negative is below.
    ///
    /// A fraction rather than a distance so a turned or scaled `group` carries
    /// it the way it carries `v`. A shape with no words has no baseline of its
    /// own, and answers `0.0` — its `base` is its middle, which is what PGF's
    /// `coordinate` shape does (`pgfmoduleshapes.code.tex:866`).
    pub base: f32,
    /// Where `mid` sits, in the same fraction: half a lower-case `x` above the
    /// baseline (`pgfmoduleshapes.code.tex:1025`).
    ///
    /// Its own field rather than a fixed shift from `base`: the `x` belongs to
    /// the face the words were set in, and the shape is not told which one that
    /// was. Equal to `base` when there are no words.
    pub mid: f32,
    /// The border's own angle, in degrees, read in the shape's frame and turned
    /// about the middle. TikZ's `shape border rotate`, which moves the border
    /// and leaves the words where they are
    /// (`pgfmanual-en-tikz-shapes.tex:690-700`). Zero for every border that is
    /// not a polygon, and for a polygon nobody turned.
    pub tilt: f32,
}

/// The borders a named shape can have.
///
/// A box and an ellipse are both `|u|` by `|v|` around the centre, but the ray
/// leaves them at different places: a box at `max(|α|, |β|) = 1`, an ellipse at
/// `α² + β² = 1`. A circle is the ellipse with `|u| = |v|`; it stays its own
/// arm because a circle has one radius, which `meet` and the diagnostics ask
/// for and an ellipse cannot answer.
///
/// A diamond, a triangle, a dart and a trapezium are polygons, and are told
/// apart only by [`ShapeKind::polygon`]. The first three are inscribed in the
/// box; the trapezium's bottom edge is wider than it (see [`poly`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShapeKind {
    /// Four straight sides.
    Box,
    /// Round, with a single radius.
    Circle,
    /// Round, with two half axes.
    Ellipse,
    /// Four sides through the middle of each side of the box: a rhombus.
    Diamond,
    /// Three sides: the middle of the top side, and both lower corners.
    Triangle,
    /// Four sides with one of them folded in: the point east, the two tails
    /// west, and a notch between them.
    Dart,
    /// Four sides, the top one the box's width and the bottom one wider: both
    /// sides lean out at 60°.
    Trapezium,
}

/// Half of PGF's `dart tail angle`, which is 135° (`pgflibraryshapes.geometric.code.tex:3001`).
pub const DART_TAIL_HALF: f32 = 67.5;

/// PGF's `trapezium left angle` and `trapezium right angle`, both 60° by default
/// (`pgflibraryshapes.geometric.code.tex:930-936`).
pub const TRAPEZIUM_ANGLE: f32 = 60.0;

/// The polygon a border follows, as multiples of the two half-axes.
///
/// Clockwise from the top, and every vertex inscribed in the box: the diamond's
/// are its four side midpoints, the triangle's are the middle of the top side
/// and the two lower corners, the dart's are the middle of the east side, the
/// two west corners, and a notch between them. A triangle's apex angle is
/// therefore `2·atan(width / (2·height))`, which a box grown around words
/// fixes at 60° — the angle TikZ's `isosceles triangle` opens at by default.
/// Empty for the borders that are not polygons.
///
/// The trapezium is the one border wider than its box: its top edge is the
/// box's width and its two sides lean out at [`TRAPEZIUM_ANGLE`], so the bottom
/// runs from `-1 - ext` to `1 + ext`. TikZ builds the shape the same way —
/// `leftextension` is `2·half height·cot(angle)`, added to the lower corners
/// and not to the upper ones (`:1008-1012`, `:1120-1146`) — and the words' box
/// is the top edge, which is why its bottom hangs outside it.
///
/// `ratio` is the box's half-height over its half-width. The dart reads it
/// for its notch, which is a fraction of the **height**, so the same tail angle
/// cuts deeper into a tall box than into a wide one; the trapezium reads it for
/// the same reason, its extensions being fractions of the height too. `tilt` is
/// the border's own angle (degrees), turned in the shape's frame about the
/// middle — which is a rotation of (multiples × the two axis lengths), not of
/// the multiples themselves, and turned back afterwards.
pub fn poly(kind: ShapeKind, half: (f32, f32), tilt: f32) -> ([(f32, f32); 4], usize) {
    let ratio = if half.0 != 0.0 && half.1 != 0.0 {
        half.1 / half.0
    } else {
        1.0
    };
    let (mut pts, n) = kind.polygon(ratio);
    if tilt == 0.0 || half.0 == 0.0 || half.1 == 0.0 {
        return (pts, n);
    }
    let (sin, cos) = tilt.to_radians().sin_cos();
    for p in &mut pts[..n] {
        let (x, y) = (p.0 * half.0, p.1 * half.1);
        *p = ((x * cos - y * sin) / half.0, (x * sin + y * cos) / half.1);
    }
    (pts, n)
}

impl ShapeKind {
    /// Whether the border is a polygon rather than a box or a curve.
    pub fn is_polygon(self) -> bool {
        matches!(
            self,
            Self::Diamond | Self::Triangle | Self::Dart | Self::Trapezium
        )
    }

    /// The polygon this border follows, before any border turn.
    pub fn polygon(self, ratio: f32) -> ([(f32, f32); 4], usize) {
        match self {
            Self::Diamond => ([(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)], 4),
            Self::Triangle => ([(0.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (0.0, 0.0)], 3),
            Self::Dart => {
                // PGF's dart points east: the point is the middle of the east
                // side, the two tails are the west corners, and the notch is
                // `cot(tail angle / 2)` half-heights in from the west side
                // (`libraries/shapes/pgflibraryshapes.geometric.code.tex:3108-3126`,
                // `:3168-3178`). TikZ builds the shape around the words' frame,
                // where the tail angle also fixes the length; here the box is
                // written, so it fixes only the notch and the point's angle
                // follows from the box.
                let notch = ratio / DART_TAIL_HALF.to_radians().tan();
                (
                    [(1.0, 0.0), (-1.0, -1.0), (-1.0 + notch, 0.0), (-1.0, 1.0)],
                    4,
                )
            }
            Self::Trapezium => {
                // `left extension` is `2·half height·cot(angle)`, so in half
                // widths it is `2·ratio·cot`: the same 60° side cuts a wider
                // base out of a tall box than out of a short one.
                let ext = 2.0 * ratio / TRAPEZIUM_ANGLE.to_radians().tan();
                (
                    [
                        (-1.0, 1.0),
                        (1.0, 1.0),
                        (1.0 + ext, -1.0),
                        (-1.0 - ext, -1.0),
                    ],
                    4,
                )
            }
            _ => ([(0.0, 0.0); 4], 0),
        }
    }

    /// Where a ray through the centre leaves the polygon, as multiples of the
    /// two half-axes.
    ///
    /// The ray is a direction in the same multiples: `(1, 0)` is the box's east
    /// edge, `(1, 1)` its north-east corner. A box answers `(1, 1)` with the
    /// corner itself; a diamond answers with the middle of its north-east side
    /// — the same place PGF's `north east` anchor names
    /// (`pgflibraryshapes.geometric.code.tex:298-302`) — and a triangle with
    /// wherever its slant happens to be. A ray that hits nothing answers the
    /// centre, which is what a ray of no length asks for.
    pub fn reach(pts: &[(f32, f32)], dir: (f32, f32)) -> (f32, f32) {
        Self::leave(pts, (0.0, 0.0), dir).unwrap_or((0.0, 0.0))
    }

    /// Where a ray from `from` in `dir` leaves the polygon, or `None` for one
    /// that meets no edge.
    ///
    /// The first edge it crosses, so a ray that starts inside a notched border
    /// leaves through the notch's side and not through the far one. Used by
    /// [`ShapeKind::reach`] for a ray from the middle, and by a shape's baseline
    /// words, which travel sideways from a point on the baseline rather than
    /// from the middle (PGF's `base east` on a trapezium is the border point
    /// reached from the basepoint, `pgflibraryshapes.geometric.code.tex:1337`).
    pub fn leave(
        pts: &[(f32, f32)],
        from: (f32, f32),
        dir: (f32, f32),
    ) -> Option<(f32, f32)> {
        let (dx, dy) = dir;
        let mut best = f32::INFINITY;
        for (i, p) in pts.iter().enumerate() {
            let q = pts[(i + 1) % pts.len()];
            let (ex, ey) = (q.0 - p.0, q.1 - p.1);
            // `from + t·dir = p + s·e`, solved for `t` first by crossing both
            // sides with the edge, then for `s` by crossing with the ray.
            let den = dx * ey - dy * ex;
            if den.abs() < 1e-9 {
                continue;
            }
            let (fx, fy) = (p.0 - from.0, p.1 - from.1);
            let t = (fx * ey - fy * ex) / den;
            if t <= 0.0 {
                continue;
            }
            let s = if ex.abs() > ey.abs() {
                (from.0 + t * dx - p.0) / ex
            } else {
                (from.1 + t * dy - p.1) / ey
            };
            if !(-1e-6..=1.0 + 1e-6).contains(&s) {
                continue;
            }
            best = best.min(t);
        }
        if best.is_finite() {
            Some((from.0 + best * dx, from.1 + best * dy))
        } else {
            None
        }
    }

    /// Whether a point given in the same multiples is inside the polygon.
    ///
    /// The crossing number, not a sign test: a dart would need the one and the
    /// other kinds are convex only by accident. Used to ask whether words fit.
    pub fn holds(pts: &[(f32, f32)], p: (f32, f32)) -> bool {
        if pts.is_empty() {
            return false;
        }
        let mut inside = false;
        for (i, a) in pts.iter().enumerate() {
            let b = pts[(i + 1) % pts.len()];
            if (a.1 > p.1) != (b.1 > p.1) {
                let x = a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1);
                if p.0 < x {
                    inside = !inside;
                }
            }
        }
        inside
    }
}

impl Shape {
    /// The point one anchor names, or `None` for a word that is not an anchor.
    ///
    /// The nine words are the compass points and `center`, spelled with
    /// underscores because a coordinate may not contain a space.
    /// Where a ray from the centre along `dir` leaves the shape.
    ///
    /// TikZ trims every path that names a node to that node's border
    /// (`\pgfpointshapeborder`), which is what makes `(a) -- (b)` look like two
    /// boxes joined instead of two centres joined. A box is met where the ray
    /// crosses one of its sides; a circle where it crosses the rim.
    ///
    /// The direction is the path's **own** — the way it is travelling when it
    /// arrives — not the way to the other end. For a straight line the two are
    /// the same thing; for a bent one they are not, and using the chord leaves
    /// the arrow stabbing the shape at 45° when it should graze it
    /// (`tikzlibrarytopaths.code.tex:252-345`).
    pub fn border_dir(&self, dir: (f32, f32)) -> P {
        let (dx, dy) = dir;
        let len = (dx * dx + dy * dy).sqrt();
        if len == 0.0 {
            return self.center;
        }
        match self.kind {
            ShapeKind::Circle => {
                let r = (self.u.0 * self.u.0 + self.u.1 * self.u.1).sqrt();
                return P::new(
                    self.center.x + dx / len * r,
                    self.center.y + dy / len * r,
                );
            }
            ShapeKind::Ellipse => {
                // `d = α·u + β·v`, and the border is `α² + β² = 1`: the ray
                // `t·d` leaves at `t = 1 / hypot(α, β)`. With `|u| = |v| = r`
                // this is the circle formula, but the circle keeps its own arm
                // so its bytes do not move.
                let det = self.u.0 * self.v.1 - self.u.1 * self.v.0;
                if det.abs() < 1e-9 {
                    return self.center;
                }
                let a = (dx * self.v.1 - dy * self.v.0) / det;
                let b = (self.u.0 * dy - self.u.1 * dx) / det;
                let t = 1.0 / (a * a + b * b).sqrt();
                return P::new(self.center.x + dx * t, self.center.y + dy * t);
            }
            ShapeKind::Diamond
            | ShapeKind::Triangle
            | ShapeKind::Dart
            | ShapeKind::Trapezium => {
                // The ray, read in the shape's own frame: `a` and `b` are the
                // multiples of the two half-axes it is made of.
                let uu = self.u.0 * self.u.0 + self.u.1 * self.u.1;
                let vv = self.v.0 * self.v.0 + self.v.1 * self.v.1;
                if uu < 1e-12 || vv < 1e-12 {
                    return self.center;
                }
                let a = (dx * self.u.0 + dy * self.u.1) / uu;
                let b = (dx * self.v.0 + dy * self.v.1) / vv;
                let (pts, n) = self.poly();
                let (fx, fy) = ShapeKind::reach(&pts[..n], (a, b));
                return self.own(fx, fy);
            }
            ShapeKind::Box => {}
        }
        // In the shape's own frame the box is |α|, |β| ≤ 1 around the centre, so
        // the ray reaches a side when max(|α|, |β|) = 1: dividing the offset by
        // that factor puts it on the border.
        let det = self.u.0 * self.v.1 - self.u.1 * self.v.0;
        if det.abs() < 1e-9 {
            return self.center;
        }
        let a = (dx * self.v.1 - dy * self.v.0) / det;
        let b = (self.u.0 * dy - self.u.1 * dx) / det;
        let reach = a.abs().max(b.abs());
        if reach == 0.0 {
            return self.center;
        }
        P::new(self.center.x + dx / reach, self.center.y + dy / reach)
    }

    /// The same, for a ray aimed at a point: `border(at + dir)`.
    pub fn border(&self, toward: P) -> P {
        self.border_dir((toward.x - self.center.x, toward.y - self.center.y))
    }

    /// Where a step written with direction words starts: `beside("r","right",90)`.
    ///
    /// One word names a side, and a side is answered like any other ray, so
    /// `beside("r","left",0)` is `anchor("r","west")`. Two words name a **corner**, and on a box a
    /// corner is a place, not where the diagonal ray happens to cross a side:
    /// PGF's rectangle anchors are the corners themselves
    /// (`tex/generic/pgf/modules/pgfmoduleshapes.code.tex:1065`), so
    /// `beside("r","right above",0)` and `anchor("r","north_east")` have to be one point. A 70×50
    /// box is the case that shows it — the 45° ray leaves the top side 10 pixels
    /// left of the corner. A round shape has no corner to stand on, so there the
    /// ray leaves the curve, which is what `anchor("c","north_east")` does too.
    pub fn step_edge(&self, dir: (f32, f32)) -> P {
        if self.kind == ShapeKind::Box {
            // Cosines, not dot products: a box turned a quarter turn has its
            // axis vector a hair off zero, and `right` must still be a side.
            let (ux, uy) = unit(self.u);
            let (vx, vy) = unit(self.v);
            let a = dir.0 * ux + dir.1 * uy;
            let b = dir.0 * vx + dir.1 * vy;
            if a.abs() > 1e-4 && b.abs() > 1e-4 {
                return P::new(
                    self.center.x + a.signum() * self.u.0 + b.signum() * self.v.0,
                    self.center.y + a.signum() * self.u.1 + b.signum() * self.v.1,
                );
            }
        }
        self.border_dir(dir)
    }

    /// The direction a ray at `deg` travels, in world space.
    ///
    /// The angle is read in the shape's **own** frame: `90` is toward the top of
    /// the shape however the shape is turned, so a box in a turned `group`
    /// answers `30` where its `east` side has turned to.
    pub fn dir_at(&self, deg: f32) -> (f32, f32) {
        let (sin, cos) = deg.to_radians().sin_cos();
        let (ux, uy) = unit(self.u);
        let (vx, vy) = unit(self.v);
        let (dx, dy) = (cos * ux + sin * vx, cos * uy + sin * vy);
        let len = (dx * dx + dy * dy).sqrt();
        if len == 0.0 {
            (1.0, 0.0)
        } else {
            (dx / len, dy / len)
        }
    }

    /// Where a ray at `deg` (in the shape's own frame) leaves the border.
    pub fn border_at(&self, deg: f32) -> P {
        let (dx, dy) = self.dir_at(deg);
        self.border_dir((dx, dy))
    }

    /// Use a direction or an angle, e.g. `anchor("a","north")` or `anchor("a",30)`.
    ///
    /// An angle means the place a ray at that angle leaves the border, which is
    /// TikZ's unnamed node anchor (`\pgfpointborderrectangle`). The ray is read
    /// in the shape's **own** frame — `u` and `v` are its half-axes — so a box
    /// inside a turned `group` has `a.30` turned with it, exactly as `a.north`
    /// is.
    pub fn anchor(&self, word: &str) -> Option<P> {
        if let Ok(deg) = word.parse::<f32>() {
            return Some(self.border_at(deg));
        }
        // The words that name a corner or a side of a trapezium: its own eight,
        // which name edges rather than rays, so neither `sign` nor the ray
        // table can hold them.
        if self.kind == ShapeKind::Trapezium
            && let Some((edge, corner)) = Shape::trapezium_word(word)
        {
            let (pts, n) = self.poly();
            let a = pts[edge % n];
            let p = if corner {
                a
            } else {
                let b = pts[(edge + 1) % n];
                ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
            };
            return Some(self.own(p.0, p.1));
        }
        // The words that name a line come next: their height in the shape's
        // own frame is a fraction, not a sign, so `Shape::sign` cannot hold
        // them.
        if let Some(sx) = Shape::base_sign(word) {
            return Some(self.line_end(sx, self.base));
        }
        if let Some(sx) = Shape::mid_sign(word) {
            return Some(self.line_end(sx, self.mid));
        }
        let (sx, sy) = Shape::sign(word)?;
        // A polygon's compass words are all on its slanted border, so each of
        // them is the ray it names: a triangle's `east` is where the horizontal
        // ray leaves the slant, not the right edge of the box. PGF spells those
        // anchors that way too (`pgf@anchor@isosceles triangle@border`).
        if self.kind.is_polygon() {
            return Some(self.border_dir((
                sx * self.u.0 + sy * self.v.0,
                sx * self.u.1 + sy * self.v.1,
            )));
        }
        if sx == 0.0 || sy == 0.0 {
            return Some(self.own(sx, sy));
        }
        // A diagonal word is the box's corner, and on a round shape the corner
        // is outside the curve: what it names there is the place the ray toward
        // that corner leaves the border. PGF writes the same anchor as
        // `0.707107 · (half axis, half axis)` for both its circle and its
        // ellipse (`pgfmoduleshapes.code.tex:1286`,
        // `pgflibraryshapes.geometric.code.tex:148`), which is this point.
        if self.kind == ShapeKind::Box {
            return Some(self.own(sx, sy));
        }
        Some(
            self.border_dir((
                sx * self.u.0 + sy * self.v.0,
                sx * self.u.1 + sy * self.v.1,
            )),
        )
    }

    /// A point of the shape's own frame, `(sx, sy)` being the multiples of the
    /// two half-axes that reach it. Both half-axes are world vectors, so a
    /// turned shape answers with turned points.
    fn own(&self, sx: f32, sy: f32) -> P {
        P::new(
            self.center.x + sx * self.u.0 + sy * self.v.0,
            self.center.y + sx * self.u.1 + sy * self.v.1,
        )
    }

    /// The end of a word that names the baseline or the midline: `base`,
    /// `base_east`, `mid_east` and the rest.
    ///
    /// On a polygon the end is where a horizontal ray from that line leaves the
    /// border, which is what PGF's `base east` is on an isosceles triangle, a
    /// dart and a trapezium (`pgflibraryshapes.geometric.code.tex:2225`,
    /// `:3377`, `:1337`); on a box, a circle and an ellipse it is the
    /// box's own edge at that height, as PGF's rectangle and circle write it
    /// (`pgfmoduleshapes.code.tex:1064`, `:1273`).
    fn line_end(&self, sx: f32, h: f32) -> P {
        if sx != 0.0 && self.kind.is_polygon() {
            let (pts, n) = self.poly();
            if let Some((x, y)) = ShapeKind::leave(&pts[..n], (0.0, h), (sx, 0.0)) {
                return self.own(x, y);
            }
        }
        self.own(sx, h)
    }

    /// The eight words only a trapezium answers with, as an edge of its border:
    /// `true` for a corner, `false` for the middle of the side leaving that
    /// corner. The order is the border's own, clockwise from the top-left
    /// (`ShapeKind::polygon`).
    fn trapezium_word(word: &str) -> Option<(usize, bool)> {
        Some(match word {
            "top_left_corner" => (0, true),
            "top_right_corner" => (1, true),
            "bottom_right_corner" => (2, true),
            "bottom_left_corner" => (3, true),
            "top_side" => (0, false),
            "right_side" => (1, false),
            "bottom_side" => (2, false),
            "left_side" => (3, false),
            _ => return None,
        })
    }

    /// The border's polygon, in the same multiples, with the border's own angle
    /// folded in.
    ///
    /// The two half-axes are its two lengths; [`poly`] needs the box's, not the
    /// turned ones, because a turn does not change how tall the box is.
    fn poly(&self) -> ([(f32, f32); 4], usize) {
        let half = (
            (self.u.0 * self.u.0 + self.u.1 * self.u.1).sqrt(),
            (self.v.0 * self.v.0 + self.v.1 * self.v.1).sqrt(),
        );
        poly(self.kind, half, self.tilt)
    }

    /// The baseline words, as the multiple of the width they sit at: `base` is
    /// `0`, `base_west` is `-1`, `base_east` is `1`. Their height is the
    /// shape's own [`Shape::base`].
    pub fn base_sign(word: &str) -> Option<f32> {
        Some(match word {
            "base" => 0.0,
            "base_west" => -1.0,
            "base_east" => 1.0,
            _ => return None,
        })
    }

    /// The `mid` words, the same way: `mid` is `0`, `mid_west` is `-1`,
    /// `mid_east` is `1`. Their height is [`Shape::mid`].
    pub fn mid_sign(word: &str) -> Option<f32> {
        Some(match word {
            "mid" => 0.0,
            "mid_west" => -1.0,
            "mid_east" => 1.0,
            _ => return None,
        })
    }

    /// Where a word sits on the shape, as a multiple of each half-axis:
    /// `west` is `(-1, 0)`, `north_east` is `(1, 1)`, `center` is `(0, 0)`.
    ///
    /// The same table serves both readers of an anchor — a coordinate asking for
    /// a point, and a `rect` asking which of its corners is the one it is hung
    /// by (`docs/DESIGN.md`) — so the two can never disagree.
    pub fn sign(word: &str) -> Option<(f32, f32)> {
        Some(match word {
            "center" => (0.0, 0.0),
            "north" => (0.0, 1.0),
            "south" => (0.0, -1.0),
            "east" => (1.0, 0.0),
            "west" => (-1.0, 0.0),
            "north_east" => (1.0, 1.0),
            "north_west" => (-1.0, 1.0),
            "south_east" => (1.0, -1.0),
            "south_west" => (-1.0, -1.0),
            _ => return None,
        })
    }

    /// The box that contains every corner of the shape.
    ///
    /// Four corners rather than the four compass anchors: a shape that a
    /// `group` has turned has its anchors on the middle of its edges, and the
    /// box through those cuts its corners off. A `fit` frame has to cover, so
    /// it takes the corners and accepts the extra room (`docs/DESIGN.md`).
    ///
    /// A polygon's vertices are its box's edges, so the same four corners hold
    /// it, with room to spare at the two that the polygon cuts off — until a
    /// turned border leaves them behind, or a trapezium's bottom hangs outside
    /// the box, and then the border itself is what has to be covered.
    pub fn extent(&self) -> Bounds {
        if self.kind.is_polygon()
            && (self.tilt != 0.0 || self.kind == ShapeKind::Trapezium)
        {
            let pts = self.outline();
            let mut b = Bounds {
                min: pts[0],
                max: pts[0],
            };
            for p in &pts[1..] {
                b.min.x = b.min.x.min(p.x);
                b.min.y = b.min.y.min(p.y);
                b.max.x = b.max.x.max(p.x);
                b.max.y = b.max.y.max(p.y);
            }
            return b;
        }
        let dx = self.u.0.abs() + self.v.0.abs();
        let dy = self.u.1.abs() + self.v.1.abs();
        Bounds {
            min: P::new(self.center.x - dx, self.center.y - dy),
            max: P::new(self.center.x + dx, self.center.y + dy),
        }
    }

    /// The polygon a named shape's border follows, as world points.
    ///
    /// Empty for a border that is not a polygon. The points are at the size the
    /// anchors answer with, which is where a clip cuts (`region_of_shape`); the
    /// ink a `rect` draws is at the written size, which `docs/DESIGN.md` keeps
    /// apart from the anchors' one.
    pub fn outline(&self) -> Vec<P> {
        let (pts, n) = self.poly();
        pts[..n].iter().map(|&(sx, sy)| self.own(sx, sy)).collect()
    }
}

/// A half-axis as a direction: the shape's own x or y, with the length dropped.
///
/// A shape squeezed flat on that axis has no direction there, and says so with
/// `(0, 0)` — a zero vector contributes nothing to the sum, which is the
/// honest answer for a box of no height asked for `a.90`.
fn unit(v: (f32, f32)) -> (f32, f32) {
    let len = (v.0 * v.0 + v.1 * v.1).sqrt();
    if len == 0.0 {
        (0.0, 0.0)
    } else {
        (v.0 / len, v.1 / len)
    }
}

/// The words an anchor may be, for the "did you mean" hint.
pub const ANCHORS: [&str; 15] = [
    "center",
    "north",
    "south",
    "east",
    "west",
    "north_east",
    "north_west",
    "south_east",
    "south_west",
    "base",
    "base_west",
    "base_east",
    "mid",
    "mid_west",
    "mid_east",
];
