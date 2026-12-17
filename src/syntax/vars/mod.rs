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

mod bind;
mod columns;
mod each;
mod expand;
mod format;
mod scan;
mod value;

pub use format::{FORMATS, interpolate, placed, printed, spell};
pub use value::{Record, Var, Vars, font_vars, font_vars_of, record};

use crate::ast::Diag;
use crate::font::Font;
use bind::bind;
use each::{block_bounds, each, loop_depth};
use expand::expand;
use scan::{begins_with_each, head, split};

type SourcePos = (u32, u32);
pub(crate) type Expansion = (
    String,
    Vars,
    Vec<u32>,
    Vec<Option<Vec<SourcePos>>>,
    Vec<Option<usize>>,
);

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

/// The name whose value is which copy of a statement this is, from one.
///
/// Reserved: a caller cannot bind it, and a statement that mentions it is never
/// taken for one that runs.
const COPY: &str = "i";

#[cfg(test)]
mod tests;
