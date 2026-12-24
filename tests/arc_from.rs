//! With no explicit center, `arc()` starts at the preceding endpoint.
//!
//! TikZ uses the current point for the start angle (`pgfcorepathconstruct.code.tex:276`).
//! HelixLang places `from` there and subtracts the radius vector to find the center.
//! The figure on manual page 147 connects three 30° arcs with 1 cm segments.
//!
//! An arc starting at the preceding endpoint retains its own tangent
//! and supports `on_path`. Also check explicit centers, nested paths,
//! rotations and the error for a missing previous endpoint.

use std::f32::consts::FRAC_1_SQRT_2;

use helixlang::{Item, P, Seg, compile};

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

fn arc_at(fig: &helixlang::Figure, i: usize) -> (P, f32, f32, f32) {
    let Item::Arc {
        center,
        r,
        from,
        to,
        ..
    } = &fig.items[i]
    else {
        panic!("第 {i} 个该是弧：{:?}", fig.items.get(i));
    };
    (*center, *r, *from, *to)
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 5e-2 && (a.y - y).abs() < 5e-2
}

fn near(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() < tol
}

/// 起角那一头落在上一笔画到的地方：圆心是「起点退回一个半径」。
#[test]
fn an_arc_starts_where_the_stroke_before_it_stopped() {
    let fig = ok("draw line([0, 0],[100, 0]);\ndraw arc() | r(50) | from(0) | to(90);");
    let (c, r, from, to) = arc_at(&fig, 1);
    assert_eq!((r, from, to), (50.0, 0.0, 90.0));
    assert!(close(c, 50.0, 0.0), "圆心在 {c:?}");
    // The stroke that starts the arc leaves its own end behind: the arc's start
    // is that point, at 0° on the circle it just made.
    assert!(close(
        P::new(c.x + r, c.y),
        fig_end(&fig, 0).x,
        fig_end(&fig, 0).y
    ));
}

/// The far end of a stroke, for the check above.
fn fig_end(fig: &helixlang::Figure, i: usize) -> P {
    let Item::Line { pts, .. } = &fig.items[i] else {
        panic!("第 {i} 个该是折线");
    };
    *pts.last().unwrap()
}

/// 两条同圆的弧接上：第二条的起点在第一条的终点，倒推出来的圆心与第一条相同。
///
/// 这是「圆心由起点倒推」最省事的一条证据：两条同半径、从接缝处接着转的弧，本来
/// 就该落在同一个圆上，不必写两遍圆心。
#[test]
fn two_arcs_on_one_circle_share_the_centre_they_derive() {
    let fig = ok(
        "draw arc([0, 0]) | r(60) | from(0) | to(30);\ndraw arc() | r(60) | from(30) | to(60);",
    );
    let (first, _, _, _) = arc_at(&fig, 0);
    let (second, r, from, to) = arc_at(&fig, 1);
    assert!(close(first, 0.0, 0.0), "第一条的圆心在 {first:?}");
    assert!(close(second, 0.0, 0.0), "第二条的圆心在 {second:?}");
    assert_eq!((r, from, to), (60.0, 30.0, 60.0));
}

