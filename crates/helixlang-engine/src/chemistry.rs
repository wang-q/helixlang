//! Reuse native chemistry labels in bond experiments.

use chem::{Formula, Part, formula_tex, tex};
use helixlang_syntax::chem;

#[cfg(test)]
use crate::ir::MathPart;
use crate::{MathStyle, ir::Rgba, math};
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
        let rendered = typeset(&formula_tex(&formula));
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

#[test]
fn reaction_uses_the_same_labels() {
    for s in [
        "NH4+ + OH- -> NH3 + H2O",
        "2H2 + O2 -> 2H2O",
        "CH3COOH + NaOH -> CH3COONa + H2O",
    ] {
        assert!(!typeset(&chem::latex(s).unwrap()).parts.is_empty());
    }
    let bad = "H2 + O2 -> 2Ca(OH2";
    assert_eq!(chem::latex(bad).unwrap_err().0, bad.find('(').unwrap());
}

#[test]
fn element_occurrences_are_kept_separate() {
    for (s, elements) in [
        ("CH3", 2),
        ("H3C", 2),
        ("Cl", 1),
        ("CH3COOH", 6),
        ("Ca(OH)2", 3),
    ] {
        assert_eq!(measure(&parse(s).unwrap()).len(), elements, "{s}");
    }
}

pub(crate) mod bonds;
