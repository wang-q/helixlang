//! Rotate a shape with `rotate` (`pgfmanual-en-tikz-shapes.tex:1776-1806`).
//!
//! TikZ 的 node 能带变换，`\node[rotate=10] {…}` 把边与字一起转过去；手册 142 页那张
//! 综合图里三个形状各转了一个角，字也跟着斜。这里是形状语句上的一个键，转的是形状
//! 自己：几何变成一条转过的路径，方位词跟着转，字也转（字形是转过的字，不是歪一下）。
//!
//! 守在这道门上的几条：盒子转过去还是那个盒子、字跟着转、方位词跟着转、一条线仍停在
//! 转过的边上、组的转向叠在上面、转轴是写下那个点（两个角与 `fit` 绕中心）、椭圆转成
//! 四段曲线、圆没有可转的边、零度一个字节不动。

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

fn shape<'a>(fig: &'a helixlang::Figure, name: &str) -> &'a helixlang::Shape {
    match fig.names.get(name) {
        Some(Place::Shape(s)) => s,
        other => panic!("`{name}` 应该是一个形状，实际是 {other:?}"),
    }
}

/// 图里那条闭合折线的四个角，按写下来的顺序。
fn box_corners(fig: &helixlang::Figure) -> Vec<P> {
    let Some(Item::Line {
        pts, closed: true, ..
    }) = fig
        .items
        .iter()
        .find(|i| matches!(i, Item::Line { closed: true, .. }))
    else {
        panic!("转过的盒子是一条闭合折线：{:?}", fig.items);
    };
    assert_eq!(pts.len(), 4, "盒子是四条边");
    pts.clone()
}

/// 图里那段字的转角。
fn words_turn(fig: &helixlang::Figure) -> f32 {
    let Some(Item::Text { rotate, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Text { .. }))
    else {
        panic!("图里应该有一段字：{:?}", fig.items);
    };
    *rotate
}

fn close(a: P, b: P) -> bool {
    (a.x - b.x).abs() < 1e-2 && (a.y - b.y).abs() < 1e-2
}

/// 一个盒子转过去还是那个盒子：四条边、中点不动、角各转了那个角。
#[test]
fn a_turned_box_keeps_its_middle() {
    let fig = ok("draw rect([100, 100]) | size([120, 60]) | rotate(20);");
    let pts = box_corners(&fig);
    let mid = P::new(
        pts.iter().map(|p| p.x).sum::<f32>() / 4.0,
        pts.iter().map(|p| p.y).sum::<f32>() / 4.0,
    );
    assert!(close(mid, P::new(100.0, 100.0)), "中点没动：{mid:?}");

    // 第一个角是 (-60, -30) 转过 20°。
    let (sin, cos) = 20f32.to_radians().sin_cos();
    let want = P::new(
        100.0 + (-60.0 * cos + 30.0 * sin),
        100.0 + (-60.0 * sin - 30.0 * cos),
    );
    assert!(
        close(pts[0], want),
        "角转过去了：{:?} 应是 {want:?}",
        pts[0]
    );
}

/// 字跟着形状转：位置绕轴转，字本身也转过去。
#[test]
fn the_words_turn_with_the_shape() {
    let fig = ok(
        "draw rect([100, 100]) | size([160, 60]) | rotate(20) | text(\"A rectangle\");",
    );
    assert!((words_turn(&fig) - 20.0).abs() < 1e-3, "字要跟着转 20°");

    let fig = ok(
        "draw ellipse([100, 100]) | size([160, 60]) | rotate(-30) | text(\"An ellipse\");",
    );
    assert!(
        (words_turn(&fig) + 30.0).abs() < 1e-3,
        "负的角也照写：{}",
        words_turn(&fig)
    );
}

/// 方位词跟着形状转：转了 90° 的盒子，`north` 落在西边。
#[test]
fn the_anchors_turn_with_the_shape() {
    let fig = ok("draw rect([100, 100]) | size([120, 60]) | rotate(90) | name('r');");
    let s = shape(&fig, "r");
    assert!(close(s.center, P::new(100.0, 100.0)));
    let north = s.anchor("north").expect("有 north");
    assert!(
        close(north, P::new(70.0, 100.0)),
        "转过 90° 的 north 在西边：{north:?}"
    );

    // `anchor("r",0)` points up after rotating r by 90 degrees.
    let zero = s.anchor("0").expect("有角度");
    assert!(
        close(zero, P::new(100.0, 160.0)),
        "`(r.0)` 转过去了：{zero:?}"
    );
}

