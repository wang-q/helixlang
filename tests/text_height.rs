//! Explicit text box dimensions with `textheight` and `textdepth` (see `docs/DESIGN.md`).
//!
//! In TikZ the height and depth replace the metrics of the text box before adding
//! the inner separation (`pgfmanual-en-tikz-shapes.tex:1143-1165`). The text sits
//! on the lower edge of that box, while `minimum([0,h])` keeps it centered inside a taller frame.
//!
//! Check independent dimensions, baseline placement, `minimum([0,h])` and missing text.

use helixlang::{Anchor, Item, P, Place, compile};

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

/// The baseline of the one run of text, which is where a label is placed.
fn baseline(fig: &helixlang::Figure) -> P {
    let Some(Item::Text { pos, anchor, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Text { .. }))
    else {
        panic!("图里应该有一段字");
    };
    assert_eq!(*anchor, Anchor::Center);
    *pos
}

/// The baseline of the one formula, which is placed like a run of text.
fn formula_baseline(fig: &helixlang::Figure) -> P {
    let Some(Item::Math { pos, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Math { .. }))
    else {
        panic!("图里应该有一条公式");
    };
    *pos
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn a_written_height_and_depth_are_the_whole_box() {
    // The default `inset` of three on each side gives 21 + 0 + 2 × 3.
    let fig = ok("draw rect([0,0]) | text(\"y\") | textheight(21) | textdepth(0);");
    let (min, max) = rect(&fig);
    assert!(close(max.y - min.y, 27.0), "框高应是 27：{min:?} {max:?}");
    assert!(
        close(baseline(&fig).y, -10.5),
        "基线在盒子下沿：字盒从 −10.5 到 10.5"
    );
}

#[test]
fn the_width_is_still_the_words() {
    let plain = ok("draw rect([0,0]) | text(\"y\");");
    let tall = ok("draw rect([0,0]) | text(\"y\") | textheight(40);");
    let (a, b) = rect(&plain);
    let (c, d) = rect(&tall);
    assert!(close(b.x - a.x, d.x - c.x), "高只管上下，宽一个数都不动");
    assert!(d.y - c.y > b.y - a.y, "写下的高度让框长高");
}

#[test]
fn a_written_height_grows_the_box_both_ways() {
    // 框挂在它的中点上，字盒长高，框上下各长一半；字相对盒子往下坐一半。
    let plain = ok("draw rect([0,0]) | text(\"y\");");
    let tall = ok("draw rect([0,0]) | text(\"y\") | textheight(21);");
    let (min0, max0) = rect(&plain);
    let (min1, max1) = rect(&tall);
    let grew = (max1.y - min1.y) - (max0.y - min0.y);
    assert!(grew > 0.0, "写下的高度让框长高");
    assert!(close(min1.y, -max1.y), "框仍以那个点为中心");
    let sank = baseline(&plain).y - baseline(&tall).y;
    assert!(close(sank, grew / 2.0), "字跟着盒子的上沿走，坐下去一半");
}

#[test]
fn a_written_depth_grows_the_box_both_ways() {
    let plain = ok("draw rect([0,0]) | text(\"y\");");
    let deep = ok("draw rect([0,0]) | text(\"y\") | textdepth(12);");
    let (min0, max0) = rect(&plain);
    let (min1, max1) = rect(&deep);
    let grew = (max1.y - min1.y) - (max0.y - min0.y);
    assert!(grew > 0.0, "写下的深度让框长高");
    assert!(close(min1.y, -max1.y), "框仍以那个点为中心");
    let rose = baseline(&deep).y - baseline(&plain).y;
    assert!(close(rose, grew / 2.0), "字被抬起来一半");
}

#[test]
fn a_zero_box_is_a_line() {
    let fig = ok("draw rect([0,0]) | text(\"y\") | textheight(0) | textdepth(0);");
    let (min, max) = rect(&fig);
    assert!(close(max.y - min.y, 6.0), "只剩四边的 inset");
    assert!(close(baseline(&fig).y, 0.0), "字坐在中线上");
}

#[test]
fn a_negative_length_is_refused() {
    let said = err("draw rect([0,0]) | text(\"y\") | textheight(-4);");
    assert!(said.contains("`textheight` cannot be negative"), "{said}");
    let said = err("draw rect([0,0]) | text(\"y\") | textdepth(-1);");
    assert!(said.contains("`textdepth` cannot be negative"), "{said}");
}

#[test]
fn a_word_is_not_a_length() {
    let said = err("draw rect([0,0]) | text(\"y\") | textheight('thick');");
    assert!(said.contains("`textheight` requires a number"), "{said}");
}

#[test]
fn a_shape_with_no_words_has_no_text_box() {
    let said = err("draw rect([0,0]) | size([20,10]) | textheight(21);");
    assert!(said.contains("this shape contains no text"), "{said}");
    let said = err("draw circle([0,0],10) | textdepth(4);");
    assert!(said.contains("this shape contains no text"), "{said}");
}

#[test]
fn a_floor_still_wins_when_it_is_taller() {
    // `minimum([0,h])` sets a lower bound on the frame. Take the greater of the two heights.
    let fig = ok(
        "draw rect([0,0]) | text(\"y\") | textheight(21) | textdepth(0) | minimum([0,40]);",
    );
    let (min, max) = rect(&fig);
    assert!(close(max.y - min.y, 40.0), "框是 40");
    assert!(close(baseline(&fig).y, -10.5), "字盒仍是 21 深 0");
}

#[test]
fn the_base_anchor_follows_the_written_box() {
    // `base` 是 `(深 − 高) / 2` 除以半高：−10.5 / 13.5。
    let fig = ok(
        "draw rect([0,0]) | name('b') | text(\"y\") | textheight(21) | textdepth(0);",
    );
    let Some(Place::Shape(s)) = fig.names.get("b") else {
        panic!("`b` 应该是一个形状");
    };
    let at = P::new(s.center.x, s.center.y + s.v.1 * s.base);
    assert!(close(at.y, -10.5), "`(b.base)` 落在字盒的下沿：{at:?}");
}

#[test]
fn a_formula_takes_the_written_box_too() {
    let fig = ok("draw rect([0,0]) | math(\"x^2\") | textheight(21) | textdepth(0);");
    let (min, max) = rect(&fig);
    assert!(close(max.y - min.y, 27.0), "公式的盒子也是写下的那个");
    assert!(close(formula_baseline(&fig).y, -10.5));
}

#[test]
fn a_circle_grows_by_the_same_box() {
    // 圆的半径取字盒的对角：高写大，半径跟着大。
    let plain = ok("draw circle([0,0]) | text(\"y\");");
    let tall = ok("draw circle([0,0]) | text(\"y\") | textheight(21) | textdepth(0);");
    let r = |fig: &helixlang::Figure| {
        let Some(Item::Circle { r, .. }) =
            fig.items.iter().find(|i| matches!(i, Item::Circle { .. }))
        else {
            panic!("图里应该有一个圆");
        };
        *r
    };
    assert!(r(&tall) > r(&plain), "圆跟着长");
}
