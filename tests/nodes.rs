//! A shape and the words it holds (`docs/DESIGN.md`).
//!
//! TikZ's node is one object: the shape is sized from its text plus `inner sep`,
//! and moving the text moves nothing else because there is nothing else. A box
//! whose size is written by hand and a string dropped at its centre is two
//! things, and the second one can overflow the first.
//!
//! The keepers of this file are the edges of that: `inset` reaches all four
//! sides, `circle` takes the half diagonal (PGF's rule, so the rim clears the
//! corners of the text), a written `size`/`r` stays exact and says what does
//! not fit, and a node is not something `scale` may stretch — the frame is
//! geometry but the words are type, and type does not scale.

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

/// The one axis-aligned box in the figure.
fn rect(fig: &helixlang::Figure) -> (P, P) {
    let Some(Item::Rect { min, max, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Rect { .. }))
    else {
        panic!("图里应该有一条 Item::Rect");
    };
    (*min, *max)
}

fn size(fig: &helixlang::Figure) -> (f32, f32) {
    let (min, max) = rect(fig);
    (max.x - min.x, max.y - min.y)
}

fn circle(fig: &helixlang::Figure) -> (P, f32) {
    let Some(Item::Circle { center, r, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Circle { .. }))
    else {
        panic!("图里应该有一条 Item::Circle");
    };
    (*center, *r)
}

#[test]
fn a_box_grows_with_its_words() {
    let one = size(&ok("draw rect([0, 0], text=\"a\", inset=0);\n"));
    let many = size(&ok("draw rect([0, 0], text=\"aaaaaaaa\", inset=0);\n"));
    assert!(many.0 > one.0, "八个字母要比一个宽：{many:?} vs {one:?}");
    let big = size(&ok("draw rect([0, 0], text=\"a\", font=24, inset=0);\n"));
    assert!(big.1 > one.1, "字大了盒子要高：{big:?} vs {one:?}");
}

#[test]
fn inset_reaches_all_four_sides() {
    let tight = size(&ok("draw rect([0, 0], text=\"ab\", inset=0);\n"));
    let loose = size(&ok("draw rect([0, 0], text=\"ab\", inset=10);\n"));
    assert!((loose.0 - tight.0 - 20.0).abs() < 1e-3, "左右各 10");
    assert!((loose.1 - tight.1 - 20.0).abs() < 1e-3, "上下各 10");
}

/// PGF's `circle` radius is the length of the vector from the centre of the text
/// box to its corner, plus `inner sep` on each axis — not half the width, which
/// would cut the corners off a wide word.
#[test]
fn a_circle_takes_the_half_diagonal() {
    let fig = ok(
        "draw rect([0, 0], math=\"p_2\", inset=0);\ndraw circle([100, 0], math=\"p_2\", inset=0);\n",
    );
    let (w, h) = size(&fig);
    let (center, r) = circle(&fig);
    let want = (w * w + h * h).sqrt() / 2.0;
    assert!((r - want).abs() < 1e-3, "半径应是半对角线 {want}，实际 {r}");
    assert!((center.x - 100.0).abs() < 1e-3, "圆心就是那个点");
}

#[test]
fn the_label_sits_in_the_middle_of_the_box() {
    let fig = ok("draw rect([100, 100], text=\"hi\", inset=6);\n");
    let (min, max) = rect(&fig);
    let Some(Item::Text { pos, anchor, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Text { .. }))
    else {
        panic!("字应当跟在这一条之后");
    };
    assert_eq!(*anchor, helixlang::Anchor::Center);
    assert!((pos.x - (min.x + max.x) / 2.0).abs() < 1e-3, "横向居中");
    assert!(
        pos.y > min.y && pos.y < max.y,
        "基线落在盒子里：{} 不在 {}…{}",
        pos.y,
        min.y,
        max.y
    );
}

