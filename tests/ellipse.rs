//! An ellipse, and the box it is inscribed in (`docs/DESIGN.md`).
//!
//! TikZ's `ellipse` is a node shape from `shapes.geometric`: it is sized from
//! the words inside plus `inner sep`, and its border is where a ray leaves
//! `α² + β² = 1`. This language has no node model — a `rect` is a path that
//! knows a box, and an `ellipse` is a path that knows the same box and draws the
//! curve inscribed in it. The keepers of this file are that box: `size=` plus
//! `anchor=`, words to grow around, or things to wrap; no two corners, because
//! an ellipse has none; and a border a path or a `line` can stop on.

use helixlang::{Item, P, Place, ShapeKind, compile, svg};

fn ok(src: &str) -> helixlang::Figure {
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

fn ellipse_of(fig: &helixlang::Figure) -> (P, f32, f32) {
    let Some(Item::Ellipse { center, rx, ry, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Ellipse { .. }))
    else {
        panic!("图里应该有一个椭圆：{:?}", fig.items);
    };
    (*center, *rx, *ry)
}

fn shape<'a>(fig: &'a helixlang::Figure, name: &str) -> &'a helixlang::Shape {
    match fig.names.get(name) {
        Some(Place::Shape(s)) => s,
        other => panic!("`{name}` 应该是一个形状，实际是 {other:?}"),
    }
}

/// `size=` 说的是两条轴的全长，与 `rect` 的盒子同一个词。
#[test]
fn size_is_the_two_axes() {
    let fig = ok("ellipse (100, 50) size=(160, 90);");
    let (center, rx, ry) = ellipse_of(&fig);
    assert_eq!(center, P::new(100.0, 50.0));
    assert_eq!((rx, ry), (80.0, 45.0));
}

/// 一行字撑开一个椭圆，同 `rect` 与 `circle`：框就是字加 `inset`。
#[test]
fn words_size_the_ellipse() {
    let fig = ok("ellipse (40, 40) text=\"An ellipse\";");
    let (center, rx, ry) = ellipse_of(&fig);
    assert_eq!(center, P::new(40.0, 40.0));
    assert!(rx > 0.0 && ry > 0.0, "{rx}×{ry}");
    // 字比行高宽，椭圆也就比行高宽。
    assert!(rx > ry, "一行字的椭圆该是横的：{rx}×{ry}");
    assert!(
        fig.items.iter().any(|i| matches!(i, Item::Text { .. })),
        "字要画出来"
    );
}

/// 方位落在椭圆自己身上：`east` 是 `center + rx`，`north` 是 `center + ry`。
#[test]
fn anchors_sit_on_the_rim_not_on_the_box() {
    let fig = ok(
        "ellipse (10, 20) size=(40, 20) name=e;\npoint (e.east) name=a;\npoint (e.north) name=b;",
    );
    let a = match fig.names.get("a") {
        Some(Place::Point(p)) => *p,
        other => panic!("a 应该是一个点：{other:?}"),
    };
    let b = match fig.names.get("b") {
        Some(Place::Point(p)) => *p,
        other => panic!("b 应该是一个点：{other:?}"),
    };
    assert_eq!(a, P::new(30.0, 20.0), "east 是长轴端点，不是外接盒的角");
    assert_eq!(b, P::new(10.0, 30.0), "north 是短轴端点");
}

/// 角度方位按射线与 `α² + β² = 1` 的交点算，不是外接盒的角。
#[test]
fn an_angle_anchor_is_on_the_curve() {
    let fig = ok("ellipse (0, 0) size=(40, 20) name=e;\npoint (e.45) name=p;");
    let Some(Place::Point(p)) = fig.names.get("p") else {
        panic!("p 应该是一个点");
    };
    let x = p.x / 20.0;
    let y = p.y / 10.0;
    assert!((x * x + y * y - 1.0).abs() < 1e-4, "不在椭圆上：{p:?}");
    assert!(p.x > 0.0 && p.y > 0.0, "45° 在第一象限：{p:?}");
}

