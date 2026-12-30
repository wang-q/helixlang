//! Parse chemical notation before emitting math for the existing formula layout.
//! All source positions are byte offsets in the evaluated string.

use std::{fmt::Write, ops::Range};

type Error = (usize, &'static str);
type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Part<'a> {
    Element(Range<usize>, Option<(&'a str, &'a str)>),
    Count(&'a str),
    Bracket(char),
    Charge(&'a str),
}

#[derive(Debug)]
pub struct Formula<'a> {
    pub source: &'a str,
    pub parts: Vec<Part<'a>>,
}

fn digits<'a>(s: &'a str, i: &mut usize) -> &'a str {
    let start = *i;
    while s.as_bytes().get(*i).is_some_and(u8::is_ascii_digit) {
        *i += 1;
    }
    &s[start..*i]
}

/// Parse a single formula without coefficients, states or reaction separators.
/// Each element span addresses its spelling in the label, even after a nuclide.
pub fn parse(s: &str) -> Result<Formula<'_>> {
    let bytes = s.as_bytes();
    let mut parts = Vec::new();
    let mut groups = Vec::new();
    let mut i = 0;
    let mut isotope = None;
    if s.starts_with("^{") {
        i = 2;
        let mass = digits(s, &mut i);
        if mass.is_empty() || !s[i..].starts_with("}_{") {
            return Err((i, "expected isotope notation ^{mass}_{number}"));
        }
        i += 3;
        let number = digits(s, &mut i);
        if number.is_empty() || !s[i..].starts_with('}') {
            return Err((i, "expected an atomic number followed by '}'"));
        }
        i += 1;
        if !bytes.get(i).is_some_and(u8::is_ascii_uppercase) {
            return Err((i, "expected an element after the isotope"));
        }
        isotope = Some((mass, number));
    }
    while i < bytes.len() {
        let start = i;
        match bytes[i] {
            b'A'..=b'Z' => {
                i += 1;
                if bytes.get(i).is_some_and(u8::is_ascii_lowercase) {
                    i += 1;
                }
                parts.push(Part::Element(start..i, isotope.take()));
            }
            b'(' | b'[' => {
                groups.push(i);
                parts.push(Part::Bracket(bytes[i] as char));
                i += 1;
                continue;
            }
            b')' | b']' => {
                let Some(open) = groups.pop() else {
                    return Err((i, "unmatched closing bracket"));
                };
                if !matches!((bytes[open], bytes[i]), (b'(', b')') | (b'[', b']')) {
                    return Err((i, "mismatched closing bracket"));
                }
                if open + 1 == i {
                    return Err((i, "empty group"));
                }
                parts.push(Part::Bracket(bytes[i] as char));
                i += 1;
            }
            b'^' | b'+' | b'-' if !parts.is_empty() && groups.is_empty() => {
                let explicit = bytes[i] == b'^';
                if explicit {
                    i += 1;
                }
                let braced = explicit && s[i..].starts_with('{');
                if braced {
                    i += 1;
                }
                let charge = i;
                if explicit {
                    digits(s, &mut i);
                }
                if !matches!(bytes.get(i), Some(b'+' | b'-')) {
                    return Err((i, "expected '+' or '-' in the charge"));
                }
                i += 1;
                parts.push(Part::Charge(&s[charge..i]));
                if braced {
                    if !s[i..].starts_with('}') {
                        return Err((i, "expected '}' after the charge"));
                    }
                    i += 1;
                }
                if i != s.len() {
                    return Err((
                        i,
                        "unexpected content after charge; separate terms with ' + '",
                    ));
                }
                break;
            }
            _ => return Err((i, "expected an element, group or charge")),
        }
        let count = digits(s, &mut i);
        if !count.is_empty() {
            parts.push(Part::Count(count));
        }
    }
    if let Some(open) = groups.pop() {
        return Err((open, "unclosed group"));
    }
    if parts.is_empty() {
        return Err((0, "expected a chemical formula"));
    }
    Ok(Formula { source: s, parts })
}

pub fn tex(f: &Formula, part: &Part) -> String {
    match part {
        Part::Element(span, None) => format!(r"\mathrm{{{}}}", &f.source[span.clone()]),
        Part::Bracket(c) => c.to_string(),
        Part::Count(n) => format!(r"{{\vphantom{{X}}}}_{{{n}}}"),
        Part::Charge(q) => format!(r"{{\vphantom{{X}}}}^{{{q}}}"),
        // Keep the nuclide with its element for left script alignment.
        Part::Element(span, Some((m, z))) => {
            format!(
                r"\leftscripts{{{m}}}{{{z}}}\mathrm{{{}}}",
                &f.source[span.clone()]
            )
        }
    }
}

pub fn formula_tex(f: &Formula) -> String {
    f.parts.iter().map(|part| tex(f, part)).collect()
}

// Test the longer spellings before their prefixes, e.g. <=>> before <=>.
const ARROWS: [(&str, &str); 7] = [
    ("<-->", r"\xrightleftarrows"),
    ("<=>>", r"\xrightequilibrium"),
    ("<<=>", r"\xleftequilibrium"),
    ("<=>", r"\xrightleftharpoons"),
    ("<->", r"\xleftrightarrow"),
    ("->", r"\xrightarrow"),
    ("<-", r"\xleftarrow"),
];

fn skip_space(s: &str, i: &mut usize) {
    while s.as_bytes().get(*i).is_some_and(u8::is_ascii_whitespace) {
        *i += 1;
    }
}

