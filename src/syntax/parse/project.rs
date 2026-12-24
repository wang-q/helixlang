//! Camera-space clipping and lowering to ordinary 2D statements.
use crate::ast::{Coord, Key, Leg, Stmt, Value};
type Point = [f64; 3];

pub(crate) fn triple(k: &Key) -> Result<Point, String> {
    if let Some(Value::List(v)) = &k.value
        && v.len() == 3
        && v.iter().all(|x| x.is_finite())
    {
        return Ok([v[0] as f64, v[1] as f64, v[2] as f64]);
    }
    Err(format!("Expected `{}([x,y,z])`", k.name))
}

// Rx Ry Rz, as in CeTZ's ortho-matrix. The homogeneous row is constant.
pub(crate) fn rotation(view: Point) -> impl Fn(Point) -> Point {
    let [(a, b), (c, d), (e, f)] = view.map(|v| v.to_radians().sin_cos());
    move |[x, y, z]| {
        let (x, y) = (f * x - e * y, e * x + f * y);
        let (x, z) = (d * x + c * z, d * z - c * x);
        [x, b * y - a * z, a * y + b * z]
    }
}

fn delta(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}

fn dot(a: Point, b: Point) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

fn cross([x, y, z]: Point, [a, b, c]: Point) -> Point {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}

// A convex face cuts the other plane in a single interval. Project both
// intervals onto their common direction before deciding to split.
fn split_pair(a: &[Point], b: &[Point], camera: Option<f64>) -> Option<[Vec<Point>; 2]> {
    let normal = |face: &[Point]| {
        let edge = delta(face[1], face[0]);
        face[2..]
            .iter()
            .map(|&p| cross(edge, delta(p, face[0])))
            .max_by(|x, y| dot(*x, *x).total_cmp(&dot(*y, *y)))
            .unwrap()
    };
    let na = normal(a);
    let nb = normal(b);
    let axis = cross(na, nb);
    // Points on the same plane can drift slightly after rotation.
    let scale = a
        .iter()
        .chain(b)
        .flatten()
        .fold(0_f64, |m, v| m.max(v.abs()));
    let eps = 64. * f64::EPSILON * scale;
    let side = camera.map_or(nb[2], |d| dot(nb, delta([0., 0., d], b[0])));
    if side == 0. {
        return None;
    }
    let side = side.signum();
    let distance = |n, v| {
        let height = dot(n, v);
        if height.abs() <= eps * dot(n, n).sqrt() {
            0.
        } else {
            height
        }
    };
    let da = |p| side * distance(nb, delta(p, b[0]));
    let db = |p| distance(na, delta(p, a[0]));
    fn interval(
        face: &[Point],
        dist: impl Fn(Point) -> f64,
        axis: Point,
    ) -> Option<(f64, f64)> {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        if !face.iter().any(|&p| dist(p) < 0.) || !face.iter().any(|&p| dist(p) > 0.) {
            return None;
        }
        for (&p, &q) in face.iter().zip(face.iter().cycle().skip(1)) {
            let (x, y) = (dist(p), dist(q));
            if (x <= 0.) != (y <= 0.) {
                let t = dot(intersection(p, q, x, y), axis);
                lo = lo.min(t);
                hi = hi.max(t);
            }
        }
        Some((lo, hi))
    }
    let (l, r) = interval(a, da, axis)?;
    let (u, v) = interval(b, db, axis)?;
    if r.min(v) - l.max(u) <= eps * dot(axis, axis).sqrt() {
        return None;
    }
    Some([
        clip(a.to_vec(), da, true).pop()?,
        clip(a.to_vec(), |p| -da(p), true).pop()?,
    ])
}

fn intersection(a: Point, b: Point, x: f64, y: f64) -> Point {
    if x == 0. {
        return a;
    }
    if y == 0. {
        return b;
    }
    let t = x / (x - y);
    std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
}

fn clip(points: Vec<Point>, dist: impl Fn(Point) -> f64, face: bool) -> Vec<Vec<Point>> {
    if points.iter().all(|&p| dist(p) <= 0.) {
        return vec![points];
    }
    let mut parts = vec![];
    let mut part = vec![];
    let mut prev = if face {
        *points.last().unwrap()
    } else {
        points[0]
    };
    for p in points {
        let (x, y) = (dist(prev), dist(p));
        if (y <= 0.) != (x <= 0.) {
            let hit = intersection(prev, p, x, y);
            if hit != prev && hit != p {
                part.push(hit)
            }
            if !face && y > 0. {
                if part.len() >= 2 {
                    parts.push(std::mem::take(&mut part))
                } else {
                    part.clear()
                }
            }
        }
        if y <= 0. {
            part.push(p)
        }
        prev = p;
    }
    if part.len() >= if face { 3 } else { 2 } {
        parts.push(part)
    }
    parts
}