#[test]
fn a_written_size_stays_exact_and_says_what_does_not_fit() {
    let fig = ok("draw rect([0, 0], size=[200, 60], text=\"hi\");\n");
    let (w, h) = size(&fig);
    assert!(
        (w - 200.0).abs() < 1e-3 && (h - 60.0).abs() < 1e-3,
        "{w}×{h}"
    );
    let message = err("draw rect([0, 0], size=[10, 10], text=\"much too wide\");\n");
    assert!(
        message.contains("The text does not fit in a 10×10 box")
            && message.contains("`size`"),
        "要说清差多少：{message}"
    );
}

#[test]
fn a_written_radius_stays_exact_and_says_what_does_not_fit() {
    let fig = ok("draw circle([0, 0],40, math=\"p_1\");\n");
    let (_, r) = circle(&fig);
    assert!((r - 40.0).abs() < 1e-3, "写死的半径就是半径：{r}");
    let message = err("draw circle([0, 0],3, math=\"p_1\");\n");
    assert!(
        message.contains("The text does not fit in a circle of radius 3")
            && message.contains("`r`"),
        "要说清差多少：{message}"
    );
}

#[test]
fn a_circle_does_not_take_an_anchor_key() {
    let message = err("draw circle([0, 0],40, anchor='north');\n");
    assert!(
        message.contains("`circle` hangs by its center"),
        "圆的坐标就是圆心：{message}"
    );
}

#[test]
fn a_fitted_box_cannot_hold_words() {
    let message = err(
        "draw rect([0, 0],[40, 40], name='a');\ndraw rect('a', fit=true, text=\"no\");\n",
    );
    assert!(
        message.contains("A `fit` box derives its size"),
        "`fit` 与字只能选一个：{message}"
    );
}

#[test]
fn words_come_in_one_kind() {
    let message = err("draw rect([0, 0], text=\"a\", math=\"b\");\n");
    assert!(
        message.contains("cannot both be written"),
        "一个形状只装一段字：{message}"
    );
}

#[test]
fn shape_words_require_a_colour() {
    let message = err("draw rect([0, 0], text=\"x\", color='none');\n");
    assert!(message.contains("Text needs a color"), "{message}");

    let message =
        err("draw circle([0, 0], text=\"x\", split=text(\"y\", color='none'));\n");
    assert!(message.contains("Text needs a color"), "{message}");
}

/// The frame's height is one run's ascent and descent, plus one line gap for
/// every break. A `\n` written in a shape's `text` is set the way a `text`
/// statement sets it: the same two characters, the same 1.2 em between
/// baselines — so the box and the words keep agreeing about how tall they are.
#[test]
fn a_box_grows_by_one_line_gap_for_each_break() {
    let one = size(&ok("draw rect([0, 0], text=\"ab\", inset=0);\n"));
    let two = size(&ok("draw rect([0, 0], text=\"ab\\ncd\", inset=0);\n"));
    assert!(
        (two.1 - one.1 - 14.4).abs() < 1e-3,
        "12 号字的行距是 14.4：{} + 14.4 应当等于 {}",
        one.1,
        two.1
    );
    assert!((two.0 - one.0).abs() < 1e-3, "两行一般宽，框一般宽");
}

/// The extra height goes above and below in equal halves: the block is centred
/// on the shape, so with two lines the first sits half a gap above where a
/// lone line sat and the last half a gap below it, and the frame grows by one
/// whole gap. (The first cut of this added the gap on one side only, and the
/// block hung out of the bottom of the box.)
#[test]
fn a_block_straddles_the_line_a_lone_label_sat_on() {
    let one = ok("draw rect([100, 100], text=\"ab\", inset=4);\n");
    let two = ok("draw rect([100, 100], text=\"ab\\ncd\", inset=4);\n");
    let (lone_min, lone_max) = rect(&one);
    let (block_min, block_max) = rect(&two);
    let baselines = |fig: &helixlang::Figure| -> Vec<f32> {
        fig.items
            .iter()
            .filter_map(|i| match i {
                Item::Text { pos, .. } => Some(pos.y),
                _ => None,
            })
            .collect()
    };
    let one_line = baselines(&one);
    let two_lines = baselines(&two);
    assert_eq!((one_line.len(), two_lines.len()), (1, 2));
    assert!(
        (two_lines[0] - one_line[0] - 7.2).abs() < 1e-3
            && (one_line[0] - two_lines[1] - 7.2).abs() < 1e-3,
        "两条基线对称地跨过原来那一条：{:?} vs {}",
        two_lines,
        one_line[0]
    );
    assert!(
        (two_lines[0] - two_lines[1] - 14.4).abs() < 1e-3,
        "两条基线隔一个行距：{:?}",
        two_lines
    );
    assert!(
        ((block_max.y - block_min.y) - (lone_max.y - lone_min.y) - 14.4).abs() < 1e-3,
        "框长高的正是这一个行距"
    );
    assert!(two_lines[1] > block_min.y, "末行仍在框里：{}", two_lines[1]);
}

