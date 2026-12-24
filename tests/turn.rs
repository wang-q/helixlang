//! `draw line(turn(polar(-30,60)));` continues the preceding path along its
//! final tangent, turning clockwise through 30 degrees. Inside a path
//! `turn` uses the incoming segment or the corresponding curve direction.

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

/// 最后一条语句画出来的折线：`turn` 接在它后面，起点就是它的末端往后一步。
fn last_line(fig: &helixlang::Figure) -> &[P] {
    let Some(Item::Line { pts, .. }) = fig.items.last() else {
        panic!("最后一条该是折线：{:?}", fig.items.last());
    };
    pts
}

/// 最后一条语句画出来的三次：四个点，头一个是起点。
fn last_curve(fig: &helixlang::Figure) -> [P; 4] {
    let Some(Item::Curve { p0, c1, c2, p3, .. }) = fig.items.last() else {
        panic!("最后一条该是三次曲线：{:?}", fig.items.last());
    };
    [*p0, *c1, *c2, *p3]
}

fn close(a: P, x: f32, y: f32) -> bool {
    // A `wave` ends with a slope of about 0.1°, so a tenth of a pixel is the
    // honest tolerance for every one of these.
    (a.x - x).abs() < 5e-2 && (a.y - y).abs() < 5e-2
}

fn near(a: P, x: f32, y: f32) {
    assert!(close(a, x, y), "该落在 ({x}, {y})，实际 ({}, {})", a.x, a.y);
}

/// 接上一条直线：`turn 0` 就是沿着它走。
#[test]
fn a_turn_continues_a_straight_line() {
    let fig =
        ok("draw line([0, 0],[100, 0]);\ndraw line(turn(polar(0,50)),[100, 100]);");
    let pts = last_line(&fig);
    assert_eq!(pts.len(), 3, "接上的那一段也画出来：{pts:?}");
    near(pts[0], 100.0, 0.0);
    near(pts[1], 150.0, 0.0);
    near(pts[2], 100.0, 100.0);
}

/// 转一个角度：`turn 90` 从上一笔的朝向往左转。
#[test]
fn a_turn_reads_its_angle_from_the_end_heading() {
    let fig = ok("draw line([0, 0],[100, 0]);\ndraw line(turn(polar(90,40)),[0, 0]);");
    near(last_line(&fig)[1], 100.0, 40.0);
}

/// 接曲线时读的是收尾的切向，不是弦。`bend left=45` 从弦上方 45° 出去，收尾时
/// 从弦下方 45° 进来（`tikzlibrarytopaths.code.tex:252-345`）。
#[test]
fn a_turn_reads_the_heading_a_bend_arrives_with() {
    let fig = ok(
        "draw bend([0, 0],[100, 0]) | angle(45);\ndraw line(turn(polar(0,40)),[0, 0]);",
    );
    let start = last_line(&fig)[1];
    let want = 100.0 + 40.0 * std::f32::consts::FRAC_1_SQRT_2;
    near(start, want, -40.0 * std::f32::consts::FRAC_1_SQRT_2);
}

/// `curve` 的收尾方向朝第二个控制点：控制点在末端正上方，所以它从上方进来、
/// 朝下走。
#[test]
fn a_turn_reads_the_heading_a_curve_arrives_with() {
    let fig = ok(
        "draw curve([0, 100],[0, 100],[100, 100],[100, 0]);\ndraw line(turn(polar(0,20)),[0, 0]);",
    );
    near(last_line(&fig)[1], 100.0, -20.0);
}

/// `arc` 的收尾切向是圆弧在那一点的切线，不是从圆心指出去的那条半径。
#[test]
fn a_turn_reads_the_tangent_of_an_arc() {
    let fig = ok(
        "draw arc([0, 0]) | r(50) | from(0) | to(90);\ndraw line(turn(polar(0,20)),[0, 0]);",
    );
    near(last_line(&fig)[1], -20.0, 50.0);
}

