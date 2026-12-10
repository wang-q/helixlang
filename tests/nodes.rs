//! A shape and the words it holds (`docs/DESIGN.md`).
//!
//! TikZ's node is one object: the shape is sized from its text plus `inner sep`,
//! and moving the text moves nothing else because there is nothing else. A box
//! whose size is written by hand and a string dropped at its centre is two
//! things, and the second one can overflow the first.
//!
//! The keepers of this file are the edges of that: `inset` reaches all four
//! sides, `circle` takes the half diagonal (PGF's rule, so the rim clears the
//! corners of the text), a written `size=`/`r=` stays exact and says what does
//! not fit, and a node is not something `scale=` may stretch — the frame is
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
    let one = size(&ok("rect (0, 0) text=\"a\" inset=0;\n"));
    let many = size(&ok("rect (0, 0) text=\"aaaaaaaa\" inset=0;\n"));
    assert!(many.0 > one.0, "八个字母要比一个宽：{many:?} vs {one:?}");
    let big = size(&ok("rect (0, 0) text=\"a\" font=24 inset=0;\n"));
    assert!(big.1 > one.1, "字大了盒子要高：{big:?} vs {one:?}");
}

#[test]
fn inset_reaches_all_four_sides() {
    let tight = size(&ok("rect (0, 0) text=\"ab\" inset=0;\n"));
    let loose = size(&ok("rect (0, 0) text=\"ab\" inset=10;\n"));
    assert!((loose.0 - tight.0 - 20.0).abs() < 1e-3, "左右各 10");
    assert!((loose.1 - tight.1 - 20.0).abs() < 1e-3, "上下各 10");
}

/// PGF's `circle` radius is the length of the vector from the centre of the text
/// box to its corner, plus `inner sep` on each axis — not half the width, which
/// would cut the corners off a wide word.
#[test]
fn a_circle_takes_the_half_diagonal() {
    let fig =
        ok("rect (0, 0) math=\"p_2\" inset=0;\ncircle (100, 0) math=\"p_2\" inset=0;\n");
    let (w, h) = size(&fig);
    let (center, r) = circle(&fig);
    let want = (w * w + h * h).sqrt() / 2.0;
    assert!((r - want).abs() < 1e-3, "半径应是半对角线 {want}，实际 {r}");
    assert!((center.x - 100.0).abs() < 1e-3, "圆心就是那个点");
}

#[test]
fn the_label_sits_in_the_middle_of_the_box() {
    let fig = ok("rect (100, 100) text=\"hi\" inset=6;\n");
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
    let fig = ok("rect (0, 0) size=(200, 60) text=\"hi\";\n");
    let (w, h) = size(&fig);
    assert!(
        (w - 200.0).abs() < 1e-3 && (h - 60.0).abs() < 1e-3,
        "{w}×{h}"
    );
    let message = err("rect (0, 0) size=(10, 10) text=\"much too wide\";\n");
    assert!(
        message.contains("放不进 10×10 的盒子") && message.contains("`size=`"),
        "要说清差多少：{message}"
    );
}

#[test]
fn a_written_radius_stays_exact_and_says_what_does_not_fit() {
    let fig = ok("circle (0, 0) r=40 math=\"p_1\";\n");
    let (_, r) = circle(&fig);
    assert!((r - 40.0).abs() < 1e-3, "写死的半径就是半径：{r}");
    let message = err("circle (0, 0) r=3 math=\"p_1\";\n");
    assert!(
        message.contains("放不进 r=3 的圆") && message.contains("`r=`"),
        "要说清差多少：{message}"
    );
}

#[test]
fn a_fitted_box_cannot_hold_words() {
    let message = err("rect (0, 0) (40, 40) name=a;\nrect fit (a) text=\"no\";\n");
    assert!(
        message.contains("`fit` 的尺寸是围出来的"),
        "`fit` 与字只能选一个：{message}"
    );
}

#[test]
fn words_come_in_one_kind() {
    let message = err("rect (0, 0) text=\"a\" math=\"b\";\n");
    assert!(
        message.contains("只能写一个"),
        "一个形状只装一段字：{message}"
    );
}

/// The frame's height is one run's ascent and descent. A `\n` written in a
/// shape's `text=` never reaches the line-breaking code: it would land in
/// `<text>` as a backslash and an `n`, and the box would measure one line while
/// showing two letters. A `text` statement splits lines; a shape does not.
#[test]
fn a_shape_holds_one_line() {
    let message = err("rect (0, 0) (40, 40) text=\"a\\nb\";\n");
    assert!(
        message.contains("只排一行"),
        "形状里的字只有一行：{message}"
    );
}

