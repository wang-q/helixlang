//! Owned TeX fragments with alternating prose and mathematical expressions.
//! The parser reads groups and environments without choosing fonts or page geometry.

use super::{
    Mode, ParseError, ParseNode, ParseResult as Result, SourceLocation, package,
    parse_node::Measurement,
};
use std::ops::Range;

/// Input and tree for one self-contained fragment.
#[derive(Debug)]
pub struct Fragment {
    source: String,
    mode: Mode,
    command: Option<String>,
    parts: Vec<Part>,
}

// The same source in the same mode can be a formula or a command argument.
impl PartialEq for Fragment {
    fn eq(&self, other: &Self) -> bool {
        self.mode == other.mode && self.source == other.source && self.command == other.command
    }
}

impl Fragment {
    /// The original UTF-8 input, including any delimiters.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Initial parser mode, before reading any delimiters.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// Text, formulas and nested environments in input order.
    pub fn parts(&self) -> &[Part] {
        &self.parts
    }
}

/// Formula delimiters select a style independently of the surrounding text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathStyle {
    /// The caller selects the style of an unwrapped formula or a lone package command.
    Inherit,
    /// An inline expression or a package command embedded in prose.
    Inline,
    /// A standalone expression delimited by brackets.
    Display,
}

/// A column or a rule between columns in a tabular preamble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Left,
    Center,
    Right,
    Rule,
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
    Monospace,
    Serif,
    SansSerif,
}

/// Baseline of an inline table or paragraph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Baseline {
    Top,
    Center,
    Bottom,
}

/// One element of the fragment. Lengths preserve the number and unit as parsed.
#[derive(Debug)]
pub enum Part {
    Text(String),
    /// A complete formula parsed with the same grammar as [`super::parse`].
    Math {
        /// Byte range of the formula body in [`Fragment::source`], excluding text-mode delimiters.
        range: Range<usize>,
        /// The delimiter's style, or the style selected by the caller.
        style: MathStyle,
        /// Locations within these nodes are relative to the formula body.
        body: Vec<ParseNode>,
    },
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
        width: Measurement,
        body: Vec<Part>,
    },
    /// Forced line break, with optional extra space after the line.
    Break(Option<Measurement>),
    Paragraph,
}

/// One row, including any explicit empty cells and the following gap.
#[derive(Debug)]
pub struct TableRow {
    pub cells: Vec<Vec<Part>>,
    pub gap: Option<Measurement>,
}

#[derive(Clone, Copy, PartialEq)]
enum Context {
    Text,
    Cell,
    List,
}

/// Parse a whole fragment in the specified initial mode.
///
/// Math mode produces a single formula. Text mode accepts inline formulas,
/// an isolated display expression, text commands, boxes, tables and lists.
///
/// # Errors
///
/// Unknown commands, malformed input and resource limits are reported at
/// UTF-8 byte positions in the entire fragment, including nested formulas.
pub fn parse(source: &str, mode: Mode) -> Result<Fragment> {
    parse_input(source, mode, None)
}

/// Parse the unwrapped argument of a public one-argument package command.
/// For example, `parse_argument("ce", "H2O")` preserves the range `0..3`.
/// The command name excludes its leading backslash.
///
/// # Errors
///
/// Reports invalid commands, argument syntax and resource limits in input bytes.
pub fn parse_argument(command: &str, source: &str) -> Result<Fragment> {
    parse_input(source, Mode::Math, Some(command))
}

fn parse_input(source: &str, mode: Mode, command: Option<&str>) -> Result<Fragment> {
    let mut parser = Parser {
        source,
        pos: 0,
        remaining: 4096,
        work: 65_536,
        fuel: package::Fuel::default(),
    };
    let parts = match mode {
        Mode::Math => vec![parser.math(0..source.len(), MathStyle::Inherit, command)?],
        Mode::Text => {
            if source.len() > 65_536 {
                return parser.error(0, "input limit of 65536 bytes exceeded");
            }
            parser.spaces();
            if parser.take(r"\[") {
                let display = parser.formula(parser.pos - 2, r"\]")?;
                parser.spaces();
                if !parser.rest().is_empty() {
                    return parser.error(
                        parser.pos,
                        "a display formula must occupy the whole fragment",
                    );
                }
                vec![display]
            } else {
                let mut parts = parser.sequence(0, Context::Text)?;
                if !parser.rest().is_empty() {
                    return parser.error(parser.pos, "unexpected closing brace");
                }
                // Outer whitespace does not turn a formula into a line of text.
                // Do not trim inside boxes, where spaces have a measurable width.
                if matches!(parts.as_slice(), [Part::Math { .. }, Part::Text(s)] if s == " ") {
                    parts.pop();
                }
                parts
            }
        }
    };
    Ok(Fragment {
        source: source.into(),
        mode,
        command: command.map(str::to_owned),
        parts,
    })
}

struct Parser<'a> {
    source: &'a str,
    pos: usize,
    remaining: usize,
    work: usize,
    fuel: package::Fuel,
}

impl<'a> Parser<'a> {
    fn error<T>(&self, at: usize, msg: impl std::fmt::Display) -> Result<T> {
        let end = at + self.source[at..].chars().next().map_or(0, char::len_utf8);
        Err(ParseError::at(
            msg.to_string(),
            SourceLocation { start: at, end },
        ))
    }

