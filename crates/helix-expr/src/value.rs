use super::Kind;
use Value::*;
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Text(String),
    List(Vec<Value>),
    Null,
}

pub(super) fn finite(x: f64) -> Result<Value, Kind> {
    x.is_finite().then_some(Float(x)).ok_or(Kind::NonFinite)
}

fn number(x: &Value) -> Result<f64, Kind> {
    match x {
        Int(i) => Ok(*i as f64),
        Float(f) => Ok(*f),
        _ => Err(Kind::Type),
    }
}

// Compare the integral parts before looking at the fraction. Casting i to f64
// first would collapse adjacent genomic identifiers above 2^53.
fn mixed(i: i64, f: f64) -> Ordering {
    if f >= -(i64::MIN as f64) {
        return Ordering::Less;
    }
    if f < i64::MIN as f64 {
        return Ordering::Greater;
    }
    i.cmp(&(f as i64))
        .then_with(|| 0.0f64.partial_cmp(&f.fract()).unwrap_or(Ordering::Equal))
}

fn compare(a: &Value, b: &Value) -> Result<Ordering, Kind> {
    Ok(match (a, b) {
        (Int(x), Int(y)) => x.cmp(y),
        (Int(i), Float(f)) => mixed(*i, *f),
        (Float(f), Int(i)) => mixed(*i, *f).reverse(),
        (Float(x), Float(y)) => x.partial_cmp(y).ok_or(Kind::NonFinite)?,
        (Text(x), Text(y)) => x.cmp(y),
        _ => return Err(Kind::Type),
    })
}

pub(super) fn apply(name: &str, mut values: Vec<Value>) -> Result<Value, Kind> {
    let args = values.as_slice();
    match (name, args) {
        ("list", _) => return Ok(List(values)),
        ("not", [Bool(b)]) => return Ok(Bool(!b)),
        ("+", [v @ (Int(_) | Float(_))]) => return Ok(v.clone()),
        ("abs", [Int(n)]) => return n.checked_abs().map(Int).ok_or(Kind::Overflow),
        ("-", [Int(n)]) => return n.checked_neg().map(Int).ok_or(Kind::Overflow),
        ("-", [Float(n)]) => return Ok(Float(-n)),
        ("abs", [Float(n)]) => return Ok(Float(n.abs())),
        ("sqrt", [v]) => {
            let n = number(v)?;
            return if n < 0.0 {
                Err(Kind::Domain)
            } else {
                finite(n.sqrt())
            };
        }
        ("sin_deg", [v]) => return finite(number(v)?.to_radians().sin()),
        ("sin_rad", [v]) => return finite(number(v)?.sin()),
        ("count" | "len", [List(v)]) => return Ok(Int(v.len() as i64)),
        ("len", [Text(v)]) => return Ok(Int(v.chars().count() as i64)),
        ("first", [List(v)]) => return Ok(v.first().cloned().unwrap_or(Null)),
        ("last", [List(v)]) => return Ok(v.last().cloned().unwrap_or(Null)),
        ("item", [List(v), Int(i)]) => {
            return v
                .get(usize::try_from(*i).map_err(|_| Kind::Bounds)?)
                .cloned()
                .ok_or(Kind::Bounds);
        }
        ("sort", [List(_)]) => {
            let List(mut list) = values.pop().unwrap() else {
                unreachable!()
            };
            if let Some(first) = list.first() {
                for v in &list {
                    compare(first, v)?;
                }
                list.sort_by(|x, y| compare(x, y).unwrap());
            }
            return Ok(List(list));
        }
        _ => {}
    }
    let [a, b] = args else { return Err(Kind::Type) };
    if matches!(name, "==" | "!=") {
        let eq = match (a, b) {
            (Bool(x), Bool(y)) => x == y,
            (Null, Null) => true,
            _ => compare(a, b)?.is_eq(),
        };
        return Ok(Bool(eq == (name == "==")));
    }
    match name {
        "<" => return Ok(Bool(compare(a, b)?.is_lt())),
        ">" => return Ok(Bool(compare(a, b)?.is_gt())),
        "<=" => return Ok(Bool(compare(a, b)?.is_le())),
        ">=" => return Ok(Bool(compare(a, b)?.is_ge())),
        "max" | "min" => {
            return Ok(if compare(a, b)?.is_lt() == (name == "min") {
                a
            } else {
                b
            }
            .clone());
        }
        _ => {}
    }
    if let (Int(x), Int(y)) = (a, b)
        && name != "/"
    {
        return match name {
            "+" => x.checked_add(*y),
            "-" => x.checked_sub(*y),
            "*" => x.checked_mul(*y),
            _ => unreachable!(),
        }
        .map(Int)
        .ok_or(Kind::Overflow);
    }
    let (x, y) = (number(a)?, number(b)?);
    finite(match name {
        "+" => x + y,
        "-" => x - y,
        "*" => x * y,
        "/" if y == 0.0 => return Err(Kind::DivisionByZero),
        "/" => x / y,
        _ => unreachable!(),
    })
}
