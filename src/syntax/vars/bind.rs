//! Evaluate let bindings and column expressions.

use super::COPY;
use super::columns::{
    call_head, counted, counted_run, item_of, pair_columns, polyline_of, run_called,
    sorted_run, unbound,
};
use super::scan::head;
use super::value::{field_of, split_field};
use super::{Seg, Var, Vars, interpolate, one, place, valid_name};
use crate::ast::Diag;
use crate::font::Font;

/// Binds one definition: `let name = 算式;` or `let name = 算式 for 个数;`.
///
/// The second form is a run — one number per copy the file will make — and it
/// is the only repetition the language has, which is why `$i` is the number
/// that needs no binding.
///
/// Hands back what it bound, so the caller can keep the page's own table
/// ([`substitute_lets`]).
pub(super) fn bind(
    seg: &Seg,
    scope: &mut Vars,
    font: &Font,
) -> Result<(String, Var), Vec<Diag>> {
    let text = &seg.text;
    let after_let = head(text) + "let".len();
    let trimmed = text[after_let..].trim_start();
    let body_at = after_let + (text[after_let..].len() - trimmed.len());
    let body = trimmed.trim_end();
    let body = body.strip_suffix(';').map(str::trim_end).unwrap_or(body);
    let fail = |at: usize, msg: String| Err(vec![one(seg, at, msg)]);

    let Some(equal) = body.find('=') else {
        return fail(
            body_at,
            "`let` is written `let name = expression;`".to_string(),
        );
    };
    let name = body[..equal].trim();
    let rhs = body[equal + 1..].trim();
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return fail(body_at, format!("`{name}` is not a name"));
    }
    if name.starts_with(|c: char| !(c.is_alphabetic() || c == '_')) {
        return fail(
            body_at,
            format!("`{name}` starts with a digit and cannot be a name"),
        );
    }
    if name == COPY {
        return fail(
            body_at,
            "`i` is reserved: the copy number of a statement is already `$i`; no binding is needed".to_string(),
        );
    }
    if scope.contains_key(name) {
        return fail(
            body_at,
            format!("`{name}` was already defined earlier; choose another name"),
        );
    }
    if rhs.is_empty() {
        return fail(body_at, format!("`let {name} =` is missing an expression"));
    }

    // The right-hand side is an expression; ` for n` after it asks for a run.
    let rhs_at = body_at + body.find(rhs).unwrap_or(0);
    let expr_at = rhs_at + (rhs.len() - rhs.trim_start().len());
    let (expr, repeat) = match find_for(rhs) {
        Some(at) => {
            let tail = &rhs[at + 3..];
            let count = tail.trim();
            let count_at = rhs_at + at + 3 + (tail.len() - tail.trim_start().len());
            (rhs[..at].trim_end(), Some((count, count_at)))
        }
        None => (rhs, None),
    };

    // A definition may also be about a run as a whole — its length, one entry
    // of it, the same run in another order, or two of its columns read as one
    // stroke. Those four never go through the expression: an expression is one
    // number, and a run is not. The shapes are fixed (`count( $列 )`,
    // `item( $列, n )`, `sort( $列, 字段 )`, `points( $表, x, y )`) because a
    // definition is read by a person, not only by the compiler.
    if let Some((call, args)) = call_head(expr) {
        let run = match (call, args.as_slice()) {
            ("count", [one]) => counted(one, scope).map(|len| Ok(Var::Num(len as f64))),
            ("item", [list, index]) => item_of(list, index, scope, font),
            ("sort", [list]) => sorted_run(list, None, scope),
            ("sort", [list, field]) => sorted_run(list, Some(field), scope),
            ("points", [x, y]) => Some(pair_columns(x, y, scope)),
            ("points", [list, x, y]) => polyline_of(list, x, y, scope),
            _ => None,
        };
        if let Some(run) = run {
            if repeat.is_some() {
                return fail(
                    expr_at,
                    format!("`{call}( … )` is already a run; do not add ` for`"),
                );
            }
            let value = match run {
                Ok(value) => value,
                Err(msg) => return fail(expr_at, msg),
            };
            scope.insert(name.to_string(), value.clone());
            return Ok((name.to_string(), value));
        }
        if matches!(call, "count" | "item" | "sort" | "points") {
            // A name that was never bound is not a misspelt shape. The two read
            // the same from here — the call got no value — but they send the
            // author to two different places: the table they forgot to pass, or
            // the argument they wrote wrong.
            if let Some(missing) = args.first().and_then(|first| unbound(first, scope)) {
                return fail(
                    expr_at,
                    format!(
                        "No value was given for `$` variable `{missing}`; `{call}` has nothing to read"
                    ),
                );
            }
            return fail(
                expr_at,
                format!(
                    "`{call}` is written wrongly: `count( $column )` / `item( $column, 0 )` / `sort( $column, field )` / `points( $table, x, y )` / `points( $xs, $ys )`"
                ),
            );
        }
    }
    // `count( $列 ) + 1` 不走上面那条：括号不在末尾，读不成一次调用。说清楚
    // 它为什么不行，比让作者在"一串值"里猜要好。
    if let Some(call) = run_called(expr) {
        return fail(
            expr_at,
            format!(
                "`{call}` must occupy the whole right-hand side: `{call}( $column{} )`; to do arithmetic, bind a number first",
                match call {
                    "item" => ", 0",
                    "sort" => ", field",
                    "points" => ", x, y",
                    _ => "",
                }
            ),
        );
    }

    let value = match repeat {
        None => Var::Num(f64::from(defined(
            expr,
            font,
            scope,
            None,
            place(seg, expr_at),
        )?)),
        Some((count_src, count_at)) => {
            // The count is a number, or a run — and then it is "one copy per
            // datum", which is the same sentence the statement form says. A
            // file that already has the column should not have to be handed its
            // length as a second name.
            let count = match counted_run(count_src, scope) {
                Some(len) => len as f32,
                None => {
                    defined(count_src, font, scope, None, place(seg, count_at))?.round()
                }
            };
            if !(0.0..=4096.0).contains(&count) {
                return fail(
                    count_at,
                    format!("`for {count}` is not a valid number of copies"),
                );
            }
            let mut run = Vec::with_capacity(count as usize);
            for index in 0..count as usize {
                run.push(defined(
                    expr,
                    font,
                    scope,
                    Some(index),
                    place(seg, expr_at),
                )?);
            }
            Var::Nums(run)
        }
    };
    scope.insert(name.to_string(), value.clone());
    Ok((name.to_string(), value))
}

