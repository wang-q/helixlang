//! Variables: `$name` in a figure source, filled from the caller.
//!
//! A figure is not a picture, it is a picture *of some numbers*. The caller
//! knows them — where the plot's axis stands, how tall the window is, what this
//! language calls the axis — and the drawing should not
//! have to be rewritten to take them. So the language has one binding form:
//!
//! ```text
//! text ($tick_x, $tick_line) "16" mono anchor=c;
//! ```
//!
//! `$name` is resolved **before parsing**, by substituting the literal the
//! caller gave. That is the whole mechanism, and it is deliberately the
//! smallest one that works: a variable is a *name for a literal*.
//!
//! A `$` inside a quoted string is text, not a variable: `"$10"` is a price.
//! A `$` in a comment is a comment. Both are the same rule — the substitution
//! works on the source the parser would read, so anything the parser treats
//! literally stays literal.
//!
//! # 算术：折在解析前
//!
//! A picture laid out by hand has to be able to say `(1600 - 62 - 74 - 92) / 2`
//! somewhere, or the person editing it gets a pencil. So the source may compute:
//!
//! ```text
//! let bar_w = max( ( $gap_x - $bar1_x - 26 ) / 2, 80 );
//! rect ( $bar1_x, $row_y ) ( $( $bar1_x + $bar_w ), $row_y ) fill=track;
//! ```
//!
//! `let` names a number for the rest of the file; `$( … )` puts one inside a
//! statement. Both fold **before parsing** ([`crate::calc`]): the parser, the
//! IR and the SVG only ever see the number. No control flow, no names invented
//! at run time — nothing here can decide *whether* to draw a thing, only how
//! far along it is.
//!
//! # 一份一份：`$i`
//!
//! Inside a statement that mentions a run, `$i` is which copy this is, from
//! one. A `let` may ask for a run of its own the same way:
//!
//! ```text
//! let row_y = $top_y - ( $i - 1 ) * $row_gap for $rows;
//! ```
//!
//! That is the whole loop the language has: a statement copied once per datum,
//! and the copy's number available to the arithmetic. A chart with twelve rows
//! is one `let` and four statements, not twelve of anything.

//!
//! # A column of numbers, not one number
//!
//! A bar chart is one mark per datum, and a caller should not have to write that
//! loop in Rust — a chart with twenty-eight bars would be twenty-eight variables
//! or twenty-eight statements, neither of which is a drawing. So a variable may
//! hold a **run**: a list of numbers, of points, or of strings. A statement that
//! mentions a run is repeated once per element, with the run's element *i* in
//! the *i*-th copy and every scalar left alone:
//!
//! ```text
//! rect $bar_a $bar_b fill=$bar_fill;      // 28 bars from three runs
//! ```
//!
//! Two runs in one statement must be the same length — that is the only rule,
//! and a mismatch is reported rather than padded or cycled. The mechanism is
//! scalar extension, the same one APL, numpy and Vega-Lite use: a mark plus a
//! column of data, not a loop in the middle of a picture.
//!
//! # 一条记录，一行里几个值
//!
//! A table row is several values that belong together: a measurement, a label,
//! a colour. Handing those over as three parallel runs means three lists that
//! must be built in step and three places to forget one — and the file cannot
//! say that they are the same row. So a run may be a run of **records**, and a
//! statement names the field it wants:
//!
//! ```text
//! rect ($x0, $y) ($( $x0 + $w * $items:value ), $y + 10) fill=$items:ink;
//! text ($x0, $y) $items:name size=15 mono;
//! ```
//!
//! `$items:value` is the `value` field of the *i*-th record in the *i*-th copy,
//! exactly where `$value` would have been the *i*-th element of a run of numbers.
//! All fields of one record travel together, so a field added to a row is one
//! entry in one place, and a misspelt field is reported where the `$` is rather
//! than printing the wrong column's value.
//!
//! A record is not a value a slot can take: `$items` alone, or a scalar with a
//! `:field` after it, is a mistake and says so.
//!
//! # 一句话里的洞
//!
//! A line of prose is data too, and it is not always the same sentence: "第 3
//! 项：0.8 和 0.4" changes with the data. The template lives with the caller,
//! the numbers live in the bag the caller hands over — so a string value may
//! carry `{name}` holes, and they are filled from the same bag the drawing reads
//! ([`interpolate`]):
//!
//! ```text
//! text ($x0, $footer) $caption size=20;
//! ```
//!
//! with `caption.walk: 第 {index:0} 项：{value:2} 和 {other:2}` in the caller's
//! text table.
//! `{name}` is two places after the point, `{name:0}` a whole number, and a
//! text value inside a hole is inserted as it stands (a sentence may name
//! another sentence). The pass runs at substitution time, so the parser still
//! sees one string and the SVG still sees one string: nothing about a finished
//! sentence costs anything at run time.
//!
//! This is why there is no `+` for strings: the join of "one sentence and the
//! values it mentions" is a hole, filled where the sentence is written, and
//! not a string concatenation the author has to keep in the right order.
//!
//! Line numbers survive substitution, which is what keeps a diagnostic
//! pointing at the line the author wrote. An expanded statement keeps its own
//! line too: the copies are separated by `;` on that line, not stacked onto new
//! ones.

use std::collections::BTreeMap;

use crate::ast::{Diag, nearest, parse_hex};
use crate::font::Font;
use crate::ir::Rgba;
use crate::palette;

type SourcePos = (u32, u32);
pub(crate) type Expansion = (
    String,
    Vars,
    Vec<u32>,
    Vec<Option<Vec<SourcePos>>>,
    Vec<Option<usize>>,
);

/// One row of a table: a value per field name.
///
/// The fields are read as `$name:field`; a record itself is never written into
/// a slot, because a slot holds one value and a row is several.
pub type Record = BTreeMap<String, Var>;

/// One value a figure may be given.
#[derive(Clone, Debug, PartialEq)]
pub enum Var {
    /// A number: a coordinate component, a radius, a size — and the reading a
    /// sentence prints. Kept as `f64` so a value a caller computed is the value
    /// the language writes out: narrowing it to `f32` on the way in would move
    /// `0.495` to the far side of its own rounding and print one digit off.
    Num(f64),
    /// A point, written into a coordinate slot as `(x, y)`.
    Point(f32, f32),
    /// A run of text, written into a string slot already quoted.
    Text(String),
    /// A bare word: a colour name, `mono`, `solid` — anything that goes where
    /// the language writes an identifier rather than a string.
    Word(String),
    /// One row of a table, as the element of a [`Var::Records`] run.
    Record(Record),
    /// A run of numbers, one per copy of the statement.
    Nums(Vec<f32>),
    /// A run of points, one per copy of the statement.
    Points(Vec<(f32, f32)>),
    /// One polyline: the points of a single stroke, all written into one
    /// coordinate slot. Not a run — it does not repeat the statement, it fills
    /// it (`docs/HELIXLANG.md` §2.10).
    Polyline(Vec<(f32, f32)>),
    /// A run of strings, one per copy of the statement.
    Texts(Vec<String>),
    /// A run of bare words, one per copy of the statement.
    Words(Vec<String>),
    /// A run of rows, one per copy of the statement; a statement reads one
    /// field of the copy's row, as `$name:field`.
    Records(Vec<Record>),
}

/// The values a figure is compiled against, by name.
pub type Vars = BTreeMap<String, Var>;

