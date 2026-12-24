//! Anchor separation with `outersep` and independent lower bounds on both dimensions.
//!
//! TikZ 的 `outer sep` 默认是半个线宽，并且**不**改画出来的路径：PGF 把这两个数分开
//! 存——锚点拿的是加了 `outer sep` 的边，背景路径再把它减回去（`pgfmoduleshapes.code.tex:930-1010`、
//! `:1098-1102`）。这里默认是 `0`，要那半个线宽就写出来。这些测试守的是这一对：
//! 锚点动、画出来的墨不动。
//!
//! A scalar minimum covers both axes. A pair can leave either axis unconstrained.
//! A height floor must preserve a text-sized width.

use helixlang::{Item, P, Place, compile};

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

/// A named shape's corner, as a coordinate asks for it.
fn at(fig: &helixlang::Figure, name: &str, word: &str) -> P {
    match fig.names.get(name) {
        Some(Place::Shape(s)) => s
            .anchor(word)
            .unwrap_or_else(|| panic!("`{word}` 不是锚点")),
        other => panic!("`{name}` 应该是一个形状，实际是 {other:?}"),
    }
}

/// The one box drawn in the figure.
fn box_of(fig: &helixlang::Figure) -> (P, P) {
    let Some(Item::Rect { min, max, .. }) = fig
        .items
        .iter()
        .rev()
        .find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("图里应该有一条 Item::Rect");
    };
    (*min, *max)
}

/// Without `outersep` the anchors lie on the border.
#[test]
fn without_the_key_the_anchors_sit_on_the_border() {
    let fig = ok("draw rect([60, 60]) | size([80, 40]) | name('a');");
    assert!((at(&fig, "a", "east").x - 100.0).abs() < 1e-4);
    assert!((at(&fig, "a", "north").y - 80.0).abs() < 1e-4);
    assert!((at(&fig, "a", "center").x - 60.0).abs() < 1e-4);
}

/// `outersep` moves edge and corner anchors outward, leaving the center in place.
#[test]
fn the_separation_moves_every_anchor_out_and_leaves_the_centre() {
    let fig = ok("draw rect([60, 60]) | size([80, 40]) | outersep(4) | name('a');");
    assert!((at(&fig, "a", "east").x - 104.0).abs() < 1e-4);
    assert!((at(&fig, "a", "west").x - 16.0).abs() < 1e-4);
    assert!((at(&fig, "a", "north").y - 84.0).abs() < 1e-4);
    assert!((at(&fig, "a", "south").y - 36.0).abs() < 1e-4);
    let ne = at(&fig, "a", "north_east");
    assert!(
        (ne.x - 104.0).abs() < 1e-4 && (ne.y - 84.0).abs() < 1e-4,
        "{ne:?}"
    );
    let c = at(&fig, "a", "center");
    assert!(
        (c.x - 60.0).abs() < 1e-4 && (c.y - 60.0).abs() < 1e-4,
        "{c:?}"
    );
}

/// 画出来的框一个像素也不动：分开的是锚点，不是墨（PGF 把背景路径减回去）。
#[test]
fn the_drawn_box_stays_where_it_was_written() {
    let fig = ok("draw rect([60, 60]) | size([80, 40]) | outersep(4) | name('a');");
    let (min, max) = box_of(&fig);
    assert!(
        (min.x - 20.0).abs() < 1e-4 && (max.x - 100.0).abs() < 1e-4,
        "{min:?} {max:?}"
    );
    assert!(
        (min.y - 40.0).abs() < 1e-4 && (max.y - 80.0).abs() < 1e-4,
        "{min:?} {max:?}"
    );
}