/// 末端是画出来的那个点：线裁到盒子西边，`turn` 就从西边接着走，不从中心。
#[test]
fn a_turn_starts_where_the_stroke_stopped() {
    let fig = ok(
        "draw rect([200, 60],[280, 100]) | name('b');\ndraw line([0, 80],'b');\ndraw line(turn(polar(0,20)),[0, 0]);",
    );
    let pts = last_line(&fig);
    near(pts[0], 200.0, 80.0);
    near(pts[1], 220.0, 80.0);
}

/// 组里的转向跟着组走：上一笔在转过 90° 的组里朝东，换算到纸上朝北，下一笔仍
/// 顺着它走，不再把组的角度加一遍。
#[test]
fn a_turn_in_a_turned_group_follows_the_group() {
    let fig = ok(
        "draw group() | rotate(90) {\n  draw line([0, 0],[10, 0]);\n  draw line(turn(polar(0,20)),[0, 0]);\n}",
    );
    near(last_line(&fig)[1], 0.0, 30.0);
}

/// `wave` 的两头切向留在直弦上（包络在端点斜率为零），所以 `turn 0` 沿着弦走。
#[test]
fn a_turn_after_a_wave_stays_on_the_chord() {
    let fig = ok(
        "draw line([0, 0],[100, 0]) | wave([6, 20]);\ndraw line(turn(polar(0,20)),[0, 0]);",
    );
    near(last_line(&fig)[1], 120.0, 0.0);
}

/// 一列数也能走：`turn 10, 4` 是顺着来向 10、朝左手 4。
#[test]
fn a_turn_step_may_be_a_pair() {
    let fig = ok("draw line([0, 0],[100, 0]);\ndraw line(turn([10, 4]),[0, 0]);");
    near(last_line(&fig)[1], 110.0, 4.0);
}

/// A named `line` starting with `turn` can be measured with `on_path`.
#[test]
fn a_named_line_opening_with_turn_is_walkable() {
    let fig = ok(
        "draw line([0, 0],[100, 0]);\ndraw line(turn(polar(0,20)),[100, 40]) | name('l');\ndraw point(on_path('l',0.5),'m');",
    );
    let Some(place) = fig.names.get("m") else {
        panic!("点了名就该在名字表里：{:?}", fig.names.keys());
    };
    near(place.at(), 114.47, 11.06);
}

/// 闭合的线回到起点，没有末端可接；盒子、网格、文本也一样。每一样都要把这一对
/// 清掉，不能越过它去接更早的那一笔。
#[test]
fn a_statement_without_an_end_cuts_the_chain() {
    for src in [
        "draw line([0, 0],[100, 0]);\ndraw line([0, 0],[40, 40]) | close();\ndraw line(turn(polar(0,20)),[0, 0]);",
        "draw line([0, 0],[100, 0]);\ndraw rect([0, 0],[40, 40]);\ndraw line(turn(polar(0,20)),[0, 0]);",
        "draw line([0, 0],[100, 0]);\ndraw grid([0, 0],[40, 40],20);\ndraw line(turn(polar(0,20)),[0, 0]);",
        "draw line([0, 0],[100, 0]);\ndraw text([10, 10],\"x\");\ndraw line(turn(polar(0,20)),[0, 0]);",
        "draw line([0, 0],[100, 0]);\ndraw point([40, 40],'d') | dot();\ndraw line(turn(polar(0,20)),[0, 0]);",
    ] {
        let message = err(src);
        assert!(message.contains("reads the heading from the end of the previous statement, but there is none"), "{src}\n{message}");
    }
}

/// 什么都不画的语句不清：记一个点、量一个交点、换一层，都不该把上一条路径的
/// 末端弄丢。
#[test]
fn a_statement_that_draws_nothing_keeps_the_end() {
    let fig = ok(
        "draw line([0, 0],[100, 0]);\ndraw point([40, 40],'p');\nlayer 0;\ndraw line(turn(polar(0,20)),[0, 0]);",
    );
    near(last_line(&fig)[1], 120.0, 0.0);
}

