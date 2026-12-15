//! `row`：一行里横排若干段，正文与公式混着来。
//!
//! 一段的量宽在前、下一段才落位，所以一行的宽度是量出来的，不是猜出来的。整行一个
//! 字号、一个颜色、一个间距——这是一行，不是碰巧站成一排的几条 `text`。
//!
//! 守在这道门上的几条：每一段从上一段的右边缘起（再加 `gap`）、都在同一条基线上、
//! 字号与颜色是整行的、`{ }` 里只收 `"…"` 与 `math "…"`、一段只能一行。

use helixlang::{Anchor, Item, compile};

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

/// 一段正文的左端与量出来的宽度。
fn text(fig: &helixlang::Figure, i: usize) -> (f32, f32) {
    let Some(Item::Text {
        pos,
        anchor,
        text_length,
        ..
    }) = fig.items.get(i)
    else {
        panic!("第 {i} 项应当是正文：{:?}", fig.items.get(i));
    };
    assert_eq!(*anchor, Anchor::West, "行里的字从左边缘起");
    assert_eq!(pos.y, 50.0, "整行在一条基线上");
    (pos.x, text_length.unwrap_or(0.0))
}

/// 一段公式的左端与量出来的宽度。
fn math(fig: &helixlang::Figure, i: usize) -> (f32, f32) {
    let Some(Item::Math {
        pos,
        anchor,
        metrics,
        ..
    }) = fig.items.get(i)
    else {
        panic!("第 {i} 项应当是公式：{:?}", fig.items.get(i));
    };
    assert_eq!(*anchor, Anchor::West, "行里的公式从左边缘起");
    assert_eq!(pos.y, 50.0, "公式落在正文的基线上，不是自己的中间");
    (pos.x, metrics.width)
}

