//! What a tree looks like once it is read and laid out.
//!
//! Two halves: the Newick reader (a format with more corners than it looks),
//! and the layout (four properties that make a drawing a tree rather than a
//! pile of segments).

use helixlang::ir::{Anchor, Item, P, Paint, Rgba, Style};
use helixlang::newick::{self, Node};
use helixlang::tree::{self, Mode, Options};

fn opt(mode: Mode) -> Options {
    Options {
        gap: 50.0,
        depth: 200.0,
        mode,
        label: 12.0,
        label_color: Rgba::rgb(1.0, 1.0, 1.0),
        support: 0.0,
        branch: Style {
            stroke: Some(Rgba::rgb(1.0, 1.0, 1.0)),
            ..Style::default()
        },
    }
}

/// Leaf names in the order the source wrote them.
fn leaves(root: &Node) -> Vec<String> {
    let mut out = Vec::new();
    root.walk(&mut |n| {
        if n.is_leaf() {
            out.push(n.name.clone());
        }
    });
    out
}

#[test]
fn branch_lengths_and_support_values_survive_the_round_trip() {
    let root = newick::parse("((A:0.1,B:0.2)90:0.3,C:0.4);").expect("parses");
    assert_eq!(leaves(&root), ["A", "B", "C"]);
    assert_eq!(root.children.len(), 2);
    assert_eq!(root.children[0].name, "90");
    assert!((root.children[0].length - 0.3).abs() < 1e-6);
    assert!((root.children[1].length - 0.4).abs() < 1e-6);
    assert!((root.children[0].children[1].length - 0.2).abs() < 1e-6);
}

#[test]
fn a_quoted_name_may_hold_spaces_and_doubled_quotes() {
    let root = newick::parse("('Homo sapiens':1,'O''Brien':2);").expect("parses");
    assert_eq!(leaves(&root), ["Homo sapiens", "O'Brien"]);
}

#[test]
fn comments_and_whitespace_are_skipped_and_the_semicolon_is_optional() {
    let root = newick::parse(" [&R] ( (A , B) [and=0.99] , C ) ").expect("parses");
    assert_eq!(leaves(&root), ["A", "B", "C"]);
}

#[test]
fn a_branch_without_a_length_is_one_unit_long() {
    let root = newick::parse("(A,B);").expect("parses");
    assert_eq!(root.children[0].length, newick::DEFAULT_LENGTH);
}

#[test]
fn broken_trees_say_where_they_broke() {
    let cases = [
        ("(A,B;", "found `;`"),
        ("(A B);", "must be separated by `,`"),
        ("();", "`()` contains no subtrees"),
        ("(A,B))", "after the closing `;`"),
        ("(A:);", "branch length"),
        ("", "empty tree"),
        ("('A:1,B:1);", "`'` has no closing `'`"),
        ("(A,B) [comment;", "`[` has no closing `]`"),
        ("(A:-1,B:1);", "Branch length cannot be negative"),
        ("(A:1e999,B:1);", "is too large"),
    ];
    for (src, want) in cases {
        let err = newick::parse(src).expect_err(src);
        assert!(err.contains(want), "{src}: {err}");
    }
}

#[test]
fn tips_keep_their_order_and_are_evenly_spaced_about_the_origin() {
    let root = newick::parse("((A:1,B:1):1,(C:1,D:1):1);").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Phylogram));
    let ys: Vec<f32> = items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(pos.y),
            _ => None,
        })
        .collect();
    assert_eq!(ys, [75.0, 25.0, -25.0, -75.0]);
}

#[test]
fn a_phylogram_stretches_the_longest_path_to_depth() {
    let root = newick::parse("((A:1,B:2):3,C:1);").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Phylogram));
    let deepest = items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(pos.x),
            _ => None,
        })
        .fold(f32::MIN, f32::max);
    // B is the longest path (3 + 2 = 5 of 5), so its label is the furthest right,
    // and the label starts 0.6 em past the tip.
    assert!((deepest - (200.0 + 7.2)).abs() < 0.01, "{deepest}");
}

