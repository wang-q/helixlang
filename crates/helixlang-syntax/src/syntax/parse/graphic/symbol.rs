//! Restricted drawing values used as a scatter series' custom mark.
//!
//! The first round accepts one anonymous array-built group containing only
//! circles with absolute numeric centers and radii, and lines with two
//! different absolute numeric endpoints. Options are limited to ordinary
//! fill, stroke and width on each primitive.

use super::{Graphic, Key, SourceIndex, Stmt, Value, kind, options};
use crate::{
    ast::{self, Coord},
    vars,
};

// Lower only the effective mark. A local option overrides its style defaults.
pub(super) fn prepare(keys: &mut [Key], index: &mut SourceIndex) -> Result<(), String> {
    for key in keys {
        let Some(ast::Value::Keys(nested)) = &mut key.value else {
            continue;
        };
        if key.name == "style" {
            prepare(nested, index)?;
        } else if key.name == "scatter"
            && let Some(mark) = selected_mark(nested)
            && let Some(ast::Value::Array(items)) = &mark.value
        {
            let group = Value::List(items.clone());
            if let Some(Value::List(children)) = vars::field(&group, "children") {
                index.count_children(children.len())?;
            }
            // Report the error at the original series validation step.
            mark.value = Some(ast::Value::Symbol(
                lower(&group, mark.line, mark.col).map(Into::into),
            ));
        }
    }
    Ok(())
}

fn selected_mark(keys: &mut [Key]) -> Option<&mut Key> {
    if let Some(i) = keys.iter().position(|k| k.name == "mark") {
        return Some(&mut keys[i]);
    }
    let style = keys.iter_mut().find(|k| k.name == "style")?;
    let Some(ast::Value::Keys(defaults)) = &mut style.value else {
        return None;
    };
    selected_mark(defaults)
}

fn point_number(value: &Value) -> Option<f64> {
    match value {
        Value::Int(n) => Some(*n as f64),
        Value::Float(n) => Some(*n),
        _ => None,
    }
}

fn absolute_point(
    value: &Value,
    item: usize,
    field: &str,
) -> Result<(f32, f32), String> {
    let invalid = || {
        format!(
            "`mark` item {item} field `{field}` requires an absolute numeric point; drawing-time coordinates such as `anchor(...)` or `\"ink\"` are not allowed"
        )
    };
    let Value::List(pair) = value else {
        return Err(invalid());
    };
    let [x, y] = pair.as_slice() else {
        return Err(invalid());
    };
    let (Some(x), Some(y)) = (point_number(x), point_number(y)) else {
        return Err(invalid());
    };
    if !x.is_finite()
        || !y.is_finite()
        || !(x as f32).is_finite()
        || !(y as f32).is_finite()
    {
        return Err(format!(
            "`mark` item {item} field `{field}` requires a finite point"
        ));
    }
    Ok((x as f32, y as f32))
}

fn finite_number(value: &Value, item: usize, field: &str) -> Result<f64, String> {
    let Some(n) = point_number(value) else {
        return Err(format!(
            "`mark` item {item} field `{field}` requires a finite number"
        ));
    };
    if !n.is_finite() || !(n as f32).is_finite() {
        return Err(format!(
            "`mark` item {item} field `{field}` requires a finite number"
        ));
    }
    Ok(n)
}

pub(super) fn lower(value: &Value, line: u32, col: u32) -> Result<Vec<Stmt>, String> {
    let group = Graphic::read(value)
        .map_err(|msg| format!("Invalid scatter mark group. {msg}"))?;
    if group.kind != "group" {
        return Err(format!(
            "A scatter mark needs an anonymous `group`; found kind `{}`",
            group.kind
        ));
    }
    for field in group.fields.keys() {
        if *field != "children" {
            return Err(format!(
                "A scatter mark group cannot use `{field}`; use a plain anonymous `group([...])` without transforms, styles, names, or clipping"
            ));
        }
    }
    let Value::List(children) = &group.fields["children"] else {
        return Err("A scatter mark `group` requires an array of children.".into());
    };
    if children.is_empty() {
        return Err(
            "A scatter mark group must contain at least one circle or line.".into(),
        );
    }
    let mut stmts = Vec::with_capacity(children.len());
    for (i, child) in children.iter().enumerate() {
        let n = i + 1;
        let item = Graphic::read(child)
            .map_err(|msg| format!("Invalid `mark` item {n}. {msg}"))?;
        let allowed: &[&str] = match item.kind {
            "circle" => &["at", "r", "fill", "stroke", "width"],
            "line" => &["points", "stroke", "width"],
            "group" => {
                return Err(format!(
                    "`mark` item {n} is a nested `group`; a custom mark accepts only `circle` and `line`"
                ));
            }
            other => {
                return Err(format!(
                    "`mark` item {n} uses `{other}`; a custom mark accepts only `circle` and `line`"
                ));
            }
        };
        if let Some(field) = item.fields.keys().find(|field| !allowed.contains(field)) {
            return Err(format!(
                "`mark` item {n} field `{field}` is not allowed in a custom mark"
            ));
        }
        match item.kind {
            "circle" => {
                if !item.fields.contains_key("r") {
                    return Err(format!(
                        "`mark` item {n} `circle` is missing field `r`"
                    ));
                }
                absolute_point(&item.fields["at"], n, "at")?;
                let r = finite_number(&item.fields["r"], n, "r")?;
                if r <= 0.0 {
                    return Err(format!(
                        "`mark` item {n} field `r` requires a positive finite number"
                    ));
                }
            }
            "line" => {
                let Value::List(points) = &item.fields["points"] else {
                    return Err(format!(
                        "`mark` item {n} field `points` requires two absolute numeric endpoints"
                    ));
                };
                let [a, b] = points.as_slice() else {
                    return Err(format!(
                        "`mark` item {n} field `points` requires two absolute numeric endpoints"
                    ));
                };
                let a = absolute_point(a, n, "points")?;
                let b = absolute_point(b, n, "points")?;
                if a == b {
                    return Err(format!(
                        "`mark` item {n} field `points` requires two different endpoints"
                    ));
                }
            }
            _ => unreachable!("validated custom mark child kind"),
        }
        let required = super::required(item.kind)?;
        let mut keys: Vec<Key> = Vec::new();
        for (&key, v) in &item.fields {
            if required.contains(&key) {
                continue;
            }
            if key == "fill" && matches!(v, Value::List(stops) if stops.len() == 2) {
                return Err(format!(
                    "`mark` item {n} field `fill`: gradients are not supported in a custom mark"
                ));
            }
            let key = if kind(v).is_some() {
                return Err(format!(
                    "`mark` item {n} field `{key}` requires a scalar value"
                ));
            } else {
                options::option(item.kind, key, v, line, col, 0)
                    .map_err(|msg| format!("`mark` item {n} field `{key}`: {msg}"))?
            };
            keys.push(key);
        }
        let stmt = match item.kind {
            "circle" => item
                .shape(keys, line)
                .map_err(|msg| format!("`mark` item {n}: {msg}"))?,
            "line" => item
                .path(keys, line)
                .map_err(|msg| format!("`mark` item {n}: {msg}"))?,
            _ => unreachable!("validated custom mark child kind"),
        };
        // Keep the coordinate types explicit: only absolute numeric points
        // reach the emitted statement.
        if let Stmt::Line { pts, .. } = &stmt {
            debug_assert!(pts.len() == 2);
            debug_assert!(pts.iter().all(|p| matches!(p, Coord::Abs(..))));
        }
        stmts.push(stmt);
    }
    Ok(stmts)
}
