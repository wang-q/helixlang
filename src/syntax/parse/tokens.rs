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

pub(super) fn lex<'s>(
    source: &'s str,
    expressions: &embed::Source<'s>,
) -> Result<Vec<Token<'s>>, usize> {
    let mut words = expressions.tokens().peekable();
    let mut tokens: Vec<Token<'_>> = Vec::with_capacity(words.len());
    let mut stack = Vec::new();
    let mut deep = false;
    while let Some((start, mut word)) = words.next() {
        // Only adjacent path operators and drawing ranges need joining.
        if matches!(word, "-" | "|" | ".")
            && let Some((next, tail)) = words.peek()
            && *next == start + 1
            && matches!((word, *tail), ("-", "|") | ("|", "-") | (".", "."))
        {
            word = &source[start..start + 2];
            words.next();
        }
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

/// Map a byte in decoded SVG data to its literal, or to the start of a
/// computed expression whose result has no corresponding source bytes.
pub(super) fn svg_offset(src: &str, offset: usize) -> usize {
    if !(src.starts_with("q(") || src.starts_with(['\'', '"']))
        || embed::Source::new(src).tokens().next() != Some((0, src))
    {
        return 0;
    }
    if src.starts_with("q(") {
        return 2 + offset;
    }
    // A valid path prefix is ASCII. Only \n, \r and \t can be escaped in it.
    let mut at = 1;
    for _ in 0..offset {
        at += if src.as_bytes()[at] == b'\\' { 2 } else { 1 };
    }
    at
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

/// A drawing name without a call, a lambda arrow or a literal meaning.
pub(super) fn bare_name(word: &str, next: &str) -> bool {
    name(word) && !literal(word) && word != "not" && !matches!(next, "(" | "=>")
}

pub(super) fn pair(tokens: &[Token], open: usize) -> bool {
    let end = tokens[open].after - 1;
    let mut i = open + 1;
    while i < end {
        if tokens[i].word == "," {
            return true;
        }
        i = tokens[i].after;
    }
    false
}

fn infix(word: &str) -> bool {
    word == "=>" || embed::is_infix(word)
}

/// A trig call can begin a computed point. A coordinate pair after a path
/// step, including a following relative step, stays in the path grammar.
pub(super) fn continues_call(tokens: &[Token], open: usize) -> bool {
    let Some(args) = tokens.get(open).filter(|t| t.word == "(") else {
        return false;
    };
    let Some(op) = tokens.get(args.after).filter(|t| infix(t.word)) else {
        return false;
    };
    let next = args.after + 1;
    !pair(tokens, open)
        && !(op.word == "+"
            && tokens.get(next).is_some_and(|t| t.word == "(")
            && pair(tokens, next))
}

/// A brace after an operator starts its operand. A word like `and` can
/// instead end a header as a picture name, bare key value or field name.
pub(super) fn expects_operand(
    doc: &embed::Source,
    tokens: &[Token],
    start: usize,
    open: usize,
) -> bool {
    let header = &tokens[start..open];
    let [.., before, last] = header else {
        return false;
    };
    // In `key=not {…}`, scan the whole candidate expression. A sign or a
    // call after the brace can continue the operand or start a new statement.
    if before.word == "=" && last.word == "not" {
        let Ok((_, end)) = doc.prefix_with(last.start, super::eval::arity, |_| false)
        else {
            return false;
        };
        let after = tokens.partition_point(|t| t.start < end);
        let Some(next) = tokens.get(after) else {
            return false;
        };
        let then = tokens.get(next.after).map_or("", |t| t.word);
        if next.word != "{" {
            return (name(next.word) && then == "=")
                || (bare_name(next.word, then)
                    && crate::KEY_NAMES.contains(&next.word)
                    && !crate::STATEMENTS.contains(&next.word));
        }
        // A body named `not` may itself be followed by a block expression.
        let named = header.len() >= 3
            && matches!(tokens[open - 3].word, "name" | "style" | "clip");
        let body_end =
            header[0].word == "row" || matches!(tokens[after - 2].word, ";" | "}" | "{");
        return !(after == tokens[open].after
            && named
            && body_end
            && (matches!(then, ";" | "(" | ":") || infix(then)));
    }
    if name(last.word) && (header.len() == 2 || matches!(before.word, "=" | ":")) {
        return false;
    }
    matches!(last.word, "=" | "not") || infix(last.word)
}

/// A signed number at the start of an angle cannot be a record. A later
/// number, for example the right operand in `true or 1:key`, can be skipped.
pub(super) fn literal_angle(tokens: &[Token], start: usize) -> bool {
    let word = |i| tokens.get(i).map_or("", |t: &Token| t.word);
    let n = start + usize::from(matches!(word(start), "+" | "-"));
    word(n).starts_with(|c: char| c.is_ascii_digit()) && word(n + 1) == ":"
}

/// Avoid consuming drawing names, coordinate pairs and path punctuation
/// when the drawing grammar tries a public expression at the same byte.
pub(super) fn candidate(tokens: &[Token], start: usize, numeric_key: bool) -> bool {
    let first = tokens[start];
    let word = |i| tokens.get(i).map_or("", |t: &Token| t.word);
    if first.word == "not" && word(start + 1) == ")" {
        return false;
    }
    // A bare flag, key or drawing body after `name=not` cannot be its operand.
    if first.word == "not"
        && !numeric_key
        && start > 0
        && word(start - 1) == "="
        && (matches!(word(start + 1), ";" | "}" | "]" | "")
            || tokens.get(start + 1).is_some_and(|t| t.drawing_body)
            || bare_name(word(start + 1), word(start + 2)))
    {
        return false;
    }
    if matches!(first.word, "++" | "--") {
        return true;
    }
    if !literal(first.word)
        && !matches!(first.word, "+" | "-" | "not" | "(" | "[" | "{")
        && !(name(first.word) && matches!(word(start + 1), "(" | "=>"))
    {
        return false;
    }
    // Bare drawing flags can precede a parenthesized point, as in `rect fit (a)`.
    if name(first.word)
        && first.word != "not"
        && !literal(first.word)
        && !numeric_key
        && first.parent.is_none_or(|i| word(i) != "(")
        && word(start + 1) == "("
        && first.end() != tokens[start + 1].start
        && crate::expr::builtin_arity(first.word).is_none()
        && super::eval::arity(first.word).is_none()
    {
        return false;
    }
    if first.word == "("
        && word(first.after) != "=>"
        && (pair(tokens, start)
            || literal_angle(tokens, start + 1)
            || bare_name(word(start + 1), word(start + 2)))
    {
        return false;
    }
    if matches!(first.word, "+" | "-") && word(start + 1) == "." {
        return false;
    }
    true
}

/// Resolve only punctuation shared with drawing syntax. The public parser
/// calls this after a complete operand, outside nested expressions.
pub(super) fn boundary(
    tokens: &[Token],
    start: usize,
    at: usize,
    mut ends_value: impl FnMut(usize) -> bool,
) -> bool {
    let Ok(i) = tokens.binary_search_by_key(&at, |t| t.start) else {
        return false;
    };
    let t = tokens[i];
    let previous = tokens[i - 1];
    let next = tokens.get(i + 1).map_or("", |t| t.word);
    match t.word {
        "-|" | "|-" | ".." => true,
        ":" => ends_value(i),
        "+" if next == "("
            && pair(tokens, i + 1)
            && tokens
                .get(tokens[i + 1].after)
                .is_none_or(|t| t.word != "=>") =>
        {
            true
        }
        "+" | "++"
            if matches!(next, "(" | "[" | "{")
                || next.starts_with('@')
                || name(next) =>
        {
            ends_value(i)
        }
        "(" if previous.end() < at => {
            // A literal key can be followed by a coordinate, as in
            // `circle r=1 (2,3)`. Whitespace alone never ends a call.
            let literal_key = i == start + 1
                && start > 0
                && tokens[start - 1].word == "="
                && !previous.word.starts_with('@')
                && literal(previous.word);
            (literal_key && (pair(tokens, i) || name(next))) || ends_value(i)
        }
        _ => false,
    }
}

/// Resolve separators at the top level of one coordinate atom. A comma
/// fixes a Cartesian pair, except after `!` where the target may be a pair.
/// Only `turn` requires a pair or a polar coordinate. Elsewhere a field
/// call may itself yield a point name. If two calls compete for the radius
/// in a skipped turn, let the public reader check the later one first.
pub(super) fn component_separator(
    tokens: &[Token],
    start: usize,
    colon: usize,
    check: Option<&embed::Source>,
) -> Option<usize> {
    let before = start.checked_sub(1).map_or("", |i| tokens[i].word);
    let check = check.filter(|_| before == "turn");
    let mut definite = literal_angle(tokens, start).then_some(colon);
    let mut call = None;
    let mut i = colon;
    while let Some(t) = tokens.get(i) {
        match t.word {
            "," if before != "!" => return Some(i),
            ")" | "," | "!" | "-|" | "|-" | ";" | "}" => break,
            ":" if definite.is_none() => {
                let next = tokens.get(i + 1);
                if next.and_then(|t| embed::field_key(t.word)).is_none() {
                    definite = Some(i);
                } else if let (Some(doc), Some(name), Some(args)) =
                    (check, next, tokens.get(i + 2))
                    && args.word == "("
                    && (call.is_none()
                        || doc
                            .prefix_with(name.start, super::eval::arity, |at| {
                                at >= tokens[args.after - 1].end()
                            })
                            .is_ok())
                {
                    call = Some(i);
                }
            }
            _ => {}
        }
        i = t.after;
    }
    definite.or(call)
}

/// Without values, leave possible postfix arguments to the shared parser.
/// Split only at punctuation or names that belong to drawing coordinates.
pub(super) fn starts_step(tokens: &[Token], at: usize) -> bool {
    let word = |i| tokens.get(i).map_or("", |t: &Token| t.word);
    if word(at) == "++" {
        return true;
    }
    let open = at + usize::from(word(at) == "+");
    if word(open) != "(" {
        return false;
    }
    let mut i = open + 1;
    if literal_angle(tokens, i)
        || bare_name(word(i), word(i + 1))
        || (word(i) == "[" && word(i + 2) == "=")
    {
        return true;
    }
    while i + 1 < tokens[open].after {
        if matches!(word(i), "!" | "-|" | "|-")
            || (word(i) == ":" && embed::field_key(word(i + 1)).is_none())
        {
            return true;
        }
        i = tokens[i].after;
    }
    false
}
