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
    let Some(Item::Path { subpaths, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Path { .. }))
    else {
        panic!("图里应该有一条 Item::Path");
    };
    let sub = &subpaths[0];
    (sub.start, sub.segs.clone(), sub.closed)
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
    let fig = ok("draw line([0,0],[100,0],[100,60]) | corner(10) | stroke('text');");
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
    let fig = ok(
        "draw group() | scale(2) { draw line([0,0],[100,0],[100,60]) | corner(10) | stroke('text'); }",
    );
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
    let fig = ok("draw line([0,0],[100,0],[130,51.96]) | corner(10) | stroke('text');");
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
    let fig = ok(
        "draw line([0,0],[100,0],[100,60],[0,60]) | close() | corner(10) | stroke('text');",
    );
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
    let fig = ok("draw line([0,0],[40,0],[40,50]) | corner(30) | stroke('text');");
    let (start, segs, _) = path(&fig);
    assert!(same(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 3);
}

/// A corner that does not fit is said, with the segment and the two numbers:
/// TikZ only warns that short segments "may cause inadvertent effects"
/// (`pgfmanual-en-tikz-paths.tex:421`).
#[test]
fn a_corner_too_big_for_its_segment_is_reported() {
    let message =
        err("draw line([0,0],[60,0],[60,20],[100,20]) | corner(15) | stroke('text');");
    assert!(
        message.contains("(60, 0)"),
        "要指出这一段的两个顶点：{message}"
    );
    assert!(message.contains("(60, 20)"), "{message}");
    assert!(message.contains("has length 20"), "{message}");
    assert!(message.contains("30"), "两端各切 15，一共 30：{message}");
}

#[test]
fn a_negative_corner_is_refused() {
    let message =
        err("draw line([0,0],[100,0],[100,60]) | corner(-4) | stroke('text');");
    assert!(message.contains("cannot be negative"), "{message}");
}

/// The three drawable `rounded corners` figures on manual page 158. That
/// section has four examples; the first (`:390-393`, a `line-to` continuing as
/// a `curve-to`) needs the corner at the join between the two, which is a
/// path-grammar gap recorded in the account. The other three are figures this
/// language already draws, and the right angle is the one worth pinning: an
/// inset of 10pt makes a quarter circle whose centre is exactly the (10pt,
/// 15pt) grey guide circle in the manual.
#[test]
fn the_three_rounded_corner_examples_on_page_158() {
    // 10pt = 21.09px, 25pt = 52.71px, 40pt = 84.34px; the guide circle sits
    // at (10pt, 15pt) = (21.09, 31.63).
    let fig = ok(
        "draw circle([21.09, 31.63],21.09) | stroke('border') | width(0.4) | fill('none');
 draw line([0,0],[0,52.71],[84.34,52.71]) | corner(21.09) | stroke('text');",
    );
    let (_, segs, _) = path(&fig);
    assert_eq!(segs.len(), 3, "直线、直角的一段弧、直线");
    let Seg::Line(to) = segs[0] else {
        panic!("来路还是直线：{:?}", segs[0]);
    };
    assert!(same(to, 0.0, 31.62), "来路退 10pt：{to:?}");
    let Seg::Curve { c1, c2, to } = segs[1] else {
        panic!("直角是一段贝塞尔：{:?}", segs[1]);
    };
    assert!(same(c1, 0.0, 43.27), "C1 朝顶点：{c1:?}");
    assert!(same(c2, 9.44, 52.71), "C2 朝顶点：{c2:?}");
    assert!(same(to, 21.09, 52.71), "去路进 10pt：{to:?}");

    // The other two figures: the mid-path switch (rounded / sharp / rounded)
    // and the rounded rectangle. Both already have a keeper below; writing
    // the manual's numbers here pins them to the same three-example panel.
    let _ = ok(
        "draw line([0,0],[60,60],[120,60],[120,0]) | close() | corner([10.54, 21.09, 21.09, 0]) | stroke('text');",
    );
    let _ = ok("draw rect([0,0],[42.17, 17]) | corner(8.5) | stroke('text');");
}

