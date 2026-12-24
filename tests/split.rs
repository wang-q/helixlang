//! Split circles with `split_node()` and `lower_text` (see `docs/DESIGN.md`).
//!
//! TikZ's `circle split` uses a horizontal diameter and `\nodepart{lower}`
//! (`pgflibraryshapes.multipart.code.tex:23-179`). Use `text` or `math` for
//! the upper part and `lower_text` or `lowermath` for the lower part.
//!
//! 守的是五件事：弦在正中、两段各在自己那半的正中、框是「两倍高的那半」、下半段能各写
//! 字号切面与颜色、弦跟着描边走而不跟着 `double` 走。

use helixlang::{Cut, Item, P, Place, Rgba, ShapeKind, compile};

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

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

fn circle(fig: &helixlang::Figure) -> (P, f32) {
    let Some(Item::Circle { center, r, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Circle { .. }))
    else {
        panic!("图里应该有一个圆");
    };
    (*center, *r)
}

fn chord(fig: &helixlang::Figure) -> Vec<P> {
    let Some(Item::Line { pts, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("图里应该有一道弦");
    };
    pts.clone()
}

/// 两条公式，按写下的次序：上段在前。基线与字盒的高、深。
fn formulas(fig: &helixlang::Figure) -> Vec<(P, f32, f32, f32)> {
    fig.items
        .iter()
        .filter_map(|i| match i {
            Item::Math { pos, metrics, .. } => {
                Some((*pos, metrics.width, metrics.ascent, metrics.descent))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_chord_runs_across_the_middle() {
    let fig = ok(
        "draw circle([0, 0]) | split_node() | stroke('text') | math(\"q_1\") | lowermath(\"00\");",
    );
    let (c, r) = circle(&fig);
    let pts = chord(&fig);
    assert_eq!(pts.len(), 2, "弦是两点之间的一条直线");
    assert!(
        close(pts[0].y, c.y) && close(pts[1].y, c.y),
        "弦在圆心那一行"
    );
    assert!(
        close((pts[1].x - pts[0].x).abs(), 2.0 * r),
        "弦就是直径：{} 对 2×{r}",
        (pts[1].x - pts[0].x).abs()
    );
}

#[test]
fn each_half_holds_its_part_midway() {
    // 两段一样高时两条基线关于圆心对称：上段在上一半、下段在下一半。
    let fig = ok(
        "draw circle([0, 0]) | split_node() | stroke('text') | math(\"q\") | lowermath(\"q\");",
    );
    let (c, _) = circle(&fig);
    let parts = formulas(&fig);
    assert_eq!(parts.len(), 2, "两段各是一条公式");
    let mid = |(pos, _, up, down): (P, f32, f32, f32)| pos.y - (down - up) / 2.0;
    assert!(
        close(mid(parts[0]) - c.y, -(mid(parts[1]) - c.y)),
        "两段的墨盒关于圆心对称：{:?} 与 {:?}",
        parts[0].0,
        parts[1].0
    );
    // 半格 = 这半的字盒 + 两份 inset（3），字的墨盒在那一格里居中。
    let half = (parts[0].2 + parts[0].3) + 6.0;
    assert!(
        close(
            parts[0].0.y - c.y,
            half / 2.0 + (parts[0].3 - parts[0].2) / 2.0
        ),
        "上段的基线在半格正中，再让出 (down − up) / 2"
    );
}

#[test]
fn the_frame_is_twice_the_taller_half_plus_insets() {
    let fig = ok(
        "draw circle([0, 0]) | split_node() | stroke('text') | math(\"g\") | lowermath(\"Wj\");",
    );
    let (_, r) = circle(&fig);
    let parts = formulas(&fig);
    assert_eq!(parts.len(), 2);
    let half_w = parts[0].1.max(parts[1].1) / 2.0 + 3.0;
    let half_h = (parts[0].2 + parts[0].3).max(parts[1].2 + parts[1].3) + 6.0;
    assert!(
        close(r, (half_w * half_w + half_h * half_h).sqrt()),
        "半径是框的半对角线：{r} 对 {half_w}×{half_h}"
    );
}

#[test]
fn a_wider_half_makes_a_wider_circle() {
    let small = ok(
        "draw circle([0, 0]) | split_node() | stroke('text') | math(\"q\") | lowermath(\"q\");",
    );
    let wide =
        ok("draw circle([0, 0]) | split_node() | math(\"q\") | lowermath(\"WWWW\");");
    assert!(circle(&wide).1 > circle(&small).1, "下半段更宽，圆更大");
}

#[test]
fn the_lower_half_can_have_its_own_colour() {
    let fig = ok(
        "draw circle([0, 0]) | split_node() | math(\"q\") | lowermath(\"0\") | lowercolor('#ff0000');",
    );
    let red = Rgba::rgb(1.0, 0.0, 0.0);
    let colors: Vec<Rgba> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Math { color, .. } => Some(*color),
            _ => None,
        })
        .collect();
    assert_eq!(colors.len(), 2);
    assert_eq!(colors[1], red, "下半段是红的");
    assert_ne!(colors[0], red, "上半段还是正文色");
}

#[test]
fn the_lower_half_can_have_its_own_font_and_cut() {
    // 手册 233 页那一例：上半 `state` 斜体，下半 `output` 小一号正体。
    let fig = ok(
        "draw circle([0, 0]) | split_node() | text(\"state\") | lower_text(\"output\") | cut('italic') | lowerfont(9) | lowercut('plain');",
    );
    let runs: Vec<(String, f32, Cut)> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text {
                text, size, cut, ..
            } => Some((text.clone(), *size, *cut)),
            _ => None,
        })
        .collect();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0], ("state".to_string(), 12.0, Cut::Italic));
    assert_eq!(runs[1], ("output".to_string(), 9.0, Cut::Plain));
}

