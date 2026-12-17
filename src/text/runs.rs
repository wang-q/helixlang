//! A string that holds more than one line, more than one ink, and more than one
//! cut.
//!
//! TikZ gets all three from TeX: `align=center` plus `\\` for the lines,
//! `\textcolor` for the words that change colour mid-sentence, and `\textbf` /
//! `\emph` for the words that change weight or lean. A figure that says "the
//! **capacity** is replaced by *two places*" needs the last two — they are as
//! much of what a caption means as the colour is.
//!
//! The markup is three things, all inside the string:
//!
//! - `\n` breaks the line;
//! - `[words]{color=ink}` sets the colour of `words`;
//! - `[words]{cut=bold}`, `{cut=italic}`, `{cut=bold-italic}` set their cut,
//!   and the two axes can be written together: `{color=warm cut=bold}`.
//!
//! The attributes sit *after* the words, the way Pandoc's bracketed spans and
//! djot's spans put them (`[français]{lang=fr}`). The bracket holds words and
//! nothing else, so there is no separator to invent and no second meaning for
//! `[` to carry.
//!
//! Spans nest, because prose does: the italic sentence of a caption has a
//! coloured phrase inside it, and that phrase is still italic. A span that says
//! nothing about one axis leaves that axis as the sentence had it.
//!
//! A literal `[` is `\[` and a literal backslash is `\\`. Anything else after a
//! backslash is kept as written, so a string that already had a backslash in it
//! still reads the way it did.
//!
//! Parsing stops at [`Run`]s: an ink is a *name* here, and resolving it is the
//! caller's job, because that is where the palette and the diagnostic live.

use std::fmt;

use crate::font::Cut;

/// One run of words wearing one ink, in one cut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The words, escapes already resolved.
    pub text: String,
    /// The colour named in `{color=…}`, unresolved. `None` is the sentence's ink.
    pub ink: Option<String>,
    /// The cut the words are set in: inherited from the span they sit in, if
    /// any.
    pub cut: Cut,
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

const HINT: &str = "Attributes follow the bracketed words: `[words]{color=ink}`, `[words]{cut=bold}`, `[words]{cut=italic}`; write a literal `[` as `\\[`";

/// The two things a span can set, and the state that inherits them.
#[derive(Clone, PartialEq, Eq)]
struct Worn {
    ink: Option<String>,
    cut: Cut,
}

/// One piece of a string, once every `[` has been paired with its `]`.
enum Piece {
    /// Words, escapes already resolved.
    Text(String),
    Newline,
    /// A span opens here: what it asks for, if anything.
    Open(Option<String>, Option<Cut>),
    /// The `]` that ends the innermost span.
    Close,
}

/// Splits a string into lines of runs.
///
/// One line of one run is what almost every `text` is, and it comes back as
/// `[[Run]]` with no ink and a plain cut — the caller draws that one the way it
/// always did.
pub fn parse(text: &str) -> Result<Vec<Vec<Run>>, Bad> {
    parse_with_cut(text, Cut::Plain)
}

pub(crate) fn parse_with_cut(text: &str, cut: Cut) -> Result<Vec<Vec<Run>>, Bad> {
    let chars: Vec<char> = text.chars().collect();
    let pieces = lex(&chars)?;

    let mut lines: Vec<Vec<Run>> = vec![Vec::new()];
    let mut buf = String::new();
    let mut worn = Worn { ink: None, cut };
    let mut open: Vec<Worn> = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Text(s) => buf.push_str(&s),
            Piece::Newline => {
                flush(&mut lines, &mut buf, &worn);
                lines.push(Vec::new());
            }
            Piece::Open(ink, cut) => {
                // What came before the span belongs to the enclosing state.
                flush(&mut lines, &mut buf, &worn);
                open.push(worn.clone());
                worn = Worn {
                    // A span that names no ink keeps the ink it was written in;
                    // the sentence's own ink is `None`, and it inherits too.
                    ink: ink.or(worn.ink),
                    cut: cut.unwrap_or(worn.cut),
                };
            }
            Piece::Close => {
                flush(&mut lines, &mut buf, &worn);
                worn = open.pop().expect("lex pairs every `]`");
            }
        }
    }
    debug_assert!(open.is_empty(), "lex pairs every `]`");
    flush(&mut lines, &mut buf, &worn);
    Ok(lines)
}

