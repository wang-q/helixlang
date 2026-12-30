//! Chemical notation. All spans address bytes in the whole evaluated string,
//! including parts inside arrow conditions and individual reaction terms.

use std::ops::Range;

type Error = (usize, &'static str);
type Result<T> = std::result::Result<T, Error>;

/// A parsed label or reaction. The input stays paired with its checked spans.
#[derive(Debug, PartialEq)]
pub struct Formula {
    source: String,
    parts: Vec<Part>,
}

impl Formula {
    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn parts(&self) -> &[Part] {
        &self.parts
    }
}

/// A reaction separator, in the direction written by the author.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrow {
    Right,
    Left,
    Both,
    RightLeft,
    Equilibrium,
    LongRight,
    LongLeft,
}

/// A chemical token in reading order. Only arrows can contain other tokens.
#[derive(Debug, PartialEq)]
pub enum Part {
    Isotope {
        mass: Range<usize>,
        number: Range<usize>,
    },
    Element(Range<usize>),
    Count(Range<usize>),
    Bracket(char),
    Charge(Range<usize>),
    Coefficient(Range<usize>),
    Fraction {
        numerator: Range<usize>,
        denominator: Range<usize>,
    },
    Electron,
    State(Range<usize>),
    Gas,
    Precipitate,
    Plus,
    Adduct,
    Arrow {
        kind: Arrow,
        above: Box<[Part]>,
        below: Box<[Part]>,
    },
    Word(Range<usize>),
    Temperature(Range<usize>),
}

fn digits(s: &str, i: &mut usize, base: usize) -> Range<usize> {
    let start = *i;
    while s.as_bytes().get(*i).is_some_and(u8::is_ascii_digit) {
        *i += 1;
    }
    base + start..base + *i
}

/// Parse a single formula without coefficients, states or reaction separators.
pub fn parse(s: &str) -> Result<Formula> {
    let mut parts = Vec::new();
    molecule(s, 0, &mut parts)?;
    Ok(Formula {
        source: s.into(),
        parts,
    })
}

// Work in local coordinates for diagnostics. Store spans relative to the full input.
fn molecule(s: &str, base: usize, parts: &mut Vec<Part>) -> Result<()> {
    let bytes = s.as_bytes();
    let first = parts.len();
    let mut groups = Vec::new();
    let mut i = 0;
    if s.starts_with("^{") {
        i = 2;
        let mass = digits(s, &mut i, base);
        if mass.is_empty() || !s[i..].starts_with("}_{") {
            return Err((i, "expected isotope notation ^{mass}_{number}"));
        }
        i += 3;
        let number = digits(s, &mut i, base);
        if number.is_empty() || !s[i..].starts_with('}') {
            return Err((i, "expected an atomic number followed by '}'"));
        }
        i += 1;
        if !bytes.get(i).is_some_and(u8::is_ascii_uppercase) {
            return Err((i, "expected an element after the isotope"));
        }
        parts.push(Part::Isotope { mass, number });
    }
    while i < bytes.len() {
        let start = i;
        match bytes[i] {
            b'A'..=b'Z' => {
                i += 1;
                if bytes.get(i).is_some_and(u8::is_ascii_lowercase) {
                    i += 1;
                }
                parts.push(Part::Element(base + start..base + i));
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
            b'^' | b'+' | b'-' if parts.len() > first && groups.is_empty() => {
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
                    digits(s, &mut i, base);
                }
                if !matches!(bytes.get(i), Some(b'+' | b'-')) {
                    return Err((i, "expected '+' or '-' in the charge"));
                }
                i += 1;
                parts.push(Part::Charge(base + charge..base + i));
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
        let count = digits(s, &mut i, base);
        if !count.is_empty() {
            parts.push(Part::Count(count));
        }
    }
    if let Some(open) = groups.pop() {
        return Err((open, "unclosed group"));
    }
    if parts.len() == first {
        return Err((0, "expected a chemical formula"));
    }
    Ok(())
}

// Test the longer spellings before their prefixes, e.g. <=>> before <=>.
const ARROWS: [(&str, Arrow); 7] = [
    ("<-->", Arrow::RightLeft),
    ("<=>>", Arrow::LongRight),
    ("<<=>", Arrow::LongLeft),
    ("<=>", Arrow::Equilibrium),
    ("<->", Arrow::Both),
    ("->", Arrow::Right),
    ("<-", Arrow::Left),
];

fn skip_space(s: &str, i: &mut usize) {
    while s.as_bytes().get(*i).is_some_and(u8::is_ascii_whitespace) {
        *i += 1;
    }
}

fn condition(s: &str, i: &mut usize) -> Result<Box<[Part]>> {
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
        return Ok(Box::new([Part::Word(start..end)]));
    }
    if let Some(t) = label.strip_suffix("°C") {
        let t = t.trim_ascii_end();
        if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
            return Err((start, "expected an integer temperature before °C"));
        }
        return Ok(Box::new([Part::Temperature(start..start + t.len())]));
    }
    if label.starts_with(|c: char| c.is_ascii_lowercase()) {
        if let Some(bad) = label.find(|c: char| !c.is_ascii_alphabetic()) {
            return Err((start + bad, "expected a word or chemical formula"));
        }
        Ok(Box::new([Part::Word(start..end)]))
    } else {
        let mut parts = Vec::new();
        molecule(label, start, &mut parts).map_err(|(at, msg)| (start + at, msg))?;
        Ok(parts.into_boxed_slice())
    }
}