/// `align` says which edge of the ink box the lines stand on. The block itself
/// stays centred in the shape: the frame is the shape's, the edge is the text's.
#[test]
fn align_puts_the_short_line_on_the_edge_it_names() {
    let lines = |src: &str| -> Vec<(f32, helixlang::Anchor)> {
        let fig = ok(src);
        let (min, max) = rect(&fig);
        let mut out: Vec<(f32, helixlang::Anchor)> = fig
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Text { pos, anchor, .. } => Some((pos.x, *anchor)),
                _ => None,
            })
            .collect();
        assert_eq!(out.len(), 2, "两行两条字");
        out.push((min.x + 4.0, helixlang::Anchor::Center));
        out.push((max.x - 4.0, helixlang::Anchor::Center));
        out
    };
    let centred = lines("draw rect([100, 100], text=\"wide\\ns\", inset=4);\n");
    assert!(
        centred[0].0 == centred[1].0 && centred[0].1 == helixlang::Anchor::Center,
        "默认中正：{:?}",
        &centred[..2]
    );
    let left =
        lines("draw rect([100, 100], text=\"wide\\ns\", align='left', inset=4);\n");
    assert!(
        left[0].0 == left[2].0 && left[1].0 == left[2].0,
        "两条都贴框的左内边：{:?}",
        &left[..3]
    );
    assert_eq!(left[0].1, helixlang::Anchor::West);
    let right =
        lines("draw rect([100, 100], text=\"wide\\ns\", align='right', inset=4);\n");
    assert!(
        right[0].0 == right[3].0 && right[1].0 == right[3].0,
        "两条都贴框的右内边：{:?}",
        &right[..4]
    );
    assert_eq!(right[1].1, helixlang::Anchor::East);
}

/// A turned shape carries its block round in one piece. Turning each line about
/// its own anchor would keep the two baselines level and slant the block; what
/// a reader of a turned node expects is the block as a whole, rotated.
#[test]
fn a_turned_block_turns_as_one_piece() {
    let fig = ok("draw rect([100, 100], size=[90, 50], text=\"ab\\ncd\", rotate=90);\n");
    let baselines: Vec<P> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { pos, .. } => Some(*pos),
            _ => None,
        })
        .collect();
    assert_eq!(baselines.len(), 2);
    let d = P::new(
        baselines[1].x - baselines[0].x,
        baselines[1].y - baselines[0].y,
    );
    assert!(
        (d.x - 14.4).abs() < 1e-3 && d.y.abs() < 1e-3,
        "转 90° 后第二个基线在右边一个行距：{d:?}"
    );
}

#[test]
fn align_takes_three_words_and_says_so() {
    let message = err("draw rect([0, 0], text=\"a\", align='middle');\n");
    assert!(message.contains("`align` accepts"), "{message}");
    let message = err("draw circle([0, 0], math=\"p\", align='left');\n");
    assert!(
        message.contains("a formula is one line"),
        "对齐是给分行的字：{message}"
    );
}

#[test]
fn inset_without_words_is_a_typo() {
    let message = err("draw rect([0, 0],[40, 40], inset=4);\n");
    assert!(
        message.contains("contains no text"),
        "`inset` 是字到边框的距离：{message}"
    );
}

