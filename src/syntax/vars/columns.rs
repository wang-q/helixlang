//! Column operations and point lists.

use super::bind::defined;
use super::format::number;
use super::scan::split_top;
use super::value::check_field_name;
use super::{Record, Var, Vars, valid_name};
use crate::font::Font;

/// `名字( 参数, 参数 )` as a definition's whole right-hand side.
///
/// The three run-shaped definitions share this: a name, a bracket, and the
/// arguments as written. They are not expressions — `calc` never sees them —
/// because a run is not one number.
pub(super) fn call_head(src: &str) -> Option<(&str, Vec<&str>)> {
    let src = src.trim();
    let open = src.find('(')?;
    let call = src[..open].trim();
    if call.is_empty() || !call.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let inner = src[open + 1..].trim_end().strip_suffix(')')?;
    let args = split_top(inner).into_iter().map(str::trim).collect();
    Some((call, args))
}

/// Whether the right-hand side *begins* with one of the run-shaped calls.
///
/// Used only to report a shape that is close to right: `count( $列 ) + 1` is a
/// number the file could not write, and "是一串值" is not where the author
/// went wrong.
pub(super) fn run_called(src: &str) -> Option<&'static str> {
    ["count", "item", "sort", "points"]
        .into_iter()
        .find(|word| {
            src.trim_start()
                .strip_prefix(word)
                .is_some_and(|rest| rest.trim_start().starts_with('('))
        })
}

/// A bare `$name` as the whole argument, or `None`.
fn run_name(src: &str, scope: &Vars) -> Option<usize> {
    let name = src.trim().strip_prefix('$')?;
    if !valid_name(name) {
        return None;
    }
    match scope.get(name) {
        Some(value) => value.run_len(),
        None => None,
    }
}

/// A bare `$name` that the scope does not have.
///
/// A run-shaped call whose first argument is missing looks exactly like a call
/// written wrong; only one of the two is fixed by passing the table in.
pub(super) fn unbound<'a>(src: &'a str, scope: &Vars) -> Option<&'a str> {
    let name = src.trim().strip_prefix('$')?;
    if !valid_name(name) {
        return None;
    }
    (!scope.contains_key(name)).then_some(name)
}

/// `count( $列 )`: how many entries the column has.
///
/// The length is the column's, so a caller that hands a column over never hands
/// its length over as well — two copies of one number drift, and a drawing that
/// drifts draws past its own data.
pub(super) fn counted(one: &str, scope: &Vars) -> Option<usize> {
    run_name(one, scope)
}

/// `item( $列, n )`: one entry of a run, counting from zero.
///
/// A record of a table is the case this exists for: a run of rows can be
/// sorted by one field and then read back row by row, which is how a chain of
/// labels that pushes rightward gets its three marks in the order it meets
/// them.
///
/// `n` is a number, not only a run of digits: the row a statement wants is
/// often the one a number already names — the row under the cursor, the one
/// after it — and asking the caller to hand that row over a second time, as a
/// separate one-row run, puts the same judgement in two places.
pub(super) fn item_of(
    list: &str,
    index: &str,
    scope: &Vars,
    font: &Font,
) -> Option<Result<Var, String>> {
    let name = list.trim().strip_prefix('$')?;
    let value = scope.get(name)?;
    if value.run_len().is_none() {
        return Some(Err("`item`'s first argument must be a run".to_string()));
    }
    let nth = match defined(index.trim(), font, scope, None, (0, 0)) {
        Ok(nth) => nth,
        Err(mut found) => {
            let why = found
                .pop()
                .map(|diag| diag.msg)
                .unwrap_or_else(|| "a number".to_string());
            return Some(Err(format!(
                "`item`'s second argument must be a number: {why}"
            )));
        }
    };
    if nth < 0.0 || nth.fract() != 0.0 {
        return Some(Err(format!(
            "`item( ${name}, {} )` needs a nonnegative whole index",
            number(nth)
        )));
    }
    let index = nth as usize;
    Some(
        value
            .item(index)
            .ok_or_else(|| format!("`${name}` has no item {}", number(nth + 1.0))),
    )
}