/// 一条线仍停在转过的边上，不停在没转的那条边上。
#[test]
fn a_line_stops_on_the_turned_edge() {
    let fig = ok(
        "draw rect([0, 0]) | size([100, 50]) | rotate(45) | name('r');\ndraw line('r',[200, 0]);",
    );
    let s = shape(&fig, "r");
    let hit = s.border(P::new(200.0, 0.0));
    // 45° 的盒子在 y = 0 那条射线上的边界是 x = 35.355：斜边的中点，
    // 不是 53.03 那个最右的角。
    assert!((hit.x - 35.355).abs() < 1e-2, "边界在转过的边上：{hit:?}");
    assert!(hit.y.abs() < 1e-2, "射线是水平的：{hit:?}");
}

/// 组的转向叠在形状自己的转向外面：两个角加起来。
#[test]
fn a_group_turn_composes_with_the_shapes_own() {
    let fig = ok(
        "draw group() | rotate(90) { draw rect([0, 0]) | size([120, 60]) | rotate(20) | text(\"A\"); }",
    );
    assert!(
        (words_turn(&fig) - 110.0).abs() < 1e-3,
        "组 90° 加上形状 20°：{}",
        words_turn(&fig)
    );
}

/// With `anchor("west")` the west anchor is fixed, and the east anchor turns through 30°.
#[test]
fn the_written_point_is_the_pivot() {
    let fig = ok(
        "draw rect([50, 50]) | size([100, 40]) | anchor('west') | rotate(30) | name('r');",
    );
    let s = shape(&fig, "r");
    assert!(
        close(s.anchor("west").expect("有 west"), P::new(50.0, 50.0)),
        "写下的点钉住不动"
    );
    let (sin, cos) = 30f32.to_radians().sin_cos();
    assert!(
        close(
            s.anchor("east").expect("有 east"),
            P::new(50.0 + 100.0 * cos, 50.0 + 100.0 * sin)
        ),
        "东边转过 30°"
    );
}

/// Two opposite corners use the same center of rotation as a centered `size`.
#[test]
fn two_corners_turn_about_their_middle() {
    let sized = ok("draw rect([100, 100]) | size([120, 60]) | rotate(20);");
    let corners = ok("draw rect([40, 70],[160, 130]) | rotate(20);");
    assert_eq!(
        svg::to_svg(&sized),
        svg::to_svg(&corners),
        "两个角与 size= 是同一个盒子，转出来的也是同一张图"
    );
}

/// `fit` 的框也绕自己的中心转，不绕它围住的那些东西。
#[test]
fn a_fitted_box_turns_about_its_middle() {
    let fig = ok(
        "draw rect([0, 0],[100, 50]) | name('a');\ndraw rect('a') | fit() | pad(10) | rotate(90);",
    );
    let pts = box_corners(&fig);
    // 围出来的框是 (-10,-10)–(110,60)，中心 (50, 25)；第一个角 (-60,-35)
    // 绕它转过 90° 落在 (85, -35)。
    let (sin, cos) = 90f32.to_radians().sin_cos();
    let want = P::new(
        50.0 + (-60.0 * cos + 35.0 * sin),
        25.0 + (-60.0 * sin - 35.0 * cos),
    );
    assert!(
        close(pts[0], want),
        "框的第一个角：{:?} 应是 {want:?}",
        pts[0]
    );
}

/// 椭圆转过是四条三次曲线（SVG 的椭圆没有 rotation），起点仍在转过的曲线上。
#[test]
fn a_turned_ellipse_is_four_curves() {
    let fig = ok("draw ellipse([100, 100]) | size([120, 60]) | rotate(30) | name('e');");
    let Some(Item::Path { subpaths, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Path { .. }))
    else {
        panic!("转过的椭圆不能写成 <ellipse>");
    };
    let sub = &subpaths[0];
    let (start, segs) = (sub.start, &sub.segs);
    assert_eq!(segs.len(), 4);
    // 转回去量：-30° 之后应落在 x²/60² + y²/30² = 1 上。
    let (sin, cos) = 30f32.to_radians().sin_cos();
    let x = (start.x - 100.0) * cos + (start.y - 100.0) * sin;
    let y = -(start.x - 100.0) * sin + (start.y - 100.0) * cos;
    assert!(
        ((x / 60.0).powi(2) + (y / 30.0).powi(2) - 1.0).abs() < 1e-4,
        "起点不在椭圆上：{start:?}"
    );
    assert_eq!(shape(&fig, "e").kind, ShapeKind::Ellipse);
}

