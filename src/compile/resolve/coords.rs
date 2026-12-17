//! Frames, path coordinates, and the operators that read them.

use crate::ast::{Coord, Diag, Key, Leg, Value, nearest};
use crate::compile::{Carry, Compiler, fmt_num};
use crate::ir::{Bounds, Item, P, Place, Seg, Style};
use crate::shape::{ANCHORS, Shape};
use crate::{ast, geom};

/// Translate, rotate and uniformly scale. Groups compose these; nothing else
/// does, so a `circle` stays a circle.
#[derive(Clone, Copy)]
pub(in crate::compile) struct Xf {
    pub(in crate::compile) tx: f32,
    pub(in crate::compile) ty: f32,
    pub(in crate::compile) cos: f32,
    pub(in crate::compile) sin: f32,
    pub(in crate::compile) s: f32,
}

impl Xf {
    // Tree layout has already scaled the branches, but label gaps stay in pixels.
    pub(in crate::compile) fn tree_at(self, origin: P) -> Self {
        Self {
            tx: origin.x,
            ty: origin.y,
            s: self.s.signum(),
            ..self
        }
    }

    pub(in crate::compile) const IDENTITY: Xf = Xf {
        tx: 0.0,
        ty: 0.0,
        cos: 1.0,
        sin: 0.0,
        s: 1.0,
    };

    /// Keep quarter turns exact so a transformed tangent stays tangent.
    pub(in crate::compile) fn group(origin: P, degrees: f32, scale: f32) -> Self {
        let (sin, cos) = match degrees % 360. {
            0. => (0., 1.),
            90. | -270. => (1., 0.),
            180. | -180. => (0., -1.),
            270. | -90. => (-1., 0.),
            _ => degrees.to_radians().sin_cos(),
        };
        Self {
            tx: origin.x,
            ty: origin.y,
            sin,
            cos,
            s: scale,
        }
    }

    pub(in crate::compile) fn is_finite(self) -> bool {
        [self.tx, self.ty, self.cos, self.sin, self.s]
            .iter()
            .all(|value| value.is_finite())
    }

    pub(in crate::compile) fn apply(self, p: P) -> P {
        let x = p.x * self.s;
        let y = p.y * self.s;
        P::new(
            self.tx + x * self.cos - y * self.sin,
            self.ty + x * self.sin + y * self.cos,
        )
    }

    /// The point in the frame `self` maps from: coordinates that names live in
    /// are world coordinates, and an operator such as `-|` works on the numbers
    /// the author wrote, which are the ones before this transform.
    pub(in crate::compile) fn unapply(self, p: P) -> P {
        let x = p.x - self.tx;
        let y = p.y - self.ty;
        P::new(
            (x * self.cos + y * self.sin) / self.s,
            (-x * self.sin + y * self.cos) / self.s,
        )
    }

    /// The same transform without its translation: what a displacement becomes.
    ///
    /// A step written `++(1, 0)` is a length in the statement's own frame, and
    /// the point it is added to is a world point, so only the turning and the
    /// scale may touch it. A group turned 90° turns the step, and does not move
    /// it somewhere else.
    pub(in crate::compile) fn vector(self, p: P) -> P {
        let x = p.x * self.s;
        let y = p.y * self.s;
        P::new(x * self.cos - y * self.sin, x * self.sin + y * self.cos)
    }

    /// A turn in place: rotate by `deg` about `pivot`, then apply `self`.
    ///
    /// A shape's own `rotate=` spins it where it stands, so what it needs is the
    /// statement's transform with a turn in front of it. The pivot is read in
    /// the statement's own frame, and a group's turn still composes on the
    /// outside — the shape turns inside the group, as `rotate=` on a node does.
    pub(in crate::compile) fn about(self, pivot: P, deg: f32) -> Xf {
        let (sin, cos) = deg.to_radians().sin_cos();
        let spin = Xf {
            tx: pivot.x - (pivot.x * cos - pivot.y * sin),
            ty: pivot.y - (pivot.x * sin + pivot.y * cos),
            cos,
            sin,
            s: 1.0,
        };
        spin.then(self)
    }

    /// `self` first, then `outer`.
    pub(in crate::compile) fn then(self, outer: Xf) -> Xf {
        let t = outer.apply(P::new(self.tx, self.ty));
        Xf {
            tx: t.x,
            ty: t.y,
            cos: outer.cos * self.cos - outer.sin * self.sin,
            sin: outer.sin * self.cos + outer.cos * self.sin,
            s: outer.s * self.s,
        }
    }

    pub(in crate::compile) fn degrees(self) -> f32 {
        self.sin.atan2(self.cos).to_degrees()
    }

    /// Direction of geometry under this transform. A negative uniform scale
    /// turns every radial direction around by half a turn.
    pub(in crate::compile) fn radial_degrees(self) -> f32 {
        self.degrees() + if self.s < 0.0 { 180.0 } else { 0.0 }
    }
}

/// `xf` with a turn about `pivot` in front of it — and the very same `xf` when
/// there is no turn, so that a statement without `rotate=` moves no digit.
pub(in crate::compile) fn spun(xf: Xf, pivot: P, deg: f32) -> Xf {
    if deg == 0.0 { xf } else { xf.about(pivot, deg) }
}

/// The two lines a shape's words give it, as distances above the middle of the
/// ink: the baseline, and the middle of a lower-case `x`.
///
/// Kept together because one place measures both — a run put at
/// `+(down - up)/2` — and both become fractions of the half-height in the same
/// step (`Lines::over`), so a shape never carries one as a distance and the
/// other as a fraction.
#[derive(Clone, Copy, Default)]
pub(in crate::compile) struct Lines {
    /// The baseline. `0.0` for a shape with no words.
    pub(in crate::compile) base: f32,
    /// Half an x above the baseline, which is what `mid` names. Equal to `base`
    /// when there are no words: a box with no type has no `x` to measure.
    pub(in crate::compile) mid: f32,
}

impl Lines {
    /// The same two lines as fractions of the half-height, which is how a shape
    /// carries them: as fractions they ride the transforms `v` rides.
    pub(in crate::compile) fn over(self, half_height: f32) -> Self {
        if half_height > 0.0 {
            Self {
                base: self.base / half_height,
                mid: self.mid / half_height,
            }
        } else {
            Self::default()
        }
    }
}

/// Whether later steps measure from this coordinate's point. Every place does,
/// except `+`, which leaves the point where it was.
pub(in crate::compile) fn advances(c: &Coord) -> bool {
    match c {
        Coord::Rel { advance, .. } => *advance,
        _ => true,
    }
}

/// `corner=` as it was written: one number for every corner, or one per corner.
///
/// TikZ spells the second case by switching the option on and off partway along
/// a path — `[rounded corners=10pt] … [sharp corners] … [rounded corners=5pt]`.
/// An option that comes and goes between two points has no home in a statement
/// that is one line of the file, so the same drawing is said by listing the
/// numbers: the n-th one is the n-th corner the path reaches, and a `0` is
/// TikZ's `sharp corners` at that corner.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::compile) enum Corners {
    /// The same inset at every corner: the common case, and the only one a
    /// shape whose corners are alike (`rect`) can take.
    All(f32),
    /// One inset per corner, in the order the path reaches them.
    Each(Vec<f32>),
}

impl Corners {
    /// Whether any corner asks to be rounded at all.
    pub(in crate::compile) fn asked(&self) -> bool {
        match self {
            Corners::All(d) => *d > 0.0,
            Corners::Each(v) => v.iter().any(|d| *d > 0.0),
        }
    }

    /// One inset per **vertex**, ends included, or `None` when the list does
    /// not have one number for each corner.
    ///
    /// The ends of an open path are not corners, so an open four-point line
    /// takes two numbers and a closed one takes four. The ends keep a zero so
    /// that the geometry can index by vertex without asking which case it is in.
    pub(in crate::compile) fn per_vertex(
        &self,
        n: usize,
        closed: bool,
    ) -> Option<Vec<f32>> {
        match self {
            Corners::All(d) => (n >= 2).then(|| vec![*d; n]),
            Corners::Each(v) if closed && v.len() == n => Some(v.clone()),
            Corners::Each(v) if !closed && n >= 2 && v.len() == n - 2 => {
                let mut insets = Vec::with_capacity(n);
                insets.push(0.0);
                insets.extend_from_slice(v);
                insets.push(0.0);
                Some(insets)
            }
            Corners::Each(_) => None,
        }
    }
}