/// `sort( $列, 字段 )`: the same run, ordered by one field of each entry.
///
/// Ascending, and **stable**: two rows whose field ties keep the order the
/// caller handed them in. A tie broken by nothing is a picture that swaps two
/// labels between one frame and the next, and the reader sees a flicker rather
/// than a rule. A run of numbers sorts by itself when the field is left out.
pub(super) fn sorted_run(
    list: &str,
    field: Option<&str>,
    scope: &Vars,
) -> Option<Result<Var, String>> {
    let name = list.trim().strip_prefix('$')?;
    let value = scope.get(name)?;
    if field.is_some() && !matches!(value, Var::Records(_)) {
        return Some(Err(
            "`sort`'s field argument is only valid for a run of records".to_string(),
        ));
    }
    Some(match value {
        Var::Records(rows) => {
            let Some(field) = field else {
                return Some(Err(
                    "`sort( $column )` must say which field to sort by: `sort( $column, field )`".to_string()
                ));
            };
            if let Err(message) = check_field_name(field) {
                return Some(Err(message));
            }
            let keys: Result<Vec<f64>, String> = rows
                .iter()
                .map(|row| match row.get(field) {
                    Some(Var::Num(n)) if n.is_finite() => Ok(*n),
                    Some(Var::Num(_)) => Err(format!(
                        "field `{field}` must be a finite number to sort by"
                    )),
                    Some(_) => {
                        Err(format!("`{field}` is not a number and cannot be sorted"))
                    }
                    None => Err(format!("one row has no `{field}` entry")),
                })
                .collect();
            let ordered = rows.clone();
            match keys {
                Ok(keys) => {
                    // 稳定的：并列的按调用方给的次序，不按 id 或内存。
                    let mut slots: Vec<usize> = (0..ordered.len()).collect();
                    slots.sort_by(|a, b| {
                        if keys[*a] == keys[*b] {
                            std::cmp::Ordering::Equal
                        } else {
                            keys[*a].total_cmp(&keys[*b])
                        }
                    });
                    Ok(Var::Records(
                        slots.into_iter().map(|i| ordered[i].clone()).collect(),
                    ))
                }
                Err(msg) => Err(msg),
            }
        }
        Var::Nums(items) => {
            if items.iter().any(|value| !value.is_finite()) {
                return Some(Err("`sort` needs a run of finite numbers".to_string()));
            }
            let mut ordered = items.clone();
            ordered.sort_by(|a, b| {
                if a == b {
                    std::cmp::Ordering::Equal
                } else {
                    a.total_cmp(b)
                }
            });
            Ok(Var::Nums(ordered))
        }
        Var::Texts(items) => {
            let mut ordered = items.clone();
            ordered.sort();
            Ok(Var::Texts(ordered))
        }
        Var::Words(items) => {
            let mut ordered = items.clone();
            ordered.sort();
            Ok(Var::Words(ordered))
        }
        _ => Err("`sort` expects a run, not a single number".to_string()),
    })
}

/// Pair two already computed columns in row order.
pub(super) fn pair_columns(x: &str, y: &str, scope: &Vars) -> Result<Var, String> {
    let column = |arg: &str| {
        let name = arg
            .strip_prefix('$')
            .filter(|name| valid_name(name))
            .ok_or_else(|| {
                "`points($xs, $ys)` expects two numeric column names".to_string()
            })?;
        match scope.get(name) {
            Some(Var::Nums(values)) => Ok(values),
            Some(_) => Err(format!("`{arg}` must be a numeric column for `points`")),
            None => Err(format!("No value was given for `$` variable `{name}`")),
        }
    };
    let xs = column(x)?;
    let ys = column(y)?;
    if xs.len() != ys.len() {
        return Err(format!(
            "`points` requires columns of equal length: {x} has {}, {y} has {}",
            xs.len(),
            ys.len()
        ));
    }
    if xs.iter().chain(ys).any(|n| !n.is_finite()) {
        return Err("`points` requires finite coordinates".into());
    }
    Ok(Var::Polyline(
        xs.iter().copied().zip(ys.iter().copied()).collect(),
    ))
}

/// `points( $表, x, y )`: two columns of a table read as one stroke.
///
/// `line` wants a run of points in one coordinate slot ([`Var::Polyline`]), and
/// a table hands over records. This is that join, in one place: each row's `x`
/// field and `y` field become one point, in the order the rows are in — after a
/// `sort`, the sorted order, because the name holds the run that `sort` gave it.
///
/// The two field names are bare words, not `$`-references: they name columns,
/// not values. Written `$x` they would read as "the number called x", which is
/// the one thing they are not.
pub(super) fn polyline_of(
    list: &str,
    x: &str,
    y: &str,
    scope: &Vars,
) -> Option<Result<Var, String>> {
    let name = list.trim().strip_prefix('$')?;
    let value = scope.get(name)?;
    Some(match value {
        Var::Records(rows) => points_of_rows(name, rows, x.trim(), y.trim()),
        Var::Points(_) => Err(format!(
            "`${name}` is already a run of points; `points` needs a table with fields"
        )),
        _ => Err(
            "`points`'s first argument must be a table: `points( $table, x, y )`"
                .to_string(),
        ),
    })
}

fn points_of_rows(name: &str, rows: &[Record], x: &str, y: &str) -> Result<Var, String> {
    check_field_name(x)?;
    check_field_name(y)?;
    let mut points = Vec::with_capacity(rows.len());
    for row in rows {
        let at = |field: &str| -> Result<f32, String> {
            match row.get(field) {
                Some(Var::Num(n)) if n.is_finite() && (*n as f32).is_finite() => {
                    Ok(*n as f32)
                }
                Some(Var::Num(_)) => Err(format!(
                    "field `{field}` of `${name}` cannot be represented as a finite coordinate"
                )),
                Some(_) => Err(format!(
                    "field `{field}` of `${name}` is a run of text and cannot be drawn as a coordinate"
                )),
                None => Err(format!(
                    "`${name}` has no `{field}` entry (available: {})",
                    row.keys()
                        .map(String::as_str)
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
            }
        };
        match (at(x), at(y)) {
            (Ok(px), Ok(py)) => points.push((px, py)),
            (Err(msg), _) | (_, Err(msg)) => return Err(msg),
        }
    }
    Ok(Var::Polyline(points))
}

/// The length of the run a `for` names outright, if that is what it names.
///
/// Only a bare `$name`: an expression is a number, and asking for "the length
/// of `$a + 1`" would be a rule nobody could state in one sentence.
pub(super) fn counted_run(src: &str, scope: &Vars) -> Option<usize> {
    let src = src.trim();
    let name = src.strip_prefix('$')?;
    if !valid_name(name) {
        return None;
    }
    scope.get(name)?.run_len()
}
