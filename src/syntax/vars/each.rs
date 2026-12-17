//! Expand each blocks while tracking copies.

use super::COPY;
use super::bind::named;
use super::format::number;
use super::scan::{find_word, head, split, split_top, unparen};
use super::value::split_field;
use super::{Out, Seg, Var, Vars, one, replace_var_with_columns, simple, valid_name};
use crate::ast::Diag;
use crate::font::Font;

/// Stop at the loop's closing brace even if another block starts in this segment.
pub(super) fn loop_depth(text: &str, mut depth: i32) -> i32 {
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        i += 1;
    }
    depth
}

/// Where a loop's body starts and ends: the brace that opens it and the brace
/// that closes it. Brackets inside strings do not count.
pub(super) fn block_bounds(text: &str) -> Option<(usize, usize)> {
    let b = text.as_bytes();
    let mut depth = 0usize;
    let mut body = None;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += 1;
                }
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'{' => {
                depth += 1;
                if body.is_none() {
                    body = Some(i);
                }
            }
            b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some((body?, i));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// `each $k in (1, 2, 3) { … }`: the body, copied once per value.
///
/// This is TeX's `\foreach` where it belongs — in the expansion pass, beside
/// `let`, which is the other thing the language does before the parser sees it.
/// A number is pasted as it was written, a string without its quotes, so the
/// body can put `$k` in a coordinate and `$t` inside a quoted run.
///
/// Each copy is one statement per line, which is what keeps the line table
/// honest: a copy reports the line of the body it came from.
#[allow(clippy::too_many_arguments)]
pub(super) fn each(
    text: &str,
    at: &Seg,
    scope: &mut Vars,
    font: &Font,
    keep_lets: bool,
    out: &mut Out,
    diags: &mut Vec<Diag>,
) {
    let header_at = head(text);
    let Some((body_at, close_at)) = block_bounds(text) else {
        diags.push(one(
            at,
            header_at,
            "`each` needs a `{ … }` block around the statements to repeat".to_string(),
        ));
        return;
    };
    let original_header = &text[header_at..body_at];
    let header = without_comments(original_header);
    let Some(rest) = header.strip_prefix("each") else {
        diags.push(one(
            at,
            header_at,
            "`each` is written `each $k in (1, 2, 3) { … }`".to_string(),
        ));
        return;
    };
    let rest = rest.trim_start();
    let Some(in_at) = find_word(rest, "in") else {
        diags.push(one(
            at,
            header_at,
            "`each` needs `in`: `each $k in (1, 2) { … }`".to_string(),
        ));
        return;
    };
    let mut vars: Vec<String> = Vec::new();
    for name in rest[..in_at].split(',').map(str::trim) {
        let Some(name) = name.strip_prefix('$') else {
            diags.push(one(
                at,
                header_at,
                format!("`each` variables are written `$name`, but here it is `{name}`"),
            ));
            return;
        };
        if !valid_name(name) {
            diags.push(one(at, header_at, format!("`${name}` is not a valid name")));
            return;
        }
        vars.push(name.to_string());
    }
    if vars.is_empty() {
        diags.push(one(
            at,
            header_at,
            "`each` needs at least one variable".to_string(),
        ));
        return;
    }
    let groups: Vec<&str> = split_top(unparen(rest[in_at + 2..].trim()))
        .into_iter()
        .filter(|group| !group.trim().is_empty())
        .collect();
    if groups.is_empty() {
        diags.push(one(
            at,
            header_at,
            "`each` needs a list of values: `each $k in (1, 2, 3)`".to_string(),
        ));
        return;
    }
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut searched_to = 0;
    let mut header_cursor = 0;
    let mut original_chars = original_header.char_indices().peekable();
    for group in &groups {
        let group_start = header[searched_to..]
            .find(group)
            .map(|at| searched_to + at)
            .unwrap_or(header.len());
        let value_start = group_start + group.len() - group.trim_start().len();
        searched_to = group_start + group.len();
        let advance = header[header_cursor..value_start].chars().count();
        for _ in 0..advance {
            original_chars.next();
        }
        header_cursor = value_start;
        let source_at = original_chars
            .peek()
            .map_or(text.len(), |(at, _)| header_at + at);
        let inside = group.trim();
        let inside = inside
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or(inside);
        let mut row = Vec::new();
        for cell in split_top(inside) {
            match each_value(cell, scope) {
                Ok(value) => row.push(value),
                Err(msg) => {
                    diags.push(one(at, source_at, msg));
                    return;
                }
            }
        }
        if row.len() != vars.len() {
            let hint = if vars.len() > 1 && row.len() == 1 {
                format!(
                    "; with {} variables write pairs: (1, 2), (3, 4)",
                    vars.len()
                )
            } else {
                String::new()
            };
            diags.push(one(
                at,
                source_at,
                format!(
                    "This group has {} values, but {} variables were listed{hint}",
                    row.len(),
                    vars.len()
                ),
            ));
            return;
        }
        rows.push(row);
    }
    let body = &text[body_at + 1..close_at];
    // A segment may open with the blank lines that followed the statement
    // before it, so `at.line` is where the segment starts, not where `each`
    // does — the blanks between are counted back in.
    let first = at.line + text[..head(text)].matches('\n').count() as u32;
    let lead = body.len() - body.trim_start().len();
    let base = first
        + text[head(text)..body_at].matches('\n').count() as u32
        + body[..lead].matches('\n').count() as u32;
    let mut source_cols = Vec::with_capacity(text.chars().count());
    let mut source_line = at.line;
    let mut source_col = at.col;
    for ch in text.chars() {
        source_cols.push((source_line, source_col));
        if ch == '\n' {
            source_line += 1;
            source_col = 1;
        } else {
            source_col += 1;
        }
    }
    let body_char_at = text[..body_at + 1].chars().count();
    let body_cols = &source_cols[body_char_at..body_char_at + body.chars().count()];
    for (copy_index, row) in rows.iter().enumerate() {
        let needs_column_map = vars.iter().zip(row).any(|(name, value)| {
            value.contains('\n') || value.chars().count() != name.chars().count() + 1
        });
        let mut local_scope = scope.clone();
        let mut local_lets = Vars::new();
        let mut copy = body.to_string();
        let mut copy_cols = body_cols.to_vec();
        for (name, value) in vars.iter().zip(row.iter()) {
            (copy, copy_cols) = replace_var_with_columns(&copy, &copy_cols, name, value);
        }
        let mut char_at = 0;
        for seg in split(&copy) {
            // One statement per line: a copy that spanned two lines would put
            // the next copy's line numbers out by however many it spanned. The
            // trailing newline of the body arrives as a segment of its own, and
            // that one is not a statement.
            let source_cols = &copy_cols[char_at..char_at + seg.text.chars().count()];
            char_at += seg.text.chars().count();
            let replaced = seg.text.replace('\n', " ");
            let text = replaced.trim_start().to_string();
            let removed = replaced.chars().count() - text.chars().count();
            let columns = source_cols[removed..].to_vec();
            if text.trim().is_empty() {
                continue;
            }
            let seg = Seg {
                line: columns.first().map_or(base + seg.line - 1, |pos| pos.0),
                col: columns.first().map_or(seg.col, |pos| pos.1),
                text,
                columns: needs_column_map.then_some(columns),
                each_copy: Some(copy_index + 1),
                own_line: true,
            };
            simple(
                &seg,
                &mut local_scope,
                font,
                keep_lets,
                &mut local_lets,
                out,
                diags,
            );
        }
    }
}