pub(crate) fn expand(keys: Vec<Key>) -> Result<Vec<Stmt>, String> {
    let mut view = [0.; 3];
    let mut perspective = false;
    let mut cull = false;
    let mut distance = None;
    let mut near = None;
    let mut objects = vec![];
    let mut seen = std::collections::BTreeSet::new();
    for k in keys {
        if matches!(k.name.as_str(), "text" | "point" | "line" | "face") {
            let Some(Value::Keys(local)) = k.value else {
                return Err(format!("Expected an options value for `{}`", k.name));
            };
            let mut pts = vec![];
            let mut style = vec![];
            let mut radius = None;
            let mut label = None;
            for v in local {
                match (v.name.as_str(), &v.value) {
                    ("p", _) => pts.push(triple(&v)?),
                    ("r", Some(Value::Num(n)))
                        if k.name == "point"
                            && radius.is_none()
                            && *n > 0.
                            && (*n as f32).is_finite() =>
                    {
                        radius = Some(*n as f32)
                    }
                    ("text", Some(Value::Str(s)))
                        if k.name == "text" && label.is_none() =>
                    {
                        label = Some(s.clone())
                    }
                    ("r" | "text" | "name", _) => {
                        return Err(format!(
                            "Invalid projected option `{}`",
                            crate::ast::modifier_name(&v.name)
                        ));
                    }
                    _ if crate::KEY_NAMES.contains(&v.name.as_str()) => style.push(v),
                    _ => {
                        return Err(format!(
                            "Unknown projected option `{}`",
                            crate::ast::modifier_name(&v.name)
                        ));
                    }
                }
            }
            let valid = match k.name.as_str() {
                "point" => pts.len() == 1 && radius.is_some(),
                "text" => pts.len() == 1 && label.is_some(),
                "line" => pts.len() >= 2,
                _ => pts.len() >= 3,
            };
            if !valid {
                return Err(format!("Invalid {} geometry or missing r/text", k.name));
            }
            objects.push((k.line, pts, style, radius, label, k.name == "face"));
            continue;
        }
        if !seen.insert(k.name.clone()) {
            return Err(format!(
                "Repeated project option `{}`",
                crate::ast::modifier_name(&k.name)
            ));
        }
        match (k.name.as_str(), &k.value) {
            ("view", _) => view = triple(&k)?,
            ("mode", Some(Value::Ident(m))) if m == "ortho" || m == "perspective" => {
                perspective = m == "perspective"
            }
            ("cull", None) => cull = true,
            ("distance", Some(Value::Num(d))) if *d > 0. => distance = Some(*d),
            ("near", Some(Value::Num(d))) if *d > 0. => near = Some(*d),
            _ => {
                return Err(format!(
                    "Invalid project option `{}`",
                    crate::ast::modifier_name(&k.name)
                ));
            }
        }
    }
    if objects.is_empty() {
        return Err("A projection needs geometry".into());
    }
    if !perspective && (distance.is_some() || near.is_some()) {
        return Err("Camera distances require perspective".into());
    }
    let rotate = rotation(view);
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for (_, pts, ..) in &mut objects {
        for p in pts {
            *p = rotate(*p);
            lo = lo.min(p[2]);
            hi = hi.max(p[2]);
        }
    }
    let span = hi - lo;
    let near = near.unwrap_or(0.01 * span.max(1.));
    let d = distance.unwrap_or((hi + (3. * near).max(2. * span)).max(2. * near));
    if near >= d {
        return Err("Near plane must be closer than camera distance".into());
    }
    let limit = if perspective { d - near } else { f64::INFINITY };
    let mut parts = vec![];
    for (line, points, keys, r, label, closed) in objects {
        for part in clip(points, |p| p[2] - limit, closed) {
            parts.push((line, part, keys.clone(), r, label.clone(), closed));
        }
    }
    // Keep outlines intact. A new closing edge would otherwise be stroked.
    let mut ordered = false;
    if let [a, b] = parts.as_mut_slice()
        && [&*a, &*b].into_iter().all(|(_, _, keys, _, _, face)| {
            *face
                && keys.iter().rev().find(|k| k.name == "stroke").is_some_and(
                    |k| matches!(&k.value, Some(Value::Ident(v)) if v == "none"),
                )
        })
        && let Some([far, near_part]) = split_pair(&a.1, &b.1, perspective.then_some(d))
    {
        a.1 = far;
        let mut front = a.clone();
        front.1 = near_part;
        parts.push(front);
        ordered = true;
    }
    let mut out = vec![];
    for (line, part, keys, r, label, closed) in parts {
        let depth = part.iter().map(|p| p[2]).sum::<f64>() / part.len() as f64;
        let mut xy = vec![];
        for [x, y, z] in part {
            let scale = if perspective {
                d / (d - z).max(near)
            } else {
                1.
            };
            let pair = [x * scale, y * scale];
            if !pair.iter().all(|n| (*n as f32).is_finite()) {
                return Err("Projection overflow".into());
            }
            xy.push(pair)
        }
        if closed
            && cull
            && xy
                .iter()
                .zip(xy.iter().cycle().skip(1))
                .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
                .sum::<f64>()
                <= 0.
        {
            continue;
        }
        let pts: Vec<_> = xy
            .into_iter()
            .map(|[x, y]| Coord::Abs(x as f32, y as f32))
            .collect();
        let stmt = if let Some(text) = label {
            Stmt::Text {
                at: pts[0].clone(),
                text,
                keys,
                line,
            }
        } else if r.is_some() {
            Stmt::Circle {
                pts,
                r,
                keys,
                line,
                fit: false,
                through: None,
            }
        } else {
            Stmt::Line {
                steps: vec![Leg::Line; pts.len() - 1],
                pts,
                keys,
                line,
                closed,
            }
        };
        out.push((depth, stmt));
    }
    if !ordered {
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    Ok(out.into_iter().map(|(_, stmt)| stmt).collect())
}