#[test]
fn no_branch_ever_goes_backwards() {
    let root = newick::parse("(((A:1,B:1):2,C:1):1,D:4);").expect("parses");
    for mode in [Mode::Phylogram, Mode::Cladogram] {
        let items = tree::draw(&root, &opt(mode));
        for item in &items {
            let Item::Line { pts, .. } = item else {
                continue;
            };
            assert!(
                pts[0].x <= pts[1].x + 1e-6 || (pts[0].x - pts[1].x).abs() < 1e-6,
                "{mode:?}: {:?}",
                pts
            );
        }
    }
}

#[test]
fn a_cladogram_gives_every_level_the_same_width() {
    let root = newick::parse("((A:1,B:1):1,(C:1,D:1):1);").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Cladogram));
    let xs: Vec<f32> = items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(pos.x - 7.2),
            _ => None,
        })
        .collect();
    // All three tips are two levels down, so all three land on `depth`.
    assert!(xs.iter().all(|x| (x - 200.0).abs() < 0.01), "{xs:?}");
}

#[test]
fn a_tree_with_zero_lengths_is_drawn_as_a_cladogram_rather_than_collapsed() {
    let root = newick::parse("((A:0,B:0):0,(C:0,D:0):0);").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Phylogram));
    let xs: Vec<f32> = items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(pos.x - 7.2),
            _ => None,
        })
        .collect();
    assert!(xs.iter().all(|x| (x - 200.0).abs() < 0.01), "{xs:?}");
}

#[test]
fn labels_sit_on_the_tip_baseline_and_supports_sit_above_their_branch() {
    let root = newick::parse("((A:1,B:1)98:1,C:2);").expect("parses");
    let mut options = opt(Mode::Phylogram);
    options.support = 10.0;
    let items = tree::draw(&root, &options);
    let texts: Vec<(P, f32, &str)> = items
        .iter()
        .filter_map(|item| match item {
            Item::Text {
                pos, size, text, ..
            } => Some((*pos, *size, text.as_str())),
            _ => None,
        })
        .collect();
    let tips: Vec<_> = texts.iter().filter(|t| t.1 == 12.0).collect();
    assert_eq!(tips.len(), 3);
    assert_eq!(tips[0].2, "A");
    // Baseline on the tip, label offset 0.6 em to the right of it.
    assert!((tips[0].0.y - 50.0).abs() < 0.01);
    let support = texts.iter().find(|t| t.2 == "98").expect("support drawn");
    assert_eq!(support.1, 10.0);
    // Above the branch it labels (that node's midpoint is 25), and just past
    // the parent's vertical, which is the root at x = 0.
    assert!((support.0.y - (25.0 + 4.5)).abs() < 0.01, "{:?}", support.0);
    assert!((support.0.x - 4.0).abs() < 0.01, "{:?}", support.0);
}

#[test]
fn a_single_taxon_is_a_label_and_nothing_else() {
    let root = newick::parse("A;").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Phylogram));
    assert_eq!(items.len(), 1);
    assert!(matches!(&items[0], Item::Text { text, .. } if text == "A"));
}

#[test]
fn the_statement_puts_the_root_where_it_was_asked_to() {
    let figure = helixlang::compile(
        "draw tree([100, 50],\"((A:1,B:1):1,C:2);\") | depth(200) | gap(40) | size(12);",
    )
    .expect("compiles");
    let labels: Vec<P> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(*pos),
            _ => None,
        })
        .collect();
    assert_eq!(labels.len(), 3);
    // Tips are centred on y = 50: two above and below by 20 each.
    assert!((labels[0].y - 90.0).abs() < 0.01, "{:?}", labels[0]);
    assert!((labels[2].y - 10.0).abs() < 0.01, "{:?}", labels[2]);
    // And the root sits on x = 100, so nothing is left of it.
    assert!(labels.iter().all(|p| p.x > 100.0));
    // The root's vertical is the leftmost thing; its stroke reaches half a
    // pixel further left.
    assert!(figure.bounds.min.x > 99.0, "{:?}", figure.bounds);
}

