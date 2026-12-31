//! Tokens for trusted macro definitions and their unexpanded arguments.
use super::{ParseError, Result, SourceLocation};
use std::sync::Arc;

pub(super) type List = Vec<Tok>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Kind {
    Char(char),
    /// A class-zero symbol declared in the upright operators font.
    TextGlyph(char),
    Control(Arc<str>),
    Group(Arc<[Tok]>, bool),
}

// Generated output can point to a trigger in the input. Only input
// tokens can supply the offending text in a package diagnostic.
#[derive(Debug, Clone)]
pub(super) enum Origin {
    Definition,
    Input(SourceLocation),
    Generated(SourceLocation),
}

impl Origin {
    pub fn input(&self) -> Option<&SourceLocation> {
        match self {
            Self::Input(loc) => Some(loc),
            _ => None,
        }
    }

    pub fn span(&self) -> Option<&SourceLocation> {
        match self {
            Self::Input(loc) | Self::Generated(loc) => Some(loc),
            Self::Definition => None,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct Tok {
    pub kind: Kind,
    pub origin: Origin,
}

// A character's position does not affect TeX token equality.
impl PartialEq for Tok {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
    }
}
impl Eq for Tok {}

impl Tok {
    pub fn ch(c: char) -> Self {
        Self {
            kind: Kind::Char(c),
            origin: Origin::Definition,
        }
    }

    pub fn cs(name: &str) -> Self {
        Self {
            kind: Kind::Control(name.into()),
            origin: Origin::Definition,
        }
    }

    pub fn group(body: List) -> Self {
        let parameters = body
            .iter()
            .any(|t| matches!(t.kind, Kind::Char('#') | Kind::Group(_, true)));
        Self {
            kind: Kind::Group(body.into(), parameters),
            origin: Origin::Definition,
        }
    }

    pub fn name(&self) -> Result<&str> {
        if let Kind::Control(s) = &self.kind {
            Ok(s)
        } else {
            Err(self.error("Expected a control sequence"))
        }
    }

    pub fn is(&self, c: char) -> bool {
        matches!(self.kind, Kind::Char(d) if c == d)
    }

    pub fn contents(self) -> List {
        self.contents_at(None)
    }

    pub fn contents_at(self, trigger: Option<&SourceLocation>) -> List {
        if let Kind::Group(body, _) = self.kind {
            inherit(body.to_vec(), trigger.or(self.origin.span()))
        } else {
            vec![self]
        }
    }

    pub fn error(&self, msg: impl Into<String>) -> ParseError {
        ParseError {
            message: msg.into(),
            loc: self.origin.input().cloned(),
        }
    }
}

// Stamp only the current level. Opening a group propagates its origin one
// level further, leaving explicit argument locations intact.
pub(super) fn inherit(mut list: List, origin: Option<&SourceLocation>) -> List {
    if let Some(loc) = origin {
        for t in &mut list {
            if matches!(t.origin, Origin::Definition) {
                t.origin = Origin::Generated(loc.clone());
            }
        }
    }
    list
}

pub(super) fn string(list: &[Tok]) -> String {
    let mut s = String::new();
    for t in list {
        match &t.kind {
            Kind::Char(c) | Kind::TextGlyph(c) => s.push(*c),
            Kind::Control(name) => {
                s.push('\\');
                s.push_str(name);
            }
            Kind::Group(body, _) => {
                s.push('{');
                s.push_str(&string(body));
                s.push('}');
            }
        }
    }
    s
}

pub(super) fn characters(s: &str) -> List {
    s.chars().map(Tok::ch).collect()
}

pub(super) struct Reader<'a> {
    source: &'a str,
    pub pos: usize,
    trusted: bool,
    expl: bool,
    tilde: bool,
}

impl<'a> Reader<'a> {
    pub fn input(source: &'a str, pos: usize) -> Self {
        Self {
            source,
            pos,
            trusted: false,
            expl: false,
            tilde: false,
        }
    }

    pub fn definitions(source: &'a str) -> Result<List> {
        Self {
            trusted: true,
            ..Self::input(source, 0)
        }
        .list(0)
    }

    fn rest(&self) -> &'a str {
        &self.source[self.pos..]
    }

    fn space(&mut self) {
        self.pos = self.source.len()
            - self
                .rest()
                .trim_start_matches([' ', '\t', '\r', '\n'])
                .len();
    }

    pub fn comment(&mut self) {
        let rest = self.rest();
        self.pos += rest.find(['\n', '\r']).unwrap_or(rest.len());
        if self.rest().starts_with('\r') {
            self.pos += 1;
        }
        if self.rest().starts_with('\n') {
            self.pos += 1;
        }
    }