/// How many corners a polyline of `n` points has.
pub(in crate::compile) fn corner_count(n: usize, closed: bool) -> usize {
    if closed { n } else { n.saturating_sub(2) }
}

/// The numbers a `corner=` value holds, however the parser had to spell them.
///
/// One number is a list of one; two are a `Pair`, or the `Coord::Abs` a bracket
/// of two numbers becomes; three or more are a `List`. Nothing else is a list,
/// and the caller decides whether the count fits the path.
pub(in crate::compile) fn numbers_of(v: &Value) -> Option<Vec<f32>> {
    match v {
        Value::Num(n) => Some(vec![*n as f32]),
        Value::Pair(a, b) => Some(vec![*a, *b]),
        Value::List(v) => Some(v.clone()),
        Value::Coord(Coord::Abs(a, b)) => Some(vec![*a, *b]),
        _ => None,
    }
}

/// Where a statement is being read: its frame, the line to blame, and whether
/// this is the pass that may speak.
///
/// A box is built twice — once to give its name a place, once to draw it — and
/// the two passes differ in exactly these three things.
#[derive(Clone, Copy)]
pub(in crate::compile) struct At {
    pub(in crate::compile) xf: Xf,
    pub(in crate::compile) line: u32,
    pub(in crate::compile) quiet: bool,
}

impl At {
    /// The collect pass: no frame to blame and nothing to say.
    pub(in crate::compile) fn collecting(xf: Xf) -> At {
        At {
            xf,
            line: 0,
            quiet: true,
        }
    }

    /// The writer: the statement's own line, and a voice.
    pub(in crate::compile) fn writing(xf: Xf, line: u32) -> At {
        At {
            xf,
            line,
            quiet: false,
        }
    }
}

/// What one side of a `meet` is.
///
/// Two things can be crossed, and both of them are already in a table: a round
/// `Place` has a centre and a radius, and a stroke with `name=` is in the path
/// table. The box and the point are named only to say why they are neither.
pub(in crate::compile) enum Crossable {
    /// A circle, as the rim sees itself.
    Rim {
        /// Middle, in world space.
        center: P,
        /// Radius, in world space.
        radius: f32,
    },
    /// A named stroke, to walk segment by segment.
    Stroke(geom::Path),
}

pub(in crate::compile) fn polar(angle: f32, radius: f32) -> P {
    let (sin, cos) = angle.to_radians().sin_cos();
    P::new(radius * cos, radius * sin)
}

/// The centre of an `arc` written without `center=`: the stroke before it
/// stopped at `start`, and that point sits on the circle at `from` degrees, so
/// the centre is one radius back along that heading.
///
/// TikZ reads `arc[start angle=…]` the same way — the current point becomes the
/// point at the start angle (`pgfcorepathconstruct.code.tex:276`), which is why
/// its arc examples need no centre at all.
pub(in crate::compile) fn arc_center(start: P, r: f32, from: f32) -> P {
    let (sin, cos) = from.to_radians().sin_cos();
    P::new(start.x - r * cos, start.y - r * sin)
}

/// Why a `turn` step could not be taken. The three ways are told apart because
/// they are three different mistakes, and the fix for each is different: add a
/// point, move a point, or write the step.
pub(in crate::compile) enum TurnMiss {
    /// Fewer than two points behind it: no segment to turn from.
    Short,
    /// No previous stroke left an end to start from.
    NoEnd,
    /// The segment behind it has no direction, so there is nothing to turn from.
    Flat,
    /// The step was not a pair or a polar.
    Step,
}

impl TurnMiss {
    pub(in crate::compile) fn text(self) -> String {
        match self {
            TurnMiss::Short => {
                "`turn` turns along the heading of the previous segment, so it needs two preceding points; only these are present"
                    .to_string()
            }
            TurnMiss::NoEnd => {
                "`turn` reads the heading from the end of the previous statement, but there is none: on the first point of a `line` or the first control point of a `curve`, it must follow a path that leaves an endpoint (not after `rect`, `circle`, `grid`, text, or a `clip` group)"
                    .to_string()
            }
            TurnMiss::Flat => "The segment `turn` would turn from has the same point at both ends, so it has no heading".to_string(),
            TurnMiss::Step => {
                "A `turn` step is a pair of numbers or an angle, such as `(turn 0: 60)` or `(turn 1, 1)`"
                    .to_string()
            }
        }
    }
}

/// `(turn -45: 60)` with the piece arriving at `base` pulling it round: `dir` is
/// that piece's heading in world space, `base` its far end.
///
/// The heading is pulled back into the statement's own frame, and the step is
/// turned there too. Both halves matter: a group's `rotate=` turns the piece and
/// the step by the same angle, so taking the angle of the world piece and then
/// rotating a world-space step by it would apply that angle twice.
pub(in crate::compile) fn turned_along(
    step: &Coord,
    xf: Xf,
    dir: (f32, f32),
    base: P,
) -> Result<P, TurnMiss> {
    let (x, y) = dir;
    // A direction loses the translation and keeps the turn, so the inverse is
    // the same rotation the point inverse uses, without subtracting `tx, ty`.
    let dx = (x * xf.cos + y * xf.sin) / xf.s;
    let dy = (-x * xf.sin + y * xf.cos) / xf.s;
    if dx.hypot(dy) < 1e-6 {
        return Err(TurnMiss::Flat);
    }
    let local = match step {
        Coord::Abs(x, y) => P::new(*x, *y),
        Coord::Polar { angle, radius } => polar(*angle, *radius),
        _ => return Err(TurnMiss::Step),
    };
    let (sin, cos) = dy.atan2(dx).sin_cos();
    let turned = P::new(local.x * cos - local.y * sin, local.x * sin + local.y * cos);
    let off = xf.vector(turned);
    Ok(P::new(base.x + off.x, base.y + off.y))
}

/// `(turn -45: 60)` as the first point of a `line`: a step in the frame of the
/// statement that just ended.
pub(in crate::compile) fn turned_from(
    step: &Coord,
    xf: Xf,
    carry: Option<Carry>,
) -> Result<P, TurnMiss> {
    match carry {
        Some(carry) => turned_along(step, xf, carry.dir, carry.end),
        None => Err(TurnMiss::NoEnd),
    }
}

/// `(turn -45: 60)` inside one `line`: a step in the frame of the segment that
/// just arrived, whose heading is the chord of the two points before it.
pub(in crate::compile) fn turned_at(
    step: &Coord,
    xf: Xf,
    seen: &[P],
) -> Result<P, TurnMiss> {
    match seen {
        [.., prev, last] => {
            turned_along(step, xf, (last.x - prev.x, last.y - prev.y), *last)
        }
        _ => Err(TurnMiss::Short),
    }
}

/// The heading a `turn` inside a `curve` reads: the piece arriving at the
/// cubic's first point. Inside one cubic that is the chord of the two points
/// before it; at the curve's own start it is whatever heading the statement
/// before left, since TikZ reads every coordinate of `.. controls (a) .. (b)`
/// before it appends any of them (`pgfmanual-en-tikz-coordinates.tex:1000`).
pub(in crate::compile) fn turn_dir(
    out: &[P],
    carry: Option<Carry>,
) -> Option<(f32, f32)> {
    match out {
        [.., prev, last] => Some((last.x - prev.x, last.y - prev.y)),
        _ => carry.map(|c| c.dir),
    }
}

