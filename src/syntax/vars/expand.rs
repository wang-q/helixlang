//! Expand statement copies, colors and substitutions.

use super::COPY;
use super::bind::computed;
use super::format::number;
use super::scan::{call_at, head, scan};
use super::value::{field_of, named_row, names};
use super::{Seg, SourcePos, Var, Vars, source_columns, valid_name};
use crate::ast::{Diag, nearest, parse_hex};
use crate::font::Font;
use crate::ir::Rgba;
use crate::palette;
/// Expands one statement: once when it only mentions scalars, once per element
/// when it mentions a run.
pub(super) fn expand(
    seg: &Seg,
    vars: &Vars,
    font: &Font,
) -> Result<(String, Option<Vec<SourcePos>>), Vec<Diag>> {
    let refs = scan(&seg.text, seg.line, seg.col);
    if refs.is_empty() {
        // No name to bind, but the text may still need this pass: a `$` with no
        // name after it (the reporting side has to see it), or a `pick` whose
        // condition names nothing. Both are cheap to look for, and a statement
        // that has neither comes back as it went in.
        return render_mapped(
            &seg.text,
            (seg.line, seg.col),
            vars,
            None,
            font,
            seg.columns.as_deref(),
        );
    }

    let mut diags = Vec::new();
    let mut count: Option<usize> = None;
    for (line, col, name, indexed) in &refs {
        if !valid_name(name) {
            diags.push(Diag {
                line: *line,
                col: *col,
                msg: format!("`${name}` is not a variable name"),
            });
            continue;
        }
        // `$i` is the copy, so it exists in every copy and never sets the count.
        if name == COPY {
            continue;
        }
        // `$lines[$key]` names one row already: the table it comes from has as
        // many rows as there are keys, and repeating the statement once per
        // row would draw the same sentence five times.
        if *indexed {
            continue;
        }
        match vars.get(name.as_str()) {
            None => {
                let hint = nearest(name, &names(vars))
                    .map(|n| format!(", did you mean `${n}`?"))
                    .unwrap_or_default();
                diags.push(Diag {
                    line: *line,
                    col: *col,
                    msg: format!("No value was given for `$` variable `{name}`{hint}"),
                });
            }
            Some(value) => {
                let len = value.run_len();
                match (len, count) {
                    (None, _) => {}
                    (Some(n), None) => count = Some(n),
                    (Some(n), Some(seen)) if n != seen => diags.push(Diag {
                        line: *line,
                        col: *col,
                        msg: format!(
                            "`${name}` has {n} items, but the previous run has {seen}; runs in one statement must have the same length"
                        ),
                    }),
                    (Some(_), Some(_)) => {}
                }
            }
        }
    }

    if !diags.is_empty() {
        return Err(diags);
    }

    match count {
        // Every name is a scalar: one copy, spelled as the author wrote it.
        None => render_mapped(
            &seg.text,
            (seg.line, seg.col),
            vars,
            None,
            font,
            seg.columns.as_deref(),
        ),
        Some(n) => {
            let source_cols =
                source_columns(&seg.text, seg.line, seg.col, seg.columns.as_deref());
            let head_len = head(&seg.text);
            let head_chars = seg.text[..head_len].chars().count();
            let (head, original_body) = seg.text.split_at(head_len);
            // A body with newlines would put the copies on different lines and
            // break the line a diagnostic points at. One statement, one line.
            let mut body_chars = original_body
                .chars()
                .map(|ch| if ch == '\n' { ' ' } else { ch })
                .collect::<Vec<_>>();
            while body_chars.last().is_some_and(|ch| ch.is_whitespace()) {
                body_chars.pop();
            }
            let body = body_chars.iter().collect::<String>();
            let body_columns = &source_cols[head_chars..head_chars + body_chars.len()];
            let terminated = body.ends_with(';');
            let mut out = String::from(head);
            let mut out_columns = source_cols[..head_chars].to_vec();
            let separator_origin = body_columns
                .last()
                .copied()
                .or_else(|| source_cols.last().copied())
                .unwrap_or((seg.line, seg.col));
            let mut diags = Vec::new();
            for i in 0..n {
                if i > 0 {
                    // Statements that were terminated keep their terminator; the
                    // last one in a file may have none, and then the copies need
                    // one between them to stay separate statements.
                    let separator = if terminated { ' ' } else { ';' };
                    out.push(separator);
                    out_columns.push(separator_origin);
                }
                match render_mapped(
                    &body,
                    (seg.line, seg.col),
                    vars,
                    Some(i),
                    font,
                    Some(body_columns),
                ) {
                    Ok((text, columns)) => {
                        out.push_str(&text);
                        out_columns.extend(
                            columns.expect("run expansion tracks source columns"),
                        );
                    }
                    Err(mut found) => diags.append(&mut found),
                }
            }
            if diags.is_empty() {
                Ok((out, Some(out_columns)))
            } else {
                Err(diags)
            }
        }
    }
}

