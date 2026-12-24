//! Recover locations of written modifiers without adding source information
//! to expression values. Bound and computed values use the drawing site.

use super::{Key, SourceIndex, ast, options};
use crate::parse::{
    drawing::{Drawing, Fragment},
    tokens,
};
use std::ops::Range;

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

    pub(in crate::syntax::parse) fn keys(&self, index: &SourceIndex, keys: &mut [Key]) {
        self.locate(self.tokens.clone(), index, keys);
    }

    fn locate(&self, range: Range<usize>, index: &SourceIndex, keys: &mut [Key]) {
        if keys.is_empty() {
            return;
        }
        let tokens = &self.drawing.tokens;
        // Walk just the outer pipeline. A call used to compute a value
        // (width of a string, for example) never names a style option.
        let mut calls = vec![];
        let mut i = range.start;
        while i < range.end {
            if tokens[i].word == "|" && i + 2 < range.end && tokens[i + 2].word == "(" {
                calls.push(i + 1);
            }
            i = tokens[i].after;
        }
        // The final occurrence owns a singleton key. Repeated keys are
        // stored in order, including any inherited from the input value.
        let mut assigned = vec![false; keys.len()];
        for call in calls.into_iter().rev() {
            let name = options::key_name(tokens[call].word);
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
            if let Some(ast::Value::Keys(nested)) = &mut k.value {
                // Bound defaults carry no source. Prefer the applying call
                // unless the option itself was written inside that call.
                if k.name == "style" {
                    set_default_site(nested, k.line, k.col);
                }
                self.locate(call + 2..tokens[call + 1].after - 1, index, nested);
            }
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
        // built-in modifiers preserve the original data argument.
        let mut next = end + 1;
        while next < self.tokens.end {
            if next + 2 >= self.tokens.end
                || t[next].word != "|"
                || options::arity(t[next + 1].word).is_none()
                || t[next + 2].word != "("
            {
                return self.byte;
            }
            next = t[next + 2].after;
        }
        let raw = &self.drawing.source[t[data].start..t[end - 1].end()];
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