/// Turns the string into pieces: every `[` is paired with its `]`, and the
/// attributes that follow that `]` are read there.
///
/// A `]` that closes nothing is a bracket, so a string that escaped its `[`
/// still reads the way it did. A `{` that does not follow a `]` is a brace.
fn lex(cs: &[char]) -> Result<Vec<Piece>, Bad> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut i = 0;
    while i < cs.len() {
        let ch = cs[i];
        i += 1;
        match ch {
            '\\' => {
                let Some(&next) = cs.get(i) else {
                    buf.push('\\');
                    break;
                };
                i += 1;
                match next {
                    'n' => {
                        pour(&mut out, &mut buf);
                        out.push(Piece::Newline);
                    }
                    '[' => buf.push('['),
                    '\\' => buf.push('\\'),
                    // Nothing else is an escape: keep what was written.
                    other => {
                        buf.push('\\');
                        buf.push(other);
                    }
                }
            }
            '[' => {
                // Find the `]` that closes this one, skipping escaped pairs so
                // that `\[` is not counted as an opening bracket.
                let start = i;
                let mut depth = 1usize;
                let mut j = i;
                while j < cs.len() {
                    match cs[j] {
                        '\\' => j += 2,
                        '[' => {
                            depth += 1;
                            j += 1;
                        }
                        ']' => {
                            depth -= 1;
                            j += 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => j += 1,
                    }
                }
                if depth > 0 {
                    return Err(Bad {
                        msg: format!("A `[` is not closed: {HINT}"),
                    });
                }
                let end = j - 1;
                if start == end {
                    return Err(Bad {
                        msg: format!("`[]` contains no words: {HINT}"),
                    });
                }
                // The attributes follow the `]` at once. A space between them
                // would make `[a] {b}` two things, and this language does not
                // guess which.
                if cs.get(j) != Some(&'{') {
                    let words: String = cs[start..end].iter().collect();
                    return Err(Bad {
                        msg: format!(
                            "`[{words}]` must be followed by `{{…}}` to say how these words are styled: {HINT}"
                        ),
                    });
                }
                let mut k = j + 1;
                let mut attrs = String::new();
                while let Some(&c) = cs.get(k) {
                    if c == '}' {
                        break;
                    }
                    attrs.push(c);
                    k += 1;
                }
                if cs.get(k) != Some(&'}') {
                    return Err(Bad {
                        msg: format!("A `{{` is not closed: {HINT}"),
                    });
                }
                let (ink, cut) = spoken(&attrs)?;
                pour(&mut out, &mut buf);
                out.push(Piece::Open(ink, cut));
                // The words between the brackets are a string of their own: they
                // may hold spans, and they may hold a line break.
                out.extend(lex(&cs[start..end])?);
                out.push(Piece::Close);
                i = k + 1;
            }
            _ => buf.push(ch),
        }
    }
    pour(&mut out, &mut buf);
    Ok(out)
}

