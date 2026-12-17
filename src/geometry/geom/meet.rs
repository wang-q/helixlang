//! Segment intersections in parameter space, independent of arc-length sampling.
use super::{P, Seg};

// Roundoff at shared extrema must not separate two touching hulls.
const EPS: f64 = 1e-12;
type Point = [f64; 2];
type Cubic = [Point; 4];

fn point(p: P) -> Point {
    [p.x.into(), p.y.into()]
}
fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross(a: Point, b: Point) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn lerp(a: Point, b: Point, t: f64) -> Point {
    [a[0] * (1. - t) + b[0] * t, a[1] * (1. - t) + b[1] * t]
}

fn split([a, b, c, d]: Cubic, t: f64) -> (Cubic, Cubic) {
    let (ab, bc, cd) = (lerp(a, b, t), lerp(b, c, t), lerp(c, d, t));
    let (u, v) = (lerp(ab, bc, t), lerp(bc, cd, t));
    let m = lerp(u, v, t);
    ([a, ab, u, m], [m, v, cd, d])
}

// Interior roots of the derivative of a scalar cubic in Bernstein form.
// Use the product of roots for the smaller one to avoid cancellation.
fn extrema([a, b, c, d]: [f64; 4]) -> impl Iterator<Item = f64> {
    let (u, v, w) = (b - a, c - b, d - c);
    let (aa, h) = (u - 2. * v + w, v - u);
    let disc = h * h - aa * u;
    let q = -h - disc.sqrt().copysign(h);
    [q / aa, u / q].into_iter().filter(|&t| t > 0. && t < 1.)
}

fn cuts(values: [f64; 4]) -> Vec<f64> {
    let mut ts = vec![0., 1.];
    ts.extend(extrema(values));
    ts.sort_by(f64::total_cmp);
    ts.dedup();
    ts
}

const OVERLAP: &str = "Curves overlap: there is no isolated intersection";

