//! Numeric points are ordinary lists. Names and path-dependent operations
//! retain their arguments as records until a drawing supplies a frame.

use super::eval::number;
use crate::{
    ast::{self, Coord, Op, Step, Walk},
    expr::Value::{self, Float, List, Text},
    geom::coordinates::{along, foot, polar},
    ir::P,
};
use std::ops::RangeInclusive;

pub(super) fn arity(name: &str) -> Option<RangeInclusive<usize>> {
    Some(match name {
        "relative" | "advance" | "turn" => 1..=1,
        "polar" | "offset" | "xy" | "anchor" | "on_path" => 2..=2,
        "beside" => 2..=3,
        "foot" => 3..=3,
        "lerp" | "toward" => 3..=4,
        _ => return None,
    })
}

pub(super) fn call(name: &str, args: &[Value]) -> Result<Value, String> {
    match operation(name, args)? {
        Coord::Abs(x, y) => Ok(List([Float(x.into()), Float(y.into())].into())),
        _ => Ok(List(
            [
                List([Text("op".into()), Text(name.into())].into()),
                List([Text("args".into()), List(args.to_vec().into())].into()),
            ]
            .into(),
        )),
    }
}

fn descriptor(value: &Value) -> Option<(&str, &[Value])> {
    let List(items) = value else { return None };
    let [List(op), List(args)] = items.as_slice() else {
        return None;
    };
    let [Text(first), Text(name)] = op.as_slice() else {
        return None;
    };
    let [Text(second), List(values)] = args.as_slice() else {
        return None;
    };
    (first.as_str() == "op" && second.as_str() == "args")
        .then_some((name.as_str(), values.as_slice()))
}

fn scalar(v: &Value) -> Result<f32, String> {
    narrow(number(v)?)
}

pub(super) fn narrow(n: f64) -> Result<f32, String> {
    let component = n as f32;
    if component == 0. && n != 0. {
        return Err("Coordinate argument is outside the drawable range. A nonzero number would round to zero.".into());
    }
    Ok(component)
}

pub(super) fn pair(value: &Value) -> Result<(f32, f32), String> {
    if let Some((name, _)) = descriptor(value) {
        return Err(format!(
            "Expected a numeric pair [x,y]. The `{name}` record stores an operation and its arguments."
        ));
    }
    if let List(items) = value
        && let [x, y] = items.as_slice()
    {
        return Ok((scalar(x)?, scalar(y)?));
    }
    Err("Expected a point [x,y]".into())
}

fn text(v: &Value) -> Result<&str, String> {
    match v {
        Text(name) if !name.is_empty() => Ok(name.as_str()),
        _ => Err("Expected a nonempty name".into()),
    }
}

pub(super) fn point(value: &Value) -> Result<Coord, String> {
    if let Some((name, args)) = descriptor(value) {
        // Revalidate input records, including those supplied by an external host.
        return operation(name, args);
    }
    if let Text(_) = value {
        return Ok(Coord::Named(text(value)?.to_owned()));
    }
    let (x, y) = pair(value)?;
    Ok(Coord::Abs(x, y))
}

pub(super) fn is_collection(value: &Value) -> bool {
    matches!(value, List(items) if descriptor(value).is_none()
        && (items.iter().any(|v| matches!(v, List(_)))
            || items.iter().all(|v| matches!(v, Text(_)))))
}

pub(super) fn points(value: Value) -> Result<Vec<Coord>, String> {
    if let List(items) = &value {
        if items.is_empty() {
            return Err("Expected a nonempty array of points".into());
        }
        if is_collection(&value) {
            return items
                .iter()
                .enumerate()
                .map(|(i, v)| point(v).map_err(|e| format!("Point {}: {e}", i + 1)))
                .collect();
        }
    }
    point(&value).map(|p| vec![p])
}

pub(super) fn position(v: &Value) -> Result<Coord, String> {
    match point(v)? {
        Coord::Rel { .. } | Coord::Turn { .. } => {
            Err("A path step cannot be used as an absolute point".into())
        }
        p => Ok(p),
    }
}

fn derived(base: Coord, op: Op) -> Coord {
    Coord::Derived {
        base: Box::new(base),
        ops: vec![op],
    }
}

