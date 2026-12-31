//! Preserve byte positions across a package expansion, including in callers
//! that parse the result through the formula-only API.
use super::super::{Mode, ParseNode as Node};
use super::{Kind, List, Origin, Result, SourceLocation, limit};

struct Segment {
    start: usize,
    origin: SourceLocation,
    literal: bool,
}

#[derive(Default)]
pub(super) struct Expansion<'a> {
    source: &'a str,
    text: String,
    segments: Vec<Segment>,
    text_glyphs: Vec<usize>,
}

impl<'a> Expansion<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            ..Self::default()
        }
    }

    pub fn copy(&mut self, start: usize, end: usize) {
        self.segments.push(Segment {
            start: self.text.len(),
            origin: SourceLocation { start, end },
            literal: true,
        });
        self.text.push_str(&self.source[start..end]);
    }

    pub fn append(&mut self, tokens: List, call: SourceLocation) -> Result<()> {
        for t in tokens {
            let start = self.text.len();
            let declared = matches!(t.kind, Kind::TextGlyph(_));
            match t.kind {
                Kind::Char(c) => self.text.push(c),
                Kind::TextGlyph(c) => {
                    self.text_glyphs.push(start);
                    self.text.push(c);
                }
                Kind::Control(s) => {
                    self.text.push('\\');
                    self.text.push_str(&s);
                    if s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '@') {
                        self.text.push(' ');
                    }
                }
                Kind::Group(..) => unreachable!("Groups are expanded before serialization"),
            }
            // A branch also emits formatting commands and phantom letters.
            // Only narrow a generated token to its trigger if the spellings
            // agree, or a symbol declaration explicitly maps it to a glyph.
            let spelling = self.text[start..].trim_end_matches(' ');
            let origin = match t.origin {
                Origin::Input(loc) => loc,
                Origin::Generated(loc)
                    if declared || spelling == &self.source[loc.start..loc.end] =>
                {
                    loc
                }
                _ => call.clone(),
            };
            self.segments.push(Segment {
                start,
                origin,
                literal: false,
            });
            if self.text.len() > 262_144 {
                return Err(limit());
            }
        }
        Ok(())
    }

    fn position(&self, byte: usize, end: bool) -> usize {
        let index = self
            .segments
            .partition_point(|s| s.start < byte || (!end && s.start == byte));
        let Some(segment) = self.segments.get(index.saturating_sub(1)) else {
            return byte;
        };
        if segment.literal {
            segment.origin.start + byte.saturating_sub(segment.start)
        } else if end {
            segment.origin.end
        } else {
            segment.origin.start
        }
    }

    fn map(&self, loc: &mut SourceLocation) {
        let start = self.position(loc.start, false);
        let end = if loc.end == loc.start {
            start
        } else {
            self.position(loc.end, true)
        };
        loc.start = start;
        loc.end = end.max(start);
    }

    pub fn parse(&self) -> Result<(Vec<Node>, usize)> {
        let (mut nodes, work) = super::super::parse_raw(&self.text).map_err(|mut error| {
            if let Some(loc) = &mut error.loc {
                self.map(loc);
            }
            error
        })?;
        let mut stack = nodes.iter_mut().collect::<Vec<_>>();
        while let Some(node) = stack.pop() {
            use Node::*;
            // \DeclareMathSymbol can assign an ordinary glyph to a character
            // that the math lexer otherwise classifies as a binary operator.
            if let Atom {
                text,
                loc: Some(loc),
                ..
            }
            | MathOrd {
                text,
                loc: Some(loc),
                ..
            }
            | TextOrd {
                text,
                loc: Some(loc),
                ..
            } = node
                && self.text_glyphs.binary_search(&loc.start).is_ok()
            {
                *node = TextOrd {
                    mode: Mode::Text,
                    text: std::mem::take(text),
                    loc: Some(loc.clone()),
                };
            }
            let loc = match node {
                Atom { loc, .. }
                | MathOrd { loc, .. }
                | TextOrd { loc, .. }
                | OpToken { loc, .. }
                | AccentToken { loc, .. }
                | SpacingNode { loc, .. }
                | Size { loc, .. }
                | DelimSizing { loc, .. }
                | LeftRightRight { loc, .. }
                | Middle { loc, .. }
                | Rule { loc, .. }
                | Kern { loc, .. }
                | Cr { loc, .. }
                | Infix { loc, .. }
                | Internal { loc, .. } => loc,
                OrdGroup { body, loc, .. }
                | OperatorName { body, loc, .. }
                | Styling { body, loc, .. }
                | LeftRight { body, loc, .. }
                | Phantom { body, loc, .. }
                | MClass { body, loc, .. }
                | Pmb { body, loc, .. } => {
                    stack.extend(body);
                    loc
                }
                Accent {
                    base: body, loc, ..
                }
                | AccentUnder {
                    base: body, loc, ..
                }
                | Font { body, loc, .. }
                | Overline { body, loc, .. }
                | Underline { body, loc, .. }
                | VPhantom { body, loc, .. }
                | Smash { body, loc, .. }
                | Environment {
                    name_group: body,
                    loc,
                    ..
                }
                | HorizBrace {
                    base: body, loc, ..
                }
                | Enclose { body, loc, .. }
                | Lap { body, loc, .. }
                | VCenter { body, loc, .. } => {
                    stack.push(body);
                    loc
                }
                SupSub {
                    base,
                    sup,
                    sub,
                    loc,
                    ..
                } => {
                    stack.extend(
                        [base, sup, sub]
                            .into_iter()
                            .filter_map(Option::as_deref_mut),
                    );
                    loc
                }
                GenFrac {
                    numer, denom, loc, ..
                } => {
                    stack.push(numer);
                    stack.push(denom);
                    loc
                }
                Sqrt {
                    body, index, loc, ..
                }
                | XArrow {
                    body,
                    below: index,
                    loc,
                    ..
                } => {
                    stack.push(body);
                    stack.extend(index.as_deref_mut());
                    loc
                }
                Op { body, loc, .. } => {
                    stack.extend(body.iter_mut().flatten());
                    loc
                }
                Array { body, loc, .. } => {
                    stack.extend(body.iter_mut().flatten());
                    loc
                }
                MathChoice {
                    display,
                    text,
                    script,
                    scriptscript,
                    loc,
                    ..
                } => {
                    stack.extend([display, text, script, scriptscript].into_iter().flatten());
                    loc
                }
            };
            if let Some(loc) = loc {
                self.map(loc);
            }
        }
        Ok((nodes, work))
    }
}
