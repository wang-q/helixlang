//! `spline`：穿过一列点的一条曲线。
//!
//! 每相邻两点之间一段三次，控制点按 Catmull–Rom 放：各点沿"两边邻点的连线"取六分之
//! 一（CeTZ 的 `catmull` 除以同一个 6，`src/bezier.typ:436`）。首点当自己的"前一点"、
//! 末点当自己的"后一点"，所以两端顺着弦出去、进来；只有两个点时它退化成一条直线。
//!
//! 守在这道门上的几条：两点是一条直线、每两点一段、接缝处只有一个切向、控制点落在
//! 六分之一处、写在形状名上的端点裁到边界且顺着朝下一个点的那条射线、路径上的字落在
//! 曲线上而不是弦上、以及五种写错各自说出来。

use helixlang::{Diag, Item, P, Seg, compile};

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

fn err(src: &str) -> Vec<Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags,
    }
}

/// 图里那条路径的起点与全部段。
fn path(fig: &helixlang::Figure) -> (P, &[Seg]) {
    let Some(Item::Path { subpaths, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Path { .. }))
    else {
        panic!("一条 `spline` 该画成 Item::Path：{:?}", fig.items);
    };
    let sub = &subpaths[0];
    (sub.start, &sub.segs)
}

fn cubic(seg: &Seg) -> (P, P, P) {
    match seg {
        Seg::Curve { c1, c2, to } => (*c1, *c2, *to),
        Seg::Line(_) => panic!("`spline` 的每段都是三次：{seg:?}"),
    }
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 1e-2 && (a.y - y).abs() < 1e-2
}

/// 两个点连成一条直线：两个控制点都在弦上，各在六分之一与六分之五处。
#[test]
fn two_points_are_one_straight_cubic() {
    let fig = ok("draw spline([0, 0],[120, 60]) | stroke('text');");
    let (start, segs) = path(&fig);
    assert!(close(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 1, "两个点一段：{segs:?}");
    let (c1, c2, to) = cubic(&segs[0]);
    assert!(close(to, 120.0, 60.0), "{to:?}");
    assert!(close(c1, 20.0, 10.0), "六分之一处：{c1:?}");
    assert!(close(c2, 100.0, 50.0), "六分之五处：{c2:?}");
}

/// 五个点四段，每一段的终点就是写下的那个点：曲线经过它们，不是被它们拽着。
#[test]
fn every_pair_gets_its_own_cubic() {
    let fig = ok(
        "draw spline([0, 0],[60, 40],[140, 20],[200, 90],[240, 40]) | stroke('text');",
    );
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 4, "五个点四段：{segs:?}");
    for (seg, want) in segs.iter().zip([
        P::new(60.0, 40.0),
        P::new(140.0, 20.0),
        P::new(200.0, 90.0),
        P::new(240.0, 40.0),
    ]) {
        let (_, _, to) = cubic(seg);
        assert!(close(to, want.x, want.y), "{to:?} 该是 {want:?}");
    }
}

/// 接缝处只有一个切向：前一段的第二个控制点与后一段的第一个控制点对称落在那点两旁，
/// 方向都是"后一个邻点减前一个邻点"。
#[test]
fn the_join_carries_one_tangent() {
    let fig = ok("draw spline([0, 0],[60, 40],[140, 20]) | stroke('text');");
    let (_, segs) = path(&fig);
    let (_, c2, mid) = cubic(&segs[0]);
    let (c1, _, _) = cubic(&segs[1]);
    let incoming = (mid.x - c2.x, mid.y - c2.y);
    let outgoing = (c1.x - mid.x, c1.y - mid.y);
    assert!(
        (incoming.0 - outgoing.0).abs() < 1e-3 && (incoming.1 - outgoing.1).abs() < 1e-3,
        "一个切向：进来 {incoming:?}，出去 {outgoing:?}"
    );
}

/// 控制点落在六分之一处，四个点的那条曲线因此有手册那一串数。
#[test]
fn the_controls_sit_a_sixth_of_the_way_to_the_neighbours() {
    let fig = ok("draw spline([0, 0],[60, 40],[140, 20],[200, 90]) | stroke('text');");
    let (_, segs) = path(&fig);
    // 首段的"前一个邻点"是它自己，末项仍是下一个点。
    let (c1, c2, _) = cubic(&segs[0]);
    assert!(close(c1, 60.0 / 6.0, 40.0 / 6.0), "起点朝下一个点：{c1:?}");
    assert!(close(c2, 60.0 - 140.0 / 6.0, 40.0 - 20.0 / 6.0), "{c2:?}");
    // 中间一段：两头都是真的邻点。
    let (c1, c2, _) = cubic(&segs[1]);
    assert!(close(c1, 60.0 + 140.0 / 6.0, 40.0 + 20.0 / 6.0), "{c1:?}");
    assert!(close(c2, 140.0 - 140.0 / 6.0, 20.0 - 50.0 / 6.0), "{c2:?}");
}

