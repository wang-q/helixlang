//! Resolve and position text and math without HXS or a TeX parser.
use helixlang_ir::{
    Item, MathStyle, Rgba,
    font::{Cut, Face, Font},
    layout::{Align, table::Column},
};
use helixlang_math::{
    fragment::{Baseline, Options, Part, TableRow, typeset},
    node::{Glyph, Mode, Node},
    prepare,
};

fn options() -> Options<'static> {
    Options {
        font: Font::builtin(),
        face: Face::Mono,
        cut: Cut::Plain,
        size: 10.,
        color: Rgba::rgb(0., 0., 0.),
        width: None,
        align: Align::Left,
    }
}

fn formula(style: MathStyle) -> Part<'static> {
    Part::Math {
        source: "unparsed label",
        style,
        body: vec![Node::Ord {
            glyph: Glyph::new('x'),
            mode: Mode::Math,
        }],
    }
}

#[test]
fn a_single_formula_and_a_mixed_line_use_the_same_prepared_glyphs() {
    for style in [MathStyle::Display, MathStyle::Inline] {
        let formula = formula(style);
        let Part::Math { body, .. } = &formula else {
            unreachable!()
        };
        let expected = prepare(body, options().color, style).unwrap();
        let bare = typeset(std::slice::from_ref(&formula), options()).unwrap();
        let width = bare.measure().width;
        let mixed = typeset(&[Part::Text("A "), formula], options()).unwrap();
        assert_eq!(mixed.measure().width, 12. + width);
        for (block, offset) in [(bare, 0.), (mixed, 12.)] {
            let row = block.into_row();
            let (
                Item::Math {
                    latex,
                    parts,
                    pos,
                    style: actual,
                    ..
                },
                _,
            ) = row.items.last().unwrap()
            else {
                panic!()
            };
            assert_eq!(latex, "unparsed label");
            assert_eq!(*actual, style);
            assert_eq!((pos.x, pos.y), (offset, 0.));
            assert_eq!(format!("{parts:?}"), format!("{expected:?}"));
        }
    }
}

#[test]
fn word_and_formula_are_one_unit_until_an_explicit_break() {
    let mut opts = options();
    opts.width = Some(12.);
    let one = [Part::Text("ab"), formula(MathStyle::Inline)];
    assert!(typeset(&one, opts).err().unwrap().contains("needs"));
    let separated = [Part::Text("ab "), formula(MathStyle::Inline)];
    let placed = typeset(&separated, opts).unwrap().into_row();
    let (Item::Math { pos, .. }, _) = &placed.items[1] else {
        panic!()
    };
    assert_eq!((pos.x, pos.y), (0., -12.));
}

#[test]
fn table_alignment_and_rules_do_not_need_an_environment_name() {
    let table = Part::Tabular {
        columns: vec![
            Column::Rule { dashed: false },
            Column::Cell {
                anchor: helixlang_ir::Anchor::Center,
                before: None,
                after: None,
            },
        ],
        rows: vec![
            TableRow {
                cells: vec![vec![Part::Text("A")]],
                gap: 0.,
            },
            TableRow {
                cells: vec![vec![formula(MathStyle::Inline)]],
                gap: 0.,
            },
        ],
        rules: &[1, 0, 1],
        baseline: Baseline::Top,
    };
    let result = typeset(&[table], options()).unwrap();
    assert_eq!(result.measure().width, 18.);
    let row = result.into_row();
    assert!(matches!(&row.items[0].0,Item::Text {pos,..} if pos.y == 0.));
    assert!(matches!(&row.items[1].0,Item::Math {pos,..} if pos.y < 0.));
    assert!(
        row.items[2..]
            .iter()
            .all(|(i, _)| matches!(i, Item::Line { .. }))
    );
    assert_eq!(row.items.len(), 6);
}

#[test]
fn invalid_public_table_shapes_return_errors() {
    for rules in [&[][..], &[0, 0], &[0, 0, 0]] {
        let table = Part::Tabular {
            columns: vec![Column::Cell {
                anchor: helixlang_ir::Anchor::Center,
                before: None,
                after: None,
            }],
            rows: vec![TableRow {
                cells: vec![vec![], vec![]],
                gap: 0.,
            }],
            rules,
            baseline: Baseline::Center,
        };
        assert!(typeset(&[table], options()).is_err());
    }
}

#[test]
fn callers_cannot_bypass_depth_and_work_limits_with_hand_built_parts() {
    let mut body = vec![Part::Text("x")];
    for _ in 0..32 {
        body = vec![Part::Mbox(body)];
    }
    assert!(typeset(&body, options()).is_ok());
    let err = typeset(&[Part::Mbox(body)], options()).err().unwrap();
    assert!(err.contains("nesting"), "{err}");
    let too_many = (0..65_537).map(|_| Part::Text("")).collect::<Vec<_>>();
    assert!(typeset(&too_many, options()).is_err());
    let cells = (0..65_537).map(|_| Vec::new()).collect::<Vec<_>>();
    let table = Part::Tabular {
        columns: vec![
            Column::Cell {
                anchor: helixlang_ir::Anchor::Center,
                before: None,
                after: None,
            };
            cells.len()
        ],
        rows: vec![TableRow { cells, gap: 0. }],
        rules: &[0, 0],
        baseline: Baseline::Center,
    };
    assert!(typeset(&[table], options()).is_err());
}

#[test]
fn invalid_dimensions_and_unsupported_rules_are_rejected_before_placement() {
    for n in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.] {
        let text = [Part::Text("A")];
        assert!(
            typeset(
                &text,
                Options {
                    size: n,
                    ..options()
                }
            )
            .is_err()
        );
        assert!(
            typeset(
                &text,
                Options {
                    width: Some(n),
                    ..options()
                }
            )
            .is_err()
        );
        let box_ = Part::Parbox {
            baseline: Baseline::Top,
            width: n,
            body: vec![Part::Text("A")],
        };
        assert!(typeset(&[box_], options()).is_err());
    }
    for n in [f32::NAN, f32::MAX, -f32::MAX] {
        assert!(
            typeset(
                &[Part::Text("A"), Part::Break(n), Part::Text("B")],
                options()
            )
            .is_err()
        );
    }
    for (gap, dashed) in [(f32::MAX, false), (f32::NAN, false), (0., true)] {
        let table = Part::Tabular {
            columns: vec![
                Column::Rule { dashed },
                Column::Cell {
                    anchor: helixlang_ir::Anchor::Center,
                    before: None,
                    after: None,
                },
            ],
            rows: vec![TableRow {
                cells: vec![vec![Part::Text("A")]],
                gap,
            }],
            rules: &[0, 0],
            baseline: Baseline::Top,
        };
        assert!(typeset(&[table], options()).is_err());
    }
}