// CeTZ line-cubic-intersections: intersect the supporting line first,
// then discard roots outside the finite segment.
fn line_curve(
    a: P,
    b: P,
    c: Cubic,
    emit: &mut impl FnMut(f64, f64, P),
) -> Result<(), &'static str> {
    let a = point(a);
    let dir = sub(point(b), a);
    let len = dir[0].hypot(dir[1]);
    if len == 0. {
        return Ok(());
    }
    let axis = usize::from(dir[1].abs() > dir[0].abs());
    let along = |p: Point| (p[axis] - a[axis]) / dir[axis];
    let distance = |p: Point| cross(dir, sub(p, a)) / len;
    let ds = c.map(distance);
    // All control points on one side imply the entire cubic is on that side.
    if ds.iter().all(|&d| d > EPS) || ds.iter().all(|&d| d < -EPS) {
        return Ok(());
    }
    let at = |t| split(c, t).0[3];
    if ds.iter().all(|&d| d == 0.) {
        let ts = cuts(c.map(along));
        let mut touch = None;
        for w in ts.windows(2) {
            let (u, v) = (along(at(w[0])), along(at(w[1])));
            if u.min(v).max(0.) < u.max(v).min(1.) {
                return Err(OVERLAP);
            }
        }
        for t in ts {
            let p = at(t);
            let s = along(p);
            if (0.0..=1.0).contains(&s) {
                touch = Some((s, t, p))
            }
        }
        if let Some((s, t, p)) = touch {
            emit(s, t, P::new(p[0] as f32, p[1] as f32))
        }
        return Ok(());
    }
    let mut accept = |t: f64| {
        let p = at(t);
        let s = along(p);
        if (-EPS..=1. + EPS).contains(&s) {
            emit(s.clamp(0., 1.), t, P::new(p[0] as f32, p[1] as f32))
        }
    };
    let ts = cuts(ds);
    // Test stationary points explicitly: a double root never changes sign.
    for &t in &ts {
        if distance(at(t)).abs() <= EPS {
            accept(t)
        }
    }
    for pair in ts.windows(2) {
        let (mut l, mut r) = (pair[0], pair[1]);
        let (dl, dr) = (distance(at(l)), distance(at(r)));
        if dl * dr >= 0. {
            continue;
        }
        for _ in 0..56 {
            let m = (l + r) * 0.5;
            if distance(at(m)) * dl > 0. {
                l = m
            } else {
                r = m
            }
        }
        accept((l + r) * 0.5);
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Piece {
    curve: Cubic,
    start: f64,
    end: f64,
}

impl Piece {
    fn mid(self) -> f64 {
        (self.start + self.end) * 0.5
    }
    fn halves(self) -> [Self; 2] {
        let (l, r) = split(self.curve, 0.5);
        [
            Self {
                curve: l,
                start: self.start,
                end: self.mid(),
            },
            Self {
                curve: r,
                start: self.mid(),
                end: self.end,
            },
        ]
    }
}

// Split at extrema so the endpoints bound each coordinate exactly.
fn monotone(c: Cubic) -> Vec<Piece> {
    let mut ts = cuts(c.map(|p| p[0]));
    ts.extend(extrema(c.map(|p| p[1])));
    ts.sort_by(f64::total_cmp);
    ts.dedup();
    let mut rest = c;
    ts.windows(2)
        .map(|w| {
            let (piece, next) = split(rest, (w[1] - w[0]) / (1. - w[0]));
            rest = next;
            Piece {
                curve: piece,
                start: w[0],
                end: w[1],
            }
        })
        .collect()
}

fn span(c: Cubic) -> f64 {
    let d = sub(c[3], c[0]);
    d[0].abs().max(d[1].abs())
}

// Also separate by chord normals: two nearly parallel diagonals can have
// overlapping axis-aligned boxes long after their control hulls separate.
fn separated(a: Cubic, b: Cubic) -> bool {
    let d = sub(a[3], a[0]);
    let project = |p| cross(d, sub(p, a[0]));
    let (u, v) = (project(a[1]), project(a[2]));
    let lo = u.min(v).min(0.) - EPS * span(a);
    let hi = u.max(v).max(0.) + EPS * span(a);
    b.iter().all(|&p| project(p) < lo) || b.iter().all(|&p| project(p) > hi)
}

fn curve_curve(
    a: Cubic,
    b: Cubic,
    emit: &mut impl FnMut(f64, f64, P),
) -> Result<(), &'static str> {
    if a == b || a.iter().eq(b.iter().rev()) {
        return Err(OVERLAP);
    }
    // Reject disjoint control boxes before allocating pieces for this pair.
    for i in 0..2 {
        let range = |curve: Cubic| {
            curve
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(p[i]), hi.max(p[i]))
                })
        };
        let ((al, ah), (bl, bh)) = (range(a), range(b));
        if al > bh || bl > ah {
            return Ok(());
        }
    }
    let (aa, bb) = (monotone(a), monotone(b));
    let mut stack = vec![];
    for &u in &aa {
        for &v in &bb {
            stack.push((u, v, 0));
        }
    }
    let mut remaining = 65536;
    while let Some((first, second, depth)) = stack.pop() {
        let (u, v) = (first.curve, second.curve);
        if remaining == 0 || depth > 128 {
            return Err(
                "Possible curve overlap or unresolved intersection: subdivision limit reached",
            );
        }
        remaining -= 1;
        if (0..2).any(|i| {
            u[0][i].min(u[3][i]) > v[0][i].max(v[3][i]) + EPS
                || v[0][i].min(v[3][i]) > u[0][i].max(u[3][i]) + EPS
        }) || separated(u, v)
            || separated(v, u)
        {
            continue;
        }
        let (su, sv) = (span(u), span(v));
        if su.max(sv) <= 1e-7 {
            let p = lerp(lerp(u[0], u[3], 0.5), lerp(v[0], v[3], 0.5), 0.5);
            emit(first.mid(), second.mid(), P::new(p[0] as f32, p[1] as f32));
        } else if su > sv {
            for half in first.halves() {
                stack.push((half, second, depth + 1))
            }
        } else {
            for half in second.halves() {
                stack.push((first, half, depth + 1))
            }
        }
    }
    Ok(())
}

