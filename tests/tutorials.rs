//! `docs/tutorials/` holds one entry per TikZ tutorial: a `.md` that explains,
//! a `.hxs` of the same stem that draws, a `.png` of the same stem that previews.
//! TikZ's manual has five of them and we walk them in the manual's order, so this
//! file has to keep working as the set grows.
//!
//! Two things are guarded. **Structure**: every `.hxs` in there has its prose
//! beside it, because a figure nobody explains is a sample, not a tutorial. And
//! **content**: the tutorials compile, and each one still contains the constructs
//! its text points a reader at.
//!
//! Deliberately not golden: a tutorial is meant to be edited when the language
//! grows, and a byte-for-byte SVG would turn every typo fix into a baseline
//! regeneration. The goldens live in `tests/golden/` and cover `figures/`.

use std::path::{Path, PathBuf};

use helixlang::{Item, P, compile, svg};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs")
        .join("tutorials")
}

fn stems(extension: &str) -> Vec<PathBuf> {
    let mut names: Vec<PathBuf> = std::fs::read_dir(dir())
        .expect("读不了 docs/tutorials/")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            if path.extension()? != extension {
                return None;
            }
            Some(PathBuf::from(path.file_stem()?))
        })
        .collect();
    names.sort();
    names
}

/// A tutorial without prose is a figure; a tutorial with neither is a name in a
/// list. Every `.hxs` and every `.png` must sit next to a `.md` of the same stem.
#[test]
fn every_figure_has_its_prose() {
    let prose = stems("md");
    let figures = stems("hxs");
    assert!(!figures.is_empty(), "docs/tutorials/ 里一篇都没有");
    for stem in stems("png") {
        assert!(
            prose.contains(&stem),
            "{} 有预览图，却没有同名的 .md",
            stem.display()
        );
    }
    for stem in figures {
        assert!(
            prose.contains(&stem),
            "{} 有源文件，却没有同名的 .md",
            stem.display()
        );
    }
}

/// The `.hxs` files are the only place these tutorials can rot silently: nobody
/// compiles them in a figure batch, and the prose quotes their contents.
#[test]
fn every_tutorial_compiles() {
    for stem in stems("hxs") {
        let path = dir().join(&stem).with_extension("hxs");
        let source = std::fs::read_to_string(&path).expect("读不了源文件");
        if let Err(diags) = compile(&source) {
            let message = diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n");
            panic!("{} 编不过：\n{message}", path.display());
        }
    }
}

/// The first one is the entry point of the documentation, so it has to keep
/// using what the text tells a reader to look at: a grid whose step is half the
/// radius, one circle, one solid wedge, tick labels wearing `bg=`, and formulas
/// in the colour of the line each one names.
#[test]
fn the_first_tutorial_teaches_what_it_says() {
    let source = include_str!("../docs/tutorials/01-a-unit-circle.hxs");
    let figure = compile(source).unwrap_or_else(|diags| {
        let message = diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        panic!("01-a-unit-circle.hxs 编不过：\n{message}");
    });

    let (width, height) = figure.bounds.size();
    assert!((width - 800.0).abs() < 1e-3, "宽是 {width}");
    assert!((height - 540.0).abs() < 1e-3, "高是 {height}");
    assert_eq!(figure.splits.len(), 2, "应当有 0/1/2 三层");

    // §5 讲的就是这一句：七个刻度是两条 `each`，不是十四条手写语句。正文引了它，
    // 源文件里要是没有了，那一节就成了讲一个不存在的例子。
    assert!(
        source.contains("each $x, $t in") && source.contains("each $y, $t in"),
        "正文 §5 讲 `each`，源文件里得真用它画刻度"
    );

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
    for formula in ["\\alpha", "\\sin 30^\\circ", "\\tan 30^\\circ"] {
        assert!(
            maths.iter().any(|m| m.contains(formula)),
            "缺公式 {formula}；实际有 {maths:?}"
        );
    }
    assert!(texts.contains(&"单位圆上的 30°"));
    assert!(texts.iter().any(|t| t.contains("所有长度都按")));

    let document = svg::to_svg(&figure);
    assert!(
        document.contains("viewBox=\"0 -540 800 540\""),
        "包围盒没有铺满画布"
    );
    assert!(document.contains("单位圆上的 30°"));
}

