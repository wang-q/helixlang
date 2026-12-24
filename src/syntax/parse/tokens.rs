//! Locate complete expression slices without interpreting their operators.
//! The HelixExpr parser checks each slice, including names and precedence.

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

fn name_len(s: &str) -> usize {
    s.find(|c: char| !c.is_alphanumeric() && c != '_')
        .unwrap_or(s.len())
}

fn digits(s: &str) -> usize {
    s.bytes().take_while(u8::is_ascii_digit).count()
}

fn decimal(s: &str) -> usize {
    let mut n = digits(s);
    if s[n..].starts_with('.') && digits(&s[n + 1..]) > 0 {
        n += 1 + digits(&s[n + 1..]);
    }
    if s[n..].starts_with(['e', 'E']) {
        let start = n + 1 + usize::from(s[n + 1..].starts_with(['+', '-']));
        let len = digits(&s[start..]);
        if len > 0 {
            n = start + len;
        }
    }
    n
}

fn quoted(s: &str) -> usize {
    s[1..].find(&s[..1]).map_or(s.len(), |i| i + 2)
}

fn raw(s: &str) -> usize {
    let mut bytes = s.as_bytes().iter().enumerate().skip(2);
    while let Some((i, &byte)) = bytes.next() {
        match byte {
            b'\\' => {
                bytes.next();
            }
            b')' => return i + 1,
            _ => {}
        }
    }
    s.len()
}

// A drawing block can contain an expression at its full public depth.
// Reject deeper input before entering the recursive drawing grammar.
pub(super) const MAX_DELIMITERS: usize =
    super::diagnostic::MAX_NESTING_DEPTH + crate::expr::MAX_DEPTH;

pub(super) fn lex(source: &str) -> Result<Vec<Token<'_>>, usize> {
    let mut tokens: Vec<Token<'_>> = Vec::new();
    let mut stack = Vec::new();
    let mut start = 0;
    while start < source.len() {
        let s = &source[start..];
        let ch = s.chars().next().unwrap();
        if ch.is_whitespace() {
            start += ch.len_utf8();
            continue;
        }
        if s.starts_with("//") {
            start += s.find('\n').unwrap_or(s.len());
            continue;
        }
        let len = if s.starts_with("q(") {
            raw(s)
        } else if ch == '"' || ch == '\'' {
            quoted(s)
        } else if ch == '@' {
            let tail = &s[1..];
            1 + if tail.starts_with(['\'', '"']) {
                quoted(tail)
            } else if tail.starts_with(|c: char| c.is_ascii_digit()) {
                digits(tail)
            } else {
                name_len(tail)
            }
        } else if ch.is_ascii_digit() {
            decimal(s)
        } else if ch.is_alphabetic() || ch == '_' {
            name_len(s)
        } else if matches!(
            s.get(..2),
            Some(
                "++" | "--"
                    | "-|"
                    | "|-"
                    | ".."
                    | "**"
                    | "=="
                    | "!="
                    | "<="
                    | ">="
                    | "=>"
            )
        ) {
            2
        } else {
            ch.len_utf8()
        };
        let word = &s[..len];
        let index = tokens.len();
        let parent = stack.last().copied();
        if matches!(ch, '(' | '[' | '{') {
            if stack.len() == MAX_DELIMITERS {
                return Err(start);
            }
            stack.push(index);
        } else if matches!(ch, ')' | ']' | '}')
            && let Some(&open) = stack.last()
            && matches!(
                (tokens[open].word, ch),
                ("(", ')') | ("[", ']') | ("{", '}')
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
        start += len;
    }
    Ok(tokens)
}

