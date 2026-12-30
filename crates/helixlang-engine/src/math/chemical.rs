//! Lower checked chemical notation to layout nodes, in reading order.
use helixlang_math::node::{
    Arrow, AtomFamily, FontId, Glyph, Measurement, Mode, Node, Overlap, StyleStr,
};
use helixlang_syntax::chem::{self, Part};

fn symbol(ch: char) -> Node {
    let glyph = Glyph::new(if ch == '-' { '−' } else { ch });
    let mode = Mode::Math;
    let family = match ch {
        '(' | '[' => AtomFamily::Open,
        ')' | ']' => AtomFamily::Close,
        '+' | '-' | '⋅' => AtomFamily::Bin,
        '↑' | '↓' => AtomFamily::Rel,
        _ => return Node::Ord { mode, glyph },
    };
    Node::Atom {
        mode,
        family,
        glyph,
    }
}

fn group(body: Vec<Node>) -> Node {
    Node::OrdGroup { body }
}

fn symbols(text: &str) -> Node {
    group(text.chars().map(symbol).collect())
}

fn upright(text: &str) -> Node {
    let mut chars = text.chars();
    let body = match (chars.next(), chars.next()) {
        (Some(ch), None) => symbol(ch),
        _ => symbols(text),
    };
    Node::Font {
        font: Some(FontId::MainRegular),
        body: Box::new(body),
    }
}

fn gap(mu: f64) -> Node {
    Node::Kern {
        dimension: Measurement::Mu(mu),
    }
}

fn strut(ch: char) -> Node {
    Node::VPhantom {
        body: Box::new(symbol(ch)),
    }
}

// A count and a following charge occupy separate columns. Use the height
// of a capital for both, even after a closing bracket.
fn scripts(sup: Option<Node>, sub: Option<Node>) -> Node {
    Node::SupSub {
        base: Some(Box::new(strut('X'))),
        sup: sup.map(Box::new),
        sub: sub.map(Box::new),
    }
}

// Reserve the wider script's advance, then end both numbers at that edge.
// The digit-height strut fixes the separation of the two baselines.
fn isotope(mass: &str, number: &str) -> [Node; 2] {
    let smash = |body, depth| Node::Smash {
        body: Box::new(body),
        smash_height: true,
        smash_depth: depth,
    };
    let reserve = |text: &str| {
        smash(
            Node::Phantom {
                body: text.chars().map(symbol).collect(),
            },
            true,
        )
    };
    let left = |body| Node::Lap {
        alignment: Overlap::Left,
        body: Box::new(body),
    };
    [
        scripts(Some(reserve(mass)), Some(reserve(number))),
        scripts(
            Some(group(vec![smash(strut('2'), false), left(symbols(mass))])),
            Some(group(vec![strut('2'), left(smash(symbols(number), false))])),
        ),
    ]
}

fn arrow(kind: chem::Arrow) -> Arrow {
    match kind {
        chem::Arrow::Right => Arrow::Right,
        chem::Arrow::Left => Arrow::Left,
        chem::Arrow::Both => Arrow::Both,
        chem::Arrow::RightLeft => Arrow::RightLeft,
        chem::Arrow::Equilibrium => Arrow::RightLeftHarpoons,
        chem::Arrow::LongRight => Arrow::RightEquilibrium,
        chem::Arrow::LongLeft => Arrow::LeftEquilibrium,
    }
}

pub(crate) fn nodes(source: &str, parts: &[Part]) -> Vec<Node> {
    let mut out = Vec::with_capacity(parts.len());
    for part in parts {
        match part {
            Part::Element(span) | Part::Word(span) => {
                out.push(upright(&source[span.clone()]))
            }
            Part::Isotope { mass, number } => {
                out.extend(isotope(&source[mass.clone()], &source[number.clone()]));
            }
            Part::Count(span) => {
                out.push(scripts(None, Some(symbols(&source[span.clone()]))))
            }
            Part::Charge(span) => {
                out.push(scripts(Some(symbols(&source[span.clone()])), None))
            }
            Part::Bracket(ch) => out.push(symbol(*ch)),
            Part::Coefficient(span) => {
                out.extend(source[span.clone()].chars().map(symbol));
                out.push(gap(3.));
            }
            Part::Fraction {
                numerator,
                denominator,
            } => {
                out.push(Node::Styling {
                    style: StyleStr::Text,
                    body: vec![Node::GenFrac {
                        continued: false,
                        numer: Box::new(symbols(&source[numerator.clone()])),
                        denom: Box::new(symbols(&source[denominator.clone()])),
                        has_bar_line: true,
                        left_delim: None,
                        right_delim: None,
                        bar_size: None,
                    }],
                });
                out.push(gap(3.));
            }
            Part::Electron => {
                out.extend([upright("e"), scripts(Some(symbols("-")), None)])
            }
            // Preserve both rounding steps of the 2 mu advance. Combining
            // them changes the last decimal of some later arrow coordinates.
            Part::State(span) => {
                out.extend([gap(5.), gap(-3.), upright(&source[span.clone()])])
            }
            Part::Gas | Part::Precipitate => {
                let ch = if matches!(part, Part::Gas) {
                    '↑'
                } else {
                    '↓'
                };
                out.extend([symbol(ch), group(vec![])]);
            }
            // Ordinary neighbors keep a separating plus binary, even after an arrow.
            Part::Plus => out.extend([group(vec![]), symbol('+'), group(vec![])]),
            Part::Adduct => out.extend([gap(3.), group(vec![symbol('⋅')]), gap(3.)]),
            Part::Arrow { kind, above, below } => {
                let label = |parts: &[Part]| Box::new(group(nodes(source, parts)));
                out.push(Node::XArrow {
                    kind: arrow(*kind),
                    body: label(above),
                    below: (!below.is_empty()).then(|| label(below)),
                });
            }
            Part::Temperature(span) => {
                out.extend(source[span.clone()].chars().map(symbol));
                out.extend([symbol('°'), upright("C")]);
            }
        }
    }
    out
}
