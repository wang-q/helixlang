//! An HXS shorthand and the corresponding package command share the math tree.
use helixlang_syntax::{
    ast::{Formula, RowPiece, Stmt},
    parse::parse_subset,
    tex::{
        Mode, ParseNode as N,
        fragment::{MathStyle, Part},
    },
};

#[test]
fn shorthand_and_explicit_command_keep_the_same_body_and_byte_positions() {
    let input = r"CuSO4.5H2O ->[\delta][$x_i$] B";
    let statements = parse_subset(&format!(
        r#"
        draw chem([0,0],q({input}));
        draw latex([20,0],q(\ce{{{input}}}));
        draw row([2,3],[chem(q({input})),latex(q(\ce{{{input}}}))]);
    "#
    ))
    .unwrap();
    let [
        Stmt::Math {
            formula: Formula(a),
            ..
        },
        Stmt::Math {
            formula: Formula(b),
            ..
        },
        Stmt::Row { pieces, .. },
    ] = statements.as_slice()
    else {
        panic!("{statements:?}")
    };
    let [RowPiece::Math(Formula(x), _), RowPiece::Math(Formula(y), _)] =
        pieces.as_slice()
    else {
        panic!()
    };
    assert_eq!((a, b), (x, y));
    assert_eq!(a.source(), input);
    assert_eq!(b.source(), format!(r"\ce{{{input}}}"));
    assert_eq!((a.mode(), b.mode()), (Mode::Math, Mode::Text));
    let mut trees = vec![];
    for tree in [a, b] {
        let [
            Part::Math {
                range,
                style: MathStyle::Inherit,
                body,
            },
        ] = tree.parts()
        else {
            panic!("{tree:?}")
        };
        assert_eq!(&tree.source()[range.clone()], input);
        let [N::OrdGroup { body, .. }] = body.as_slice() else {
            panic!("{body:?}")
        };
        assert!(
            body.iter()
                .any(|n| matches!(n, N::XArrow { below: Some(_), .. }))
        );
        trees.push(format!("{body:?}"));
    }
    assert_eq!(trees[0], trees[1]);
}

#[test]
fn shorthand_does_not_change_the_meaning_of_plain_math() {
    let statements =
        parse_subset(r#"draw row([0,0],[math("H2O"),chem("H2O")]);"#).unwrap();
    let [Stmt::Row { pieces, .. }] = statements.as_slice() else {
        panic!()
    };
    let [RowPiece::Math(a, _), RowPiece::Math(b, _)] = pieces.as_slice() else {
        panic!()
    };
    assert_eq!(a.source(), b.source());
    assert_ne!(a, b);
    let [Part::Math { body, .. }] = b.0.parts() else {
        panic!()
    };
    let [N::OrdGroup { body, .. }] = body.as_slice() else {
        panic!()
    };
    assert!(matches!(
        body[1],
        N::SupSub {
            sub: Some(_),
            sup: None,
            ..
        }
    ));
}

#[test]
fn a_charge_and_a_separate_plus_have_different_roles() {
    let tree = Formula::command("ce", r"Fe^3+ + e- ->[][heat] Fe^2+").unwrap();
    let [Part::Math { body, .. }] = tree.0.parts() else {
        panic!()
    };
    let [N::OrdGroup { body, .. }] = body.as_slice() else {
        panic!()
    };
    assert!(
        body.iter()
            .any(|node| matches!(node, N::SupSub { sup: Some(_), .. }))
    );
    assert!(
        body.iter()
            .any(|node| matches!(node,N::Atom{text,..} if text=="+"))
    );
    assert!(
        body.iter()
            .any(|node| matches!(node, N::XArrow { below: Some(_), .. }))
    );
}

#[test]
fn the_negative_charge_points_to_the_minus_in_all_three_inputs() {
    fn charge(node: &N) -> Option<std::ops::Range<usize>> {
        match node {
            N::OrdGroup { body, .. } => body.iter().find_map(charge),
            N::Font { body, .. } => charge(body),
            N::SupSub { sup: Some(sup), .. } => charge(sup),
            N::Atom {
                text,
                loc: Some(loc),
                ..
            } if text == "-" => Some(loc.start..loc.end),
            _ => None,
        }
    }

    let statements = parse_subset(
        r#"draw row([0,0],[chem("Cl-"),latex(q(\ce{Cl-})),math(q(\ce{Cl-}))]);"#,
    )
    .unwrap();
    let [Stmt::Row { pieces, .. }] = statements.as_slice() else {
        panic!()
    };
    assert_eq!(pieces.len(), 3);
    for (piece, expected) in pieces.iter().zip([2..3, 6..7, 6..7]) {
        let RowPiece::Math(Formula(tree), _) = piece else {
            panic!()
        };
        let [Part::Math { body, range, .. }] = tree.parts() else {
            panic!()
        };
        let loc = body.iter().find_map(charge).unwrap();
        assert_eq!(range.start + loc.start..range.start + loc.end, expected);
    }
}

#[test]
fn unsupported_commands_keep_their_positions_after_multibyte_symbols() {
    let input = r"A ->[{水}][$x+\bad$] B";
    let (offset, msg) = Formula::command("ce", input).unwrap_err();
    assert_eq!(offset, input.find(r"\bad").unwrap());
    assert!(msg.contains("Undefined control sequence"), "{msg}");
}