/// 一条 `pick` 取出的那个名字，已经渲染过（两臂里也能有 `$`）。
///
/// 条件走的是 `$( … )` 同一条求值路，所以比较与函数在里面都能写；真假的判据
/// 只有一个：非零就是真。
#[allow(clippy::too_many_arguments)]
pub(super) fn choose(
    chars: &[char],
    arms: &[(usize, usize)],
    line: u32,
    col: u32,
    vars: &Vars,
    row: Option<usize>,
    font: &Font,
) -> Result<String, Vec<Diag>> {
    if arms.len() != 3 {
        return Err(vec![Diag {
            line,
            col,
            msg: format!(
                "`pick` takes three things: a condition, a name when true, and a name when false (got {})",
                arms.len()
            ),
        }]);
    }
    let text_of =
        |range: &(usize, usize)| -> String { chars[range.0..range.1].iter().collect() };
    let (cond, yes, no) = (text_of(&arms[0]), text_of(&arms[1]), text_of(&arms[2]));
    if cond.trim().is_empty() || yes.trim().is_empty() || no.trim().is_empty() {
        return Err(vec![Diag {
            line,
            col,
            msg: "None of the three `pick` arguments may be empty".to_string(),
        }]);
    }
    let value = computed(&cond, font, vars, row, (line, col))?;
    let chosen = if value != 0.0 { &arms[1] } else { &arms[2] };
    // The arm arrives with the blanks around it — `pick( 0, warm, accent )@0.45`
    // hands over `accent ` — and a name with a trailing space is not a name: the
    // parser only glues `@` to a word when the digit follows it immediately. So
    // the arm is trimmed before it is rendered, the way a bare `$name` arm would
    // read.
    render(
        text_of(chosen).trim(),
        line,
        col + chosen.0 as u32,
        vars,
        row,
        font,
    )
}

/// `mix( 甲, 乙, 量 )`：两个颜色按量调成一个，量夹在 0..1。
///
/// 混的是 sRGB 的四个通道（透明度一起），与图里其余颜色的写法同一个式子：
/// 这是"一个颜色再弱一点"的唯一写法。出来是一个字面颜色，图里其余部分照旧只认
/// 名字——所以混的**档位**归图（`mix( $own, bg, 0.70 )`），被混的**色相**若来自
/// 数据映射，仍由调用方交。
#[allow(clippy::too_many_arguments)]
fn blend(
    chars: &[char],
    arms: &[(usize, usize)],
    line: u32,
    col: u32,
    vars: &Vars,
    row: Option<usize>,
    font: &Font,
) -> Result<String, Vec<Diag>> {
    let fail = |at: usize, msg: String| {
        Err(vec![Diag {
            line,
            col: col + at as u32,
            msg,
        }])
    };
    if arms.len() != 3 {
        return fail(
            arms.last().map_or(0, |range| range.1),
            format!(
                "`mix` takes three: first color, second color, and amount (got {})",
                arms.len()
            ),
        );
    }
    let text_of =
        |range: &(usize, usize)| -> String { chars[range.0..range.1].iter().collect() };
    let mut inks = Vec::new();
    for (index, range) in arms[..2].iter().enumerate() {
        let text = text_of(range);
        let spelt = match render(&text, line, col + range.0 as u32, vars, row, font) {
            Ok(text) => text,
            Err(mut found) => return Err(std::mem::take(&mut found)),
        };
        match ink_of(&spelt) {
            Ok(ink) => inks.push(ink),
            Err(msg) => {
                let name = if index == 0 {
                    "first color"
                } else {
                    "second color"
                };
                return fail(range.0, format!("`mix`'s {name}: {msg}"));
            }
        }
    }
    let amount = match computed(&text_of(&arms[2]), font, vars, row, (line, col)) {
        Ok(value) => value.clamp(0.0, 1.0),
        Err(mut found) => return Err(std::mem::take(&mut found)),
    };
    let (from, to) = (inks[0], inks[1]);
    let at = |a: f32, b: f32| a + (b - a) * amount;
    Ok(Rgba::with_alpha(
        at(from.r, to.r),
        at(from.g, to.g),
        at(from.b, to.b),
        at(from.a, to.a),
    )
    .hex())
}

