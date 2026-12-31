//! Annotate shared tokens with the delimiters owned by the drawing grammar.

use crate::expr::embed;

#[derive(Clone, Copy, Debug)]
pub(super) struct Token<'s> {
    pub word: &'s str,
    pub start: usize,
    /// Enclosing opener. A closing delimiter points to its own opener.
    pub parent: Option<usize>,
    /// Index after this token, or after the matching close for an opener.
    pub after: usize,
    /// Set by the statement splitter for a drawing body, never an operand.
    pub drawing_body: bool,
}

impl Token<'_> {
    pub fn end(self) -> usize {
        self.start + self.word.len()
    }
}

// A drawing block can contain an expression at its full public depth.
// Reject deeper input before entering the recursive drawing grammar.
pub(super) const MAX_DELIMITERS: usize =
    super::diagnostic::MAX_NESTING_DEPTH + crate::expr::MAX_DEPTH;

pub(super) fn lex<'s>(expressions: &embed::Source<'s>) -> Result<Vec<Token<'s>>, usize> {
    let words = expressions.tokens();
    let mut tokens: Vec<Token<'_>> = Vec::with_capacity(words.len());
    let mut stack = Vec::new();
    let mut deep = false;
    for (start, word) in words {
        let index = tokens.len();
        let parent = stack.last().copied();
        if matches!(word, "(" | "[" | "{") {
            stack.push(index);
            deep |= stack.len() > MAX_DELIMITERS;
        } else if matches!(word, ")" | "]" | "}")
            && let Some(&open) = stack.last()
            && matches!(
                (tokens[open].word, word),
                ("(", ")") | ("[", "]") | ("{", "}")
            )
        {
            tokens[open].after = index + 1;
            stack.pop();
        }
        tokens.push(Token {
            word,
            start,
            parent,
            after: index + 1,
            drawing_body: false,
        });
    }
    if deep {
        check_depth(&tokens)?;
    }
    Ok(tokens)
}

// HelixExpr collapses concentric grouping parentheses. Count them only
// after matching both ends, so an unclosed opener still consumes depth.
fn check_depth(tokens: &[Token]) -> Result<(), usize> {
    let mut depths = vec![0; tokens.len()];
    for (i, t) in tokens.iter().enumerate() {
        if !matches!(t.word, "(" | "[" | "{") {
            continue;
        }
        let redundant = t.word == "("
            && t.after > i + 1
            && t.parent.is_some_and(|p| {
                p + 1 == i && tokens[p].word == "(" && tokens[p].after == t.after + 1
            });
        depths[i] = t.parent.map_or(0, |p| depths[p]) + usize::from(!redundant);
        if depths[i] > MAX_DELIMITERS {
            return Err(t.start);
        }
    }
    Ok(())
}

/// Map a byte in a decoded string to its literal. A variable points to its name.
pub(super) fn string_offset(src: &str, offset: usize) -> usize {
    if !(src.starts_with("q(") || src.starts_with(['\'', '"'])) {
        return 0;
    }
    // A TeX control word normally retains the backslash in q(...).
    // Only escapes decoded by HelixExpr consume two source bytes.
    let raw = src.starts_with("q(");
    let mut at = if raw { 2 } else { 1 };
    let bytes = src.as_bytes();
    for _ in 0..offset {
        if at >= bytes.len() - 1 {
            return 0;
        }
        let escaped = bytes[at] == b'\\'
            && match bytes[at + 1] {
                b'\\' => true,
                b'(' | b')' => raw,
                b'n' | b'r' | b't' | b'\'' | b'"' => !raw,
                _ => false,
            };
        at += 1 + usize::from(escaped);
    }
    if src.is_char_boundary(at) { at } else { 0 }
}

pub(super) fn name(word: &str) -> bool {
    word.starts_with(|c: char| c.is_alphabetic() || c == '_')
}

pub(super) fn literal(word: &str) -> bool {
    word.starts_with(['@', '\'', '"'])
        || word.starts_with("q(")
        || word.starts_with(|c: char| c.is_ascii_digit())
        || matches!(word, "null" | "true" | "false" | "Inf" | "NaN")
}

/// A block after a complete expression is a drawing body. A field can
/// have the name of an operator, as in `draw @row:not { ... }`.
pub(super) fn expects_operand(header: &[Token]) -> bool {
    let [.., before, last] = header else {
        return true;
    };
    before.word != ":"
        && (matches!(last.word, "not" | "=>") || embed::is_infix(last.word))
}