/// `a ! t ! b`, `a ! 1cm ! b`, `a ! 1cm ! 90: b`: a step out from `a` along
/// the ray to `b`.
///
/// A share of the ray needs no direction — half of an empty ray is the same
/// point — so `None` is reserved for the one case that really is undefined: a
/// length along a ray that has none.
///
/// The turn is applied to the ray, not to the result, and the length is read
/// off the unturned ray: `1cm` is a distance whichever way the ray points.
pub(in crate::compile) fn along(
    p: P,
    to: P,
    step: ast::Step,
    turn: Option<f32>,
) -> Option<P> {
    let (dx, dy) = (to.x - p.x, to.y - p.y);
    let len = (dx * dx + dy * dy).sqrt();
    let (dx, dy) = match turn {
        Some(deg) => {
            let (sin, cos) = deg.to_radians().sin_cos();
            (dx * cos - dy * sin, dx * sin + dy * cos)
        }
        None => (dx, dy),
    };
    let k = match step {
        ast::Step::Part(t) => t,
        ast::Step::Length(d) => {
            if len == 0.0 {
                return None;
            }
            d / len
        }
    };
    Some(P::new(p.x + dx * k, p.y + dy * k))
}

/// The foot of the perpendicular from `through` on the line `p`–`onto`.
///
/// The line, not the segment: TikZ's `($(b)!(a)!(c)$)` drops it on the line
/// through the two points, so a foot beyond an end is an answer, not an error.
/// `None` only when the two points that name the line are the same point.
pub(in crate::compile) fn foot(p: P, through: P, onto: P) -> Option<P> {
    let (dx, dy) = (onto.x - p.x, onto.y - p.y);
    let d2 = dx * dx + dy * dy;
    if d2 == 0.0 {
        return None;
    }
    let t = ((through.x - p.x) * dx + (through.y - p.y) * dy) / d2;
    Some(P::new(p.x + t * dx, p.y + t * dy))
}

/// The box a turned run covers: its four corners swung about its own middle.
///
/// A run turns in place (`rotate=` pivots on the middle of the box), so the box
/// is the same box, seen at an angle. The box a reader can draw a frame around
/// is the axis-aligned one that holds it.
pub(in crate::compile) fn turned(b: Bounds, degrees: f32) -> Bounds {
    if degrees == 0.0 {
        return b;
    }
    let middle = P::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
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

pub(in crate::compile) fn bezier(p0: P, c1: P, c2: P, p3: P, t: f32) -> P {
    let u = 1.0 - t;
    let a = u * u * u;
    let b = 3.0 * u * u * t;
    let c = 3.0 * u * t * t;
    let d = t * t * t;
    P::new(
        a * p0.x + b * c1.x + c * c2.x + d * p3.x,
        a * p0.y + b * c1.y + c * c2.y + d * p3.y,
    )
}

/// How far a `bend`'s two control points sit from their ends: PGF's two
/// loosenesses and the floor under both.
///
/// Three numbers that always travel together, which is why they are one
/// argument rather than three: `bend_curve` already takes the two points, the
/// two shapes and the two angles.
#[derive(Clone, Copy, Debug)]
pub(in crate::compile) struct Reach {
    /// Multiple of the 0.3915 reach at the near end.
    pub(in crate::compile) near: f32,
    /// The same multiple at the far end.
    pub(in crate::compile) far: f32,
    /// What neither reach may fall below.
    pub(in crate::compile) min: f32,
}

/// A `bend`: where it sits on its two shapes, and the two control points that
/// make the arc — PGF's `bend left=<angle>`
/// (`tikzlibrarytopaths.code.tex:252-345`).
///
/// PGF does not put either end where the chord meets the shape. It puts it
/// where a ray turned by the bend angle does: the path is *leaving* along
/// `chord + angle` and *arriving* along `chord + 180 − angle`, so those are the
/// directions its ends are attached by. With a 45° chord and a 45° bend that
/// makes the far end the circle's west (or east) point, and the arrow arrives
/// horizontally — the manual's picture. Cutting on the chord instead leaves it
/// stabbing the rim at 45°, pointing at the centre.
///
/// The control points then sit `0.3915` of the distance between those two ends
/// away, at the same two angles, measured in the frame of the ends themselves
/// (`\tikz@to@compute@distance@main`). `loose` multiplies that reach, which is
/// PGF's `looseness`; the far end's angle is `in`, which `bend left=a` writes as
/// `180 − a` and `out=` / `in=` let an author say on its own. The two reaches
/// are separate, `out looseness` and `in looseness`, and either one may be
/// lifted to `min_dist` — PGF's floor, applied after the multiplication
/// (`tikzlibrarytopaths.code.tex:207-220`), so a tight looseness still leaves a
/// curve wide enough to see.
///
/// Two ends on one spot have no chord to measure those angles from. They are
/// read from `+x` instead, and each end becomes the shape's border in its own
/// direction: with a shape at both ends that is a loop, which is how TikZ
/// spells a self-edge (`q1.105` to `q1.75`,
/// `tikzlibrarytopaths.code.tex:364-373`). Without a shape there is no border
/// to leave from, and the path stays the point it was.
pub(in crate::compile) fn bend_curve(
    a: P,
    b: P,
    shape_a: Option<&Shape>,
    shape_b: Option<&Shape>,
    out_deg: f32,
    in_deg: f32,
    reach: Reach,
) -> (P, P, P, P) {
    const LOOSENESS: f32 = 0.3915;
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    // `bend left` turns the path counter-clockwise out of the chord, so the
    // near end is met `out` away from it and the far end `in`; `out=` / `in=`
    // say the same two angles one at a time, and `bend left=a` is `in = 180 − a`.
    let out = out_deg.to_radians();
    let far = in_deg.to_radians();
    let dir = |t: f32| (t.cos(), t.sin());
    let (start, end, coincident) = if dx == 0.0 && dy == 0.0 {
        // Both ends on one spot: there is no chord for the two angles to be
        // measured from, so they are read from `+x` and each end is the shape's
        // border in its own direction. Two ends on one shape then leave and come
        // back — a loop. TikZ writes a self-edge exactly this way, as `q1.105`
        // to `q1.75` (`tikzlibrarytopaths.code.tex:364-373`), and its two
        // control points are shifted by the absolute angles, not by the angles
        // off a chord the way `bend left` does it. Without a shape at both ends
        // there is no border to leave from, and the path stays the one point it
        // was.
        match (shape_a, shape_b) {
            (Some(sa), Some(sb)) => {
                (sa.border_dir(dir(out)), sb.border_dir(dir(far)), true)
            }
            _ => return (a, a, a, a),
        }
    } else {
        let phi = dy.atan2(dx);
        (
            match shape_a {
                Some(shape) => shape.border_dir(dir(phi + out)),
                None => a,
            },
            match shape_b {
                Some(shape) => shape.border_dir(dir(phi + far)),
                None => b,
            },
            false,
        )
    };
    // The frame is built on the two ends, not on the two centres: they are what
    // the curve actually runs between.
    let (ex, ey) = (end.x - start.x, end.y - start.y);
    let span = (ex * ex + ey * ey).sqrt();
    if span == 0.0 {
        return (start, start, start, start);
    }
    // A loop has no chord, so its two angles already point where they point;
    // everywhere else they sit off the line between the ends.
    let psi = if coincident { 0.0 } else { ey.atan2(ex) };
    let base = LOOSENESS * span;
    let reach_out = (base * reach.near).max(reach.min);
    let reach_in = (base * reach.far).max(reach.min);
    let (cx1, cy1) = dir(psi + out);
    let (cx2, cy2) = dir(psi + far);
    (
        start,
        P::new(start.x + cx1 * reach_out, start.y + cy1 * reach_out),
        P::new(end.x + cx2 * reach_in, end.y + cy2 * reach_in),
        end,
    )
}

/// The cubics a `spline` is made of: Catmull–Rom through the points.
///
/// Each pair of neighbours is one cubic, and its two control points sit a sixth
/// of the way along the line through each point's two neighbours — the same
/// factor CeTZ divides by (`src/bezier.typ:436`, tension `.5`). An open spline
/// makes the first point its own "before" and the last its own "after", so the
/// ends leave and arrive along the chord to their neighbours and two points give
/// a straight line whose controls only shorten the ends.
///
/// A closed one takes the neighbours across the seam: the first point's
/// "before" is the last point, and the last point's "after" is the first, so the
/// ring has one tangent at the seam instead of two. It also has one more cubic
/// than an open spline of the same points — the one coming back to the start —
/// and that cubic is a real segment, not the straight closing edge a flag alone
/// would draw (TikZ's `plot[smooth cycle]`, `pgfplothandlerclosedcurve`).
pub(in crate::compile) fn spline_segs(pts: &[P], closed: bool) -> Vec<Seg> {
    let n = pts.len();
    let at = |i: isize| pts[(i.rem_euclid(n as isize)) as usize];
    let segs = if closed { n } else { n.saturating_sub(1) };
    let mut out = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = pts[i];
        let b = at(i as isize + 1);
        let before = if closed {
            at(i as isize - 1)
        } else if i == 0 {
            a
        } else {
            pts[i - 1]
        };
        let after = if closed {
            at(i as isize + 2)
        } else if i + 2 >= n {
            b
        } else {
            pts[i + 2]
        };
        out.push(Seg::Curve {
            c1: P::new(a.x + (b.x - before.x) / 6.0, a.y + (b.y - before.y) / 6.0),
            c2: P::new(b.x - (after.x - a.x) / 6.0, b.y - (after.y - a.y) / 6.0),
            to: b,
        });
    }
    out
}