/// A record built from `(field, value)` pairs.
///
/// The pairs are written at the call site, so a row reads as the list of fields
/// a statement will ask for (`("p1", …), ("p2", …)`) rather than as a sequence
/// of inserts whose order is the only thing tying a field to its name.
pub fn record<const N: usize>(pairs: [(&str, Var); N]) -> Record {
    pairs
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// The font's own numbers, bound in every figure whether the caller says so or
/// not.
///
/// A picture that sets a word on a line has to know how far that face's middle
/// sits above its baseline, and how wide a monospaced character is. Those are
/// facts about the font, not about the figure, and this crate is the one that
/// ships the table ([`crate::font`]) — so they are bound here rather than
/// carried through the caller's bag. All five are in **em**: multiply by the
/// size the statement is set at.
///
/// ```text
/// let row_line = $( $top_y - $mono_half * $text ) for $count;
/// let gutter = $( 5 * $mono_advance * $text + 2 * $gap );
/// ```
///
/// A `let` may not take one of these names (`bind` refuses a second
/// definition), which is the point: one metric, one definition, in the table
/// the renderer also reads. A caller that binds one of them anyway wins, which
/// is how a test pins a metric — never how a figure should lay out a page.
pub fn font_vars() -> Vars {
    font_vars_of(Font::builtin())
}

/// [`font_vars`] in a face the caller brought: a figure set in another font
/// reads that font's ascent and half-line, not the built-in one's.
pub fn font_vars_of(font: &Font) -> Vars {
    use crate::font::Face;
    let mut vars = Vars::new();
    for (name, value) in [
        ("ui_ascent", Face::Ui.ascent(font)),
        ("ui_half", Face::Ui.half(font)),
        ("mono_ascent", Face::Mono.ascent(font)),
        ("mono_half", Face::Mono.half(font)),
        ("mono_advance", Face::Mono.advance(font, '0')),
    ] {
        vars.insert(name.to_string(), Var::Num(f64::from(value)));
    }
    vars
}

/// Expands every `$name` in `src`, leaving strings and comments alone.
///
/// Reports every problem it meets rather than stopping at the first: a caller
/// that forgot two variables should hear about both in one run, and a caller
/// whose two runs disagree about their length should hear about that too.
pub fn substitute(src: &str, vars: &Vars) -> Result<String, Vec<Diag>> {
    substitute_with(src, vars, Font::builtin())
}

/// [`substitute`] in a face the caller brought.
pub fn substitute_with(
    src: &str,
    vars: &Vars,
    font: &Font,
) -> Result<String, Vec<Diag>> {
    expand_all(src, vars, false, font).map(|(text, _, _, _, _)| text)
}

/// Expands every `$name`, and hands back the numbers the file defined for
/// itself as well.
///
/// The `let` table is a decision the *drawing* made — where a band starts, how
/// wide a gutter is — and a caller that has to agree with the picture (a hit
/// test on a wheel, say) should ask the picture rather than keep a second copy
/// of the number. Only this file's own `let`s are returned: the font's metrics
/// and the caller's bag are not the page's, and a caller that reads one back
/// would be reading its own handwriting.
pub fn substitute_lets(src: &str, vars: &Vars) -> Result<(String, Vars), Vec<Diag>> {
    substitute_lets_with(src, vars, Font::builtin())
}

/// [`substitute_lets`] in a face the caller brought.
pub fn substitute_lets_with(
    src: &str,
    vars: &Vars,
    font: &Font,
) -> Result<(String, Vars), Vec<Diag>> {
    expand_all(src, vars, true, font).map(|(text, lets, _, _, _)| (text, lets))
}

/// [`substitute_lets`], plus the line table: output line `n` came from source
/// line `map[n − 1]`.
///
/// An `each` copies its body, so the expanded text is longer than the file and
/// every line after the loop would drift. The compiler maps its diagnostics
/// back through this, which is why a reader still sees the line they wrote.
pub fn substitute_lets_mapped(
    src: &str,
    vars: &Vars,
    font: &Font,
) -> Result<(String, Vars, Vec<u32>), Vec<Diag>> {
    expand_all(src, vars, true, font)
        .map(|(text, lets, lines, _, _)| (text, lets, lines))
}

/// [`substitute_lets_mapped`] with per-output-column source positions for the
/// compiler to remap diagnostics after `each` substitutes values of new widths.
pub(crate) fn substitute_lets_mapped_columns(
    src: &str,
    vars: &Vars,
    font: &Font,
) -> Result<Expansion, Vec<Diag>> {
    expand_all(src, vars, true, font)
}

/// The one expansion pass; `substitute` and `substitute_lets` differ only in
/// whether the definitions are collected.
fn expand_all(
    src: &str,
    vars: &Vars,
    keep_lets: bool,
    font: &Font,
) -> Result<Expansion, Vec<Diag>> {
    let mut out = Out::default();
    let mut lets = Vars::new();
    let mut diags = Vec::new();
    // `let` binds for the rest of the file, on top of what the caller gave —
    // and the font's numbers sit underneath both, so a picture can set a word
    // on a line without the caller carrying a metric over. A caller that names
    // one of them still wins, which is how a test pins it.
    let mut scope = font_vars_of(font);
    scope.extend(
        vars.iter()
            .map(|(name, value)| (name.clone(), value.clone())),
    );
    // Statements are cut on `;`, so a loop and whatever follows it in the same
    // segment arrive together. The queue is what puts the rest back: a loop is
    // lifted out to its closing brace, and its tail becomes the next thing to
    // look at — which may be another loop.
    let mut queue: std::collections::VecDeque<Seg> = split(src).into();
    while let Some(seg) = queue.pop_front() {
        if begins_with_each(&seg.text) {
            let mut text = seg.text.clone();
            let mut depth = loop_depth(&text, 0);
            while depth > 0 {
                let Some(next) = queue.pop_front() else { break };
                text.push_str(&next.text);
                depth = loop_depth(&next.text, depth);
            }
            let close_at = block_bounds(&text).map(|(_, close)| close);
            if let Some(close_at) = close_at {
                let tail = &text[close_at + 1..];
                if !tail.trim().is_empty() {
                    // The `}` and the next statement came in one piece; the
                    // statement after it is read on the line it was written on.
                    let blank = tail.len() - tail.trim_start().len();
                    let prefix = &text[..close_at + 1 + blank];
                    let line = seg.line + prefix.matches('\n').count() as u32;
                    let col = prefix
                        .rfind('\n')
                        .map_or(seg.col + prefix.chars().count() as u32, |newline| {
                            prefix[newline + 1..].chars().count() as u32 + 1
                        });
                    queue.push_front(Seg {
                        line,
                        col,
                        text: tail.trim_start().to_string(),
                        columns: None,
                        each_copy: None,
                        // Its leading blanks were dropped above, so it has to
                        // open a line of its own to stay where it was written.
                        own_line: true,
                    });
                }
                text.truncate(close_at + 1);
            }
            each(
                &text, &seg, &mut scope, font, keep_lets, &mut out, &mut diags,
            );
            continue;
        }
        simple(
            &seg, &mut scope, font, keep_lets, &mut lets, &mut out, &mut diags,
        );
    }
    if diags.is_empty() {
        Ok((out.text, lets, out.map, out.columns, out.each_copies))
    } else {
        Err(diags)
    }
}

/// One ordinary segment: a `let`, or a statement to expand.
///
/// Shared by the file walk and by a loop's copies, so a `let` inside a loop and
/// a `let` in the file behave the same way — including where its blank lines go.
#[allow(clippy::too_many_arguments)]
fn simple(
    seg: &Seg,
    scope: &mut Vars,
    font: &Font,
    keep_lets: bool,
    lets: &mut Vars,
    out: &mut Out,
    diags: &mut Vec<Diag>,
) {
    if begins_with_let(&seg.text) {
        match bind(seg, scope, font) {
            Ok((name, value)) => {
                if keep_lets {
                    lets.insert(name, value);
                }
            }
            Err(mut found) => diags.append(&mut found),
        }
        // A definition is not a statement, so the parser never sees it — but
        // the lines it occupied stay, or every diagnostic below it would point
        // one line too high.
        out.blank(
            seg.line + 1,
            seg.text.matches('\n').count(),
            seg.own_line,
            seg.each_copy,
        );
        return;
    }
    match expand(seg, scope, font) {
        Ok((text, columns)) => {
            let columns = columns.as_deref().or(seg.columns.as_deref());
            out.push_seg(
                (seg.line, seg.col),
                &text,
                seg.own_line,
                columns,
                seg.each_copy,
            );
        }
        Err(mut found) => {
            if let Some(columns) = &seg.columns {
                for diag in &mut found {
                    if diag.line == seg.line
                        && let Some(source_col) = diag
                            .col
                            .checked_sub(seg.col)
                            .and_then(|col| columns.get(col as usize))
                    {
                        (diag.line, diag.col) = *source_col;
                    }
                }
            }
            diags.append(&mut found);
        }
    }
}

/// The text a pass built, plus the source line each output line came from.
///
/// `each` copies a body, so the copy is longer than the original and every line
/// number after it would drift. Recording the origin here is what lets a
/// diagnostic still point at the line the author wrote.
#[derive(Default)]
struct Out {
    text: String,
    map: Vec<u32>,
    column_starts: Vec<SourcePos>,
    /// Per-output-character source positions when a loop substitution changed
    /// the width or line count before the parser reported an error.
    columns: Vec<Option<Vec<SourcePos>>>,
    each_copies: Vec<Option<usize>>,
}

impl Out {
    /// Appends one segment's text.
    ///
    /// `own_line` decides whether it opens a line of its own. A copy a loop
    /// makes must (`own_line`), because the line table would otherwise have
    /// fewer entries than the parser has lines and every diagnostic after the
    /// loop would point at the wrong one. A statement from the file must not:
    /// its leading blanks came along in its own text, and forcing a newline
    /// would move a comment off the line it was written beside.
    ///
    /// A multi-line run (a string with newlines in it) keeps one entry per
    /// line, all pointing at the statement it is part of.
    fn push_seg(
        &mut self,
        start: SourcePos,
        text: &str,
        own_line: bool,
        columns: Option<&[SourcePos]>,
        each_copy: Option<usize>,
    ) {
        let opens = own_line && !self.text.is_empty() && !self.text.ends_with('\n');
        if opens {
            self.text.push('\n');
        }
        // A trailing newline already has a line-table entry. The only first
        // line that is not in the table yet is an empty output or a line this
        // segment opened itself.
        let mut known = !opens && !self.text.is_empty();
        let mut column_at = 0;
        for (k, part) in text.split('\n').enumerate() {
            if k > 0 {
                self.text.push('\n');
                known = false;
            }
            if !known {
                // Line `k` of the segment sits `k` lines below where it began,
                // whether the segment opened at the start of a line or right
                // after a `;` — a newline in its own text is what moves it.
                let source_line = start.0 + k as u32;
                let source_col = if k == 0 { start.1 } else { 1 };
                self.map.push(source_line);
                self.column_starts.push((source_line, source_col));
                self.columns.push(columns.map(|_| Vec::new()));
                self.each_copies.push(each_copy);
                known = true;
            }
            let count = part.chars().count();
            let piece = columns.map(|columns| &columns[column_at..column_at + count]);
            if !self.columns.is_empty() {
                let index = self.columns.len() - 1;
                // Unmapped text is identity-mapped until a width-changing
                // substitution activates source positions for this line.
                match (self.columns[index].is_some(), piece) {
                    (true, Some(piece)) => self.columns[index]
                        .as_mut()
                        .expect("mapped line has column positions")
                        .extend_from_slice(piece),
                    (true, None) => {
                        let mut source_line = start.0 + k as u32;
                        let mut source_col = if k == 0 { start.1 } else { 1 };
                        let appended = part
                            .chars()
                            .map(|ch| {
                                let here = (source_line, source_col);
                                if ch == '\n' {
                                    source_line += 1;
                                    source_col = 1;
                                } else {
                                    source_col += 1;
                                }
                                here
                            })
                            .collect::<Vec<_>>();
                        self.columns[index]
                            .as_mut()
                            .expect("mapped line has column positions")
                            .extend(appended);
                    }
                    (false, Some(piece)) => {
                        let (source_line, source_col) = self.column_starts[index];
                        let existing = self.text.rsplit('\n').next().unwrap_or_default();
                        self.columns[index] = Some(
                            (0..existing.chars().count())
                                .map(|offset| (source_line, source_col + offset as u32))
                                .chain(piece.iter().copied())
                                .collect(),
                        );
                    }
                    (false, None) => {}
                }
            }
            self.text.push_str(part);
            column_at += count + usize::from(k + 1 < text.split('\n').count());
        }
    }

    /// `n` lines standing in for something the parser never sees, the first of
    /// them from `line`.
    fn blank(&mut self, line: u32, n: usize, own_line: bool, each_copy: Option<usize>) {
        let opens = own_line && !self.text.is_empty() && !self.text.ends_with('\n');
        if opens {
            self.text.push('\n');
        }
        for k in 0..n {
            self.text.push('\n');
            self.map.push(line + k as u32);
            self.column_starts.push((line + k as u32, 1));
            self.columns.push(None);
            self.each_copies.push(each_copy);
        }
    }
}

/// Whether this segment opens a loop rather than drawing something.
fn begins_with_each(text: &str) -> bool {
    text[head(text)..]
        .strip_prefix("each")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_whitespace()))
}