/// What a span asks for: an ink, a cut, or both.
///
/// The attributes are key/value pairs, and the keys are the two the sentence
/// already has words for: `color=` takes a palette name, `cut=` takes one of
/// three. Both are checked here, so that a span never reaches the compiler
/// asking for something the palette has no answer for.
fn spoken(attrs: &str) -> Result<(Option<String>, Option<Cut>), Bad> {
    let mut ink = None;
    let mut cut = None;
    for item in attrs.split_whitespace() {
        let Some((key, value)) = item.split_once('=') else {
            return Err(Bad {
                msg: format!("`{item}` in `{{{attrs}}}` is not `key=value`: {HINT}"),
            });
        };
        match key {
            "color" => {
                if ink.is_some() {
                    return Err(Bad {
                        msg: format!(
                            "Only one `color=` may be written in `{{{attrs}}}`: {HINT}"
                        ),
                    });
                }
                if value.is_empty() {
                    return Err(Bad {
                        msg: format!(
                            "`color=` must be followed by a color name: {HINT}"
                        ),
                    });
                }
                ink = Some(value.to_string());
            }
            "cut" => {
                if cut.is_some() {
                    return Err(Bad {
                        msg: format!(
                            "Only one `cut=` may be written in `{{{attrs}}}`: {HINT}"
                        ),
                    });
                }
                let Some(parsed) = Cut::from_word(value) else {
                    return Err(Bad {
                        msg: format!(
                            "`cut=` accepts `plain`, `bold`, `italic`, `bold-italic`; not `{value}`: {HINT}"
                        ),
                    });
                };
                cut = Some(parsed);
            }
            other => {
                return Err(Bad {
                    msg: format!(
                        "Inline spans have only `color=` and `cut=`; there is no `{other}=`: {HINT}"
                    ),
                });
            }
        }
    }
    if ink.is_none() && cut.is_none() {
        return Err(Bad {
            msg: format!("Write `color=` or `cut=` in `{{{attrs}}}`: {HINT}"),
        });
    }
    Ok((ink, cut))
}

/// Hands whatever is in `buf` to the pieces, unless it is empty.
fn pour(out: &mut Vec<Piece>, buf: &mut String) {
    if !buf.is_empty() {
        out.push(Piece::Text(std::mem::take(buf)));
    }
}

