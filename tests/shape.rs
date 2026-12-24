//! 菱形与等腰三角形：`rect` 的盒子里内接的多边形（`docs/DESIGN.md`）。
//!
//! TikZ sizes diamonds and isosceles triangles using text and an angle
//! (`pgflibraryshapes.geometric.code.tex:234` and `:1992`). In a specified
//! box, `shape("diamond")` connects side midpoints and `shape("triangle")`
//! connects the top midpoint with the lower corners. Test the vertices, border
//! anchors and the sizing rules for text.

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

/// The last closed polygon the figure drew.
fn polygon(fig: &helixlang::Figure) -> Vec<P> {
    let Some(Item::Line { pts, closed, .. }) = fig
        .items
        .iter()
        .rev()
        .find(|i| matches!(i, Item::Line { closed: true, .. }))
    else {
        panic!("图里应该有一条闭合的折线：{:?}", fig.items);
    };
    assert!(closed);
    assert!(
        !fig.items.iter().any(|i| matches!(i, Item::Rect { .. })),
        "多边形不该再画一个盒子"
    );
    pts.clone()
}

fn near(a: P, b: P) -> bool {
    (a.x - b.x).abs() < 1e-3 && (a.y - b.y).abs() < 1e-3
}

/// `size([160,90])` puts the four vertices at the side midpoints.
#[test]
fn diamond_through_the_four_side_middles() {
    let fig =
        ok("draw rect([100, 50]) | shape('diamond') | size([160, 90]) | name('d');");
    let pts = polygon(&fig);
    let want = [
        P::new(100.0, 95.0),
        P::new(180.0, 50.0),
        P::new(100.0, 5.0),
        P::new(20.0, 50.0),
    ];
    assert_eq!(pts.len(), 4);
    for (got, want) in pts.iter().zip(want) {
        assert!(near(*got, want), "{got:?} 对 {want:?}");
    }
    assert_eq!(shape(&fig, "d").kind, ShapeKind::Diamond);
}

/// For `size([200,100])` the apex is 50 above the center and the base 50 below.
#[test]
fn triangle_apex_on_the_top_side() {
    let fig = ok("draw rect([0, 0]) | shape('triangle') | size([200, 100]);");
    let pts = polygon(&fig);
    assert_eq!(pts.len(), 3);
    assert!(near(pts[0], P::new(0.0, 50.0)), "{:?}", pts[0]);
    assert!(near(pts[1], P::new(100.0, -50.0)), "{:?}", pts[1]);
    assert!(near(pts[2], P::new(-100.0, -50.0)), "{:?}", pts[2]);
}

/// 方位词落在边上，不是盒角：菱形的 `north_east` 是东北那条边的中点（PGF 的
/// `north east` 锚点就在那儿，`pgflibraryshapes.geometric.code.tex:298-302`）。
#[test]
fn a_diamonds_corner_word_is_a_side_middle() {
    let fig = ok("draw rect([0, 0]) | shape('diamond') | size([200, 100]) | name('d');");
    let d = shape(&fig, "d");
    assert!(near(d.anchor("north").unwrap(), P::new(0.0, 50.0)));
    assert!(near(d.anchor("east").unwrap(), P::new(100.0, 0.0)));
    assert!(near(d.anchor("north_east").unwrap(), P::new(50.0, 25.0)));
    assert!(near(d.anchor("south_west").unwrap(), P::new(-50.0, -25.0)));
}

/// 三角形的 `east` 是横射线与斜边的交点，盒子的右沿在斜边外面，所以那两个点不在一处。
#[test]
fn a_triangles_east_is_on_the_slant() {
    let fig =
        ok("draw rect([0, 0]) | shape('triangle') | size([200, 100]) | name('t');");
    let t = shape(&fig, "t");
    assert!(near(t.anchor("east").unwrap(), P::new(50.0, 0.0)));
    assert!(near(t.anchor("west").unwrap(), P::new(-50.0, 0.0)));
    assert!(near(t.anchor("south").unwrap(), P::new(0.0, -50.0)));
    // 东北那个方位是 (1,1) 那条射线：底边与斜边各过 (1,-1)、(0,1)，交在三分之一处。
    let ne = t.anchor("north_east").unwrap();
    assert!(near(ne, P::new(100.0 / 3.0, 50.0 / 3.0)), "{ne:?}");
}

