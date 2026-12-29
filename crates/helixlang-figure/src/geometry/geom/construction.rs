//! Coordinate constructions corresponding to CeTZ draw/shapes.typ.
use crate::{Bounds, Figure, Item, P, Seg, Subpath};

fn checked(p: Subpath) -> Result<Subpath, String> {
    if !p.start.is_finite()
        || p.segs.iter().any(|s| match s {
            Seg::Line(q) => !q.is_finite(),
            Seg::Curve { c1, c2, to } => ![c1, c2, to].iter().all(|q| q.is_finite()),
        })
    {
        return Err("Non-finite path coordinates".into());
    }
    Ok(p)
}

/// Circumcenter and radius of three distinct non-collinear points.
pub fn circle_through(a: P, b: P, c: P) -> Result<(P, f32), String> {
    let offset = |p: P| (p.x as f64 - a.x as f64, p.y as f64 - a.y as f64);
    let (x, y) = offset(b);
    let (u, v) = offset(c);
    let d = 2. * (x * v - y * u);
    let r = x * x + y * y;
    let s = u * u + v * v;
    let dx = (r * v - s * y) / d;
    let dy = (s * x - r * u) / d;
    let center = P::new((a.x as f64 + dx) as f32, (a.y as f64 + dy) as f32);
    let radius = dx.hypot(dy) as f32;
    if !center.is_finite() || !radius.is_finite() || radius <= 0. {
        return Err(
            "Expected three non-collinear points defining a finite circle".into(),
        );
    }
    Ok((center, radius))
}

/// Split at the middle point to preserve it exactly, including on major arcs.
pub fn arc_through(a: P, b: P, c: P) -> Result<Subpath, String> {
    let (o, r) = circle_through(a, b, c)?;
    let angle = |p: P| (p.y - o.y).atan2(p.x - o.x).to_degrees();
    let sign = if (angle(b) - angle(a)).rem_euclid(360.)
        < (angle(c) - angle(a)).rem_euclid(360.)
    {
        1.
    } else {
        -1.
    };
    let mut parts = vec![];
    for (p, q) in [(a, b), (b, c)] {
        let sweep = sign * ((angle(q) - angle(p)) * sign).rem_euclid(360.);
        if sweep == 0. {
            return Err("Arc endpoints cannot be resolved".into());
        }
        let curves = super::arc_cubics(o, r, angle(p), sweep);
        for (i, &(_, c1, c2, end)) in curves.iter().enumerate() {
            parts.push(Seg::Curve {
                c1,
                c2,
                to: if i + 1 == curves.len() { q } else { end },
            });
        }
    }
    checked(Subpath::new(a, parts, false))
}

/// Cubic with chord-length parameter and a circumcircle tangent at the middle knot.
pub fn bezier_through(a: P, b: P, c: P) -> Result<Subpath, String> {
    let dist = |p: P, q: P| (p.x - q.x).hypot(p.y - q.y);
    let t = dist(a, b) / (dist(a, b) + dist(b, c));
    let u = 1. - t;
    if !(t > 0. && u > 0.) || a == c {
        return Err("Expected three distinct points".into());
    }
    let (dx, dy) = if let Ok((o, r)) = circle_through(a, b, c) {
        let k = ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).signum()
            * dist(a, c)
            / r;
        ((o.y - b.y) * k, (b.x - o.x) * k)
    } else {
        (c.x - a.x, c.y - a.y)
    };
    // Invert the last two levels of de Casteljau at t.
    let controls = |x: f32, y: f32, z: f32, d: f32| {
        let l = y - t * d / 3.;
        let h = y + u * d / 3.;
        let m = (y - u * u * u * x - t * t * t * z) / (3. * u * t);
        (
            (l - u * u * x - t * m) / (u * t),
            (h - t * t * z - u * m) / (u * t),
        )
    };
    let (x, w) = controls(a.x, b.x, c.x, dx);
    let (y, h) = controls(a.y, b.y, c.y, dy);
    checked(Subpath::new(
        a,
        vec![Seg::Curve {
            c1: P::new(x, y),
            c2: P::new(w, h),
            to: c,
        }],
        false,
    ))
}