/// 一条线把椭圆名当端点，停在边界上，不是穿过中心。
#[test]
fn a_line_stops_on_the_rim() {
    let fig = ok("ellipse (0, 0) size=(40, 20) name=e;\nline (e) (100, 0);");
    let Some(Item::Line { pts, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("图里应该有一条线");
    };
    assert_eq!(pts[0], P::new(20.0, 0.0));
    assert_eq!(pts[1], P::new(100.0, 0.0));
}

/// 射线不是横的也不是竖的时，落点仍在曲线上——这一条是椭圆与盒子的分别。
#[test]
fn a_diagonal_line_stops_on_the_curve() {
    let fig =
        ok("ellipse (0, 0) size=(80, 40) name=e;\nline (e) (100, 100) stroke=accent;");
    let Some(Item::Line { pts, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("图里应该有一条线");
    };
    let p = pts[0];
    let (x, y) = (p.x / 40.0, p.y / 20.0);
    assert!((x * x + y * y - 1.0).abs() < 1e-4, "不在椭圆上：{p:?}");
    // 盒子的角会是 (40, 20)；椭圆在 45° 上比它近。
    assert!(p.x < 40.0 && p.y < 20.0, "{p:?}");
}

/// `fit` 的椭圆内接于围出来的那个盒子。
#[test]
fn a_fitted_ellipse_takes_half_the_box() {
    let fig = ok("point (0, 0) name=a;\npoint (100, 40) name=b;\nellipse fit (a) (b);");
    let (center, rx, ry) = ellipse_of(&fig);
    assert_eq!(center, P::new(50.0, 20.0));
    assert_eq!((rx, ry), (50.0, 20.0));
}

/// 转过的组里 `<ellipse>` 用不了（SVG 的椭圆没有 rotation），于是变成一条
/// 四段曲线的闭合路径；点仍在同一个椭圆上。
#[test]
fn a_turned_ellipse_is_a_path() {
    let fig =
        ok("group at=(0, 0) rotate=30 { ellipse (0, 0) size=(80, 40) fill=warm; }");
    assert!(
        !fig.items.iter().any(|i| matches!(i, Item::Ellipse { .. })),
        "转过的椭圆不能写成 <ellipse>"
    );
    let Some(Item::Path {
        start,
        segs,
        closed,
        ..
    }) = fig.items.last()
    else {
        panic!("应该是一条闭合路径");
    };
    assert!(closed);
    assert_eq!(segs.len(), 4);
    // 世界坐标的 `x²/40² + y²/20² = 1` 是没转过的椭圆；转回去再量。
    let (sin, cos) = 30f32.to_radians().sin_cos();
    let x = start.x * cos + start.y * sin;
    let y = -start.x * sin + start.y * cos;
    let (a, b) = (x / 40.0, y / 20.0);
    assert!(
        (a * a + b * b - 1.0).abs() < 1e-4,
        "起点不在椭圆上：{start:?}"
    );
}

/// 名字表里是椭圆，不是盒子，也不是圆：`meet` 因此不能用它。
#[test]
fn a_named_ellipse_is_an_ellipse() {
    let fig = ok("ellipse (0, 0) size=(40, 20) name=e;");
    assert_eq!(shape(&fig, "e").kind, ShapeKind::Ellipse);
    let message = err("ellipse (0, 0) size=(40, 20) name=e;\nmeet (e) (e) name=m;");
    assert!(message.contains("椭圆"), "{message}");
    assert!(message.contains("半径"), "{message}");
}

/// 椭圆没有两个角：那是盒子的说法。
#[test]
fn an_ellipse_has_no_two_corners() {
    let message = err("ellipse (0, 0) (80, 40);");
    assert!(message.contains("椭圆没有两个角"), "{message}");
}

/// 没有尺寸也没有字，就没有椭圆可画。
#[test]
fn an_ellipse_needs_a_size() {
    let message = err("ellipse (0, 0);");
    assert!(message.contains("size="), "{message}");
    assert!(message.contains("fit"), "{message}");
}

/// 字放不进写死的尺寸，说的是哪一个装不下。
#[test]
fn words_that_do_not_fit_are_named() {
    let message = err("ellipse (0, 0) size=(20, 10) text=\"一个很长的标签\";");
    assert!(message.contains("放不进"), "{message}");
}

/// 椭圆没有角可切。
#[test]
fn a_corner_is_a_rects_word() {
    let message = err("ellipse (0, 0) size=(40, 20) corner=4;");
    assert!(message.contains("椭圆没有角"), "{message}");
}

/// 默认墨照旧：不写颜色就描一条正文色，不铺面。
#[test]
fn a_bare_ellipse_is_stroked() {
    let fig = ok("ellipse (0, 0) size=(40, 20);");
    let (_, _, _, style) = match &fig.items[0] {
        Item::Ellipse { rx, ry, style, .. } => (*rx, *ry, true, style),
        other => panic!("应该是椭圆：{other:?}"),
    };
    assert_eq!(style.stroke, Some(helixlang::palette::text()));
    assert!(style.fill.is_none());
}

/// 写出端用它自己的标签，读者一眼认得出是椭圆。
#[test]
fn svg_writes_an_ellipse_tag() {
    let out = svg::to_svg(&ok("ellipse (10, 20) size=(40, 20);"));
    assert!(
        out.contains("<ellipse cx=\"10\" cy=\"-20\" rx=\"20\" ry=\"10\""),
        "{out}"
    );
}
