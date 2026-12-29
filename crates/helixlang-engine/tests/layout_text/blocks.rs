//! 一行字里换行、换色：TikZ 的 `align=center` 加 `\\`，以及 `\textcolor`。
//!
//! 第二章那张 Petri 网的中间有一条说明，三行居中，`capacity` 与 `two places`
//! 是红的——颜色传达的就是"被替换掉的东西"。没有它，那句话只是三个词。
//!
//! 守在这道门上的几条：`\n` 换行、`[墨|字]` 换色、`\[` 是字面的方括号；
//! 行距是 1.2 个字号（TeX 的 `\baselineskip`），纵向锚点量的是**整块**；
//! 一行一段的老写法一个字节都没变。

use helixlang_engine::{Anchor, Item, compile};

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

/// 图里所有落下的字，按写出顺序。
fn runs(
    fig: &helixlang_engine::Figure,
) -> Vec<(String, Anchor, f32, f32, helixlang_engine::Rgba)> {
    fig.items
        .iter()
        .filter_map(|i| match i {
            Item::Text {
                text,
                anchor,
                pos,
                color,
                ..
            } => Some((text.clone(), *anchor, pos.x, pos.y, *color)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_break_starts_a_second_line_one_baselineskip_down() {
    let fig = ok("draw text([0, 100],\"one\\ntwo\", size=10, anchor='base_west');\n");
    let lines = runs(&fig);
    assert_eq!(lines.len(), 2, "两行就是两段字");
    assert_eq!(lines[0].0, "one");
    assert_eq!(lines[1].0, "two");
    assert!((lines[0].3 - 100.0).abs() < 1e-3, "第一行在写的基线上");
    assert!(
        (lines[0].3 - lines[1].3 - 12.0).abs() < 1e-3,
        "1.2 个字号 = 12：{} vs {}",
        lines[0].3,
        lines[1].3
    );
}

#[test]
fn a_span_wears_its_own_ink_and_starts_where_the_last_run_ends() {
    let fig = ok(
        "draw text([0, 0],\"the [capacity]{color=miss} by\", size=10, anchor='base_west');\n",
    );
    let parts = runs(&fig);
    assert_eq!(parts.len(), 3, "三段：前、红、后");
    assert_eq!(parts[1].0, "capacity");
    assert_eq!(parts[1].4, helixlang_engine::palette::get("miss").unwrap());
    assert!(parts[1].2 > parts[0].2, "红色的词接在前一段右边");
    assert!(parts[2].2 > parts[1].2, "后一段接在红词右边");
    assert_eq!(parts[0].4, parts[2].4, "前后两段是一个颜色");
}

#[test]
fn the_anchor_is_the_blocks_not_each_line_s() {
    let fig = ok("draw text([0, 0],\"long\\nhi\", size=10, anchor='base');\n");
    let parts = runs(&fig);
    // 两段的起点不同，但都以 0 为中心：长的那行从更左边起。
    assert!(parts[0].2 < parts[1].2, "长的那行从更左边起");
    assert!(
        parts[1].2 < 0.0 && parts[0].2 < 0.0,
        "都以 0 为中心，所以都在左边"
    );
}

#[test]
fn a_block_bottom_sits_where_the_point_is() {
    // `anchor="south"` refers to the bottom of the block, including the last descent.
    let one = ok("draw text([0, 0],\"x\", size=10, anchor='south');\n");
    let two = ok("draw text([0, 0],\"x\\ny\", size=10, anchor='south');\n");
    let a = runs(&one)[0].3;
    let b = runs(&two)[0].3;
    assert!(
        (b - a - 12.0).abs() < 1e-3,
        "多一行，第一行就高出一行：{a} vs {b}"
    );
}

#[test]
fn a_blank_line_is_a_gap() {
    let fig = ok("draw text([0, 0],\"a\\n\\nc\", size=10, anchor='base_west');\n");
    let parts = runs(&fig);
    assert_eq!(parts.len(), 2, "空行不画字，只占高度");
    assert!((parts[0].3 - parts[1].3 - 24.0).abs() < 1e-3, "空掉一整行");
}

#[test]
fn an_escaped_bracket_is_a_bracket() {
    let fig = ok("draw text([0, 0],\"a \\[b] c\", anchor='base_west');\n");
    let parts = runs(&fig);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].0, "a [b] c");
}

#[test]
fn a_bracket_that_never_closes_says_so() {
    let message = err("draw text([0, 0],\"the [capacity\");\n");
    assert!(message.contains("A `[` is not closed"), "{message}");
}

#[test]
fn a_span_without_attributes_says_so() {
    let message = err("draw text([0, 0],\"[capacity]\");\n");
    assert!(message.contains("must be followed by"), "{message}");
}

#[test]
fn an_ink_that_does_not_exist_is_named() {
    let message = err("draw text([0, 0],\"[x]{color=nope}\");\n");
    assert!(message.contains("No color named `nope`"), "{message}");
}

#[test]
fn turned_runs_share_a_pivot() {
    for at in [
        "text([0,0],\"A[B]{color=warm}\\nA\", rotate=90)",
        "text(on_path('p',0.5),\"A[B]{color=warm}\\nA\", sloped=true)",
    ] {
        let fig = ok(&format!(
            "draw line([0,-60],[0,60], name='p'); draw {at} | with(size=20, anchor='west');"
        ));
        let positions: Vec<_> = fig
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Text { pos, rotate, .. } => {
                    assert!((*rotate - 90.).abs() < 0.001);
                    Some(*pos)
                }
                _ => None,
            })
            .collect();
        assert_eq!(positions.len(), 3);
        assert!((positions[2].x - positions[0].x - 24.).abs() < 0.001);
        assert!((positions[2].y - positions[0].y).abs() < 0.001);
        assert!(positions[1].y > positions[0].y);
    }
}

#[test]
fn one_line_one_run_is_still_one_item() {
    let fig = ok("draw text([0, 0],\"plain\", anchor='base');\n");
    let parts = runs(&fig);
    assert_eq!(parts.len(), 1);
    // 老写法还是老样子：锚点是语句的锚点，不是渲染端的 west。
    assert_eq!(parts[0].1, Anchor::Center);
}
