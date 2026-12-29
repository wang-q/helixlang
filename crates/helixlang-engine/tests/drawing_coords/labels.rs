//! `label` and `pin` attach annotations to shapes.
//!
//! 与 `edge` 一样，这是**写法糖**：编译期展开成形状之后的一条 `text` / `math`
//! （`pin` 再加一条细线），IR 不变，所以「画与标注分开」仍然成立——只是写的人
//! 不必自己按方位算锚、算距离。
//!
//! 字自己朝外是这两个键的全部理由：位置读在边框上，字的锚取**背对**形状的那一
//! 边。按角度算锚的跳变照 TikZ：2° 是 `west`，3° 就是 `south_west`。

use helixlang_engine::{Anchor, Cut, Face, Item, MathStyle, P, compile};

fn ok(src: &str) -> helixlang_engine::Figure {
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

fn up() -> f32 {
    helixlang_engine::font::ascent()
}

fn down() -> f32 {
    helixlang_engine::font::descent()
}

/// 行盒的中心离基线的距离，正数向上。
fn half(size: f32) -> f32 {
    -(up() - down()) * 0.5 * size
}

fn texts(fig: &helixlang_engine::Figure) -> Vec<(P, Anchor, String)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Text {
                pos, anchor, text, ..
            } => Some((*pos, *anchor, text.clone())),
            _ => None,
        })
        .collect()
}

fn lines(fig: &helixlang_engine::Figure) -> Vec<Vec<P>> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, .. } => Some(pts.clone()),
            _ => None,
        })
        .collect()
}

/// 0° 的标注落在圆的东边上，字的西边贴着它、竖直居中：这就是"背对形状"。
#[test]
fn a_label_faces_away_from_the_border() {
    let fig =
        ok("draw circle([100, 0],30) | label(['east',\"R\"]) | with(stroke='none');");
    let got = texts(&fig);
    assert_eq!(got.len(), 1, "只有标注一个字");
    let (pos, anchor, text) = &got[0];
    assert_eq!(text, "R");
    assert_eq!(pos.x, 130.0, "东边中点");
    assert_eq!(*anchor, Anchor::West, "字的西边贴着它");
    assert!((pos.y - half(12.0)).abs() < 1e-3, "{}", pos.y);
}

/// 不写位置就是 TikZ 的默认（`above`），在这里叫 `north`：字在顶上，底边贴着。
#[test]
fn no_place_means_above() {
    let fig = ok("draw circle([0, 0],20) | label(\"A\") | with(stroke='none');");
    let (pos, anchor, _) = texts(&fig)[0];
    assert_eq!(pos.x, 0.0);
    assert!((pos.y - (20.0 + down() * 12.0)).abs() < 1e-3, "{}", pos.y);
    assert_eq!(anchor, Anchor::Center);
}

/// 角度决定字朝哪边：60° 用西南角，150° 用东南角，270° 用北边。
#[test]
fn the_angle_picks_the_side_of_the_label_box() {
    for (angle, anchor, vertical) in [
        (0.0f32, Anchor::West, half(12.0)),
        (60.0, Anchor::West, down() * 12.0),
        (150.0, Anchor::East, down() * 12.0),
        (270.0, Anchor::Center, -up() * 12.0),
        (180.0, Anchor::East, half(12.0)),
    ] {
        let fig = ok(&format!(
            "draw circle([0, 0],20) | label([{angle},\"x\"]) | with(stroke='none');"
        ));
        let (pos, got, _) = texts(&fig)[0];
        let on = 20.0 * angle.to_radians().sin();
        assert_eq!(got, anchor, "{angle}° 的横向");
        assert!(
            (pos.y - (on + vertical)).abs() < 1e-3,
            "{angle}°：{} vs {}",
            pos.y,
            on + vertical
        );
    }
}