/// 一条走到形状上的线停在加了 separation 的那条边上。
#[test]
fn a_line_stops_at_the_separated_border() {
    let fig = ok(
        "draw rect([60, 60]) | size([80, 40]) | outersep(4) | name('a');\ndraw line([200, 60],'a');",
    );
    let Some(Item::Line { pts, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("图里应该有一条 Item::Line");
    };
    let end = pts[pts.len() - 1];
    assert!((end.x - 104.0).abs() < 1e-4, "{end:?}");
    assert!((end.y - 60.0).abs() < 1e-4, "{end:?}");
}

/// `anchor("a",0)` and `anchor("a","east")` reach the same side.
#[test]
fn an_angle_reads_the_same_border() {
    let fig = ok("draw rect([60, 60]) | size([80, 40]) | outersep(4) | name('a');");
    let zero = at(&fig, "a", "0");
    assert!(
        (zero.x - 104.0).abs() < 1e-4 && (zero.y - 60.0).abs() < 1e-4,
        "{zero:?}"
    );
}

/// `fit` 围的是锚点所在的那条边，所以它也往外长了一圈。
#[test]
fn fit_wraps_the_separated_border() {
    let fig = ok(
        "draw rect([60, 60]) | size([80, 40]) | outersep(4) | name('a');\ndraw rect('a') | fit();",
    );
    let (min, max) = box_of(&fig);
    assert!(
        (min.x - 16.0).abs() < 1e-4 && (max.x - 104.0).abs() < 1e-4,
        "{min:?} {max:?}"
    );
}

/// 圆只有一个半径：加了多少，九个方位就都多多少，画的圆不变。
#[test]
fn a_circle_keeps_one_radius() {
    let fig = ok("draw circle([100, 100],20) | outersep(5) | name('c');");
    let east = at(&fig, "c", "east");
    assert!((east.x - 125.0).abs() < 1e-4, "{east:?}");
    let Some(Item::Circle { r, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Circle { .. }))
    else {
        panic!("图里应该有一个圆");
    };
    assert!((r - 20.0).abs() < 1e-4, "{r}");
}

/// `outersep` stays constant under the group's `scale`.
#[test]
fn the_separation_does_not_scale_with_the_group() {
    let fig = ok(
        "draw group() | scale(2) {\ndraw rect([60, 60]) | size([80, 40]) | outersep(4) | name('a');\n}",
    );
    let east = at(&fig, "a", "east");
    // The box is twice as far out (120 ± 80); the separation stays 4, not 8.
    assert!((east.x - 204.0).abs() < 1e-3, "{east:?}");
}

/// 负数把边框往里收，锚点就落在路径没有的地方：报错。
#[test]
fn a_negative_separation_is_refused() {
    let msg = err("draw rect([60, 60]) | size([80, 40]) | outersep(-2);");
    assert!(msg.contains("cannot be negative"), "{msg}");
}

#[test]
fn auto_uses_half_the_final_stroke_width_in_world_space() {
    for (ink, expected) in [
        ("| stroke('text') | width(8)", 204.),
        ("| fill('text') | width(8)", 200.),
        ("| stroke('none')", 200.),
    ] {
        let fig = ok(&format!(
            "draw group() | scale(2) {{ draw rect([60,60]) | size([80,40]) | outersep('auto') | name('a') {ink}; }}"
        ));
        assert!((at(&fig, "a", "east").x - expected).abs() < 0.001);
    }
}

/// 一个词不是数也不是 `auto`：报错，不静默当零。
#[test]
fn a_word_that_is_not_a_number_is_refused() {
    let msg = err("draw rect([60, 60]) | size([80, 40]) | outersep('wide');");
    assert!(msg.contains("outersep"), "{msg}");
}

/// A height floor adds equal space above and below the text and preserves its width.
#[test]
fn a_height_floor_only_changes_the_height() {
    let tall = ok("draw rect([60, 60]) | text(\"1cm\") | minimum([0,60]);");
    let plain = ok("draw rect([60, 60]) | text(\"1cm\");");
    let (tmin, tmax) = box_of(&tall);
    let (pmin, pmax) = box_of(&plain);
    assert!((tmax.y - tmin.y - 60.0).abs() < 1e-4, "{tmin:?} {tmax:?}");
    assert!((tmax.x - tmin.x - (pmax.x - pmin.x)).abs() < 1e-4);
    assert!((pmax.y - pmin.y - 20.4).abs() < 1e-3, "{pmin:?} {pmax:?}");
}

/// A width floor preserves the height of the text.
#[test]
fn a_width_floor_only_changes_the_width() {
    let wide = ok("draw rect([60, 60]) | text(\"a\") | minimum([80,0]);");
    let (min, max) = box_of(&wide);
    assert!((max.x - min.x - 80.0).abs() < 1e-4, "{min:?} {max:?}");
    assert!((max.y - min.y - 20.4).abs() < 1e-3, "{min:?} {max:?}");
}

/// `minimum` applies to both dimensions. Use the larger applicable floor on each axis.
#[test]
fn min_still_holds_both_sides() {
    let fig = ok("draw rect([60, 60]) | text(\"a\") | minimum(40);");
    let (min, max) = box_of(&fig);
    assert!((max.x - min.x - 40.0).abs() < 1e-4 && (max.y - min.y - 40.0).abs() < 1e-4);

    let taller = ok("draw rect([60, 60]) | text(\"a\") | minimum([40,70]);");
    let (min, max) = box_of(&taller);
    assert!((max.y - min.y - 70.0).abs() < 1e-4, "{min:?} {max:?}");
    assert!((max.x - min.x - 40.0).abs() < 1e-4, "{min:?} {max:?}");
}

/// A fixed `size` leaves no role for a text-based minimum.
#[test]
fn a_floor_with_a_written_size_is_refused() {
    let msg = err("draw rect([60, 60]) | size([80, 40]) | minimum([0,60]);");
    assert!(msg.contains("`size`"), "{msg}");
}

/// 没有字就没有可托的东西：框的尺寸要写下来。
#[test]
fn a_floor_without_words_is_refused() {
    let msg = err("draw rect([60, 60],[100, 80]) | minimum([0,60]);");
    assert!(msg.contains("`minimum`"), "{msg}");
}

/// 手册第 229 页那张图：三个框（填色的、描边的、放大一倍的）各挂一支箭头，
/// 锚点落在半个线宽的地方，所以只有描边的那一支是齐的。
#[test]
fn the_manual_picture_of_the_outer_separation() {
    let src = "draw rect([0, 0],[300, 220]) | fill('bg');
 draw rect([60, 170]) | text(\"filled\") | fill('#e8e070') | outersep(2.5) | name('f');
 draw rect([215, 170]) | text(\"drawn\") | width(5) | stroke('text') | outersep(2.5) | name('d');
 draw rect([120, 45]) | size([140, 62]) | text(\"scaled\") | font(22) | width(5) | stroke('text') | outersep(5) | name('s');
 draw line([120, 110],'f') | arrow(\"-to\") | width(5);
 draw line([120, 110],'d') | arrow(\"-to\") | width(5);
 draw line([120, 110],'s') | arrow(\"-to\") | width(5);";
    let fig = ok(src);
    // 三个框画出来的大小与写下的相同，只有锚点在外头。
    let boxes: Vec<(P, P)> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Rect { min, max, .. } => Some((*min, *max)),
            _ => None,
        })
        .collect();
    let (fmin, fmax) = boxes[1];
    assert!((fmax.y - fmin.y - 20.4).abs() < 1e-3, "{fmin:?} {fmax:?}");
    // 填色的框没有描边，它的东边仍比墨多出 2.5。
    assert!((at(&fig, "f", "east").x - (fmax.x + 2.5)).abs() < 1e-4);
    // 放大那一个的两半轴各 70/31，加了 5。
    assert!((at(&fig, "s", "north").y - (45.0 + 31.0 + 5.0)).abs() < 1e-4);
}

#[test]
fn auto_reads_styles_and_local_overrides_before_drawing() {
    let fig = ok(
        "options() | stroke('text') | width(8) | outersep('auto') as @edge;
        draw line(anchor('a','east'),anchor('b','west'));
        draw circle([0,0],10) | name('a') | style(@edge);
        draw ellipse([100,0]) | size([40,30]) | name('b') | style(@edge) | width(6);",
    );
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!()
    };
    assert_eq!(pts[0].x, 14.);
    assert_eq!(pts[1].x, 77.);
}