fn term(s: &str, i: &mut usize, out: &mut Vec<Part>) -> Result<()> {
    let coeff = digits(s, i, 0);
    if !coeff.is_empty() {
        if s[*i..].starts_with('/') {
            *i += 1;
            let denominator = digits(s, i, 0);
            if s[denominator.clone()].bytes().all(|b| b == b'0') {
                return Err((denominator.start, "expected a nonzero denominator"));
            }
            out.push(Part::Fraction {
                numerator: coeff,
                denominator,
            });
        } else {
            if s[*i..].starts_with('.') {
                *i += 1;
                if digits(s, i, 0).is_empty() {
                    return Err((*i, "expected digits after the decimal point"));
                }
            }
            out.push(Part::Coefficient(coeff.start..*i));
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
        out.push(Part::Electron);
    } else {
        molecule(body, start, out).map_err(|(at, msg)| (start + at, msg))?;
    }
    if state.is_some() {
        out.push(Part::State(start + body.len()..*i));
    }
    Ok(())
}

fn reaction(s: &str) -> Result<Vec<Part>> {
    let mut i = 0;
    let mut out = Vec::new();
    loop {
        skip_space(s, &mut i);
        term(s, &mut i, &mut out)?;
        skip_space(s, &mut i);
        if matches!(s.as_bytes().get(i), Some(b'v' | b'^'))
            && s.as_bytes().get(i + 1).is_none_or(u8::is_ascii_whitespace)
        {
            out.push(if s.as_bytes()[i] == b'v' {
                Part::Precipitate
            } else {
                Part::Gas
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
            out.push(Part::Plus);
            i += 1;
        } else if rest.starts_with(['*', '·']) {
            out.push(Part::Adduct);
            i += rest.chars().next().unwrap().len_utf8();
        } else if let Some(&(arrow, kind)) =
            ARROWS.iter().find(|(a, _)| rest.starts_with(a))
        {
            i += arrow.len();
            let above = if s[i..].starts_with("[][") {
                i += 2;
                Box::default()
            } else if s[i..].starts_with('[') {
                condition(s, &mut i)?
            } else {
                Box::default()
            };
            let below = if s[i..].starts_with('[') {
                let below = condition(s, &mut i)?;
                if s[i..].starts_with('[') {
                    return Err((i, "expected at most two arrow conditions"));
                }
                below
            } else {
                Box::default()
            };
            out.push(Part::Arrow { kind, above, below });
        } else {
            return Err((i, "expected ' + ', an addition dot or a reaction arrow"));
        }
    }
}

/// Parse a chemical equation, keeping the input offset for HXS diagnostics.
pub fn equation(source: &str) -> std::result::Result<Formula, (usize, String)> {
    let parts = reaction(source)
        .map_err(|(at, msg)| (at, format!("Chemical notation at byte {at}: {msg}")))?;
    Ok(Formula {
        source: source.into(),
        parts,
    })
}
