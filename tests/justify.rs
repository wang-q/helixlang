//! `align("justify")` sets a paragraph against both edges of its column.
//!
//! 撑开的是词与词之间的空档，不是字母之间的距离：TeX 拉的是词间胶，字母的间距
//! 由字体给。所以一条对齐全的行在这里写成若干个词，每个词一个位置，空档平分多出
//! 来的宽度。
//!
//! 两条边界与 TeX 一样：一段的最后一行不撑（那一行后面是 `\parfillskip`），写下的
//! `\n` 断出来的行也不撑（`\\` 的 `\hfil` 把多出来的宽度全吃掉）；没有列宽就没有
//! 折行，也就没有可撑的行。

use helixlang::{Anchor, Figure, Item, compile, text_width};

fn ok(src: &str) -> Figure {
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

/// 图中的每一个文字图元，按写出的次序：(墨的左沿, 基线高度, 宽度, 内容)。
///
/// With `anchor("east")` the baseline origin is the right edge.
fn runs(fig: &Figure) -> Vec<(f32, f32, f32, String)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Text {
                pos,
                anchor,
                text,
                size,
                ..
            } => {
                let w = text_width(text, *size);
                let left = match anchor {
                    Anchor::West => pos.x,
                    Anchor::Center => pos.x - w / 2.0,
                    Anchor::East => pos.x - w,
                };
                Some((left, pos.y, w, text.clone()))
            }
            _ => None,
        })
        .collect()
}

/// 按基线把图元分行，行从高到低。
fn lines(fig: &Figure) -> Vec<Vec<(f32, f32, f32, String)>> {
    let mut out: Vec<Vec<(f32, f32, f32, String)>> = Vec::new();
    for run in runs(fig) {
        match out.last_mut() {
            Some(last) if (last[0].1 - run.1).abs() < 1e-3 => last.push(run),
            _ => out.push(vec![run]),
        }
    }
    out
}

/// 一行的墨：左沿与右沿。
fn span(line: &[(f32, f32, f32, String)]) -> (f32, f32) {
    let first = line.first().expect("一行至少一个词");
    let last = line.last().expect("一行至少一个词");
    (first.0, last.0 + last.2)
}

const SENTENCE: &str =
    "This is a demonstration text for showing how line breaking works.";

/// 除最后一行外，每一行都从列的左沿到右沿；最后一行留着不齐的右沿。
#[test]
fn every_broken_line_reaches_both_edges() {
    // 框在 150，列宽 110：左右沿是 95 与 205。
    let fig = ok(&format!(
        "draw rect([150, 0]) | textwidth(110) | align('justify') | text(\"{SENTENCE}\");"
    ));
    let lines = lines(&fig);
    assert!(
        lines.len() >= 3,
        "这一句在 110 里要断成几行：{}",
        lines.len()
    );
    let last = lines.len() - 1;
    for (k, line) in lines.iter().enumerate() {
        let (left, right) = span(line);
        assert!((left - 95.0).abs() < 1e-2, "第 {k} 行的左沿：{left}");
        if k == last {
            assert!(right < 205.0 - 1.0, "最后一行不该撑到右沿：{right}");
        } else {
            assert!((right - 205.0).abs() < 1e-2, "第 {k} 行没顶到右沿：{right}");
        }
    }
}

/// 每一行都从列的左沿起笔，行内每一个词按次序接着排。
#[test]
fn the_words_keep_their_order_and_the_left_edge() {
    let fig = ok(&format!(
        "draw rect([150, 0]) | textwidth(110) | align('justify') | text(\"{SENTENCE}\");"
    ));
    let lines = lines(&fig);
    let joined: String = lines
        .iter()
        .flat_map(|line| line.iter().map(|run| run.3.as_str()))
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(joined, SENTENCE, "除了空档，词一个不多一个不少");
    for line in &lines {
        let (left, _) = span(line);
        assert!((left - 95.0).abs() < 1e-2, "{left}");
        assert!(
            line.windows(2).all(|w| w[0].0 < w[1].0),
            "同一行里位置要一个比一个靠右"
        );
    }
}