/// `clip` 组的两边都清：组里的末端可能落在裁掉的地方，组外的上一笔也接不进
/// 一个只显示一块面的区域。
#[test]
fn a_clip_group_cuts_the_chain_on_both_sides() {
    let message = err(
        "draw rect([0, 0],[100, 100]) | name('hole');\ndraw line([0, 0],[50, 50]);\ndraw group() | clip('hole') { draw line(turn(polar(0,20)),[0, 0]); }",
    );
    assert!(
        message.contains(
            "reads the heading from the end of the previous statement, but there is none"
        ),
        "{message}"
    );

    let message = err(
        "draw rect([0, 0],[100, 100]) | name('hole');\ndraw line([0, 0],[50, 50]);\ndraw group() | clip('hole') { draw line([0, 0],[10, 10]); }\ndraw line(turn(polar(0,20)),[0, 0]);",
    );
    assert!(
        message.contains(
            "reads the heading from the end of the previous statement, but there is none"
        ),
        "{message}"
    );
}

/// `style` can supply the group clip too; the prepass must cut the same chain
/// the writer cuts.
#[test]
fn a_style_clipped_group_cuts_the_chain_on_both_sides() {
    let message = err(
        "draw rect([0, 0],[100, 100]) | name('hole');\nstyle window= options() | clip('hole');\ndraw line([0, 0],[50, 50]);\ndraw group() | style('window') { draw line(turn(polar(0,20)),[0, 0]); }",
    );
    assert!(
        message.contains(
            "reads the heading from the end of the previous statement, but there is none"
        ),
        "{message}"
    );

    let message = err(
        "draw rect([0, 0],[100, 100]) | name('hole');\nstyle window= options() | clip('hole');\ndraw line([0, 0],[50, 50]);\ndraw group() | style('window') { draw line([0, 0],[10, 10]); }\ndraw line(turn(polar(0,20)),[0, 0]);",
    );
    assert!(
        message.contains(
            "reads the heading from the end of the previous statement, but there is none"
        ),
        "{message}"
    );
}

/// 图一开始就 `turn`：没有上一条语句，说出来。
#[test]
fn a_turn_with_nothing_before_it_says_so() {
    let message = err("draw line(turn(polar(0,20)),[0, 0]);");
    assert!(
        message.contains(
            "reads the heading from the end of the previous statement, but there is none"
        ),
        "{message}"
    );
}

/// 同一条 `line` 里的老规矩不变：`turn` 前面只有一个点，仍然没有那一截。
#[test]
fn one_point_inside_the_line_is_not_a_segment() {
    let message = err("draw line([0, 0],turn(polar(0,20)));");
    assert!(message.contains("needs two preceding points"), "{message}");
}

/// An implicit continuation adds an unnumbered vertex. Reject `corner` there.
#[test]
fn a_corner_cannot_count_the_joined_segment() {
    let message = err(
        "draw line([0, 0],[100, 0]);\ndraw line(turn(polar(0,20)),[0, 0]) | corner(6);",
    );
    assert!(
        message.contains("assigns one number to each written vertex"),
        "{message}"
    );
}

/// 别的语句的位置上没有 `turn`。
#[test]
fn only_a_line_can_open_with_a_turn() {
    let message = err("draw circle(turn(polar(0,5)),3);");
    assert!(message.contains("it is allowed only"), "{message}");
}

/// 接上的那一段本身也画：`line` 的起点是上一笔的末端，`turn` 给出的是第二点。
#[test]
fn the_line_begins_where_the_last_one_stopped() {
    let fig = ok("draw line([0, 0],[100, 0]);\ndraw line(turn(polar(0,50)),[0, 0]);");
    let pts = last_line(&fig);
    assert_eq!(pts.len(), 3, "{pts:?}");
    near(pts[0], 100.0, 0.0);
    near(pts[1], 150.0, 0.0);
}

