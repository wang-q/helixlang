//! Recover locations of written options without adding source information
//! to expression values. Bound and computed values use the drawing site.

use super::{Argument, Key, SourceIndex, ast};
use crate::parse::{
    drawing::{Drawing, Fragment},
    tokens,
};
use std::ops::Range;

impl Drawing<'_> {
    // A host error points to the callee. Locate its argument in that
    // call, skipping nested calls and using the original UTF-8 byte offsets.
    pub(in crate::syntax::parse) fn argument_span(
        &self,
        call: usize,
        argument: Argument,
    ) -> Option<Range<usize>> {
        let mut tokens = self
            .expressions
            .tokens()
            .skip_while(|(at, _)| *at < call)
            .skip(2)
            .peekable();
        let (key, offset) = match argument {
            Argument::Named(key, offset) => (key, offset),
            Argument::FirstString(offset) => {
                let (at, word) = tokens.next()?;
                if word == ")" || matches!(tokens.peek(), Some((_, "="))) {
                    // The value arrived through a pipe.
                    return None;
                }
                let skip = if matches!(tokens.peek(), Some((_, "," | ")"))) {
                    tokens::string_offset(word, offset)
                } else {
                    0
                };
                return Some(at + skip..at + word.len());
            }
        };
        let mut depth = 0;
        while let Some((at, word)) = tokens.next() {
            match word {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" if depth == 0 => break,
                ")" | "]" | "}" => depth -= 1,
                _ if depth == 0
                    && word == key
                    && matches!(tokens.peek(), Some((_, "="))) =>
                {
                    if let Some(offset) = offset {
                        tokens.next(); // "="
                        let (start, value) = tokens.next()?;
                        if matches!(tokens.peek(), Some((_, "," | ")"))) {
                            let skip = tokens::string_offset(value, offset);
                            return Some(start + skip..start + value.len());
                        }
                    }
                    return Some(at..at + word.len());
                }
                _ => {}
            }
        }
        None
    }
}

pub(in crate::syntax::parse) struct Site<'a> {
    drawing: &'a Drawing<'a>,
    original: usize,
    byte: usize,
    tokens: Range<usize>,
}

impl<'a> Site<'a> {
    pub(in crate::syntax::parse) fn new(
        drawing: &'a Drawing<'a>,
        fragment: &Fragment,
        tokens: Range<usize>,
    ) -> Self {
        Self {
            drawing,
            original: fragment.original,
            byte: fragment.start,
            tokens,
        }
    }

    fn offset(&self, token: usize) -> usize {
        self.byte + (self.drawing.tokens[token].start - self.original)
    }

    pub(in crate::syntax::parse) fn keys(
        &self,
        owner: &str,
        index: &SourceIndex,
        keys: &mut [Key],
    ) {
        self.locate(self.tokens.clone(), owner, index, keys);
    }

    fn locate(
        &self,
        range: Range<usize>,
        owner: &str,
        index: &SourceIndex,
        keys: &mut [Key],
    ) {
        if keys.is_empty() {
            return;
        }
        let tokens = &self.drawing.tokens;
        let mut calls = vec![];
        self.collect(range, owner, &mut calls);
        // The final occurrence owns a singleton key. Repeated keys are
        // stored in order, including any inherited from the input value.
        let mut assigned = vec![false; keys.len()];
        for (call, mut inner) in calls.into_iter().rev() {
            let name = tokens[call].word;
            let Some(i) = keys
                .iter()
                .enumerate()
                .rposition(|(i, k)| !assigned[i] && k.name == name)
            else {
                continue;
            };
            assigned[i] = true;
            let k = &mut keys[i];
            (k.line, k.col) = index.position(self.offset(call));
            let mut value = k.value.as_mut();
            if let Some(ast::Value::Beside(_, body)) = value {
                // In [position, text(...)] the options belong to the second item.
                if !inner.is_empty()
                    && tokens[inner.start].word == "["
                    && tokens[inner.start].after == inner.end
                {
                    inner = inner.start + 1..inner.end - 1;
                    inner.start = self.comma(inner.clone()) + 1;
                }
                value = Some(body.as_mut());
            }
            if let Some(ast::Value::Keys(nested)) = value {
                // Bound defaults carry no source. Prefer the applying call
                // unless the option itself was written inside that call.
                if k.name == "style"
                    || (owner == "chart"
                        && (matches!(k.name.as_str(), "scatter" | "area")
                            || [
                                "legend_key",
                                "interpolate",
                                "fading",
                                "dodge",
                                "labels",
                                "window",
                            ]
                            .into_iter()
                            .any(|name| Key::find(nested, name).is_some())))
                {
                    set_default_site(nested, k.line, k.col);
                }
                self.locate(inner, "options", index, nested);
            }
        }
    }

