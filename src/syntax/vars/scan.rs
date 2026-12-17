//! Locate statement boundaries, tokens and calls.

use super::Seg;

/// Drops one pair of brackets when they wrap the whole list — `(1, 2, 3)` is a
/// list of three, not one group of three.
pub(super) fn unparen(text: &str) -> &str {
    let t = text.trim();
    let b = t.as_bytes();
    if b.first() != Some(&b'(') {
        return t;
    }
    let mut depth = 0usize;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += 1;
                }
            }
            b'(' => depth += 1,
            b')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return if i + 1 == b.len() { &t[1..i] } else { t };
                }
            }
            _ => {}
        }
        i += 1;
    }
    t
}

/// Where `word` stands on its own, if it does.
pub(super) fn find_word(text: &str, word: &str) -> Option<usize> {
    let mut quoted = false;
    let mut escaped = false;
    let mut comment = false;
    let mut chars = text.char_indices().peekable();
    while let Some((at, ch)) = chars.next() {
        if comment {
            comment = ch != '\n';
            continue;
        }
        if quoted {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                quoted = false;
            }
            continue;
        }
        if ch == '"' {
            quoted = true;
            continue;
        }
        if ch == '/' && chars.peek().is_some_and(|(_, next)| *next == '/') {
            comment = true;
            continue;
        }
        if !text[at..].starts_with(word) {
            continue;
        }
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        if before.is_none_or(char::is_whitespace)
            && after.is_none_or(char::is_whitespace)
        {
            return Some(at);
        }
    }
    None
}

/// Splits on the commas that are not inside brackets or quotes.
pub(super) fn split_top(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += 1;
                }
            }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 => {
                out.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(&text[start..]);
    out
}

/// Cuts the source into statements, ignoring `;` inside strings and comments.
pub(super) fn split(src: &str) -> Vec<Seg> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut text = String::new();
    let mut line = 1u32;
    let mut col = 1u32;
    let mut start = (1u32, 1u32);
    let mut i = 0;
    let mut byte_start = 0;
    let mut began = false;
    while i < chars.len() {
        let c = chars[i];
        if !began {
            start = (line, col);
            began = true;
        }
        if c == '\n' {
            text.push(c);
            line += 1;
            col = 1;
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                text.push(chars[i]);
                i += 1;
                col += 1;
            }
            continue;
        }
        if c == '"' {
            text.push(c);
            i += 1;
            col += 1;
            while i < chars.len() {
                let ch = chars[i];
                text.push(ch);
                i += 1;
                if ch == '\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                if ch == '"' {
                    break;
                }
            }
            continue;
        }
        text.push(c);
        i += 1;
        col += 1;
        // Leave the enclosing group in the output. Only the loop and its
        // closing brace belong to the expander.
        if c == ';'
            || (matches!(c, '{' | '}')
                && begins_with_each(&src[byte_start + text.len()..]))
        {
            byte_start += text.len();
            out.push(Seg {
                line: start.0,
                col: start.1,
                text: std::mem::take(&mut text),
                columns: None,
                each_copy: None,
                own_line: false,
            });
            began = false;
        }
    }
    // Whatever is left after the last `;` is still text the parser reads:
    // trailing blank lines included, which is why this is not trimmed.
    if began {
        out.push(Seg {
            line: start.0,
            col: start.1,
            text,
            columns: None,
            each_copy: None,
            own_line: false,
        });
    }
    out
}

/// Where the first token of a statement starts, after any leading blanks and
/// whole-line comments. An expansion repeats the body, not the comment.
pub(super) fn head(text: &str) -> usize {
    let bytes = text.as_bytes();
    let mut i = 0;
    loop {
        while i < bytes.len() && (bytes[i] as char).is_whitespace() {
            i += 1;
        }
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        return i;
    }
}

/// Every `$name` a statement mentions, with where it appears and whether a
/// bracket comes right after it (`$lines[$key]` — one row, not a run).
pub(super) fn scan(text: &str, line: u32, col: u32) -> Vec<(u32, u32, String, bool)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut line = line;
    let mut col = col;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            line += 1;
            col = 1;
            i += 1;
            continue;
        }
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
                col += 1;
            }
            continue;
        }
        if c == '"' {
            i += 1;
            col += 1;
            while i < chars.len() {
                let ch = chars[i];
                i += 1;
                if ch == '\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                if ch == '"' {
                    break;
                }
            }
            continue;
        }
        if c != '$' {
            i += 1;
            col += 1;
            continue;
        }
        let at = (line, col);
        i += 1;
        let mut name = String::new();
        while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
            name.push(chars[i]);
            i += 1;
        }
        // A field (`:p1`) belongs to the reference, not to the name: the run
        // length and the "did you mean" hint are about `items`. A bracket right
        // after the name (`$lines[$key]`) says the reference names one row of
        // a table, which is why the statement is not repeated once per row —
        // the bracket's own `$` is picked up by the next turn of this loop.
        let indexed = chars.get(i) == Some(&'[');
        let mut tail = 0;
        if chars.get(i) == Some(&':') {
            let mut k = i + 1;
            while k < chars.len() && (chars[k].is_alphanumeric() || chars[k] == '_') {
                k += 1;
            }
            if k > i + 1 {
                tail = k - i;
                i = k;
            }
        }
        col += (name.chars().count() + 1 + tail) as u32;
        if !name.is_empty() {
            out.push((at.0, at.1, name, indexed));
        }
    }
    out
}

/// `<word>(` 从这里开始吗？是就交出右括号的位置和各个参数的范围。
///
/// 参数按**顶层**逗号切（括号里的逗号属于那一臂，比如嵌一条取一），所以一
/// 臂里可以再写一条 `pick` 或 `mix`。名字要一个字一个字对上：`pickle` 不是
/// `pick`。
pub(super) fn call_at(
    chars: &[char],
    at: usize,
    word: &str,
) -> Option<(usize, Vec<(usize, usize)>)> {
    let letters: Vec<char> = word.chars().collect();
    if chars.len() < at + letters.len() || chars[at..at + letters.len()] != letters[..] {
        return None;
    }
    let after = at + letters.len();
    if chars
        .get(after)
        .is_some_and(|c| c.is_alphanumeric() || *c == '_')
    {
        return None;
    }
    let mut open = after;
    while chars.get(open).is_some_and(|c| c.is_whitespace()) {
        open += 1;
    }
    if chars.get(open) != Some(&'(') {
        return None;
    }
    let mut depth = 0i32;
    let mut close = None;
    let mut arms = Vec::new();
    let mut start = open + 1;
    let mut k = open;
    while k < chars.len() {
        match chars[k] {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    arms.push((start, k));
                    close = Some(k);
                    break;
                }
            }
            ',' if depth == 1 => {
                arms.push((start, k));
                start = k + 1;
            }
            _ => {}
        }
        k += 1;
    }
    Some((close?, arms))
}
/// Whether this segment opens a loop rather than drawing something.
pub(super) fn begins_with_each(text: &str) -> bool {
    text[head(text)..]
        .strip_prefix("each")
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_whitespace()))
}