/// Where a `parabola`'s bend sits when it is not written as a point: `at` of
/// the way along the chord from `a` to `b`, lifted by `height` along `up`.
///
/// TikZ's `parabola height` is `bend pos=.5` plus a `bend` of `+(0,h)`, so the
/// height is a step in the drawing's own frame — a turned group lifts the bend
/// the way it turns a `++` step.
pub(in crate::compile) fn bend_on(a: P, b: P, at: f32, height: f32, up: P) -> P {
    P::new(
        a.x + (b.x - a.x) * at + up.x * height,
        a.y + (b.y - a.y) * at + up.y * height,
    )
}

/// The control point of the quadratic from `p` to the bend: half way along
/// horizontally, level with the bend.
pub(in crate::compile) fn half_way(p: P, apex: P) -> P {
    P::new(0.5 * (p.x + apex.x), apex.y)
}

/// Where a `-|` or `|-` step turns.
///
/// `-|` is "first horizontal, then vertical" (`pgfmanual-en-tikz-paths.tex:282`),
/// so it keeps the height it started at and takes the `x` it is going to; `|-`
/// keeps the `x` (`:305`). Every other step turns nowhere, and the point the
/// path is pulled toward is the far end itself.
pub(in crate::compile) fn corner_of(a: P, b: P, leg: Leg) -> P {
    match leg {
        Leg::Across => P::new(b.x, a.y),
        Leg::Down => P::new(a.x, b.y),
        Leg::Line | Leg::Sin | Leg::Cos => b,
    }
}