/// Hands whatever is in `buf` to the last line, wearing `worn`.
fn flush(lines: &mut [Vec<Run>], buf: &mut String, worn: &Worn) {
    if buf.is_empty() {
        return;
    }
    let Some(line) = lines.last_mut() else {
        return;
    };
    line.push(Run {
        text: std::mem::take(buf),
        ink: worn.ink.clone(),
        cut: worn.cut,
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
        assert_eq!(lines[0][0].cut, Cut::Plain);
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
        let lines = parse("the [capacity]{color=miss} by").unwrap();
        assert_eq!(lines[0].len(), 3);
        assert_eq!(lines[0][0].text, "the ");
        assert!(lines[0][0].ink.is_none());
        assert_eq!(lines[0][1].text, "capacity");
        assert_eq!(lines[0][1].ink.as_deref(), Some("miss"));
        assert_eq!(lines[0][1].cut, Cut::Plain);
        assert_eq!(lines[0][2].text, " by");
        assert_eq!(plain(&lines[0]), "the capacity by");
    }

    #[test]
    fn a_bold_span_sets_the_cut_and_leaves_the_ink_alone() {
        let lines = parse("[Proposition I]{cut=bold}").unwrap();
        assert_eq!(lines[0].len(), 1);
        assert_eq!(lines[0][0].text, "Proposition I");
        assert!(lines[0][0].ink.is_none());
        assert_eq!(lines[0][0].cut, Cut::Bold);
    }

    #[test]
    fn the_two_axes_can_be_written_together() {
        let lines = parse("[x]{cut=bold-italic}").unwrap();
        assert_eq!(lines[0][0].cut, Cut::BoldItalic);
    }

    #[test]
    fn a_span_can_name_a_colour_and_a_cut() {
        let lines = parse("a [x]{color=warm cut=bold} b").unwrap();
        assert_eq!(lines[0].len(), 3);
        assert_eq!(lines[0][1].ink.as_deref(), Some("warm"));
        assert_eq!(lines[0][1].cut, Cut::Bold);
        // The order of the two keys does not matter.
        let lines = parse("a [x]{cut=bold color=warm} b").unwrap();
        assert_eq!(lines[0][1].ink.as_deref(), Some("warm"));
        assert_eq!(lines[0][1].cut, Cut::Bold);
    }

    #[test]
    fn a_span_inside_a_span_keeps_what_it_does_not_say() {
        // The sentence's own shape: an italic line with a coloured phrase in it.
        let lines =
            parse("[To construct an [equilateral triangle]{color=warm} on]{cut=italic}")
                .unwrap();
        let runs = &lines[0];
        assert_eq!(runs.len(), 3);
        assert_eq!(runs[0].text, "To construct an ");
        assert_eq!(runs[0].cut, Cut::Italic);
        assert!(runs[0].ink.is_none());
        assert_eq!(runs[1].text, "equilateral triangle");
        assert_eq!(runs[1].ink.as_deref(), Some("warm"));
        assert_eq!(runs[1].cut, Cut::Italic);
        assert_eq!(runs[2].text, " on");
        assert!(runs[2].ink.is_none());
        assert_eq!(runs[2].cut, Cut::Italic);
    }

    #[test]
    fn a_span_inside_a_span_can_add_a_cut() {
        let lines = parse("[a [b]{cut=bold} c]{color=warm}").unwrap();
        let runs = &lines[0];
        assert_eq!(runs.len(), 3);
        assert_eq!(
            (runs[1].ink.as_deref(), runs[1].cut),
            (Some("warm"), Cut::Bold)
        );
        assert_eq!(
            (runs[2].ink.as_deref(), runs[2].cut),
            (Some("warm"), Cut::Plain)
        );
    }

    #[test]
    fn an_escaped_bracket_is_a_bracket() {
        let lines = parse(r"a \[b] c").unwrap();
        assert_eq!(lines[0].len(), 1);
        assert_eq!(lines[0][0].text, "a [b] c");
    }

    #[test]
    fn a_brace_of_its_own_is_a_brace() {
        // Only a `{` that follows a `]` is attributes; prose keeps its braces.
        let lines = parse("a {b} c").unwrap();
        assert_eq!(lines[0].len(), 1);
        assert_eq!(lines[0][0].text, "a {b} c");
    }

    #[test]
    fn a_backslash_that_is_not_an_escape_stays() {
        let lines = parse(r"C:\temp").unwrap();
        assert_eq!(lines[0][0].text, r"C:\temp");
    }

    #[test]
    fn an_unclosed_bracket_says_so() {
        let bad = parse("the [capacity").unwrap_err();
        assert!(bad.msg.contains("`[` is not closed"), "{bad}");
    }

    #[test]
    fn an_unclosed_brace_says_so() {
        let bad = parse("[capacity]{color=miss").unwrap_err();
        assert!(bad.msg.contains("`{` is not closed"), "{bad}");
    }

    #[test]
    fn a_span_without_attributes_says_so() {
        let bad = parse("[capacity]").unwrap_err();
        assert!(bad.msg.contains("must be followed by"), "{bad}");
    }

    #[test]
    fn a_span_of_no_words_says_so() {
        let bad = parse("[]{color=warm}").unwrap_err();
        assert!(bad.msg.contains("no words"), "{bad}");
    }

    #[test]
    fn a_span_of_no_attributes_says_so() {
        let bad = parse("[x]{}").unwrap_err();
        assert!(bad.msg.contains("`color=` or `cut=`"), "{bad}");
    }

    #[test]
    fn two_colours_in_one_span_say_so() {
        let bad = parse("[x]{color=warm color=miss}").unwrap_err();
        assert!(bad.msg.contains("Only one `color=`"), "{bad}");
    }

    #[test]
    fn a_key_that_is_not_one_of_the_two_says_so() {
        let bad = parse("[x]{ink=warm}").unwrap_err();
        assert!(bad.msg.contains("only `color=` and `cut=`"), "{bad}");
    }

    #[test]
    fn a_cut_that_is_not_one_of_three_says_so() {
        let bad = parse("[x]{cut=heavy}").unwrap_err();
        assert!(bad.msg.contains("`cut=` accepts"), "{bad}");
    }

    #[test]
    fn a_blank_line_is_a_line() {
        let lines = parse(r"a\n\nb").unwrap();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1].len(), 0);
    }
}