#[test]
fn a_group_scales_a_tree_with_it() {
    let figure = helixlang::compile(
        "draw group() | at([200, 0]) | scale(2) { draw tree([0, 0],\"(A:1,B:1);\") | depth(100) | gap(20) | size(10); }",
    )
    .expect("compiles");
    let texts: Vec<(P, f32)> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, size, .. } => Some((*pos, *size)),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 2);
    // Origin 200, branch depth doubled to 200, label still 0.6 em past it.
    assert!(
        (texts[0].0.x - (200.0 + 200.0 + 6.0)).abs() < 0.01,
        "{texts:?}"
    );
    // The label is placed by the doubled geometry but set at the size it asked
    // for: `scale` moves a point, never a typeface (`docs/HELIXLANG.md` §2.4).
    assert!(
        (texts[0].1 - 10.0).abs() < 1e-6,
        "字号不该跟着 scale 缩：{}",
        texts[0].1
    );
    // Tips 20 apart, so ±10, doubled to ±20 about the origin.
    assert!((texts[0].0.y - 20.0).abs() < 0.01);
    assert!((texts[1].0.y + 20.0).abs() < 0.01);
}

#[test]
fn what_a_tree_cannot_be_told_says_so() {
    let err = helixlang::compile("draw tree([0, 0],\"(A,B);\") | depth(100);");
    assert!(err.is_ok(), "sanity: this one is fine");

    let missing = helixlang::compile("draw tree([0, 0],\"(A,B);\") | gap(20);")
        .expect_err("no depth");
    assert!(missing[0].msg.contains("depth="), "{}", missing[0].msg);

    let broken = helixlang::compile("draw tree([0, 0],\"(A,B;\") | depth(100);")
        .expect_err("bad");
    assert!(
        broken[0].msg.contains("Could not read this tree"),
        "{}",
        broken[0].msg
    );

    let mode = helixlang::compile(
        "draw tree([0, 0],\"(A,B);\") | depth(100) | mode('radial');",
    )
    .expect_err("bad");
    assert!(mode[0].msg.contains("cladogram"), "{}", mode[0].msg);
}

#[test]
fn tree_label_sizes_cannot_be_negative() {
    for key in ["size", "support"] {
        let source =
            format!("draw tree([0, 0],\"(A:1,B:1);\") | depth(100) | {key}(-1);");
        let message = helixlang::compile(&source)
            .expect_err("树的字号不能为负")
            .iter()
            .map(|diag| diag.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            message.contains(&format!("`{key}=` cannot be negative")),
            "{message}"
        );
    }
}

#[test]
fn tree_labels_require_a_colour() {
    let message = helixlang::compile(
        "draw tree([0, 0],\"(A:1,B:1);\") | depth(100) | color('none');",
    )
    .expect_err("树的标注不能用 none 当颜色")
    .iter()
    .map(|diag| diag.to_string())
    .collect::<Vec<_>>()
    .join("\n");
    assert!(message.contains("Text needs a color"), "{message}");
}

#[test]
fn tree_branches_reject_styles_that_need_a_filled_face() {
    for key in [
        "| fill('accent')",
        "| pattern('dots')",
        "| patterncolor('accent')",
        "| shading('axis')",
        "| shadeangle(45)",
        "| fillrule('evenodd')",
    ] {
        let source = format!("draw tree([0, 0],\"(A:1,B:1);\") | depth(100) {key};");
        let message = helixlang::compile(&source)
            .expect_err("每条树枝都是没有面的开路径")
            .iter()
            .map(|diag| diag.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            message.contains("no face") && message.contains("face"),
            "{key}: {message}"
        );
    }

    let message = helixlang::compile(
        "style paint= options() | fill('accent'); draw tree([0, 0],\"(A:1,B:1);\") | depth(100) | style('paint');",
    )
    .expect_err("样式带来的面键也不能静默落在树枝上")
    .iter()
    .map(|diag| diag.to_string())
    .collect::<Vec<_>>()
    .join("\n");
    assert!(
        message.contains("no face") && message.contains("face"),
        "{message}"
    );
}