/// 一个颜色名写成的颜色：`accent`、`gap@0.4`、`#rrggbb`、`#rrggbbaa`。
///
/// 与编译器的 `color_of` 认同一套写法，只是这里读的是一段已经替换过的文本，
/// 而以 `#` 开头的量是 `mix` 自己刚算出来的那种。
fn ink_of(text: &str) -> Result<Rgba, String> {
    let text = text.trim();
    let (base, opacity) = match text.split_once('@') {
        Some((base, spec)) => (base, Some(spec)),
        None => (text, None),
    };
    // 两种写法都认：一个名字（`accent`、`text_dim`），或者一个已经写好的
    // 字面颜色（`mix` 算出来的那种，`#rrggbb` / `#rrggbbaa`）。
    let ink = if let Some(digits) = base.strip_prefix('#') {
        parse_hex(digits)
            .ok_or_else(|| format!("`{base}` is not `#rrggbb` or `#rrggbbaa`"))?
    } else {
        let Some(ink) = palette::get(base) else {
            let hint = nearest(base, &palette::NAMES)
                .map(|name| format!(", did you mean `{name}`?"))
                .unwrap_or_default();
            return Err(format!("No color named `{base}`{hint}"));
        };
        ink
    };
    match opacity {
        None => Ok(ink),
        Some(spec) => match spec.trim().parse::<f32>() {
            Ok(alpha) if (0.0..=1.0).contains(&alpha) => {
                Ok(Rgba::with_alpha(ink.r, ink.g, ink.b, alpha))
            }
            _ => Err(format!("`@{spec}` is not an opacity in 0..1")),
        },
    }
}

/// Substitutes into one statement. `row` is the element to take from every run,
/// or `None` when the statement mentions only scalars.
fn render(
    text: &str,
    line: u32,
    col: u32,
    vars: &Vars,
    row: Option<usize>,
    font: &Font,
) -> Result<String, Vec<Diag>> {
    render_mapped(text, (line, col), vars, row, font, None).map(|(rendered, _)| rendered)
}