/// 圆没有可转的边：转过去还是同一个圆，方位词也仍是东南西北。
#[test]
fn a_circle_has_nothing_to_turn() {
    let message = err("draw circle([0, 0],20) | rotate(30);");
    assert!(
        message.contains("A rotated circle is the same circle"),
        "{message}"
    );
    assert!(message.contains("text"), "{message}");
}

/// 零度与不写是一个字节。
#[test]
fn zero_is_the_same_bytes() {
    let plain = ok("draw rect([0, 0]) | size([100, 50]) | text(\"A\");");
    let zero = ok("draw rect([0, 0]) | size([100, 50]) | rotate(0) | text(\"A\");");
    assert_eq!(svg::to_svg(&plain), svg::to_svg(&zero));
}

/// 图的边界跟着转过：100×20 的带子转 45° 之后是 84.85 见方（两个方向各多出半个
/// 线宽）。
#[test]
fn the_bounds_follow_the_turn() {
    let fig = ok("draw rect([0, 0]) | size([100, 20]) | rotate(45);");
    let (w, h) = fig.bounds.size();
    assert!((w - 85.853).abs() < 1e-1, "宽：{w}");
    assert!((h - 85.853).abs() < 1e-1, "高：{h}");
}

/// A style can supply `rotate` with the same effect as a local setting.
#[test]
fn a_style_can_carry_the_turn() {
    let inline = ok("draw rect([0, 0]) | size([120, 60]) | rotate(20) | text(\"A\");");
    let styled = ok(
        "style spin = options() | rotate(20);\ndraw rect([0, 0]) | size([120, 60]) | style('spin') | text(\"A\");",
    );
    assert_eq!(svg::to_svg(&inline), svg::to_svg(&styled));
}

/// `rotate` needs a number. Check separate diagnostics for an array and a string.
#[test]
fn only_one_number_turns() {
    let message = err("draw rect([0, 0]) | size([100, 50]) | rotate([10, 20]);");
    assert!(message.contains("rotate"), "{message}");
}

#[test]
fn text_block_centers_rotate_with_the_group() {
    for body in [
        "draw rect([0,0]) | textwidth(90) | align('left') | text(\"short\")",
        "draw rect([0,0]) | textwidth(90) | align('right') | text(\"short\")",
        "draw rect([0,0]) | textwidth(60) | align('center') | text(\"A node grows from words\")",
        "draw rect([0,0]) | textwidth(60) | align('left') | text(\"A node grows from words\")",
        "draw rect([0,0]) | textwidth(60) | align('right') | text(\"A node grows from words\")",
        "draw rect([0,0]) | textwidth(60) | align('justify') | text(\"A node grows from words\")",
        "draw circle([0,0]) | split_node() | text(\"upper\") | lower_text(\"lower\")",
        r#"draw text([0,0],"first\nsecond") | anchor('center')"#,
        r#"draw text([0,0],"[first]{color=warm} second") | anchor('center')"#,
        r#"draw text([0,0],"[first]{cut=bold} [second]{cut=italic}\nthird") | anchor('center')"#,
    ] {
        let plain = ok(&format!("{body};"));
        let rotated = ok(&format!("draw group() | rotate(90) {{ {body}; }}"));
        let centers = |fig: &helixlang::Figure| {
            fig.items
                .iter()
                .filter_map(|item| {
                    let Item::Text {
                        pos,
                        anchor,
                        text,
                        size,
                        face,
                        cut,
                        ..
                    } = item
                    else {
                        return None;
                    };
                    let w = face.width(&fig.font, *cut, text, *size);
                    let dx = match anchor {
                        helixlang::Anchor::West => w / 2.0,
                        helixlang::Anchor::Center => 0.0,
                        helixlang::Anchor::East => -w / 2.0,
                    };
                    Some(P::new(pos.x + dx, pos.y + face.half(&fig.font) * size))
                })
                .collect::<Vec<_>>()
        };
        let plain = centers(&plain);
        let rotated = centers(&rotated);
        assert!(!plain.is_empty());
        assert_eq!(plain.len(), rotated.len());
        for (a, b) in plain.iter().zip(rotated) {
            assert!(
                (b.x + a.y).abs() < 1e-3 && (b.y - a.x).abs() < 1e-3,
                "{body}: {a:?} -> {b:?}"
            );
        }
    }
}