    // Follow the receiver of a direct call as well as the left side of a
    // pipe. An appended item owns its arguments. Nested option expressions
    // must never claim a field on the enclosing drawing.
    fn collect(
        &self,
        mut range: Range<usize>,
        owner: &str,
        calls: &mut Vec<(usize, Range<usize>)>,
    ) {
        let t = &self.drawing.tokens;
        while !range.is_empty()
            && t[range.start].word == "("
            && t[range.start].after == range.end
        {
            range = range.start + 1..range.end - 1;
        }
        if range.len() >= 2 && t[range.start + 1].word == "=" {
            self.arguments(range, calls);
            return;
        }
        let mut i = range.start;
        while i + 1 < range.end {
            let name = t[i].word;
            if name == "(" {
                self.collect(i + 1..t[i].after - 1, owner, calls);
            } else if t[i + 1].word == "(" {
                let mut inner = i + 2..t[i + 1].after - 1;
                let append = super::options::repeated(owner, name);
                // A pipe can supply the receiver or an explicit placeholder
                // elsewhere. Only a written positional receiver owns fields.
                if append || matches!(name, "with" | "offset") {
                    let end = self.comma(inner.clone());
                    let named = inner.start + 1 < end && t[inner.start + 1].word == "=";
                    if !named && (end < inner.end || name == "with") {
                        self.collect(inner.start..end, owner, calls);
                        inner.start = (end + 1).min(inner.end);
                    }
                }
                if append {
                    calls.push((i, inner));
                } else if super::arity(name).is_some() {
                    self.arguments(inner, calls);
                }
                i += 1;
            }
            i = t[i].after;
        }
    }

    fn comma(&self, range: Range<usize>) -> usize {
        let t = &self.drawing.tokens;
        let mut i = range.start;
        while i < range.end && t[i].word != "," {
            i = t[i].after;
        }
        i
    }

    fn arguments(&self, range: Range<usize>, calls: &mut Vec<(usize, Range<usize>)>) {
        let t = &self.drawing.tokens;
        let mut i = range.start;
        while i < range.end {
            let arg = i;
            i = self.comma(i..range.end);
            if arg + 1 < i && t[arg + 1].word == "=" {
                calls.push((arg, arg + 2..i));
            }
            i += 1;
        }
    }

    pub(in crate::syntax::parse) fn input_byte(
        &self,
        kind: &str,
        offset: usize,
    ) -> usize {
        let t = &self.drawing.tokens;
        let mut input = None;
        let mut i = self.tokens.start;
        while i + 1 < self.tokens.end {
            let piped = i > self.tokens.start;
            if t[i + 1].word != "(" || (piped && t[i - 1].word != "|") {
                i = t[i].after;
                continue;
            }
            let args = i + 2..t[i + 1].after - 1;
            match t[i].word {
                "svg" if kind == "svg" && !piped => {
                    input = Some(args.start..self.comma(args));
                }
                "chem" | "math" | "latex" if kind == t[i].word => {
                    // The pipe normally supplies the position. An explicit
                    // placeholder can put its value in the input string instead.
                    let first = args.start..self.comma(args.clone());
                    let second = first.end + 1;
                    input = Some(if !piped || t[first.start].word == "_" {
                        second..self.comma(second..args.end)
                    } else if second < args.end && t[second].word == "_" {
                        self.tokens.start..i - 1
                    } else {
                        first
                    });
                }
                "with" if piped && matches!(kind, "chem" | "math" | "latex") => {
                    let mut options = Vec::new();
                    self.arguments(args, &mut options);
                    for (key, body) in options {
                        if t[key].word == "text" {
                            input = Some(body);
                        }
                    }
                }
                "with" | "label" | "pin" | "offset" if piped => {}
                // A user function can replace the entire drawing.
                _ => input = None,
            }
            i = t[i + 1].after;
        }
        let Some(data) = input.filter(|range| !range.is_empty()) else {
            return self.byte;
        };
        let at = self.offset(data.start);
        if data.len() == 1 {
            at + tokens::string_offset(t[data.start].word, offset)
        } else {
            at
        }
    }
}

fn set_default_site(keys: &mut [Key], line: u32, col: u32) {
    for k in keys {
        (k.line, k.col) = (line, col);
        if let Some(ast::Value::Keys(nested)) = &mut k.value {
            set_default_site(nested, line, col);
        }
    }
}