/// Numeric label angles repeat every full turn, including negative angles.
#[test]
fn label_angles_are_periodic() {
    for (angle, equivalent) in [(-30.0, 330.0), (400.0, 40.0)] {
        let a = texts(&ok(&format!(
            "draw circle([0, 0],20) | label([{angle},\"x\"]) | with(stroke='none');"
        )))
        .remove(0);
        let b = texts(&ok(&format!(
            "draw circle([0, 0],20) | label([{equivalent},\"x\"]) | with(stroke='none');"
        )))
        .remove(0);
        assert_eq!(a.1, b.1, "{angle}° 与 {equivalent}° 的锚点一致");
        assert!((a.0.x - b.0.x).abs() < 1e-3, "{angle}°：{a:?} / {b:?}");
        assert!((a.0.y - b.0.y).abs() < 1e-3, "{angle}°：{a:?} / {b:?}");
    }
}

/// 2° 与 3° 之间那一跳照 TikZ：正方向左右两度以内用它的锚，出了两度用角。
#[test]
fn two_degrees_is_still_the_major_side() {
    let two = ok("draw circle([0, 0],20) | label([2,\"a\"]) | with(stroke='none');");
    let three = ok("draw circle([0, 0],20) | label([3,\"b\"]) | with(stroke='none');");
    let (p2, a2, _) = texts(&two)[0];
    let (p3, a3, _) = texts(&three)[0];
    assert_eq!((a2, a3), (Anchor::West, Anchor::West), "横向都是西边");
    let two_y = 20.0 * 2.0f32.to_radians().sin();
    let three_y = 20.0 * 3.0f32.to_radians().sin();
    assert!(
        (p2.y - (two_y + half(12.0))).abs() < 1e-3,
        "2° 是 west：竖直居中"
    );
    assert!(
        (p3.y - (three_y + down() * 12.0)).abs() < 1e-3,
        "3° 是 south_west：底边贴着"
    );
}

/// 框上「那个角」与「那条射线」不是一处：`north_east` 是角，`45` 从边上出去。
#[test]
fn a_corner_word_and_45_are_two_places_on_a_box() {
    let corner = ok(
        "draw rect([0, 0], size=[180, 50]) | label(['north_east',\"ne\"]) | with(stroke='none');",
    );
    let ray = ok(
        "draw rect([0, 0], size=[180, 50]) | label([45,\"45\"]) | with(stroke='none');",
    );
    let (c, _, _) = texts(&corner)[0];
    let (r, _, _) = texts(&ray)[0];
    assert_eq!(c.x, 90.0, "角在 x = 90");
    assert!(r.x < 90.0 - 10.0, "45° 的射线落在顶边上，靠左：{}", r.x);
    assert_eq!(c.y, r.y, "两个都在顶边的高度上");
}