#[test]
fn an_unwritten_lower_look_is_the_upper_one() {
    let fig = ok(
        "draw circle([0, 0]) | split_node() | text(\"a\") | lower_text(\"b\") | cut('bold');",
    );
    let cuts: Vec<Cut> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { cut, .. } => Some(*cut),
            _ => None,
        })
        .collect();
    assert_eq!(cuts, vec![Cut::Bold, Cut::Bold], "下半段跟着上半段的切面");
}

#[test]
fn the_chord_is_not_doubled() {
    let fig = ok(
        "draw circle([0, 0]) | split_node() | stroke('text') | math(\"q\") | lowermath(\"0\") | fill('#ffdddd') | double('#ffffff');",
    );
    let Some(Item::Circle { style, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Circle { .. }))
    else {
        panic!("图里应该有一个圆");
    };
    assert!(style.double.is_some(), "圆的边是双线");
    let Some(Item::Line { style, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("图里应该有一道弦");
    };
    assert!(style.double.is_none(), "弦只有一道，手册那幅也是这样");
    assert!(style.fill.is_none(), "弦不填色，填的是那个圆");
    assert_eq!(style.width, 1.0, "弦的线宽就是描边的线宽");
}

#[test]
fn the_chord_turns_with_the_shape() {
    let fig = ok(
        "draw group() | rotate(90) { draw circle([0, 0]) | split_node() | stroke('text') | text(\"a\") | lower_text(\"b\"); }",
    );
    let pts = chord(&fig);
    assert!(
        close(pts[0].x, 0.0) && close(pts[1].x, 0.0),
        "转过 90° 之后弦是竖的"
    );
    assert!(pts[0].y * pts[1].y < 0.0, "两端在圆心两侧");
}

#[test]
fn a_written_radius_keeps_the_words_together() {
    // An explicit `r` is exact. The chord remains a diameter and each half stays centered.
    let fig = ok(
        "draw circle([0, 0],80) | split_node() | stroke('text') | text(\"a\") | lower_text(\"b\");",
    );
    let (_, r) = circle(&fig);
    assert!(close(r, 80.0));
    let pts = chord(&fig);
    assert!(close((pts[1].x - pts[0].x).abs(), 160.0));
    let runs: Vec<String> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(runs, vec!["a".to_string(), "b".to_string()]);
}

#[test]
fn the_base_anchor_is_the_upper_baseline() {
    let fig = ok(
        "draw circle([0, 0]) | split_node() | name('s') | stroke('text') | math(\"q\") | lowermath(\"q\");",
    );
    let (c, _) = circle(&fig);
    let parts = formulas(&fig);
    let Some(Place::Shape(shape)) = fig.names.get("s") else {
        panic!("`s` 应该是一个形状");
    };
    let base = P::new(shape.center.x, shape.center.y + shape.v.1 * shape.base);
    assert!(close(base.y, parts[0].0.y), "`base` 落在上半段的基线上");
    assert!(base.y > c.y, "上半段的基线在圆心上面");
}

#[test]
fn a_split_circle_is_a_named_shape_like_any_other() {
    let fig = ok(
        "draw circle([60, 0]) | split_node() | name('q') | stroke('text') | text(\"a\") | lower_text(\"b\");",
    );
    let Some(Place::Shape(shape)) = fig.names.get("q") else {
        panic!("`q` 应该是一个形状");
    };
    assert_eq!(shape.kind, ShapeKind::Circle);
    let north = shape.anchor("north").expect("圆有 `north`");
    assert!(close(north.x, 60.0), "锚点落在圆上，圆心在 60");
    assert!(north.y > 0.0, "`north` 在圆心上面");
}

#[test]
fn split_wants_two_parts() {
    let said = err("draw circle([0, 0]) | split_node() | text(\"a\");");
    assert!(
        said.contains("`split_node` requires two text parts"),
        "{said}"
    );
}

#[test]
fn a_lower_half_needs_a_split() {
    let said = err("draw circle([0, 0],40) | text(\"a\") | lower_text(\"b\");");
    assert!(
        said.contains("only `circle(...) | split_node()` has two text parts"),
        "{said}"
    );
}

#[test]
fn one_half_holds_one_thing() {
    let said = err(
        "draw circle([0, 0]) | split_node() | text(\"a\") | lower_text(\"b\") | lowermath(\"c\");",
    );
    assert!(
        said.contains("`lower_text` and `lowermath` cannot both be written"),
        "{said}"
    );
    let said = err(
        "draw circle([0, 0]) | split_node() | text(\"a\") | math(\"b\") | lower_text(\"c\");",
    );
    assert!(
        said.contains("`text` and `math` cannot both be written"),
        "{said}"
    );
}

#[test]
fn a_box_is_not_split() {
    let said = err(
        "draw rect([0, 0]) | size([40, 20]) | text(\"a\") | lower_text(\"b\") | split_node();",
    );
    assert!(said.contains("`split_node` is only for `circle`"), "{said}");
    let said = err(
        "draw ellipse([0, 0]) | size([40, 20]) | text(\"a\") | lower_text(\"b\") | split_node();",
    );
    assert!(said.contains("`split_node` is only for `circle`"), "{said}");
}

#[test]
fn a_lower_face_does_not_change_the_upper_half() {
    let figure = ok("draw circle([0,0]) | split_node() | text('state')
        | lower_text('output') | lowerface('serif');");
    let faces: Vec<_> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { face, .. } => Some(*face),
            _ => None,
        })
        .collect();
    assert_eq!(faces, [helixlang::Face::Ui, helixlang::Face::Serif]);
}