#[test]
fn scaled_shapes_keep_content_in_canvas_units() {
    let f = ok("draw point(anchor('a','east'),'before');
        draw group(scale=2) {
            draw rect([60,60],size=[80,40],text='A',name='a',outersep=4);
            draw ellipse([0,0],size=[60,40],math='x');
            draw circle([10,5],r=20,text='hi');
        }");
    assert_eq!(size(&f), (160., 80.));
    assert_eq!(f.names["before"].at(), P::new(204., 120.));
    assert_eq!(circle(&f), (P::new(20., 10.), 40.));
    assert!(matches!(f.items[1], Item::Text { size: 12., .. }));
    assert!(matches!(
        f.items[2],
        Item::Ellipse {
            rx: 60.,
            ry: 40.,
            ..
        }
    ));
    assert!(matches!(f.items[3], Item::Math { size: 12., .. }));
    assert!(matches!(f.items[5], Item::Text { size: 12., .. }));
}

#[test]
fn automatic_nodes_keep_their_content_size_in_both_directions() {
    for node in [
        "rect([0,0],text='Node',inset=5)",
        "rect([0,0],text='ab cd',cut='bold',textwidth=22,align='center')",
        "rect([0,0],shape='diamond',text='XY')",
        "ellipse([0,0],math='x^2')",
        "circle([0,0],text='Hi',split=text('below'))",
    ] {
        let plain = ok(&format!("draw {node};"));
        for factor in [0.5, 2.] {
            let scaled = ok(&format!("draw group(scale={factor}) {{ draw {node}; }}"));
            assert_eq!(
                helixlang::svg::to_svg(&plain),
                helixlang::svg::to_svg(&scaled),
                "{node}"
            );
        }
    }
    let f = ok("draw group(scale=2) {draw rect([0,0],text='A',min=[30,20]);}");
    assert_eq!(size(&f), (60., 40.));
}

#[test]
fn a_scaled_baseline_tracks_upright_text_even_under_negative_scale() {
    for factor in [0.5, -2., 3.] {
        let f = ok(&format!(
            "draw group(scale={factor}) {{
            draw rect([10,15],text='A',font=18,anchor='base',name='n');
        }}
        draw point(anchor('n','base'),'b');
        draw point(anchor('n','mid'),'m');"
        ));
        let Item::Text { pos, rotate, .. } = f.items[1] else {
            unreachable!()
        };
        assert!((pos.y - 15. * factor).abs() < 0.001 && rotate == 0.);
        assert!((f.names["b"].at().y - pos.y).abs() < 0.001);
        assert!((f.names["m"].at().y - pos.y - 9. * f.font.x_height()).abs() < 0.001);
    }
    let turned = ok("draw group(scale=2,rotate=90) {
            draw rect([10,20],text='ab',anchor='base',name='n');
        }
        draw point(anchor('n','base'),'b');");
    assert_eq!(turned.names["b"].at(), P::new(-40., 20.));
    assert!(matches!(
        turned.items[1],
        Item::Text {
            rotate: 90.,
            size: 12.,
            ..
        }
    ));
}

#[test]
fn explicit_node_size_is_checked_after_scaling() {
    ok("draw group(scale=4) { draw rect([0,0],size=[8,6],text='x'); }");
    for node in [
        "rect([0,0],size=[30,30],text='x')",
        "ellipse([0,0],size=[40,40],math='x')",
        "circle([0,0],r=20,text='A')",
    ] {
        let message = err(&format!("draw group(scale=0.25) {{draw {node};}}"));
        assert!(message.contains("does not fit"), "{message}");
    }
}

#[test]
fn nested_scales_can_cancel_for_a_shape_with_content() {
    let nested = ok("draw group(scale=2) {
        draw group(scale=0.5) { draw rect([0,0], size=[60,40], text='hi'); }
    }");
    assert_eq!(size(&nested), (60., 40.));
    assert!(matches!(nested.items[1], Item::Text { size: 12., .. }));
}

