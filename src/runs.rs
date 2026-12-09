//! A string that holds more than one line, and more than one ink.
//!
//! TikZ gets both from TeX: `align=center` plus `\\` for the lines, and
//! `\textcolor` for the words that change colour mid-sentence. A figure that
//! says "the **capacity** is replaced by **two places**" needs the second one —
//! colour is half of what that caption means.
//!
//! The markup is two things, both inside the string:
//!
//! - `\n` breaks the line;
//! - `[ink|words]` lets `words` wear the colour `ink`.
//!
//! A literal `[` is `\[` and a literal backslash is `\\`. Anything else after a
//! backslash is kept as written, so a string that already had a backslash in it
//! still reads the way it did.
//!
//! Parsing stops at [`Run`]s: an ink is a *name* here, and resolving it is the
//! caller's job, because that is where the palette and the diagnostic live.

use std::fmt;

/// One run of words wearing one ink, or the sentence's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The words, escapes already resolved.
    pub text: String,
    /// The colour named in `[…]`, unresolved. `None` is the sentence's ink.
    pub ink: Option<String>,
}

/// A parse failure, with the offending piece quoted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bad {
    /// What went wrong, in one sentence.
    pub msg: String,
}

impl fmt::Display for Bad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.msg)
    }
}

const HINT: &str = "换色的字写 `[颜色|字]`，字面的 `[` 写 `\\[`";

/// Splits a string into lines of runs.
///
/// One line of one run is what almost every `text` is, and it comes back as
/// `[[Run]]` with no ink — the caller draws that one the way it always did.
pub fn parse(text: &str) -> Result<Vec<Vec<Run>>, Bad> {
    let mut lines: Vec<Vec<Run>> = vec![Vec::new()];
    let mut buf = String::new();
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => match chars.next() {
                Some('n') => {
                    flush(&mut lines, &mut buf, None);
                    lines.push(Vec::new());
                }
                Some('[') => buf.push('['),
                Some('\\') => buf.push('\\'),
                // Nothing else is an escape: keep what was written.
                Some(other) => {
                    buf.push('\\');
                    buf.push(other);
                }
                None => buf.push('\\'),
            },
            '[' => {
                let mut inner = String::new();
                let mut closed = false;
                for ch in chars.by_ref() {
                    if ch == ']' {
                        closed = true;
                        break;
                    }
                    inner.push(ch);
                }
                if !closed {
                    return Err(Bad {
                        msg: format!("有一个 `[` 没有关上：{HINT}"),
                    });
                }
                let Some((ink, words)) = inner.split_once('|') else {
                    return Err(Bad {
                        msg: format!("`[{inner}]` 里少一个 `|`：{HINT}"),
                    });
                };
                let ink = ink.trim();
                if ink.is_empty() {
                    return Err(Bad {
                        msg: format!("`[{inner}]` 的 `|` 前面要写颜色名：{HINT}"),
                    });
                }
                // What came before the span belongs to the sentence's ink;
                // the span's words go into the buffer and are flushed at its
                // `]`, so an empty span pushes nothing at all.
                flush(&mut lines, &mut buf, None);
                buf.push_str(words);
                flush(&mut lines, &mut buf, Some(ink.to_string()));
            }
            _ => buf.push(ch),
        }
    }
    flush(&mut lines, &mut buf, None);
    Ok(lines)
}

/// Hands whatever is in `buf` to the last line, wearing `ink`.
fn flush(lines: &mut [Vec<Run>], buf: &mut String, ink: Option<String>) {
    if buf.is_empty() {
        return;
    }
    let Some(line) = lines.last_mut() else {
        return;
    };
    line.push(Run {
        text: std::mem::take(buf),
        ink,
    });
}

/// One line's runs, joined back into the sentence they were written as.
///
/// Only for messages and tests: the figure wants the runs, not the string.
pub fn plain(line: &[Run]) -> String {
    line.iter().map(|r| r.text.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_string_is_one_line_of_one_run() {
        let lines = parse("hello").unwrap();
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].len(), 1);
        assert_eq!(lines[0][0].text, "hello");
        assert!(lines[0][0].ink.is_none());
    }

    #[test]
    fn a_backslash_n_breaks_the_line() {
        let lines = parse(r"a\nb").unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0][0].text, "a");
        assert_eq!(lines[1][0].text, "b");
    }

    #[test]
    fn a_bracket_names_the_ink_of_its_words() {
        let lines = parse("the [miss|capacity] by").unwrap();
        assert_eq!(lines[0].len(), 3);
        assert_eq!(lines[0][0].text, "the ");
        assert!(lines[0][0].ink.is_none());
        assert_eq!(lines[0][1].text, "capacity");
        assert_eq!(lines[0][1].ink.as_deref(), Some("miss"));
        assert_eq!(lines[0][2].text, " by");
        assert_eq!(plain(&lines[0]), "the capacity by");
    }

    #[test]
    fn an_escaped_bracket_is_a_bracket() {
        let lines = parse(r"a \[b] c").unwrap();
        assert_eq!(lines[0].len(), 1);
        assert_eq!(lines[0][0].text, "a [b] c");
    }

    #[test]
    fn a_backslash_that_is_not_an_escape_stays() {
        let lines = parse(r"C:\temp").unwrap();
        assert_eq!(lines[0][0].text, r"C:\temp");
    }

    #[test]
    fn an_unclosed_bracket_says_so() {
        let bad = parse("[miss|capacity").unwrap_err();
        assert!(bad.msg.contains("没有关上"), "{bad}");
    }

    #[test]
    fn a_bracket_without_a_bar_says_so() {
        let bad = parse("[miss capacity]").unwrap_err();
        assert!(bad.msg.contains("少一个 `|`"), "{bad}");
    }

    #[test]
    fn a_blank_line_is_a_line() {
        let lines = parse(r"a\n\nb").unwrap();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1].len(), 0);
    }
}