/// 端点是写在形状名上的：裁到那个盒子的边界，裁的方向是朝下一个点。
#[test]
fn a_shape_name_pulls_the_end_to_its_border() {
    let fig = ok(
        "draw rect([40, 40]) | size([80, 40]) | name('a');\ndraw spline('a',[120, 40],[200, 100]) | stroke('text');",
    );
    let (start, _) = path(&fig);
    assert!(close(start, 80.0, 40.0), "从盒子的东边出去：{start:?}");
}

/// 末点也一样，而且裁完的曲线不往回勾：它离开边界的方向就是朝下一个点的那条射线。
#[test]
fn the_far_end_arrives_on_the_border_facing_the_point_before_it() {
    let fig = ok(
        "draw circle([180, 40],30) | name('b');\ndraw spline([40, 100],[120, 100],'b') | stroke('text');",
    );
    let (_, segs) = path(&fig);
    let (c1, c2, to) = cubic(segs.last().expect("一段"));
    // 圆心到中间那个点是 (−60, 60)，半径 30，边界因此在那条 45° 射线上。
    let step = 30.0 * 0.5_f32.sqrt();
    assert!(
        close(to, 180.0 - step, 40.0 + step),
        "圆朝中间那个点的那一点：{to:?}"
    );
    // 切线朝终点：控制点与终点、中间那个点共线。
    let into = (to.x - c2.x, to.y - c2.y);
    assert!(
        into.0 > 0.0 && into.1 < 0.0,
        "顺着射线进来：{c1:?} {into:?}"
    );
}

/// 路径上的字落在画出来的曲线上，不落在两点连的弦上；`sloped` 拿的也是曲线切向。
#[test]
fn a_run_on_the_path_sits_on_the_curve() {
    let fig = ok(
        "draw spline([0, 0],[100, 80],[200, 40]) | stroke('text') | name('w');\ndraw text(on_path('w',0.5),\"x\") | sloped();",
    );
    let Some(Item::Text { pos, rotate, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Text { .. }))
    else {
        panic!("图里应该有一句字");
    };
    assert!(pos.y > 20.0, "中点抬起来了，不在弦上：{pos:?}");
    assert!(
        rotate.abs() > 0.5 && rotate.abs() < 90.0,
        "斜度取自切向：{rotate}"
    );
}

/// 空心的尖把线停在尖的后沿，`Item::Path` 的末点因此不落在写下的那个点上。
#[test]
fn an_open_tip_stops_the_spline_short() {
    let fig = ok(
        "draw spline([0, 0],[100, 0],[200, 0]) | stroke('text') | width(2) | arrow(\"-{Stealth[open]}\");",
    );
    let (_, segs) = path(&fig);
    let (_, _, to) = cubic(segs.last().expect("一段"));
    assert!(to.x < 199.0 && to.x > 150.0, "末点退到 {to:?}");
}

#[test]
fn one_point_is_not_a_spline() {
    let d = err("draw spline([0, 0]);");
    assert!(
        d[0].msg.contains("at least two coordinates. Found 1"),
        "{}",
        d[0]
    );
    assert_eq!(d[0].line, 1);
}

/// 同一个点写两遍：中间那一段没有东西可画，报出来而不是悄悄画一段零长的。
#[test]
fn the_same_point_twice_is_refused() {
    let d = err("draw spline([0, 0],[30, 30],[30, 30],[60, 0]);");
    assert!(
        d[0].msg.contains("has two adjacent points at (30, 30)"),
        "{}",
        d[0]
    );
}

/// 折角与蛇形都是两条直边之间的事，`spline` 没有直边。
#[test]
fn the_keys_that_need_a_straight_edge_are_refused() {
    for (src, want) in [
        (
            "draw spline([0, 0],[30, 30]) | corner(4);",
            "has no straight corner to round",
        ),
        (
            "draw spline([0, 0],[30, 30]) | wave(4);",
            "has no straight chord for `wave`",
        ),
    ] {
        let d = err(src);
        assert!(
            d[0].msg.contains("cannot be used with `spline`"),
            "{}",
            d[0]
        );
        assert!(d[0].msg.contains(want), "{}", d[0]);
    }
}

/// `close` 多画一段：四个点围成一圈是四段三次，最后一段走回起点。
#[test]
fn a_closed_spline_returns_to_its_first_point() {
    let fig = ok(
        "draw spline([0, 0],[60, 40],[140, 20],[60, -40]) | close() | stroke('text');",
    );
    let (start, segs) = path(&fig);
    assert_eq!(segs.len(), 4, "四点多一段：{segs:?}");
    let (_, _, to) = cubic(segs.last().expect("一段"));
    assert!(close(to, 0.0, 0.0), "末段回到起点：{to:?}");
    assert!(close(start, 0.0, 0.0), "{start:?}");
}

