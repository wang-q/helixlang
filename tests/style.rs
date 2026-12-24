//! 有名字的线宽与有名字的虚线（`docs/HELIXLANG.md` §2.3）。
//!
//! TikZ 把这些名字写成样式：`\draw[thick]`、`\draw[dashed]`，一个裸词就把线改粗、
//! 改成虚线。裸词在这里一律展开成 `键=值`，所以名字落在值上：`width=thick`、
//! `dash=dashed`。名字不是别的语法，就是把一列数起了个名——`thick` 是 0.8pt，
//! `dashed` 是 3pt 与 3pt（`tikz.code.tex:1577-1601`）。这个文件管两张名字表，
//! 以及它们彼此之间的那个依赖：带点的图案拿线宽当点长。

use helixlang::{Figure, Item, Style, compile, svg};

/// 一个 TeX 点在逻辑像素里的长度：1cm = 60px，1pt = 1/72.27 inch。
const PT: f32 = 60.0 * 2.54 / 72.27;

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

fn err(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn style_of(src: &str) -> Style {
    let fig = ok(src);
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    *style
}

fn parts(src: &str) -> Vec<f32> {
    style_of(src)
        .dash
        .map(|d| d.parts().to_vec())
        .unwrap_or_default()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn the_seven_names_are_the_seven_widths_tikz_gives() {
    let table = [
        ("ultra-thin", 0.1),
        ("very-thin", 0.2),
        ("thin", 0.4),
        ("semithick", 0.6),
        ("thick", 0.8),
        ("very-thick", 1.2),
        ("ultra-thick", 1.6),
    ];
    let mut last = 0.0;
    for (name, pt) in table {
        let style = style_of(&format!("draw line([0,0],[10,0]) | width('{name}');"));
        assert!(
            near(style.width, pt * PT),
            "`{name}` 是 {pt}pt，也就是 {}px，不是 {}",
            pt * PT,
            style.width
        );
        assert!(style.width > last, "七个名字该从细到粗：`{name}`");
        last = style.width;
    }
}

#[test]
fn a_name_and_its_number_draw_the_same_line() {
    let named = ok("draw line([0,0],[10,0]) | width('thick');");
    let numeric = ok(&format!("draw line([0,0],[10,0]) | width({});", 0.8 * PT));
    let (Item::Line { style: a, .. }, Item::Line { style: b, .. }) =
        (&named.items[0], &numeric.items[0])
    else {
        panic!("两条线");
    };
    assert!(near(a.width, b.width), "{} 对 {}", a.width, b.width);
    assert_eq!(svg::to_svg(&named), svg::to_svg(&numeric));
}

#[test]
fn a_later_style_definition_shadows_from_its_position_and_groups_restore_outer() {
    let fig = ok("style edge= options() | width(2);
 draw line([0,0],[10,0]) | style('edge');
 draw group() { style edge= options() | width(4); draw line([0,1],[10,1]) | style('edge'); }
 draw line([0,2],[10,2]) | style('edge');
 style edge= options() | width(6); draw line([0,3],[10,3]) | style('edge');");
    let widths: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { style, .. } => Some(style.width),
            _ => None,
        })
        .collect();
    assert_eq!(widths, vec![2.0, 4.0, 2.0, 6.0]);
}

#[test]
fn a_style_must_be_defined_before_its_use() {
    let message = err(
        "draw line([0,0],[10,0]) | style('later');\nstyle later= options() | width(2);",
    );
    assert!(message.contains("No style named `later`"), "{message}");
}

#[test]
fn a_width_can_still_be_a_number_and_a_negative_one_is_refused() {
    assert!(near(
        style_of("draw line([0,0],[10,0]) | width(2.5);").width,
        2.5
    ));
    let message = err("draw line([0,0],[10,0]) | width(-1);");
    assert!(message.contains("cannot be negative"), "{message}");
}

#[test]
fn a_width_name_that_is_not_one_lists_the_ones_that_are() {
    let message = err("draw line([0,0],[10,0]) | width('heavy');");
    assert!(message.contains("heavy"), "{message}");
    assert!(
        message.contains("`ultra-thin`") && message.contains("`ultra-thick`"),
        "{message}"
    );
}

#[test]
fn a_style_cannot_assign_an_object_name() {
    let message = err(
        "style named= options() | name('edge'); draw line([0,0],[10,0]) | style('named');",
    );
    assert!(
        message.contains("`name=` cannot be written inside `style=`"),
        "{message}"
    );
}

#[test]
fn the_plain_patterns_are_their_lengths() {
    // `tikz.code.tex:1588-1590`：3pt 对 3pt、2pt、6pt。
    let dashed = parts("draw line([0,0],[10,0]) | dash('dashed');");
    assert_eq!(dashed.len(), 2);
    assert!(
        near(dashed[0], 3.0 * PT) && near(dashed[1], 3.0 * PT),
        "{dashed:?}"
    );
    let dense = parts("draw line([0,0],[10,0]) | dash('densely-dashed');");
    assert!(near(dense[1], 2.0 * PT), "{dense:?}");
    let loose = parts("draw line([0,0],[10,0]) | dash('loosely-dashed');");
    assert!(near(loose[1], 6.0 * PT), "{loose:?}");
}

#[test]
fn a_pattern_with_a_dot_takes_its_dot_from_the_line_width() {
    // `dotted` 是 `on \pgflinewidth off 2pt`（`tikz.code.tex:1585`），所以它读在
    // `width=` 之后：这里两个宽度给出两个点长。
    let thin = parts("draw line([0,0],[10,0]) | width('thin') | dash('dotted');");
    let thick = parts("draw line([0,0],[10,0]) | width('thick') | dash('dotted');");
    assert!(near(thin[0], 0.4 * PT), "{thin:?}");
    assert!(near(thick[0], 0.8 * PT), "{thick:?}");
    assert!(
        near(thin[1], 2.0 * PT) && near(thick[1], 2.0 * PT),
        "间隔不随线宽变"
    );
}

#[test]
fn the_three_dot_patterns_have_three_pairs() {
    let dot = parts("draw line([0,0],[10,0]) | dash('dash-dot');");
    assert_eq!(dot.len(), 4, "{dot:?}");
    let dots = parts("draw line([0,0],[10,0]) | dash('dash-dot-dot');");
    assert_eq!(dots.len(), 6, "{dots:?}");
    let dense = parts("draw line([0,0],[10,0]) | dash('densely-dash-dot-dot');");
    assert_eq!(dense.len(), 6, "{dense:?}");
    assert!(near(dense[1], 1.0 * PT), "{dense:?}");
}

#[test]
fn a_pattern_can_be_written_out_with_more_than_two_lengths() {
    // Array entries alternate between a painted length and a gap.
    let written = parts("draw line([0,0],[10,0]) | dash([2, 3, 4, 4]);");
    assert_eq!(written, vec![2.0, 3.0, 4.0, 4.0]);
    let out = svg::to_svg(&ok(
        "[2,3,4,4] as @pattern; draw line([0,0],[10,0]) | dash(@pattern);",
    ));
    assert!(
        out.contains("stroke-dasharray=\"2 3 4 4\""),
        "四个长度要原样交给 SVG：\n{out}"
    );
}

#[test]
fn solid_is_the_name_for_having_no_pattern() {
    assert!(
        style_of("draw line([0,0],[10,0]) | dash('solid');")
            .dash
            .is_none()
    );
}

#[test]
fn an_odd_count_is_not_a_pattern() {
    let message = err("draw line([0,0],[10,0]) | dash([1, 2, 3]);");
    assert!(message.contains("`dash=`"), "{message}");
    assert!(message.contains("`[2,1,4,1]`"), "{message}");
    let five = err("draw line([0,0],[10,0]) | dash([1, 2, 1, 2, 1, 2, 1, 2, 1, 2]);");
    assert!(five.contains("`dash=`"), "{five}");
}

#[test]
fn a_dash_name_that_is_not_one_lists_the_ones_that_are() {
    let message = err("draw line([0,0],[10,0]) | dash('wavy');");
    assert!(message.contains("wavy"), "{message}");
    assert!(message.contains("`densely-dash-dot-dot`"), "{message}");
}

#[test]
fn a_dash_name_writes_the_same_bytes_as_its_lengths() {
    let named = svg::to_svg(&ok("draw line([0,0],[10,0]) | dash('densely-dashed');"));
    let numeric = svg::to_svg(&ok(&format!(
        "draw line([0,0],[10,0]) | dash([{},{}]);",
        3.0 * PT,
        2.0 * PT
    )));
    assert_eq!(named, numeric);
}

#[test]
fn opacity_clamps_only_when_the_expression_asks_for_it() {
    for (value, endpoint) in [("-0.5", "0"), ("1.5", "1")] {
        let bad = err(&format!("draw line([0,0],[10,0]) | opacity({value});"));
        assert!(bad.contains("opacity") && bad.contains("0 and 1"), "{bad}");
        let explicit = ok(&format!(
            "{value} as @a; draw line([0,0],[10,0]) | opacity(@a | clamp(0,1));"
        ));
        let expected = ok(&format!("draw line([0,0],[10,0]) | opacity({endpoint});"));
        assert_eq!(svg::to_svg(&explicit), svg::to_svg(&expected));
    }
}

#[test]
fn group_scale_rejects_zero_and_accepts_negative_values() {
    let message = err("draw group() | scale(0) { draw line([0,0],[10,0]); }");
    assert!(
        message.contains("cannot be less than 0.000001"),
        "{message}"
    );
    let message = err("draw group() | scale(0.0000005) { draw line([0,0],[10,0]); }");
    assert!(
        message.contains("cannot be less than 0.000001"),
        "{message}"
    );
    ok("draw group() | scale(0.000001) { draw line([0,0],[10,0]); }");
    ok("draw group() | scale(-2) { draw line([0,0],[10,0]); }");
}

#[test]
fn negative_group_scale_keeps_radial_sizes_positive() {
    let circle = ok("draw group() | scale(-2) { draw circle([0, 0],10); }");
    let Item::Circle { center, r, .. } = circle.items[0] else {
        panic!("应该编译成圆");
    };
    assert_eq!(r, 20.0);
    assert_eq!(center, helixlang::P::new(0.0, 0.0));

    let arc =
        ok("draw group() | scale(-2) { draw arc([0, 0]) | r(10) | from(0) | to(90); }");
    let Item::Arc { r, from, to, .. } = arc.items[0] else {
        panic!("应该编译成弧");
    };
    assert_eq!((r, from, to), (20.0, 180.0, 270.0));

    let wedge = ok(
        "draw group() | scale(-2) { draw wedge([0, 0]) | inner(5) | outer(10) | from(0) | to(90); }",
    );
    let Item::Wedge {
        inner,
        outer,
        from,
        to,
        ..
    } = wedge.items[0]
    else {
        panic!("应该编译成环形扇区");
    };
    assert_eq!((inner, outer, from, to), (10.0, 20.0, 180.0, 270.0));
}

#[test]
fn a_written_bbox_does_not_hide_overflowing_radii() {
    for source in [
        "bbox [[0, 0],[100, 100]]; draw group() | scale(2) { draw circle([0, 0],2e38); }",
        "bbox [[0, 0],[100, 100]]; draw group() | scale(2) { draw arc([0, 0]) | r(2e38) | from(0) | to(90); }",
        "bbox [[0, 0],[100, 100]]; draw group() | scale(2) { draw wedge([0, 0]) | inner(1) | outer(2e38) | from(0) | to(90); }",
    ] {
        let message = err(source);
        assert!(message.contains("The scaled radius of"), "{message}");
    }
}

#[test]
fn nested_group_scales_must_stay_finite() {
    let message = err("draw group() | scale(2) {
 draw group() | scale(2e38) {
 draw line([0, 0],[1, 0]);
 }
 }");
    assert!(
        message.contains(
            "The combined transform of `group` exceeds the finite numeric range"
        ),
        "{message}"
    );
}

#[test]
fn transformed_coordinates_must_stay_finite() {
    let message = err("draw group() | scale(2) {
 draw line([2e38, 0],[0, 0]);
 }");
    assert!(
        message.contains(
            "A point exceeds the finite numeric range after the coordinate transform"
        ),
        "{message}"
    );
}

#[test]
fn nested_style_references_resolve_in_the_scope_of_each_use() {
    let figure = ok("style derived= options() | style('base');
        style base= options() | width(2);
        draw line([0,0],[10,0]) | style('derived');
        draw group() { style base= options() | width(4); draw line([0,1],[10,1]) | style('derived'); }
        draw line([0,2],[10,2]) | style('derived');
        style base= options() | width(6);
        draw line([0,3],[10,3]) | style('derived');
        draw line([0,4],[10,4]) | width(8) | width(9) | style('derived');");
    let widths: Vec<_> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { style, .. } => Some(style.width),
            _ => None,
        })
        .collect();
    assert_eq!(widths, vec![2.0, 4.0, 2.0, 6.0, 9.0]);
    assert!(
        err("style derived= options() | style('missing'); draw line([0,0],[10,0]) | style('derived');")
            .contains("No style named `missing`")
    );
}