/// The collect pass sizes a named shape before the writer runs, so it has to
/// measure the words too — otherwise `anchor("p","east")` would point somewhere the circle
/// is not.
#[test]
fn a_named_node_puts_its_anchors_where_it_is_drawn() {
    let fig = ok("draw circle([100, 100], math=\"p_1\", name='p');\n");
    let (_, r) = circle(&fig);
    let Some(Place::Shape(shape)) = fig.names.get("p") else {
        panic!("`p` 应当是一个形状");
    };
    assert!(
        (shape.u.0 - r).abs() < 1e-3 && shape.u.1.abs() < 1e-3,
        "`east` 落在圆周上：u = {:?}，半径 {r}",
        shape.u
    );
    assert!((shape.v.1 - r).abs() < 1e-3, "`north` 也落在圆周上");
}

/// 圆的角上方位落在弧上，不是外接方框的角：`north_east` 朝的是方框的那个角，
/// 停在弧上的地方是 `0.707107 · r`（PGF 的圆与椭圆都这么写，
/// `pgfmoduleshapes.code.tex:1286`）。方框的角在圆外 `0.41 r`，线从那里出发会飘着。
#[test]
fn a_diagonal_anchor_of_a_circle_is_on_the_rim() {
    let fig = ok(
        "draw circle([0, 0],30, name='c');\ndraw point(anchor('c','north_east'),'q');",
    );
    let Some(Place::Point(q)) = fig.names.get("q") else {
        panic!("`q` 应当是一个点");
    };
    let f = std::f32::consts::FRAC_1_SQRT_2;
    assert!((q.x - 30.0 * f).abs() < 1e-4, "{q:?}");
    assert!((q.y - 30.0 * f).abs() < 1e-4, "{q:?}");
    assert!((q.x.hypot(q.y) - 30.0).abs() < 1e-4, "不在圆上：{q:?}");
}

/// A bent edge is met where its own heading crosses the rim, not where the chord
/// does (`\pgfpointshapeborder` is handed the direction the path is travelling;
/// `tikzlibrarytopaths.code.tex:252-345`).
///
/// The far circle here is 45° above the near one and the bend is 45°, so the two
/// points are a quarter turn apart: the chord would stab the rim at 45°, aiming
/// at the centre, while the heading grazes it at the west point. That is the
/// difference the Petri net's top circle shows — its two arrows come in
/// horizontally, at the ends of a horizontal diameter.
#[test]
fn a_bent_edge_lands_on_the_horizontal_diameter() {
    let fig = ok(
        "draw circle([0, 0],20, name='b');\ndraw circle([70, 70],20, name='a');\ndraw bend('b','a', angle=45, stroke='text');\n",
    );
    let Some(Item::Curve { p0, p3, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Curve { .. }))
    else {
        panic!("`bend` 应当变成一条曲线");
    };
    assert!(
        (p0.x - 0.0).abs() < 1e-3 && (p0.y - 20.0).abs() < 1e-3,
        "起点在 b 的正北（弧是竖着出去的）：{p0:?}"
    );
    assert!(
        (p3.x - 50.0).abs() < 1e-3 && (p3.y - 70.0).abs() < 1e-3,
        "终点在 a 的正西（弧是横着进来的）：{p3:?}"
    );
}

/// `min` is TikZ's `minimum size`. It sets a floor under a short label,
/// while a longer label can still determine the width.
///
/// Check that processing label options leaves `min` available for the box.
#[test]
fn a_floor_holds_the_box_up_to_a_size() {
    let small = size(&ok("draw rect([0, 0], text=\"a\", inset=9);\n"));
    let floored = size(&ok("draw rect([0, 0], text=\"a\", inset=9, min=52);\n"));
    assert!(small.0 < 52.0 && small.1 < 52.0, "{small:?}");
    assert_eq!(floored, (52.0, 52.0));
    let long = size(&ok(
        "draw rect([0, 0], text=\"abcdefghij\", inset=9, min=52);\n",
    ));
    assert!(long.0 > 52.0, "字比下限宽，宽由字定：{long:?}");
    assert_eq!(long.1, 52.0);
}

