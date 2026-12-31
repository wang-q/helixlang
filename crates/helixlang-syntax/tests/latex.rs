//! HXS supplies the initial mode and keeps the parsed tree for layout.
use helixlang_syntax::{
    ast::{Formula, RowPiece, Stmt},
    parse::parse_subset,
    tex::{
        Mode, ParseNode,
        fragment::{MathStyle, Part},
    },
};

#[test]
fn math_and_text_modes_share_one_statement_and_one_row_piece() {
    let statements = parse_subset(
        r#"
        draw math([0,0],q(x_i));
        draw latex([0,0],q($x_i$));
        draw row([0,20],[math(q(x_i)),latex(q($x_i$))]);
    "#,
    )
    .unwrap();
    let [
        Stmt::Math {
            formula: Formula::Tex(a),
            ..
        },
        Stmt::Math {
            formula: Formula::Tex(b),
            ..
        },
        Stmt::Row { pieces, .. },
    ] = statements.as_slice()
    else {
        panic!("{statements:?}")
    };
    let [
        RowPiece::Math(Formula::Tex(x), _),
        RowPiece::Math(Formula::Tex(y), _),
    ] = pieces.as_slice()
    else {
        panic!("{pieces:?}")
    };
    assert_eq!((a, b), (x, y));
    assert_eq!(a.mode(), Mode::Math);
    assert_eq!(b.mode(), Mode::Text);
    for tree in [a, b] {
        let [Part::Math { style, body, range }] = tree.parts() else {
            panic!()
        };
        assert_eq!(&tree.source()[range.clone()], "x_i");
        assert!(matches!(
            body.as_slice(),
            [ParseNode::SupSub { sub: Some(_), .. }]
        ));
        assert_eq!(
            *style,
            if tree.mode() == Mode::Math {
                MathStyle::Inherit
            } else {
                MathStyle::Inline
            }
        );
    }
}

#[test]
fn the_frontend_checks_inner_math_before_layout() {
    for s in [
        r"draw latex([0,0],q(\textbf{Result $\bad$}));",
        r"draw math([0,0],q(x+\bad));",
        r"latex(q(\begin{tabular}{c}结果 $x+\bad$\end{tabular})) as @unused;",
        r"math(q(x+\bad)) as @unused;",
        r"draw row([0,0],[latex(q(\mbox{结果 $x+\bad$}))]);",
    ] {
        let e = &parse_subset(s).expect_err(s)[0];
        assert_eq!(
            e.col as usize,
            s[..s.find(r"\bad").unwrap()].chars().count() + 1,
            "{s}: {e}"
        );
        assert!(e.msg.contains(r"\bad"));
    }
}

#[test]
fn an_unsupported_environment_has_one_diagnostic_in_either_mode() {
    for input in [
        r"draw math([0,0],q(\begin{bad}x\end{bad}));",
        r"draw latex([0,0],q(值 $\begin{bad}x\end{bad}$));",
    ] {
        let err = &parse_subset(input).expect_err(input)[0];
        assert!(err.msg.contains("'bad' environment"), "{err}");
        assert!(!err.msg.contains("Cannot typeset this formula:"), "{err}");
        assert!(err.msg.matches("ParseError").count() <= 1, "{err}");
    }
}