fn render_mapped(
    text: &str,
    start: SourcePos,
    vars: &Vars,
    row: Option<usize>,
    font: &Font,
    source_cols: Option<&[SourcePos]>,
) -> Result<(String, Option<Vec<SourcePos>>), Vec<Diag>> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 32);
    if let Some(columns) = source_cols {
        debug_assert_eq!(columns.len(), chars.len());
    }
    let mut out_columns = source_cols.map(|_| Vec::with_capacity(chars.len()));
    let mut diags = Vec::new();
    let (mut line, mut col) = start;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let origin = source_cols.map_or((line, col), |columns| columns[i]);
        if c == '\n' {
            out.push(c);
            if let Some(columns) = &mut out_columns {
                columns.push(origin);
            }
            i += 1;
            line += 1;
            col = 1;
            continue;
        }
        // A comment runs to the end of the line, `$` included.
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                out.push(chars[i]);
                if let Some(columns) = &mut out_columns {
                    columns.push(source_cols.map_or((line, col), |columns| columns[i]));
                }
                i += 1;
                col += 1;
            }
            continue;
        }
        // A string is copied whole, so `"$10"` stays what the author typed.
        if c == '"' {
            out.push(c);
            if let Some(columns) = &mut out_columns {
                columns.push(origin);
            }
            i += 1;
            col += 1;
            while i < chars.len() {
                let ch = chars[i];
                out.push(ch);
                if let Some(columns) = &mut out_columns {
                    columns.push(source_cols.map_or((line, col), |columns| columns[i]));
                }
                i += 1;
                if ch == '\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                if ch == '"' {
                    break;
                }
            }
            continue;
        }
        // 两个值级别的东西：`pick( 条件, 这一个, 那一个 )` 取一个名字，
        // `mix( 甲, 乙, 量 )` 把两个颜色按量调成一个。它们都是这条语句自己的
        // 写法，不是算式里的函数——`$( … )` 里只有数，而这里的参数是名字。
        if let Some((close, arms)) = call_at(&chars, i, "pick") {
            match choose(&chars, &arms, line, col, vars, row, font) {
                Ok(text) => append_substitution(
                    &mut out,
                    &mut out_columns,
                    &text,
                    source_cols,
                    &chars,
                    i,
                    close - i + 1,
                    origin,
                    start,
                ),
                Err(mut found) => diags.append(&mut found),
            }
            col += (close - i + 1) as u32;
            i = close + 1;
            continue;
        }
        if let Some((close, arms)) = call_at(&chars, i, "mix") {
            match blend(&chars, &arms, line, col, vars, row, font) {
                Ok(text) => append_substitution(
                    &mut out,
                    &mut out_columns,
                    &text,
                    source_cols,
                    &chars,
                    i,
                    close - i + 1,
                    origin,
                    start,
                ),
                Err(mut found) => diags.append(&mut found),
            }
            col += (close - i + 1) as u32;
            i = close + 1;
            continue;
        }
        if c != '$' {
            out.push(c);
            if let Some(columns) = &mut out_columns {
                columns.push(origin);
            }
            i += 1;
            col += 1;
            continue;
        }
        let start = (line, col);
        let bang = i;
        i += 1;
        // `$( … )`: one expression, folded here, so the parser only sees a
        // number. Its brackets may nest; the first unbalanced `)` ends it.
        if chars.get(i) == Some(&'(') {
            let mut depth = 0i32;
            let mut close = None;
            let mut k = i;
            while k < chars.len() {
                match chars[k] {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            close = Some(k);
                            break;
                        }
                    }
                    _ => {}
                }
                k += 1;
            }
            let Some(close) = close else {
                diags.push(Diag {
                    line: start.0,
                    col: start.1,
                    msg: "Unclosed parenthesis after `$(`".to_string(),
                });
                break;
            };
            let expr: String = chars[i + 1..close].iter().collect();
            let at = (start.0, start.1 + 2);
            match computed(&expr, font, vars, row, at) {
                Ok(value) => append_substitution(
                    &mut out,
                    &mut out_columns,
                    &number(f64::from(value)),
                    source_cols,
                    &chars,
                    bang,
                    close - bang + 1,
                    source_cols.map_or(start, |columns| columns[bang]),
                    start,
                ),
                Err(mut found) => diags.append(&mut found),
            }
            col += (close - bang + 1) as u32;
            i = close + 1;
            continue;
        }
        let mut name = String::new();
        while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
            name.push(chars[i]);
            i += 1;
        }
        // `$lines[$key]` — the row a name picks out of a table. The bracket
        // holds one name (`$stage`), one field of the row this copy is on
        // (`$keys:mark`), or one bare word (`open`, `place.inner`); the row is
        // the one whose `key` is that word, and `:field` follows as usual.
        // Which row a picture wants is often a word the caller already had to
        // work out, so the whole table travels and the file says which row it
        // reads, instead of receiving that one row pre-assembled. A field is
        // what lets a table of keys read a second table: each copy of the
        // statement asks for the line its own row names.
        let mut select: Option<String> = None;
        if chars.get(i) == Some(&'[') {
            let open_at = i;
            let mut k = i + 1;
            let mut inner = String::new();
            while k < chars.len() && chars[k] != ']' {
                inner.push(chars[k]);
                k += 1;
            }
            let bracket_at = start.1 + (open_at - bang) as u32;
            if k >= chars.len() {
                diags.push(Diag {
                    line: start.0,
                    col: bracket_at,
                    msg: "`[` is not closed: `$lines[$key]:value`".to_string(),
                });
                break;
            }
            let inner = inner.trim();
            let key = match inner.strip_prefix('$') {
                Some(other) => {
                    let other = other.trim();
                    // `$keys:mark` — the field of the row this copy is on.
                    let (name, field) = match other.split_once(':') {
                        Some((name, field)) => (name.trim(), Some(field.trim())),
                        None => (other, None),
                    };
                    let Some(value) = vars.get(name) else {
                        diags.push(Diag {
                            line: start.0,
                            col: bracket_at,
                            msg: format!("`${name}` inside `[` has no value"),
                        });
                        break;
                    };
                    let value = match field {
                        None => Some(value.clone()),
                        Some(field) => {
                            let Some(at) = row else {
                                diags.push(Diag {
                                    line: start.0,
                                    col: bracket_at,
                                    msg: format!(
                                        "`${name}:{field}` inside `[` is a field of one row, but this statement is not repeated per row"
                                    ),
                                });
                                break;
                            };
                            let Some(one) = value.item(at) else {
                                diags.push(Diag {
                                    line: start.0,
                                    col: bracket_at,
                                    msg: format!("`${name}` has no item {}", at + 1),
                                });
                                break;
                            };
                            match field_of(one, Some(field)) {
                                Ok(one) => Some(one),
                                Err(why) => {
                                    diags.push(Diag {
                                        line: start.0,
                                        col: bracket_at,
                                        msg: format!("`${name}:{field}` {why}"),
                                    });
                                    break;
                                }
                            }
                        }
                    };
                    match value {
                        Some(Var::Word(word)) => word,
                        Some(Var::Text(text)) => text,
                        _ => {
                            diags.push(Diag {
                                line: start.0,
                                col: bracket_at,
                                msg: format!(
                                    "`${other}` inside `[` must be a word, not a number"
                                ),
                            });
                            break;
                        }
                    }
                }
                None => inner.to_string(),
            };
            if key.is_empty() {
                diags.push(Diag {
                    line: start.0,
                    col: bracket_at,
                    msg: "`[...]` is empty: expected a name or a word".to_string(),
                });
                break;
            }
            select = Some(key);
            i = k + 1;
        }
        // `$items:value` — the field of a row. The colon is part of the reference,
        // not of the name the caller bound, so `items` stays one bag entry.
        let mut field = String::new();
        if chars.get(i) == Some(&':') {
            let colon_at = i;
            i += 1;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                field.push(chars[i]);
                i += 1;
            }
            if field.is_empty() {
                diags.push(Diag {
                    line: start.0,
                    col: start.1 + (colon_at - bang) as u32,
                    msg: "`:` must be followed by a field name: `$items:value`"
                        .to_string(),
                });
                continue;
            }
        }
        col += (i - bang) as u32;
        if name.is_empty() {
            diags.push(Diag {
                line: start.0,
                col: start.1,
                msg: "`$` must be followed by a name (`$left`, `$tick_line`) or an expression `$( … )`"
                    .to_string(),
            });
            continue;
        }
        if !valid_name(&name) {
            diags.push(Diag {
                line: start.0,
                col: start.1,
                msg: format!("`${name}` is not a variable name"),
            });
            continue;
        }
        // The copy number, for a statement that is repeated.
        if name == COPY {
            if !field.is_empty() {
                diags.push(Diag {
                    line: start.0,
                    col: start.1,
                    msg: "`$i` is the copy number, not a record".to_string(),
                });
                continue;
            }
            append_substitution(
                &mut out,
                &mut out_columns,
                &number(row.map(|i| i as f64 + 1.0).unwrap_or(1.0)),
                source_cols,
                &chars,
                bang,
                i - bang,
                source_cols.map_or(start, |columns| columns[bang]),
                start,
            );
            continue;
        }
        let field = if field.is_empty() {
            None
        } else {
            Some(field.as_str())
        };
        // The reference as the author wrote it, for the diagnostic: `$items:gap`.
        let shown = match field {
            Some(field) => format!("{name}:{field}"),
            None => name.clone(),
        };
        match vars.get(&name) {
            Some(value) => {
                let picked = match select.as_deref() {
                    Some(key) => match named_row(value, key) {
                        Ok(row) => Some(row),
                        Err(why) => {
                            diags.push(Diag {
                                line: start.0,
                                col: start.1,
                                msg: format!("`${name}[{key}]` {why}"),
                            });
                            continue;
                        }
                    },
                    None => match row {
                        Some(i) => value.item(i),
                        None => Some(value.clone()),
                    },
                };
                match picked {
                    Some(value) => match field_of(value, field).and_then(|value| {
                        // A polyline fills a coordinate slot with many points; it
                        // is not a value a key can take, and `r=(0,0) (1,1)` would
                        // be read as a number by nobody.
                        if matches!(value, Var::Polyline(_)) && after_eq(&chars, bang) {
                            return Err(
                                "is a line and can only appear in a coordinate slot; the right side of `=` needs a number"
                                    .to_string(),
                            );
                        }
                        value.literal(vars)
                    }) {
                        Ok(text) => append_substitution(
                            &mut out,
                            &mut out_columns,
                            &text,
                            source_cols,
                            &chars,
                            bang,
                            i - bang,
                            source_cols.map_or(start, |columns| columns[bang]),
                            start,
                        ),
                        Err(why) => diags.push(Diag {
                            line: start.0,
                            col: start.1,
                            msg: format!("Variable `${shown}` {why}"),
                        }),
                    },
                    None => diags.push(Diag {
                        line: start.0,
                        col: start.1,
                        msg: format!(
                            "Variable `${shown}` has no item {}",
                            row.unwrap_or(0) + 1
                        ),
                    }),
                }
            }
            None => {
                let hint = nearest(&name, &names(vars))
                    .map(|n| format!(", did you mean `${n}`?"))
                    .unwrap_or_default();
                diags.push(Diag {
                    line: start.0,
                    col: start.1,
                    msg: format!("No value was given for `$` variable `{name}`{hint}"),
                });
            }
        }
    }
    if diags.is_empty() {
        Ok((out, out_columns))
    } else {
        Err(diags)
    }
}

#[allow(clippy::too_many_arguments)]
fn append_substitution(
    out: &mut String,
    columns: &mut Option<Vec<SourcePos>>,
    replacement: &str,
    source_cols: Option<&[SourcePos]>,
    source_chars: &[char],
    prefix_end: usize,
    consumed: usize,
    origin: SourcePos,
    source_start: SourcePos,
) {
    if columns.is_none() && replacement.chars().count() != consumed {
        let prefix: String = source_chars[..prefix_end].iter().collect();
        *columns = Some(source_columns(
            &prefix,
            source_start.0,
            source_start.1,
            source_cols,
        ));
    }
    out.push_str(replacement);
    if let Some(columns) = columns {
        columns.extend(std::iter::repeat_n(origin, replacement.chars().count()));
    }
}

/// Whether the reference at `at` sits right after a `=`: a key's value slot.
fn after_eq(chars: &[char], at: usize) -> bool {
    let mut k = at;
    while k > 0 && chars[k - 1].is_whitespace() {
        k -= 1;
    }
    k > 0 && chars[k - 1] == '='
}
