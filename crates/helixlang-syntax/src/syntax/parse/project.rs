//! Validate project options and associate projected fragments with source statements.
use crate::ast::{Coord, Key, Leg, Stmt, Value};
pub use crate::geom::projection::rotation;
use crate::geom::projection::{Camera, Object};
type Point = [f64; 3];

pub fn triple(k: &Key) -> Result<Point, String> {
    if let Some(Value::List(v)) = &k.value
        && v.len() == 3
        && v.iter().all(|x| x.is_finite())
    {
        return Ok([v[0] as f64, v[1] as f64, v[2] as f64]);
    }
    Err(format!("Expected `{}=[x,y,z]`", k.name))
}

pub fn expand(keys: Vec<Key>) -> Result<Vec<Stmt>, String> {
    let mut view = [0.; 3];
    let mut perspective = false;
    let mut cull = false;
    let mut distance = None;
    let mut near = None;
    let mut objects = vec![];
    let mut sources = vec![];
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
                        return Err(format!("Invalid projected option `{}`", v.name));
                    }
                    _ if crate::KEY_NAMES.contains(&v.name.as_str()) => style.push(v),
                    _ => {
                        return Err(format!("Unknown projected option `{}`", v.name));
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
            let closed = k.name == "face";
            let split = closed
                && style.iter().rev().find(|k| k.name == "stroke").is_some_and(
                    |k| matches!(&k.value, Some(Value::Ident(v)) if v == "none"),
                );
            objects.push(Object {
                points: pts,
                closed,
                split,
            });
            sources.push((k.line, style, radius, label, closed));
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
            ("cull", Some(Value::Disabled)) => cull = false,
            ("distance", Some(Value::Num(d))) if *d > 0. => distance = Some(*d),
            ("near", Some(Value::Num(d))) if *d > 0. => near = Some(*d),
            _ => {
                return Err(format!("Invalid project option `{}`", k.name));
            }
        }
    }
    let camera = Camera {
        view,
        perspective,
        distance,
        near,
        cull,
    };
    let fragments = camera.project(objects)?;
    let mut out = Vec::with_capacity(fragments.len());
    for fragment in fragments {
        let (line, keys, r, label, closed) = sources[fragment.source].clone();
        let pts: Vec<_> = fragment
            .points
            .into_iter()
            .map(|p| Coord::Abs(p.x, p.y))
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
        out.push(stmt);
    }
    Ok(out)
}