#[test]
fn tree_shadows_are_drawn_per_branch_without_touching_labels() {
    let fig =
        helixlang::compile("draw tree([0, 0],\"(A:1,B:1);\") | depth(100) | shadow();")
            .expect("树枝各自投影");
    let branch_styles: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { style, .. } => Some(style),
            _ => None,
        })
        .collect();
    assert_eq!(branch_styles.len(), 6, "三条枝各有一条影子和原线");
    assert_eq!(
        branch_styles
            .iter()
            .filter(|style| style.shadow.is_some())
            .count(),
        3,
        "只有原枝条携带投影样式"
    );
    assert_eq!(
        branch_styles
            .iter()
            .filter(|style| matches!(style.fill, Some(Paint::Fade(_))))
            .count(),
        3,
        "每条枝条的影子各自淡出"
    );
    assert_eq!(
        fig.items
            .iter()
            .filter(|item| matches!(item, Item::Text { .. }))
            .count(),
        2,
        "叶名照常绘制，不带影子"
    );
}

#[test]
fn tree_opacity_and_fading_apply_to_branches_not_labels() {
    let fig = helixlang::compile(
        "draw tree([0, 0],\"(A:1,B:1);\") | depth(100) | color('hot') | opacity(0.4) | fading('south');",
    )
    .expect("枝条样式有效");
    let branches: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { style, .. } => Some(style),
            _ => None,
        })
        .collect();
    assert_eq!(branches.len(), 3);
    assert!(branches.iter().all(|style| style.fading.is_some()));
    assert!(
        branches
            .iter()
            .all(|style| (style.stroke.unwrap().a - 0.4).abs() < 1e-6)
    );

    let labels: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { color, .. } => Some(color),
            _ => None,
        })
        .collect();
    assert_eq!(labels.len(), 2);
    assert!(
        labels
            .iter()
            .all(|color| **color == helixlang::palette::get("hot").unwrap())
    );
}

#[test]
fn tree_layout_distances_cannot_be_negative() {
    for key in ["gap", "depth"] {
        let source = if key == "gap" {
            "draw tree([0, 0],\"(A:1,B:1);\") | depth(100) | gap(-1);".to_string()
        } else {
            "draw tree([0, 0],\"(A:1,B:1);\") | depth(-1) | gap(20);".to_string()
        };
        let message = helixlang::compile(&source)
            .expect_err("树的距离不能为负")
            .iter()
            .map(|diag| diag.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            message.contains(&format!("`{key}=` cannot be negative")),
            "{message}"
        );
    }
    helixlang::compile("draw tree([0, 0],\"(A:1,B:1);\") | depth(0) | gap(0);")
        .expect("零距离仍可用于压扁或重叠布局");
}

/// A lopsided tree, which is where "midpoint of the children" and "midpoint of
/// the clade's extreme tips" stop agreeing.
///
/// Tips sit at 75, 25, −25, −75. The clade `(A,B)` straddles the first two, so
/// it is at 50; `((A,B),C)` has children at 50 and −25, so it is at 12.5; the
/// root has children at 12.5 and −75, so it is at −31.25. Every one of those is
/// the centre of the vertical bar above it, which is what a reader checks by
/// eye: the incoming branch must meet the bar in its middle.
#[test]
fn a_node_sits_in_the_middle_of_its_own_vertical() {
    let root = newick::parse("(((A:1,B:1):1,C:1):1,D:1);").expect("parses");
    for mode in [Mode::Phylogram, Mode::Cladogram] {
        let items = tree::draw(&root, &opt(mode));
        let mut bars: Vec<(f32, f32, f32)> = items
            .iter()
            .filter_map(|item| match item {
                Item::Line { pts, .. } if (pts[0].x - pts[1].x).abs() < 1e-6 => {
                    let (low, high) = (pts[0].y.min(pts[1].y), pts[0].y.max(pts[1].y));
                    Some((pts[0].x, low, high))
                }
                _ => None,
            })
            .collect();
        bars.sort_by(|a, b| a.0.total_cmp(&b.0));
        let centres: Vec<f32> = bars
            .iter()
            .map(|(_, low, high)| (low + high) * 0.5)
            .collect();
        // Root at 0, `((A,B),C)` a third of the way, `(A,B)` two thirds.
        assert_eq!(bars.len(), 3, "{mode:?}");
        assert!((bars[1].0 - 200.0 / 3.0).abs() < 0.01, "{mode:?}");
        let want = [-31.25, 12.5, 50.0];
        for (got, want) in centres.iter().zip(want) {
            assert!((got - want).abs() < 0.01, "{mode:?}: {centres:?}");
        }
        // The extreme-tip midpoint would put the root at 0, half a tip out.
        assert!((centres[0] + 31.25).abs() < 0.01, "{mode:?}");
    }
}