/// Join open runs in order, connecting gaps with straight segments.
pub fn merge_path(parts: &[Subpath], closed: bool) -> Result<Subpath, String> {
    let start = parts.first().ok_or("Expected at least one path")?.start;
    let mut segs = Vec::new();
    let mut end = start;
    for part in parts {
        if part.closed {
            return Err("Cannot concatenate closed paths".into());
        }
        if end != part.start {
            segs.push(Seg::Line(part.start));
        }
        segs.extend_from_slice(&part.segs);
        end = match part.segs.last() {
            Some(Seg::Line(p) | Seg::Curve { to: p, .. }) => *p,
            None => part.start,
        };
    }
    checked(Subpath::new(start, segs, closed))
}

/// Regular polygon, first vertex at the given angle in degrees.
pub fn polygon(center: P, n: usize, r: f32, degrees: f32) -> Result<Subpath, String> {
    vertices(center, n, r, None, degrees)
}
/// Alternating outer and inner radii, with n outer vertices.
pub fn star(
    center: P,
    n: usize,
    r: f32,
    inner: f32,
    degrees: f32,
) -> Result<Subpath, String> {
    vertices(center, n, r, Some(inner), degrees)
}
fn vertices(
    o: P,
    n: usize,
    r: f32,
    inner: Option<f32>,
    degrees: f32,
) -> Result<Subpath, String> {
    if !(3..=1_000_000).contains(&n)
        || r <= 0.
        || inner.is_some_and(|s| s <= 0. || s >= r)
    {
        return Err("Expected 3..1000000 vertices and positive ordered radii".into());
    }
    let count = if inner.is_some() { 2 * n } else { n };
    let point = |i: usize| {
        let (s, c) = (degrees.to_radians()
            + std::f32::consts::TAU * i as f32 / count as f32)
            .sin_cos();
        let len = if i.is_multiple_of(2) {
            r
        } else {
            inner.unwrap_or(r)
        };
        o.shifted(c * len, s * len)
    };
    checked(Subpath::new(
        point(0),
        (1..count).map(|i| Seg::Line(point(i))).collect(),
        true,
    ))
}

/// Map a data rectangle to a page rectangle. Returns SVG-order affine coefficients.
pub fn viewport(data: Bounds, page: Bounds) -> Result<[f32; 6], String> {
    let (w, h) = data.size();
    let (u, v) = page.size();
    let (x, y) = (u / w, v / h);
    let m = [
        x,
        0.,
        0.,
        y,
        page.min.x - data.min.x * x,
        page.min.y - data.min.y * y,
    ];
    if [w, h, u, v, x, y].iter().any(|z| *z <= 0.) || !m.iter().all(|z| z.is_finite()) {
        return Err("Expected finite non-empty rectangles".into());
    }
    Ok(m)
}

/// Apply `[a,b,c,d,e,f]` to all knots and controls without changing stroke width.
pub fn transform_path(
    path: &Subpath,
    [a, b, c, d, e, f]: [f32; 6],
) -> Result<Subpath, String> {
    let map = |p: P| P::new(a * p.x + c * p.y + e, b * p.x + d * p.y + f);
    checked(Subpath::new(
        map(path.start),
        path.segs
            .iter()
            .map(|s| match *s {
                Seg::Line(p) => Seg::Line(map(p)),
                Seg::Curve { c1, c2, to } => Seg::Curve {
                    c1: map(c1),
                    c2: map(c2),
                    to: map(to),
                },
            })
            .collect(),
        path.closed,
    ))
}

/// Orthographic plane specified by its projected origin and two basis vectors.
pub fn project_plane(path: &Subpath, [o, x, y]: [P; 3]) -> Result<Subpath, String> {
    transform_path(path, [x.x, x.y, y.x, y.y, o.x, o.y])
}

/// Draw lower depths first, preserving order at equal depth.
pub fn layered_figure(mut layers: Vec<(i32, Vec<Item>)>) -> Figure {
    layers.sort_by_key(|l| l.0);
    let mut items = vec![];
    let mut splits = vec![];
    let mut previous = None;
    for (depth, mut batch) in layers {
        if batch.is_empty() {
            continue;
        }
        if previous.is_some_and(|p| p != depth) {
            splits.push(items.len());
        }
        items.append(&mut batch);
        previous = Some(depth);
    }
    let mut fig = crate::figure_of(items);
    fig.splits = splits;
    fig
}