/// Stop at the loop's closing brace even if another block starts in this segment.
fn loop_depth(text: &str, mut depth: i32) -> i32 {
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
fn block_bounds(text: &str) -> Option<(usize, usize)> {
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
fn each(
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

/// Drops one pair of brackets when they wrap the whole list — `(1, 2, 3)` is a
/// list of three, not one group of three.
fn unparen(text: &str) -> &str {
    let t = text.trim();
    let b = t.as_bytes();
    if b.first() != Some(&b'(') {
        return t;
    }
    let mut depth = 0usize;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += 1;
                }
            }
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return if i + 1 == b.len() { &t[1..i] } else { t };
                }
            }
            _ => {}
        }
        i += 1;
    }
    t
}

/// Where `word` stands on its own, if it does.
fn find_word(text: &str, word: &str) -> Option<usize> {
    let mut quoted = false;
    let mut escaped = false;
    let mut comment = false;
    let mut chars = text.char_indices().peekable();
    while let Some((at, ch)) = chars.next() {
        if comment {
            comment = ch != '\n';
            continue;
        }
        if quoted {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                quoted = false;
            }
            continue;
        }
        if ch == '"' {
            quoted = true;
            continue;
        }
        if ch == '/' && chars.peek().is_some_and(|(_, next)| *next == '/') {
            comment = true;
            continue;
        }
        if !text[at..].starts_with(word) {
            continue;
        }
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        if before.is_none_or(char::is_whitespace)
            && after.is_none_or(char::is_whitespace)
        {
            return Some(at);
        }
    }
    None
}

/// Splits on the commas that are not inside brackets or quotes.
fn split_top(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += 1;
                }
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                out.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(&text[start..]);
    out
}

/// `$name` → `value`, where the name ends at the first character that is not
/// part of one. `$k` does not touch `$kk`.
fn replace_var_with_columns(
    text: &str,
    columns: &[SourcePos],
    name: &str,
    value: &str,
) -> (String, Vec<SourcePos>) {
    let chars: Vec<char> = text.chars().collect();
    let name: Vec<char> = name.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut mapped = Vec::with_capacity(columns.len());
    let mut i = 0;
    while i < chars.len() {
        let matches = chars[i] == '$'
            && chars.get(i + 1..i + 1 + name.len()) == Some(name.as_slice())
            && chars
                .get(i + 1 + name.len())
                .is_none_or(|c| !c.is_alphanumeric() && *c != '_');
        if matches {
            let origin = columns[i];
            out.push_str(value);
            mapped.extend(std::iter::repeat_n(origin, value.chars().count()));
            i += name.len() + 1;
        } else {
            out.push(chars[i]);
            mapped.push(columns[i]);
            i += 1;
        }
    }
    (out, mapped)
}

fn source_columns(
    text: &str,
    line: u32,
    col: u32,
    known: Option<&[SourcePos]>,
) -> Vec<SourcePos> {
    if let Some(columns) = known {
        debug_assert_eq!(columns.len(), text.chars().count());
        return columns.to_vec();
    }
    let mut line = line;
    let mut col = col;
    text.chars()
        .map(|ch| {
            let here = (line, col);
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            here
        })
        .collect()
}
/// The name whose value is which copy of a statement this is, from one.
///
/// Reserved: a caller cannot bind it, and a statement that mentions it is never
/// taken for one that runs.
const COPY: &str = "i";

fn valid_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// Whether this segment is a definition rather than a statement.
fn begins_with_let(text: &str) -> bool {
    text[head(text)..]
        .strip_prefix("let")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_whitespace()))
}

/// Binds one definition: `let name = 算式;` or `let name = 算式 for 个数;`.
///
/// The second form is a run — one number per copy the file will make — and it
/// is the only repetition the language has, which is why `$i` is the number
/// that needs no binding.
///
/// Hands back what it bound, so the caller can keep the page's own table
/// ([`substitute_lets`]).
fn bind(seg: &Seg, scope: &mut Vars, font: &Font) -> Result<(String, Var), Vec<Diag>> {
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

/// `名字( 参数, 参数 )` as a definition's whole right-hand side.
///
/// The three run-shaped definitions share this: a name, a bracket, and the
/// arguments as written. They are not expressions — `calc` never sees them —
/// because a run is not one number.
fn call_head(src: &str) -> Option<(&str, Vec<&str>)> {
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
fn run_called(src: &str) -> Option<&'static str> {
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
fn unbound<'a>(src: &'a str, scope: &Vars) -> Option<&'a str> {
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
fn counted(one: &str, scope: &Vars) -> Option<usize> {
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
fn item_of(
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
            number(f64::from(nth))
        )));
    }
    let index = nth as usize;
    Some(value.item(index).ok_or_else(|| {
        format!("`${name}` has no item {}", number(f64::from(nth) + 1.0))
    }))
}