    fn math(
        &mut self,
        range: Range<usize>,
        style: MathStyle,
        command: Option<&str>,
    ) -> Result<Part> {
        let (body, work) =
            package::input::parse_math(&self.source[range.clone()], command, &mut self.fuel)
                .map_err(|mut error| {
                    let loc = error.loc.get_or_insert(SourceLocation { start: 0, end: 0 });
                    loc.start += range.start;
                    loc.end += range.start;
                    error
                })?;
        if style != MathStyle::Inherit && body.is_empty() {
            return self.error(range.start, "expected a nonempty formula");
        }
        if work > self.work {
            return self.error(range.start, "fragment layout work limit exceeded");
        }
        self.work -= work;
        Ok(Part::Math { range, style, body })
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
        self.pos += s.find(['\r', '\n']).unwrap_or(s.len());
        self.take("\r");
        self.take("\n");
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
        while !self.rest().is_empty() {
            let at = self.pos;
            if groups == 0 && self.take(delimiter) {
                let style = if delimiter == r"\]" {
                    MathStyle::Display
                } else {
                    MathStyle::Inline
                };
                return self.math(body..at, style, None);
            }
            let ch = self.next().unwrap();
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
                    return self.error(at, "unexpected closing brace in formula");
                }
                '$' if groups == 0 => {
                    return self.error(at, "unexpected dollar in formula");
                }
                _ => {}
            }
        }
        self.error(start, format!("expected closing {delimiter} for formula"))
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

    fn length(&self, start: usize, text: &str) -> Result<Measurement> {
        let trimmed = text.trim();
        let (number, unit) = trimmed.split_at(
            trimmed
                .find(|c: char| c.is_ascii_alphabetic())
                .unwrap_or(trimmed.len()),
        );
        if !matches!(unit, "em" | "pt" | "bp" | "mm" | "cm" | "in") {
            return self.error(start, "expected a length in em, pt, bp, mm, cm or in");
        }
        let Ok(number) = number.trim_end().parse::<f64>() else {
            return self.error(start, "expected a finite length");
        };
        if !number.is_finite() {
            return self.error(start, "expected a finite length");
        }
        Ok(Measurement {
            number,
            unit: unit.into(),
        })
    }

    fn row_gap(&mut self) -> Result<Option<Measurement>> {
        self.spaces();
        if !self.take("[") {
            return Ok(None);
        }
        let at = self.pos;
        let length = self.through(']')?;
        self.length(at, length).map(Some)
    }

    fn starts_command(&self, name: &str) -> bool {
        self.rest()
            .strip_prefix(name)
            .is_some_and(|tail| !tail.starts_with(|c: char| c.is_ascii_alphabetic() || c == '@'))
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
            let column = match self.next() {
                Some('}') => break,
                Some('l') => Column::Left,
                Some('r') => Column::Right,
                Some('c') => Column::Center,
                Some('|') => Column::Rule,
                _ => return self.error(at, "expected l, c, r or | in tabular columns"),
            };
            self.charge(at)?;
            count += usize::from(column != Column::Rule);
            columns.push(column);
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
                None
            } else {
                return self.error(self.pos, "expected a row separator or end of tabular");
            };
            rows.push(TableRow { cells, gap });
            rules.push(self.rules()?);
        }
        self.end_environment("tabular", start)?;
        if rows.is_empty() {
            return self.error(start, "expected a row in tabular");
        }
        let strokes = (columns.len() - count) * rows.len() + rules.iter().sum::<usize>();
        if strokes > self.work {
            return self.error(start, "tabular rule limit exceeded");
        }
        self.work -= strokes;
        Ok(Part::Tabular {
            columns,
            rows,
            rules,
            baseline,
        })
    }

    fn command(&mut self, at: usize, depth: usize, words: &mut String) -> Result<Option<Part>> {
        let cmd = self.control()?;
        if let Some(arity) = package::input::command_arity(cmd) {
            let args = package::input::argument_range(self.source, self.pos, arity)?;
            self.pos = args.end;
            let (range, command) = if arity == 1 {
                (args.start + 1..args.end - 1, Some(cmd))
            } else {
                (at..args.end, None)
            };
            return self.math(range, MathStyle::Inherit, command).map(Some);
        }
        let change = match cmd {
            "textbf" => FontChange::Bold,
            "textmd" => FontChange::Medium,
            "textit" => FontChange::Italic,
            "textup" => FontChange::Upright,
            "emph" => FontChange::Emphasis,
            "textnormal" => FontChange::Normal,
            "texttt" => FontChange::Monospace,
            "textrm" => FontChange::Serif,
            "textsf" => FontChange::SansSerif,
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
            "newline" => return Ok(Some(Part::Break(None))),
            "par" => return Ok(Some(Part::Paragraph)),
            "mbox" => return Ok(Some(Part::Mbox(self.group(at, depth)?))),
            "begin" => {
                let name = self.braced(at)?;
                return Ok(Some(match name {
                    "tabular" => self.table(at, depth)?,
                    "itemize" | "enumerate" => self.list(at, depth, name)?,
                    _ => {
                        return self.error(at, format!("unsupported environment {name}"));
                    }
                }));
            }
            "parbox" => {
                let baseline = self.alignment()?;
                let raw = self.braced(at)?;
                let width = self.length(at, raw)?;
                if width.number <= 0. {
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
                    let mut lines = 0;
                    let mut ch = c;
                    loop {
                        if ch == '\r' {
                            self.take("\n");
                        }
                        lines += usize::from(matches!(ch, '\r' | '\n'));
                        if !self.rest().starts_with([' ', '\n', '\r', '\t']) {
                            break;
                        }
                        ch = self.next().unwrap();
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
        if depth > 0
            || !matches!(parts.as_slice(), [Part::Math { .. }])
                && !matches!(parts.as_slice(), [Part::Math{..}, Part::Text(s)] if s==" ")
        {
            for part in &mut parts {
                if let Part::Math { style, .. } = part
                    && *style == MathStyle::Inherit
                {
                    *style = MathStyle::Inline;
                }
            }
        }
        Ok(parts)
    }
}
