//! `fill(["warm","accent"])` assigns the top and bottom gradient stops.
//! `Style.fill` stores a `Paint` for both solid and gradient fills.

use helixlang::{Figure, Item, Paint, Rgba, compile, palette, svg};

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

/// 第一个矩形是怎么填的。
fn fill(src: &str) -> Option<Paint> {
    match &ok(src).items[0] {
        Item::Rect { style, .. } => style.fill,
        other => panic!("第一件东西应当是框：{other:?}"),
    }
}

#[test]
fn a_flat_fill_is_still_one_colour() {
    let accent = palette::get("accent").expect("a colour");
    assert_eq!(
        fill("draw rect([0, 0],[10, 10]) | fill('accent');"),
        Some(Paint::Solid(accent))
    );
    assert_eq!(fill("draw rect([0, 0],[10, 10]);"), None);
    assert_eq!(fill("draw rect([0, 0],[10, 10]) | fill('none');"), None);
}

#[test]
fn a_shade_keeps_both_ends() {
    let Some(Paint::Shade { top, bottom, .. }) =
        fill("draw rect([0, 0],[10, 10]) | fill(['bg','accent']);")
    else {
        panic!("expected a gradient for two color stops");
    };
    assert_eq!(top, palette::get("bg").expect("a colour"));
    assert_eq!(bottom, palette::get("accent").expect("a colour"));
    // 两端不混：`top` 是上沿那个色，不是平均出来的某一个。
    assert_ne!(top, bottom);
}

/// 渐变是**渲染器**画的，所以 IR 交出去的是一条 `<linearGradient>`，不是一串色。
#[test]
fn a_shade_is_written_as_a_gradient() {
    let page = svg::to_svg(&ok("draw rect([0, 0],[10, 10]) | fill(['bg','accent']);"));
    assert!(page.contains("<defs>"), "{page}");
    assert!(
        page.contains(
            "<linearGradient id=\"shade0\" x1=\"0.5\" y1=\"0\" x2=\"0.5\" y2=\"1\">"
        ),
        "从上到下：{page}"
    );
    assert!(page.contains("fill=\"url(#shade0)\""), "{page}");
    assert_eq!(page.matches("<stop ").count(), 2, "两端两个站位：{page}");
    assert_eq!(page.matches("<defs>").count(), 1, "一份定义：{page}");
}

/// 两个渐变是两条定义：一条被两个面共用会让后一个用上前一个的两端。
#[test]
fn two_shades_are_two_gradients() {
    let page = svg::to_svg(&ok(
        "draw rect([0, 0],[10, 10]) | fill(['bg','accent']);\ndraw rect([20, 0],[30, 10]) | fill(['accent','bg']);",
    ));
    assert!(page.contains("id=\"shade0\""), "{page}");
    assert!(page.contains("id=\"shade1\""), "{page}");
    assert!(
        page.contains("url(#shade0)") && page.contains("url(#shade1)"),
        "{page}"
    );
}

/// 平涂的图一个字节没变：没有渐变就不写 `<defs>`，`figures/` 的金样因此不动。
#[test]
fn a_page_without_shades_has_no_defs() {
    let page = svg::to_svg(&ok("draw rect([0, 0],[10, 10]) | fill('accent');"));
    assert!(!page.contains("<defs>"), "{page}");
}

#[test]
fn a_shade_needs_a_colour_at_both_ends() {
    let message = err("draw rect([0, 0],[10, 10]) | fill(['bg','none']);");
    assert!(message.contains("not `none`"), "{message}");
    let message = err("draw rect([0, 0],[10, 10]) | fill(['bg',12]);");
    assert!(message.contains("Expected a color name"), "{message}");
    let message = err("draw rect([0, 0],[10, 10]) | fill(['bg','nope']);");
    assert!(message.contains("No color named `nope`"), "{message}");
}

/// Two dots have no drawing-specific meaning.
#[test]
fn dots_outside_a_value_are_rejected() {
    let message = err("draw rect([0, 0],[10, 10]) ..;");
    assert!(message.contains("at `.` (Syntax)"), "{message}");
}

/// The same `opacity` applies to both gradient stops.
#[test]
fn opacity_fades_both_ends() {
    let Some(Paint::Shade { top, bottom, .. }) =
        fill("draw rect([0, 0],[10, 10]) | fill(['bg','accent']) | opacity(0.5);")
    else {
        panic!("还是渐变");
    };
    assert!((top.a - 0.5).abs() < 1e-6, "{top:?}");
    assert!((bottom.a - 0.5).abs() < 1e-6, "{bottom:?}");
}

/// 中间那一点是两个端的直线插值：不是 gamma 校正过的，也不是两端的某一个。
#[test]
fn the_middle_of_a_shade_is_between_its_ends() {
    let paint = Paint::Shade {
        top: Rgba::rgb(0.0, 0.0, 0.0),
        bottom: Rgba::rgb(1.0, 0.5, 0.0),
        angle: 0.0,
    };
    let mid = paint.at(0.5);
    assert!((mid.r - 0.5).abs() < 1e-6, "{mid:?}");
    assert!((mid.g - 0.25).abs() < 1e-6, "{mid:?}");
    assert_eq!(paint.at(-1.0).r, 0.0, "到顶就夹住");
    assert_eq!(paint.at(2.0).r, 1.0, "到底也夹住");
    assert_eq!(Paint::Solid(Rgba::rgb(0.2, 0.3, 0.4)).at(0.9).g, 0.3);
}

/// The axis angle turns the gradient. At 90° it runs left to right and at 45°
/// it spans two corners (`pgfmanual-en-tikz-actions.tex:988`).
#[test]
fn an_angle_turns_the_gradient_not_the_shape() {
    let Some(Paint::Shade { angle, .. }) =
        fill("draw rect([0, 0],[10, 10]) | fill(['bg','accent']) | shading('axis',90);")
    else {
        panic!("还是渐变");
    };
    assert_eq!(angle, 90.0);

    let page = svg::to_svg(&ok(
        "draw rect([0, 0],[10, 10]) | fill(['bg','accent']) | shading('axis',90);",
    ));
    assert!(
        page.contains("x1=\"0\" y1=\"0.5\" x2=\"1\" y2=\"0.5\""),
        "从左到右：{page}"
    );
    // 渐变转了，盒子没转。
    assert!(
        page.contains("<rect x=\"0\" y=\"-10\" width=\"10\" height=\"10\""),
        "{page}"
    );

    let page = svg::to_svg(&ok(
        "draw rect([0, 0],[10, 10]) | fill(['bg','accent']) | shading('axis',45);",
    ));
    assert!(
        page.contains("x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\""),
        "45° 从左上角到右下角：{page}"
    );
}

/// An axis angle can use the default stops, or a pair of colors.
#[test]
fn an_angle_needs_a_gradient_to_turn() {
    assert!(
        err("draw rect([0, 0],[10, 10]) | fill('bg') | shading('axis',90);")
            .contains("requires a two-color `fill([")
    );
    assert!(matches!(
        fill("draw rect([0,0],[10,10]) | shading('axis',90);"),
        Some(Paint::Shade { angle: 90., .. })
    ));
    assert!(
        err("draw rect([0, 0],[10, 10]) | fill(['bg','accent']) | shading('axis','down');")
            .contains("requires a numeric angle")
    );
}