#[test]
fn an_anchor_west_label_is_the_only_thing_a_tip_draws() {
    let root = newick::parse("(A:1,B:1);").expect("parses");
    let items = tree::draw(&root, &opt(Mode::Phylogram));
    let anchors: Vec<Anchor> = items
        .iter()
        .filter_map(|item| match item {
            Item::Text { anchor, .. } => Some(*anchor),
            _ => None,
        })
        .collect();
    assert!(anchors.iter().all(|a| *a == Anchor::West));
}

#[test]
fn positive_branch_lengths_keep_their_ratios_at_small_scales() {
    let normal = newick::parse("((A:1,B:2):3,C:1);").unwrap();
    let normal = tree::draw(&normal, &opt(Mode::Phylogram));
    for exponent in [8, 30] {
        let small = newick::parse(&format!(
            "((A:1e-{exponent},B:2e-{exponent}):3e-{exponent},C:1e-{exponent});"
        ))
        .unwrap();
        let small = tree::draw(&small, &opt(Mode::Phylogram));
        assert_eq!(normal.len(), small.len());
        for (expected, actual) in normal.iter().zip(&small) {
            let points = |item: &Item| match item {
                Item::Line { pts, .. } => pts.clone(),
                Item::Text { pos, .. } => vec![*pos],
                _ => panic!("unexpected tree item"),
            };
            for (a, b) in points(expected).iter().zip(points(actual)) {
                assert!(
                    (a.x - b.x).abs() < 1e-3 && (a.y - b.y).abs() < 1e-3,
                    "1e-{exponent}: {a:?} != {b:?}"
                );
            }
        }
    }
}

#[test]
fn group_scaling_preserves_tree_annotation_distances_and_sizes() {
    for scale in [0.5_f32, 2.0, -2.0] {
        let flat = helixlang::compile(&format!(
            "draw tree([100,50],\"((A:1,B:2)90:3,C:1);\") | depth({}) | gap({}) | size(12) | support(10);",
            100.0 * scale.abs(),
            50.0 * scale.abs()
        ))
        .unwrap();
        let grouped = helixlang::compile(&format!("draw group() | at([100,50]) | scale({scale}) {{ draw tree([0,0],\"((A:1,B:2)90:3,C:1);\") | depth(100) | gap(50) | size(12) | support(10); }}")).unwrap();
        if scale > 0.0 {
            assert_eq!(
                helixlang::svg::to_svg(&flat),
                helixlang::svg::to_svg(&grouped)
            );
            continue;
        }
        assert_eq!(flat.items.len(), grouped.items.len());
        for (a, b) in flat.items.iter().zip(&grouped.items) {
            let points = |item: &Item| match item {
                Item::Line { pts, .. } => pts.clone(),
                Item::Text { pos, .. } => vec![*pos],
                _ => panic!("unexpected tree item"),
            };
            for (a, b) in points(a).iter().zip(points(b)) {
                assert!((a.x + b.x - 200.0).abs() < 1e-3);
                assert!((a.y + b.y - 100.0).abs() < 1e-3);
            }
            if let (Item::Text { size: a, .. }, Item::Text { size: b, .. }) = (a, b) {
                assert_eq!(a, b);
            }
        }
    }
}

