//! Compare the native parser with RaTeX and reuse its labels in bond experiments.

#[path = "../src/syntax/chem.rs"]
mod chem;
use chem::{Formula, Part, formula_tex, tex};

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

fn parse(s: &str) -> Result<Formula<'_>, usize> {
    chem::parse(s).map_err(|(at, _)| at)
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

#[test]
fn reaction_uses_the_same_labels() {
    for s in [
        "NH4+ + OH- -> NH3 + H2O",
        "2H2 + O2 -> 2H2O",
        "CH3COOH + NaOH -> CH3COONa + H2O",
    ] {
        check_layout(s, &chem::latex(s).unwrap());
    }
    let bad = "H2 + O2 -> 2Ca(OH2";
    assert_eq!(chem::latex(bad).unwrap_err().0, bad.find('(').unwrap());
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
