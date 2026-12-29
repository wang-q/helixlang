//! Design experiment for shared formula labels. No new HXS syntax.

use helixlang::{
    MathStyle,
    ir::{MathPart, Rgba},
    math,
};
use std::ops::Range;

#[test]
fn labels_keep_the_selected_element_in_both_orders() {
    for (source, symbol, offset) in [
        ("CH3", "C", 0),
        ("H3C", "C", 2),
        ("OH", "O", 0),
        ("HO", "O", 1),
        ("NH2", "N", 0),
        ("H2N", "N", 2),
        ("COOH", "C", 0),
        ("HOOC", "C", 3),
        ("Cl", "Cl", 0),
        ("Fe^3+", "Fe", 0),
        ("NH4+", "N", 0),
        ("^{14}_{6}CH3", "C", 9),
        ("Ca(OH)2", "O", 3),
        ("CH3COOH", "C", 3),
    ] {
        let formula = parse(source).unwrap();
        let layout = measure(&formula);
        let x = layout
            .iter()
            .find(|(span, _)| span.start == offset && &source[span.clone()] == symbol)
            .unwrap()
            .1;
        println!("{source} {symbol} {x:.3}");
        let rendered = typeset(&format!(r"\ce{{{source}}}"));
        let anchors: Vec<_> = rendered
            .parts
            .iter()
            .filter_map(|p| match p {
                MathPart::Glyph { at, ch, .. } if ch.is_ascii_uppercase() => Some(at.x),
                _ => None,
            })
            .collect();
        assert_eq!(layout.len(), anchors.len());
        for ((_, left), right) in layout.iter().zip(anchors) {
            assert!((left - right).abs() < 0.001, "{source} {left} vs {right}");
        }
        check_layout(source, &formula_tex(&formula));
    }
}

#[test]
fn malformed_labels_point_to_the_offending_byte() {
    for (source, offset) in [
        ("", 0),
        ("Ca(OH2", 2),
        ("CH3)", 3),
        ("Fe^3", 4),
        ("2H2O", 0),
        ("C()", 2),
        ("C-C", 2),
        ("Cl++", 3),
        ("^{14}_{6}", 9),
        ("^{14}_{}C", 7),
    ] {
        assert_eq!(parse(source).unwrap_err(), offset, "{source}");
    }
}

#[derive(Debug)]
enum Part<'a> {
    Element(Range<usize>, Option<(&'a str, &'a str)>),
    Count(&'a str),
    Open,
    Close,
    Charge(&'a str),
}

#[derive(Debug)]
struct Formula<'a> {
    source: &'a str,
    parts: Vec<Part<'a>>,
}

fn digits<'a>(s: &'a str, i: &mut usize) -> &'a str {
    let start = *i;
    while s.as_bytes().get(*i).is_some_and(u8::is_ascii_digit) {
        *i += 1;
    }
    &s[start..*i]
}

// Only the spellings under comparison, with byte offsets in the original label.
fn parse(s: &str) -> Result<Formula<'_>, usize> {
    let bytes = s.as_bytes();
    let mut parts = Vec::new();
    let mut groups = Vec::new();
    let mut i = 0;
    let mut isotope = None;
    if s.starts_with("^{") {
        i = 2;
        let mass = digits(s, &mut i);
        if mass.is_empty() || !s[i..].starts_with("}_{") {
            return Err(i);
        }
        i += 3;
        let number = digits(s, &mut i);
        if number.is_empty() || !s[i..].starts_with('}') {
            return Err(i);
        }
        i += 1;
        if !bytes.get(i).is_some_and(u8::is_ascii_uppercase) {
            return Err(i);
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
            b'(' => {
                groups.push(i);
                parts.push(Part::Open);
                i += 1;
                continue;
            }
            b')' => {
                if groups.pop().is_none_or(|open| open + 1 == i) {
                    return Err(i);
                }
                parts.push(Part::Close);
                i += 1;
            }
            b'^' | b'+' | b'-' if !parts.is_empty() && groups.is_empty() => {
                if bytes[i] == b'^' {
                    i += 1;
                }
                let charge = i;
                if charge > start {
                    digits(s, &mut i);
                }
                if !matches!(bytes.get(i), Some(b'+' | b'-')) {
                    return Err(i);
                }
                i += 1;
                if i != s.len() {
                    return Err(i);
                }
                parts.push(Part::Charge(&s[charge..i]));
                break;
            }
            _ => return Err(i),
        }
        let count = digits(s, &mut i);
        if !count.is_empty() {
            parts.push(Part::Count(count));
        }
    }
    if let Some(open) = groups.pop() {
        return Err(open);
    }
    if parts.is_empty() {
        return Err(0);
    }
    Ok(Formula { source: s, parts })
}

