//! `textwidth` sets the column width for line wrapping (TikZ's `text width`).
//!
//! Breaks may follow a space or a hyphen, or fall between two CJK characters:
//! Chinese has no spaces between words. Closing punctuation stays on its line;
//! opening punctuation stays on the next. Spaces beside a break are dropped,
//! the same rule as a written `\n`.
//!
//! A word wider than the column is reported instead of overflowing: a figure
//! has no next page for it to spill onto.

use helixlang::{Item, compile};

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

fn words(fig: &helixlang::Figure) -> Vec<String> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// 形状的框：`textwidth` 加上两边各一份 `inset`。
fn frame(src: &str) -> (f32, f32, usize) {
    let fig = ok(src);
    let rect = fig
        .items
        .iter()
        .find_map(|item| match item {
            Item::Rect { min, max, .. } => Some((max.x - min.x, max.y - min.y)),
            _ => None,
        })
        .expect("应该有一个框");
    (rect.0, rect.1, words(&fig).len())
}

/// 写下的宽度就是框的宽度，行数由字自己决定。
#[test]
fn a_written_width_is_the_frame_width() {
    let (w, _, lines) = frame(
        "draw rect([0, 0]) | textwidth(120) | text(\"A node grows from its words.\");",
    );
    assert!((w - 126.0).abs() < 1e-3, "框宽 {w}，应为 120 + 2×3");
    assert!(lines > 1, "这一句在 120 里排不下，应该断成几行：{lines}");
    let (w, _, one) = frame(
        "draw rect([0, 0]) | textwidth(200) | text(\"A node grows from its words.\");",
    );
    assert!((w - 206.0).abs() < 1e-3, "{w}");
    assert_eq!(one, 1, "够宽就不折");
}

/// 断在空格之后，空格不排出来：把几行接起来，正是那句去掉空格。
#[test]
fn latin_breaks_after_a_space_and_drops_it() {
    let fig = ok(
        "draw rect([0, 0]) | textwidth(70) | text(\"A node grows from its words.\");",
    );
    let lines = words(&fig);
    assert!(lines.len() >= 3, "{lines:?}");
    for line in &lines {
        assert_eq!(line.trim(), line, "行首行尾不该留空格：{line:?}");
    }
    let joined: String = lines.concat();
    let squeezed: String = joined.chars().filter(|c| !c.is_whitespace()).collect();
    assert_eq!(squeezed, "Anodegrowsfromitswords.");
}

/// A hyphen is kept at the end of the line where the break happens.
#[test]
fn english_can_break_after_a_hyphen() {
    let fig = ok("draw rect([0, 0]) | textwidth(52) | text(\"helix-language\");");
    let lines = words(&fig);
    assert!(lines.len() > 1, "{lines:?}");
    assert!(lines[0].ends_with('-'), "{lines:?}");
    assert_eq!(lines.concat(), "helix-language");
}

/// 中文没有空格，断在字与字之间；句号跟着上一行。
#[test]
fn chinese_breaks_between_characters_and_keeps_the_stop() {
    let fig = ok(
        "draw rect([0, 0]) | textwidth(84) | text(\"一个节点是一个形状加一段字。\");",
    );
    let lines = words(&fig);
    assert!(lines.len() > 1, "{lines:?}");
    assert!(lines.last().expect("至少一行").ends_with('。'), "{lines:?}");
    for line in &lines {
        assert!(
            !line.starts_with(['，', '。', '、', '）', '」']),
            "标点不该落在行首：{line:?}"
        );
    }
    let joined: String = lines.concat();
    assert_eq!(joined, "一个节点是一个形状加一段字。");
}

/// 写下的 `\n` 仍然断，而且每一段各折各的。
#[test]
fn a_written_break_survives_and_each_paragraph_wraps_alone() {
    let fig = ok(
        "draw rect([0, 0]) | textwidth(70) | text(\"A node grows from its words.\\n\\
         一个节点是一个形状加一段字。\");",
    );
    let lines = words(&fig);
    assert!(lines.len() >= 4, "{lines:?}");
    assert!(lines.iter().any(|l| l.ends_with('。')), "{lines:?}");
}

