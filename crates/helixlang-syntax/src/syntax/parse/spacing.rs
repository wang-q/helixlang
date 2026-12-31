//! Resolve inherited spacing after the full statement tree is available.
use crate::ast::{Coord, Key, Op, RowPiece, Stmt, Value, Walk};

pub(super) fn resolve_spacing(statements: &mut [Stmt], spacing: Walk) {
    for statement in statements {
        resolve_stmt_coords(statement, spacing);
        match statement {
            Stmt::Group { keys, body, .. } => {
                // Only the body uses the local distance. The group's own
                // origin was resolved in the parent frame above.
                let local = match Key::find(keys, "spacing") {
                    Some(Key {
                        value: Some(Value::Walk(walk)),
                        ..
                    }) => *walk,
                    Some(_) => unreachable!("validated group distance"),
                    None => spacing,
                };
                resolve_spacing(body, local);
            }
            Stmt::Paths { body, .. } => resolve_spacing(body, spacing),
            _ => {}
        }
    }
}

fn resolve_stmt_coords(statement: &mut Stmt, spacing: Walk) {
    match statement {
        Stmt::Line { pts, .. }
        | Stmt::Curve { pts, .. }
        | Stmt::Spline { pts, .. }
        | Stmt::Rect { pts, .. }
        | Stmt::Ellipse { pts, .. }
        | Stmt::Circle { pts, .. } => {
            for point in pts {
                resolve_coord(point, spacing);
            }
        }
        Stmt::Bend { from, to, .. }
        | Stmt::Parabola { from, to, .. }
        | Stmt::Brace { from, to, .. } => {
            resolve_coord(from, spacing);
            resolve_coord(to, spacing);
            if let Stmt::Parabola {
                apex: Some(apex), ..
            } = statement
            {
                resolve_coord(apex, spacing);
            }
        }
        Stmt::Row { at, .. }
        | Stmt::Text { at, .. }
        | Stmt::Latex { at, .. }
        | Stmt::Math { at, .. }
        | Stmt::Point { at, .. }
        | Stmt::Tree { at, .. } => resolve_coord(at, spacing),
        Stmt::Chart { a, b, .. }
        | Stmt::Grid { a, b, .. }
        | Stmt::Page {
            bbox: Some([a, b]), ..
        } => {
            resolve_coord(a, spacing);
            resolve_coord(b, spacing);
        }
        Stmt::Arc {
            center: Some(center),
            ..
        } => resolve_coord(center, spacing),
        Stmt::Wedge { center, .. } => resolve_coord(center, spacing),
        Stmt::Meet { a, b, .. } => {
            resolve_coord(a, spacing);
            resolve_coord(b, spacing);
        }
        Stmt::Arc { center: None, .. }
        | Stmt::Group { .. }
        | Stmt::Boolean { .. }
        | Stmt::SvgPath { .. }
        | Stmt::Paths { .. }
        | Stmt::Layer { .. }
        | Stmt::Page { bbox: None, .. } => {}
    }
    if let Stmt::Row { pieces, .. } = statement {
        for piece in pieces {
            if let RowPiece::Text(_, keys)
            | RowPiece::Math(_, keys)
            | RowPiece::Latex(_, keys) = piece
            {
                resolve_keys(keys, spacing);
            }
        }
    }
    if let Some(keys) = stmt_keys_mut(statement) {
        resolve_keys(keys, spacing);
    }
}

/// The key list every statement with options carries, for the spacing pass.
fn stmt_keys_mut(statement: &mut Stmt) -> Option<&mut Vec<Key>> {
    match statement {
        Stmt::Line { keys, .. }
        | Stmt::Curve { keys, .. }
        | Stmt::Spline { keys, .. }
        | Stmt::Bend { keys, .. }
        | Stmt::Parabola { keys, .. }
        | Stmt::Row { keys, .. }
        | Stmt::Brace { keys, .. }
        | Stmt::Arc { keys, .. }
        | Stmt::Wedge { keys, .. }
        | Stmt::Rect { keys, .. }
        | Stmt::Ellipse { keys, .. }
        | Stmt::Chart { keys, .. }
        | Stmt::Grid { keys, .. }
        | Stmt::Circle { keys, .. }
        | Stmt::Text { keys, .. }
        | Stmt::Latex { keys, .. }
        | Stmt::Math { keys, .. }
        | Stmt::Point { keys, .. }
        | Stmt::Tree { keys, .. }
        | Stmt::Group { keys, .. }
        | Stmt::Boolean { keys, .. }
        | Stmt::SvgPath { keys, .. }
        | Stmt::Paths { keys, .. } => Some(keys),
        Stmt::Meet { .. } | Stmt::Layer { .. } | Stmt::Page { .. } => None,
    }
}

fn resolve_keys(keys: &mut [Key], spacing: Walk) {
    for key in keys {
        if let Some(value) = &mut key.value {
            resolve_value(value, spacing);
        }
    }
}

fn resolve_value(value: &mut Value, spacing: Walk) {
    match value {
        Value::Coord(coord) => resolve_coord(coord, spacing),
        Value::Corners(pair) => {
            for coord in pair.iter_mut() {
                resolve_coord(coord, spacing);
            }
        }
        Value::Args(a, b) | Value::Range(a, b) | Value::Beside(a, b) => {
            resolve_value(a, spacing);
            resolve_value(b, spacing);
        }
        Value::Keys(keys) => resolve_keys(keys, spacing),
        Value::Num(_)
        | Value::Walk(_)
        | Value::Ident(_)
        | Value::Str(_)
        | Value::Formula(_)
        | Value::Latex(_)
        | Value::List(_)
        | Value::Array(_)
        | Value::Symbol(_)
        | Value::Tips(_)
        | Value::Marks(_)
        | Value::Disabled
        | Value::Color(_) => {}
    }
}

fn resolve_coord(coord: &mut Coord, spacing: Walk) {
    match coord {
        Coord::Aside {
            dist, inherited, ..
        } => {
            if *inherited {
                *dist = spacing;
                *inherited = false;
            }
        }
        Coord::Derived { base, ops } => {
            resolve_coord(base, spacing);
            for op in ops {
                match op {
                    Op::Across(coord) | Op::Down(coord) => resolve_coord(coord, spacing),
                    Op::Along { to, .. } => resolve_coord(to, spacing),
                    Op::Foot { through, onto } => {
                        resolve_coord(through, spacing);
                        resolve_coord(onto, spacing);
                    }
                    Op::Offset(..) => {}
                }
            }
        }
        Coord::Turn { step } => resolve_coord(step, spacing),
        Coord::Shift { by, at } => {
            resolve_coord(by, spacing);
            resolve_coord(at, spacing);
        }
        Coord::Rel { step, .. } => resolve_coord(step, spacing),
        _ => {}
    }
}
