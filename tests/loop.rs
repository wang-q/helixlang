//! A loop: a `bend` whose two ends stand on one shape.
//!
//! TikZ writes a self-edge as a `to` between two anchors of the same node —
//! `(q1.105)` to `(q1.75)` for `loop above` — and the distance rule then has no
//! chord to measure the two angles from (`tikzlibrarytopaths.code.tex:369-373`).
//! Here the same statement is `draw bend("q1","q1") | out(105) | in(75);`: the two angles
//! are read from `+x` because there is no chord, each end is the shape's border
//! in its own direction, and the controls keep PGF's reach.
//!
//! The tests below pin the two ends on the border, the reach at
//! `0.3915 × 弦长 × looseness`, the mirror image below, a loop on a box, and
//! the two ways the statement is refused.

use helixlang::{Item, P, compile};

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

fn diags(src: &str) -> Vec<helixlang::Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d,
    }
}

fn curve(fig: &helixlang::Figure) -> (P, P, P, P) {
    for item in &fig.items {
        if let Item::Curve { p0, c1, c2, p3, .. } = item {
            return (*p0, *c1, *c2, *p3);
        }
    }
    panic!("bend 应该画成一条三次曲线：{:?}", fig.items);
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 2e-2 && (a.y - y).abs() < 2e-2
}

/// `loop above` on a circle: out of 105°, back into 75°.
#[test]
fn a_loop_leaves_and_returns_on_the_border() {
    let fig = ok(
        "draw circle([100, 100],50) | name('q');\ndraw bend('q','q') | out(105) | in(75) | looseness(8);",
    );
    let (p0, c1, c2, p3) = curve(&fig);
    assert!(close(p0, 87.06, 148.30), "起点在 105° 的边框上：{p0:?}");
    assert!(close(p3, 112.94, 148.30), "终点在 75° 的边框上：{p3:?}");
    // 两个点之间那条弦是 2r sin 15°，PGF 的控制点在这条弦的 0.3915 倍处，
    // 松紧 8 再乘一次：8 × 0.3915 × 25.88 ≈ 81.06。
    let reach = 8.0 * 0.3915 * 2.0 * 50.0 * 15f32.to_radians().sin();
    assert!((reach - 81.06).abs() < 0.05, "先核准这个数：{reach}");
    let (dx, dy) = (c1.x - p0.x, c1.y - p0.y);
    assert!(
        (dx.hypot(dy) - reach).abs() < 0.01,
        "控制点在 {reach} 处：{c1:?}"
    );
    assert!(
        (dy.atan2(dx).to_degrees() - 105.0).abs() < 0.01,
        "沿 105° 出去：{c1:?}"
    );
    let (dx, dy) = (c2.x - p3.x, c2.y - p3.y);
    assert!(
        (dy.atan2(dx).to_degrees() - 75.0).abs() < 0.01,
        "沿 75° 回来：{c2:?}"
    );
}

/// The same statement mirrored: the loop hangs under the circle.
#[test]
fn a_loop_below_hangs_under_the_shape() {
    let fig = ok(
        "draw circle([100, 100],50) | name('q');\ndraw bend('q','q') | out(285) | in(255) | looseness(8);",
    );
    let (p0, c1, c2, p3) = curve(&fig);
    assert!(close(p0, 112.94, 51.70), "起点在 285° 的边框上：{p0:?}");
    assert!(close(p3, 87.06, 51.70), "终点在 255° 的边框上：{p3:?}");
    assert!(
        c1.y < 0.0 && c2.y < 0.0,
        "两个控制点都在圆下方：{c1:?} {c2:?}"
    );
    assert!(fig.bounds.min.y < 0.0, "环挂在下面：{}", fig.bounds.min.y);
}

/// A box has a border too: both ends land on its top edge.
#[test]
fn a_loop_on_a_box_leaves_from_its_top_edge() {
    let fig = ok(
        "draw rect([0, 0],[200, 120]) | name('b');\ndraw bend('b','b') | out(105) | in(75) | looseness(8);",
    );
    let (p0, _, _, p3) = curve(&fig);
    assert!((p0.y - 120.0).abs() < 1e-3, "起点在上边：{p0:?}");
    assert!((p3.y - 120.0).abs() < 1e-3, "终点也在上边：{p3:?}");
    assert!(p0.x < 100.0 && p3.x > 100.0, "一左一右：{p0:?} {p3:?}");
}

/// A loop has to leave by one direction and come back by another.
#[test]
fn a_loop_with_one_angle_at_both_ends_is_reported() {
    let d = diags(
        "draw circle([100, 100],50) | name('q');\ndraw bend('q','q') | angle(90);",
    );
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].msg.contains("`out`"), "{}", d[0].msg);
    assert_eq!(d[0].line, 2);
}

/// Without a shape at both ends there is no border to leave from, so the path
/// stays the one point it was — the zero-length rule of §3.1, not a loop.
#[test]
fn two_points_on_one_spot_stay_the_point_they_were() {
    let fig = ok("draw bend([10, 10],[10, 10]) | out(105) | in(75);");
    let (p0, c1, c2, p3) = curve(&fig);
    for p in [p0, c1, c2, p3] {
        assert!(close(p, 10.0, 10.0), "四个点都在原处：{p:?}");
    }
}

/// The arrow of a loop arrives at the far border, pointing back into the shape.
#[test]
fn an_arrow_on_a_loop_arrives_at_the_border() {
    let fig = ok(
        "draw circle([100, 100],50) | name('q');\ndraw bend('q','q') | out(105) | in(75) | looseness(8) | arrow('end');",
    );
    let Some(Item::Curve { style, .. }) = fig
        .items
        .iter()
        .find(|item| matches!(item, Item::Curve { .. }))
    else {
        panic!("bend 应该画成一条三次曲线");
    };
    assert_eq!(style.arrow, helixlang::Arrow::End, "终点上有一支尖");
    // 线停在尖里（`ir::Tip::shorten`），让出的那一截归尖：画出来的尖端仍落在写下
    // 的那个端点上，所以它压在边框上。最后写出来的是尖，它跟着曲线拐过去。
    let svg = helixlang::svg::to_svg(&fig);
    let head = svg
        .lines()
        .rfind(|line| line.starts_with("<path"))
        .expect("a tip after the curve");
    let y: f32 = head
        .split("d=\"")
        .nth(1)
        .expect("a d")
        .split(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
        .filter(|s| !s.is_empty())
        .nth(1)
        .expect("a y")
        .parse()
        .expect("a number");
    assert!((-y - 148.30).abs() < 0.01, "尖端落在边框上：{head}");
}