#[test]
fn inset_without_words_is_a_typo() {
    let message = err("rect (0, 0) (40, 40) inset=4;\n");
    assert!(
        message.contains("没有字"),
        "`inset=` 是字到边框的距离：{message}"
    );
}

/// The frame is geometry; the words are type. A group's `scale=` moves the point
/// a node sits on and nothing else, so a node inside one is refused rather than
/// drawn with its words hanging out of the box.
#[test]
fn a_node_is_not_something_scale_may_stretch() {
    let message = err("group scale=2 {\n  rect (0, 0) text=\"hi\";\n}\n");
    assert!(
        message.contains("不能放在 `scale=` 里"),
        "字不缩，框也不该缩：{message}"
    );
}

/// The collect pass sizes a named shape before the writer runs, so it has to
/// measure the words too — otherwise `(p.east)` would point somewhere the circle
/// is not.
#[test]
fn a_named_node_puts_its_anchors_where_it_is_drawn() {
    let fig = ok("circle (100, 100) math=\"p_1\" name=p;\n");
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
    let fig = ok("circle (0, 0) r=30 name=c;\npoint (c.north_east) name=q;");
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
        "circle (0, 0) r=20 name=b;\ncircle (70, 70) r=20 name=a;\nbend (b) (a) angle=45 stroke=text;\n",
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

/// `min=` is TikZ's `minimum size`: a floor under the box, not a size. Written
/// on a one-letter box it is the floor that decides; written on a long label
/// the label still decides the width.
///
/// It went unapplied for a while — the key was taken out of the statement
/// before the box read it, so `min=` was always `None` — and nothing caught it,
/// because no test wrote one. These two are that test.
#[test]
fn a_floor_holds_the_box_up_to_a_size() {
    let small = size(&ok("rect (0, 0) text=\"a\" inset=9;\n"));
    let floored = size(&ok("rect (0, 0) text=\"a\" inset=9 min=52;\n"));
    assert!(small.0 < 52.0 && small.1 < 52.0, "{small:?}");
    assert_eq!(floored, (52.0, 52.0));
    let long = size(&ok("rect (0, 0) text=\"abcdefghij\" inset=9 min=52;\n"));
    assert!(long.0 > 52.0, "字比下限宽，宽由字定：{long:?}");
    assert_eq!(long.1, 52.0);
}

/// The same floor on a circle, where it is a floor on the *radius* — half of
/// `minimum size`, the way PGF reads a node's minimum size as a diameter.
#[test]
fn a_floor_holds_the_circle_up_to_a_radius() {
    let (_, bare) = circle(&ok("circle (0, 0) text=\"a\" inset=9;\n"));
    let (_, floored) = circle(&ok("circle (0, 0) text=\"a\" inset=9 min=52;\n"));
    assert!(bare < 26.0, "{bare}");
    assert!((floored - 26.0).abs() < 1e-3, "r = {floored}");
}

/// A floor with nothing to hold up is a key the statement cannot use, and it
/// says so rather than doing nothing.
#[test]
fn a_floor_needs_words_to_hold() {
    let message = err("rect (0, 0) size=(20, 20) min=52;\n");
    assert!(message.contains("`min=`"), "{message}");
}

/// `point … dot` 画的就是那一个点，所以它拿默认墨里的填充：一个点是这一句的
/// 全部产出，和 `\fill` 默认黑是同一件事（`tests/ink.rs` 管着那一张表）。
#[test]
fn a_dot_with_no_colour_is_filled_with_the_body_ink() {
    let figure = ok("point (10, 10) name=a dot;\n");
    let [Item::Point { style, .. }] = &figure.items[..] else {
        panic!("应该只有一个点：{:?}", figure.items);
    };
    assert_eq!(
        style.fill,
        Some(helixlang::Paint::Solid(helixlang::palette::text()))
    );
    assert!(style.stroke.is_none(), "点是一条面，不是一圈线");
    for ink in ["fill=warm", "stroke=accent"] {
        let drawn = ok(&format!("point (10, 10) name=a dot {ink};\n"))
            .items
            .len();
        assert_eq!(drawn, 1, "{ink} 是一支墨：点要画出来");
    }
}

/// 不写 `dot` 的 `point` 是一个地方，不是一样东西：它进名字表，不进图元表。
#[test]
fn a_point_without_dot_is_a_place_and_draws_nothing() {
    let figure = ok("point (10, 10) name=a;\n");
    assert_eq!(figure.items.len(), 0, "没有 `dot` 就没有图元");
    assert!(figure.names.contains_key("a"));
}
