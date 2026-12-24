//! `parabola`：一条 `y = x²`，TikZ 的 `parabola`
//! （`pgfmanual-en-tikz-paths.tex:691-785`）。
//!
//! 顶点是曲线转向的那一点，那里切线水平；默认顶点就在起点，与 TikZ 一样
//! （`bend` 取旧的当前点，`bend pos` 取 0）。顶点两边各是一段二次弧，就是
//! 抛物线的两半，写成它升阶的三次形式交给渲染器。
//!
//! Test the specified apex, the common horizontal tangent, points on each half,
//! the interaction between `height` and `bendpos`, rotation and invalid arguments.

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

/// 图里那条路径的起点与全部段。
fn path(fig: &helixlang::Figure) -> (P, &[Seg]) {
    let Some(Item::Path { subpaths, .. }) = fig.items.first() else {
        panic!("parabola 应该画成一条 Item::Path：{:?}", fig.items.first());
    };
    let sub = &subpaths[0];
    (sub.start, &sub.segs)
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 1e-3 && (a.y - y).abs() < 1e-3
}

/// 三次贝塞尔在 `t` 处的点。
fn at(p0: P, c1: P, c2: P, p3: P, t: f32) -> P {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    P::new(
        w[0] * p0.x + w[1] * c1.x + w[2] * c2.x + w[3] * p3.x,
        w[0] * p0.y + w[1] * c1.y + w[2] * c2.y + w[3] * p3.y,
    )
}

