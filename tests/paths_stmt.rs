//! `draw paths() { … }` combines subpaths (`docs/HELIXLANG.md` §2.2).
//!
//! TikZ lets another coordinate inside one `\draw` start a new subpath (move-to,
//! `pgfmanual-en-tikz-paths.tex:174`), while stroke and fill still belong to one
//! path. This file pins down that single fill: intersecting subpaths do not
//! darken each other. Geometry keys stay with each subpath; style keys belong
//! outside. `arrow` and `zigzag` are refused because the compound has no single
//! pair of ends or continuous walk. Circles and arcs become PGF's cubic pieces
//! (`pgfcorepathconstruct.code.tex:302-330`, `:861-880`).

use helixlang::{Item, Seg, compile, svg};

fn ok(src: &str) -> helixlang::Figure {
    match compile(src) {
        Ok(f) => f,
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

fn err(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// 图里唯一的那条路径，连同它的子路径。
fn subpaths(fig: &helixlang::Figure) -> &[helixlang::Subpath] {
    let Some(Item::Path { subpaths, .. }) = fig.items.first() else {
        panic!("应该画成一条 Item::Path：{:?}", fig.items.first());
    };
    subpaths
}

const TWO: &str = "draw paths() | fill('#ff0000') { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };";

#[test]
fn two_shapes_are_one_item_and_one_face() {
    let fig = ok(TWO);
    assert_eq!(fig.items.len(), 1, "一条语句一个图元");
    let subs = subpaths(&fig);
    assert_eq!(subs.len(), 2, "两段子路径");
    assert!(subs[0].closed && subs[1].closed, "矩形与圆都是闭合的");
    // 矩形三条边加一条收口的边（收口是 `closed`，不写进段里），圆四段三次。
    assert_eq!(subs[0].segs.len(), 3);
    assert_eq!(subs[1].segs.len(), 4);
}

#[test]
fn every_statement_in_a_block_needs_a_semicolon() {
    let missing = err("draw paths() {\n  draw line([0, 0],[1, 1])\n};");
    assert!(missing.contains("Expected `;`"), "{missing}");
}

#[test]
fn the_writer_lifts_the_pen_between_subpaths() {
    let out = svg::to_svg(&ok(TWO));
    let d = out
        .split("d=\"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .expect("一条 path");
    assert_eq!(d.matches('M').count(), 2, "每段子路径一个 M：{d}");
    assert_eq!(d.matches('Z').count(), 2, "每段子路径自己收口：{d}");
    // 一个面：一个 `d`，一条 `fill`。
    assert_eq!(out.matches("<path").count(), 1, "{out}");
    assert_eq!(out.matches("fill=\"#ff0000\"").count(), 1, "{out}");
}

#[test]
fn a_line_and_a_circle_do_not_touch() {
    // 手册第 174 页那句 `(0,0) -- (1,1) -- (2,1) circle [radius=10pt]`：圆是另起一段，
    // 圆周不从线端长出来，线停在圆心。
    let src = "draw paths() | stroke('#ff0000') { draw line([0, 0],[60, 60],[120, 60]); draw circle([120, 60],21); };";
    let fig = ok(src);
    let subs = subpaths(&fig);
    assert_eq!(subs.len(), 2);
    assert!(!subs[0].closed, "折线是开口的");
    assert_eq!(subs[0].segs.len(), 2);
    assert!(subs[1].closed);
    // 圆从东点起笔，圆心是折线的末点。
    let east = subs[1].start;
    assert!(
        (east.x - 141.0).abs() < 1e-3 && (east.y - 60.0).abs() < 1e-3,
        "{east:?}"
    );
}

#[test]
fn the_paper_holds_every_subpath() {
    // 圆伸到矩形右边 30，图上沿也高 30。
    let fig = ok(TWO);
    let (w, h) = fig.size();
    assert!((w - 90.0).abs() < 1e-3, "宽 {w}");
    assert!((h - 150.0).abs() < 1e-3, "高 {h}");
}

#[test]
fn a_shadow_is_one_copy_of_the_whole_path() {
    let fig = ok(
        "draw paths() | fill('#ff0000') | shadow() { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };",
    );
    assert_eq!(fig.items.len(), 2, "影子垫在下面，一条路径一份");
    let Some(Item::Path { subpaths: copy, .. }) = fig.items.first() else {
        panic!("影子也是一条路径");
    };
    assert_eq!(copy.len(), 2, "影子里仍是两段子路径，一起填一次");
}

#[test]
fn an_arc_comes_out_as_the_quarters_pgf_would_send() {
    // 90° 一段，180° 两段：PGF 按不超过 90° 切（`pgfcorepathconstruct.code.tex:302-330`）。
    let fig = ok(
        "draw paths() | stroke('#ff0000') { draw arc([0, 0]) | r(40) | from(0) | to(90); };",
    );
    assert_eq!(subpaths(&fig)[0].segs.len(), 1);
    let fig = ok(
        "draw paths() | stroke('#ff0000') { draw arc([0, 0]) | r(40) | from(0) | to(180); };",
    );
    assert_eq!(subpaths(&fig)[0].segs.len(), 2);
    // 圆是一整圈：四段。
    let fig = ok("draw paths() | fill('#ff0000') { draw circle([0, 0],40); };");
    assert_eq!(subpaths(&fig)[0].segs.len(), 4);
}

#[test]
fn a_sized_ellipse_can_be_a_subpath() {
    let fig = ok(
        "draw paths() | stroke('#ff0000') { draw ellipse([0, 0]) | size([80, 40]); };",
    );
    let subs = subpaths(&fig);
    assert_eq!(subs.len(), 1);
    assert!(subs[0].closed);
    assert_eq!(subs[0].segs.len(), 4, "椭圆由四段三次曲线组成");
}

#[test]
fn a_rounded_rectangle_can_be_a_subpath() {
    let fig = ok(
        "draw paths() | stroke('#ff0000') { draw rect([0, 0]) | size([80, 40]) | corner(5); };",
    );
    let subs = subpaths(&fig);
    assert_eq!(subs.len(), 1);
    assert!(subs[0].closed);
    assert!(
        subs[0]
            .segs
            .iter()
            .any(|seg| matches!(seg, Seg::Curve { .. }))
    );
}

#[test]
fn a_quarter_is_the_handle_a_rounded_corner_uses() {
    // 一段 90° 的两个控制点各在半轴外 κ·r 处：与椭圆、圆角用的是同一个数。
    let fig = ok("draw paths() | stroke('#ff0000') { draw circle([0, 0],100); };");
    let Some(Seg::Curve { c1, .. }) = subpaths(&fig)[0].segs.first() else {
        panic!("圆是四段三次");
    };
    assert!((c1.x - 100.0).abs() < 1e-2, "{c1:?}");
    assert!((c1.y - 55.23).abs() < 1e-2, "{c1:?}");
}

#[test]
fn a_paths_inside_a_paths_keeps_its_pieces() {
    let fig = ok(
        "draw paths() | fill('#ff0000') { draw paths() { draw rect([0, 0],[60, 120]); } draw circle([60, 120],30); };",
    );
    assert_eq!(subpaths(&fig).len(), 2, "里层那一句的两段直接并进来");
}

#[test]
fn a_closed_line_inside_closes_its_own_run() {
    let fig = ok(
        "draw paths() | fill('#ff0000') { draw line([0, 0],[60, 0],[60, 60]) | close(); draw circle([120, 60],10); };",
    );
    let subs = subpaths(&fig);
    assert!(subs[0].closed, "`close` 只关这一段");
    assert!(subs[1].closed);
}

#[test]
fn keys_inside_are_refused() {
    let msg = err(
        "draw paths() | fill('#ff0000') { draw rect([0, 0],[60, 120]) | fill('#00ff00'); };",
    );
    assert!(msg.contains("styles go on"), "{msg}");
    let msg = err(
        "options() | fill('#00ff00') as @red; draw paths() | fill('#ff0000') { draw rect([0, 0],[60, 120]) | style(@red); };",
    );
    assert!(msg.contains("styles go on"), "{msg}");
}

#[test]
fn a_shape_it_cannot_take_apart_is_refused() {
    let msg = err("draw paths() { draw text([0, 0],\"hi\"); };");
    assert!(
        msg.contains("accepts only shapes that draw one path"),
        "{msg}"
    );
    assert!(
        !msg.contains("contains no drawable path"),
        "一句话说一个错：{msg}"
    );
    let msg = err("draw paths() { draw grid([0, 0],[60, 60],10); };");
    assert!(
        msg.contains("accepts only shapes that draw one path"),
        "{msg}"
    );
}

#[test]
fn the_end_of_a_compound_is_not_one_point() {
    let msg = err("draw paths() | arrow('end') { draw rect([0, 0],[60, 120]); };");
    assert!(msg.contains("`paths` does not support `arrow`"), "{msg}");
}

#[test]
fn teeth_would_run_along_the_jump() {
    let msg = err("draw paths() | zigzag() { draw rect([0, 0],[60, 120]); };");
    assert!(msg.contains("`paths` does not support `zigzag`"), "{msg}");
}

#[test]
fn compound_regions_close_each_subpath_and_keep_holes() {
    let region = "draw paths() | name('p') | stroke('none') | fillrule('evenodd') { draw rect([0,0],[60,120]); draw line([10,10],[20,40],[30,10]); };";
    for clip in [
        "draw group([circle([0,0],80)]) | clip('p');",
        "draw group() | clip('p') {draw circle([0,0],80);}",
    ] {
        let fig = ok(&format!("{region} {clip}"));
        let Some(Item::Clip { region, .. }) = fig.items.last() else {
            panic!()
        };
        let Item::Path { subpaths, style } = region.as_ref() else {
            panic!()
        };
        assert_eq!(subpaths.len(), 2);
        assert!(subpaths.iter().all(|p| p.closed));
        assert_eq!(style.fillrule, helixlang::ir::FillRule::EvenOdd);
    }
    assert!(
        err(&format!("{region} draw line([0,0],[1,1]) | name('p');"))
            .contains("already taken")
    );
    assert!(
        err(&format!("{region} draw circle(on_path('p',0.5),1);")).contains("compound")
    );
    assert!(
        err(&format!(
            "{region} draw point([1,1],'p'); draw group([circle([0,0],2)]) | clip('p');"
        ))
        .contains("both")
    );
}

#[test]
fn an_empty_block_is_refused() {
    for source in ["draw paths() { };", "draw paths() { }"] {
        let msg = err(source);
        assert!(
            msg.contains("`paths` requires at least one path"),
            "{source}: {msg}"
        );
    }
}

#[test]
fn a_turned_group_turns_every_subpath() {
    // 组转 90°：圆心 (60, 120) 落到 (-120, 60)。转过的圆还是那个圆，起笔仍在世界
    // 的东边，所以起点是圆心往右一个半径。
    let fig = ok(
        "draw group() | rotate(90) { draw paths() | fill('#ff0000') { draw circle([60, 120],30); }; };",
    );
    let subs = subpaths(&fig);
    let east = subs[0].start;
    assert!((east.x + 90.0).abs() < 1e-2, "{east:?}");
    assert!((east.y - 60.0).abs() < 1e-2, "{east:?}");
}

#[test]
fn a_path_that_returns_to_its_start_is_not_closed() {
    // 手册第 155 页 `(current subpath start)` 那一例（`pgfmanual-en-tikz-paths.tex:200-211`）：
    // 线走回起点，可是没有 `--cycle`，起点那里是两个端点、不是一个拐角——2mm 的线宽下缺
    // 一个角。这一段起点本来就写在语句里，所以那个名字不收（`DESIGN.md` 的「刻意不跟」）。
    let open = "draw line([0, 0],[60, 0],[60, 60],[0, 60],[0, 0]) | width(12) | stroke('#ffffff');";
    let fig = ok(open);
    let Some(Item::Line { pts, closed, .. }) = fig.items.first() else {
        panic!("折线是一个 Item::Line：{:?}", fig.items.first());
    };
    assert_eq!(pts.len(), 5, "起点写了两次");
    assert!(!closed, "回到起点不等于收口");
    let out = svg::to_svg(&fig);
    assert_eq!(out.matches('Z').count(), 0, "{out}");

    // 写 `close` 才是拐角：四个点，末段由写出端补成 `Z`。
    let shut = "draw line([0, 0],[60, 0],[60, 60],[0, 60]) | width(12) | stroke('#ffffff') | close();";
    let fig = ok(shut);
    let Some(Item::Line { pts, closed, .. }) = fig.items.first() else {
        panic!("折线是一个 Item::Line：{:?}", fig.items.first());
    };
    assert_eq!(pts.len(), 4);
    assert!(*closed, "`close` 补的正是起点那个角");
    let out = svg::to_svg(&fig);
    assert_eq!(out.matches('Z').count(), 1, "{out}");
}

#[test]
fn dash_expansion_requires_one_continuous_subpath() {
    let message = err(
        "draw paths() | dash([20,10]) | dashexpand() { draw line([0,0],[100,0]); draw line([0,20],[150,20]); };",
    );
    assert!(message.contains("dashexpand") && message.contains("subpaths"));
    let message = err(
        "options() | dash([20,10]) | dashexpand() as @expanded; draw paths() | style(@expanded) { draw paths() { draw line([0,0],[100,0]); } draw line([0,20],[150,20]); };",
    );
    assert!(message.contains("dashexpand"));
    ok("draw paths() | dash([20,10]) | dashexpand() { draw line([0,0],[100,0]); };");
}
