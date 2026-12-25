//! A mark record keeps its evaluated fields until a path supplies the arc length.

use super::{
    CallError, Graphic, Key, List, SourceIndex, Text, Value, ast, coordinates, eval,
    kind, pair, string,
};
use crate::mark::{self, Anchor, Position, Shorten, Spec};
use crate::syntax::parse::diagnostic::MAX_ITEMS;

pub(super) const FIELDS: &[&str] = &[
    "at",
    "distance",
    "anchor",
    "length",
    "width",
    "inset",
    "line_width",
    "scale",
    "reversed",
    "flip",
    "slant",
    "fill",
    "stroke",
    "shorten",
];

fn error(key: &str, msg: impl std::fmt::Display) -> CallError {
    CallError {
        key: Some(key.into()),
        msg: format!("Invalid `mark` argument `{key}`. {msg}"),
    }
}

const POSITION: &str = "Specify exactly one of `at` and `distance`.";

pub(super) fn call<'a>(
    mut mark: Graphic<'a>,
    named: &'a [Value],
) -> Result<Value, CallError> {
    // A new position replaces either representation on the original mark.
    let mut positioned = false;
    for item in named {
        let (key, value) = pair(item)?;
        if matches!(key, "at" | "distance") {
            if positioned {
                return Err(error(key, POSITION));
            }
            positioned = true;
            mark.fields.remove("at");
            mark.fields.remove("distance");
        }
        mark.fields.insert(key, value.clone());
    }
    specification(&mark)?;
    Ok(mark.value())
}

const EXPECTED: &str = "A path's `mark` requires a value such as `mark('circle', at=0.5)` or an array of marks.";

pub(super) fn marks(owner: &str, value: &Value) -> Result<ast::Value, String> {
    // Chart series select a shape by name. Data supplies the positions.
    if owner == "options" {
        if let Text(name) = value {
            mark::parse_kind(name)?;
            return Ok(ast::Value::Str(name.to_string()));
        }
        if kind(value) == Some("group") {
            Graphic::read(value)
                .map_err(|msg| format!("Invalid scatter mark group. {msg}"))?;
            let List(items) = value else {
                unreachable!("group records are arrays")
            };
            return Ok(ast::Value::Array(items.clone()));
        }
        if let Some(other) = kind(value) {
            if other != "mark" {
                return Err(format!(
                    "A scatter mark `mark` option needs an anonymous `group([...])` value; got a `{other}` drawing value. Wrap one shape in `group([...])`."
                ));
            }
        } else if let List(items) = value {
            if !items.is_empty() && items.iter().any(|item| kind(item) != Some("mark")) {
                return Err(
                    "A scatter mark needs one anonymous `group([...])` value; wrap bare drawing values in `group([...])`."
                        .into(),
                );
            }
        } else {
            return Err(format!(
                "A scatter mark needs an anonymous `group([...])` value; got {}.",
                value.type_name()
            ));
        }
    } else if kind(value) == Some("group") {
        return Err(
            "A `group` drawing value is not a path mark; use it only as a scatter series `mark` option."
                .into(),
        );
    }
    let List(items) = value else {
        return Err(EXPECTED.into());
    };
    if kind(value) == Some("mark") {
        let spec = specification(&Graphic::read(value)?).map_err(|e| e.msg)?;
        return Ok(ast::Value::Marks([spec].into()));
    }
    if items.len() > MAX_ITEMS {
        return Err(format!("A `mark` array accepts at most {MAX_ITEMS} items."));
    }
    let read = |v: &Value| -> Result<Spec, String> {
        if kind(v) != Some("mark") {
            return Err(EXPECTED.into());
        }
        specification(&Graphic::read(v)?).map_err(|e| e.msg)
    };
    let mut specs = Vec::with_capacity(items.len());
    for (i, v) in items.iter().enumerate() {
        specs.push(read(v).map_err(|msg| format!("{msg} in `mark` item {}", i + 1))?);
    }
    Ok(ast::Value::Marks(specs.into()))
}

// Count the selected field once per path, including each arm of `edges`.
pub(super) fn count(keys: &[Key], index: &mut SourceIndex) -> Result<(), String> {
    if let Some(ast::Value::Marks(specs)) =
        Key::find(keys, "mark").and_then(|k| k.value.as_ref())
    {
        index.count_children(specs.len())?;
    }
    Ok(())
}

// Host-supplied records and calls must pass the same validation.
pub(super) fn specification(mark: &Graphic) -> Result<Spec, CallError> {
    let fields = &mark.fields;
    let name = string(&fields["shape"]).map_err(|msg| error("shape", msg))?;
    let position = match (fields.get("at"), fields.get("distance")) {
        (Some(v), None) => {
            let t = eval::number(v).map_err(|msg| error("at", msg))?;
            if !(0.0..=1.0).contains(&t) {
                return Err(error(
                    "at",
                    "The arc length fraction must be between 0 and 1.",
                ));
            }
            Position::Fraction(coordinates::narrow(t).map_err(|msg| error("at", msg))?)
        }
        (None, Some(v)) => Position::Length(dimension("distance", v)?),
        (Some(_), Some(_)) => return Err(error("distance", POSITION)),
        (None, None) => {
            return Err(format!("Missing `mark` position. {POSITION}").into());
        }
    };
    let mut spec = mark::shape(name, position).map_err(|msg| error("shape", msg))?;
    for (&key, value) in fields {
        let word = || string(value).map_err(|msg| error(key, msg));
        let flag = || match value {
            Value::Bool(b) => Ok(*b),
            _ => Err(error(key, "Expected a boolean")),
        };
        let color = || match value {
            Text(s) if s.as_str() == "none" => Ok(None),
            v => eval::ink(v).map(Some).map_err(|why| error(key, why)),
        };
        match key {
            "shape" | "at" | "distance" => {}
            "anchor" => {
                spec.anchor = match word()? {
                    "tip" => Anchor::Tip,
                    "base" => Anchor::Base,
                    "center" => Anchor::Center,
                    _ => return Err(error(key, "Expected 'tip', 'base' or 'center'")),
                };
            }
            "length" => spec.length = Some(dimension(key, value)?),
            "width" => spec.width = Some(dimension(key, value)?),
            "inset" => spec.inset = Some(dimension(key, value)?),
            "line_width" => spec.line_width = Some(dimension(key, value)?),
            "scale" => {
                spec.scale = number(key, value)?;
                if spec.scale <= 0. {
                    return Err(error(key, "The scale must be positive"));
                }
            }
            "reversed" => spec.reversed = flag()?,
            "flip" => spec.flip = flag()?,
            "slant" => spec.slant = number(key, value)?,
            "fill" => spec.fill = Some(color()?),
            "stroke" => spec.stroke = Some(color()?),
            "shorten" => {
                spec.shorten = match word()? {
                    "none" => None,
                    "start" => Some(Shorten::Start),
                    "end" => Some(Shorten::End),
                    _ => return Err(error(key, "Expected 'start', 'end' or 'none'")),
                };
            }
            _ => return Err(error(key, "Unknown mark field")),
        }
    }
    Ok(spec)
}

fn number(key: &str, value: &Value) -> Result<f32, CallError> {
    eval::number(value)
        .and_then(coordinates::narrow)
        .map_err(|why| error(key, why))
}

fn dimension(key: &str, value: &Value) -> Result<f32, CallError> {
    let n = number(key, value)?;
    if n < 0. {
        return Err(error(key, "A dimension cannot be negative"));
    }
    Ok(n)
}