fn condition(s: &str, i: &mut usize) -> Result<String> {
    let open = *i;
    let start = open + 1;
    // Brackets inside a complex ion belong to the formula.
    let mut depth = 0;
    let end = start
        + s[start..]
            .find(|c| {
                match c {
                    '[' => depth += 1,
                    ']' if depth == 0 => return true,
                    ']' => depth -= 1,
                    _ => {}
                }
                false
            })
            .ok_or((open, "unclosed arrow condition"))?;
    let label = &s[start..end];
    *i = end + 1;
    if label.is_empty() {
        return Err((start, "empty arrow condition"));
    }
    if matches!(label, "Δ" | "hν") {
        return Ok(format!(r"\mathrm{{{label}}}"));
    }
    if let Some(t) = label.strip_suffix("°C") {
        let t = t.trim_ascii_end();
        if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
            return Err((start, "expected an integer temperature before °C"));
        }
        return Ok(format!(r"{t}°\mathrm{{C}}"));
    }
    if label.starts_with(|c: char| c.is_ascii_lowercase()) {
        if let Some(bad) = label.find(|c: char| !c.is_ascii_alphabetic()) {
            return Err((start + bad, "expected a word or chemical formula"));
        }
        Ok(format!(r"\mathrm{{{label}}}"))
    } else {
        let f = parse(label).map_err(|(at, msg)| (start + at, msg))?;
        Ok(formula_tex(&f))
    }
}

fn term(s: &str, i: &mut usize, out: &mut String) -> Result<()> {
    let coeff = digits(s, i);
    if !coeff.is_empty() {
        if s[*i..].starts_with('/') {
            *i += 1;
            let start = *i;
            let denominator = digits(s, i);
            if denominator.bytes().all(|b| b == b'0') {
                return Err((start, "expected a nonzero denominator"));
            }
            write!(out, r"\tfrac{{{coeff}}}{{{denominator}}}\,").unwrap();
        } else if s[*i..].starts_with('.') {
            *i += 1;
            let fractional = digits(s, i);
            if fractional.is_empty() {
                return Err((*i, "expected digits after the decimal point"));
            }
            write!(out, r"{coeff}.{fractional}\,").unwrap();
        } else {
            write!(out, r"{coeff}\,").unwrap();
        }
        skip_space(s, i);
    }
    // Keep an attached sign in the formula. Only a separate + joins terms.
    let start = *i;
    while let Some(&c) = s.as_bytes().get(*i) {
        if c.is_ascii_whitespace()
            || matches!(c, b'<' | b'=' | b'*')
            || s[*i..].starts_with("->")
            || s[*i..].starts_with('·')
        {
            break;
        }
        *i += s[*i..].chars().next().unwrap().len_utf8();
    }
    let mut body = &s[start..*i];
    let state = ["(aq)", "(s)", "(l)", "(g)"]
        .into_iter()
        .find(|state| body.ends_with(state));
    if let Some(state) = state {
        body = &body[..body.len() - state.len()];
    }
    if body == "e-" {
        out.push_str(r"\mathrm{e}{\vphantom{X}}^{-}");
    } else {
        let f = parse(body).map_err(|(at, msg)| (start + at, msg))?;
        out.push_str(&formula_tex(&f));
    }
    if let Some(state) = state {
        // Leave 2 mu (5 mu minus 3 mu) before a phase label.
        write!(out, r"\;\!\mathrm{{{state}}}").unwrap();
    }
    Ok(())
}

fn equation(s: &str) -> Result<String> {
    let mut i = 0;
    let mut out = String::new();
    loop {
        skip_space(s, &mut i);
        term(s, &mut i, &mut out)?;
        skip_space(s, &mut i);
        if matches!(s.as_bytes().get(i), Some(b'v' | b'^'))
            && s.as_bytes().get(i + 1).is_none_or(u8::is_ascii_whitespace)
        {
            out.push_str(if s.as_bytes()[i] == b'v' {
                r"\downarrow{}"
            } else {
                r"\uparrow{}"
            });
            i += 1;
            skip_space(s, &mut i);
        }
        let rest = &s[i..];
        if rest.is_empty() {
            return Ok(out);
        }
        if rest.starts_with('+')
            && rest.as_bytes().get(1).is_none_or(u8::is_ascii_whitespace)
        {
            out.push_str("{}+{}");
            i += 1;
        } else if rest.starts_with(['*', '·']) {
            out.push_str(r"\,{\cdot}\,");
            i += rest.chars().next().unwrap().len_utf8();
        } else if let Some((arrow, command)) =
            ARROWS.iter().find(|(a, _)| rest.starts_with(a))
        {
            i += arrow.len();
            out.push_str(command);
            let above = if s[i..].starts_with("[][") {
                i += 2;
                String::new()
            } else if s[i..].starts_with('[') {
                condition(s, &mut i)?
            } else {
                String::new()
            };
            if s[i..].starts_with('[') {
                let below = condition(s, &mut i)?;
                write!(out, "[{{{below}}}]").unwrap();
                if s[i..].starts_with('[') {
                    return Err((i, "expected at most two arrow conditions"));
                }
            }
            write!(out, "{{{above}}}").unwrap();
        } else {
            return Err((i, "expected ' + ', an addition dot or a reaction arrow"));
        }
    }
}

/// Emit only recognized notation, keeping the input offset for HXS diagnostics.
pub fn latex(source: &str) -> std::result::Result<String, (usize, String)> {
    equation(source)
        .map_err(|(at, msg)| (at, format!("Chemical notation at byte {at}: {msg}")))
}
