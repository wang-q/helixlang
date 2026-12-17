//! Camera-space clipping and lowering to ordinary 2D statements.
use crate::ast::{Coord, Key, Leg, Stmt, Value};
type Point = [f64; 3];

fn triple(k: &Key) -> Result<Point, String> {
    if let Some(Value::List(v)) = &k.value
        && v.len() == 3
        && v.iter().all(|x| x.is_finite())
    {
        return Ok([v[0] as f64, v[1] as f64, v[2] as f64]);
    }
    Err(format!("Expected `{}=(x,y,z)`", k.name))
}

// Rx Ry Rz, as in CeTZ's ortho-matrix. The homogeneous row is constant.
fn rotation(view: Point) -> impl Fn(Point) -> Point {
    let [(a, b), (c, d), (e, f)] = view.map(|v| v.to_radians().sin_cos());
    move |[x, y, z]| {
        let (x, y) = (f * x - e * y, e * x + f * y);
        let (x, z) = (d * x + c * z, d * z - c * x);
        [x, b * y - a * z, a * y + b * z]
    }
}

fn clip(points: Vec<Point>, limit: f64, face: bool) -> Vec<Vec<Point>> {
    if points.iter().all(|p| p[2] <= limit) {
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
        if (p[2] <= limit) != (prev[2] <= limit) {
            let t = (limit - prev[2]) / (p[2] - prev[2]);
            let hit = [
                prev[0] + t * (p[0] - prev[0]),
                prev[1] + t * (p[1] - prev[1]),
                limit,
            ];
            if hit != prev && hit != p {
                part.push(hit)
            }
            if !face && p[2] > limit {
                if part.len() >= 2 {
                    parts.push(std::mem::take(&mut part))
                } else {
                    part.clear()
                }
            }
        }
        if p[2] <= limit {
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
                return Err(format!("Expected a block for {}", k.name));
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
                        return Err(format!("Invalid projected option `{}`", v.name));
                    }
                    _ if crate::KEY_NAMES.contains(&v.name.as_str()) => style.push(v),
                    _ => return Err(format!("Unknown projected option `{}`", v.name)),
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
            return Err(format!("Repeated project option `{}`", k.name));
        }
        match (k.name.as_str(), &k.value) {
            ("view", _) => view = triple(&k)?,
            ("mode", Some(Value::Ident(m))) if m == "ortho" || m == "perspective" => {
                perspective = m == "perspective"
            }
            ("cull", None) => cull = true,
            ("distance", Some(Value::Num(d))) if *d > 0. => distance = Some(*d),
            ("near", Some(Value::Num(d))) if *d > 0. => near = Some(*d),
            _ => return Err(format!("Invalid project option `{}`", k.name)),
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
    let mut out = vec![];
    for (line, points, keys, r, label, closed) in objects {
        for part in clip(points, limit, closed) {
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
            let keys = keys.clone();
            let stmt = if let Some(text) = label.clone() {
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
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(out.into_iter().map(|(_, stmt)| stmt).collect())
}