/// Where `for` starts in a definition's right-hand side, at bracket depth zero.
fn find_for(rhs: &str) -> Option<usize> {
    let bytes = rhs.as_bytes();
    let mut depth = 0i32;
    for (i, byte) in bytes.iter().enumerate() {
        match byte {
            b'(' => depth += 1,
            b')' => depth -= 1,
            b' ' | b'\t' | b'\n' if depth == 0 => {
                let rest = &rhs[i + 1..];
                if let Some(tail) = rest.strip_prefix("for")
                    && tail.starts_with(|c: char| c.is_whitespace())
                {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// A number a definition needs: names resolve to one number each, and `$i` is
/// the copy being built, if there is one.
pub(super) fn defined(
    src: &str,
    font: &Font,
    scope: &Vars,
    index: Option<usize>,
    at: (u32, u32),
) -> Result<f32, Vec<Diag>> {
    let mut lookup =
        |name: &str, _pos: usize| -> Result<f32, String> {
            // A field of a row is a number like any other: `$items:value`.
            if split_field(name).0 == COPY {
                if split_field(name).1.is_some() {
                    return Err("`$i` is the copy number, not a record".to_string());
                }
                return Ok(index.map_or(1.0, |i| (i + 1) as f32));
            }
            match named(scope, index, name)? {
                Var::Num(n) => Ok(n as f32),
                _ => Err("is a run; an expression can only use one number at a time"
                    .to_string()),
            }
        };
    let mut words = |name: &str, _pos: usize| -> Result<String, String> {
        match named(scope, index, name)? {
            Var::Text(line) => interpolate(&line, scope),
            Var::Word(line) => Ok(line),
            _ => Err(format!("`{name}` is not a text line")),
        }
    };
    eval_expression(src, font, &mut lookup, &mut words).map_err(|fail| {
        vec![Diag {
            line: at.0,
            col: at.1 + fail.at as u32,
            msg: fail.msg,
        }]
    })
}

/// A number a statement needs: a run is the copy's element, a scalar is itself.
pub(super) fn computed(
    src: &str,
    font: &Font,
    vars: &Vars,
    row: Option<usize>,
    at: (u32, u32),
) -> Result<f32, Vec<Diag>> {
    let mut lookup =
        |name: &str, _pos: usize| -> Result<f32, String> {
            if split_field(name).0 == COPY {
                if split_field(name).1.is_some() {
                    return Err("`$i` is the copy number, not a record".to_string());
                }
                return Ok(row.map(|i| i as f32 + 1.0).unwrap_or(1.0));
            }
            match named(vars, row, name)? {
                Var::Num(n) => Ok(n as f32),
                _ => Err("is a run; an expression can only use one number at a time"
                    .to_string()),
            }
        };
    let mut words = |name: &str, _pos: usize| -> Result<String, String> {
        match named(vars, row, name)? {
            Var::Text(line) => interpolate(&line, vars),
            Var::Word(line) => Ok(line),
            _ => Err(format!("`{name}` is not a text line")),
        }
    };
    eval_expression(src, font, &mut lookup, &mut words).map_err(|fail| {
        vec![Diag {
            line: at.0,
            col: at.1 + fail.at as u32,
            msg: fail.msg,
        }]
    })
}

fn eval_expression(
    src: &str,
    font: &Font,
    lookup: &mut dyn FnMut(&str, usize) -> Result<f32, String>,
    words: &mut dyn FnMut(&str, usize) -> Result<String, String>,
) -> Result<f32, crate::calc::Fail> {
    crate::calc_syntax::parse(src).map_err(|diagnostics| {
        let diagnostic = diagnostics.into_iter().next().unwrap_or_else(|| {
            crate::calc_syntax::Diagnostic {
                at: 0,
                message: "Invalid arithmetic expression.".to_owned(),
            }
        });
        crate::calc::Fail {
            at: diagnostic.at,
            msg: diagnostic.message,
        }
    })?;
    crate::calc::eval(src, font, lookup, words)
}

/// The value one `$名字` names, already picked out of the copy being built and
/// with its `:field` applied: both closures above start from here.
pub(super) fn named(
    scope: &Vars,
    row: Option<usize>,
    name: &str,
) -> Result<Var, String> {
    // `$items:value` names a field, not a bag entry; `items` is the entry.
    let (base, field) = split_field(name);
    if !valid_name(base) {
        return Err(format!("`${base}` is not a variable name"));
    }
    let Some(value) = scope.get(base) else {
        return Err(format!("No value was given for `$` variable `{base}`"));
    };
    let picked = match row {
        Some(i) => value
            .item(i)
            .ok_or_else(|| format!("Variable `{base}` has no item {}", i + 1))?,
        None => value.clone(),
    };
    field_of(picked, field)
}
