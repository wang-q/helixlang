//! LaTeX fragments in drawing labels. Formula ranges refer to the evaluated
//! string. Only the compiler hands these ranges to the mathematical parser.

use crate::ir::{Anchor, layout::table::Column};
use std::ops::Range;

type Result<T> = std::result::Result<T, (usize, String)>;

#[derive(Debug, PartialEq)]
pub struct Fragment {
    source: String,
    parts: Vec<Part>,
}

impl Fragment {
    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn parts(&self) -> &[Part] {
        &self.parts
    }
}

/// A font change scoped to one group, applied to the caller's text font.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontChange {
    Bold,
    Medium,
    Italic,
    Upright,
    Emphasis,
    Normal,
    Family(crate::Face),
}

/// Baseline of an inline table or paragraph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Baseline {
    Top,
    Center,
    Bottom,
}

#[derive(Debug, PartialEq)]
pub enum Part {
    Text(String),
    Math(Range<usize>),
    Styled(FontChange, Vec<Part>),
    Mbox(Vec<Part>),
    List {
        numbered: bool,
        items: Vec<Vec<Part>>,
    },
    Tabular {
        columns: Vec<Column>,
        rows: Vec<TableRow>,
        /// Solid rules before each row, followed by the bottom boundary.
        rules: Vec<usize>,
        baseline: Baseline,
    },
    Parbox {
        baseline: Baseline,
        width: f32,
        body: Vec<Part>,
    },
    /// Forced line break, with extra space in em after the line.
    Break(f32),
    Paragraph,
}

#[derive(Debug, PartialEq)]
pub struct TableRow {
    pub cells: Vec<Vec<Part>>,
    pub gap: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Context {
    Text,
    Cell,
    List,
}

/// Read one fragment. Error positions are zero-based UTF-8 byte offsets.
pub fn parse(source: &str) -> Result<Fragment> {
    let mut parser = Parser {
        source,
        pos: 0,
        remaining: 4096,
    };
    if source.len() > 65_536 {
        return parser.error(0, "input limit of 65536 bytes exceeded");
    }
    let parts = parser.sequence(0, Context::Text)?;
    if parser.pos != source.len() {
        return parser.error(parser.pos, "unexpected closing brace");
    }
    Ok(Fragment {
        source: source.into(),
        parts,
    })
}

struct Parser<'a> {
    source: &'a str,
    pos: usize,
    remaining: usize,
}

impl<'a> Parser<'a> {
    fn error<T>(&self, at: usize, msg: impl std::fmt::Display) -> Result<T> {
        Err((at, format!("LaTeX fragment at byte {at}: {msg}")))
    }