/// Map a byte in decoded SVG data to its literal, or to the start of a
/// computed expression whose result has no corresponding source bytes.
pub(super) fn svg_offset(src: &str, offset: usize) -> usize {
    if src.starts_with("q(") && raw(src) == src.len() {
        return 2 + offset;
    }
    if !src.starts_with(['\'', '"']) || quoted(src) != src.len() {
        return 0;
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

fn pair(tokens: &[Token], open: usize) -> bool {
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
    matches!(word, "+" | "-" | "**" | "*" | "/" | "%")
        || matches!(word, "==" | "!=" | "<" | ">" | "<=" | ">=")
        || matches!(word, "eq" | "ne" | "lt" | "le" | "gt" | "ge")
        || matches!(word, "and" | "or" | "|" | "as" | "=>")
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
pub(super) fn expects_operand(tokens: &[Token], start: usize, open: usize) -> bool {
    let header = &tokens[start..open];
    let [.., before, last] = header else {
        return false;
    };
    // In `key=not {…}`, scan the whole candidate expression. A sign or a
    // call after the brace can continue the operand or start a new statement.
    if before.word == "=" && last.word == "not" {
        let Some(end) = expression_end(tokens, open - 1, false, |_| false) else {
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

/// Operators can continue a slot across spaces and comments. Stop before a
/// drawing key, another point, a path operation, or a polar separator.
pub(super) fn expression_end(
    tokens: &[Token],
    start: usize,
    numeric_key: bool,
    mut ends_point: impl FnMut(usize) -> bool,
) -> Option<usize> {
    let first = tokens.get(start)?;
    let word = |i| tokens.get(i).map_or("", |t: &Token| t.word);
    // A bare flag, key or drawing body after `name=not` cannot be its operand.
    if first.word == "not"
        && start > 0
        && word(start - 1) == "="
        && (tokens.get(start + 1).is_some_and(|t| t.drawing_body)
            || bare_name(word(start + 1), word(start + 2)))
    {
        return None;
    }
    if matches!(first.word, "++" | "--") {
        return Some(first.end());
    }
    if !literal(first.word)
        && !matches!(first.word, "+" | "-" | "not" | "(" | "[" | "{")
        && !(name(first.word) && matches!(word(start + 1), "(" | "=>"))
    {
        return None;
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
        return None;
    }
    if first.word == "("
        && word(first.after) != "=>"
        && (pair(tokens, start) || bare_name(word(start + 1), word(start + 2)))
    {
        return None;
    }
    if matches!(first.word, "+" | "-") && word(start + 1) == "." {
        return None;
    }
    let mut i = start;
    let mut operand = true;
    while let Some(t) = tokens.get(i) {
        let next = word(i + 1);
        // A computed point can be followed by either relative step.
        // At numeric sites the public parser still sees both signs of ++.
        if !operand
            && matches!(t.word, "+" | "++")
            && (matches!(next, "(" | "[" | "{") || next.starts_with('@') || name(next))
            && ends_point(tokens[i - 1].end())
        {
            break;
        }
        if matches!(t.word, "++" | "--") {
            return Some(t.end());
        }
        if operand {
            match t.word {
                "+" | "-" | "not" => {}
                "(" | "[" | "{" => {
                    if t.after == i + 1 {
                        break;
                    }
                    operand = false;
                }
                s if literal(s) || name(s) => operand = false,
                _ => break,
            }
        } else {
            match t.word {
                ":" if (name(next) || next.starts_with(['\'', '"']))
                    && !tokens[i - 1].word.starts_with(|c: char| c.is_ascii_digit()) =>
                {
                    operand = true
                }
                "+" if next == "(" && pair(tokens, i + 1) => break,
                op if infix(op) => operand = true,
                "(" if t.after > i + 1 => {
                    let previous = tokens[i - 1];
                    if previous.end() != t.start {
                        let field = i >= 2 && word(i - 2) == ":";
                        let callable = field
                            || previous.word.starts_with('@')
                            || matches!(previous.word, ")" | "}");
                        if (callable && ends_point(previous.end()))
                            || (!callable && !name(previous.word))
                        {
                            break;
                        }
                    }
                }
                _ => break,
            }
        }
        i = t.after;
    }
    (i > start).then(|| tokens[i - 1].end())
}