/// Removes line comments from an `each` header while leaving quoted values
/// and line breaks intact for list splitting and source-line accounting.
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut quoted = false;
    let mut comment = false;
    while let Some(ch) = chars.next() {
        if comment {
            if ch == '\n' {
                out.push(ch);
                comment = false;
            } else {
                out.push(' ');
            }
        } else if quoted {
            out.push(ch);
            if ch == '"' {
                quoted = false;
            }
        } else if ch == '"' {
            out.push(ch);
            quoted = true;
        } else if ch == '/' && chars.peek() == Some(&'/') {
            chars.next();
            out.push_str("  ");
            comment = true;
        } else {
            out.push(ch);
        }
    }
    out
}

/// One value of a loop list: a number as written, a string without its quotes,
/// or a scalar variable the file already defined.
fn each_value(text: &str, scope: &Vars) -> Result<String, String> {
    let text = text.trim();
    let Some(name) = text.strip_prefix('$') else {
        return Ok(
            if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
                text[1..text.len() - 1].to_string()
            } else {
                text.to_string()
            },
        );
    };
    if split_field(name).0 == COPY {
        if split_field(name).1.is_some() {
            return Err("`$i` is the copy number, not a record".to_string());
        }
        return Ok("1".to_string());
    }
    match named(scope, None, name)? {
        Var::Num(n) => Ok(number(n)),
        Var::Text(line) | Var::Word(line) => Ok(line),
        _ => Err(format!(
            "`${name}` is not a single value; an `each` list item must be a number or a text line"
        )),
    }
}