#[test]
fn nested_scales_cannot_underflow_to_a_singular_transform() {
    let source = format!(
        "{}draw point([1,1],'p');{}",
        "draw group() | scale(0.000001) {".repeat(8),
        "}".repeat(8)
    );
    assert!(err(&source).contains("underflow"));
    let nonzero = format!(
        "{}draw point([1,1],'p');{}",
        "draw group() | scale(0.000001) {".repeat(7),
        "}".repeat(7)
    );
    ok(&nonzero);
}

#[test]
fn group_scale_changes_chords_but_not_decoration_lengths() {
    for scale in [2, -2] {
        for decoration in ["| wave([3,10])", "| zigzag()", "| arrow('end')"] {
            let grouped = ok(&format!(
                "draw group() | scale({scale}) {{ draw line([0,0],[100,0]) {decoration}; }}"
            ));
            let direct = ok(&format!(
                "draw line([0,0],[{},0]) {decoration};",
                100 * scale
            ));
            assert_eq!(
                svg::to_svg(&grouped),
                svg::to_svg(&direct),
                "{decoration}, scale={scale}"
            );
        }
    }
}

#[test]
fn arrow_with_an_unrecognised_value_is_reported() {
    let message = err("draw line([0, 0],[100, 0]) | arrow(3);");
    assert!(message.contains("`arrow=`"), "{message}");
}