/// `sort( $列, 字段 )`: the same run, ordered by one field of each entry.
///
/// Ascending, and **stable**: two rows whose field ties keep the order the
/// caller handed them in. A tie broken by nothing is a picture that swaps two
/// labels between one frame and the next, and the reader sees a flicker rather
/// than a rule. A run of numbers sorts by itself when the field is left out.
fn sorted_run(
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
fn pair_columns(x: &str, y: &str, scope: &Vars) -> Result<Var, String> {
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
fn polyline_of(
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
fn counted_run(src: &str, scope: &Vars) -> Option<usize> {
    let src = src.trim();
    let name = src.strip_prefix('$')?;
    if !valid_name(name) {
        return None;
    }
    scope.get(name)?.run_len()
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

/// (line, column) of a byte offset inside a segment, in characters.
fn place(seg: &Seg, at: usize) -> (u32, u32) {
    let mut line = seg.line;
    let mut col = seg.col;
    for ch in seg.text[..at.min(seg.text.len())].chars() {
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

/// A diagnostic at a byte offset of a segment.
fn one(seg: &Seg, at: usize, msg: String) -> Diag {
    let (line, col) = place(seg, at);
    Diag { line, col, msg }
}

/// A number a definition needs: names resolve to one number each, and `$i` is
/// the copy being built, if there is one.
fn defined(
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
fn computed(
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
fn named(scope: &Vars, row: Option<usize>, name: &str) -> Result<Var, String> {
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

/// One statement of the source, with where it starts.
///
/// The `;` stays in the text: a segment is the unit the parser will read, and
/// keeping the terminator is what lets an expansion put copies back together.
struct Seg {
    line: u32,
    col: u32,
    text: String,
    /// Source line and column for each character when this is an `each` copy.
    columns: Option<Vec<SourcePos>>,
    /// One-based iteration number when this statement came from `each`.
    each_copy: Option<usize>,
    /// Whether this statement must start a line of its own.
    ///
    /// A statement from the file keeps the whitespace it was written with, so
    /// `line (0, 0) (1, 1); // why` stays one line and `substitute` is the
    /// identity on a file with nothing to expand. A copy a loop makes is the
    /// other way round: two copies on one line would leave the line table with
    /// fewer entries than the parser has lines.
    own_line: bool,
}

/// Cuts the source into statements, ignoring `;` inside strings and comments.
fn split(src: &str) -> Vec<Seg> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut text = String::new();
    let mut line = 1u32;
    let mut col = 1u32;
    let mut start = (1u32, 1u32);
    let mut i = 0;
    let mut byte_start = 0;
    let mut began = false;
    while i < chars.len() {
        let c = chars[i];
        if !began {
            start = (line, col);
            began = true;
        }
        if c == '\n' {
            text.push(c);
            line += 1;
            col = 1;
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                text.push(chars[i]);
                i += 1;
                col += 1;
            }
            continue;
        }
        if c == '"' {
            text.push(c);
            i += 1;
            col += 1;
            while i < chars.len() {
                let ch = chars[i];
                text.push(ch);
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
        text.push(c);
        i += 1;
        col += 1;
        // Leave the enclosing group in the output. Only the loop and its
        // closing brace belong to the expander.
        if c == ';'
            || (matches!(c, '{' | '}')
                && begins_with_each(&src[byte_start + text.len()..]))
        {
            byte_start += text.len();
            out.push(Seg {
                line: start.0,
                col: start.1,
                text: std::mem::take(&mut text),
                columns: None,
                each_copy: None,
                own_line: false,
            });
            began = false;
        }
    }
    // Whatever is left after the last `;` is still text the parser reads:
    // trailing blank lines included, which is why this is not trimmed.
    if began {
        out.push(Seg {
            line: start.0,
            col: start.1,
            text,
            columns: None,
            each_copy: None,
            own_line: false,
        });
    }
    out
}

/// Expands one statement: once when it only mentions scalars, once per element
/// when it mentions a run.
fn expand(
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

/// Where the first token of a statement starts, after any leading blanks and
/// whole-line comments. An expansion repeats the body, not the comment.
fn head(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut i = 0;
    loop {
        while i < bytes.len() && (bytes[i] as char).is_whitespace() {
            i += 1;
        }
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        return i;
    }
}

/// Every `$name` a statement mentions, with where it appears and whether a
/// bracket comes right after it (`$lines[$key]` — one row, not a run).
fn scan(text: &str, line: u32, col: u32) -> Vec<(u32, u32, String, bool)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut line = line;
    let mut col = col;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            col = 1;
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
                col += 1;
            }
            continue;
        }
        if c == '"' {
            i += 1;
            col += 1;
            while i < chars.len() {
                let ch = chars[i];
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
        if c != '$' {
            i += 1;
            col += 1;
            continue;
        }
        let at = (line, col);
        i += 1;
        let mut name = String::new();
        while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
            name.push(chars[i]);
            i += 1;
        }
        // A field (`:p1`) belongs to the reference, not to the name: the run
        // length and the "did you mean" hint are about `items`. A bracket right
        // after the name (`$lines[$key]`) says the reference names one row of
        // a table, which is why the statement is not repeated once per row —
        // the bracket's own `$` is picked up by the next turn of this loop.
        let indexed = chars.get(i) == Some(&'[');
        let mut tail = 0;
        if chars.get(i) == Some(&':') {
            let mut k = i + 1;
            while k < chars.len() && (chars[k].is_alphanumeric() || chars[k] == '_') {
                k += 1;
            }
            if k > i + 1 {
                tail = k - i;
                i = k;
            }
        }
        col += (name.chars().count() + 1 + tail) as u32;
        if !name.is_empty() {
            out.push((at.0, at.1, name, indexed));
        }
    }
    out
}

/// `<word>(` 从这里开始吗？是就交出右括号的位置和各个参数的范围。
///
/// 参数按**顶层**逗号切（括号里的逗号属于那一臂，比如嵌一条取一），所以一
/// 臂里可以再写一条 `pick` 或 `mix`。名字要一个字一个字对上：`pickle` 不是
/// `pick`。
fn call_at(
    chars: &[char],
    at: usize,
    word: &str,
) -> Option<(usize, Vec<(usize, usize)>)> {
    let letters: Vec<char> = word.chars().collect();
    if chars.len() < at + letters.len() || chars[at..at + letters.len()] != letters[..] {
        return None;
    }
    let after = at + letters.len();
    if chars
        .get(after)
        .is_some_and(|c| c.is_alphanumeric() || *c == '_')
    {
        return None;
    }
    let mut open = after;
    while chars.get(open).is_some_and(|c| c.is_whitespace()) {
        open += 1;
    }
    if chars.get(open) != Some(&'(') {
        return None;
    }
    let mut depth = 0i32;
    let mut close = None;
    let mut arms = Vec::new();
    let mut start = open + 1;
    let mut k = open;
    while k < chars.len() {
        match chars[k] {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    arms.push((start, k));
                    close = Some(k);
                    break;
                }
            }
            ',' if depth == 1 => {
                arms.push((start, k));
                start = k + 1;
            }
            _ => {}
        }
        k += 1;
    }
    Some((close?, arms))
}

/// 一条 `pick` 取出的那个名字，已经渲染过（两臂里也能有 `$`）。
///
/// 条件走的是 `$( … )` 同一条求值路，所以比较与函数在里面都能写；真假的判据
/// 只有一个：非零就是真。
#[allow(clippy::too_many_arguments)]
fn choose(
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

/// Variable names, for the "did you mean" hint. Borrowed so it costs nothing.
fn names(vars: &Vars) -> Vec<&str> {
    vars.keys().map(String::as_str).collect()
}

impl Var {
    /// How many copies a statement mentioning this value becomes, or `None` for
    /// a scalar.
    fn run_len(&self) -> Option<usize> {
        match self {
            Var::Nums(items) => Some(items.len()),
            Var::Points(items) => Some(items.len()),
            Var::Texts(items) => Some(items.len()),
            Var::Words(items) => Some(items.len()),
            Var::Records(items) => Some(items.len()),
            _ => None,
        }
    }

    /// Element `i` of a run; a scalar is the same value everywhere.
    fn item(&self, i: usize) -> Option<Var> {
        match self {
            Var::Nums(items) => items.get(i).map(|n| Var::Num(f64::from(*n))),
            Var::Points(items) => items.get(i).map(|(x, y)| Var::Point(*x, *y)),
            Var::Texts(items) => items.get(i).cloned().map(Var::Text),
            Var::Words(items) => items.get(i).cloned().map(Var::Word),
            Var::Records(items) => items.get(i).cloned().map(Var::Record),
            scalar => Some(scalar.clone()),
        }
    }

    /// The figure source's spelling of this value.
    ///
    /// A number is written as a plain decimal the DSL's own lexer accepts. A
    /// text value is quoted, because `text` takes a string and the caller should
    /// not have to remember to bring the quotes. A text value's own `{name}`
    /// holes are filled here, with the same values the drawing reads
    /// ([`spell`]), so a sentence handed over as a template prints the numbers
    /// the figure has rather than a string some caller had to assemble.
    ///
    /// A number a caller computed is written **as itself** ([`exact`]), not at
    /// six places: the value may be printed rather than measured — `$gap`
    /// under a label — and how it rounds at two places depends on which side of
    /// the tie it sits, which six places forgets. Geometry narrows to `f32`
    /// after parsing, so the longer spelling costs the drawing nothing.
    fn literal(&self, vars: &Vars) -> Result<String, String> {
        match self {
            Var::Num(n) => exact(*n),
            Var::Point(x, y) if !x.is_finite() || !y.is_finite() => {
                Err("Coordinates must be finite numbers".to_string())
            }
            Var::Point(x, y) => Ok(format!(
                "({}, {})",
                number(f64::from(*x)),
                number(f64::from(*y))
            )),
            Var::Text(text) => quoted(&interpolate(text, vars)?),
            Var::Word(word) => bare(word),
            Var::Polyline(points)
                if points.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) =>
            {
                Err("Polyline coordinates must be finite numbers".to_string())
            }
            Var::Polyline(points) => Ok(points
                .iter()
                .map(|(x, y)| {
                    format!("({}, {})", number(f64::from(*x)), number(f64::from(*y)))
                })
                .collect::<Vec<_>>()
                .join(" ")),
            Var::Record(_) => {
                Err("is a record; write `$name:field` to select one field".to_string())
            }
            Var::Nums(_)
            | Var::Points(_)
            | Var::Texts(_)
            | Var::Words(_)
            | Var::Records(_) => Err(
                "is a run of values and can only appear in a statement that is repeated"
                    .to_string(),
            ),
        }
    }
}

/// Splits `$name:field` in two; a name with no colon has no field.
///
/// The colon lives in the reference, not in the variable's name, so a caller
/// binds `items` once and the file says which column of it this statement wants.
fn split_field(name: &str) -> (&str, Option<&str>) {
    match name.split_once(':') {
        Some((base, field)) => (base, Some(field)),
        None => (name, None),
    }
}

fn check_field_name(field: &str) -> Result<(), String> {
    if field.is_empty()
        || !field.starts_with(|c: char| c.is_alphabetic() || c == '_')
        || !field.chars().all(|c| c.is_alphanumeric() || c == '_')
    {
        Err(format!(
            "`{field}` is not a field name: field names must start with a letter or underscore and contain only letters, digits, and underscores"
        ))
    } else {
        Ok(())
    }
}

/// The value one reference names: the field of a record, or the value itself.
///
/// A field on something that is not a record, and a record named without a
/// field, are both mistakes the author should hear about at the `$` — the
/// alternative is printing a row's first column by accident.
fn field_of(value: Var, field: Option<&str>) -> Result<Var, String> {
    if let Some(field) = field {
        check_field_name(field)?;
    }
    match (value, field) {
        (Var::Record(row), Some(field)) => row.get(field).cloned().ok_or_else(|| {
            let names: Vec<&str> = row.keys().map(String::as_str).collect();
            format!(
                "is a record with no `{field}` entry (available: {})",
                names.join(", ")
            )
        }),
        (Var::Record(_), None) => {
            Err("is a record; write `$name:field` to select one field".to_string())
        }
        (value, None) => Ok(value),
        (_, Some(field)) => Err(format!("is not a record and has no `:{field}`")),
    }
}

/// The row whose `key` is `key`, out of a table.
///
/// A table read by name rather than by position: the name is a word the caller
/// already carries (`$stage`), so which row it means is the drawing's question.
/// A miss lists the keys the table does have — the same courtesy [`field_of`]
/// shows for a misspelt field, and the reason a bracket does not quietly fall
/// back to the first row.
fn named_row(value: &Var, key: &str) -> Result<Var, String> {
    let Var::Records(rows) = value else {
        return Err("is not a table; `[...]` cannot select rows from it".to_string());
    };
    let found = rows
        .iter()
        .find(|row| matches!(row.get("key"), Some(Var::Word(word) | Var::Text(word)) if word == key));
    match found {
        Some(row) => Ok(Var::Record(row.clone())),
        None => {
            let mut names: Vec<&str> = rows
                .iter()
                .filter_map(|row| match row.get("key") {
                    Some(Var::Word(word) | Var::Text(word)) => Some(word.as_str()),
                    _ => None,
                })
                .collect();
            if names.is_empty() {
                if let Some(index) = rows.iter().position(|row| row.contains_key("key"))
                {
                    return Err(format!(
                        "Row {} has a `key` that is not a word or text; rows cannot be selected by name",
                        index + 1
                    ));
                }
                return Err(
                    "This table has no `key` column; rows cannot be selected by name"
                        .to_string(),
                );
            }
            let total = names.len();
            names.truncate(8);
            let rest = if total > 8 {
                format!(" … ({total} rows total)")
            } else {
                String::new()
            };
            Err(format!(
                "Table has no row `{key}` (available: {}{rest})",
                names.join(", ")
            ))
        }
    }
}

/// A word as the DSL takes it: bare, and only what a key value may be.
///
/// A colour name and a hexadecimal colour both travel this way — `accent`,
/// `#6675942e` — which is why the check is about not breaking the statement
/// rather than about being an identifier.
fn bare(word: &str) -> Result<String, String> {
    if word.is_empty() {
        return Err("is an empty word".to_string());
    }
    if word.chars().any(|c| " \t\n;=\"()".contains(c)) {
        return Err(
            "is not a word that can be written bare (like a color name or `mono`)"
                .to_string(),
        );
    }
    Ok(word.to_string())
}

/// A string as the DSL takes it: quoted, with no escapes.
fn quoted(text: &str) -> Result<String, String> {
    // The lexer has no escapes: a quote or a newline inside the value would
    // end the string somewhere the author did not.
    if text.contains('"') {
        return Err("contains a quote; DSL strings cannot contain quotes".to_string());
    }
    if text.contains('\n') {
        return Err(
            "contains a line break; a text line must be a single line".to_string()
        );
    }
    Ok(format!("\"{text}\""))
}

/// A number a caller computed, written as itself.
///
/// The shortest decimal that reads back as the same `f64`, so the lexer gives
/// the drawing — and any label it prints — the value the caller had. [`number`]
/// keeps six places, which is enough for a length and no use at all to a number
/// that is about to be rounded to two: `0.045` sits on one side of that tie or
/// the other depending on the bits past the sixth place.
fn exact(n: f64) -> Result<String, String> {
    if !n.is_finite() {
        return Err("must be a finite number".to_string());
    }
    // `Display` for `f64` prints the shortest round-tripping decimal and never
    // an exponent, which is exactly what the lexer reads.
    let text = format!("{n}");
    Ok(if text == "-0" { "0".to_string() } else { text })
}

/// A length as the DSL writes it: plain decimal, no exponent, six places.
///
/// The lexer takes digits and one dot, so `1e-3` is not a number it can read.
/// Six places is finer than a logical pixel matters and coarse enough that a
/// coordinate computed from a division does not walk out to seventeen digits.
fn number(n: f64) -> String {
    if !n.is_finite() {
        return "0".to_string();
    }
    let text = format!("{n:.6}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    // `-0.000000` trims to `-0`, which is the same point and worse to read;
    // a value that rounded away entirely leaves nothing behind.
    if trimmed.is_empty() || trimmed == "-0" {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

/// A number as a sentence writes it: `digits` places after the point, trailing
/// zeroes dropped, and one place kept so a zero still reads `0.0` rather than
/// `0.` — which is what `fst::show` used to do in Rust.
///
/// Two places is the default because that is what a reader expects: `0.14` is a
/// reading, `0.1428571` is a number the reader has to round in their head.
/// A number at a fixed count of places, trailing zeros and all.
///
/// The counterpart of [`spell`], and the difference is the whole point: a
/// reading on a dial is `0.00`, not `0.0`, because a column of readings that
/// drops a zero per row is a column of different widths. A width is what
/// `spell` means; a dial is what this means.
pub fn placed(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return number(value);
    }
    format!("{:.*}", digits, value)
}

pub fn spell(value: f64, digits: usize) -> String {
    if !value.is_finite() {
        return number(value);
    }
    let mut text = format!("{:.*}", digits, value);
    // Keep at least one place after the point: `0.40` shortens to `0.4`, and
    // `0.00` to `0.0`.
    let keep = text.find('.').map(|dot| dot + 2).unwrap_or(text.len());
    while text.len() > keep && text.ends_with('0') {
        text.pop();
    }
    text
}

/// 图上共有几种"印法"，报错时整串说出来。
///
/// 每个名字对应一类量：`p` 是一个概率，`sci` 是一个期望次数，`si` 是一个计数，
/// `bases` 是一个以 Mb / Gb / Tb 计的量，`plain` 是一项普通测量值。这些不是内容，
/// 是"这个数印成什么样"的规则，所以归语言而不是调用方。`num`、`signed`、`tally`
/// 是三种"差额"：量出来的小数、带符号的份额、带符号的计数。`score` 与 `bits`
/// 是同一件事的两种位数：半位分与整位分。
pub const FORMATS: &str = "p/sci/si/bases/plain/num/signed/bits/score/tally";

/// 一个数按 `format=` 说的印法写出来。
///
/// 五种都比 `spell` 多知道一件事：这个数属于哪一类数量级。
///
/// - `p`：四舍五入到四位后去尾零；小于 `0.0001` 时四位会印成 `0`，那读起来
///   像"一个检验都没有"，所以改走指数（`1e-6`）。
/// - `sci`：`10^-3 ≤ |x| < 10^3` 平写，小数位按指数定（越小的数印得越细），范围外
///   `1.1e-6`。这是"一个期望次数"：`0.0034` 有三位有效数字，`1.1e-6` 不必。
/// - `si`：`1.2M`、`12k`——一个计数写短，只到千与百万。
/// - `bases`：`1.5 Tb`、`800 Mb`——按 Mb/Gb/Tb，整数不带 `.0`。
/// - `plain`：两位去尾零，整数不带点：`6`、`32.5`、`0.2`。一项测量值用它——
///   它不是 `p`，因为这里没有小到要换指数的那一类数，也不是 `spell`，因为
///   `6.0` 该读成 `6`。
/// - `num`：和 `plain` 同一件事，四位：一张表按概率加权相加出来的分数
///   （`0.0625`、`-0.5`、`0`）。两位会把这个数印成 `0.06`，而 `spell` 会把
///   整整一格（`-1`）印成 `-1.0`——它是量出来的，不是仪表读数。
/// - `signed`：三位，**符号常在**：`+0.250`、`-0.180`、`+0.000`。量出来的份额
///   用它：那个数"往哪边差"是它的一半意思，三位是份额的写法（`decimals=3` 的
///   正数没有加号，负号只在负的时候出现）。
/// - `score`：一位，**符号常在**：`+0.9`、`-2.1`、`+0.0`。一个对数几率分数用它：
///   看的是"比随机多多少"，所以符号是它的一半意思，而两位小数在这个量上没有
///   意义（分数本来就只有一位）。没有分数可印时那一格是文案里的 `-inf`，不经过
///   这里。
/// - `tally`：整数，**正号常在**：`+1`、`+0`、`-2`。一个计数之差用它："偏好哪
///   一边"比差多少更要说，而它没有小数位可留（`signed` 会把它印成 `+1.000`）。
///   零照 `{:+}` 的规矩印成 `+0`。
/// - `bits`：两位，**符号常在**：`+2.06`、`-0.26`、`+0.00`。一个以位计的分数用
///   它：一位太小、三位比它的来源更准，而符号是它的一半意思——这一列多给还是
///   少给。它与 `score` 是同一个意思的两种位数：`score` 是半位分，`bits` 是
///   整位分。
pub fn printed(value: f64, form: &str) -> String {
    match form {
        "p" => {
            if !value.is_finite() {
                return number(value);
            }
            if value < 0.0001 {
                return format!("{value:.0e}");
            }
            let text = format!("{value:.4}");
            let trimmed = text.trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() || trimmed == "-0" {
                "0".to_owned()
            } else {
                trimmed.to_owned()
            }
        }
        "plain" => {
            if !value.is_finite() {
                return number(value);
            }
            let text = format!("{value:.2}");
            let trimmed = text.trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() || trimmed == "-0" {
                "0".to_owned()
            } else {
                trimmed.to_owned()
            }
        }
        "num" => {
            if !value.is_finite() {
                return number(value);
            }
            let text = format!("{value:.4}");
            let trimmed = text.trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() || trimmed == "-0" {
                "0".to_owned()
            } else {
                trimmed.to_owned()
            }
        }
        "signed" => {
            if !value.is_finite() {
                return number(value);
            }
            let sign = if value < 0.0 { '-' } else { '+' };
            format!("{sign}{:.3}", value.abs())
        }
        "score" => {
            if !value.is_finite() {
                return number(value);
            }
            let sign = if value < 0.0 { '-' } else { '+' };
            format!("{sign}{:.1}", value.abs())
        }
        "bits" => {
            if !value.is_finite() {
                return number(value);
            }
            let sign = if value < 0.0 { '-' } else { '+' };
            format!("{sign}{:.2}", value.abs())
        }
        "tally" => {
            if !value.is_finite() {
                return number(value);
            }
            let whole = value.round();
            if whole < 0.0 {
                format!("{whole:.0}")
            } else {
                format!("+{whole:.0}")
            }
        }
        "sci" => {
            if !value.is_finite() {
                return "0".to_owned();
            }
            if value == 0.0 {
                return "0".to_owned();
            }
            let magnitude = value.abs();
            let sign = if value.is_sign_negative() { "-" } else { "" };
            let exponent = magnitude.log10().floor() as i32;
            if (-3..=2).contains(&exponent) {
                let places = (2 - exponent).max(0) as usize;
                let mut text = format!("{magnitude:.places$}");
                while text.ends_with('0') {
                    text.pop();
                }
                if text.ends_with('.') {
                    text.pop();
                }
                format!("{sign}{text}")
            } else {
                format!("{sign}{:.1}e{exponent}", magnitude / 10f64.powi(exponent))
            }
        }
        "si" => {
            if !value.is_finite() {
                return number(value);
            }
            let magnitude = value.abs();
            let sign = if value < 0.0 { "-" } else { "" };
            if magnitude >= 1_000_000.0 {
                format!("{sign}{:.1}M", magnitude / 1e6)
            } else if magnitude >= 1_000.0 {
                format!("{sign}{:.0}k", magnitude / 1e3)
            } else {
                spell(value, 0)
            }
        }
        "bases" => {
            if !value.is_finite() {
                return number(value);
            }
            let magnitude = value.abs();
            let sign = if value < 0.0 { "-" } else { "" };
            let (scaled, unit) = if magnitude >= 1e12 {
                (magnitude / 1e12, "Tb")
            } else if magnitude >= 1e9 {
                (magnitude / 1e9, "Gb")
            } else {
                (magnitude / 1e6, "Mb")
            };
            // A whole number keeps no decimal: `2 Gb`, not `2.0 Gb`.
            let text = if (scaled - scaled.round()).abs() < 1e-9 {
                format!("{:.0}", scaled.round())
            } else {
                format!("{scaled:.1}")
            };
            format!("{sign}{text} {unit}")
        }
        _ => spell(value, 2),
    }
}

/// Fills the `{name}` holes in a sentence from `vars`.
///
/// A hole is `{name}` — a number two places after the point, a text as it
/// stands — or `{name:digits}` for another count of places (`{index:0}` for a
/// whole number, `{ratio:3}` for a finer reading). A hole may also name one of
/// `FORMATS` instead of a count (`{p:p}`, `{hits:sci}`), because a sentence about
/// a p-value reads the same numbers the line beside it prints. Text values are
/// inserted as they stand: a sentence may name another sentence, and the inner
/// one is not opened a second time.
///
/// This is the same pass a `Var::Text` gets when it enters the figure, so a
/// sentence and the marks it talks about are spelled from one bag of values;
/// A caller that prints the same sentence outside a figure can call it directly.
pub fn interpolate(text: &str, vars: &Vars) -> Result<String, String> {
    if !text.contains('{') {
        return Ok(text.to_owned());
    }
    let mut out = String::with_capacity(text.len() + 16);
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            return Err("has an unclosed `{`".to_string());
        };
        let hole = &after[..close];
        let (name, spec) = match hole.split_once(':') {
            Some((name, spec)) if FORMATS.split('/').any(|known| known == spec) => {
                (name, Some(Spec::Form(spec)))
            }
            Some((name, spec)) if spec.starts_with('.') => {
                let digits: usize = spec[1..].parse().map_err(|_| {
                    format!("has a `{{{hole}}}` hole that must give a digit count or a format name ({})", FORMATS)
                })?;
                if digits > 6 {
                    return Err(format!(
                        "has a `{{{hole}}}` hole; at most six digits are allowed"
                    ));
                }
                (name, Some(Spec::Fixed(digits)))
            }
            Some((name, spec)) => {
                let digits: usize = spec.parse().map_err(|_| {
                    format!("has a `{{{hole}}}` hole that must give a digit count or a format name ({})", FORMATS)
                })?;
                if digits > 6 {
                    return Err(format!(
                        "has a `{{{hole}}}` hole; at most six digits are allowed"
                    ));
                }
                (name, Some(Spec::Digits(digits)))
            }
            None => (hole, None),
        };
        if !valid_name(name) {
            return Err(format!(
                "has a `{{{name}}}` hole that is not a variable name"
            ));
        }
        match vars.get(name) {
            Some(Var::Num(n)) => {
                if !n.is_finite() {
                    return Err(format!(
                        "has a `{{{name}}}` hole that must be a finite number"
                    ));
                }
                out.push_str(&match spec {
                    Some(Spec::Form(form)) => printed(*n, form),
                    Some(Spec::Fixed(digits)) => placed(*n, digits),
                    Some(Spec::Digits(digits)) => spell(*n, digits),
                    None => spell(*n, 2),
                });
            }
            Some(Var::Text(text)) | Some(Var::Word(text)) => out.push_str(text),
            Some(_) => {
                return Err(format!(
                    "has a `{{{name}}}` hole that holds a run; a sentence accepts only one number or one text line"
                ));
            }
            None => {
                return Err(format!(
                    "needs `{{{name}}}`, which the supplied values do not contain"
                ));
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// How a sentence's hole writes the number it names: a count of places, or one
/// of the four forms above.
enum Spec<'a> {
    /// `{x:2}` — at most this many places; trailing zeros drop.
    Digits(usize),
    /// `{x:.2}` — exactly this many; a dial reads `0.00`.
    Fixed(usize),
    Form(&'a str),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, Var)]) -> Vars {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_string(), value.clone()))
            .collect()
    }

    fn record(pairs: &[(&str, Var)]) -> Record {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_string(), value.clone()))
            .collect()
    }

    fn number_of(src: &str) -> String {
        substitute(src, &vars(&[("n", Var::Num(12.0))])).expect("bound")
    }

    #[test]
    fn a_number_loses_its_trailing_zeroes() {
        assert_eq!(number_of("size=$n;"), "size=12;");
        assert_eq!(number(0.5), "0.5");
        assert_eq!(number(-0.25), "-0.25");
        // `-0.000000` would trim to `-0`, which is the same point and reads
        // like a mistake.
        assert_eq!(number(-1e-9), "0");
        // No exponent: the lexer takes digits and one dot only.
        assert!(!number(0.000001).contains('e'));
    }

    #[test]
    fn a_variable_is_written_as_the_number_it_holds() {
        // 0.8 − 0.1 − 0.6 is 0.10000000000000003, not 0.1. Six places would
        // print `0.1`, and a label rounded from that would be rounding a
        // different number than the one the figure computed.
        let n = 0.8 - 0.1 - 0.6;
        let out = substitute("size=$n;", &vars(&[("n", Var::Num(n))])).expect("bound");
        assert_eq!(out, format!("size={n};"));
        assert_ne!(out, "size=0.1;");
        // A value that round-trips already is left short: a coordinate stays a
        // coordinate.
        assert_eq!(number_of("size=$n;"), "size=12;");
    }

    #[test]
    fn a_number_that_is_not_a_number_prints_nothing_useful() {
        assert!(exact(f64::INFINITY).is_err());
        assert!(exact(f64::NAN).is_err());
    }

    #[test]
    fn numbers_fill_the_two_halves_of_a_coordinate() {
        let out = substitute(
            "line ($x, $y) ($x, $y);",
            &vars(&[("x", Var::Num(-4.0)), ("y", Var::Num(2.5))]),
        )
        .expect("bound");
        assert_eq!(out, "line (-4, 2.5) (-4, 2.5);");
    }

    /// A point goes where a whole coordinate goes — `circle $at r=3` — which
    /// is the shape a caller's layout hands over: one Vec2 per landmark.
    #[test]
    fn a_point_fills_a_whole_coordinate() {
        let out = substitute("circle $at r=3;", &vars(&[("at", Var::Point(1.5, 2.0))]))
            .expect("bound");
        assert_eq!(out, "circle (1.5, 2) r=3;");
    }

    #[test]
    fn a_text_variable_arrives_already_quoted() {
        let out = substitute(
            "text (0, 0) $name anchor=w;",
            &vars(&[("name", Var::Text("偶然命中".to_string()))]),
        )
        .expect("bound");
        assert_eq!(out, "text (0, 0) \"偶然命中\" anchor=w;");
    }

    /// `item` 的第二个参数是一条算式，不只是一个数：那一行常常是某个数已经
    /// 指着的行（光标下那一行、它后面那一行），让调用方再交一份"只有这一行的
    /// 列"就是把同一个判据写两遍。
    #[test]
    fn an_item_is_named_by_a_number_the_figure_computes() {
        let rows = Var::Records(vec![
            record(&[("text", Var::Text("甲".to_string()))]),
            record(&[("text", Var::Text("乙".to_string()))]),
        ]);
        let out = substitute(
            "let at = $( $n - 1 );\nlet row = item( $rows, $at );\ntext (0, 0) $row:text;",
            &vars(&[("rows", rows), ("n", Var::Num(2.0))]),
        )
        .expect("bound");
        assert!(out.contains("\"乙\""), "{out}");
    }

    /// 越界说哪一列、要第几项；参数不是数，说它要一个数。
    #[test]
    fn an_item_says_what_it_could_not_find() {
        let rows =
            vars(&[("rows", Var::Records(vec![record(&[("k", Var::Num(1.0))])]))]);
        let found =
            substitute("let row = item( $rows, 3 );", &rows).expect_err("out of range");
        assert!(found[0].msg.contains("has no item 4"), "{found:?}");

        let found = substitute("let row = item( $rows, $missing );", &rows)
            .expect_err("no such name");
        assert!(found[0].msg.contains("second argument"), "{found:?}");
    }

    /// `$表[$词]:字段`：按名字取行。名字常常是调用方已经算出来的词（阶段名），
    /// 所以整张表交过来、由图说读哪一行，而不是调用方把那一行先挑好。
    #[test]
    fn a_bracket_picks_the_row_its_name_names() {
        let rows = || {
            Var::Records(vec![
                record(&[
                    ("key", Var::Word("ask".to_string())),
                    ("nar", Var::Text("问".to_string())),
                ]),
                record(&[
                    ("key", Var::Word("walk".to_string())),
                    ("nar", Var::Text("走".to_string())),
                ]),
            ])
        };
        let out = substitute(
            "text (0, 0) $says[$stage]:nar;",
            &vars(&[("says", rows()), ("stage", Var::Word("walk".to_string()))]),
        )
        .expect("bound");
        assert!(out.contains("\"走\""), "{out}");

        // 裸词也一样：名字已经是字面的时候不必绕一个变量。
        let out = substitute("text (0, 0) $says[walk]:nar;", &vars(&[("says", rows())]))
            .expect("bound");
        assert!(out.contains("\"走\""), "{out}");
    }

    /// 表里的键可以在按行复制时取当前行：一张表的 `name` 指的是另一张表的行。
    #[test]
    fn a_bracket_reads_the_key_of_the_row_it_is_on() {
        let keys = || {
            Var::Records(vec![
                record(&[("name", Var::Word("one".to_string()))]),
                record(&[("name", Var::Word("two".to_string()))]),
            ])
        };
        let lines = || {
            Var::Records(vec![
                record(&[
                    ("key", Var::Word("one".to_string())),
                    ("text", Var::Text("第一行".to_string())),
                ]),
                record(&[
                    ("key", Var::Word("two".to_string())),
                    ("text", Var::Text("第二行".to_string())),
                ]),
            ])
        };
        let out = substitute(
            "text (0, $ys) $lines[$keys:name]:text for 2;",
            &vars(&[
                ("keys", keys()),
                ("lines", lines()),
                ("ys", Var::Nums(vec![10.0, 20.0])),
            ]),
        )
        .expect("bound");
        // 每一份问的是它自己那一行，而不是第一行两次。
        assert!(out.contains("\"第一行\""), "{out}");
        assert!(out.contains("\"第二行\""), "{out}");
        assert_eq!(out.matches("text").count(), 2, "{out}");

        // 字段名拼错：报出来的是这一行有哪些字段，不是一个空键。
        let found = substitute(
            "text (0, $ys) $lines[$keys:nam]:text for 2;",
            &vars(&[
                ("keys", keys()),
                ("lines", lines()),
                ("ys", Var::Nums(vec![10.0, 20.0])),
            ]),
        )
        .expect_err("no field");
        assert!(found[0].msg.contains("name"), "{found:?}");
    }

    /// 按名字取行而没有这一行：说表里有哪些名字，不悄悄退回第一行。
    #[test]
    fn a_bracket_says_which_rows_the_table_has() {
        let rows = vars(&[(
            "says",
            Var::Records(vec![record(&[
                ("key", Var::Word("ask".to_string())),
                ("nar", Var::Text("问".to_string())),
            ])]),
        )]);
        let found =
            substitute("text (0, 0) $says[walk]:nar;", &rows).expect_err("no row");
        assert!(found[0].msg.contains("ask"), "{found:?}");
    }

    /// The point of a run: one statement, one mark per datum. Written as a
    /// loop it would be a picture assembled by a program.
    #[test]
    fn a_run_repeats_the_statement_once_per_element() {
        let out = substitute(
            "rect $a $b fill=accent;",
            &vars(&[
                ("a", Var::Points(vec![(0.0, 0.0), (1.0, 0.0)])),
                ("b", Var::Points(vec![(0.0, 2.0), (1.0, 3.0)])),
            ]),
        )
        .expect("bound");
        assert_eq!(
            out,
            "rect (0, 0) (0, 2) fill=accent; rect (1, 0) (1, 3) fill=accent;"
        );
    }

    /// A scalar in a repeated statement is the same in every copy — the bar's
    /// width and the plot's floor are not per-bar facts.
    #[test]
    fn a_scalar_is_repeated_unchanged_inside_a_run() {
        let out = substitute(
            "line ($x, $base) ($x, $top) width=$w;",
            &vars(&[
                ("x", Var::Nums(vec![1.0, 2.0])),
                ("base", Var::Num(0.0)),
                ("top", Var::Num(5.0)),
                ("w", Var::Num(1.4)),
            ]),
        )
        .expect("bound");
        assert_eq!(
            out,
            "line (1, 0) (1, 5) width=1.4; line (2, 0) (2, 5) width=1.4;"
        );
    }

    /// A table row: several values that are one datum. Reading them by field
    /// keeps the row together — a caller builds one row, not six lists that must
    /// line up — and a statement says which column it wants.
    #[test]
    fn a_record_column_reads_one_field_per_copy() {
        let rows = vec![
            record(&[
                ("p1", Var::Num(0.8)),
                ("name", Var::Text("L01".to_string())),
            ]),
            record(&[
                ("p1", Var::Num(0.4)),
                ("name", Var::Text("L02".to_string())),
            ]),
        ];
        let out = substitute(
            "text ($x, 0) $loci:name; rect (0, 0) ($( $x * $loci:p1 ), 1);",
            &vars(&[("loci", Var::Records(rows)), ("x", Var::Num(10.0))]),
        )
        .expect("bound");
        assert_eq!(
            out,
            "text (10, 0) \"L01\"; text (10, 0) \"L02\"; \
             rect (0, 0) (8, 1); rect (0, 0) (4, 1);"
        );
    }

    #[test]
    fn a_row_is_not_a_value_a_slot_can_take() {
        let rows = vec![record(&[("p1", Var::Num(0.8))])];
        let whole =
            substitute("rect $loci (1, 1);", &vars(&[("loci", Var::Records(rows))]))
                .expect_err("a record is several values");
        assert!(whole[0].msg.contains("is a record"), "{}", whole[0].msg);

        let missing = substitute(
            "rect (0, 0) ($( $loci:p9 ), 1);",
            &vars(&[("loci", Var::Records(vec![record(&[("p1", Var::Num(0.8))])]))]),
        )
        .expect_err("no such field");
        assert!(missing[0].msg.contains("p9"), "{}", missing[0].msg);
        assert!(missing[0].msg.contains("p1"), "{}", missing[0].msg);

        let scalar =
            substitute("rect (0, 0) ($x:p1, 1);", &vars(&[("x", Var::Num(1.0))]))
                .expect_err("a number has no fields");
        assert!(
            scalar[0].msg.contains("is not a record"),
            "{}",
            scalar[0].msg
        );
    }

    /// A run of words is how a chart colours its own bars: the classification
    /// is the caller's, the colour is the file's.
    #[test]
    fn a_run_of_words_fills_the_same_slot_each_time() {
        let out = substitute(
            "text $at \"x\" color=$tint;",
            &vars(&[
                ("at", Var::Points(vec![(0.0, 0.0), (1.0, 1.0)])),
                (
                    "tint",
                    Var::Words(vec!["accent".to_string(), "warm".to_string()]),
                ),
            ]),
        )
        .expect("bound");
        assert_eq!(
            out,
            "text (0, 0) \"x\" color=accent; text (1, 1) \"x\" color=warm;"
        );
    }

    #[test]
    fn two_runs_of_different_lengths_are_refused() {
        let diags = substitute(
            "rect $a $b;",
            &vars(&[
                ("a", Var::Points(vec![(0.0, 0.0), (1.0, 0.0)])),
                ("b", Var::Points(vec![(0.0, 2.0)])),
            ]),
        )
        .expect_err("lengths disagree");
        assert_eq!(diags.len(), 1);
        assert!(diags[0].msg.contains("same length"), "{}", diags[0].msg);
    }

    /// The comment above a repeated statement stays where the author put it,
    /// and the copies stay on the line the statement starts on — that line is
    /// what a diagnostic names.
    #[test]
    fn a_comment_is_printed_once_and_the_copies_stay_on_their_line() {
        let src = "// three columns\nline ($x, 0) ($x, 1);\n";
        let out = substitute(src, &vars(&[("x", Var::Nums(vec![1.0, 2.0, 3.0]))]))
            .expect("bound");
        assert_eq!(
            out,
            "// three columns\nline (1, 0) (1, 1); line (2, 0) (2, 1); line (3, 0) (3, 1);\n"
        );
        assert_eq!(out.lines().count(), src.lines().count());
    }

    /// A run is not a slot type: it copies the whole statement, so a run of
    /// radii is a run of concentric circles. That is a scatter plot's shape as
    /// much as a bar chart's, and it is the caller's job to give a run of the
    /// right length, not the language's to guess.
    #[test]
    fn a_run_of_radii_is_a_run_of_concentric_circles() {
        let out = substitute(
            "circle (0, 0) r=$n;",
            &vars(&[("n", Var::Nums(vec![1.0, 2.0]))]),
        )
        .expect("bound");
        assert_eq!(out, "circle (0, 0) r=1; circle (0, 0) r=2;");
    }

    #[test]
    fn a_word_arrives_without_quotes() {
        let out = substitute(
            "rect (0, 0) (1, 1) fill=$c;",
            &vars(&[("c", Var::Word("accent".to_string()))]),
        )
        .expect("bound");
        assert_eq!(out, "rect (0, 0) (1, 1) fill=accent;");
    }

    #[test]
    fn a_dollar_inside_a_string_is_a_price() {
        let src = "text (0, 0) \"$10\";";
        assert_eq!(substitute(src, &Vars::new()).expect("nothing to bind"), src);
    }

    /// 字体的数跟着语言来（§2.12）：图不必被交一个度量，也不许自己再定一次。
    ///
    /// 这一条守的是"一个度量一处定义"——`0.335` 抄进文件时，换字体不会跟着走；而
    /// `$mono_half` 读的是渲染端也读的那张表。
    #[test]
    fn the_fonts_numbers_come_with_the_language() {
        let src = "text (0, $( $mono_half * 12 )) \"x\" mono;";
        let out = substitute(src, &Vars::new()).expect("the metric is bound");
        assert_eq!(out, "text (0, 4.02) \"x\" mono;");

        let shadow = substitute("let mono_half = 0.335;", &Vars::new())
            .expect_err("not the file's");
        assert!(
            shadow[0].msg.contains("already defined earlier"),
            "{}",
            shadow[0].msg
        );

        // 调用方可以顶掉一个——这是测试钉住一个度量的方式，也是唯一的正经理由。
        let pinned =
            substitute(src, &vars(&[("mono_half", Var::Num(1.0))])).expect("bound");
        assert_eq!(pinned, "text (0, 12) \"x\" mono;");
    }

    #[test]
    fn a_dollar_inside_a_comment_is_a_comment() {
        let src = "line (0, 0) (1, 1); // $n is left for later\n";
        assert_eq!(substitute(src, &Vars::new()).expect("nothing to bind"), src);
    }

    /// A misspelt name is the mistake an author actually makes, and the
    /// message should say which name is close instead of only that this one is
    /// unknown.
    #[test]
    fn an_unbound_variable_points_at_its_line_and_suggests_a_name() {
        let diags = substitute(
            "line (0, 0) (1, 1);\ntext ($tick_x, 0) \"16\";\n",
            &vars(&[("tick_xy", Var::Num(1.0))]),
        )
        .expect_err("unbound");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].line, 2);
        assert_eq!(diags[0].col, 7);
        assert!(diags[0].msg.contains("tick_x"), "{}", diags[0].msg);
        assert!(diags[0].msg.contains("tick_xy"), "{}", diags[0].msg);
    }

    #[test]
    fn a_bare_dollar_says_what_it_needs() {
        let diags = substitute("line ($, 0) (1, 1);", &Vars::new()).expect_err("bare");
        assert!(
            diags[0].msg.contains("followed by a name"),
            "{}",
            diags[0].msg
        );
    }

    #[test]
    fn a_quote_in_a_text_variable_is_refused_rather_than_escaped() {
        let diags = substitute(
            "text (0, 0) $t;",
            &vars(&[("t", Var::Text("a \"quote\"".to_string()))]),
        )
        .expect_err("no escapes in the language");
        assert!(diags[0].msg.contains("quote"), "{}", diags[0].msg);
    }

    #[test]
    fn every_missing_name_is_reported_in_one_pass() {
        let diags = substitute("line ($a, 0) ($b, 0);", &Vars::new()).expect_err("two");
        assert_eq!(diags.len(), 2);
    }

    /// Two places is the default because that is what a reader expects; the
    /// point's last zero stays so a zero reads `0.0` and not `0.`.
    #[test]
    fn a_sentence_spells_a_number_the_way_the_figure_has() {
        assert_eq!(spell(0.14, 2), "0.14");
        assert_eq!(spell(0.4, 2), "0.4");
        assert_eq!(spell(0.0, 2), "0.0");
        assert_eq!(spell(3.0, 2), "3.0");
        assert_eq!(spell(10.0, 2), "10.0");
        assert_eq!(spell(0.1869, 2), "0.19");
        assert_eq!(spell(12.0, 0), "12");
        assert_eq!(spell(0.1869, 0), "0");
        assert_eq!(spell(0.1869, 3), "0.187");
    }

    /// The sentence and the drawing read one bag: the sentence carries the
    /// holes, the bag carries the numbers.
    #[test]
    fn a_text_value_has_its_holes_filled_from_the_same_bag() {
        let out = substitute(
            "text (0, 0) $line size=20;",
            &vars(&[
                (
                    "line",
                    Var::Text("第 {index:0} 个位点：差 {gap}".to_string()),
                ),
                ("index", Var::Num(3.0)),
                ("gap", Var::Num(0.08)),
            ]),
        )
        .expect("bound");
        assert_eq!(out, "text (0, 0) \"第 3 个位点：差 0.08\" size=20;");
    }

    /// A sentence may name another sentence — the report's last line names
    /// one of four verdicts — and the inner one is not opened again.
    #[test]
    fn a_hole_may_hold_a_sentence_that_has_no_holes_of_its_own() {
        let out = interpolate(
            "{ratio} 走完 {share:0}%：{verdict}",
            &vars(&[
                ("ratio", Var::Num(0.14)),
                ("share", Var::Num(34.0)),
                ("verdict", Var::Text("有一部分分化".to_string())),
            ]),
        )
        .expect("filled");
        assert_eq!(out, "0.14 走完 34%：有一部分分化");
    }

    /// A hole naming a column, or naming nothing, is a mistake the author
    /// should hear about where they wrote the `$`.
    #[test]
    fn a_hole_that_cannot_be_filled_is_reported_where_the_sentence_enters() {
        let missing = substitute(
            "text (0, 0) $line;",
            &vars(&[("line", Var::Text("{gap}".to_string()))]),
        )
        .expect_err("no value");
        assert!(missing[0].msg.contains("gap"), "{}", missing[0].msg);

        let column = substitute(
            "text (0, 0) $line;",
            &vars(&[
                ("line", Var::Text("{gap}".to_string())),
                ("gap", Var::Nums(vec![0.1, 0.2])),
            ]),
        )
        .expect_err("a column is not one number");
        assert!(column[0].msg.contains("holds a run"), "{}", column[0].msg);
    }

    #[test]
    fn a_hole_asks_for_a_whole_number_with_a_zero() {
        let diags = interpolate("{gap:x}", &vars(&[("gap", Var::Num(0.5))]))
            .expect_err("not a count of places");
        assert!(diags.contains("digit count"), "{diags}");
        let too_fine = interpolate("{gap:7}", &vars(&[("gap", Var::Num(0.5))]))
            .expect_err("finer than a figure");
        assert!(too_fine.contains("six digits"), "{too_fine}");
    }

    /// 一句话里的数与它旁边那一行印法相同：p 值句读 `{p:p}`，计数句读 `{n:si}`。
    #[test]
    fn a_hole_may_name_one_of_the_forms() {
        let bag = vars(&[
            ("p", Var::Num(0.00002)),
            ("flat", Var::Num(0.0025)),
            ("hits", Var::Num(0.003361)),
            ("n", Var::Num(1234567.0)),
            ("n_neg", Var::Num(-1234567.0)),
            ("db", Var::Num(1.5e12)),
            ("db_neg", Var::Num(-1.5e12)),
            ("weight", Var::Num(6.0)),
            ("share", Var::Num(32.5)),
        ]);
        assert_eq!(
            interpolate("{p:p} · {flat:p} · {hits:sci} · {n:si} · {db:bases}", &bag)
                .unwrap(),
            "2e-5 · 0.0025 · 0.00336 · 1.2M · 1.5 Tb"
        );
        assert_eq!(
            interpolate("{n_neg:si} · {db_neg:bases}", &bag).unwrap(),
            "-1.2M · -1.5 Tb"
        );
        // 卡片那一类：整数不带点，半格留着。
        assert_eq!(
            interpolate("{weight:plain} · {share:plain}", &bag).unwrap(),
            "6 · 32.5"
        );
        // 印法名与位数的位置是同一个，写错一个要说清楚两种都收。
        let wrong = interpolate("{p:percent}", &bag).expect_err("no such form");
        assert!(wrong.contains("format name"), "{wrong}");
    }

    /// 一句话里的数也有两种读法：`{x:2}` 是最多两位（0.5 印 `0.5`），
    /// `{x:.2}` 是就两位（0.5 印 `0.50`）。账本那句与表盘那一列用同一个说法。
    /// 句子里的差额：`{d:signed}` 与图里的 `format=signed` 同一个出口。
    #[test]
    fn a_hole_can_keep_its_sign() {
        let bag = vars(&[("d", Var::Num(-0.18)), ("z", Var::Num(0.0))]);
        assert_eq!(interpolate("D = {d:signed}", &bag).unwrap(), "D = -0.180");
        assert_eq!(interpolate("D = {z:signed}", &bag).unwrap(), "D = +0.000");
    }

    /// 一个对数几率分数：一位、符号常在——`0` 是"与随机一样"，不是"没数到"。
    #[test]
    fn a_score_keeps_one_place_and_says_minus_infinity() {
        let bag = vars(&[
            ("up", Var::Num(0.94)),
            ("down", Var::Num(-2.1)),
            ("flat", Var::Num(0.0)),
        ]);
        assert_eq!(interpolate("{up:score}", &bag).unwrap(), "+0.9");
        assert_eq!(interpolate("{down:score}", &bag).unwrap(), "-2.1");
        assert_eq!(interpolate("{flat:score}", &bag).unwrap(), "+0.0");
    }

    /// 一个整位分：两位、符号常在。它的来源只到百分之一位，第三位
    /// 永远是 0——`signed` 会把每一格印成 `+2.060`。
    #[test]
    fn a_bit_score_keeps_two_places_and_its_sign() {
        let bag = vars(&[
            ("top", Var::Num(2.06)),
            ("miss", Var::Num(-0.26)),
            ("lev", Var::Num(0.0)),
        ]);
        assert_eq!(interpolate("{top:bits}", &bag).unwrap(), "+2.06");
        assert_eq!(interpolate("{miss:bits}", &bag).unwrap(), "-0.26");
        // 零是"这一列四票都不给这个字母"，不是"没量到"：它照样带正号。
        assert_eq!(interpolate("{lev:bits}", &bag).unwrap(), "+0.00");
    }

    /// 一句话里的数也有两种读法：`{x:2}` 是最多两位（0.5 印 `0.5`），
    /// `{x:.2}` 是就两位（0.5 印 `0.50`）。账本那句与表盘那一列用同一个说法。
    #[test]
    fn a_hole_can_keep_its_places_the_way_a_dial_does() {
        let bag = vars(&[
            ("half", Var::Num(0.5)),
            ("one", Var::Num(1.0)),
            ("third", Var::Num(0.3333)),
        ]);
        assert_eq!(
            interpolate("{half:2} · {half:.2}", &bag).unwrap(),
            "0.5 · 0.50"
        );
        assert_eq!(
            interpolate("{one:2} · {one:.2}", &bag).unwrap(),
            "1.0 · 1.00"
        );
        assert_eq!(
            interpolate("{third:.3} · {third:3}", &bag).unwrap(),
            "0.333 · 0.333"
        );
        // `.` 后面只能跟位数：写个别的字，两种写法都要在报错里点名。
        let diags = interpolate("{half:.x}", &bag).expect_err("not a count of places");
        assert!(
            diags.contains("digit count") && diags.contains("format name"),
            "{diags}"
        );
        let too_fine = interpolate("{half:.7}", &bag).expect_err("finer than a figure");
        assert!(too_fine.contains("six digits"), "{too_fine}");
    }

    /// 一页自己定的数能从编译结果里读回来：`let` 是版面做的决定，读它的人
    /// 不该再抄一份。
    #[test]
    fn a_page_hands_back_the_numbers_it_defined() {
        let (text, lets) = substitute_lets(
            "let half = $( $w * 0.5 );\nrect (0, 0) (1, $half);",
            &vars(&[("w", Var::Num(80.0))]),
        )
        .expect("bound");
        // `let` 那一行留一个空行占位（诊断要按原行号指），所以两头去空白。
        assert_eq!(text.trim(), "rect (0, 0) (1, 40);");
        assert_eq!(lets.get("half"), Some(&Var::Num(40.0)));
        // 一摞数也是一条 `let`，读回来还是那一摞。
        let (_, lets) = substitute_lets("let row = $( $i * 2 ) for 3;", &Vars::new())
            .expect("a run of three");
        assert_eq!(lets.get("row"), Some(&Var::Nums(vec![2.0, 4.0, 6.0])));
    }

    /// 交出去的那袋数不是这一页写的，读回来不该有它们；字体的五个度量也一样
    /// ——问"这一页决定了什么"，不能听见自己刚才说的话。
    #[test]
    fn the_bag_and_the_font_are_not_the_page_s_own_numbers() {
        let (_, lets) = substitute_lets(
            "let half = $( $ui_half * 2 );",
            &vars(&[("w", Var::Num(80.0))]),
        )
        .expect("the metric is bound");
        assert_eq!(
            lets.get("half"),
            Some(&Var::Num(f64::from(
                crate::font::Face::Ui.half(Font::builtin()) * 2.0,
            )))
        );
        assert!(
            !lets.contains_key("w"),
            "the caller's bag is not the page's"
        );
        assert!(!lets.contains_key("ui_half"));
    }
}