/// 撑开的是词间空档：一行里每个空档一样宽，字母之间一个也不动。
///
/// 拿两个字都窄的空档来量，比的是"前一个词的宽度 + 空档"的差。
#[test]
fn the_gaps_between_words_share_the_extra() {
    let fig = ok(&format!(
        "draw rect([150, 0]) | textwidth(110) | align('justify') | text(\"{SENTENCE}\");"
    ));
    let lines = lines(&fig);
    let width = |word: &str| text_width(word, 12.0);
    // 第三行是 `for showing how line`：三个空档，各是空格加一份拉开的量。
    let third = lines
        .iter()
        .find(|line| line.first().is_some_and(|run| run.3 == "for"))
        .expect("这一行以 for 起头");
    let gaps: Vec<f32> = third
        .windows(2)
        .map(|w| w[1].0 - w[0].0 - width(&w[0].3))
        .collect();
    let first = gaps[0];
    for gap in &gaps {
        assert!((gap - first).abs() < 1e-3, "空档要一样宽：{gaps:?}");
    }
    let plain = text_width(" ", 12.0);
    assert!(first > plain, "撑开之后要比一个空格宽：{first} vs {plain}");
}

/// 一段的最后一行不撑；写下的 `\n` 断出来的行也不撑，下一段自己折自己的行。
#[test]
fn a_written_break_ends_the_stretching() {
    // 框在 150，列宽 90：左右沿是 105 与 195。
    let fig = ok(
        "draw rect([150, 0]) | textwidth(90) | align('justify') | text(\"This is a demonstration text for  showing how line breaking works.\\nA short second paragraph that also runs  past one line here.\");",
    );
    let lines = lines(&fig);
    assert!(lines.len() >= 4, "{}", lines.len());
    let texts: Vec<Vec<String>> = lines
        .iter()
        .map(|line| line.iter().map(|run| run.3.clone()).collect())
        .collect();
    // `\n` 之前的最后一行以 `works.` 收尾，它不顶到右沿。
    let stop = texts
        .iter()
        .position(|line| line.last().is_some_and(|word| word.ends_with('.')))
        .expect("第一段要在这里收尾");
    let (left, right) = span(&lines[stop]);
    assert!((left - 105.0).abs() < 1e-2, "{left}");
    assert!(right < 195.0 - 1.0, "段落末行不该撑满：{right}");
    // 这一段里在它上面的那些行撑满了；只有一个词的行没有空档，就按原样排
    // （`demonstration` 一行放不下第二个词）。
    for (k, line) in lines.iter().enumerate().take(stop) {
        let (_, right) = span(line);
        if line.len() > 1 {
            assert!((right - 195.0).abs() < 1e-2, "第 {k} 行：{right}");
        } else {
            assert!(right < 195.0 - 1.0, "第 {k} 行只有一个词：{right}");
        }
    }
    // 下一段从 A 起，自己折自己的行。
    assert_eq!(texts[stop + 1][0], "A", "{:?}", texts[stop + 1]);
}

/// 一个词独占一行时没有空档可撑，那一行就照原样靠左。
#[test]
fn a_line_of_one_word_has_no_gap_to_widen() {
    // 列宽 40 放得下 `word`（26）与 `letter`（30），放不下两个一起。
    let fig = ok(
        "draw rect([150, 0]) | textwidth(40) | align('justify') | text(\"word letter\");",
    );
    let lines = lines(&fig);
    assert_eq!(lines.len(), 2, "{lines:?}");
    let (left, right) = span(&lines[0]);
    assert!((left - 130.0).abs() < 1e-2, "{left}");
    assert!(
        (right - (130.0 + text_width("word", 12.0))).abs() < 1e-2,
        "独一个词按它自己的宽度排：{right}"
    );
}

/// 汉字之间没有空档：一行的空档数是零，撑不起来，与 TeX 缺了词间胶时一样。
#[test]
fn chinese_has_no_gaps_and_stays_ragged() {
    // 一列放下七个汉字（84），列宽写 86：剩下的两像素谁也别想伸进去。
    let fig = ok(
        "draw rect([150, 0]) | textwidth(86) | align('justify') | text(\"一个节点是一个形状加一段字。\");",
    );
    let lines = lines(&fig);
    assert!(lines.len() > 1, "{lines:?}");
    for line in &lines {
        let (left, right) = span(line);
        assert!((left - 107.0).abs() < 1e-2, "{left}");
        assert!(right < 193.0 - 1.0, "没有空档可撑，右沿是毛的：{right}");
    }
}

/// With no column width, `align("justify")` behaves like left alignment.
#[test]
fn without_a_column_it_is_left_alignment() {
    let fig = ok("draw rect([150, 0]) | align('justify') | text(\"a\\nb\");");
    let lines = lines(&fig);
    assert_eq!(lines.len(), 2);
    let xs: Vec<f32> = lines.iter().map(|line| span(line).0).collect();
    assert!((xs[0] - xs[1]).abs() < 1e-3, "两行都从左边起：{xs:?}");
    // 框宽是最宽那一行，两行都不撑。
    let widest = text_width("a", 12.0).max(text_width("b", 12.0));
    assert!((xs[0] - (150.0 - widest / 2.0)).abs() < 1e-3, "{xs:?}");
}