    pub fn advance(&mut self) -> Option<char> {
        let c = self.rest().chars().next()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    pub fn control(&mut self) -> &'a str {
        let start = self.pos;
        let n = self
            .rest()
            .bytes()
            .take_while(|c| {
                c.is_ascii_alphabetic() || *c == b'@' || (self.expl && matches!(c, b'_' | b':'))
            })
            .count();
        if n != 0 {
            self.pos += n;
        } else {
            self.advance();
        }
        &self.source[start..self.pos]
    }

    pub fn argument(&mut self) -> Result<Tok> {
        loop {
            self.space();
            if !self.rest().starts_with('%') {
                break;
            }
            self.comment();
        }
        let start = self.pos;
        if self.advance() != Some('{') {
            return Err(ParseError::at(
                "Expected a braced macro argument",
                SourceLocation {
                    start,
                    end: self.pos,
                },
            ));
        }
        let mut group = Tok::group(self.list(1)?);
        group.origin = Origin::Input(SourceLocation {
            start,
            end: self.pos,
        });
        Ok(group)
    }

    pub fn list(&mut self, depth: usize) -> Result<List> {
        let open = self.pos.saturating_sub(1);
        if depth > 32 {
            return Err(ParseError::at(
                "Recursion limit exceeded",
                SourceLocation {
                    start: open,
                    end: self.pos,
                },
            ));
        }
        let mut out = List::new();
        while !self.rest().is_empty() {
            let start = self.pos;
            let c = self.advance().unwrap();
            let mut token = match c {
                '{' => Tok::group(self.list(depth + 1)?),
                '}' if depth > 0 => return Ok(out),
                '}' => {
                    return Err(ParseError::at(
                        "Unexpected closing brace",
                        SourceLocation {
                            start,
                            end: self.pos,
                        },
                    ));
                }
                '%' => {
                    self.comment();
                    continue;
                }
                '\\' => {
                    let name = self.control();
                    if name.is_empty() {
                        return Err(ParseError::at(
                            "Expected a command after the backslash",
                            SourceLocation {
                                start,
                                end: self.pos,
                            },
                        ));
                    }
                    if self.trusted && depth == 0 {
                        match name {
                            "ExplSyntaxOn" => {
                                self.expl = true;
                                continue;
                            }
                            "ExplSyntaxOff" => {
                                self.expl = false;
                                self.tilde = false;
                                continue;
                            }
                            "char_set_catcode_letter:n" => {
                                let code = self.argument()?.contents();
                                if string(&code) != "126" {
                                    return Err(ParseError::msg("Unsupported letter catcode"));
                                }
                                self.tilde = true;
                                continue;
                            }
                            _ => {}
                        }
                    }
                    let end = self.pos;
                    if name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '@') {
                        self.space();
                    }
                    let mut t = Tok::cs(name);
                    if !self.trusted {
                        t.origin = Origin::Input(SourceLocation { start, end });
                    }
                    out.push(t);
                    continue;
                }
                ' ' | '\n' | '\r' | '\t' => {
                    self.space();
                    if self.expl
                        || (self.trusted && depth == 0 && !self.rest().starts_with(r"\endcsname"))
                    {
                        continue;
                    }
                    Tok::ch(' ')
                }
                '~' if self.expl && !self.tilde => Tok::ch(' '),
                _ => Tok::ch(c),
            };
            if !self.trusted {
                token.origin = Origin::Input(SourceLocation {
                    start,
                    end: self.pos,
                });
            }
            out.push(token);
        }
        if depth != 0 {
            return Err(ParseError::at(
                "Unclosed macro argument",
                SourceLocation {
                    start: open,
                    end: open + 1,
                },
            ));
        }
        Ok(out)
    }
}

pub(super) fn bind(body: &[Tok], args: &[List]) -> Result<List> {
    let mut out = List::with_capacity(body.len());
    let mut iter = body.iter();
    while let Some(t) = iter.next() {
        if t.is('#') {
            let next = iter
                .next()
                .ok_or_else(|| t.error("Missing parameter number"))?;
            if next.is('#') {
                out.push(next.clone());
            } else if let Kind::Char(n @ '1'..='9') = next.kind {
                let value = args
                    .get(n as usize - '1' as usize)
                    .ok_or_else(|| next.error("Invalid parameter number"))?;
                out.extend_from_slice(value);
            } else {
                return Err(next.error("Expected a parameter number"));
            }
        } else if let Kind::Group(contents, true) = &t.kind {
            out.push(Tok::group(bind(contents, args)?));
        } else {
            out.push(t.clone());
        }
    }
    Ok(out)
}