/// 顶点在起点：曲线从起点水平出发，终点按弦走；一段就够，因为顶点是端点。
#[test]
fn the_bend_starts_at_the_first_point() {
    let fig = ok("draw parabola([0, 0],[100, 50]) | stroke('text');");
    let (start, segs) = path(&fig);
    assert!(close(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 1, "顶点就是起点时只有后半条：{segs:?}");
    let Seg::Curve { c1, c2, to } = segs[0] else {
        panic!("应该是一段三次曲线：{:?}", segs[0]);
    };
    assert!(close(to, 100.0, 50.0), "终点是给的那个点：{to:?}");
    // 顶点处切线水平：控制点在顶点的高度上。
    assert!(close(c1, 33.333, 0.0), "顶点那头的控制点水平：{c1:?}");
    assert!(close(c2, 66.667, 16.667), "终点那头的控制点：{c2:?}");
}

/// 曲线真的落在抛物线上：`y = 0.005 x²` 在笔尖正中的参数处也要对得上。
#[test]
fn the_curve_is_a_parabola_not_a_guess() {
    let fig = ok("draw parabola([0, 0],[100, 50]) | stroke('text');");
    let (start, segs) = path(&fig);
    let Seg::Curve { c1, c2, to } = segs[0] else {
        panic!("应该是一段三次曲线：{:?}", segs[0]);
    };
    let mid = at(start, c1, c2, to, 0.5);
    // 过 (0,0) 顶点与 (100,50) 的抛物线是 y = 0.005 x²，中点 x = 50 处 y = 12.5。
    assert!(close(mid, 50.0, 12.5), "曲线的中点该在抛物线上：{mid:?}");
}

/// `height` raises the apex above the chord midpoint. Both tangents are horizontal there.
#[test]
fn a_height_lifts_the_bend_over_the_middle() {
    let fig = ok("draw parabola([0, 0],[100, 0]) | height(60) | stroke('text');");
    let (start, segs) = path(&fig);
    assert!(close(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 2, "顶点在中间，两半都要画：{segs:?}");
    let Seg::Curve {
        c2: up, to: bend, ..
    } = segs[0]
    else {
        panic!("前半段是曲线：{:?}", segs[0]);
    };
    assert!(close(bend, 50.0, 60.0), "顶点在弦中点上方 60：{bend:?}");
    assert!((up.y - 60.0).abs() < 1e-3, "顶点处切线水平：{up:?}");
    let Seg::Curve {
        c1: down, to: end, ..
    } = segs[1]
    else {
        panic!("后半段是曲线：{:?}", segs[1]);
    };
    assert!(
        close(down, 66.667, 60.0),
        "后半段也从顶点水平出发：{down:?}"
    );
    assert!(close(end, 100.0, 0.0), "后半段落回终点：{end:?}");
}

/// `apex` sets the point directly, independently of the chord.
#[test]
fn an_apex_point_is_the_bend() {
    let fig = ok("draw parabola([0, 0],[100, 0]) | apex([30, 80]) | stroke('text');");
    let (_, segs) = path(&fig);
    let Seg::Curve { to: bend, .. } = segs[0] else {
        panic!("前半段是曲线：{:?}", segs[0]);
    };
    assert!(close(bend, 30.0, 80.0), "顶点是写的那个点：{bend:?}");
}

/// `bendpos(1) | height(60)` puts the apex 60 units above the endpoint.
#[test]
fn a_bend_pos_and_an_apex_say_the_same_thing() {
    let placed =
        ok("draw parabola([0, 0],[100, 0]) | bendpos(1) | height(60) | stroke('text');");
    let named = ok("draw parabola([0, 0],[100, 0]) | apex([100, 60]) | stroke('text');");
    let (_, a) = path(&placed);
    let (_, b) = path(&named);
    assert_eq!(a, b, "两种写法该落成同一条曲线");
}

/// The closed range includes the start as an explicit bend position.
#[test]
fn bend_pos_accepts_zero() {
    let explicit =
        ok("draw parabola([0, 0],[100, 0]) | bendpos(0) | height(60) | stroke('text');");
    let explicit_point =
        ok("draw parabola([0, 0],[100, 0]) | apex([0, 60]) | stroke('text');");
    let (_, a) = path(&explicit);
    let (_, b) = path(&explicit_point);
    assert_eq!(a, b, "起点允许作为显式弯曲位置");
}

/// `bendpos` moves the reference point for `height` away from its default midpoint.
#[test]
fn a_height_without_a_place_lands_at_the_middle() {
    let mid = ok("draw parabola([0, 0],[100, 0]) | height(40) | stroke('text');");
    let (_, segs) = path(&mid);
    let Seg::Curve { to: bend, .. } = segs[0] else {
        panic!("前半段是曲线：{:?}", segs[0]);
    };
    assert!(close(bend, 50.0, 40.0), "不写 bendpos 就是中点：{bend:?}");

    let near = ok(
        "draw parabola([0, 0],[100, 0]) | bendpos(0.25) | height(40) | stroke('text');",
    );
    let (_, segs) = path(&near);
    let Seg::Curve { to: bend, .. } = segs[0] else {
        panic!("前半段是曲线：{:?}", segs[0]);
    };
    assert!(
        close(bend, 25.0, 40.0),
        "bendpos 说落在四分之一处：{bend:?}"
    );
}

/// A 90° group rotation takes the offset from `height` to the left of the chord.
#[test]
fn a_turned_group_turns_the_height() {
    let fig = ok(
        "draw group() | rotate(90) { draw parabola([0, 0],[100, 0]) | height(60) | stroke('text'); }",
    );
    let Some(Item::Path { subpaths, .. }) = fig.items.first() else {
        panic!("组里是一条路径：{:?}", fig.items.first());
    };
    let segs = &subpaths[0].segs;
    let Seg::Curve { to: bend, .. } = segs[0] else {
        panic!("前半段是曲线：{:?}", segs[0]);
    };
    // (0,0) 转到原处，(100,0) 转到 (0,100)；高度沿组自己的 y，转到 −x 方向。
    assert!(close(bend, -60.0, 50.0), "顶点跟着组转过去：{bend:?}");
}

/// A named parabola supports both `on_path` and arrow tips.
#[test]
fn a_named_parabola_can_be_walked() {
    let fig = ok(
        "draw parabola([0, 0],[100, 0]) | height(60) | name('arc'); draw point(on_path('arc',0.5),'top');",
    );
    let Some(place) = fig.names.get("top") else {
        panic!("点了名就该在名字表里：{:?}", fig.names.keys());
    };
    let pos = place.at();
    assert!(close(pos, 50.0, 60.0), "一半处落在顶点上：{pos:?}");

    let fig = ok(
        "draw parabola([0, 0],[100, 0]) | height(60) | arrow('end') | stroke('text');",
    );
    let Some(Item::Path { style, .. }) = fig.items.first() else {
        panic!("parabola 是一条路径：{:?}", fig.items.first());
    };
    assert_eq!(style.arrow, helixlang::Arrow::End, "抛物线有两个端点");
}

/// `apex` conflicts with `bendpos` and `height` because both specify the same vertex.
#[test]
fn two_ways_to_place_the_bend_are_one_too_many() {
    let message = err("draw parabola([0, 0],[100, 0]) | apex([50, 60]) | height(60);");
    assert!(
        message.contains("`parabola` cannot combine `apex` with `bendpos` or `height`"),
        "{message}"
    );
}

/// 落在弦外就不是“弦的几分之几”了。
#[test]
fn a_bend_pos_stays_on_the_chord() {
    let message = err("draw parabola([0, 0],[100, 0]) | bendpos(1.5);");
    assert!(message.contains("0..=1"), "{message}");
}

/// 一个坐标都不够，两个才是一条曲线。
#[test]
fn a_parabola_needs_two_points() {
    let message = err("draw parabola([0, 0]);");
    assert!(
        message.contains("Arity") && message.contains("parabola"),
        "{message}"
    );
}

/// `apex` takes a point.
#[test]
fn an_apex_takes_a_point() {
    let message = err("draw parabola([0, 0],[100, 0]) | apex(60);");
    assert!(message.contains("`apex` requires a point"), "{message}");
}