/// 只写一个 `turn` 的 `line` 也是一段：它从上一笔的末端走到那个点，就此收笔——
/// 手册的 `\draw … -- ([turn]0:1cm);` 就是这个形状。
#[test]
fn a_turn_may_be_the_whole_line() {
    let fig = ok("draw line([0, 0],[100, 0]);\ndraw line(turn(polar(0,20)));");
    let pts = last_line(&fig);
    assert_eq!(pts.len(), 2, "{pts:?}");
    near(pts[0], 100.0, 0.0);
    near(pts[1], 120.0, 0.0);
}

/// 一条真的用得上它的图：三步折线，第二步以 `turn` 开头，第三步接着第二步。
#[test]
fn a_zigzag_written_with_turns_between_statements() {
    let fig = ok("draw line([0, 0],[100, 0]);
 draw line(turn(polar(90,40)),[100, 80]);
 draw line(turn(polar(0,40)),[0, 0]);");
    let start = last_line(&fig)[1];
    // 第一笔朝东，第二笔往左转 90° 走到 (100, 80)，第三笔接着往北再走 40。
    near(start, 100.0, 120.0);
    assert_eq!(fig.items.len(), 3, "{:?}", fig.items.len());
}

/// `curve` 的控制点里能写 `turn`：手册第 148 页那条钩子
/// （`\draw (0.5,0.5) -| (2,1) -- ([turn]1,1) .. controls ([turn]0:1cm) ..
/// ([turn]-90:1cm)`）。折线走上去，控制点顺着来向出去 1cm、终点再转 −90° 回来，
/// 曲线因此在顶上勾一个弯，收在来向的右手边。
#[test]
fn a_control_point_turns_against_the_stroke_that_arrives() {
    let fig = ok("draw line([30, 30],[120, 30],[120, 60],turn([60, 60]));
 draw curve([60, 120],turn(polar(0,60)),turn(polar(0,60)),turn(polar(-90,60)));");
    let [p0, c1, c2, p3] = last_curve(&fig);
    let reach = 60.0 * std::f32::consts::FRAC_1_SQRT_2;
    near(p0, 60.0, 120.0);
    near(c1, 60.0 - reach, 120.0 + reach);
    near(c2, c1.x, c1.y);
    near(p3, 60.0 + reach, 120.0 + reach);
}

/// 三个控制点读的是同一截：第二个写同样的 `turn` 落回第一个上，不按"上一段"再转
/// 一次——TikZ 也是把这一段的三个坐标都读完才落进路径。
#[test]
fn every_control_of_one_cubic_turns_in_the_same_frame() {
    let fig = ok("draw line([0, 0],[100, 0]);
 draw curve([100, 0],turn(polar(0,20)),turn(polar(0,20)),turn(polar(90,20)));");
    let [p0, c1, c2, p3] = last_curve(&fig);
    near(p0, 100.0, 0.0);
    near(c1, 120.0, 0.0);
    near(c2, 120.0, 0.0);
    near(p3, 100.0, 20.0);
}

/// 接成一条的两段：第二段读的是第一段末两点连的弦（末控制点到端点），与 TikZ
/// 读路径上最后两个点一样。
#[test]
fn a_later_cubic_turns_against_the_chord_of_the_one_before() {
    let fig = ok("draw line([0, 0],[100, 0]);
 draw curve([100, 0],[100, 0],[60, 60],[200, 0],turn(polar(90,20)),[0, 0],[200, 100]);");
    let Some(Item::Path { subpaths, .. }) = fig.items.last() else {
        panic!("两段接成一条路径：{:?}", fig.items.last());
    };
    let Some(Seg::Curve { c1, .. }) = subpaths[0].segs.get(1) else {
        panic!("第二段该是三次：{:?}", subpaths[0].segs);
    };
    // 第一段收在 (200, 0)、末控制点是 (60, 60)，弦朝东南；转 90° 之后那一点落在
    // 起点的东北侧。
    let len = (140.0f32).hypot(60.0);
    near(*c1, 200.0 + 20.0 * 60.0 / len, 20.0 * 140.0 / len);
}

/// 组里的转向照旧只加一遍：组转过 90°，上一笔在纸上朝北，控制点也朝北。
#[test]
fn a_curve_turn_in_a_turned_group_is_not_doubled() {
    let fig = ok("draw group() | rotate(90) {
  draw line([0, 0],[100, 0]);
 draw curve([100, 0],turn(polar(0,20)),turn(polar(0,20)),turn(polar(90,20)));
}");
    let [p0, c1, _, p3] = last_curve(&fig);
    near(p0, 0.0, 100.0);
    near(c1, 0.0, 120.0);
    near(p3, -20.0, 100.0);
}

/// `curve` 的第一个点是一个地方：`turn` 只写在控制点上。
#[test]
fn a_curve_cannot_open_with_a_turn() {
    let message = err(
        "draw line([0, 0],[100, 0]);\ndraw curve(turn(polar(0,20)),[0, 0],[0, 0],[0, 0]);",
    );
    assert!(
        message.contains("The first point of `curve` is a place"),
        "{message}"
    );
}

/// `bend` 仍不收：它的两端就是一条曲线的两个头，没有第三个位置可挂 `turn`。
#[test]
fn a_bend_takes_no_turn() {
    let message =
        err("draw line([0, 0],[100, 0]);\ndraw bend(turn(polar(0,20)),[100, 0]);");
    assert!(message.contains("it is allowed only"), "{message}");
}

/// 写了名字的 `curve` 也能以 `turn` 收尾，路径表量得到它。
#[test]
fn a_named_curve_with_turns_is_walkable() {
    let fig = ok("draw line([0, 0],[100, 0]);
 draw curve([100, 0],turn(polar(0,20)),turn(polar(0,20)),turn(polar(90,20))) | name('c');
 draw point(on_path('c',0.5),'m');");
    let Some(place) = fig.names.get("m") else {
        panic!("点了名就该在名字表里：{:?}", fig.names.keys());
    };
    // 控制的字在两端各是 (100, 0) 与 (100, 20)，控制点都甩到东边；按弧长走到
    // 一半时它在 (113.47, 5.74)——路径表量的是画出来的那一截，不是两端的弦。
    near(place.at(), 113.47, 5.74);
}

#[test]
fn a_turn_uses_the_path_before_teeth_arrow_cuts_and_shadows() {
    let plain = ok("draw line([0,0],[100,20]); draw line(turn(polar(0,20)),[0,0]);");
    for options in [
        "| arrow('end')",
        "| zigzag()",
        "| shadow()",
        "| zigzag() | arrow('end') | shadow()",
    ] {
        let decorated = ok(&format!(
            "draw line([0,0],[100,20]) {options}; draw line(turn(polar(0,20)),[0,0]);"
        ));
        assert_eq!(last_line(&decorated), last_line(&plain), "{options}");
    }
}

#[test]
fn a_turn_refuses_a_negative_radius_like_any_polar() {
    let message =
        err("draw line([0, 0],[100, 0]);\ndraw line(turn(polar(0,-20)),[0, 100]);");
    assert!(
        message.contains("Polar radius cannot be negative"),
        "{message}"
    );
}

#[test]
fn implicit_arc_centers_match_explicit_centers_in_transformed_groups() {
    for scale in [2, -2] {
        let implicit = ok(&format!(
            "draw group() | at([100,40]) | rotate(90) | scale({scale}) {{ draw line([0,0],[100,0]); draw arc() | r(20) | from(0) | to(90) | name('edge'); }}"
        ));
        let explicit = ok(&format!(
            "draw group() | at([100,40]) | rotate(90) | scale({scale}) {{ draw line([0,0],[100,0]); draw arc([80,0]) | r(20) | from(0) | to(90) | name('edge'); }}"
        ));
        assert_eq!(
            helixlang::svg::to_svg(&implicit),
            helixlang::svg::to_svg(&explicit)
        );
    }
    for previous in ["draw spline([0,0],[100,0]);", "draw brace([0,0],[100,0]);"] {
        ok(&format!(
            "{previous} draw arc() | r(20) | from(0) | to(90);"
        ));
    }
}
