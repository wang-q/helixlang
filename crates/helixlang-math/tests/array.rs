//! Geometry measured against the base LaTeX article class at 10 pt.
use helixlang_ir::{MathDraw, MathLayout, MathStyle, Rgba};
use helixlang_math::{
    node::{AlignSpec, AlignType, Glyph, Measurement, Mode, Node, StyleStr},
    prepare,
};

fn array(columns: &str, rows: &[&str]) -> Node {
    let cols = columns
        .chars()
        .map(|ch| AlignSpec {
            align_type: match ch {
                '|' | ':' => AlignType::Separator,
                _ => AlignType::Align,
            },
            align: Some(ch.to_string()),
            pregap: None,
            postgap: None,
        })
        .collect();
    let body = rows
        .iter()
        .map(|row| {
            row.split('&')
                .map(|s| Node::Styling {
                    style: StyleStr::Text,
                    body: s
                        .chars()
                        .map(|ch| Node::Ord {
                            glyph: Glyph::new(ch),
                            mode: Mode::Math,
                        })
                        .collect(),
                })
                .collect()
        })
        .collect();
    Node::Array {
        cols: Some(cols),
        body,
        row_gaps: vec![],
        hlines_before_row: vec![],
        col_separation_type: None,
        hskip_before_and_after: Some(true),
        add_jot: None,
        arraystretch: 1.,
    }
}

fn layout(node: Node) -> MathLayout {
    prepare(&[node], Rgba::rgb(0., 0., 0.), MathStyle::Display).unwrap()
}

fn close(got: f64, expected: f64) {
    assert!((got - expected).abs() < 1e-5, "{got} vs {expected}");
}

#[test]
fn repeated_rules_have_their_own_positions() {
    let mut table = array("|c||c|", &["1&2", "3&4"]);
    let Node::Array {
        hlines_before_row, ..
    } = &mut table
    else {
        unreachable!()
    };
    *hlines_before_row = vec![vec![false], vec![false; 2], vec![false]];
    let set = layout(table);
    close(set.width, 3.2);
    close(set.height, 1.61);
    close(set.depth, 1.11);
    let mut hlines = vec![];
    let mut vlines = vec![];
    for part in set.items {
        match part {
            MathDraw::Line {
                x,
                y,
                width,
                thickness,
                ..
            } => {
                close(x, 0.);
                close(width, 3.2);
                close(thickness, 0.04);
                hlines.push(y);
            }
            MathDraw::Rect {
                x,
                y,
                width,
                height,
                ..
            } => {
                close(width, 0.04);
                close(height, 1.2);
                vlines.push((x + width / 2., y));
            }
            _ => {}
        }
    }
    assert_eq!(hlines.len(), 4);
    for (y, expected) in hlines.into_iter().zip([0.02, 1.26, 1.46, 2.7]) {
        close(y, expected);
    }
    assert_eq!(vlines.len(), 8);
    for (row, lines) in vlines.as_chunks::<4>().0.iter().enumerate() {
        for (&(x, y), expected) in lines.iter().zip([0., 1.5, 1.7, 3.2]) {
            close(x, expected);
            close(y, [0.04, 1.48][row]);
        }
    }
}

#[test]
fn cells_share_columns_but_only_written_cells_draw_rules() {
    let set = layout(array("|l|c|r|", &["11&22&33", "4&5&6", "7"]));
    close(set.width, 6.);
    let mut count = 0;
    for part in set.items {
        match part {
            MathDraw::Rect { .. } => count += 1,
            MathDraw::Glyph { x, char_code, .. } => {
                match char::from_u32(char_code).unwrap() {
                    '4' | '7' => close(x, 0.5),
                    '5' => close(x, 2.75),
                    '6' => close(x, 5.),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    assert_eq!(count, 4 + 4 + 2);
    close(layout(array("ccc", &["1&2", "3"])).width, 3.);
    close(layout(array("ccc", &["1&2&", "3"])).width, 4.);
}

#[test]
fn signed_gaps_and_outer_style_use_text_dimensions() {
    for gap in [-2., 2.] {
        let mut table = array("cc", &["1&2", "3&4"]);
        let Node::Array { row_gaps, .. } = &mut table else {
            unreachable!()
        };
        row_gaps.push(Some(Measurement::Pt(gap)));
        let set = layout(table);
        close(set.height, 1.45 + gap / 20.);
        close(set.depth, 0.95 + gap / 20.);
    }
    let small = layout(Node::Styling {
        style: StyleStr::Script,
        body: vec![array("c", &["1"])],
    });
    close(small.width, 1.5);
    close(small.height, 0.775);
    close(small.depth, 0.425);
}

#[test]
fn repeated_column_rules_are_bounded_before_expansion() {
    let table = array(&format!("{}c", "|".repeat(300)), &["1"; 300]);
    let err = prepare(&[table], Rgba::rgb(0., 0., 0.), MathStyle::Inline).unwrap_err();
    assert!(err.contains("resource limit"), "{err}");
}

#[test]
fn an_unused_preamble_does_not_advance_the_box() {
    let empty = layout(array("||c||", &[]));
    assert!(empty.items.is_empty());
    close(empty.width, 0.);
    close(empty.height, 0.25);
    close(empty.depth, 0.);
}

#[test]
fn invalid_column_nodes_do_not_turn_into_centered_columns_or_solid_rules() {
    for mut node in [array("Q", &["1"]), array("!c", &["1"])] {
        let Node::Array {
            cols: Some(cols), ..
        } = &mut node
        else {
            unreachable!()
        };
        if cols.len() == 2 {
            cols[0].align_type = AlignType::Separator;
        }
        let err =
            prepare(&[node], Rgba::rgb(0., 0., 0.), MathStyle::Inline).unwrap_err();
        assert!(err.contains("column"), "{err}");
    }
}

#[test]
fn dashed_separators_stop_at_the_row_and_are_bounded_before_drawing() {
    let mut table = array(":c", &["1"]);
    let set = layout(table.clone());
    let dashes: Vec<_> = set
        .items
        .into_iter()
        .filter_map(|i| match i {
            MathDraw::Rect { y, height, .. } => Some((y, height)),
            _ => None,
        })
        .collect();
    assert_eq!(dashes.len(), 4);
    for (i, (y, height)) in dashes.into_iter().enumerate() {
        close(y, 0.32 * i as f64);
        close(height, 0.16);
    }
    let Node::Array { row_gaps, .. } = &mut table else {
        unreachable!()
    };
    row_gaps.push(Some(Measurement::Em(1e6)));
    let err = prepare(&[table], Rgba::rgb(0., 0., 0.), MathStyle::Inline).unwrap_err();
    assert!(err.contains("resource limit"), "{err}");
}