/// 缝上的两个控制点隔着缝取邻点：首点的"前一个"是末点，末点的"后一个"是首点。
/// 所以缝上只有一个切向，绕过去是顺的，不是折的。
#[test]
fn the_seam_takes_its_neighbours_across_the_ring() {
    let fig = ok(
        "draw spline([0, 0],[60, 40],[140, 20],[60, -40]) | close() | stroke('text');",
    );
    let (start, segs) = path(&fig);
    let (c1, _, _) = cubic(segs.first().expect("一段"));
    assert!(close(c1, 0.0, 80.0 / 6.0), "首点的前一个是末点：{c1:?}");
    let (_, c2, _) = cubic(segs.last().expect("一段"));
    assert!(close(c2, 0.0, -80.0 / 6.0), "末点的后一个是首点：{c2:?}");
    // 切线在缝上相等：起点朝 c1 的方向与末段从 c2 进到起点的方向是同一支。
    let out = (c1.x - start.x, c1.y - start.y);
    let into = (start.x - c2.x, start.y - c2.y);
    assert!(
        (out.0 - into.0).abs() < 1e-2 && (out.1 - into.1).abs() < 1e-2,
        "缝上只有一个切向：{out:?} {into:?}"
    );
}

/// Closed splines have no endpoints, so they reject arrowheads like closed lines and circles.
#[test]
fn a_closed_spline_has_no_ends_to_hang_an_arrow_on() {
    let d = err("draw spline([0, 0],[60, 40],[140, 20]) | close() | arrow(\"-to\");");
    assert!(
        d[0].msg.contains("A closed `spline` has no endpoints"),
        "{}",
        d[0]
    );
}

/// 一张真图：手册第 178 页那条双线的闭合平滑曲线（`plot[smooth cycle]` 加
/// `double`）。四点围一圈，圈上四段都是三次，缝上只有一个切向。
#[test]
fn a_closed_spline_wrapped_in_double_lines() {
    let fig = ok(
        "draw spline([0, 0],[60, 60],[60, 0],[0, 60]) | close() | stroke('text') | width(4) | double('bg');",
    );
    let Some(Item::Path { subpaths, style }) =
        fig.items.iter().find(|i| matches!(i, Item::Path { .. }))
    else {
        panic!("一条 `spline` 该画成 Item::Path：{:?}", fig.items);
    };
    let sub = &subpaths[0];
    let (closed, segs) = (sub.closed, &sub.segs);
    assert!(closed, "`close` 写在图元上");
    assert_eq!(segs.len(), 4, "四点四段：{segs:?}");
    assert!(style.double.is_some(), "双线：{style:?}");
}

/// `on_path` at 1 returns to the start of a closed spline.
#[test]
fn a_closed_spline_can_be_walked_by_its_name() {
    let fig = ok(
        "draw spline([100, 0],[0, 100],[-100, 0],[0, -100]) | close() | stroke('text') | name('ring');
 draw point(on_path('ring',0.5),'half') | dot();
 draw point(on_path('ring',1),'back') | dot();",
    );
    let dots: Vec<P> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Point { pos, .. } => Some(*pos),
            _ => None,
        })
        .collect();
    assert_eq!(dots.len(), 2, "两个点：{dots:?}");
    // 四个点对称摆，半圈正好落在第三个点 (-100, 0) 上；一圈回到起点。
    assert!(close(dots[0], -100.0, 0.0), "半圈：{:?}", dots[0]);
    assert!(close(dots[1], 100.0, 0.0), "一圈回到起点：{:?}", dots[1]);
}

/// 首尾写同一个点再 `close`：缝上没有东西可画，报出来。
#[test]
fn the_seam_written_twice_is_refused() {
    let d = err("draw spline([0, 0],[60, 40],[0, 0]) | close();");
    assert!(
        d[0].msg
            .contains("has both first and last points at (0, 0)"),
        "{}",
        d[0]
    );
}

/// `advance` needs a point before it.
#[test]
fn a_step_cannot_open_a_spline() {
    let d = err("draw spline(advance([30, 30]),[60, 0]);");
    assert!(
        d[0].msg.contains("The first point of `spline` is a place"),
        "{}",
        d[0]
    );
}

/// 一张真图：一条五点的轮廓，点落在曲线上，标注挂在曲线上。
#[test]
fn a_profile_through_five_points() {
    let fig = ok("draw rect([0, 0],[240, 100]) | fill('bg');
 draw spline([16, 18],[60, 82],[120, 20],[180, 78],[224, 30]) | width(3) | stroke('text') | name('profile');
 draw point([16, 18],'p0') | dot();
 draw point([60, 82],'p1') | dot();
 draw point([120, 20],'p2') | dot();
 draw point([180, 78],'p3') | dot();
 draw point([224, 30],'p4') | dot();
 draw text(on_path('profile',0.5),\"half\") | offset(6);");
    let mut paths = 0;
    for item in &fig.items {
        if let Item::Path { subpaths, .. } = item {
            paths += 1;
            let segs = &subpaths[0].segs;
            assert_eq!(segs.len(), 4, "五点多段：{segs:?}");
        }
    }
    assert_eq!(paths, 1, "一条 spline 一个图元");
    let dots = fig
        .items
        .iter()
        .filter(|i| matches!(i, Item::Point { .. }))
        .count();
    assert_eq!(dots, 5, "五个点各一个");
}