// Unit-tension equations from CeTZ src/hobby.typ. Each row stores the
// lower, diagonal, upper and right-hand coefficients, respectively.
fn solve(mut rows: Vec<[f64; 4]>) -> Vec<f64> {
    for i in 1..rows.len() {
        let prev = rows[i - 1];
        let k = rows[i][0] / prev[1];
        rows[i][1] -= k * prev[2];
        rows[i][3] -= k * prev[3];
    }
    let mut next = 0.;
    for row in rows.iter_mut().rev() {
        next = (row[3] - row[2] * next) / row[1];
        row[3] = next;
    }
    rows.into_iter().map(|r| r[3]).collect()
}
fn velocity(a: f64, b: f64) -> f64 {
    let (s, x) = a.sin_cos();
    let (t, y) = b.sin_cos();
    (2. + 2f64.sqrt() * (s - t / 16.) * (t - s / 16.) * (x - y))
        / (1. + x * (5f64.sqrt() - 1.) / 2. + y * (3. - 5f64.sqrt()) / 2.)
}
/// Hobby interpolation with unit tension and unit end curl.
/// A closed path takes distinct knots without repeating the first.
pub fn hobby(points: &[P], closed: bool) -> Result<Subpath, String> {
    let n = points.len();
    if n < 2 || closed && n < 3 {
        return Err("Too few Hobby knots".into());
    }
    let edges = if closed { n } else { n - 1 };
    let mut lengths = vec![];
    let mut headings = vec![];
    for i in 0..edges {
        let (p, q) = (points[i], points[(i + 1) % n]);
        let (x, y) = (q.x as f64 - p.x as f64, q.y as f64 - p.y as f64);
        let d = x.hypot(y);
        if !d.is_finite() || d == 0. {
            return Err("Expected finite distinct consecutive Hobby knots".into());
        }
        lengths.push(d);
        headings.push(y.atan2(x));
    }
    if n == 2 {
        return Ok(Subpath::new(points[0], vec![Seg::Line(points[1])], false));
    }
    let mut turns = vec![0.; n];
    let mut rows = vec![[0.; 4]; n];
    let inner = if closed { 0..n } else { 1..n - 1 };
    for i in inner.clone() {
        let delta = headings[i] - headings[(i + n - 1) % n];
        turns[i] = delta.sin().atan2(delta.cos());
    }
    for i in inner {
        let a = 1. / lengths[(i + n - 1) % n];
        let b = 1. / lengths[i];
        rows[i] = [
            a,
            2. * (a + b),
            b,
            -2. * a * turns[i] - b * turns[(i + 1) % n],
        ];
    }
    let alpha = if closed {
        // Rank-one correction for the two wraparound coefficients.
        let a = rows[0][0];
        let b = rows[n - 1][2];
        rows[0][1] -= a;
        rows[n - 1][1] -= b;
        let mut y = solve(rows.clone());
        for r in &mut rows {
            r[3] = 0.;
        }
        rows[0][3] = a;
        rows[n - 1][3] = b;
        let z = solve(rows);
        let factor = (y[0] + y[n - 1]) / (1. + z[0] + z[n - 1]);
        for (v, w) in y.iter_mut().zip(z) {
            *v -= factor * w;
        }
        y
    } else {
        rows[0] = [0., 1., 1., -turns[1]];
        rows[n - 1] = [1., 1., 0., 0.];
        solve(rows)
    };
    let mut segs = vec![];
    for i in 0..edges {
        let j = (i + 1) % n;
        let (a, b) = (alpha[i], -alpha[j] - turns[j]);
        let handle = |p: P, theta: f64, len: f64| {
            let (s, c) = theta.sin_cos();
            P::new((p.x as f64 + c * len) as f32, (p.y as f64 + s * len) as f32)
        };
        let d = lengths[i] / 3.;
        segs.push(Seg::Curve {
            c1: handle(points[i], headings[i] + a, d * velocity(a, b)),
            c2: handle(points[j], headings[i] - b, -d * velocity(b, a)),
            to: points[j],
        });
    }
    checked(Subpath::new(points[0], segs, closed))
}