/// 转过 90° 的形状里，撑开的词沿转过的方向排下去。
#[test]
fn a_turned_shape_carries_the_gaps_round() {
    let fig = ok(
        "draw rect([0, 0]) | size([100, 80]) | rotate(90) | textwidth(90) | align('justify') | text(\"This is a demonstration text for showing how line breaking works.\");",
    );
    // Group by the rendered box centers, then measure the lower edge along
    // the rotated axis. IR baselines retain each run's unrotated box offset.
    let rendered: Vec<_> = runs(&fig)
        .into_iter()
        .map(|(x, y, w, text)| {
            (x + w / 2.0, y + fig.font.half() * 12.0 - w / 2.0, w, text)
        })
        .collect();
    let mut keys: Vec<f32> = rendered.iter().map(|run| run.0).collect();
    keys.sort_by(|a, b| a.partial_cmp(b).unwrap());
    keys.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    assert!(keys.len() >= 2, "至少要断成两行：{keys:?}");
    let mut full = 0;
    for key in &keys {
        let mut line: Vec<(f32, f32, f32, String)> = rendered
            .iter()
            .filter(|run| (run.0 - key).abs() < 1e-3)
            .cloned()
            .collect();
        line.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        assert!(
            line.windows(2).all(|w| w[0].1 < w[1].1),
            "同一行的词沿转过的方向一个比一个远：{line:?}"
        );
        if line.len() > 1 {
            let first = line.first().expect("非空");
            let last = line.last().expect("非空");
            let reach = last.1 + last.2 - first.1;
            if (reach - 90.0).abs() < 1e-2 {
                full += 1;
            }
        }
    }
    assert!(full >= 1, "至少有一行顶到列宽的那一头");
}

/// Unknown `align` values should list all four choices.
#[test]
fn the_word_list_names_justify() {
    let msg = err("draw rect([0, 0]) | align('middle') | text(\"x\");");
    assert!(msg.contains("`align` accepts"), "{msg}");
    assert!(msg.contains("justify"), "{msg}");
}

/// With a set column width, one justified line starts at the left edge.
#[test]
fn one_line_sits_against_the_edge_it_is_given() {
    // 框在 150，列宽 160：左右沿是 70 与 230。
    let at = |align: &str| {
        let fig = ok(&format!(
            "draw rect([150, 0]) | textwidth(160) | align('{align}') | text(\"short\");"
        ));
        let run = runs(&fig);
        assert_eq!(run.len(), 1, "{run:?}");
        (run[0].0, run[0].2)
    };
    let (left, w) = at("left");
    assert!((left - 70.0).abs() < 1e-2, "{left}");
    let (just, wj) = at("justify");
    assert!(
        (just - 70.0).abs() < 1e-2,
        "justify 与 left 同一个位置：{just}"
    );
    assert!((wj - w).abs() < 1e-3);
    let (right, wr) = at("right");
    assert!((right + wr - 230.0).abs() < 1e-2, "{right}");
    let (mid, wm) = at("center");
    assert!((mid + wm / 2.0 - 150.0).abs() < 1e-2, "{mid}");
}

/// 不写列宽时三种边是同一个点：框就是这一行的宽度，字节与从前一样。
#[test]
fn without_a_column_the_three_edges_are_one_point() {
    let x = |align: &str| {
        let fig = ok(&format!(
            "draw rect([150, 0]) | align('{align}') | text(\"short\");"
        ));
        runs(&fig)[0].0
    };
    assert!((x("left") - x("center")).abs() < 1e-3);
    assert!((x("right") - x("center")).abs() < 1e-3);
}

/// 一条真实的图：手册第 234 页那个黄色框，三厘米宽、两端对齐。
#[test]
fn the_manual_box_is_the_column_wide() {
    // Three centimeters span 180 pixels. `inset` is PGF's `inner sep`.
    let fig = ok(
        "draw rect([150, 0]) | textwidth(180) | align('justify') | text(\"This is a demonstration text for showing how line breaking works.\");",
    );
    let Some(Item::Rect { min, max, .. }) = fig
        .items
        .iter()
        .find(|item| matches!(item, Item::Rect { .. }))
    else {
        panic!("应该有一个框");
    };
    assert!((max.x - min.x - 186.0).abs() < 1e-3, "框宽 = 180 + 2×3");
    let lines = lines(&fig);
    let (left, _) = span(&lines[0]);
    assert!((left - 60.0).abs() < 1e-2, "列的左沿是 150 − 90：{left}");
    for line in lines.iter().take(lines.len() - 1) {
        let (_, right) = span(line);
        assert!((right - 240.0).abs() < 1e-2, "{right}");
    }
}
