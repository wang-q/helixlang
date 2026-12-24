//! Text constructors and modifiers produce ordinary HelixExpr records.
//! Only `draw` lowers a record to a statement in the current drawing frame.

use super::{coordinates, eval};
use crate::{
    ast::{self, ANCHORS_TEXT, Key, Stmt},
    expr::Value::{self, List, Text},
    vars,
};
use std::collections::BTreeMap;

pub(super) fn check_body(value: &Value) -> Result<(), String> {
    match value {
        Text(_) | Value::Int(_) => Ok(()),
        Value::Float(n) if n.is_finite() => Ok(()),
        _ => Err(format!(
            "Expected text or a finite number, got {}",
            value.type_name()
        )),
    }
}

pub(super) fn is_label(value: &Value) -> bool {
    matches!(vars::field(value, "kind"), Some(Text(kind)) if kind.as_str() == "text")
}

fn entry(name: &str, value: Value) -> Value {
    List([Text(name.into()), value].into())
}

pub(super) fn make(at: &Value, body: &Value) -> Result<Value, String> {
    coordinates::position(at)?;
    check_body(body)?;
    // Match the key order of modified labels and host records. HelixExpr
    // compares association lists in order, including the field names.
    Ok(List(
        [
            entry("at", at.clone()),
            entry("kind", Text("text".into())),
            entry("text", body.clone()),
        ]
        .into(),
    ))
}

// Validate the whole record, including values supplied by the caller.
// Keep the original fields so an update can share all untouched values.
fn fields(label: &Value) -> Result<BTreeMap<&str, &Value>, String> {
    let invalid = "Expected a text drawing value from `text(position,body)`";
    let List(items) = label else {
        return Err(invalid.into());
    };
    let mut fields = BTreeMap::new();
    for item in items {
        let List(pair) = item else {
            return Err(invalid.into());
        };
        let [Text(key), value] = pair.as_slice() else {
            return Err(invalid.into());
        };
        let key = key.as_str();
        if fields.insert(key, value).is_some() {
            return Err(format!("Duplicate field `{key}` in text drawing value"));
        }
        match key {
            "kind" if matches!(value, Text(k) if k.as_str() == "text") => {}
            "kind" => return Err(invalid.into()),
            "at" => {
                coordinates::position(value)?;
            }
            "text" => check_body(value)?,
            _ => {
                option(key, value)?;
            }
        }
    }
    for key in ["kind", "at", "text"] {
        if !fields.contains_key(key) {
            return Err(format!("{invalid}. Missing field `{key}`"));
        }
    }
    Ok(fields)
}

fn option(key: &str, value: &Value) -> Result<ast::Value, String> {
    match key {
        "bg" | "color" if matches!(value, Text(c) if c.as_str() == "none") => {
            if key == "color" {
                return Err(
                    "Text needs a color. Only its background can be `none`.".into()
                );
            }
            Ok(ast::Value::Ident("none".into()))
        }
        "bg" | "color" => eval::ink(value).map(ast::Value::Color),
        "size" | "inset" | "rotate" => {
            let n = eval::number(value)?;
            if key == "size" && n < 0. {
                return Err("Text size cannot be negative".into());
            }
            Ok(ast::Value::Num(n))
        }
        "anchor" => match value {
            Text(name) if ANCHORS_TEXT.contains(&name.as_str()) => {
                Ok(ast::Value::Ident(name.to_string()))
            }
            _ => Err(format!(
                "Expected a text anchor from {}",
                ANCHORS_TEXT.join(" ")
            )),
        },
        _ => Err(format!("Unknown text drawing field `{key}`")),
    }
}

pub(super) fn set(label: &Value, key: &str, value: &Value) -> Result<Value, String> {
    let mut fields = fields(label)?;
    let shifted;
    if key == "offset" {
        shifted = coordinates::call("offset", &[fields["at"].clone(), value.clone()])?;
        fields.insert("at", &shifted);
    } else {
        option(key, value)?;
        fields.insert(key, value);
    }
    Ok(List(
        fields
            .into_iter()
            .map(|(k, v)| entry(k, v.clone()))
            .collect(),
    ))
}

pub(super) fn draw(label: &Value, line: u32, col: u32) -> Result<Stmt, String> {
    let mut fields = fields(label)?;
    if fields.contains_key("inset")
        && fields
            .get("bg")
            .is_none_or(|v| matches!(v, Text(c) if c.as_str() == "none"))
    {
        return Err(
            "`inset` requires a background. Set one with `bg()` or `bg(color)`.".into(),
        );
    }
    fields.remove("kind");
    let at = coordinates::position(fields.remove("at").expect("validated position"))?;
    let body = fields.remove("text").expect("validated text");
    let mut keys = Vec::new();
    for (name, v) in fields {
        keys.push(Key {
            name: name.into(),
            value: Some(option(name, v)?),
            line,
            col,
        });
    }
    let text = ast::printed_label(body.clone(), &mut keys)?;
    Ok(Stmt::Text {
        at,
        text,
        keys,
        line,
    })
}
