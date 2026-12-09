//! `corner=`: how far each edge is cut back at a vertex.
//!
//! The number is TikZ's *inset*, not a radius (`docs/DESIGN.md`): each of
//! the two edges is shortened by `d` and the two cut points are joined by one
//! cubic whose handles point at the vertex, `κ = 0.5522847` of the way — a
//! quarter circle on a right angle, and the same curve TikZ draws there. On any
//! other angle it is a fair approximation, and `corner=8` still means "eight
//! pixels of this corner are gone", which a radius would not.
//!
//! The keepers of this file are the ends: `d` is not scaled by `group scale=`,
//! a corner that does not fit is a diagnostic rather than a silent sharp vertex,
//! and `corner=0` leaves the figure exactly as it was.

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

/// The one path in the figure.
fn path(fig: &helixlang::Figure) -> (P, Vec<Seg>, bool) {
    let Some(Item::Path {
        start,
        segs,
        closed,
        ..
    }) = fig.items.iter().find(|i| matches!(i, Item::Path { .. }))
    else {
        panic!("图里应该有一条 Item::Path");
    };
    (*start, segs.clone(), *closed)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.02
}

fn same(p: P, x: f32, y: f32) -> bool {
    close(p.x, x) && close(p.y, y)
}

/// The right angle `docs/DESIGN.md` writes out: `P0 = (90,0)`, `P3 = (100,10)`,
/// `C1 = (95.52, 0)`, `C2 = (100, 4.48)`.
#[test]
fn a_right_angle_comes_out_as_a_quarter_circle() {
    let fig = ok("line (0,0) (100,0) (100,60) corner=10 stroke=text;");
    let (start, segs, closed) = path(&fig);
    assert!(same(start, 0.0, 0.0), "开放折线的头不切：{start:?}");
    assert!(!closed);
    assert_eq!(segs.len(), 3, "一条直线、一个角、一条直线");
    let Seg::Line(to) = segs[0] else {
        panic!("第一段还是直线：{:?}", segs[0]);
    };
    assert!(same(to, 90.0, 0.0), "P0 = (90, 0)：{to:?}");
    let Seg::Curve { c1, c2, to } = segs[1] else {
        panic!("角是一段贝塞尔：{:?}", segs[1]);
    };
    assert!(same(c1, 95.52, 0.0), "C1 = (95.52, 0)：{c1:?}");
    assert!(same(c2, 100.0, 4.48), "C2 = (100, 4.48)：{c2:?}");
    assert!(same(to, 100.0, 10.0), "P3 = (100, 10)：{to:?}");
    let Seg::Line(to) = segs[2] else {
        panic!("出了角还是直线：{:?}", segs[2]);
    };
    assert!(same(to, 100.0, 60.0), "终点没动：{to:?}");
}

/// `corner` is ink, not geometry: it is **not** multiplied by `scale`
/// (`pgfmanual-en-tikz-paths.tex:393`). A doubled figure has doubled
/// coordinates and the same ten-pixel cut.
#[test]
fn the_inset_does_not_follow_scale() {
    let fig = ok("group scale=2 { line (0,0) (100,0) (100,60) corner=10 stroke=text; }");
    let (_, segs, _) = path(&fig);
    let Seg::Line(to) = segs[0] else {
        panic!("第一段是直线：{:?}", segs[0]);
    };
    assert!(same(to, 190.0, 0.0), "坐标翻倍，切口没翻：{to:?}");
    let Seg::Curve { to, .. } = segs[1] else {
        panic!("角是一段贝塞尔：{:?}", segs[1]);
    };
    assert!(same(to, 200.0, 10.0), "角也只有 10：{to:?}");
}

/// On a 60° corner the cut is still 10 along each edge; the curve is *not* an
/// arc of radius 10 (it would be 5.77 wide there), and this is the decision
/// `docs/DESIGN.md` records: `corner` always means "this much of the corner is gone".
#[test]
fn a_shallow_corner_is_still_cut_by_the_same_amount() {
    // (0,0) → (100,0) → (100 + 60·cos60°, 60·sin60°) = (130, 51.96)
    let fig = ok("line (0,0) (100,0) (130,51.96) corner=10 stroke=text;");
    let (_, segs, _) = path(&fig);
    let Seg::Line(to) = segs[0] else {
        panic!("第一段是直线：{:?}", segs[0]);
    };
    assert!(same(to, 90.0, 0.0), "来路上退 10：{to:?}");
    let Seg::Curve { to, .. } = segs[1] else {
        panic!("角是一段贝塞尔：{:?}", segs[1]);
    };
    // 去路上也退 10，沿 (0.5, 0.866) 走。
    assert!(same(to, 105.0, 8.66), "去路上进 10：{to:?}");
}