/// 第二段起在第一段的右边缘，第三段起在第二段的右边缘：位移是量出来的。
#[test]
fn a_row_lays_its_pieces_one_after_the_other() {
    let fig = ok(r#"row (10, 50) gap=8 { "半径" ; math "r" ; "是 5" ; }"#);
    let (x0, w0) = text(&fig, 0);
    let (x1, w1) = math(&fig, 1);
    let (x2, _) = text(&fig, 2);
    assert_eq!(x0, 10.0, "第一段就在给的点上");
    // 整像素取整，位移最多差一格。
    assert!(
        (x1 - (x0 + w0 + 8.0)).abs() <= 1.0,
        "公式该从正文的右边缘加 gap 起：{} 对 {}",
        x1,
        x0 + w0 + 8.0
    );
    assert!(
        (x2 - (x1 + w1 + 8.0)).abs() <= 1.0,
        "第三段该从公式的右边缘加 gap 起：{} 对 {}",
        x2,
        x1 + w1 + 8.0
    );
}

/// 段末的空格不是字，是一段空白：字还是那么宽，下一段却被推远。
#[test]
fn a_space_at_the_end_of_a_piece_is_a_gap_too() {
    let tight = ok(r#"row (10, 50) gap=8 { "半径" ; math "r" ; }"#);
    let spaced = ok(r#"row (10, 50) gap=8 { "半径 " ; math "r" ; }"#);
    let (t0, tw) = text(&tight, 0);
    let (s0, sw) = text(&spaced, 0);
    let (t1, _) = math(&tight, 1);
    let (s1, _) = math(&spaced, 1);
    assert_eq!(t0, s0, "空格不该挪动前面的字");
    assert!(
        (sw - tw).abs() <= 1.0,
        "空格不画，字量出来还是一样宽：{} 对 {}",
        sw,
        tw
    );
    assert!(s1 > t1 + 1.0, "后面那段因此更靠右：{} 对 {}", s1, t1);
}

/// 间距是整行的：`gap=` 变大，后面的段就整体右移那么多。
#[test]
fn the_gap_is_the_same_between_every_pair() {
    let tight = ok(r#"row (10, 50) gap=0 { "甲" ; "乙" ; "丙" ; }"#);
    let loose = ok(r#"row (10, 50) gap=24 { "甲" ; "乙" ; "丙" ; }"#);
    let (t0, tw) = text(&tight, 0);
    let (l0, _) = text(&loose, 0);
    let (t1, _) = text(&tight, 1);
    let (l1, _) = text(&loose, 1);
    let (t2, _) = text(&tight, 2);
    let (l2, _) = text(&loose, 2);
    assert_eq!(l0, t0, "第一段不受间距影响");
    assert!((l1 - t1 - 24.0).abs() <= 1.0, "第二段右移一个 gap");
    assert!(
        (l2 - t2 - 48.0).abs() <= 1.0,
        "第三段右移两个 gap：{} 对 {} + 48",
        l2,
        t2
    );
    // 第二段在紧排时的位置仍由第一段的宽度决定。
    assert!((t1 - (t0 + tw)).abs() <= 1.0);
}

/// 字号与颜色写在整行上，正文与公式都照办。
#[test]
fn one_size_and_one_colour_run_through_the_whole_line() {
    let fig = ok(r#"row (10, 50) size=20 color=warm { "面积" ; math "S" ; }"#);
    let warm = helixlang::palette::get("warm").expect("调色板里有 warm");
    for item in &fig.items {
        match item {
            Item::Text { size, color, .. } => {
                assert_eq!(*size, 20.0);
                assert_eq!(*color, warm);
            }
            Item::Math { size, color, .. } => {
                assert_eq!(*size, 20.0);
                assert_eq!(*color, warm);
            }
            other => panic!("一行里只有字与公式：{other:?}"),
        }
    }
}

/// 一段里可以有两种颜色：拆成两个 run，位置照样接着量。
#[test]
fn a_piece_may_hold_more_than_one_ink() {
    let fig = ok(r#"row (10, 50) gap=6 { "[半径]{color=warm}r" ; " 是 5" ; }"#);
    let (x0, w0) = text(&fig, 0);
    let (x1, _) = text(&fig, 1);
    let warm = helixlang::palette::get("warm").expect("调色板里有 warm");
    let Some(Item::Text { color, text, .. }) = fig.items.first() else {
        panic!("第一段先是一截暖色的字");
    };
    assert_eq!(text, "半径");
    assert_eq!(*color, warm);
    assert!(
        (x1 - (x0 + w0)).abs() <= 1.0,
        "第二截从第一截的右边缘起：{} 对 {}",
        x1,
        x0 + w0
    );
}

/// `{ }` 里只收两样东西，别的一律说出来。
#[test]
fn a_row_says_what_it_cannot_hold() {
    let empty = err(r#"row (10, 50) { }"#);
    assert!(
        empty.contains("requires at least one text or math piece"),
        "{empty}"
    );
    let no_brace = err(r#"row (10, 50) ;"#);
    assert!(no_brace.contains("Invalid syntax here"), "{no_brace}");
    let stray_word = err(r#"row (10, 50) "甲";"#);
    assert!(stray_word.contains("Invalid syntax here"), "{stray_word}");
    let kept_open = err(r#"row (10, 50) { "甲" ;"#);
    assert!(kept_open.contains("Unexpected end of input"), "{kept_open}");
    let stray = err(r#"row (10, 50) { (1, 2) ; }"#);
    assert!(
        stray.contains("requires at least one text or math piece"),
        "{stray}"
    );
    let two_lines = err(r#"row (10, 50) { "甲\n乙" ; }"#);
    assert!(two_lines.contains("is a single line"), "{two_lines}");
    let no_quote = err(r#"row (10, 50) { math ; }"#);
    assert!(
        no_quote.contains("requires at least one text or math piece"),
        "{no_quote}"
    );
    let no_start = err(r#"row size=12 { "甲" ; }"#);
    assert!(no_start.contains("Invalid syntax here"), "{no_start}");
    let two_starts = err(r#"row (10, 50) (20, 50) { "甲" ; }"#);
    assert!(two_starts.contains("Invalid syntax here"), "{two_starts}");
}
