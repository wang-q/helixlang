//! 菱形与等腰三角形：`rect` 的盒子里内接的多边形（`docs/DESIGN.md`）。
//!
//! TikZ 的 `diamond` 与 `isosceles triangle` 是 `shapes.geometric` 的节点形状，尺寸由字与
//! 一个角度算出来（`pgflibraryshapes.geometric.code.tex:234`、`:1992`）。这里没有节点，盒子
//! 是作者写下的，所以同两条边框是一个词：`shape=diamond` 是四条边的中点连起来，
//! `shape=triangle` 是上边的中点与两个下角。守的是三件事：画出来的多边形就是那个盒子里的，
//! 方位词落在边上（不是盒角），字撑开时盒子按多边形自己的规矩长。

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

/// 菱形是盒子的四条边各取中点：`size=(160, 90)` 给一个宽 160、高 90 的菱形。
#[test]
fn diamond_through_the_four_side_middles() {
    let fig = ok("rect (100, 50) shape=diamond size=(160, 90) name=d;");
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

/// 三角形：上边的中点当顶，下边的两个角当底。`size=(200, 100)` 的顶点在
/// `(cx, cy+50)`，底边从 `(cx-100, cy-50)` 到 `(cx+100, cy-50)`。
#[test]
fn triangle_apex_on_the_top_side() {
    let fig = ok("rect (0, 0) shape=triangle size=(200, 100);");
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
    let fig = ok("rect (0, 0) shape=diamond size=(200, 100) name=d;");
    let d = shape(&fig, "d");
    assert!(near(d.anchor("north").unwrap(), P::new(0.0, 50.0)));
    assert!(near(d.anchor("east").unwrap(), P::new(100.0, 0.0)));
    assert!(near(d.anchor("north_east").unwrap(), P::new(50.0, 25.0)));
    assert!(near(d.anchor("south_west").unwrap(), P::new(-50.0, -25.0)));
}

/// 三角形的 `east` 是横射线与斜边的交点，盒子的右沿在斜边外面，所以那两个点不在一处。
#[test]
fn a_triangles_east_is_on_the_slant() {
    let fig = ok("rect (0, 0) shape=triangle size=(200, 100) name=t;");
    let t = shape(&fig, "t");
    assert!(near(t.anchor("east").unwrap(), P::new(50.0, 0.0)));
    assert!(near(t.anchor("west").unwrap(), P::new(-50.0, 0.0)));
    assert!(near(t.anchor("south").unwrap(), P::new(0.0, -50.0)));
    // 东北那个方位是 (1,1) 那条射线：底边与斜边各过 (1,-1)、(0,1)，交在三分之一处。
    let ne = t.anchor("north_east").unwrap();
    assert!(near(ne, P::new(100.0 / 3.0, 50.0 / 3.0)), "{ne:?}");
}

/// 任意角度也是射线与多边形求交：菱形 `(d.45)` 是东北边的中点，`(d.30)` 落在同一条边上。
#[test]
fn an_angle_leaves_through_the_polygon() {
    let fig = ok("rect (0, 0) shape=diamond size=(200, 100) name=d;");
    let d = shape(&fig, "d");
    let p = d.border_at(30.0);
    // 边 `x/100 + y/50 = 1` 与射线 `t·(cos30, sin30)`。
    let (sin, cos) = 30.0_f32.to_radians().sin_cos();
    let k = 1.0 / (cos / 100.0 + sin / 50.0);
    assert!(near(p, P::new(k * cos, k * sin)), "{p:?}");
}

/// 一条走到形状上的线，端头裁在多边形的边上，与 `(名字.方位)` 是同一个点。
#[test]
fn a_line_stops_on_the_polygon() {
    let fig = ok(
        "line (0, 300) (t.north) width=2;\nrect (0, 0) shape=triangle size=(200, 100) name=t;",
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
        "rect (40, 40) text=\"An ellipse\";\nrect (40, 40) shape=diamond text=\"An ellipse\" name=d;",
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
        "rect (0, 0) text=\"An ellipse\";\nrect (0, 0) shape=triangle text=\"An ellipse\" name=t;",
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

/// 写下的 `size=` 放不下字就报错，并给出它要的那个框。
#[test]
fn words_must_fit_a_written_size() {
    let msg = err(
        "rect (0, 0) shape=diamond size=(40, 40) text=\"a very long line of words\";",
    );
    assert!(msg.contains("字放不进"), "{msg}");
    assert!(msg.contains("菱形"), "{msg}");
}

/// `anchor=` 也按边算：`anchor=west` 把横射线落在斜边上的那个点放在坐标上，
/// 不是把盒子的西沿放上去。
#[test]
fn a_hang_word_is_a_border_point() {
    let fig = ok("rect (100, 100) shape=triangle size=(200, 100) anchor=west name=t;");
    let t = shape(&fig, "t");
    assert!(near(t.anchor("west").unwrap(), P::new(100.0, 100.0)));
    assert!((t.center.x - 150.0).abs() < 1e-3, "{:?}", t.center);
}

/// `outersep=` 只推锚点，画出来的多边形不动。
#[test]
fn outersep_moves_the_anchors_not_the_ink() {
    let fig = ok("rect (0, 0) shape=diamond size=(200, 100) outersep=10 name=d;");
    let d = shape(&fig, "d");
    assert!(near(d.anchor("north").unwrap(), P::new(0.0, 60.0)));
    assert!(near(d.anchor("east").unwrap(), P::new(110.0, 0.0)));
    let pts = polygon(&fig);
    assert!(near(pts[0], P::new(0.0, 50.0)), "{:?}", pts[0]);
}

/// 形状自己转：多边形跟着转，方位词也转。
#[test]
fn rotate_turns_the_polygon() {
    let fig = ok("rect (0, 0) shape=diamond size=(200, 100) rotate=90 name=d;");
    let pts = polygon(&fig);
    assert!(near(pts[0], P::new(-50.0, 0.0)), "{:?}", pts[0]);
    let d = shape(&fig, "d");
    assert!(near(d.anchor("north").unwrap(), P::new(-50.0, 0.0)));
}

/// 组转过之后，多边形的顶点跟着转，方位词一起走。
#[test]
fn a_turned_group_turns_the_polygon() {
    let fig = ok(
        "group rotate=20 { rect (100, 100) shape=diamond size=(200, 100) stroke=text name=d; }",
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

/// `corner=` 是给四个直角的：菱形没有。
#[test]
fn corner_is_refused_on_a_polygon() {
    let msg = err("rect (0, 0) shape=diamond size=(100, 100) corner=8;");
    assert!(msg.contains("corner"), "{msg}");
    assert!(msg.contains("菱形"), "{msg}");
}

/// 别的词报错，并列出收的那三个。
#[test]
fn an_unknown_shape_word_is_refused() {
    let msg = err("rect (0, 0) shape=trapezium size=(100, 100);");
    assert!(msg.contains("trapezium"), "{msg}");
    assert!(msg.contains("diamond"), "{msg}");
}

/// `shape=box` 写出来是同一个盒子。
#[test]
fn shape_box_is_the_default() {
    let plain = svg::to_svg(&ok("rect (0, 0) size=(80, 40);"));
    let said = svg::to_svg(&ok("rect (0, 0) shape=box size=(80, 40);"));
    assert_eq!(plain, said);
}

/// 裁切用的是多边形，不是盒子：菱形裁出来的四角是空的。
#[test]
fn a_clip_region_is_the_polygon() {
    let fig = ok(
        "rect (0, 0) shape=diamond size=(200, 100) name=d;\ngroup clip=d { line (-100, -50) (100, 50) width=4; }",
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

/// 标注挂在多边形的边上：`label=north` 落在顶点外面，不是盒顶外面。
#[test]
fn a_label_hangs_on_the_polygon() {
    let fig =
        ok("rect (0, 0) shape=triangle size=(200, 100) text=\"t\" label=north:\"top\";");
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