/// The same floor on a circle: `minimum size` is a diameter, so the radius is
/// at least half of it, the way PGF reads a node's minimum size.
#[test]
fn a_floor_sets_the_circle_diameter() {
    let (_, bare) = circle(&ok("draw circle([0, 0], text=\"a\", inset=9);\n"));
    let (_, floored) =
        circle(&ok("draw circle([0, 0], text=\"a\", inset=9, min=52);\n"));
    assert!(bare < 26.0, "{bare}");
    assert!((floored - 26.0).abs() < 1e-3, "r = {floored}");
}

#[test]
fn circle_width_and_height_floors_both_set_its_diameter() {
    let (_, width_floor) = circle(&ok("draw circle([0, 0], text=\"a\", min=[52,0]);\n"));
    let (_, height_floor) =
        circle(&ok("draw circle([0, 0], text=\"a\", min=[0,60]);\n"));
    let (_, both_floors) =
        circle(&ok("draw circle([0, 0], text=\"a\", min=[52,60]);\n"));
    assert!((width_floor - 26.0).abs() < 1e-3, "r = {width_floor}");
    assert!((height_floor - 30.0).abs() < 1e-3, "r = {height_floor}");
    assert!((both_floors - 30.0).abs() < 1e-3, "r = {both_floors}");
}

/// A floor with nothing to hold up is a key the statement cannot use, and it
/// says so rather than doing nothing.
#[test]
fn a_floor_needs_words_to_hold() {
    for source in [
        "draw rect([0, 0], size=[20, 20], min=52);",
        "draw circle([0, 0],20, text=\"x\", min=52);",
        "draw rect([[0, 0],[20, 20]], fit=true, min=52);",
    ] {
        let message = err(source);
        assert!(message.contains("`min`"), "{source}: {message}");
    }
}

/// `point([0,0],"p", dot=true)` uses the default fill, as covered by `crates/helixlang-engine/tests/program_values/ink.rs`.
#[test]
fn a_dot_with_no_colour_is_filled_with_the_body_ink() {
    let figure = ok("draw point([10, 10],'a', dot=true);\n");
    let [Item::Point { style, .. }] = &figure.items[..] else {
        panic!("应该只有一个点：{:?}", figure.items);
    };
    assert_eq!(
        style.fill,
        Some(helixlang::Paint::Solid(helixlang::palette::text()))
    );
    assert!(style.stroke.is_none(), "点是一条面，不是一圈线");
    for ink in ["| with(fill='warm')", "| with(stroke='accent')"] {
        let drawn = ok(&format!("draw point([10, 10],'a', dot=true) {ink};\n"))
            .items
            .len();
        assert_eq!(drawn, 1, "{ink} 是一支墨：点要画出来");
    }
}

/// 不写 `dot` 的 `point` 是一个地方，不是一样东西：它进名字表，不进图元表。
#[test]
fn a_point_without_dot_is_a_place_and_draws_nothing() {
    let figure = ok("draw point([10, 10],'a');\n");
    assert_eq!(figure.items.len(), 0, "没有 `dot` 就没有图元");
    assert!(figure.names.contains_key("a"));
}

