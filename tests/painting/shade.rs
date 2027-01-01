//! `fill=["warm","accent"]` assigns the top and bottom gradient stops.
//! `Style.fill` stores a `Paint` for both solid and gradient fills.

use helixlang::{Figure, Item, Paint, compile, palette};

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
        fill("draw rect([0, 0],[10, 10], fill='accent');"),
        Some(Paint::Solid(accent))
    );
    assert_eq!(fill("draw rect([0, 0],[10, 10]);"), None);
    assert_eq!(fill("draw rect([0, 0],[10, 10], fill='none');"), None);
}

#[test]
fn a_shade_keeps_both_ends() {
    let Some(Paint::Shade { top, bottom, .. }) =
        fill("draw rect([0, 0],[10, 10], fill=['bg','accent']);")
    else {
        panic!("expected a gradient for two color stops");
    };
    assert_eq!(top, palette::get("bg").expect("a colour"));
    assert_eq!(bottom, palette::get("accent").expect("a colour"));
    // 两端不混：`top` 是上沿那个色，不是平均出来的某一个。
    assert_ne!(top, bottom);
}

#[test]
fn a_shade_needs_a_colour_at_both_ends() {
    let message = err("draw rect([0, 0],[10, 10], fill=['bg','none']);");
    assert!(message.contains("not `none`"), "{message}");
    let message = err("draw rect([0, 0],[10, 10], fill=['bg',12]);");
    assert!(message.contains("Expected a color name"), "{message}");
    let message = err("draw rect([0, 0],[10, 10], fill=['bg','nope']);");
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
        fill("draw rect([0, 0],[10, 10], fill=['bg','accent'], opacity=0.5);")
    else {
        panic!("还是渐变");
    };
    assert!((top.a - 0.5).abs() < 1e-6, "{top:?}");
    assert!((bottom.a - 0.5).abs() < 1e-6, "{bottom:?}");
}

/// An axis angle can use the default stops, or a pair of colors.
#[test]
fn an_angle_needs_a_gradient_to_turn() {
    assert!(
        err("draw rect([0, 0],[10, 10], fill='bg', shading=['axis',90]);")
            .contains("requires a two-color `fill=[")
    );
    assert!(matches!(
        fill("draw rect([0,0],[10,10], shading=['axis',90]);"),
        Some(Paint::Shade { angle: 90., .. })
    ));
    assert!(
        err(
            "draw rect([0, 0],[10, 10], fill=['bg','accent'], shading=['axis','down']);"
        )
        .contains("requires a numeric angle")
    );
}