fn tex(formula: &Formula, part: &Part) -> String {
    match part {
        Part::Element(span, None) => {
            format!(r"\mathrm{{{}}}", &formula.source[span.clone()])
        }
        Part::Open => "(".into(),
        Part::Close => ")".into(),
        Part::Count(n) => format!(r"{{\vphantom{{X}}}}_{{{n}}}"),
        Part::Charge(q) => format!(r"{{\vphantom{{X}}}}^{{{q}}}"),
        Part::Element(span, Some((m, z))) => {
            format!(r"\ce{{^{{{m}}}_{{{z}}}{}}}", &formula.source[span.clone()])
        }
    }
}

fn typeset(s: &str) -> math::Typeset {
    math::typeset(s, 24., Rgba::rgb(0., 0., 0.), MathStyle::Display).unwrap()
}

fn measure(f: &Formula) -> Vec<(Range<usize>, f32)> {
    let mut x = 0.;
    let mut result = Vec::new();
    for part in &f.parts {
        let piece = typeset(&tex(f, part));
        if let Part::Element(span, isotope) = part {
            // The symbol finishes the piece, including when a nuclide precedes it.
            let symbol = &f.source[span.clone()];
            let width = if isotope.is_none() {
                piece.metrics.width
            } else {
                typeset(&format!(r"\mathrm{{{symbol}}}")).metrics.width
            };
            result.push((span.clone(), x + (piece.metrics.width - width)));
        }
        x += piece.metrics.width;
    }
    result
}

fn formula_tex(f: &Formula) -> String {
    f.parts.iter().map(|p| tex(f, p)).collect()
}

fn check_layout(source: &str, explicit: &str) {
    let a = typeset(&format!(r"\ce{{{source}}}"));
    let b = typeset(explicit);
    let close = |x: f32, y: f32| assert!((x - y).abs() < 0.001, "{source} {x} != {y}");
    close(a.metrics.width, b.metrics.width);
    close(a.metrics.ascent, b.metrics.ascent);
    close(a.metrics.descent, b.metrics.descent);
    let svg = |input: &str| {
        math::fragment(input, 24., Rgba::rgb(0., 0., 0.), MathStyle::Display)
            .unwrap()
            .body
    };
    assert!(
        svg(&format!(r"\ce{{{source}}}")) == svg(explicit),
        "{source} SVG"
    );
    assert_eq!(a.parts.len(), b.parts.len(), "{source}");
    for (p, q) in a.parts.iter().zip(&b.parts) {
        match (p, q) {
            (
                MathPart::Glyph {
                    at, ch, size, face, ..
                },
                MathPart::Glyph {
                    at: t,
                    ch: c,
                    size: s,
                    face: g,
                    ..
                },
            ) => {
                assert_eq!((ch, face), (c, g), "{source}");
                close(at.x, t.x);
                close(at.y, t.y);
                close(*size, *s);
            }
            (MathPart::Path { cmds, .. }, MathPart::Path { cmds: other, .. }) => {
                assert_eq!(cmds.len(), other.len())
            }
            _ => panic!("{source} unexpected parts {p:?} {q:?}"),
        }
    }
}

// A single forward arrow and space-separated terms suffice for this comparison.
fn reaction_tex(source: &str) -> Result<String, usize> {
    let (left, right) = source.split_once(" -> ").ok_or(source.len())?;
    let mut tex = String::new();
    let mut offset = 0;
    for side in [left, right] {
        if offset > 0 {
            tex.push_str(r"\xrightarrow{}");
            offset += 4;
        }
        for (index, term) in side.split(" + ").enumerate() {
            if index > 0 {
                tex.push_str("{}+{}");
                offset += 3;
            }
            let mut start = 0;
            let coefficient = digits(term, &mut start);
            if start > 0 {
                tex.push_str(coefficient);
                tex.push_str(r"\,");
            }
            let f = parse(&term[start..]).map_err(|at| offset + start + at)?;
            tex.push_str(&formula_tex(&f));
            offset += term.len();
        }
    }
    Ok(tex)
}

#[test]
fn reaction_uses_the_same_labels() {
    for s in [
        "NH4+ + OH- -> NH3 + H2O",
        "2H2 + O2 -> 2H2O",
        "CH3COOH + NaOH -> CH3COONa + H2O",
    ] {
        check_layout(s, &reaction_tex(s).unwrap());
    }
    let bad = "H2 + O2 -> 2Ca(OH2";
    assert_eq!(reaction_tex(bad), Err(bad.find('(').unwrap()));
}

#[test]
fn chemical_typesetting_items_do_not_identify_element_occurrences() {
    use ratex_parser::mhchem::{ParserCtx, data};
    let ctx = ParserCtx { data: data() };
    for (s, items, elements) in [
        ("CH3", 1, 2),
        ("H3C", 2, 2),
        ("Cl", 1, 1),
        ("CH3COOH", 2, 6),
        ("Ca(OH)2", 2, 3),
    ] {
        assert_eq!(ctx.go(s, "ce").unwrap().len(), items, "{s}");
        assert_eq!(measure(&parse(s).unwrap()).len(), elements, "{s}");
    }
}

#[path = "chemistry/bonds.rs"]
mod bonds;