#[test]
fn a_closed_line_rounds_every_corner_and_starts_on_a_cut_point() {
    let fig = ok("line (0,0) (100,0) (100,60) (0,60) close corner=10 stroke=text;");
    let (start, segs, closed) = path(&fig);
    assert!(closed);
    assert_eq!(segs.len(), 8, "四边四角");
    // The `M` lands on the cut point of the first corner, not on the vertex.
    assert!(same(start, 10.0, 0.0), "起点在切点上：{start:?}");
    let Some(Seg::Curve { to, .. }) = segs.last() else {
        panic!("最后一段应该收在角上：{:?}", segs.last());
    };
    assert!(same(*to, 10.0, 0.0), "最后一个角回到起点：{to:?}");
}

/// The ends of an open path are not corners: only one of their two segments is
/// cut, so a 30 inset fits on two 40- and 50-pixel segments.
#[test]
fn the_two_ends_are_cut_once_each() {
    let fig = ok("line (0,0) (40,0) (40,50) corner=30 stroke=text;");
    let (start, segs, _) = path(&fig);
    assert!(same(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 3);
}

/// A corner that does not fit is said, with the segment and the two numbers:
/// TikZ only warns that short segments "may cause inadvertent effects"
/// (`pgfmanual-en-tikz-paths.tex:421`).
#[test]
fn a_corner_too_big_for_its_segment_is_reported() {
    let message = err("line (0,0) (60,0) (60,20) (100,20) corner=15 stroke=text;");
    assert!(
        message.contains("(60, 0)"),
        "要指出这一段的两个顶点：{message}"
    );
    assert!(message.contains("(60, 20)"), "{message}");
    assert!(message.contains("长 20"), "{message}");
    assert!(message.contains("30"), "两端各切 15，一共 30：{message}");
}

#[test]
fn a_negative_corner_is_refused() {
    let message = err("line (0,0) (100,0) (100,60) corner=-4 stroke=text;");
    assert!(message.contains("负数"), "{message}");
}

/// Zero is the sharp corner, and it is what an unwritten key means — the simple
/// `Item::Line` stays for it, so a figure that never asks for a corner is
/// untouched.
#[test]
fn corner_zero_is_the_plain_polyline() {
    for src in [
        "line (0,0) (100,0) (100,60) corner=0 stroke=text;",
        "line (0,0) (100,0) (100,60) stroke=text;",
    ] {
        let fig = ok(src);
        assert!(
            matches!(fig.items.first(), Some(Item::Line { .. })),
            "`corner=0` 还是折线：{src}"
        );
    }
}

/// An axis-aligned rectangle keeps its own item — the four corners of a box are
/// all right angles, so the inset *is* the radius and `<rect rx>` says it in one
/// attribute. A turned one has no such attribute and becomes a path.
#[test]
fn a_box_keeps_rect_until_it_is_turned() {
    let fig = ok("rect (0,0) (100,60) corner=8 stroke=text;");
    let Some(Item::Rect { radius, .. }) = fig.items.first() else {
        panic!("轴对齐的 rect 还是 Item::Rect");
    };
    assert!(close(*radius, 8.0), "{radius}");

    let fig = ok("group rotate=15 { rect (0,0) (100,60) corner=8 stroke=text; }");
    let (_, segs, closed) = path(&fig);
    assert!(closed);
    assert_eq!(segs.len(), 8, "四边四角");
}

/// A label on the path finds its place on the path that is drawn: `(name, t)` is
/// arc length, and a rounded stroke is *shorter* than the sharp polyline it came
/// from — 90 + 15.7 + 50 = 155.7 here, against 160. Half way is `x = 77.85`, not
/// the 80 a sharp line would give, which is how this test knows the table saw
/// the corner.
#[test]
fn a_named_rounded_path_can_still_be_walked() {
    let fig = ok(
        "line (0,0) (100,0) (100,60) corner=10 stroke=text name=elbow;\n\
                  text (elbow, 0.5) \"mid\" color=text;",
    );
    let Some(Item::Text { pos, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Text { .. }))
    else {
        panic!("图里应该有一句字");
    };
    assert!(close(pos.x, 77.85), "x 按圆角后的弧长走：{}", pos.x);
    assert!(close(pos.y, 0.0), "y 还在第一条边上：{}", pos.y);
}
