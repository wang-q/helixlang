//! Read attachment sites in the ASCII labels of the bond experiments.
//! These fixtures use an uppercase glyph followed by any lowercase glyphs.
use crate::{
    MathBox, MathStyle, P,
    ir::{MathPart, Rgba},
    math,
};
use helixlang_syntax::{
    ast::Formula,
    tex::{ParseNode as Node, fragment::Part},
};
use std::ops::Range;

struct Label {
    source: String,
    sites: Vec<(Range<usize>, P)>,
    bounds: MathBox,
}

fn typeset(body: &[Node]) -> helixlang_math::Typeset {
    math::prepare(body, Rgba::rgb(0., 0., 0.), MathStyle::Display)
        .unwrap()
        .typeset(24.)
}

// Only baseline letters in the fixtures are attachment candidates.
// Ignore the scripts and phantoms introduced by the package.
fn letter_spans(nodes: &[Node], spans: &mut Vec<Range<usize>>) {
    for node in nodes {
        match node {
            Node::OrdGroup { body, .. } => letter_spans(body, spans),
            Node::Font { body, .. } => letter_spans(std::slice::from_ref(body), spans),
            Node::MathOrd {
                loc: Some(loc),
                text,
                ..
            } => {
                if text.starts_with(|c: char| c.is_ascii_uppercase()) {
                    spans.push(loc.start..loc.end);
                } else if text.starts_with(|c: char| c.is_ascii_lowercase())
                    && let Some(span) = spans.last_mut()
                    && span.end == loc.start
                {
                    span.end = loc.end;
                }
            }
            _ => {}
        }
    }
}

fn parse(source: &str) -> Result<Label, usize> {
    let formula = Formula::command("ce", source).map_err(|(at, _)| at)?;
    let [Part::Math { body, .. }] = formula.0.parts() else {
        return Err(0);
    };
    let layout = typeset(body);
    let mut sites = Vec::new();
    let mut spans = vec![];
    letter_spans(body, &mut spans);
    let mut spans = spans.into_iter();
    for part in &layout.parts {
        let MathPart::Glyph { at, ch, .. } = part else {
            continue;
        };
        if !ch.is_ascii_uppercase() {
            continue;
        }
        let span = spans.next().ok_or(0usize)?;
        assert!(source[span.clone()].starts_with(*ch), "{source}");
        let symbol =
            math::parse(&format!(r"\mathrm{{{}}}", &source[span.clone()])).unwrap();
        let m = typeset(&symbol).metrics;
        sites.push((span, at.shifted(m.width / 2., (m.ascent - m.descent) / 2.)));
    }
    if sites.is_empty() {
        return Err(0);
    }
    Ok(Label {
        source: source.to_owned(),
        sites,
        bounds: layout.metrics,
    })
}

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
        let label = parse(source).unwrap();
        let (_, center) = label
            .sites
            .iter()
            .find(|(span, _)| span.start == offset && &source[span.clone()] == symbol)
            .unwrap();
        assert!(center.x > 0. && center.x < label.bounds.width, "{source}");
        assert!(
            label.sites.windows(2).all(|w| w[0].1.x < w[1].1.x),
            "{source}"
        );
    }
}

#[test]
fn malformed_labels_point_to_the_offending_byte() {
    for (source, offset) in [
        ("", 0),
        ("Ca{OH2", 2),
        ("CH3}", 3),
        (r"Fe\unknown", 2),
        ("123", 0),
        ("C?", 1),
    ] {
        assert_eq!(parse(source).err(), Some(offset), "{source}");
    }
}

#[test]
fn attachment_sites_use_the_expanded_letters_source_spans() {
    let source = "C% Ignore Me\nCl";
    let label = parse(source).unwrap();
    assert_eq!(label.sites.len(), 2);
    assert_eq!(label.sites[0].0, 0..1);
    assert_eq!(label.sites[1].0, source.find("Cl").unwrap()..source.len());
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
        assert_eq!(parse(s).unwrap().sites.len(), elements, "{s}");
    }
}

pub(crate) mod bonds;