/// Emits segment parameters in input order and the shared point. Adjacent
/// pieces may report the same vertex, merged by the path-level caller.
pub(crate) fn crossings(
    a: Seg,
    b: Seg,
    mut emit: impl FnMut(f64, f64, P),
) -> Result<(), &'static str> {
    use Seg::{Cubic, Line};
    match (a, b) {
        (Line { a: a1, b: a2 }, Line { a: b1, b: b2 }) => {
            if let Some((t, u, p)) = line_line(a1, a2, b1, b2) {
                emit(t, u, p)
            }
            Ok(())
        }
        (Line { a, b }, Cubic { p0, c1, c2, p3 }) => {
            line_curve(a, b, [p0, c1, c2, p3].map(point), &mut emit)
        }
        (Cubic { p0, c1, c2, p3 }, Line { a, b }) => {
            line_curve(a, b, [p0, c1, c2, p3].map(point), &mut |s, t, p| {
                emit(t, s, p)
            })
        }
        (
            Cubic { p0, c1, c2, p3 },
            Cubic {
                p0: q0,
                c1: d1,
                c2: d2,
                p3: q3,
            },
        ) => curve_curve(
            [p0, c1, c2, p3].map(point),
            [q0, d1, d2, q3].map(point),
            &mut emit,
        ),
        _ => Err("Circular arcs are not supported by `meet`"),
    }
}

fn line_line(a1: P, a2: P, b1: P, b2: P) -> Option<(f64, f64, P)> {
    let (rx, ry) = (a2.x - a1.x, a2.y - a1.y);
    let (sx, sy) = (b2.x - b1.x, b2.y - b1.y);
    let den = rx * sy - ry * sx;
    // Zero means parallel, or the same edge twice, which is not a
    // crossing either. The bound is relative to the two lengths,
    // so a long edge and a short one are judged by the angle
    // between them rather than by the numbers they happen to have.
    if den.abs() <= 1e-9 * (rx.hypot(ry) * sx.hypot(sy)).max(1e-9) {
        return None;
    }
    let (qx, qy) = (b1.x - a1.x, b1.y - a1.y);
    let t = (qx * sy - qy * sx) / den;
    let u = (qx * ry - qy * rx) / den;
    if !(-1e-5..=1.0 + 1e-5).contains(&t) || !(-1e-5..=1.0 + 1e-5).contains(&u) {
        return None;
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
    Some((tc.into(), uc.into(), p))
}

pub(crate) fn segments(path: &super::Path) -> Vec<Seg> {
    let mut segs = path.segs.clone();
    if path.closed
        && let (Some(first), Some(last)) = (segs.first(), segs.last())
    {
        let a = match *last {
            Seg::Line { b, .. } => b,
            Seg::Cubic { p3, .. } => p3,
            Seg::Arc { .. } => super::eval(last, 1.).0,
        };
        let b = match *first {
            Seg::Line { a, .. } => a,
            Seg::Cubic { p0, .. } => p0,
            Seg::Arc { .. } => super::eval(first, 0.).0,
        };
        if super::dist(a, b) > 1e-9 {
            segs.push(Seg::Line { a, b })
        }
    }
    segs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parameters_follow_the_input_order() {
        let arch = Seg::Cubic {
            p0: P::new(0., 0.),
            c1: P::new(40., 80.),
            c2: P::new(80., 80.),
            p3: P::new(120., 0.),
        };
        let vertical = Seg::Line {
            a: P::new(30., 0.),
            b: P::new(30., 60.),
        };
        let cubic = Seg::Cubic {
            p0: P::new(30., 0.),
            c1: P::new(30., 20.),
            c2: P::new(30., 40.),
            p3: P::new(30., 60.),
        };
        for other in [vertical, cubic] {
            for (a, b, t, u) in [(arch, other, 0.25, 0.75), (other, arch, 0.75, 0.25)] {
                let mut found = false;
                crossings(a, b, |s, r, p| {
                    assert!((s - t).abs() < 1e-7 && (r - u).abs() < 1e-7, "{s} {r}");
                    assert_eq!(p, P::new(30., 45.));
                    found = true;
                })
                .unwrap();
                assert!(found);
            }
        }
    }
}