/// Both `anchor("d",45)` and `anchor("d",30)` hit the north-east edge.
#[test]
fn an_angle_leaves_through_the_polygon() {
    let fig = ok("draw rect([0, 0]) | shape('diamond') | size([200, 100]) | name('d');");
    let d = shape(&fig, "d");
    let p = d.border_at(30.0);
    // 边 `x/100 + y/50 = 1` 与射线 `t·(cos30, sin30)`。
    let (sin, cos) = 30.0_f32.to_radians().sin_cos();
    let k = 1.0 / (cos / 100.0 + sin / 50.0);
    assert!(near(p, P::new(k * cos, k * sin)), "{p:?}");
}

/// Clipping and explicit anchors agree on the polygon boundary.
#[test]
fn a_line_stops_on_the_polygon() {
    let fig = ok(
        "draw line([0, 300],anchor('t','north')) | width(2);\ndraw rect([0, 0]) | shape('triangle') | size([200, 100]) | name('t');",
    );
    let Some(Item::Line { pts, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("图里应该有一条线");
    };
    assert!(near(pts[1], P::new(0.0, 50.0)), "{:?}", pts[1]);
}

/// 字撑开菱形：两条半对角线都取 `(宽 + 高) / 2`，也就是字框四个角落在四条边上
/// 的那个正方形（`pgflibraryshapes.geometric.code.tex:250-253`，aspect 1）。
#[test]
fn words_grow_a_diamond_to_a_square() {
    let fig = ok(
        "draw rect([40, 40]) | text(\"An ellipse\");\ndraw rect([40, 40]) | shape('diamond') | text(\"An ellipse\") | name('d');",
    );
    let Some(Item::Rect { min, max, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("图里应该有一个盒子");
    };
    let (w, h) = (max.x - min.x, max.y - min.y);
    let d = shape(&fig, "d");
    let (ux, vy) = (d.u.0, d.v.1);
    assert!((ux - (w + h) / 2.0).abs() < 1e-3, "{ux} 对 {w}+{h}");
    assert!((vy - (w + h) / 2.0).abs() < 1e-3, "{vy} 对 {w}+{h}");
}

/// 字撑开三角形：顶角 60°，半高 `(宽/2)/tan30 + 高/2`，半底是它乘 `tan30` 的两倍。
#[test]
fn words_grow_a_triangle_to_sixty_degrees() {
    let fig = ok(
        "draw rect([0, 0]) | text(\"An ellipse\");\ndraw rect([0, 0]) | shape('triangle') | text(\"An ellipse\") | name('t');",
    );
    let Some(Item::Rect { min, max, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("图里应该有一个盒子");
    };
    let (w, h) = (max.x - min.x, max.y - min.y);
    let t = shape(&fig, "t");
    let v = t.v.1;
    let u = t.u.0;
    let tan = 30.0_f32.to_radians().tan();
    assert!((v - (w / 2.0 / tan + h / 2.0)).abs() < 1e-3, "{v}");
    assert!((u - 2.0 * v * tan).abs() < 1e-3, "{u}");
    // 顶角就是这个 `2·atan(u/2v)`。
    let apex = 2.0 * (u / (2.0 * v)).atan().to_degrees();
    assert!((apex - 60.0).abs() < 1e-3, "{apex}");
}

/// A fixed `size` that cannot fit the text reports the required dimensions.
#[test]
fn words_must_fit_a_written_size() {
    let msg = err(
        "draw rect([0, 0]) | shape('diamond') | size([40, 40]) | text(\"a very long line of words\");",
    );
    assert!(msg.contains("The text does not fit"), "{msg}");
    assert!(msg.contains("four corners"), "{msg}");
}

/// `anchor("west")` puts the horizontal ray's intersection with the sloping
/// border at the specified position.
#[test]
fn a_hang_word_is_a_border_point() {
    let fig = ok(
        "draw rect([100, 100]) | shape('triangle') | size([200, 100]) | anchor('west') | name('t');",
    );
    let t = shape(&fig, "t");
    assert!(near(t.anchor("west").unwrap(), P::new(100.0, 100.0)));
    assert!((t.center.x - 150.0).abs() < 1e-3, "{:?}", t.center);
}

/// `outersep` moves the anchors while leaving the drawn polygon in place.
#[test]
fn outersep_moves_the_anchors_not_the_ink() {
    let fig = ok(
        "draw rect([0, 0]) | shape('diamond') | size([200, 100]) | outersep(10) | name('d');",
    );
    let d = shape(&fig, "d");
    assert!(near(d.anchor("north").unwrap(), P::new(0.0, 60.0)));
    assert!(near(d.anchor("east").unwrap(), P::new(110.0, 0.0)));
    let pts = polygon(&fig);
    assert!(near(pts[0], P::new(0.0, 50.0)), "{:?}", pts[0]);
}

/// 形状自己转：多边形跟着转，方位词也转。
#[test]
fn rotate_turns_the_polygon() {
    let fig = ok(
        "draw rect([0, 0]) | shape('diamond') | size([200, 100]) | rotate(90) | name('d');",
    );
    let pts = polygon(&fig);
    assert!(near(pts[0], P::new(-50.0, 0.0)), "{:?}", pts[0]);
    let d = shape(&fig, "d");
    assert!(near(d.anchor("north").unwrap(), P::new(-50.0, 0.0)));
}

/// 组转过之后，多边形的顶点跟着转，方位词一起走。
#[test]
fn a_turned_group_turns_the_polygon() {
    let fig = ok(
        "draw group() | rotate(20) { draw rect([100, 100]) | shape('diamond') | size([200, 100]) | stroke('text') | name('d'); }",
    );
    let d = shape(&fig, "d");
    let (sin, cos) = 20.0_f32.to_radians().sin_cos();
    let want = P::new(d.center.x - 50.0 * sin, d.center.y + 50.0 * cos);
    assert!(
        near(d.anchor("north").unwrap(), want),
        "{:?}",
        d.anchor("north")
    );
}

/// A diamond cannot use `corner`, which rounds the four right angles of a box.
#[test]
fn corner_is_refused_on_a_polygon() {
    let msg =
        err("draw rect([0, 0]) | shape('diamond') | size([100, 100]) | corner(8);");
    assert!(msg.contains("corner"), "{msg}");
    assert!(msg.contains("a diamond has 4 corners"), "{msg}");
}

/// 别的词报错，并列出收的那五个。
#[test]
fn an_unknown_shape_word_is_refused() {
    let msg = err("draw rect([0, 0]) | shape('hexagon') | size([100, 100]);");
    assert!(msg.contains("hexagon"), "{msg}");
    assert!(msg.contains("diamond"), "{msg}");
}

/// 飞镖朝东：尖在东沿中点，两条尾在西边两个角，凹口从西沿往里 `半高·cot 67.5°`
/// ——PGF 的 `dart tail angle` 是 135°（`pgflibraryshapes.geometric.code.tex:3016`）。
#[test]
fn a_dart_points_east_with_a_notch_between_its_tails() {
    let fig = ok("draw rect([0, 0]) | shape('dart') | size([200, 100]);");
    let pts = polygon(&fig);
    assert_eq!(pts.len(), 4);
    assert!(near(pts[0], P::new(100.0, 0.0)), "{:?}", pts[0]);
    assert!(near(pts[1], P::new(-100.0, -50.0)), "{:?}", pts[1]);
    // 凹口：`-100 + 50·cot 67.5°`。
    let notch = -100.0 + 50.0 / 67.5_f32.to_radians().tan();
    assert!(
        near(pts[2], P::new(notch, 0.0)),
        "{:?} 应落在 {notch}",
        pts[2]
    );
    assert!(near(pts[3], P::new(-100.0, 50.0)), "{:?}", pts[3]);
}

/// 凹口是一个**长度**，不是宽高的比例：盒子越高，它进去得越深。
#[test]
fn a_taller_dart_has_a_deeper_notch() {
    let fig = ok("draw rect([0, 0]) | shape('dart') | size([200, 200]);");
    let pts = polygon(&fig);
    let notch = -100.0 + 100.0 / 67.5_f32.to_radians().tan();
    assert!(
        near(pts[2], P::new(notch, 0.0)),
        "{:?} 应落在 {notch}",
        pts[2]
    );
}

/// 方位词按射线：`north` 是竖射线与尖到左尾那条边的交点，正好在半高处；`west`
/// 走的是两条尾之间的开口，落在凹口那个尖上——它是边框，只是朝里。
#[test]
fn a_darts_compass_word_is_on_an_edge() {
    let fig = ok("draw rect([0, 0]) | shape('dart') | size([200, 100]) | name('d');");
    let d = shape(&fig, "d");
    assert!(near(d.anchor("north").unwrap(), P::new(0.0, 25.0)));
    assert!(near(d.anchor("east").unwrap(), P::new(100.0, 0.0)));
    let notch = -100.0 + 50.0 / 67.5_f32.to_radians().tan();
    assert!(near(d.anchor("west").unwrap(), P::new(notch, 0.0)));
}

/// 字撑开飞镖：尖角仍是 45°，所以半长是半高的 `cot 22.5° / 2` 倍；字的东边两个角
/// 落在通往尖的那两条边上。
#[test]
fn words_grow_a_dart_to_a_forty_five_degree_point() {
    let fig = ok(
        "draw rect([0, 0]) | text(\"An ellipse\");\ndraw rect([0, 0]) | shape('dart') | text(\"An ellipse\") | name('d');",
    );
    let Some(Item::Rect { min, max, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("图里应该有一个盒子");
    };
    let (w, h) = (max.x - min.x, max.y - min.y);
    let d = shape(&fig, "d");
    let (a, b) = (d.u.0, d.v.1);
    let k = 22.5_f32.to_radians().tan().recip() / 2.0;
    let want_b = ((w / 2.0 + h) / k).max(h / 2.0);
    assert!((b - want_b).abs() < 1e-3, "{b} 对 {want_b}");
    assert!((a - k * want_b).abs() < 1e-3, "{a}");
    // 尖角：`2·atan(半高 / 半长 / 2)` 的两倍。
    let tip = 2.0 * (b / (2.0 * a)).atan().to_degrees();
    assert!((tip - 45.0).abs() < 1e-3, "{tip}");
}

/// `borderrotate` turns the point northeast and leaves the text in place.
#[test]
fn a_turned_border_leaves_the_words_alone() {
    let fig = ok(
        "draw rect([0, 0]) | shape('dart') | size([200, 100]) | borderrotate(45) | text(\"a\") | name('d');",
    );
    let pts = polygon(&fig);
    let c = shape(&fig, "d").center;
    let (sin, cos) = 45.0_f32.to_radians().sin_cos();
    let want = P::new(c.x + 100.0 * cos, c.y + 100.0 * sin);
    assert!(near(pts[0], want), "{:?} 应落在 {want:?}", pts[0]);
    let Some(Item::Text { pos, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Text { .. }))
    else {
        panic!("图里应该有一行字");
    };
    // 字的基线压在中心下面一点，横着排：转过的是边框，不是字。
    assert!((pos.x - c.x).abs() < 1e-3, "{pos:?}");
}

/// `borderrotate` and `rotate` compose. Two 45° turns point the tip north.
#[test]
fn a_turned_border_and_a_turned_shape_add_up() {
    let fig = ok(
        "draw rect([0, 0]) | shape('dart') | size([200, 100]) | rotate(45) | borderrotate(45) | name('d');",
    );
    let pts = polygon(&fig);
    let c = shape(&fig, "d").center;
    let want = P::new(c.x, c.y + 100.0);
    assert!(near(pts[0], want), "{:?} 应落在 {want:?}", pts[0]);
}

/// Boxes and ellipses take `rotate` for the whole shape. A circle rejects it.
#[test]
fn border_rotate_is_refused_off_the_polygons() {
    for src in [
        "draw rect([0, 0]) | size([80, 40]) | borderrotate(30);",
        "draw rect([0, 0]) | shape('box') | size([80, 40]) | borderrotate(30);",
    ] {
        let msg = err(src);
        assert!(msg.contains("borderrotate"), "{msg}");
        assert!(msg.contains("`rotate`"), "{msg}");
    }
    assert!(
        err("draw ellipse([0, 0]) | size([40, 20]) | borderrotate(30);")
            .contains("border")
    );
    assert!(err("draw circle([0, 0],10) | borderrotate(30);").contains("border"));
}

/// The `corner` error identifies the dart.
#[test]
fn corner_is_refused_on_a_dart() {
    let msg = err("draw rect([0, 0]) | shape('dart') | size([100, 100]) | corner(8);");
    assert!(msg.contains("corner"), "{msg}");
    assert!(msg.contains("a dart has 4 corners"), "{msg}");
}

/// `shape("box")` draws the default rectangle.
#[test]
fn shape_box_is_the_default() {
    let plain = svg::to_svg(&ok("draw rect([0, 0]) | size([80, 40]);"));
    let said = svg::to_svg(&ok("draw rect([0, 0]) | shape('box') | size([80, 40]);"));
    assert_eq!(plain, said);
}

/// 裁切用的是多边形，不是盒子：菱形裁出来的四角是空的。
#[test]
fn a_clip_region_is_the_polygon() {
    let fig = ok(
        "draw rect([0, 0]) | shape('diamond') | size([200, 100]) | name('d');\ndraw group() | clip('d') { draw line([-100, -50],[100, 50]) | width(4); }",
    );
    let Some(Item::Clip { region, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Clip { .. }))
    else {
        panic!("图里应该有一个裁切");
    };
    let Item::Line { pts, closed, .. } = &**region else {
        panic!("区域该是四条边的线：{region:?}");
    };
    assert!(closed, "区域是一个面，要收口");
    assert_eq!(pts.len(), 4);
    assert!(near(pts[0], P::new(0.0, 50.0)), "{:?}", pts[0]);
}

/// A north label sits beyond the vertex of the polygon.
#[test]
fn a_label_hangs_on_the_polygon() {
    let fig = ok(
        "draw rect([0, 0]) | shape('triangle') | size([200, 100]) | text(\"t\") | label(['north',\"top\"]);",
    );
    let Some(Item::Text { pos, .. }) = fig
        .items
        .iter()
        .find(|i| matches!(i, Item::Text { text, .. } if text == "top"))
    else {
        panic!("图里应该有一个标注：{:?}", fig.items);
    };
    // 顶点在 y=50，标注再往外，所以基线一定高于顶点。
    assert!(pos.y > 50.0, "标注的基线在 {pos:?}");
}

/// `size([200,100])` sets the trapezium's top width and height.
/// The sides at 60 degrees widen the base
/// (`pgflibraryshapes.geometric.code.tex:1000-1017`).
#[test]
fn a_trapezium_widens_its_base() {
    let fig = ok("draw rect([0, 0]) | shape('trapezium') | size([200, 100]);");
    let pts = polygon(&fig);
    assert_eq!(pts.len(), 4);
    let ext = 2.0 * 50.0 / 60.0_f32.to_radians().tan();
    assert!(near(pts[0], P::new(-100.0, 50.0)), "{:?}", pts[0]);
    assert!(near(pts[1], P::new(100.0, 50.0)), "{:?}", pts[1]);
    assert!(near(pts[2], P::new(100.0 + ext, -50.0)), "{:?}", pts[2]);
    assert!(near(pts[3], P::new(-100.0 - ext, -50.0)), "{:?}", pts[3]);
}

/// 下边伸出去的那个长度按**高度**算：同样的上边，盒子越高，底越宽。
#[test]
fn a_taller_trapezium_has_a_wider_base() {
    let fig = ok("draw rect([0, 0]) | shape('trapezium') | size([200, 200]);");
    let pts = polygon(&fig);
    let ext = 2.0 * 100.0 / 60.0_f32.to_radians().tan();
    assert!(near(pts[2], P::new(100.0 + ext, -100.0)), "{:?}", pts[2]);
}

/// 八个边角词：四个角是顶点，四条边是边的中点（PGF 的 `bottom left corner` 那一族，
/// `pgflibraryshapes.geometric.code.tex:1390-1420`）。
#[test]
fn a_trapeziums_eight_words_name_its_corners_and_sides() {
    let fig =
        ok("draw rect([0, 0]) | shape('trapezium') | size([200, 100]) | name('t');");
    let t = shape(&fig, "t");
    let ext = 2.0 * 50.0 / 60.0_f32.to_radians().tan();
    let (l, r) = (-100.0 - ext, 100.0 + ext);
    assert!(near(
        t.anchor("top_left_corner").unwrap(),
        P::new(-100.0, 50.0)
    ));
    assert!(near(
        t.anchor("top_right_corner").unwrap(),
        P::new(100.0, 50.0)
    ));
    assert!(near(
        t.anchor("bottom_right_corner").unwrap(),
        P::new(r, -50.0)
    ));
    assert!(near(
        t.anchor("bottom_left_corner").unwrap(),
        P::new(l, -50.0)
    ));
    assert!(near(t.anchor("top_side").unwrap(), P::new(0.0, 50.0)));
    assert!(near(t.anchor("bottom_side").unwrap(), P::new(0.0, -50.0)));
    assert!(near(
        t.anchor("left_side").unwrap(),
        P::new((l - 100.0) / 2.0, 0.0)
    ));
    assert!(near(
        t.anchor("right_side").unwrap(),
        P::new((r + 100.0) / 2.0, 0.0)
    ));
}

/// 基线的东端落在斜边上，不是盒子的东沿：PGF 的 `base east` 从基点朝东打一条射线
/// （`pgflibraryshapes.geometric.code.tex:1337-1361`）。手册 231 页那两个蓝点就是它。
#[test]
fn a_trapeziums_base_east_is_on_the_slant() {
    let fig = ok(
        "draw rect([0, 0]) | shape('trapezium') | size([200, 100]) | text(\"A\") | name('t');",
    );
    let t = shape(&fig, "t");
    let east = t.anchor("base_east").unwrap();
    assert!(east.x > 100.0, "盒子的东沿在 100，斜边上的点在 {east:?}");
    assert!((east.y - t.v.1 * t.base).abs() < 1e-3, "{east:?}");
    // 右斜边从 `(1, 1)` 到 `(1 + ext, -1)`：横坐标是 `1 + ext·(1 - h)/2`。
    let ext = 2.0 * 50.0 / 60.0_f32.to_radians().tan();
    let want = 100.0 + ext * (1.0 - t.base) / 2.0;
    assert!((east.x - want).abs() < 1e-3, "{east:?} 应落在 {want}");
}

/// 字撑开梯形：盒子就是字框，上边与字同宽、高度同高，下边自己伸出去——所以这里
/// **不**按 `poly_grow` 放大，与另三条边框不同。
#[test]
fn words_grow_a_trapezium_by_nothing() {
    let fig = ok(
        "draw rect([0, 0]) | text(\"An ellipse\");\ndraw rect([0, 0]) | shape('trapezium') | text(\"An ellipse\") | name('t');",
    );
    let Some(Item::Rect { min, max, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("图里应该有一个盒子");
    };
    let (w, h) = (max.x - min.x, max.y - min.y);
    let t = shape(&fig, "t");
    assert!((t.u.0 - w / 2.0).abs() < 1e-3, "{} 对 {}", t.u.0, w / 2.0);
    assert!((t.v.1 - h / 2.0).abs() < 1e-3, "{} 对 {}", t.v.1, h / 2.0);
}

/// A narrow `size` reports the width needed for the text at the top.
#[test]
fn words_must_fit_a_written_trapezium() {
    let msg = err(
        "draw rect([0, 0]) | shape('trapezium') | size([40, 20]) | text(\"a very long line of words\");",
    );
    assert!(msg.contains("The text does not fit"), "{msg}");
    assert!(msg.contains("trapezium"), "{msg}");
}

/// `borderrotate` turns the upper corners through 30° while the words stay put.
#[test]
fn a_turned_trapezium_border_leaves_the_words_alone() {
    let fig = ok(
        "draw rect([0, 0]) | shape('trapezium') | size([200, 100]) | borderrotate(30) | text(\"a\") | name('t');",
    );
    let pts = polygon(&fig);
    let (sin, cos) = 30.0_f32.to_radians().sin_cos();
    let corner = P::new(-100.0, 50.0);
    let want = P::new(
        corner.x * cos - corner.y * sin,
        corner.x * sin + corner.y * cos,
    );
    assert!(near(pts[0], want), "{:?} 应落在 {want:?}", pts[0]);
    let t = shape(&fig, "t");
    assert!(near(t.anchor("top_left_corner").unwrap(), want));
    let Some(Item::Text { pos, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Text { .. }))
    else {
        panic!("图里应该有一行字");
    };
    assert!(pos.x.abs() < 1e-3, "{pos:?}");
}

/// 盒子不是包围盒：`fit` 围住一个梯形，框要够到伸出去的两个下角。
#[test]
fn a_fit_around_a_trapezium_reaches_its_base() {
    let fig = ok(
        "draw rect([0, 0]) | shape('trapezium') | size([200, 100]) | name('t');\ndraw rect('t') | fit() | pad(0) | name('f');",
    );
    let f = shape(&fig, "f");
    let ext = 2.0 * 50.0 / 60.0_f32.to_radians().tan();
    assert!((f.u.0 - (100.0 + ext)).abs() < 1e-3, "{}", f.u.0);
    assert!((f.v.1 - 50.0).abs() < 1e-3, "{}", f.v.1);
}