/// 手册第 233 页 `\node[draw]{\begin{tabular}{cc}…}` 那张图：一个框装四个词、
/// 两列各居中。这里不用 `tabular`：一个框加四条 `text` 就是同一张图。
/// 第 17 章按"同一张图另写一条 `text` 算能画"的口径把它记成能画。
#[test]
fn a_tabular_is_a_box_and_four_runs() {
    let fig = ok(
        "draw rect([150, 80], size=[258, 64], stroke='text', width=0.8);
 draw text([86, 95],\"upper left\", size=20, color='text', anchor='center');
 draw text([208, 95],\"upper right\", size=20, color='text', anchor='center');
 draw text([86, 66],\"lower left\", size=20, color='text', anchor='center');
 draw text([208, 66],\"lower right\", size=20, color='text', anchor='center');
",
    );
    assert_eq!(fig.items.len(), 5, "一个框加四个词");
    let (w, h) = size(&fig);
    assert!(
        (w - 258.0).abs() < 1e-3 && (h - 64.0).abs() < 1e-3,
        "{w}×{h}"
    );
    let words: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { pos, text, .. } => Some((pos.x, pos.y, text.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(words.len(), 4, "四个词");
    // 两列的中心各落在一处，两行各有一条基线。
    let centres = |row: &str| -> Vec<f32> {
        words
            .iter()
            .filter(|(_, _, t)| t.starts_with(row))
            .map(|(x, _, _)| *x)
            .collect()
    };
    let upper = centres("upper");
    let lower = centres("lower");
    assert_eq!(upper.len(), 2, "上排两个词");
    assert_eq!(lower.len(), 2, "下排两个词");
    assert!((upper[0] - lower[0]).abs() < 1e-3, "左列两行同一列");
    assert!((upper[1] - lower[1]).abs() < 1e-3, "右列两行同一列");
    assert!(upper[1] - upper[0] > 100.0, "两列分开");
    assert!(words[0].1 - words[2].1 > 20.0, "两行分开");
}

/// 手册第 227 页那例：全局 `execute at begin node={A}`、`execute at end node={D}`，
/// 节点自己再写 `execute at begin node={B}`、文字是 `C`，印出来是一行 "ABCD"。
/// 这三个键只是往节点文字前后各插一段，效果就是四个字母连成一段字。这里没有插代码的
/// 机制，一条 `text` 写 "ABCD" 就是同一张图；第 17 章按"同一张图另写一条 `text` 算能画"
/// 的口径把它记成能画（`09-chapter-account.md`）。
#[test]
fn an_execute_at_begin_node_is_one_run_of_text() {
    let fig = ok("draw text([150, 80],\"ABCD\", size=40);\n");
    assert_eq!(fig.items.len(), 1, "一段字，没有框也没有别的图元");
    let words: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(words, vec!["ABCD"], "A、B、C、D 连成一段");
}

/// 手册第 261 页「Late Code and Late Options」那两例：`node also [label=above:world] (a)`
/// 与 `\path [late options={name=a,label=above:world}]` 画的是同一张图——一个写着 "Hello"
/// 的圆，顶上一个 "world"。两种写法只是"事后往已有的 node 上挂标注"的两条路；这里标注
/// 是形状自己的键，一条语句就画出同一张。第 17 章按"同一张图另写一条 `text` 算能画"的
/// 口径记成能画（`09-chapter-account.md`）。
#[test]
fn a_late_label_is_a_label_on_the_shape() {
    let fig =
        ok("draw circle([0, 0],20, text=\"Hello\") | label(['north',\"world\"]);\n");
    let (_, r) = circle(&fig);
    assert!((r - 20.0).abs() < 1e-3, "圆还是那个圆：{r}");
    let words: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { text, pos, .. } => Some((text.as_str(), pos.y)),
            _ => None,
        })
        .collect();
    assert_eq!(words.len(), 2, "圆里一段字、顶上一段标注");
    let hello = words
        .iter()
        .find(|(t, _)| *t == "Hello")
        .expect("圆里的 Hello");
    let world = words
        .iter()
        .find(|(t, _)| *t == "world")
        .expect("顶上的 world");
    assert!(world.1 > hello.1 + 20.0, "world 挂在圆的上方");
}

#[test]
fn negative_size_floors_are_rejected() {
    for value in ["-1", "-1e-100", "[-1,0]", "[0,-1]"] {
        let message = err(&format!("draw rect([0,0], text=\"x\", min={value});"));
        assert!(message.contains("`min` cannot be negative"), "{message}");
        let message = err(&format!("draw circle([0,0], text=\"x\", min={value});"));
        assert!(message.contains("`min` cannot be negative"), "{message}");
    }
}

#[test]
fn negative_written_box_dimensions_are_rejected_for_rect_and_ellipse() {
    for source in [
        "draw rect([0,0], size=[-1, 10]);",
        "draw rect([0,0], size=[10, -1]);",
        "draw ellipse([0,0], size=[-1, 10]);",
        "draw ellipse([0,0], size=[10, -1]);",
    ] {
        let message = err(source);
        assert!(
            message.contains("width and height must both be ≥ 0"),
            "{message}"
        );
    }
}