fn operation(name: &str, args: &[Value]) -> Result<Coord, String> {
    let result = match (name, args) {
        ("polar", [angle, radius]) => {
            let angle = scalar(angle)?;
            let radius = scalar(radius)?;
            if radius < 0. {
                return Err("Polar radius cannot be negative. To reverse direction, add 180 degrees to the angle and use a positive radius.".into());
            }
            let p = polar(angle, radius);
            Coord::Abs(p.x, p.y)
        }
        ("relative" | "advance" | "turn", [by]) => {
            let (x, y) = pair(by)?;
            let step = Box::new(Coord::Abs(x, y));
            if name == "turn" {
                Coord::Turn { step }
            } else {
                Coord::Rel {
                    step,
                    advance: name == "advance",
                }
            }
        }
        ("anchor", [base, anchor]) => Coord::Anchor {
            name: text(base)?.into(),
            anchor: match anchor {
                Text(word) if word.parse::<f32>().is_ok_and(|deg| !deg.is_finite()) => {
                    return Err("Anchor angle must be finite".into());
                }
                Text(_) => text(anchor)?.into(),
                _ => scalar(anchor)?.to_string(),
            },
        },
        ("on_path", [path, amount]) => {
            let name = text(path)?.to_owned();
            let t = number(amount)?;
            if !(0.0..=1.0).contains(&t) {
                return Err("Path parameter must be between 0 and 1".into());
            }
            Coord::OnPath {
                name,
                t: narrow(t)?,
            }
        }
        ("beside", [base, direction, rest @ ..]) if rest.len() <= 1 => {
            beside(position(base)?, text(direction)?, rest.first())?
        }
        ("offset", [base, by]) => {
            let base = position(base)?;
            let (dx, dy) = pair(by)?;
            match base {
                Coord::Abs(x, y) => Coord::Abs(x + dx, y + dy),
                _ => derived(base, Op::Offset(dx, dy)),
            }
        }
        ("xy", [a, b]) => match (position(a)?, position(b)?) {
            (Coord::Abs(x, _), Coord::Abs(_, y)) => Coord::Abs(x, y),
            (a, b) => derived(a, Op::Down(b)),
        },
        ("lerp" | "toward", [a, b, amount, rest @ ..]) if rest.len() <= 1 => {
            let a = position(a)?;
            let b = position(b)?;
            let amount = scalar(amount)?;
            let step = if name == "lerp" {
                Step::Part(amount)
            } else {
                Step::Length(amount)
            };
            let turn = rest.first().map(scalar).transpose()?;
            match (a, b) {
                (Coord::Abs(x, y), Coord::Abs(u, v)) => {
                    let p = along(P::new(x, y), P::new(u, v), step, turn).ok_or(
                        "`toward` requires a direction, but the two points are the same",
                    )?;
                    Coord::Abs(p.x, p.y)
                }
                (a, to) => derived(a, Op::Along { step, turn, to }),
            }
        }
        ("foot", [p, a, b]) => match (position(p)?, position(a)?, position(b)?) {
            (Coord::Abs(x, y), Coord::Abs(u, v), Coord::Abs(s, t)) => {
                let q = foot(P::new(u, v), P::new(x, y), P::new(s, t))
                    .ok_or("A projection needs a line through two distinct points")?;
                Coord::Abs(q.x, q.y)
            }
            (through, a, onto) => derived(a, Op::Foot { through, onto }),
        },
        _ => {
            return Err(format!(
                "Invalid coordinate operation or arguments for `{name}`"
            ));
        }
    };
    if let Coord::Abs(x, y) = result
        && (!x.is_finite() || !y.is_finite())
    {
        return Err(format!(
            "The result of `{name}` is outside the drawable range"
        ));
    }
    Ok(result)
}

fn beside(
    base: Coord,
    direction: &str,
    distance: Option<&Value>,
) -> Result<Coord, String> {
    let (base, anchor) = match base {
        Coord::Named(n) => (n, None),
        Coord::Anchor { name, anchor } => (name, Some(anchor)),
        _ => return Err("`beside` requires a shape name or anchor".into()),
    };
    let mut words = direction.split_whitespace();
    let Some(mut dir) = words.next().and_then(ast::dir_of) else {
        return Err(format!("Expected a direction from {}", ast::DIR_WORDS));
    };
    if let Some(other) = words.next() {
        let Some((x, y)) = ast::dir_of(other)
            .filter(|(x, _)| (*x == 0) != (dir.0 == 0) && words.next().is_none())
        else {
            return Err(
                "A corner needs one horizontal direction and one vertical direction."
                    .into(),
            );
        };
        dir = (dir.0 + x, dir.1 + y);
    }
    if matches!(distance, Some(List(_))) && (dir.0 == 0 || dir.1 == 0) {
        return Err(
            "A single direction uses one axis and cannot take a pair of distances."
                .into(),
        );
    }
    let dist = distance
        .map(self::distance)
        .transpose()?
        .unwrap_or(Walk::Along(0.));
    let (x, y) = dist.pair();
    if x < 0. || y < 0. {
        return Err("Relative placement distance cannot be negative.".into());
    }
    Ok(Coord::Aside {
        base,
        anchor,
        dir,
        dist,
        inherited: distance.is_none(),
    })
}

pub(super) fn distance(v: &Value) -> Result<Walk, String> {
    if let List(_) = v {
        let (x, y) = pair(v)?;
        Ok(Walk::Axes(x, y))
    } else {
        Ok(Walk::Along(scalar(v)?))
    }
}