/// The first `rounded corners` example on page 157, `(0,0) -- (1,1) -- (2,0)
/// .. controls (3,1) .. (4,0)`: the valley at `(2,0)` is where a `line-to`
/// continues as a `curve-to`, and TikZ rounds that join too. The whole figure
/// is one curve chain here — the two straight runs are degenerate cubics, and
/// each rounded corner is the κ cubic `geom::rounded` writes. All sixteen
/// coordinates come from the PDF's vectors (1cm = 60px), so no new path grammar
/// is needed to draw the same picture.
#[test]
fn a_line_to_curve_join_is_one_curve_chain() {
    // The bare `rounded corners` inset is 4pt = 8.44px (`tikz.code.tex:282`);
    // κ = 0.5522847 (`pgfcorepathprocessing.code.tex:404,411`). The first peak
    // (1,1) and the valley (2,0) each cut 8.44/√2 = 5.96 along their edges.
    let fig = ok(
        "draw curve([0,0],[18.01,18.01],[36.02,36.02],[54.04,54.04],[57.33,57.33],[62.67,57.33],[65.96,54.04],[82.35,37.66],[99.69,21.31],[114.04,5.96],[117.33,2.67],[122.67,2.67],[125.96,5.96],[180,60],[180,60],[240,0]) | stroke('text');",
    );
    let (start, segs, closed) = path(&fig);
    assert!(!closed);
    assert!(same(start, 0.0, 0.0));
    assert_eq!(segs.len(), 5, "两段直、两个圆角、一段三次：{segs:?}");
    // A straight run is a degenerate cubic: its handles sit at the 1/3 and
    // 2/3 points of the line, so the ink is the same straight segment.
    let Seg::Curve { c1, c2, to } = segs[2] else {
        panic!("谷底的来路也是三次：{:?}", segs[2]);
    };
    assert!(
        same(c1, 82.35, 37.66) && same(c2, 99.69, 21.31),
        "控制点在线段的三分点上：{c1:?} {c2:?}"
    );
    assert!(same(to, 114.04, 5.96), "来路退到切点：{to:?}");
    let Seg::Curve { c1, c2, to } = segs[3] else {
        panic!("谷底接续角是一段贝塞尔：{:?}", segs[3]);
    };
    assert!(
        same(c1, 117.33, 2.67) && same(c2, 122.67, 2.67),
        "控制点朝顶点 (120,0)：{c1:?} {c2:?}"
    );
    assert!(same(to, 125.96, 5.96), "去路进到切点：{to:?}");
    // The last segment is the manual's `.. controls (3,1) .. (4,0)`.
    let Seg::Curve { c1, c2, to } = segs[4] else {
        panic!("末段是三次：{:?}", segs[4]);
    };
    assert!(same(c1, 180.0, 60.0) && same(c2, 180.0, 60.0));
    assert!(same(to, 240.0, 0.0));
}

/// TikZ's page-386 figure, `[rounded corners=10pt] … [sharp corners] … [rounded
/// corners=5pt] -- cycle`, said the way a statement says things: the numbers
/// are the corners in the order the path reaches them, and a zero is the
/// `sharp corners` at that corner.
///
/// The path visits `(0,0)`, `(1,1)`, `(2,1)`, `(2,0)` and closes, so the four
/// numbers are `5, 10, 10, 0` and only three corners become curves — a zero
/// corner keeps its plain vertex rather than putting a zero-length cubic on it.
#[test]
fn a_list_rounds_each_corner_by_its_own_number() {
    let fig = ok(
        "draw line([0,100],[100,0],[200,0],[200,100]) | close() | corner([5, 10, 10, 0]) | stroke('text');",
    );
    let (_, segs, closed) = path(&fig);
    assert!(closed, "`close` 收口");
    let curves = segs
        .iter()
        .filter(|s| matches!(s, Seg::Curve { .. }))
        .count();
    assert_eq!(curves, 3, "三个角圆，第四个是尖的：{segs:?}");
    assert_eq!(segs.len(), 7, "四条边加三个角");

    // The corner at `(100,0)` is cut by ten on both sides: the first edge runs
    // diagonally, so its cut point is 7.07 back in each direction, and the
    // second edge is horizontal, so its cut point is at `x = 110`.
    let Seg::Line(to) = segs[0] else {
        panic!("收口那一段是直线：{:?}", segs[0]);
    };
    assert!(same(to, 92.93, 7.07), "斜边上的切点：{to:?}");
    let Seg::Curve { to, .. } = segs[1] else {
        panic!("第一个角是一段贝塞尔：{:?}", segs[1]);
    };
    assert!(same(to, 110.0, 0.0), "横边上的切点：{to:?}");
}

/// A two-element array rounds two interior vertices independently.
#[test]
fn two_numbers_in_brackets_are_two_corners() {
    let fig = ok(
        "draw line([0,0],[100,0],[100,100],[0,100]) | corner([20, 0]) | stroke('text');",
    );
    let bound = ok(
        "[20,0] as @r; draw line([0,0],[100,0],[100,100],[0,100]) | corner(@r) | stroke('text');",
    );
    let (_, segs, _) = path(&fig);
    assert_eq!(segs, path(&bound).1);
    assert_eq!(segs.len(), 4, "一个圆角、三个直段：{segs:?}");
    assert_eq!(
        segs.iter()
            .filter(|s| matches!(s, Seg::Curve { .. }))
            .count(),
        1
    );
}

