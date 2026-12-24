//! 语句一个墨键都没写时拿到的默认（`docs/HELIXLANG.md` §2.3「默认墨」）。
//!
//! TikZ 把这件事放在动词上：`\draw` 就是 `\path[draw]`
//! （`ref/pgf_3.1.12.tds/tex/generic/pgf/frontendlayer/tikz/tikz.code.tex:1951`），
//! 动词自带 0.4pt 黑。CeTZ 放在一张默认表里（`ref/cetz-0.5.3/src/styles.typ:3`）。
//! 我们的语句名字是图元，墨挂在键上，于是默认只能属于语句：一张表，两行，一处定义。
//! 这个文件管那张表，也管它不该伸到哪儿去。

use helixlang::{Figure, Item, Paint, Style, compile, palette};

fn ok(src: &str) -> Figure {
    match compile(src) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

/// Text and math take their ink from `color`.
fn style_of(item: &Item) -> Option<&Style> {
    match item {
        Item::Line { style, .. }
        | Item::Curve { style, .. }
        | Item::Arc { style, .. }
        | Item::Wedge { style, .. }
        | Item::Rect { style, .. }
        | Item::Circle { style, .. }
        | Item::Point { style, .. } => Some(style),
        _ => None,
    }
}

/// 九个画得出东西的语句，一个墨键都不写，线条都是正文墨；`grid` 与 `tree` 发的是
/// 一串 `Line`，每一段都一样。
#[test]
fn every_statement_that_draws_takes_the_body_ink() {
    for src in [
        "draw line([0, 0],[10, 0]);",
        "draw curve([0, 0],[3, 3],[7, 3],[10, 0]);",
        "draw bend([0, 0],[10, 0]);",
        "draw arc([0, 0]) | r(10) | from(0) | to(90);",
        "draw wedge([0, 0]) | inner(4) | outer(8) | from(0) | to(90);",
        "draw rect([0, 0],[10, 10]);",
        "draw circle([5, 5],5);",
        "draw grid([0, 0],[10, 10],5);",
        "draw tree([0, 0],\"(A,B);\") | depth(40);",
    ] {
        let figure = ok(src);
        assert!(!figure.items.is_empty(), "{src} 要画出东西");
        for item in &figure.items {
            let Some(style) = style_of(item) else {
                continue;
            };
            assert_eq!(style.stroke, Some(palette::text()), "{src} → {item:?}");
            assert!(style.fill.is_none(), "{src} 默认只是描边，不填面");
        }
    }
}

/// 点是它自己那一片墨，不是一圈线。
#[test]
fn a_dot_takes_a_fill_rather_than_an_outline() {
    let figure = ok("draw point([1, 1],'a') | dot();");
    let style = style_of(&figure.items[0]).unwrap();
    assert_eq!(style.fill, Some(Paint::Solid(palette::text())));
    assert!(style.stroke.is_none());
}

/// `fill("bg")` or a solid dot needs no outline. These are TikZ's filled shapes.
#[test]
fn a_written_fill_is_not_an_outline() {
    let figure = ok("draw rect([0, 0],[10, 10]) | fill('warm');");
    let style = style_of(&figure.items[0]).unwrap();
    assert!(style.stroke.is_none());
    assert_eq!(
        style.fill,
        Some(Paint::Solid(palette::get("warm").unwrap()))
    );
}

/// An explicit `style` suppresses default ink even when it sets no paint.
/// A style with `stroke("none")` also keeps the geometry invisible.
#[test]
fn a_style_counts_as_saying_what_the_ink_is() {
    let figure = ok(
        "style bare = options() | stroke('none');\ndraw rect([0, 0],[10, 10]) | style('bare');",
    );
    assert!(style_of(&figure.items[0]).unwrap().stroke.is_none());

    let figure = ok(
        "style wide = options() | width(4);\ndraw line([0, 0],[10, 0]) | style('wide');",
    );
    let style = style_of(&figure.items[0]).unwrap();
    assert!(style.stroke.is_none(), "写了 style 就不再补");
}

/// `rect([0,0]) | text("x")` is like TikZ's `\node {x}`. The words supply the ink.
#[test]
fn words_are_ink_enough() {
    let figure = ok("draw rect([0, 0]) | text(\"x\");");
    let style = style_of(&figure.items[0]).unwrap();
    assert!(style.stroke.is_none(), "有字的盒子不补边框");
    assert!(style.fill.is_none());
}

/// `stroke("none")` can intentionally hide the geometry.
#[test]
fn an_explicit_none_is_still_a_legal_statement() {
    let figure = ok("draw line([0, 0],[10, 0]) | stroke('none');");
    assert!(style_of(&figure.items[0]).unwrap().stroke.is_none());
}

/// 默认墨给了描边，箭头也就有了落脚的地方；同 TikZ 的 `\draw[->]`。
#[test]
fn an_arrow_alone_rides_on_the_default_stroke() {
    let figure = ok("draw line([0, 0],[10, 0]) | arrow('end');");
    let style = style_of(&figure.items[0]).unwrap();
    assert_eq!(style.stroke, Some(palette::text()));
    assert_eq!(style.arrow, helixlang::Arrow::End);

    // 关掉描边不是关掉箭头的落脚处：尖画在纸上是它自己的一份墨，与描边无关
    // （`docs/DESIGN.md` 的「尖是独一份的墨」）。
    let figure = ok("draw line([0, 0],[10, 0]) | arrow('end') | stroke('none');");
    let style = style_of(&figure.items[0]).unwrap();
    assert_eq!(style.stroke, None);
    assert_eq!(style.arrow, helixlang::Arrow::End);
}

/// 一张按默认墨写的图：写出来的每一样都看得见。这条是整张表的意思，别的一条一条
/// 查完也就这一句。
#[test]
fn a_figure_written_without_ink_leaves_nothing_invisible() {
    let figure = ok("draw rect([0, 0],[160, 100]) | fill('bg');
 draw grid([20, 20],[140, 80],20) | stroke('border');
 draw line([20, 20],[140, 80]);
 draw circle([80, 50],16);
 draw rect([100, 20],[140, 40]);
 draw point([80, 50],'mid') | dot();
");
    for item in &figure.items {
        let Some(style) = style_of(item) else {
            continue;
        };
        assert!(
            style.stroke.is_some() || style.fill.is_some(),
            "这一样什么都不画：{item:?}"
        );
    }
}

/// Apply the default ink before `opacity(0.5)` so a plain line fades too.
#[test]
fn opacity_fades_the_default_ink() {
    let figure = ok("draw line([0, 0],[10, 0]) | opacity(0.5);");
    let stroke = style_of(&figure.items[0]).unwrap().stroke.unwrap();
    assert!((stroke.a - 0.5).abs() < 1e-6, "{stroke:?}");

    let figure = ok("draw point([1, 1],'a') | dot() | opacity(0.25);");
    let Some(Paint::Solid(fill)) = style_of(&figure.items[0]).unwrap().fill else {
        panic!("点是一个面");
    };
    assert!((fill.a - 0.25).abs() < 1e-6, "{fill:?}");
}
