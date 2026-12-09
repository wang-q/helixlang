//! The tutorial is part of the documentation, so its figure has to keep
//! compiling and has to keep using the constructs the prose promises.
//!
//! This is deliberately not a golden: the tutorial is meant to be edited when
//! the language grows, and a byte-for-byte SVG would turn every typo fix into a
//! baseline regeneration. What must not drift is the set of features the text
//! tells a reader to look at.

use helixlang::{Item, compile, svg};

#[test]
fn tutorial_figure_compiles_and_teaches_what_it_says() {
    let source = include_str!("../tutorial/unit-circle.hxs");
    let figure = compile(source).unwrap_or_else(|diags| {
        let message = diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        panic!("tutorial/unit-circle.hxs 编不过：\n{message}");
    });

    let (width, height) = figure.bounds.size();
    assert!((width - 800.0).abs() < 1e-3, "宽是 {width}");
    assert!((height - 480.0).abs() < 1e-3, "高是 {height}");
    assert_eq!(figure.splits.len(), 2, "应当有 0/1/2 三层");

    for name in ["o", "p", "f", "t"] {
        assert!(figure.names.contains_key(name), "缺命名点 {name}");
    }

    let mut circles = 0;
    let mut wedges = 0;
    let mut maths = Vec::new();
    let mut texts = Vec::new();
    for item in &figure.items {
        match item {
            Item::Circle { .. } => circles += 1,
            Item::Wedge { .. } => wedges += 1,
            Item::Math { latex, .. } => maths.push(latex.as_str()),
            Item::Text { text, .. } => texts.push(text.as_str()),
            _ => {}
        }
    }

    assert_eq!(circles, 1);
    assert_eq!(wedges, 1, "角度扇形是这张图的重点");
    for formula in ["\\alpha", "\\sin 30^\\circ = 1/2", "\\tan 30^\\circ"] {
        assert!(
            maths.iter().any(|m| m.contains(formula)),
            "缺公式 {formula}；实际有 {maths:?}"
        );
    }
    assert!(texts.contains(&"单位圆上的 30°"));
    assert!(texts.iter().any(|t| t.contains("所有长度都按")));

    let document = svg::to_svg(&figure);
    assert!(
        document.contains("viewBox=\"0 -480 800 480\""),
        "包围盒没有铺满画布"
    );
    assert!(document.contains("单位圆上的 30°"));
}