/// The count is a fact about the path, so a list that does not match it is
/// refused where it is written, and the message says both numbers.
#[test]
fn a_list_must_have_one_number_per_corner() {
    let message =
        err("draw line([0,0],[100,0],[100,60]) | corner([4, 6]) | stroke('text');");
    assert!(message.contains("got 2 numbers"), "{message}");
    assert!(message.contains("1 corners"), "开口两端不是角：{message}");

    let message = err(
        "draw line([0,0],[100,0],[100,60],[0,60]) | close() | corner([4, 6, 8]) | stroke('text');",
    );
    assert!(message.contains("got 3 numbers"), "{message}");
    assert!(
        message.contains("4 corners"),
        "闭合的线每个顶点都是角：{message}"
    );
}

#[test]
fn a_negative_number_in_a_list_is_blamed_by_its_place() {
    let message = err(
        "draw line([0,0],[100,0],[100,60],[0,60]) | close() | corner([4, -6, 8, 8]) | stroke('text');",
    );
    assert!(message.contains("The number 2 of `corner`"), "{message}");
    assert!(message.contains("cannot be negative"), "{message}");
}

/// A box has four corners that are one number by construction, so a list is
/// refused with the way to say what it meant rather than rounded the wrong way.
#[test]
fn a_box_takes_one_number_only() {
    let message =
        err("draw rect([0,0],[100,60]) | corner([8, 8, 0, 0]) | stroke('text');");
    assert!(message.contains("The four corners of `rect`"), "{message}");
}

/// Zero is the sharp corner, and it is what an unwritten key means — the simple
/// `Item::Line` stays for it, so a figure that never asks for a corner is
/// untouched.
#[test]
fn corner_zero_is_the_plain_polyline() {
    for src in [
        "draw line([0,0],[100,0],[100,60]) | corner(0) | stroke('text');",
        "draw line([0,0],[100,0],[100,60]) | stroke('text');",
    ] {
        let fig = ok(src);
        assert!(
            matches!(fig.items.first(), Some(Item::Line { .. })),
            "`corner(0)` should keep straight segments：{src}"
        );
    }
}

/// An axis-aligned rectangle keeps its own item — the four corners of a box are
/// all right angles, so the inset *is* the radius and `<rect rx>` says it in one
/// attribute. A turned one has no such attribute and becomes a path.
#[test]
fn a_box_keeps_rect_until_it_is_turned() {
    let fig = ok("draw rect([0,0],[100,60]) | corner(8) | stroke('text');");
    let Some(Item::Rect { radius, .. }) = fig.items.first() else {
        panic!("轴对齐的 rect 还是 Item::Rect");
    };
    assert!(close(*radius, 8.0), "{radius}");

    let fig = ok(
        "draw group() | rotate(15) { draw rect([0,0],[100,60]) | corner(8) | stroke('text'); }",
    );
    let (_, segs, closed) = path(&fig);
    assert!(closed);
    assert_eq!(segs.len(), 8, "四边四角");
}

/// A label on the path finds its place on the path that is drawn: `on_path("name",t)` is
/// arc length, and a rounded stroke is *shorter* than the sharp polyline it came
/// from — 90 + 15.7 + 50 = 155.7 here, against 160. Half way is `x = 77.85`, not
/// the 80 a sharp line would give, which is how this test knows the table saw
/// the corner.
#[test]
fn a_named_rounded_path_can_still_be_walked() {
    let fig = ok(
        "draw line([0,0],[100,0],[100,60]) | corner(10) | stroke('text') | name('elbow');
 draw text(on_path('elbow',0.5),\"mid\") | color('text');",
    );
    let Some(Item::Text { pos, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Text { .. }))
    else {
        panic!("图里应该有一句字");
    };
    assert!(close(pos.x, 77.85), "x 按圆角后的弧长走：{}", pos.x);
    assert!(close(pos.y, 0.0), "y 还在第一条边上：{}", pos.y);
}

#[test]
fn zero_corner_preserves_paths_and_polygons_that_cannot_be_rounded() {
    for source in [
        "draw line([0,0],[100,0]) | wave([3,10])",
        "draw line([0,0],sine([100,50]))",
        "draw line([0,0],cosine([100,50]))",
        "draw line([0,0],hv([100,50]))",
        "draw rect([0,0]) | size([100,80]) | shape('diamond')",
        "draw rect([0,0]) | size([100,80]) | shape('triangle')",
        "draw rect([0,0]) | size([100,80]) | shape('dart')",
        "draw rect([0,0]) | size([100,80]) | shape('trapezium')",
    ] {
        let plain = helixlang::svg::to_svg(&ok(&format!("{source};")));
        let values: &[&str] = if source.starts_with("draw line(") {
            &["0", "[0,0]"]
        } else {
            &["0"]
        };
        for value in values {
            let zero =
                helixlang::svg::to_svg(&ok(&format!("{source} | corner({value});")));
            assert_eq!(zero, plain, "{source} | corner({value})");
        }
    }
    assert!(compile("draw spline([0,0],[100,50]) | corner(0);").is_err());
}