    fn rest(&self) -> &'a str {
        &self.source[self.pos..]
    }

    fn take(&mut self, prefix: &str) -> bool {
        if !self.rest().starts_with(prefix) {
            return false;
        }
        self.pos += prefix.len();
        true
    }

    fn next(&mut self) -> Option<char> {
        let c = self.rest().chars().next()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn comment(&mut self) {
        let s = self.rest();
        self.pos += s.find('\n').map_or(s.len(), |n| n + 1);
        // The newline and indentation following a comment produce no glue.
        self.pos = self.source.len() - self.rest().trim_start_matches([' ', '\t']).len();
    }

    fn spaces(&mut self) {
        loop {
            self.pos = self.source.len()
                - self
                    .rest()
                    .trim_start_matches([' ', '\t', '\n', '\r'])
                    .len();
            if !self.take("%") {
                break;
            }
            self.comment();
        }
    }

    // The initial backslash has already been consumed.
    fn control(&mut self) -> Result<&'a str> {
        let start = self.pos;
        let n = self
            .rest()
            .bytes()
            .take_while(|b| b.is_ascii_alphabetic() || *b == b'@')
            .count();
        if n > 0 {
            self.pos += n;
        } else if self.next().is_none() {
            return self.error(start - 1, "expected a command after the backslash");
        }
        Ok(&self.source[start..self.pos])
    }

    fn group(&mut self, start: usize, depth: usize) -> Result<Vec<Part>> {
        self.spaces();
        if !self.take("{") {
            return self.error(start, "expected a braced text argument");
        }
        let body = self.sequence(depth + 1, Context::Text)?;
        if !self.take("}") {
            return self.error(start, "unclosed text group");
        }
        Ok(body)
    }

    fn formula(&mut self, start: usize, delimiter: &str) -> Result<Part> {
        let body = self.pos;
        let mut groups = 0usize;
        let mut has_content = false;
        while !self.rest().is_empty() {
            let at = self.pos;
            if groups == 0 && self.take(delimiter) {
                if !has_content {
                    return self.error(start, "expected a nonempty inline formula");
                }
                return Ok(Part::Math(body..at));
            }
            let ch = self.next().unwrap();
            has_content |= ch != '%' && !ch.is_whitespace();
            match ch {
                '%' => self.comment(),
                '\\' => {
                    if matches!(self.control()?, "(" | ")" | "[" | "]") {
                        return self.error(at, "unexpected formula delimiter");
                    }
                }
                '{' => groups += 1,
                '}' if groups > 0 => groups -= 1,
                '}' => {
                    return self.error(at, "unexpected closing brace in inline formula");
                }
                '$' if groups == 0 => {
                    return self.error(at, "unexpected dollar in inline formula");
                }
                _ => {}
            }
        }
        self.error(
            start,
            format!("expected closing {delimiter} for inline formula"),
        )
    }

    fn charge(&mut self, at: usize) -> Result<()> {
        if self.remaining == 0 {
            return self.error(at, "fragment work limit exceeded");
        }
        self.remaining -= 1;
        Ok(())
    }

    fn braced(&mut self, start: usize) -> Result<&'a str> {
        self.spaces();
        if !self.take("{") {
            return self.error(start, "expected a braced argument");
        }
        self.through('}')
    }

    fn through(&mut self, delimiter: char) -> Result<&'a str> {
        let Some(n) = self.rest().find(delimiter) else {
            return self.error(self.pos, format!("expected closing {delimiter}"));
        };
        let text = &self.rest()[..n];
        self.pos += n + 1;
        Ok(text)
    }

    fn alignment(&mut self) -> Result<Baseline> {
        self.spaces();
        if !self.take("[") {
            return Ok(Baseline::Center);
        }
        let at = self.pos;
        match self.through(']')? {
            "t" => Ok(Baseline::Top),
            "b" => Ok(Baseline::Bottom),
            "c" => Ok(Baseline::Center),
            _ => self.error(at, "expected t, c or b for the baseline"),
        }
    }

    // As in formulas, dimensions are relative to the nominal 10 pt body size.
    fn length(&self, start: usize, text: &str) -> Result<f32> {
        let trimmed = text.trim();
        let (number, unit) = trimmed.split_at(
            trimmed
                .find(|c: char| c.is_ascii_alphabetic())
                .unwrap_or(trimmed.len()),
        );
        let value = number
            .trim_end()
            .parse::<f32>()
            .ok()
            .filter(|n| n.is_finite());
        let scale = match unit {
            "em" => 1.,
            "pt" => 0.1,
            "bp" => 0.100375,
            "mm" => 72.27 / 254.,
            "cm" => 72.27 / 25.4,
            "in" => 7.227,
            _ => {
                return self
                    .error(start, "expected a length in em, pt, bp, mm, cm or in");
            }
        };
        match value {
            Some(v) if (v * scale).is_finite() => Ok(v * scale),
            _ => self.error(start, "expected a finite length"),
        }
    }

    fn row_gap(&mut self) -> Result<f32> {
        self.spaces();
        if !self.take("[") {
            return Ok(0.);
        }
        let at = self.pos;
        let length = self.through(']')?;
        self.length(at, length)
    }

    fn starts_command(&self, name: &str) -> bool {
        self.rest().strip_prefix(name).is_some_and(|tail| {
            !tail.starts_with(|c: char| c.is_ascii_alphabetic() || c == '@')
        })
    }

    fn end_environment(&mut self, name: &str, start: usize) -> Result<()> {
        let at = self.pos;
        if !self.take(r"\end") {
            return self.error(start, format!("unclosed {name} environment"));
        }
        let found = self.braced(at)?;
        if found != name {
            return self.error(at, format!("expected end of {name}, found {found}"));
        }
        Ok(())
    }

    fn rules(&mut self) -> Result<usize> {
        let mut lines = 0;
        self.spaces();
        while self.starts_command(r"\hline") {
            self.charge(self.pos)?;
            self.pos += r"\hline".len();
            lines += 1;
            self.spaces();
        }
        Ok(lines)
    }

    fn list(&mut self, start: usize, depth: usize, name: &str) -> Result<Part> {
        let mut items = Vec::new();
        self.spaces();
        while self.starts_command(r"\item") {
            let at = self.pos;
            self.charge(at)?;
            self.pos += r"\item".len();
            self.spaces();
            if self.rest().starts_with('[') {
                return self.error(self.pos, "custom item labels are not supported");
            }
            let body = self.sequence(depth + 1, Context::List)?;
            if body.is_empty() {
                return self.error(at, "expected content after list item");
            }
            items.push(body);
        }
        if items.is_empty() {
            return self.error(self.pos, r"expected \item inside the list");
        }
        self.end_environment(name, start)?;
        Ok(Part::List {
            numbered: name == "enumerate",
            items,
        })
    }

    fn table(&mut self, start: usize, depth: usize) -> Result<Part> {
        let baseline = self.alignment()?;
        self.spaces();
        if !self.take("{") {
            return self.error(start, "expected tabular columns in braces");
        }
        let mut columns = Vec::new();
        let mut count = 0;
        loop {
            self.spaces();
            let at = self.pos;
            let anchor = match self.next() {
                Some('}') => break,
                Some('l') => Anchor::West,
                Some('r') => Anchor::East,
                Some('c') => Anchor::Center,
                Some('|') => {
                    self.charge(at)?;
                    columns.push(Column::Rule { dashed: false });
                    continue;
                }
                _ => return self.error(at, "expected l, c, r or | in tabular columns"),
            };
            self.charge(at)?;
            count += 1;
            columns.push(Column::Cell {
                anchor,
                before: None,
                after: None,
            });
        }
        if count == 0 {
            return self.error(start, "expected at least one tabular column");
        }
        let mut rows = Vec::new();
        let mut rules = vec![self.rules()?];
        while !self.starts_command(r"\end") {
            if self.rest().is_empty() {
                return self.error(start, "unclosed tabular environment");
            }
            self.charge(self.pos)?;
            let mut cells = Vec::new();
            loop {
                self.charge(self.pos)?;
                cells.push(self.sequence(depth + 1, Context::Cell)?);
                if !self.take("&") {
                    break;
                }
                if cells.len() >= count {
                    return self.error(self.pos - 1, "too many cells in tabular row");
                }
            }
            let gap = if self.take(r"\\") {
                self.row_gap()?
            } else if self.starts_command(r"\end") {
                0.
            } else {
                return self
                    .error(self.pos, "expected a row separator or end of tabular");
            };
            rows.push(TableRow { cells, gap });
            rules.push(self.rules()?);
        }
        self.end_environment("tabular", start)?;
        if rows.is_empty() {
            return self.error(start, "expected a row in tabular");
        }
        if (columns.len() - count) * rows.len() > crate::parse::MAX_COPIES {
            return self.error(start, "tabular rule limit exceeded");
        }
        Ok(Part::Tabular {
            columns,
            rows,
            rules,
            baseline,
        })
    }

    fn command(
        &mut self,
        at: usize,
        depth: usize,
        words: &mut String,
    ) -> Result<Option<Part>> {
        let cmd = self.control()?;
        let change = match cmd {
            "textbf" => FontChange::Bold,
            "textmd" => FontChange::Medium,
            "textit" => FontChange::Italic,
            "textup" => FontChange::Upright,
            "emph" => FontChange::Emphasis,
            "textnormal" => FontChange::Normal,
            "texttt" => FontChange::Family(crate::Face::Mono),
            "textrm" => FontChange::Family(crate::Face::Serif),
            "textsf" => FontChange::Family(crate::Face::Ui),
            "$" | "%" | "{" | "}" | "&" | "_" | "#" | " " => {
                words.push_str(cmd);
                return Ok(None);
            }
            "textbackslash" | "textasciicircum" | "textasciitilde" => {
                words.push(match cmd {
                    "textbackslash" => '\\',
                    "textasciicircum" => '^',
                    _ => '~',
                });
                self.spaces();
                return Ok(None);
            }
            "(" => return Ok(Some(self.formula(at, r"\)")?)),
            "\\" => return Ok(Some(Part::Break(self.row_gap()?))),
            "newline" => return Ok(Some(Part::Break(0.))),
            "par" => return Ok(Some(Part::Paragraph)),
            "mbox" => return Ok(Some(Part::Mbox(self.group(at, depth)?))),
            "begin" => {
                let name = self.braced(at)?;
                return Ok(Some(match name {
                    "tabular" => self.table(at, depth)?,
                    "itemize" | "enumerate" => self.list(at, depth, name)?,
                    _ => {
                        return self
                            .error(at, format!("unsupported environment {name}"));
                    }
                }));
            }
            "parbox" => {
                let baseline = self.alignment()?;
                let raw = self.braced(at)?;
                let width = self.length(at, raw)?;
                if width <= 0. {
                    return self.error(at, "expected a positive paragraph width");
                }
                return Ok(Some(Part::Parbox {
                    baseline,
                    width,
                    body: self.group(at, depth)?,
                }));
            }
            _ => return self.error(at, format!(r"unsupported text command \{cmd}")),
        };
        Ok(Some(Part::Styled(change, self.group(at, depth)?)))
    }

    fn sequence(&mut self, depth: usize, context: Context) -> Result<Vec<Part>> {
        if depth > 32 {
            return self.error(self.pos, "fragment nesting limit exceeded");
        }
        let mut parts = Vec::new();
        let mut words = String::new();
        while !self.rest().is_empty() && !self.rest().starts_with('}') {
            if context == Context::List
                && (self.starts_command(r"\item") || self.starts_command(r"\end"))
            {
                break;
            }
            if context == Context::Cell
                && (self.rest().starts_with('&')
                    || self.rest().starts_with(r"\\")
                    || self.starts_command(r"\end"))
            {
                break;
            }
            let at = self.pos;
            let c = self.next().unwrap();
            let node = match c {
                '%' => {
                    self.comment();
                    continue;
                }
                ' ' | '\r' | '\t' | '\n' => {
                    let mut lines = usize::from(c == '\n');
                    while self.rest().starts_with([' ', '\n', '\r', '\t']) {
                        lines += usize::from(self.next() == Some('\n'));
                    }
                    if lines < 2 {
                        if !words.ends_with(' ') {
                            words.push(' ');
                        }
                        continue;
                    }
                    Part::Paragraph
                }
                '{' => {
                    self.pos -= 1;
                    self.charge(at)?;
                    if !words.is_empty() {
                        parts.push(Part::Text(std::mem::take(&mut words)));
                    }
                    parts.extend(self.group(at, depth)?);
                    continue;
                }
                '$' => self.formula(at, "$")?,
                '\\' => {
                    let Some(part) = self.command(at, depth, &mut words)? else {
                        continue;
                    };
                    part
                }
                '_' | '^' | '#' | '&' => {
                    return self.error(at, format!("unexpected {c} in text"));
                }
                _ => {
                    words.push(match c {
                        '~' => '\u{a0}',
                        _ => c,
                    });
                    continue;
                }
            };
            self.charge(at)?;
            if !words.is_empty() {
                parts.push(Part::Text(std::mem::take(&mut words)));
            }
            parts.push(node);
        }
        if !words.is_empty() {
            parts.push(Part::Text(words));
        }
        Ok(parts)
    }
}