#[test]
fn branch_length_underflow_is_reported_instead_of_becoming_zero() {
    for value in ["1e-50", "1e-9999"] {
        let source = format!("(A:{value},B:1);");
        let error = newick::parse(&source).expect_err("非零枝长不能静默变成零");
        assert!(error.contains("is too small"), "{error}");
        assert!(error.contains(value), "{error}");
        let dsl = format!("draw tree([0,0],\"{source}\") | depth(100);");
        let diags = helixlang::compile(&dsl).expect_err("DSL 入口也应报告下溢");
        assert!(diags.iter().any(|diag| diag.msg.contains("is too small")));
        let source = format!("(A:-{value},B:1);");
        let error = newick::parse(&source).expect_err("极小负枝长仍是负数");
        assert!(
            error.contains("Branch length cannot be negative"),
            "{error}"
        );
    }
    for value in ["0", "-0", "0.000e-9999", "-0.000e-9999", "1e-44"] {
        newick::parse(&format!("(A:{value},B:1);")).expect("零和可表示的小枝长仍有效");
    }
}

#[test]
fn finite_large_branch_lengths_normalize_without_cumulative_overflow() {
    let normal = helixlang::compile(
        "draw tree([0,0],\"((A:2,B:1):2,C:1);\") | depth(200) | gap(40);",
    )
    .unwrap();
    let large = helixlang::compile(
        "draw tree([0,0],\"((A:2e38,B:1e38):2e38,C:1e38);\") | depth(200) | gap(40);",
    )
    .expect("枝长本身有限，归一后的布局也应有限");
    assert_eq!(
        helixlang::svg::to_svg(&normal),
        helixlang::svg::to_svg(&large)
    );
}

#[test]
fn comments_stay_between_tokens_and_brackets_in_quotes_are_literal() {
    let root = newick::parse(
        "([outer[inner]]'A[leaf]' [after]:[length]1,'O''Brien':2)[tail]:3;",
    )
    .unwrap();
    assert_eq!(leaves(&root), ["A[leaf]", "O'Brien"]);
    assert_eq!(root.length, 3.0);
    assert_eq!(root.children[0].length, 1.0);
    assert!(newick::parse("(A[comment]B,C);").is_err());
    assert!(newick::parse("('',C);").is_err());
}

#[test]
fn named_tree_nodes_are_forward_references_in_world_space() {
    let fig = helixlang::compile(
        r#"
        draw line('t_A','t_R','t_B');
        draw group() | at([100,50]) | rotate(90) | scale(2) {
            draw tree([0,0],"(A:1,B:2)R;") | name('t') | depth(40) | gap(10) | size(0);
        }
    "#,
    )
    .unwrap();
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!()
    };
    for (p, (x, y)) in pts.iter().zip([(90., 90.), (100., 50.), (110., 130.)]) {
        assert!((p.x - x).abs() < 0.001 && (p.y - y).abs() < 0.001, "{p:?}");
    }
}

#[test]
fn node_names_are_opt_in_and_must_be_unambiguous() {
    helixlang::compile(r#"draw tree([0,0],"(A,A);") | depth(40);"#).unwrap();
    for src in [
        r#"draw tree([0,0],"(A,A);") | depth(40) | name('t');"#,
        r#"draw point([1,2],'t_A'); draw tree([0,0],"(A,B);") | depth(40) | name('t');"#,
        r#"draw tree([0,0],"('A B',C);") | depth(40) | name('t');"#,
        r#"draw tree([0,0],"(A,B);") | depth(40) | name(42);"#,
    ] {
        let errors = helixlang::compile(src).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|d| d.msg.contains("t_A") || d.msg.contains("name=")),
            "{errors:?}"
        );
    }
}

