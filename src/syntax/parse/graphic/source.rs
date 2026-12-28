//! Recover locations of written options without adding source information
//! to expression values. Bound and computed values use the drawing site.

use super::{Key, SourceIndex, ast};
use crate::parse::{
    drawing::{Drawing, Fragment},
    tokens,
};
use std::ops::Range;

impl Drawing<'_> {
    // A host error points to the callee. Locate the named argument in that
    // call, skipping nested calls and using the original UTF-8 byte offsets.
    pub(in crate::syntax::parse) fn argument_span(
        &self,
        call: usize,
        key: &str,
    ) -> Option<Range<usize>> {
        let mut tokens = self
            .expressions
            .tokens()
            .skip_while(|(at, _)| *at < call)
            .skip(2)
            .peekable();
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

    pub(in crate::syntax::parse) fn svg_byte(&self, offset: usize) -> usize {
        let t = &self.drawing.tokens;
        let start = self.tokens.start;
        if self.tokens.len() < 4 || t[start].word != "svg" || t[start + 1].word != "(" {
            return self.byte;
        }
        let data = start + 2;
        let end = t[start + 1].after - 1;
        if end <= data {
            return self.byte;
        }
        // A function in the pipeline can replace the entire path. Only
        // known drawing operations preserve the original data argument.
        let mut next = end + 1;
        while next < self.tokens.end {
            if next + 2 >= self.tokens.end
                || t[next].word != "|"
                || !matches!(t[next + 1].word, "with" | "label" | "pin")
                || t[next + 2].word != "("
            {
                return self.byte;
            }
            next = t[next + 2].after;
        }
        let mut stop = data;
        while stop < end && t[stop].word != "," {
            stop = t[stop].after;
        }
        let raw = &self.drawing.source[t[data].start..t[stop - 1].end()];
        self.offset(data) + tokens::svg_offset(raw, offset)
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