/// 手册第 147 页那条三瓣的图：三条 30° 的弧，每两条之间接一条 1cm 的直线。
///
/// 手册写 `arc [start angle=0] -- ([turn]0:1cm) arc [start angle=30] …`，三个圆心
/// 一个也没有写；这里把第一条的圆心写出来（图里前面没有一笔可接），后两条由上一笔
/// 的末端倒推。第 147 页 PDF 的六段矢量按 1cm = 60 折过来对过，六个数逐点相同。
#[test]
fn the_three_petal_figure_on_page_147_is_six_pieces() {
    let fig = ok(" draw arc([-60, 0]) | r(60) | from(0) | to(30);
draw line(turn(polar(0,60)));
draw arc() | r(60) | from(30) | to(60);
draw line(turn(polar(0,60)));
draw arc() | r(60) | from(60) | to(90);
draw line(turn(polar(30,60)));");
    assert_eq!(fig.items.len(), 6, "六段");

    // Each arc's start is the point before it, and its centre is that point one
    // radius back along the start angle.
    let (c1, _, _, _) = arc_at(&fig, 0);
    assert!(close(c1, -60.0, 0.0), "第一条弧的圆心在 {c1:?}");
    let (c2, _, _, _) = arc_at(&fig, 2);
    assert!(close(c2, -90.0, 51.96), "第二条弧的圆心在 {c2:?}");
    let (c3, _, _, _) = arc_at(&fig, 4);
    assert!(close(c3, -141.96, 81.96), "第三条弧的圆心在 {c3:?}");

    // The written ends, in the order the figure walks them.
    let ends = [
        (-8.04, 30.0),
        (-38.04, 81.96),
        (-60.0, 103.92),
        (-111.96, 133.92),
        (-141.96, 141.96),
        (-193.92, 111.96),
    ];
    for (i, (x, y)) in ends.into_iter().enumerate() {
        let walked = walk_end(&fig.items, i);
        assert!(
            close(walked, x, y),
            "第 {i} 段停在 {walked:?}，该是 ({x}, {y})"
        );
    }
}

/// Where one item ends, walked through the geometry rather than read off its
/// fields, so an arc's far end comes from `to` and not from `from`.
fn walk_end(items: &[Item], i: usize) -> P {
    let path = helixlang::geom::resolve(&items[i]).expect("有几何");
    helixlang::geom::at(&path, 1.0).expect("有末端").p
}

/// `turn` 接在弧后面：读到的是弧在末端那一点的切向，所以直线与半径垂直。
#[test]
fn a_line_after_the_arc_can_turn_from_its_tangent() {
    let fig = ok(
        "draw arc([0, 0]) | r(60) | from(0) | to(90);\ndraw line(turn(polar(0,60)));",
    );
    let Item::Line { pts, .. } = &fig.items[1] else {
        panic!("第二条该是折线");
    };
    // The arc ends at (0, 60) heading left, so a straight step from there goes
    // west along the top of the circle.
    assert!(close(pts[0], 0.0, 60.0), "起点在 {:?}", pts[0]);
    assert!(close(pts[1], -60.0, 60.0), "末端在 {:?}", pts[1]);
}

/// `on_path` also measures an arc that continues a previous path.
#[test]
fn a_derived_arc_can_still_be_walked_by_name() {
    let fig = ok(" draw line([0, 0],[100, 0]);
draw arc() | r(50) | from(0) | to(90) | name('a');
draw point(on_path('a',0.5),'mid') | dot();");
    let Item::Point { pos, .. } = &fig.items[2] else {
        panic!("第三条该是点");
    };
    // Half way along a quarter circle is 45°: the centre is (50, 0).
    assert!(
        close(*pos, 50.0 + 50.0 * FRAC_1_SQRT_2, 50.0 * FRAC_1_SQRT_2),
        "{pos:?}"
    );
}

/// An explicit center fixes the frame for both `from` and `to`.
#[test]
fn a_written_centre_is_read_as_before() {
    let fig = ok("draw arc([20, 30]) | r(10) | from(0) | to(90);");
    let (c, r, from, to) = arc_at(&fig, 0);
    assert!(close(c, 20.0, 30.0), "圆心在 {c:?}");
    assert_eq!((r, from, to), (10.0, 0.0, 90.0));
}

/// 转过的组里，倒推的圆心跟着那一层的角走：起点是世界坐标，起角是本句的角。
#[test]
fn a_derived_centre_turns_with_the_group() {
    let fig = ok(" draw line([0, 0],[60, 0]);
draw group() | rotate(90) {
  draw arc() | r(60) | from(0) | to(30);
}");
    let (c, _, _, _) = arc_at(&fig, 1);
    // The start is (60, 0); the start angle is 90° in the paper's frame, so the
    // centre is one radius below it.
    assert!(close(c, 60.0, -60.0), "圆心在 {c:?}");
    let end = walk_end(&fig.items, 1);
    assert!(close(end, 30.0, -8.04), "末端在 {end:?}");
}

/// `paths` 里的一句接上一句：弧从那一条折线停下的地方起笔。
#[test]
fn an_arc_inside_paths_starts_at_the_shape_before_it() {
    let fig = ok(
        "draw paths() { draw line([0, 0],[60, 0]); draw arc() | r(40) | from(0) | to(90); }",
    );
    let Item::Path { subpaths, .. } = &fig.items[0] else {
        panic!("一句路径：{:?}", fig.items[0]);
    };
    assert_eq!(subpaths.len(), 2, "两段子路径");
    let start = subpaths[1].start;
    assert!(close(start, 60.0, 0.0), "第二段从 {start:?} 起笔");
    // The arc has become the cubics PGF would hand the renderer, and the first
    // of them begins on the circle at 0°.
    assert!(matches!(subpaths[1].segs[0], Seg::Curve { .. }));
}

/// 前面没有一笔：说出来，并写清两条出路。
#[test]
fn an_arc_without_a_centre_needs_a_stroke_before_it() {
    let message = err("draw arc() | r(60) | from(0) | to(30);");
    assert!(
        message.contains("without `center` starts at the end of the previous stroke"),
        "{message}"
    );
    assert!(
        message.contains("no previous stroke is available"),
        "{message}"
    );
}

/// 只填不描的形状也不留下末端：圆之后接不上。
#[test]
fn a_circle_leaves_no_end_to_start_the_arc_from() {
    let message = err("draw circle([0, 0],20);\ndraw arc() | r(10) | from(0) | to(90);");
    assert!(
        message.contains("without `center` starts at the end of the previous stroke"),
        "{message}"
    );
}

/// An arc needs `r`, `from` and `to`. The center is optional.
#[test]
fn the_three_numbers_are_still_required() {
    let message = err("draw line([0, 0],[60, 0]);\ndraw arc() | r(10) | from(0);");
    assert!(message.contains("`arc` requires numeric `to`"), "{message}");
}

/// 零长的弧照旧：`from == to` 是一条没有长度的弧（`tests/dsl.rs` 管着尖那一半），
/// 起笔的地方不变。
#[test]
fn a_zero_span_arc_is_still_one_point() {
    let fig = ok("draw line([0, 0],[60, 0]);\ndraw arc() | r(10) | from(30) | to(30);");
    let (c, _, from, to) = arc_at(&fig, 1);
    assert_eq!(from, to);
    assert!(near(c.x, 60.0 - 10.0 * 0.8660254, 5e-2), "圆心在 {c:?}");
    assert!(near(c.y, -10.0 * 0.5, 5e-2), "圆心在 {c:?}");
}

/// A radius must be positive even though SVG treats zero as a line and ignores the sign.
#[test]
fn a_radius_has_to_be_positive() {
    let message =
        err("draw line([0, 0],[60, 0]);\ndraw arc() | r(0) | from(0) | to(30);");
    assert!(message.contains("must be positive"), "{message}");
    let message =
        err("draw line([0, 0],[60, 0]);\ndraw arc() | r(-10) | from(0) | to(30);");
    assert!(message.contains("must be positive"), "{message}");
}