/// Whether two points are the same one, to the precision the drawing keeps.
pub(in crate::compile) fn same_point(a: P, b: P) -> bool {
    (a.x - b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4
}

/// The step words a `line` uses, in the order they first appear, so a message
/// about the whole statement can name what is in it.
pub(in crate::compile) fn legs_said(steps: &[Leg]) -> String {
    let mut out: Vec<&str> = Vec::new();
    for leg in steps {
        let word = match leg {
            Leg::Line => continue,
            Leg::Sin => "`sin`",
            Leg::Cos => "`cos`",
            Leg::Across => "`-|`",
            Leg::Down => "`|-`",
        };
        if !out.contains(&word) {
            out.push(word);
        }
    }
    out.join(" / ")
}

impl Compiler<'_> {
    /// The `corner=` a stroke statement will be drawn with, read without
    /// reporting anything: the collect pass runs before diagnostics are worth
    /// raising, and the emit pass repeats the reading with a voice.
    ///
    /// A corner may come from a `style=`, so the style chain is followed here as
    /// well — first match wins, the same order `Keys::take` uses, or a label on
    /// the path would sit on a line the figure does not draw.
    pub(in crate::compile) fn silent_corner(&self, keys: &[Key]) -> Corners {
        let Some(k) = self.key_in(keys, "corner", 0) else {
            return Corners::All(0.0);
        };
        match k.value.as_ref().and_then(numbers_of) {
            Some(nums) if nums.len() == 1 => Corners::All(nums[0].max(0.0)),
            Some(nums) => Corners::Each(nums.into_iter().map(|d| d.max(0.0)).collect()),
            None => Corners::All(0.0),
        }
    }

    /// A coordinate, or `None` when it names something not collected yet. Silent:
    /// this pass runs before the tables are complete, so a miss is either a later
    /// round's job or the emit pass's error to report.
    pub(in crate::compile) fn silent_point(&self, c: &Coord, xf: Xf) -> Option<P> {
        match c {
            Coord::Abs(x, y) => Some(xf.apply(P::new(*x, *y))),
            Coord::Polar { angle, radius } => Some(xf.apply(polar(*angle, *radius))),
            Coord::Named(n) => self.place_of(n).map(|place| place.at()),
            Coord::Anchor { name, anchor } => {
                self.place_of(name).and_then(|place| match place {
                    Place::Shape(s) => s.anchor(anchor),
                    Place::Point(_) => None,
                })
            }
            Coord::OnPath { name, t } => self
                .paths
                .get(name)
                .and_then(|p| geom::at(&p.geometry, *t))
                .map(|h| h.p),
            Coord::Derived { .. } => Some(xf.apply(self.silent_local(c, xf)?)),
            Coord::Aside { .. } => Some(xf.apply(self.silent_local(c, xf)?)),
            Coord::Shift { .. } => Some(xf.apply(self.silent_local(c, xf)?)),
            // A step is measured from the point before it, which only a path
            // knows. The emit pass says so; here it is simply not a place yet.
            Coord::Rel { .. } => None,
            Coord::Turn { .. } => None,
        }
    }

    /// Where a relative placement starts, in world space: one of the named
    /// shape's anchors when the coordinate names one, otherwise the edge in
    /// that direction, or the named point itself when it is not a shape.
    /// Callers pull the result back into their own frame before stepping along
    /// `dir`, so a turned group turns the step with it.
    ///
    /// The direction has to be turned first: `dir` is written in the
    /// statement's frame, and the shape's border is a question about the world.
    /// An anchor needs no turning — it is already a place on the page.
    pub(in crate::compile) fn aside_edge(
        &self,
        base: &str,
        anchor: Option<&str>,
        dir: (i8, i8),
        xf: Xf,
    ) -> Option<P> {
        let place = self.place_of(base)?;
        if let Some(word) = anchor {
            return match place {
                Place::Shape(s) => s.anchor(word),
                Place::Point(_) => None,
            };
        }
        let (dx, dy) = {
            let here = xf.apply(P::new(0.0, 0.0));
            let step = xf.apply(P::new(f32::from(dir.0), f32::from(dir.1)));
            (step.x - here.x, step.y - here.y)
        };
        match place {
            Place::Shape(s) => Some(s.step_edge((dx, dy))),
            Place::Point(p) => Some(p),
        }
    }

    /// A step taken as a displacement. `(1, 0)` is one pixel along this frame's
    /// own x, and `(30:60)` is sixty along its ray at 30°, so a group that is
    /// turned turns the step with it.
    pub(in crate::compile) fn silent_step(&self, c: &Coord, xf: Xf) -> Option<P> {
        match c {
            Coord::Abs(x, y) => Some(xf.vector(P::new(*x, *y))),
            Coord::Polar { angle, radius } => Some(xf.vector(polar(*angle, *radius))),
            // A moved coordinate is still a step, so `++([shift=…] 1, 0)` works.
            Coord::Shift { by, at } => {
                let a = self.silent_step(at, xf)?;
                let b = self.silent_step(by, xf)?;
                Some(P::new(a.x + b.x, a.y + b.y))
            }
            _ => None,
        }
    }

    /// The same step before the frame is applied: the two parts of `shift=`
    /// add up in the statement's own axes.
    pub(in crate::compile) fn silent_step_local(&self, c: &Coord) -> Option<P> {
        match c {
            Coord::Abs(x, y) => Some(P::new(*x, *y)),
            Coord::Polar { angle, radius } => Some(polar(*angle, *radius)),
            Coord::Shift { by, at } => {
                let a = self.silent_step_local(at)?;
                let b = self.silent_step_local(by)?;
                Some(P::new(a.x + b.x, a.y + b.y))
            }
            _ => None,
        }
    }

    /// A coordinate, with `++` and `+` measured from the point before it.
    pub(in crate::compile) fn silent_follow(
        &self,
        c: &Coord,
        xf: Xf,
        base: P,
    ) -> Option<P> {
        match c {
            Coord::Rel { step, .. } => {
                let off = self.silent_step(step, xf)?;
                Some(P::new(base.x + off.x, base.y + off.y))
            }
            _ => self.silent_point(c, xf),
        }
    }

    /// A `line`'s points in order. A step needs a point in front of it, so the
    /// first point of a path has to be a place — or a `turn`, which starts at
    /// the end of the previous stroke and steps on from there.
    ///
    /// The second half of the answer says whether that opening point was
    /// prepended: the previous end is where the line begins, so the first
    /// written `turn` is its second vertex, not its first.
    pub(in crate::compile) fn silent_run(
        &self,
        pts: &[Coord],
        xf: Xf,
        carry: Option<Carry>,
    ) -> Option<(Vec<P>, bool)> {
        let opening = matches!(pts.first(), Some(Coord::Turn { .. })) && carry.is_some();
        let mut out = Vec::with_capacity(pts.len() + usize::from(opening));
        if let Some(carry) = carry.filter(|_| opening) {
            out.push(carry.end);
        }
        let mut base: Option<P> = None;
        let mut first = true;
        for c in pts {
            let p = match c {
                Coord::Turn { step } if first => turned_from(step, xf, carry).ok()?,
                Coord::Turn { step } => turned_at(step, xf, &out).ok()?,
                _ => match base {
                    Some(b) => self.silent_follow(c, xf, b)?,
                    None if matches!(c, Coord::Rel { .. }) => return None,
                    None => self.silent_point(c, xf)?,
                },
            };
            out.push(p);
            if advances(c) {
                base = Some(p);
            }
            first = false;
        }
        Some((out, opening))
    }

    /// A `curve`'s points, four for the first cubic and three per later one.
    /// The rules are TikZ's, and they are not the path's: a relative first
    /// control point measures from that cubic's start, a relative second
    /// control point from its end, and a relative end from its start
    /// (`pgfmanual-en-tikz-coordinates.tex:945`). Each later cubic starts where
    /// the previous one ended, so it adds only its two controls and its end.
    ///
    /// A `turn` in one of those three positions reads the piece arriving at the
    /// cubic's start, and all three of them read the same one.
    pub(in crate::compile) fn silent_curve(
        &self,
        pts: &[Coord],
        xf: Xf,
        carry: Option<Carry>,
    ) -> Option<Vec<P>> {
        let p0 = match &pts[0] {
            Coord::Rel { .. } | Coord::Turn { .. } => return None,
            c => self.silent_point(c, xf)?,
        };
        let mut out = vec![p0];
        let mut from = p0;
        for seg in pts[1..].as_chunks::<3>().0 {
            let dir = turn_dir(&out, carry);
            let p3 = self.cubic_point(&seg[2], xf, from, from, dir)?;
            let c1 = self.cubic_point(&seg[0], xf, from, from, dir)?;
            let c2 = self.cubic_point(&seg[1], xf, from, p3, dir)?;
            out.extend([c1, c2, p3]);
            from = p3;
        }
        Some(out)
    }

    /// One coordinate of a cubic, silently. `start` is where the cubic begins,
    /// which is what a `turn` steps out from; `base` is what a `+` or `++`
    /// measures from, and the second control point measures from the cubic's
    /// end instead. A `turn` with `dir` of `None` has nothing to turn against.
    pub(in crate::compile) fn cubic_point(
        &self,
        c: &Coord,
        xf: Xf,
        start: P,
        base: P,
        dir: Option<(f32, f32)>,
    ) -> Option<P> {
        match c {
            Coord::Turn { step } => turned_along(step, xf, dir?, start).ok(),
            _ => self.silent_follow(c, xf, base),
        }
    }

    /// A `spline`'s points in order. The first is a place; every later one may
    /// be a step from the one before it, the `+` / `++` a `line` also reads.
    pub(in crate::compile) fn silent_spline(
        &self,
        pts: &[Coord],
        xf: Xf,
    ) -> Option<Vec<P>> {
        let first = match &pts[0] {
            Coord::Rel { .. } => return None,
            c => self.silent_point(c, xf)?,
        };
        let mut out = Vec::with_capacity(pts.len());
        out.push(first);
        for c in &pts[1..] {
            let before = *out.last().expect("the first point");
            out.push(self.silent_follow(c, xf, before)?);
        }
        Some(out)
    }

    /// Where a shape's own `rotate=` turns it: the coordinate written after its
    /// name — the point `anchor=` hangs the frame from — or the middle of the
    /// frame when the statement wrote no single point.
    ///
    /// Two loose corners and a `fit` box have no such point, so they turn about
    /// their own middle. TikZ's `rotate` is a path option and turns about the
    /// coordinate origin; a statement here has no origin to turn about, and a
    /// box that flew across the page would not be what an author wrote it for
    /// (`docs/DESIGN.md`).
    ///
    /// The point is read silently: the shape's own reader will say what is wrong
    /// with a coordinate it cannot resolve, and saying it twice would be two
    /// diagnostics for one mistake.
    pub(in crate::compile) fn pivot_of(
        &self,
        pts: &[Coord],
        fit: bool,
        xf: Xf,
        mid: P,
    ) -> P {
        match pts {
            [one] if !fit => self.silent_local(one, xf).unwrap_or(mid),
            _ => mid,
        }
    }

    /// The same coordinate, in the frame the operators work in. A name holds a
    /// world point, so it is pulled back through `xf` before its x or its y is
    /// borrowed; a literal pair was written in this frame already.
    pub(in crate::compile) fn silent_local(&self, c: &Coord, xf: Xf) -> Option<P> {
        match c {
            Coord::Abs(x, y) => Some(P::new(*x, *y)),
            Coord::Polar { angle, radius } => Some(polar(*angle, *radius)),
            Coord::Named(n) => self.place_of(n).map(|p| xf.unapply(p.at())),
            Coord::Anchor { name, anchor } => self
                .place_of(name)
                .and_then(|place| match place {
                    Place::Shape(s) => s.anchor(anchor),
                    Place::Point(_) => None,
                })
                .map(|p| xf.unapply(p)),
            Coord::OnPath { name, t } => self
                .paths
                .get(name)
                .and_then(|p| geom::at(&p.geometry, *t))
                .map(|h| xf.unapply(h.p)),
            // Off the shape's edge, then `dist` further in this frame's own
            // axes — which is what makes `(w1 below 42)` follow a turned group.
            // A written pair keeps one number per axis; a single number is a
            // distance along the way, so a corner splits it (`Walk::axes`).
            Coord::Aside {
                base,
                anchor,
                dir,
                dist,
                ..
            } => {
                let edge =
                    xf.unapply(self.aside_edge(base, anchor.as_deref(), *dir, xf)?);
                let (dx, dy) = dist.axes(*dir);
                Some(P::new(
                    edge.x + f32::from(dir.0) * dx,
                    edge.y + f32::from(dir.1) * dy,
                ))
            }
            Coord::Rel { .. } => None,
            Coord::Turn { .. } => None,
            Coord::Shift { by, at } => {
                let p = self.silent_local(at, xf)?;
                let off = self.silent_step_local(by)?;
                Some(P::new(p.x + off.x, p.y + off.y))
            }
            Coord::Derived { base, ops } => {
                let mut p = self.silent_local(base, xf)?;
                for op in ops {
                    p = self.silent_op(op, p, xf)?;
                }
                Some(p)
            }
        }
    }

    pub(in crate::compile) fn silent_op(&self, op: &ast::Op, p: P, xf: Xf) -> Option<P> {
        Some(match op {
            ast::Op::Across(c) => {
                let o = self.silent_local(c, xf)?;
                P::new(o.x, p.y)
            }
            ast::Op::Down(c) => {
                let o = self.silent_local(c, xf)?;
                P::new(p.x, o.y)
            }
            ast::Op::Offset(dx, dy) => P::new(p.x + dx, p.y + dy),
            ast::Op::Along { step, turn, to } => {
                along(p, self.silent_local(to, xf)?, *step, *turn)?
            }
            ast::Op::Foot { through, onto } => {
                let a = self.silent_local(through, xf)?;
                let c = self.silent_local(onto, xf)?;
                foot(p, a, c)?
            }
        })
    }

    /// The one path a `curve` draws: one cubic for four points, and a chain of
    /// cubics joined at their ends when more were written. Only the outer ends
    /// are pulled to a named shape's border; the joins stay where they were
    /// written. A chain is one `Item::Path`, so the writer joins the segments
    /// with the stroke's `join` instead of capping each one separately.
    pub(in crate::compile) fn curve_item(
        &self,
        written: &[Coord],
        pts: &[P],
        style: Style,
        borders: [Option<Key>; 2],
    ) -> Result<Item, Diag> {
        let pts = self.trim_ends(pts, written, &[], borders)?;
        if pts.len() == 4 {
            return Ok(Item::Curve {
                p0: pts[0],
                c1: pts[1],
                c2: pts[2],
                p3: pts[3],
                style,
            });
        }
        let segs = pts[1..]
            .as_chunks::<3>()
            .0
            .iter()
            .map(|s| Seg::Curve {
                c1: s[0],
                c2: s[1],
                to: s[2],
            })
            .collect();
        Ok(Item::path(pts[0], segs, false, style))
    }

    /// The one path a `spline` draws: a cubic between each pair of points, its
    /// two ends pulled to the border of the shape they name.
    ///
    /// An end is pulled toward the point next to it, which is what a `line`'s
    /// ends do too, and the curve is then built through the pulled ends. The
    /// curve therefore leaves the shape along the ray it was cut on, and the
    /// next point stays where it was written: moving the control points of the
    /// untrimmed curve instead would either hook back into the shape or fold the
    /// last segment over itself.
    ///
    /// A closed spline has no ends to pull: the first point is a point of the
    /// curve like every other, and the ring is cut nowhere. Its last segment is
    /// the one that returns to the first point, so the item carries `n` cubics
    /// and `closed` — the `Z` the backends add behind them is the zero-length
    /// closing line, which only tells them the stroke has no ends.
    pub(in crate::compile) fn spline_item(
        &self,
        written: &[Coord],
        pts: &[P],
        closed: bool,
        style: Style,
        borders: [Option<Key>; 2],
        method: Option<Key>,
    ) -> Result<Item, Diag> {
        if let Some(key) = method {
            let fail = |msg: String| Diag {
                line: key.line,
                col: key.col,
                msg,
            };
            if borders.iter().any(Option::is_some) {
                return Err(fail("Custom borders require a standard spline".into()));
            }
            let path = match (key.name.as_str(), key.value, pts) {
                ("hobby", None, _) => geom::hobby(pts, closed),
                ("via", Some(Value::Ident(m)), [a, b, c]) if !closed => match m.as_str()
                {
                    "arc" => geom::arc_through(*a, *b, *c),
                    "bezier" => geom::bezier_through(*a, *b, *c),
                    "circle" => {
                        let (o, r) = geom::circle_through(*a, *b, *c).map_err(fail)?;
                        let start = (a.y - o.y).atan2(a.x - o.x).to_degrees();
                        let segs = geom::arc_cubics(o, r, start, 360.)
                            .into_iter()
                            .map(|(_, c1, c2, to)| Seg::Curve { c1, c2, to })
                            .collect();
                        Ok(crate::Subpath::new(*a, segs, true))
                    }
                    _ => Err("Expected via=arc, via=bezier or via=circle".into()),
                },
                _ => Err("Use bare hobby or via= with three points and no close".into()),
            }
            .map_err(fail)?;
            return Ok(Item::Path {
                subpaths: vec![path],
                style,
            });
        }
        if closed {
            if let Some(key) = borders.iter().flatten().next() {
                return Err(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "A closed spline has no ends for custom borders".into(),
                });
            }
            return Ok(Item::path(pts[0], spline_segs(pts, true), true, style));
        }
        let pts = self.trim_ends(pts, written, &[], borders)?;
        Ok(Item::path(pts[0], spline_segs(&pts, false), false, style))
    }

    /// Pulls each end of a path that names a shape to that shape's border.
    ///
    /// `toward` is the point the end is pulled along the ray to, so it has to be
    /// the *next thing on the path*, not the next written coordinate: a `|-` or
    /// `-|` step leaves at right angles, and pulling along the chord instead
    /// would put the end on the wrong side of the shape.
    pub(in crate::compile) fn trim_ends(
        &self,
        pts: &[P],
        written: &[Coord],
        steps: &[Leg],
        borders: [Option<Key>; 2],
    ) -> Result<Vec<P>, Diag> {
        let mut out = pts.to_vec();
        if pts.len() < 2 {
            return Ok(out);
        }
        let last = pts.len() - 1;
        let head =
            corner_of(pts[0], pts[1], steps.first().copied().unwrap_or(Leg::Line));
        // The end is pulled from the last thing on the path, which is the corner
        // when the last step turns and the point before it when it does not.
        // `corner_of` would answer the end itself in the second case, and a ray
        // toward a point is no direction at all.
        let tail = match steps.last() {
            Some(leg @ (Leg::Across | Leg::Down)) => {
                corner_of(pts[last - 1], pts[last], *leg)
            }
            _ => pts[last - 1],
        };
        let border = borders.iter().flatten().next().map(|k| (k.line, k.col));
        for ((i, toward), key) in [(0, head), (last, tail)].into_iter().zip(borders) {
            let Some(key) = key else {
                out[i] = self.border_of(&written[i], pts[i], toward);
                continue;
            };
            let fail = |msg: &str| Diag {
                line: key.line,
                col: key.col,
                msg: format!("`{}`: {msg}", key.name),
            };
            let Some(Value::Ident(name)) = &key.value else {
                return Err(fail("expected a closed path name"));
            };
            let path = self
                .paths
                .get(name)
                .ok_or_else(|| fail(&format!("unknown path `{name}`")))?;
            if !path.geometry.closed {
                return Err(fail("the border path must be closed"));
            }
            // CeTZ element-line-intersection chooses the crossing nearest the other end.
            let ray = geom::Seg::Line {
                a: pts[i],
                b: toward,
            };
            let mut best = None;
            for edge in geom::meet::segments(&path.geometry) {
                geom::meet::crossings(ray, edge, |t, _, p| {
                    if best.is_none_or(|(u, _)| t > u) {
                        best = Some((t, p));
                    }
                })
                .map_err(fail)?;
            }
            out[i] = best
                .ok_or_else(|| fail("the end segment does not cross the border"))?
                .1;
        }
        if last == 1
            && let Some((line, col)) = border
        {
            let dot = (out[1].x - out[0].x) as f64 * (pts[1].x - pts[0].x) as f64
                + (out[1].y - out[0].y) as f64 * (pts[1].y - pts[0].y) as f64;
            if dot <= 0. {
                return Err(Diag {
                    line,
                    col,
                    msg: "The borders overlap or leave no connector".into(),
                });
            }
        }
        Ok(out)
    }

    pub(in crate::compile) fn point(&mut self, c: &Coord, xf: Xf, line: u32) -> P {
        let point = match c {
            Coord::Abs(x, y) => xf.apply(P::new(*x, *y)),
            Coord::Polar { angle, radius } => xf.apply(polar(*angle, *radius)),
            Coord::Named(name) => match self.place_of(name) {
                Some(place) => place.at(),
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: self.no_place(name),
                    });
                    P::new(0.0, 0.0)
                }
            },
            Coord::Anchor { name, anchor } => self.anchor_at(name, anchor, line),
            Coord::OnPath { name, t } => match self.on_path(name, *t, line) {
                Some(hit) => hit.p,
                None => P::new(0.0, 0.0),
            },
            // The operators work where the author wrote the numbers, so the whole
            // chain is computed in the statement's own frame and then placed —
            // which is why `(o -| p)` inside a turned group turns with it.
            Coord::Derived { base, ops } => {
                let mut p = self.local_point(base, xf, line);
                for op in ops {
                    p = match op {
                        ast::Op::Across(c) => {
                            let o = self.local_point(c, xf, line);
                            P::new(o.x, p.y)
                        }
                        ast::Op::Down(c) => {
                            let o = self.local_point(c, xf, line);
                            P::new(p.x, o.y)
                        }
                        ast::Op::Offset(dx, dy) => P::new(p.x + dx, p.y + dy),
                        ast::Op::Along { step, turn, to } => {
                            let o = self.local_point(to, xf, line);
                            match along(p, o, *step, *turn) {
                                Some(q) => q,
                                None => {
                                    self.diags.push(Diag {
                                        line,
                                        col: 1,
                                        msg: "`!…!` requires a direction, but the start of the chain and that point are the same"
                                            .to_string(),
                                    });
                                    p
                                }
                            }
                        }
                        ast::Op::Foot { through, onto } => {
                            let a = self.local_point(through, xf, line);
                            let c = self.local_point(onto, xf, line);
                            match foot(p, a, c) {
                                Some(q) => q,
                                None => {
                                    self.diags.push(Diag {
                                        line,
                                        col: 1,
                                        msg: "A projection needs a line, but its two ends are the same point, so there is no direction to project onto"
                                            .to_string(),
                                    });
                                    p
                                }
                            }
                        }
                    };
                }
                xf.apply(p)
            }
            Coord::Aside { .. } => xf.apply(self.local_point(c, xf, line)),
            Coord::Shift { .. } => xf.apply(self.local_point(c, xf, line)),
            Coord::Rel { .. } => self.rel_here(line),
            Coord::Turn { .. } => self.turn_here(line),
        };
        if !point.x.is_finite() || !point.y.is_finite() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "A point exceeds the finite numeric range after the coordinate transform".into(),
            });
            P::new(0.0, 0.0)
        } else {
            point
        }
    }

    /// A `spline`'s points, with the two mistakes only a spline can make said
    /// out loud: a first point that is a step, and the same point twice.
    ///
    /// Two equal neighbours are refused because there is no cubic between them
    /// to draw: the control points collapse onto the point itself, and the
    /// stretch the author asked for is gone. A near miss is left alone — it
    /// draws, small, and the figure is the author's.
    pub(in crate::compile) fn spline_points(
        &mut self,
        pts: &[Coord],
        xf: Xf,
        closed: bool,
        line: u32,
    ) -> Option<Vec<P>> {
        let first = match &pts[0] {
            Coord::Rel { .. } => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "The first point of `spline` is a place: `++` and `+` measure from the previous point, and none precedes it in this statement"
                        .to_string(),
                });
                return None;
            }
            c => self.point(c, xf, line),
        };
        let mut out = vec![first];
        for c in &pts[1..] {
            let before = *out.last().expect("the first point");
            let p = self.follow(c, xf, before, line);
            if p.x == before.x && p.y == before.y {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`spline` has two adjacent points at ({}, {}): it would pass through the same point twice, leaving no segment to draw",
                        fmt_num(p.x),
                        fmt_num(p.y)
                    ),
                });
                return None;
            }
            out.push(p);
        }
        // The seam is a pair like any other once `close` is written: the last
        // point walks back to the first by one more cubic, and two points on one
        // spot leave nothing for it to pass through.
        if closed
            && let (Some(last), Some(first)) = (out.last(), out.first())
            && last.x == first.x
            && last.y == first.y
        {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`spline` has both first and last points at ({}, {}): the `close` segment has nothing to draw; remove a point or remove `close`",
                    fmt_num(first.x),
                    fmt_num(first.y)
                ),
            });
            return None;
        }
        Some(out)
    }

    /// A `++` or `+` where no path runs. It names a step, and a step needs the
    /// point written before it, so outside `line`, `curve` and `bend` there is
    /// nothing for it to be measured from.
    pub(in crate::compile) fn rel_here(&mut self, line: u32) -> P {
        self.diags.push(Diag {
            line,
            col: 1,
            msg: "`++` and `+` measure from the previous point, and none is available here: they are allowed only at coordinate positions in `line`, `curve`, and `bend`"
                .to_string(),
        });
        P::new(0.0, 0.0)
    }

    /// A `turn` where no segment has been walked. It needs either the end of
    /// the statement before, or two points written before it, and only a `line`
    /// and a `curve` have either.
    pub(in crate::compile) fn turn_here(&mut self, line: u32) -> P {
        self.diags.push(Diag {
            line,
            col: 1,
            msg: "`turn` turns along the heading of the previous segment, but there is none: it is allowed only at coordinate positions in `line` and at control points of `curve` (on the first point of a `line` it follows the previous statement; otherwise at least two points must precede it)"
                .to_string(),
        });
        P::new(0.0, 0.0)
    }

    /// A coordinate, with `++` and `+` measured from the point before it.
    pub(in crate::compile) fn follow(
        &mut self,
        c: &Coord,
        xf: Xf,
        base: P,
        line: u32,
    ) -> P {
        match c {
            Coord::Rel { step, .. } => match self.silent_step(step, xf) {
                Some(off) => P::new(base.x + off.x, base.y + off.y),
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "A relative step is a pair of numbers or an angle, such as `++(1, 0)` or `+(30: 60)`"
                            .to_string(),
                    });
                    base
                }
            },
            _ => self.point(c, xf, line),
        }
    }

    /// A `line`'s points in order, with the same rule as `silent_run`: the
    /// second half says whether the previous end was prepended.
    pub(in crate::compile) fn run(
        &mut self,
        pts: &[Coord],
        xf: Xf,
        line: u32,
    ) -> (Vec<P>, bool) {
        let opening =
            matches!(pts.first(), Some(Coord::Turn { .. })) && self.carry.is_some();
        let mut out = Vec::with_capacity(pts.len() + usize::from(opening));
        if let Some(carry) = self.carry.filter(|_| opening) {
            out.push(carry.end);
        }
        let mut base: Option<P> = None;
        let mut first = true;
        for c in pts {
            let p = match c {
                // The first coordinate of a statement is where a `turn` meets
                // the statement before it; after that, it reads the two points
                // written in this `line`.
                Coord::Turn { step } if first => {
                    match turned_from(step, xf, self.carry) {
                        Ok(p) => p,
                        Err(miss) => {
                            self.diags.push(Diag {
                                line,
                                col: 1,
                                msg: miss.text(),
                            });
                            out.last().copied().unwrap_or(P::new(0.0, 0.0))
                        }
                    }
                }
                // `turn` reads the two points before it, not one, so it is
                // settled here rather than in `follow`.
                Coord::Turn { step } => match turned_at(step, xf, &out) {
                    Ok(p) => p,
                    Err(miss) => {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: miss.text(),
                        });
                        out.last().copied().unwrap_or(P::new(0.0, 0.0))
                    }
                },
                _ => match base {
                    Some(b) => self.follow(c, xf, b, line),
                    None if matches!(c, Coord::Rel { .. }) => self.rel_here(line),
                    None => self.point(c, xf, line),
                },
            };
            out.push(p);
            if advances(c) {
                base = Some(p);
            }
            first = false;
        }
        (out, opening)
    }

    /// A `curve`'s points, with the same rule as `silent_curve`.
    pub(in crate::compile) fn curve_points(
        &mut self,
        pts: &[Coord],
        xf: Xf,
        line: u32,
    ) -> Vec<P> {
        let p0 = match &pts[0] {
            Coord::Rel { .. } => self.rel_here(line),
            Coord::Turn { .. } => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "The first point of `curve` is a place: `turn` is allowed only at control points, where it reads the incoming segment"
                        .to_string(),
                });
                P::new(0.0, 0.0)
            }
            c => self.point(c, xf, line),
        };
        let mut out = vec![p0];
        let mut from = p0;
        for seg in pts[1..].as_chunks::<3>().0 {
            let dir = turn_dir(&out, self.carry);
            let p3 = self.cubic_here(&seg[2], xf, from, from, dir, line);
            let c1 = self.cubic_here(&seg[0], xf, from, from, dir, line);
            let c2 = self.cubic_here(&seg[1], xf, from, p3, dir, line);
            out.extend([c1, c2, p3]);
            from = p3;
        }
        out
    }

    /// One coordinate of a cubic, saying what went wrong with a `turn` that has
    /// nothing to turn against. `start` and `base` as in [`Compiler::cubic_point`].
    pub(in crate::compile) fn cubic_here(
        &mut self,
        c: &Coord,
        xf: Xf,
        start: P,
        base: P,
        dir: Option<(f32, f32)>,
        line: u32,
    ) -> P {
        let Coord::Turn { step } = c else {
            return self.follow(c, xf, base, line);
        };
        let turned =
            dir.map_or(Err(TurnMiss::NoEnd), |d| turned_along(step, xf, d, start));
        match turned {
            Ok(p) => p,
            Err(miss) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: miss.text(),
                });
                base
            }
        }
    }

    /// One operator's right-hand side, in the frame the operators work in, with
    /// the missing-name errors reported at the statement.
    /// A step read in the statement's own frame, for `shift=`.
    pub(in crate::compile) fn local_step(&mut self, c: &Coord, line: u32) -> P {
        match c {
            Coord::Abs(x, y) => P::new(*x, *y),
            Coord::Polar { angle, radius } => polar(*angle, *radius),
            Coord::Shift { by, at } => {
                let a = self.local_step(at, line);
                let b = self.local_step(by, line);
                P::new(a.x + b.x, a.y + b.y)
            }
            _ => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`shift=` requires a pair of numbers or a polar coordinate; a shift is not measured from a name".to_string(),
                });
                P::new(0.0, 0.0)
            }
        }
    }

    pub(in crate::compile) fn local_point(&mut self, c: &Coord, xf: Xf, line: u32) -> P {
        match c {
            Coord::Abs(x, y) => P::new(*x, *y),
            Coord::Polar { angle, radius } => polar(*angle, *radius),
            Coord::Named(name) => match self.place_of(name) {
                Some(place) => xf.unapply(place.at()),
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: self.no_place(name),
                    });
                    P::new(0.0, 0.0)
                }
            },
            Coord::Anchor { name, anchor } => {
                let p = self.anchor_at(name, anchor, line);
                xf.unapply(p)
            }
            Coord::OnPath { name, t } => match self.on_path(name, *t, line) {
                Some(hit) => xf.unapply(hit.p),
                None => P::new(0.0, 0.0),
            },
            Coord::Rel { .. } => self.rel_here(line),
            Coord::Turn { .. } => self.turn_here(line),
            Coord::Shift { by, at } => {
                let p = self.local_point(at, xf, line);
                let off = self.local_step(by, line);
                P::new(p.x + off.x, p.y + off.y)
            }
            Coord::Derived { .. } => xf.unapply(self.point(c, xf, line)),
            Coord::Aside {
                base,
                anchor,
                dir,
                dist,
                ..
            } => {
                let start = match anchor {
                    // `anchor_at` says what is wrong with a written anchor — no
                    // such name, a bare point, a word that is not one — so the
                    // phrase does not repeat that sentence in its own words.
                    Some(word) => Some(xf.unapply(self.anchor_at(base, word, line))),
                    None => self.aside_edge(base, None, *dir, xf).map(|e| xf.unapply(e)),
                };
                match start {
                    Some(p) => {
                        let (dx, dy) = dist.axes(*dir);
                        P::new(p.x + f32::from(dir.0) * dx, p.y + f32::from(dir.1) * dy)
                    }
                    None => {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!(
                                "No such thing `{base}`; `({base} …)` has no starting point"
                            ),
                        });
                        P::new(0.0, 0.0)
                    }
                }
            }
        }
    }

    /// One of a shape's common or shape-specific anchors or an angle in world
    /// space, or a diagnostic saying what went wrong: no such name, a bare
    /// point, a name that is a path, an anchor word that does not exist.
    pub(in crate::compile) fn anchor_at(
        &mut self,
        name: &str,
        anchor: &str,
        line: u32,
    ) -> P {
        let failed = |msg: String| Diag { line, col: 1, msg };
        match self.place_of(name) {
            // A path has a `t` and no border, so `(l.30)` is a different mistake
            // from `(nope.30)` and says which one it is.
            None if self.paths.contains_key(name) => {
                self.diags.push(failed(format!(
                    "`{name}` is a path, which only supports `({name}, t)`; anchors belong to shapes"
                )));
                P::new(0.0, 0.0)
            }
            None => {
                let msg = self.no_place(name);
                self.diags.push(failed(msg));
                P::new(0.0, 0.0)
            }
            Some(Place::Point(_)) => {
                self.diags
                    .push(failed(format!("`{name}` is a point and has no anchors")));
                P::new(0.0, 0.0)
            }
            Some(Place::Shape(s)) => match s.anchor(anchor) {
                Some(p) => p,
                None => {
                    let hint = nearest(anchor, &ANCHORS)
                        .map(|n| format!(" (did you mean `{n}`?)"))
                        .unwrap_or_default();
                    self.diags.push(failed(format!(
                        "`{name}` has no anchor `{anchor}`{hint}; available anchors are {}",
                        ANCHORS.join(" ")
                    )));
                    P::new(0.0, 0.0)
                }
            },
        }
    }

    /// The point and unit direction at `t` of the named path. Reports a path that
    /// is not there, a `t` outside `0..=1`, and a path with no length to walk:
    /// a zero-length `line` has two ends but no fraction of the way between them.
    pub(in crate::compile) fn on_path(
        &mut self,
        name: &str,
        t: f32,
        line: u32,
    ) -> Option<geom::Hit> {
        let Some(path) = self.paths.get(name).cloned() else {
            // A named shape lives in the other table: it has anchors, not a
            // length to walk, so `(frame, 0.5)` is a different mistake from a
            // name that was never written.
            let msg = match self.place_of(name) {
                Some(Place::Shape(_)) => {
                    format!(
                        "`{name}` is a shape: it has anchors but no endpoints or path parameter"
                    )
                }
                _ if self.regions.contains_key(name) => format!(
                    "A compound region `{name}` has no continuous path parameter"
                ),
                _ => format!("No path named `{name}`"),
            };
            self.diags.push(Diag { line, col: 1, msg });
            return None;
        };
        if !(0.0..=1.0).contains(&t) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("Path parameter must be between 0 and 1: `({name}, {t})`"),
            });
            return None;
        }
        let hit = geom::at(&path.geometry, t);
        if hit.is_none() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("Path `{name}` has no length, so `t` cannot be measured"),
            });
        }
        hit
    }

    /// The turn an `arc` covers, signed: counter-clockwise when `to` is the
    /// larger angle, clockwise when it is the smaller — the reading PGF's
    /// `\pgfpatharc` states ("if #2 > #1 the arc is drawn counter-clockwise,
    /// otherwise it is clockwise", `pgfcorepathconstruct.code.tex:276`). So
    /// `350 → 10` is 340° the long way round, not 20° across zero.
    ///
    /// A full turn or more is reported rather than drawn: the SVG writer emits
    /// one `A`, and an `A` whose ends coincide is dropped whole by the browser
    /// (SVG 1.1 F.6.2) — a figure that compiles must not lose half of itself on
    /// the way out.
    ///
    /// The two overflows get one sentence each: `0 → 450` has nothing to do
    /// with a full circle, so the "use `circle`" line would be advice for a
    /// figure the author is not drawing.
    pub(in crate::compile) fn arc_span(
        &mut self,
        from: f32,
        to: f32,
        line: u32,
    ) -> Option<f32> {
        let delta = to - from;
        let msg = if delta.abs() == 360.0 {
            "Use `circle` for a full turn, or split it into two 180° `arc` statements"
        } else if delta.abs() > 360.0 {
            "A single `arc` draws less than a full turn; split it into several"
        } else {
            return Some(delta);
        };
        self.diags.push(Diag {
            line,
            col: 1,
            msg: msg.into(),
        });
        None
    }

    /// A coordinate in the statement's own space: silently when this is the
    /// collect pass, with the usual diagnostics when it is the writer.
    pub(in crate::compile) fn local_maybe(&mut self, c: &Coord, at: At) -> Option<P> {
        if at.quiet {
            self.silent_local(c, at.xf)
        } else {
            let p = self.local_point(c, at.xf, at.line);
            Some(p)
        }
    }
}