#[test]
fn tree_at_runtime_ink_registers_points_for_later_statements() {
    let fig = helixlang::compile(
        r#"
        draw rect([0,0],[100,100]) | fill('accent');
        draw tree(anchor('ink','center'),"(A,B);") | name('t') | depth(40) | gap(20);
        draw line('t_A','t_B');
    "#,
    )
    .unwrap();
    let Some(Item::Line { pts, .. }) = fig.items.last() else {
        panic!()
    };
    assert_eq!(pts[0].x, 90.);
    assert_eq!(pts[0].y, 60.);
}

fn tidy_points(src: &str) -> Vec<P> {
    let fig = helixlang::compile(src).unwrap();
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!()
    };
    pts.clone()
}

#[test]
fn tidy_packs_measured_frames_and_preserves_forward_anchors() {
    let p = tidy_points(
        r#"
        draw line(anchor('t_R','center'),anchor('t_R','east'),anchor('t_I','west'),anchor('t_I','east'),anchor('t_LongWord','west'),
             anchor('t_LongWord','east'),anchor('t_I','south'),anchor('t_B','north'),anchor('t_B','west'),anchor('t_B','east'),
             anchor('t_I','north'),anchor('t_B','south'));
        style hierarchy= options() | mode('tidy') | depth(24) | gap(9) | size(12) | support(20);
        draw tree([30,40],"((LongWord:400)I:1,B:0)R;") | name('t') | style('hierarchy');
    "#,
    );
    assert_eq!(p[0], P::new(30., 40.));
    for (a, b) in [(1, 2), (3, 4)] {
        assert!((p[b].x - p[a].x - 24.).abs() < 0.001, "{p:?}");
    }
    assert!(p[5].x - p[4].x > p[9].x - p[8].x);
    assert!((p[6].y - p[7].y - 9.).abs() < 0.001, "{p:?}");
    assert!(p[10].y - p[6].y > p[7].y - p[11].y);
}

#[test]
fn tidy_turns_anchors_with_frames_and_scales_only_spacing() {
    let p = tidy_points(
        r#"
        draw line(anchor('t_R','west'),anchor('t_R','east'),anchor('t_A','west'),anchor('t_A','east'));
        draw group() | at([50,60]) | rotate(90) | scale(2) {
            draw tree([0,0],"(A)R;") | mode('tidy') | depth(18) | size(14) | name('t');
        }
    "#,
    );
    assert!(p.iter().all(|v| (v.x - 50.).abs() < 0.001));
    assert!((p[2].y - p[1].y - 36.).abs() < 0.001);
    assert!((p[1].y - p[0].y - helixlang::text_width("R", 14.) - 8.).abs() < 0.001);
}