#[test]
fn a_rotated_shape_keeps_its_labels_upright_and_absolute_uses_the_page() {
    let turned = ok(
        "draw rect([100,100], size=[80,40], rotate=90) | label(['east',\"local\"]) | with(stroke='none');",
    );
    let absolute = ok(
        "draw rect([100,100], size=[80,40], rotate=90) | label(['east',text(\"page\", absolute=true)]) | with(stroke='none');",
    );
    let label = |figure: &helixlang_engine::Figure, name: &str| {
        figure
            .items
            .iter()
            .find_map(|item| match item {
                Item::Text {
                    pos, text, rotate, ..
                } if text == name => Some((*pos, *rotate)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("缺标注 {name}"))
    };
    let (local_pos, local_turn) = label(&turned, "local");
    let (page_pos, page_turn) = label(&absolute, "page");
    assert_eq!(local_turn, 0.0, "形状自身的 rotate 不转标注文字");
    assert_eq!(page_turn, 0.0, "absolute 也保持文字正立");
    assert_ne!(
        local_pos, page_pos,
        "absolute 把 east 从形状方向换成纸面方向"
    );
}

/// `gap` adds a gap between border and label. A negative value moves it inward.
#[test]
fn label_distance_is_added_between_the_two() {
    let near =
        ok("draw circle([0, 0],20) | label(['east',\"x\"]) | with(stroke='none');");
    let far = ok(
        "draw circle([0, 0],20) | label(['east',\"x\"]) | with(gap=12, stroke='none');",
    );
    let inside = ok(
        "draw circle([0, 0],20) | label(['east',\"x\"]) | with(gap=-12, stroke='none');",
    );
    assert_eq!(texts(&near)[0].0.x, 20.0);
    assert_eq!(texts(&far)[0].0.x, 32.0);
    assert_eq!(texts(&inside)[0].0.x, 8.0);
}

/// `pin` adds a leader from the border to the text, normally 3ex (19.5 at size 12).
#[test]
fn a_pin_draws_the_hairline_from_the_border() {
    let fig = ok("draw circle([0, 0],20) | pin(['east',\"X\"]) | with(stroke='none');");
    let edge = lines(&fig);
    assert_eq!(edge.len(), 1, "一条细线");
    let gap = 3.0 * helixlang_engine::font::x_height() * 12.0;
    assert_eq!(edge[0], vec![P::new(20.0, 0.0), P::new(20.0 + gap, 0.0)]);
    let (pos, anchor, text) = &texts(&fig)[0];
    assert_eq!(text, "X");
    assert_eq!(*anchor, Anchor::West);
    assert_eq!(pos.x, 20.0 + gap, "字贴在线的那一头");
}

#[test]
fn the_shape_gap_applies_to_both_mark_kinds_and_each_mark_can_override_it() {
    for shape in [
        "circle([0,0],20)",
        "rect([-20,-20],[20,20])",
        "ellipse([0,0], size=[40,36])",
    ] {
        let src = format!(
            "draw {shape} | with(stroke='none', gap=9)
            | label(['east','L']) | pin(['east','P'])
            | label(['east',text('A', gap=-2)]) | pin(['east',text('B', gap=14)]);"
        );
        let fig = ok(&src);
        let x: Vec<_> = texts(&fig).into_iter().map(|t| t.0.x).collect();
        assert_eq!(x, [29., 29., 18., 34.], "{src}");
        assert_eq!(lines(&fig)[1], [P::new(20., 0.), P::new(34., 0.)]);
    }
    for bad in [
        "draw circle([0,0],20, gap=9);",
        "draw circle([0,0],20, gap=[2,3]) | label('A');",
        "draw circle([0,0],20) | pin(text('X', gap='bad'));",
    ] {
        assert!(helixlang_engine::compile(bad).is_err(), "{bad}");
    }
}

/// The gap sets the length of a pin's leader.
#[test]
fn pin_distance_is_the_length_of_the_hairline() {
    let fig = ok(
        "draw circle([0, 0],20) | pin(['east',\"X\"]) | with(gap=40, stroke='none');",
    );
    assert_eq!(lines(&fig)[0], vec![P::new(20.0, 0.0), P::new(60.0, 0.0)]);
    assert_eq!(texts(&fig)[0].0.x, 60.0);
}

/// 多个标注按写下的次序排：TikZ 的 `\node[pin=a,pin=b]` 是先 a 后 b。
#[test]
fn marks_keep_the_order_they_were_written() {
    let fig = ok(
        "draw circle([0, 0],20) | pin([90,\"one\"]) | label([180,\"two\"]) | pin([270,\"three\"]) | with(stroke='none');",
    );
    let kinds: Vec<&str> = fig
        .items
        .iter()
        .map(|item| match item {
            Item::Circle { .. } => "circle",
            Item::Line { .. } => "edge",
            Item::Text { .. } => "text",
            _ => "?",
        })
        .collect();
    assert_eq!(kinds, ["circle", "edge", "text", "text", "edge", "text"]);
    let order: Vec<String> = texts(&fig).into_iter().map(|t| t.2).collect();
    assert_eq!(order, ["one", "two", "three"]);
}

/// A formula label uses inline math to match the surrounding words.
#[test]
fn a_math_label_is_set_inline() {
    let fig = ok(
        "draw circle([0, 0],20) | label(['east',math(\"q_0\")]) | with(stroke='none');",
    );
    let Item::Math {
        pos,
        anchor,
        style,
        metrics,
        ..
    } = &fig.items[1]
    else {
        panic!("第二条应该是一个公式");
    };
    assert_eq!(*anchor, Anchor::West);
    assert_eq!(*style, MathStyle::Inline);
    assert_eq!(pos.x, 20.0, "东边中点");
    let want = -(metrics.ascent - metrics.descent) * 0.5;
    assert!(
        (pos.y - want).abs() < 1e-3,
        "东边是 west：公式的盒心落在点上：{} vs {want}",
        pos.y
    );
}

/// A formula pin draws a leader and a formula.
#[test]
fn a_math_pin_has_both_the_line_and_the_formula() {
    let fig =
        ok("draw circle([0, 0],20) | pin([60,math(\"q\")]) | with(stroke='none');");
    assert_eq!(lines(&fig).len(), 1);
    assert!(matches!(fig.items[2], Item::Math { .. }));
}

/// `label(["center","x"])` places text on top of its node.
#[test]
fn center_writes_on_top_of_the_node() {
    let fig = ok(
        "draw rect([30, 40], size=[80, 40], text=\"base\") | label(['center',\"R\"]) | with(stroke='none');",
    );
    let (pos, anchor, text) = &texts(&fig)[1];
    assert_eq!(text, "R");
    assert_eq!(*anchor, Anchor::Center);
    assert!((pos.y - (40.0 + half(12.0))).abs() < 1e-3, "{}", pos.y);
}

#[test]
fn a_center_pin_has_no_edge_to_draw() {
    let fig = ok(
        "draw circle([0, 0],20) | pin(['center',\"R\"]) | with(gap=10, stroke='none');",
    );
    assert_eq!(lines(&fig), [vec![P::new(0.0, 0.0), P::new(0.0, 0.0)]]);
    let (pos, anchor, text) = &texts(&fig)[0];
    assert_eq!(text, "R");
    assert_eq!(*anchor, Anchor::Center);
    assert_eq!(*pos, P::new(0.0, half(12.0)));
}

/// A shape and its labels share `font`, `cut` and `color`.
#[test]
fn marks_take_the_shape_own_type() {
    let fig = ok(
        "draw rect([0, 0], size=[80, 40], text=\"box\", font=10, cut='italic', color='warm') | label(['north',\"N\"]) | with(stroke='none');",
    );
    let Item::Text {
        size,
        cut,
        face,
        color,
        text,
        ..
    } = &fig.items[2]
    else {
        panic!("第三条应该是标注");
    };
    assert_eq!(text, "N");
    assert_eq!(*size, 10.0);
    assert_eq!(*cut, Cut::Italic);
    assert_eq!(*face, Face::Ui);
    assert_eq!(*color, helixlang_engine::palette::get("warm").unwrap());
}

/// 标注不改形状本身：名字的锚、框的尺寸都还在原处。
#[test]
fn a_mark_does_not_move_the_shape() {
    let plain = ok("draw rect([0, 0],[100, 40], name='b', stroke='none');");
    let marked = ok(
        "draw rect([0, 0],[100, 40], name='b') | label(['north',\"N\"]) | with(stroke='none');",
    );
    let Item::Rect { max, .. } = &plain.items[0] else {
        panic!("第一个应该是框");
    };
    let Item::Rect { max: max2, .. } = &marked.items[0] else {
        panic!("第一个应该是框");
    };
    assert_eq!(max, max2);
    assert_eq!(texts(&marked).len(), 1);
}

/// 图的大小把标注算进去：标注在框外，图就大一圈。
#[test]
fn the_frame_grows_to_hold_the_labels() {
    let none = ok("draw rect([0, 0],[100, 40], stroke='none');");
    let marked = ok(
        "draw rect([0, 0],[100, 40]) | label(['north',\"N\"]) | with(stroke='none');",
    );
    assert!(marked.bounds.max.y > none.bounds.max.y, "标注把上沿抬高");
}

/// 位置只收角度与九个方位名。手册的 `above` / `right` 要写成 `north` / `east`。
#[test]
fn the_place_words_are_the_compass_ones() {
    let msg = err("draw circle([0, 0],20) | label(['right',\"x\"]);");
    assert!(msg.contains("one of nine anchor names"), "{msg}");
    assert!(msg.contains("`north`"), "报错里给出该写的词：{msg}");
    assert!(
        msg.contains("periodic modulo 360°"),
        "角度的规则要说清楚：{msg}"
    );
    assert!(
        err("draw circle([0, 0],20) | label(['bogus',\"x\"]);")
            .contains("`bogus` is not one")
    );
}

/// Array entries have distinct types.
#[test]
fn a_mark_needs_position_and_text() {
    assert!(err("draw circle([0, 0],20) | label([60,5]);").contains("[position,text]"));
    assert!(
        err("draw circle([0, 0],20) | label([[0, 0],\"x\"]);")
            .contains("angle or anchor name")
    );
}

/// 不给值的 `label` 与给错的 `label` 各有各的说法。
#[test]
fn a_label_requires_a_value_with_a_supported_shape() {
    let msg = err("draw circle([0, 0],20) | label();");
    assert!(msg.contains("Arity") && msg.contains("label"), "{msg}");
    assert!(err("draw circle([0, 0],20) | label(7);").contains("`[\"north\",\"A\"]`"));
}

/// 标注是一行：`\n` 不收，要两行就另写一条 `text`。
#[test]
fn a_mark_is_one_line() {
    let msg = err("draw circle([0, 0],20) | label(\"a\\nb\");");
    assert!(msg.contains("is a single line"), "{msg}");
}

/// The manual's eight annotations on one circle use eight `label` calls.
#[test]
fn a_circle_can_carry_eight_marks() {
    let fig = ok(
        "draw circle([0, 0],40, name='c', text=\"my circle\", stroke='text_dim');
 draw circle([0, 0],40) | label(\"default\") | label([60,\"60\"]) | label([270,\"270\"]) | label([3,\"3\"]) | label([2,\"2\"]) | label([180,math(\"180\")]) | label([135,\"135\"]) | label(['north_east',\"ne\"]);",
    );
    assert_eq!(texts(&fig).len(), 8, "七个文字的标注加圆里那句");
    assert!(
        fig.items.iter().any(|i| matches!(i, Item::Math { .. })),
        "还有一个公式的"
    );
}

#[test]
fn circle_labels_and_pins_apply_group_transforms_once() {
    let flat = ok("draw circle([120,90],10, gap=40)
        | label(['east',text('L', gap=5)]) | pin(['north','P']);");
    let grouped = ok("draw group(at=[100,50], scale=2) {
        draw circle([10,20],5, gap=5)
            | label(['east','L']) | pin(['north',text('P', gap=40)]);
    }");
    for ((actual, anchor, text), (expected, expected_anchor, expected_text)) in
        texts(&grouped).into_iter().zip(texts(&flat))
    {
        assert_eq!((anchor, text), (expected_anchor, expected_text));
        assert!(
            (actual.x - expected.x).abs() < 1e-3,
            "{actual:?} != {expected:?}"
        );
        assert!(
            (actual.y - expected.y).abs() < 1e-3,
            "{actual:?} != {expected:?}"
        );
    }
    assert_eq!(lines(&grouped), lines(&flat));
}

#[test]
fn a_runtime_circle_name_uses_the_same_border_as_its_label() {
    let fig = ok("draw circle([0,0],10, fill='accent', stroke='none');
         draw group(at=[100,50], scale=2) {
             draw circle(anchor('ink','center'),5, name='late') | label(['east',\"L\"]);
         }");
    let Some(helixlang_engine::Place::Shape(shape)) = fig.names.get("late") else {
        panic!("没有圆的名字");
    };
    let east = shape.anchor("east").unwrap();
    assert!(
        (east.x - 10.0).abs() < 1e-3 && east.y.abs() < 1e-3,
        "{east:?}"
    );
    assert!((texts(&fig)[0].0.x - east.x).abs() < 1e-3);
}