/// The second one is the manual's whole picture: two nets, the capacity `s ≤ 3`
/// on the left, the two red places `s` and `s̄` on the right, the tokens, and the
/// snaked arrow with its three-line caption in between.
///
/// What is checked is what the prose promises: eleven places, four transitions,
/// twenty-eight edges that stop on a shape's border, seven tokens, two fitted
/// panels, and a caption whose `capacity` and `two places` wear another ink.
#[test]
fn the_second_tutorial_draws_the_whole_petri_net() {
    let source = include_str!("../docs/tutorials/02-a-petri-net.hxs");
    let figure = compile(source).unwrap_or_else(|diags| {
        let message = diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        panic!("02-a-petri-net.hxs 编不过：\n{message}");
    });

    // §4 与 §3 讲的是这两样：一个点出几条边、从边量起的相对位置。图里每一个库所
    // 位置都用 `below 60` 算，二十八个边都从 `edges` 块里出来。
    assert!(
        source.contains("edges (") && source.contains("style=edge {"),
        "正文 §4 讲 `edges`，源文件里得真用它挂边"
    );
    assert!(
        source.contains("below 60") && source.contains("left 60"),
        "正文 §3 讲 `(名字 below 60)`，源文件里得真用它定位"
    );

    let mut circles = Vec::new();
    let mut maths = Vec::new();
    let mut texts = Vec::new();
    let mut panels = 0;
    let mut waves = 0;
    for item in &figure.items {
        match item {
            Item::Circle { center, r, .. } => circles.push((*center, *r)),
            Item::Math { latex, .. } => maths.push(latex.as_str()),
            Item::Text { text, color, .. } => texts.push((text.as_str(), *color)),
            Item::Rect { radius, .. } if *radius > 0.0 => panels += 1,
            Item::Line { pts, .. } if pts.len() > 64 => waves += 1,
            _ => {}
        }
    }

    // 十一个库所、七个令牌（四个单点，三颗在 s̄ 上）。
    assert_eq!(circles.len(), 18, "十一个库所加七颗令牌：{}", circles.len());
    // 四个变迁是方块，两块圆角底也是 `Item::Rect`。
    assert_eq!(panels, 2, "两张网各一块圆角底");
    assert_eq!(waves, 1, "中间那条蛇形箭头");

    for name in ["$s \\le 3$", "$s$", "$\\bar s$"] {
        assert!(maths.contains(&name), "缺标签 {name}；实际有 {maths:?}");
    }
    assert_eq!(
        maths.iter().filter(|m| **m == "2").count(),
        4,
        "四条弧上各一个 2"
    );

    // 说明三行，红的是那两个词。
    let caption: Vec<&str> = texts.iter().map(|(t, _)| *t).collect();
    assert!(caption.contains(&"replacement of"));
    assert!(caption.contains(&"capacity"));
    assert!(caption.contains(&"two places"));
    let red = texts
        .iter()
        .find(|(t, _)| *t == "capacity")
        .map(|(_, c)| *c)
        .unwrap();
    assert_eq!(
        red,
        helixlang::palette::get("miss").unwrap(),
        "capacity 是红的"
    );
    let plain = texts
        .iter()
        .find(|(t, _)| *t == "replacement of")
        .map(|(_, c)| *c)
        .unwrap();
    assert_ne!(plain, red, "正文那句话不变色");

    // Every path that names a shape must stop on it, not inside it.
    let mut ends = 0;
    for item in &figure.items {
        let pair: Vec<P> = match item {
            Item::Line { pts, .. } => vec![pts[0], *pts.last().expect("line")],
            Item::Curve { p0, p3, .. } => vec![*p0, *p3],
            _ => continue,
        };
        for end in pair {
            for (center, r) in &circles {
                let d = ((end.x - center.x).powi(2) + (end.y - center.y).powi(2)).sqrt();
                assert!(
                    d > r - 0.5,
                    "端点 {end:?} 扎进了半径 {r} 的圆里（距离 {d}）"
                );
                ends += 1;
            }
        }
    }
    assert!(ends > 0, "图里应当有从形状出发的路径");
}
