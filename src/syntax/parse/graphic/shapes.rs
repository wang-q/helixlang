//! Lower primitive shapes after all modifiers have run.

use super::{Graphic, Key, Stmt, Text, ast, coordinates, take_key};

impl Graphic<'_> {
    pub(super) fn shape(&self, mut keys: Vec<Key>, line: u32) -> Result<Stmt, String> {
        let at = &self.fields["at"];
        let fit = matches!(self.kind, "circle" | "ellipse" | "rect")
            && take_key(&mut keys, "fit").is_some();
        Ok(match self.kind {
            "rect" => Stmt::Rect {
                pts: coordinates::points(at.clone())?,
                fit,
                keys,
                line,
            },
            "ellipse" => Stmt::Ellipse {
                pts: coordinates::points(at.clone())?,
                fit,
                keys,
                line,
            },
            "circle" => {
                let r = take_key(&mut keys, "r").map(|key| {
                    let Some(ast::Value::Num(r)) = key.value else {
                        unreachable!("validated radius")
                    };
                    r as f32
                });
                let through = take_key(&mut keys, "through").map(|key| {
                    let Some(ast::Value::Ident(name)) = key.value else {
                        unreachable!("validated name")
                    };
                    name
                });
                if r.is_some() && through.is_some() {
                    return Err("`circle` cannot use both `r` and `through`.".into());
                }
                if !fit
                    && r.is_none()
                    && through.is_none()
                    && !keys
                        .iter()
                        .any(|k| matches!(k.name.as_str(), "text" | "math"))
                {
                    return Err("`circle` requires a radius, `through`, `fit`, `text` or `math`.".into());
                }
                Stmt::Circle {
                    pts: coordinates::points(at.clone())?,
                    r,
                    through,
                    fit,
                    keys,
                    line,
                }
            }
            "point" => {
                let name = declared_name(&mut keys, "point")?;
                let dot = take_key(&mut keys, "dot").is_some();
                Stmt::Point {
                    at: coordinates::position(at)?,
                    name,
                    dot,
                    keys,
                    line,
                }
            }
            "text" | "math" => {
                if self.fields.contains_key("inset")
                    && self
                        .fields
                        .get("bg")
                        .is_none_or(|v| matches!(v, Text(c) if c.as_str()=="none"))
                {
                    return Err("`inset` requires a background. Set one with `bg()` or `bg(color)`.".into());
                }
                let at = coordinates::position(at)?;
                let body = &self.fields["text"];
                super::check_body(body)?;
                let text = ast::printed_label(body.clone(), &mut keys)?;
                if self.kind == "text" {
                    Stmt::Text {
                        at,
                        text,
                        keys,
                        line,
                    }
                } else {
                    Stmt::Math {
                        at,
                        latex: text,
                        keys,
                        line,
                    }
                }
            }
            _ => unreachable!("expected a primitive shape"),
        })
    }
}

pub(super) fn declared_name(keys: &mut Vec<Key>, kind: &str) -> Result<String, String> {
    match take_key(keys, "name").and_then(|k| k.value) {
        Some(ast::Value::Ident(name)) => Ok(name),
        _ => Err(format!("`{kind}` requires a name.")),
    }
}
