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
    let fig = ok("draw ellipse([100, 50]) | size([160, 90]);");
    let (center, rx, ry) = ellipse_of(&fig);
    assert_eq!(center, P::new(100.0, 50.0));
    assert_eq!((rx, ry), (80.0, 45.0));
}

/// 一行字撑开一个椭圆，比撑开一个盒子多乘 `√2`：PGF 的 `1.4142136`
/// （`pgflibraryshapes.geometric.code.tex:39-40`）。同一个字框，盒子的四条边在字框外，
/// 椭圆要往里缩，否则四个角落在曲线外面。
#[test]
fn words_grow_the_ellipse_by_root_two() {
    let fig = ok(
        "draw rect([40, 40]) | text(\"An ellipse\");\ndraw ellipse([40, 40]) | text(\"An ellipse\");",
    );
    let Some(Item::Rect { min, max, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("图里应该有一个盒子");
    };
    let (w, h) = (max.x - min.x, max.y - min.y);
    let (_, rx, ry) = ellipse_of(&fig);
    let k = std::f32::consts::SQRT_2;
    assert!((rx - w * k / 2.0).abs() < 1e-3, "{rx} 对字框宽 {w}");
    assert!((ry - h * k / 2.0).abs() < 1e-3, "{ry} 对字框高 {h}");
    // 字框的四个角正好在曲线上，这是 `√2` 的定义。
    let (u, v) = (w / 2.0 / rx, h / 2.0 / ry);
    assert!((u * u + v * v - 1.0).abs() < 1e-4, "四角不在曲线上");
}

/// The minimum size floors the ellipse's bounding box; each semi-axis is at least half that floor.
#[test]
fn a_floor_sets_the_ellipse_box_diameter() {
    let fig = ok("draw ellipse([0, 0]) | text(\"x\") | minimum(80) | name('e');");
    let (_, rx, ry) = ellipse_of(&fig);
    assert!((rx - 40.0).abs() < 1e-4, "rx = {rx}");
    assert!((ry - 40.0).abs() < 1e-4, "ry = {ry}");
}

/// 写死的尺寸要装得下字框的**四个角**，不是装得下字框：一个 100×20 的字框装得进
/// 104×50 的盒子，四角却在椭圆外面。报错要说清它要多大。
#[test]
fn a_size_that_puts_the_corners_outside_is_refused() {
    let fig = ok("draw rect([0, 0]) | text(\"An ellipse\");");
    let Some(Item::Rect { min, max, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("图里应该有一个盒子");
    };
    let (w, h) = (max.x - min.x, max.y - min.y);
    // 高出两像素的盒子装得下，同一个尺寸的椭圆装不下。
    let src = format!(
        "draw ellipse([0, 0]) | size([{w}, {h}]) | text(\"An ellipse\");",
        w = w + 2.0,
        h = h + 2.0
    );
    let message = err(&src);
    assert!(message.contains("ellipse"), "{message}");
    assert!(message.contains("four corners"), "{message}");
}

/// 方位落在椭圆自己身上：`east` 是 `center + rx`，`north` 是 `center + ry`。
#[test]
fn anchors_sit_on_the_rim_not_on_the_box() {
    let fig = ok(
        "draw ellipse([10, 20]) | size([40, 20]) | name('e');\ndraw point(anchor('e','east'),'a');\ndraw point(anchor('e','north'),'b');",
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

/// 角度方位按射线与 `α² + β² = 1` 的交点算，不是外接盒的角，也不是角上的方位词：
/// `e.45` 两条射线一条是纸上的 45°，一条朝盒角，压扁的椭圆上分开。
#[test]
fn an_angle_anchor_is_on_the_curve() {
    let fig = ok(
        "draw ellipse([0, 0]) | size([40, 20]) | name('e');\ndraw point(anchor('e',45),'p');",
    );
    let Some(Place::Point(p)) = fig.names.get("p") else {
        panic!("p 应该是一个点");
    };
    let x = p.x / 20.0;
    let y = p.y / 10.0;
    assert!((x * x + y * y - 1.0).abs() < 1e-4, "不在椭圆上：{p:?}");
    assert!(p.x > 0.0 && p.y > 0.0, "45° 在第一象限：{p:?}");
    // 两个分量都是 `rx·ry / √(rx² + ry²)`，不是 `0.7071 ×` 半轴。
    let want = 20.0 * 10.0 / (20.0f32 * 20.0 + 10.0 * 10.0).sqrt();
    assert!(
        (p.x - want).abs() < 1e-4 && (p.y - want).abs() < 1e-4,
        "{p:?}"
    );
    let f = std::f32::consts::FRAC_1_SQRT_2;
    assert!(
        (p.x - 20.0 * f).abs() > 1e-3,
        "`e.45` 不该等于 `e.north_east`"
    );
}

/// 对角方位也是曲线上的一点：朝外接盒的角那条射线离曲线的位置，PGF 把它写成
/// `0.707107 · (半轴, 半轴)`。盒子上的 `north_east` 才是角。
#[test]
fn a_diagonal_anchor_is_on_the_curve() {
    let fig = ok(
        "draw ellipse([0, 0]) | size([40, 20]) | name('e');\ndraw point(anchor('e','north_east'),'p');",
    );
    let Some(Place::Point(p)) = fig.names.get("p") else {
        panic!("p 应该是一个点");
    };
    let f = std::f32::consts::FRAC_1_SQRT_2;
    assert!((p.x - 20.0 * f).abs() < 1e-4, "{p:?}");
    assert!((p.y - 10.0 * f).abs() < 1e-4, "{p:?}");
    let (u, v) = (p.x / 20.0, p.y / 10.0);
    assert!((u * u + v * v - 1.0).abs() < 1e-4, "不在椭圆上：{p:?}");
}

/// `anchor=north_east` places the actual point returned by
/// `anchor("e","north_east")` on the supplied coordinate.
#[test]
fn a_hang_word_puts_the_curve_on_the_point() {
    let fig = ok(
        "draw ellipse([100, 100]) | size([40, 20]) | anchor('north_east') | name('e');",
    );
    let s = shape(&fig, "e");
    let f = std::f32::consts::FRAC_1_SQRT_2;
    assert!(
        (s.center.x - (100.0 - 20.0 * f)).abs() < 1e-4,
        "{:?}",
        s.center
    );
    assert!(
        (s.center.y - (100.0 - 10.0 * f)).abs() < 1e-4,
        "{:?}",
        s.center
    );
}

/// 一条线把椭圆名当端点，停在边界上，不是穿过中心。
#[test]
fn a_line_stops_on_the_rim() {
    let fig = ok(
        "draw ellipse([0, 0]) | size([40, 20]) | name('e');\ndraw line('e',[100, 0]);",
    );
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
    let fig = ok(
        "draw ellipse([0, 0]) | size([80, 40]) | name('e');\ndraw line('e',[100, 100]) | stroke('accent');",
    );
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
    let fig = ok(
        "draw point([0, 0],'a');\ndraw point([100, 40],'b');\ndraw ellipse(['a','b']) | fit();",
    );
    let (center, rx, ry) = ellipse_of(&fig);
    assert_eq!(center, P::new(50.0, 20.0));
    assert_eq!((rx, ry), (50.0, 20.0));
}

/// 转过的组里 `<ellipse>` 用不了（SVG 的椭圆没有 rotation），于是变成一条
/// 四段曲线的闭合路径；点仍在同一个椭圆上。
#[test]
fn a_turned_ellipse_is_a_path() {
    let fig = ok(
        "draw group() | at([0, 0]) | rotate(30) { draw ellipse([0, 0]) | size([80, 40]) | fill('warm'); }",
    );
    assert!(
        !fig.items.iter().any(|i| matches!(i, Item::Ellipse { .. })),
        "转过的椭圆不能写成 <ellipse>"
    );
    let Some(Item::Path { subpaths, .. }) = fig.items.last() else {
        panic!("应该是一条闭合路径");
    };
    let sub = &subpaths[0];
    let (start, segs, closed) = (sub.start, &sub.segs, sub.closed);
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
    let fig = ok("draw ellipse([0, 0]) | size([40, 20]) | name('e');");
    assert_eq!(shape(&fig, "e").kind, ShapeKind::Ellipse);
    let message = err(
        "draw ellipse([0, 0]) | size([40, 20]) | name('e');\ndraw meet('e','e') | name('m');",
    );
    assert!(message.contains("ellipse"), "{message}");
    assert!(message.contains("single radius"), "{message}");
}

#[test]
fn a_forward_chain_counts_named_ellipses() {
    let fig = ok("draw ellipse('e2') | size([10, 10]) | name('e1');
 draw ellipse('e3') | size([10, 10]) | name('e2');
 draw ellipse('e4') | size([10, 10]) | name('e3');
 draw ellipse('e5') | size([10, 10]) | name('e4');
 draw ellipse('p') | size([10, 10]) | name('e5');
 draw point([100, 80],'p');
 draw line('e1',[160, 80]);");
    assert_eq!(shape(&fig, "e1").center, P::new(100.0, 80.0));
    let Some(Item::Line { pts, .. }) = fig.items.last() else {
        panic!("末尾应有一条从 e1 出发的线");
    };
    assert_eq!(pts[0], P::new(105.0, 80.0));
}

/// 椭圆没有两个角：那是盒子的说法。
#[test]
fn an_ellipse_has_no_two_corners() {
    let message = err("draw ellipse([[0, 0],[80, 40]]);");
    assert!(
        message.contains("An ellipse has no two-corner form"),
        "{message}"
    );
}

/// 没有尺寸也没有字，就没有椭圆可画。
#[test]
fn an_ellipse_needs_a_size() {
    let message = err("draw ellipse([0, 0]);");
    assert!(message.contains("size="), "{message}");
    assert!(message.contains("fit"), "{message}");
}

/// 字放不进写死的尺寸，说的是哪一个装不下。
#[test]
fn words_that_do_not_fit_are_named() {
    let message =
        err("draw ellipse([0, 0]) | size([20, 10]) | text(\"一个很长的标签\");");
    assert!(message.contains("The text does not fit"), "{message}");
}

/// 椭圆没有角可切。
#[test]
fn a_corner_is_a_rects_word() {
    let message = err("draw ellipse([0, 0]) | size([40, 20]) | corner(4);");
    assert!(message.contains("An ellipse has no corners"), "{message}");
}

/// 默认墨照旧：不写颜色就描一条正文色，不铺面。
#[test]
fn a_bare_ellipse_is_stroked() {
    let fig = ok("draw ellipse([0, 0]) | size([40, 20]);");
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
    let out = svg::to_svg(&ok("draw ellipse([10, 20]) | size([40, 20]);"));
    assert!(
        out.contains("<ellipse cx=\"10\" cy=\"-20\" rx=\"20\" ry=\"10\""),
        "{out}"
    );
}

#[test]
fn negative_size_floors_are_rejected_for_ellipses() {
    for key in ["min", "minw", "minh"] {
        let setter = if key == "min" { "minimum" } else { key };
        let message = err(&format!(
            "draw ellipse([0,0]) | text(\"x\") | {setter}(-1);"
        ));
        assert!(
            message.contains(&format!("`{key}=` cannot be negative")),
            "{message}"
        );
    }
}