/// `align` positions each line within the same column width.
#[test]
fn align_sets_each_line_against_the_written_column() {
    let left = ok(
        "draw rect([120, 0]) | textwidth(84) | align('left') | text(\"一个节点是一个形状加一段字。\");",
    );
    let xs: Vec<f32> = left
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, .. } => Some(pos.x),
            _ => None,
        })
        .collect();
    assert!(xs.len() > 1);
    assert!(xs.iter().all(|x| (*x - 78.0).abs() < 1e-3), "{xs:?}");
    assert!(
        xs.windows(2).all(|w| w[0] == w[1]),
        "左边对齐的每一行都从同一条竖线起：{xs:?}"
    );
}

/// 一个词比整列还宽：报出来，说清它要多少。
#[test]
fn a_word_wider_than_the_column_is_reported() {
    let msg = err("draw rect([0, 0]) | textwidth(20) | text(\"demonstration\");");
    assert!(
        msg.contains("`textwidth` cannot fit `demonstration`"),
        "{msg}"
    );
    assert!(
        msg.contains("is only 20.0") || msg.contains("is only 20.0"),
        "{msg}"
    );
}

/// 宽度要一个正数；公式不折行。
#[test]
fn the_width_has_to_be_positive_and_text_only() {
    let msg = err("draw rect([0, 0]) | size([60, 20]) | textwidth(0) | text(\"x\");");
    assert!(
        msg.contains("`textwidth` requires a positive number"),
        "{msg}"
    );
    let msg = err("draw rect([0, 0]) | math(\"\\frac{1}{2}\") | textwidth(80);");
    assert!(msg.contains("`textwidth` applies only to `text`"), "{msg}");
    let msg = err("draw rect([0, 0]) | textwidth('wide') | text(\"x\");");
    assert!(msg.contains("`textwidth` requires a number"), "{msg}");
    let tiny = format!("0.{}1", "0".repeat(100));
    let msg = err(&format!(
        "draw rect([0, 0]) | textwidth({tiny}) | text(\"x\");"
    ));
    assert!(
        msg.contains("`textwidth` requires a positive number"),
        "{msg}"
    );
}

/// 一条真实的图：同一个句子三种列宽，框跟着列宽走。
#[test]
fn three_columns_of_the_same_sentence() {
    let fig = ok("draw rect([0, 0],[300, 200]) | fill('bg');
 draw rect([150, 160]) | textwidth(200) | text(\"A node grows from its words.\") | stroke('text_dim');
 draw rect([150, 90]) | textwidth(120) | text(\"A node grows from its words.\") | stroke('text_dim');
 draw rect([150, 30]) | textwidth(70) | text(\"A node grows from its words.\") | stroke('text_dim');");
    let widths: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { min, max, .. } if (max.x - min.x) < 250.0 => {
                Some(max.x - min.x)
            }
            _ => None,
        })
        .collect();
    assert_eq!(widths.len(), 3);
    assert!((widths[0] - 206.0).abs() < 1e-3, "{widths:?}");
    assert!((widths[1] - 126.0).abs() < 1e-3, "{widths:?}");
    assert!((widths[2] - 76.0).abs() < 1e-3, "{widths:?}");
    assert_eq!(words(&fig).len(), 6, "1 + 2 + 3 行");
}

#[test]
fn punctuation_constraints_apply_across_spaces_and_after_hyphens() {
    for (width, body, expected) in [
        (24, "甲-。乙", vec!["甲", "-。", "乙"]),
        (36, "甲 乙 。丙", vec!["甲", "乙 。", "丙"]),
        (36, "甲  乙 。丙", vec!["甲", "乙 。", "丙"]),
        (36, "甲（ 乙丙", vec!["甲", "（ 乙", "丙"]),
        (24, "甲　乙丙", vec!["甲", "乙丙"]),
    ] {
        let fig = ok(&format!(
            "draw rect([0,0]) | textwidth({width}) | text(\"{body}\");"
        ));
        assert_eq!(words(&fig), expected, "{body}");
    }
}

#[test]
fn an_unbreakable_punctuation_group_is_reported_as_a_whole() {
    let msg = err("draw rect([0,0]) | textwidth(12) | text(\"甲 。\");");
    assert!(msg.contains("`textwidth` cannot fit `甲 。`"), "{msg}");
}