#[test]
fn tidy_syntax_tree_has_root_labels_and_works_in_both_writers() {
    let fig = helixlang::compile(r#"draw tree([30,100],"((Birds)NP,(fly)VP)S;") | mode('tidy') | depth(28) | gap(12) | size(16) | support(12);"#).unwrap();
    assert_eq!(
        fig.items
            .iter()
            .filter(|i| matches!(i, Item::Line { closed: true, .. }))
            .count(),
        5
    );
    assert!(helixlang::svg::to_svg(&fig).contains(">S</text>"));
    assert!(helixlang::pdf::to_pdf(&fig).unwrap().starts_with(b"%PDF"));
    for src in [
        r#"draw tree([0,0],"(A,A)R;") | mode('tidy') | depth(20) | name('t');"#,
        r#"draw tree([0,0],"(A,B)R;") | mode('tidy') | depth(-1);"#,
        r#"draw tree([0,0],"(A,B)R;") | mode('tidy');"#,
        r#"draw point([0,0],'t_R'); draw tree([0,0],"(A,B)R;") | mode('tidy') | name('t') | depth(10);"#,
    ] {
        assert!(helixlang::compile(src).is_err(), "{src}");
    }
}

#[test]
fn tidy_preserves_clearance_past_short_siblings() {
    for source in [
        "((A,B,C,D,E)F,G,(H,I,J,K,L)M,N)R;",
        "((A,B)Left,Cat,Dog,((D,E)P,F)Right,(G,H)Last)R;",
        "(((A,B)CCCCCCCCCC,D)E,F,((G,H)I,J)K,L,(M,N)O)P;",
    ] {
        let mut options = opt(Mode::Tidy);
        options.gap = 7.;
        options.depth = 18.;
        options.support = 10.;
        let items = tree::draw(&newick::parse(source).unwrap(), &options);
        let frames: Vec<_> = items
            .iter()
            .filter_map(|item| match item {
                Item::Line {
                    pts, closed: true, ..
                } => Some((pts[0], pts[2])),
                _ => None,
            })
            .collect();
        for (i, &(lo, hi)) in frames.iter().enumerate() {
            for &(a, b) in &frames[i + 1..] {
                if hi.x > a.x && b.x > lo.x {
                    assert!(
                        lo.y - b.y >= 6.999 || a.y - hi.y >= 6.999,
                        "{source}: {lo:?}..{hi:?} vs {a:?}..{b:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn tidy_hidden_labels_remain_points_and_lengths_do_not_affect_layout() {
    let points = |tree: &str| {
        tidy_points(&format!(
            r#"draw line('t_R','t_A','t_B'); draw tree([0,0],"{tree}") | name('t') | depth(20) | gap(10) | size(0) | mode('tidy');"#
        ))
    };
    let p = points("(A:0,B:100)R;");
    assert_eq!(p, points("(A,B)R;"));
    assert_eq!(p, [P::new(0., 0.), P::new(20., 5.), P::new(20., -5.)]);
}

#[test]
fn tidy_negative_scale_turns_the_baseline_with_the_frame() {
    let fig = helixlang::compile(
        r#"
        draw line(anchor('t_R','base'),anchor('t_R','east'));
        draw group() | scale(-1) {draw tree([0,0],"R;") | mode('tidy') | depth(20) | name('t');}
    "#,
    )
    .unwrap();
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!()
    };
    let Item::Text { pos, rotate, .. } = fig.items.last().unwrap() else {
        panic!()
    };
    assert_eq!(*pos, pts[0]);
    assert!(pts[1].x < 0.);
    assert_eq!(rotate.abs(), 180.);
}

#[test]
fn deep_comb_and_wide_star() {
    let n = 10000;
    let comb = format!("{}(A,B)X{};", "(".repeat(n), ",C)".repeat(n));
    let root = newick::parse(&comb).unwrap();
    assert_eq!(root.leaf_count(), n + 2);
    assert!(!tree::draw(&root, &opt(Mode::Phylogram)).is_empty());
    assert!(newick::parse(&comb[..comb.len() - 2]).is_err());
    helixlang::compile(&format!(
        r#"draw tree([0,0],"{comb}") | depth(800) | gap(15) | collapse('X');"#
    ))
    .unwrap();
    let star = format!("({}Z);", "A,".repeat(n));
    assert_eq!(newick::parse(&star).unwrap().leaf_count(), n + 1);
}

#[test]
fn indexed_tree_matches_newick() {
    let rows: [(&str, f64, &[usize]); 5] = [
        ("A", 1., &[]),
        ("root", 0., &[3, 2]),
        ("C", 4., &[]),
        ("X", 3., &[0, 4]),
        ("B", 2., &[]),
    ];
    let root = newick::parse("((A:1,B:2)X:3,C:4)root;").unwrap();
    for mode in [Mode::Phylogram, Mode::Cladogram, Mode::Tidy] {
        let items = tree::draw_indexed(1, |i| rows.get(i).copied(), &opt(mode)).unwrap();
        assert_eq!(
            format!("{items:?}"),
            format!("{:?}", tree::draw(&root, &opt(mode)))
        );
    }
    let draw = |children: &[usize], length: f64| {
        tree::draw_indexed(
            0,
            |i| match i {
                0 => Some(("root", 0., children)),
                1 => Some(("A", length, &[][..])),
                _ => None,
            },
            &opt(Mode::Phylogram),
        )
    };
    for children in [&[0][..], &[1, 1], &[2]] {
        assert!(draw(children, 1.).is_err());
    }
    assert!(draw(&[1], f64::NAN).is_err());
}
