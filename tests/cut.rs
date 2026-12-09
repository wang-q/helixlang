//! 一段字换一套字面：TikZ 的 `\textbf` 与 `\emph`（`docs/DESIGN.md`）。
//!
//! 两个轴、四个值，但它们不是同一种东西：
//!
//! - **加粗**是**另一份字面**——同一族在同一条变量轴上取的 700。字母真的更宽，
//!   一行散文宽出 13%，所以它必须参与度量：量错了，下一个颜色的起点就错了。
//! - **斜体**是同一条进格上的**倾角**。这个字族没有斜体那一份，倾角由画的人
//!   施加，宽度一个数都不动，所以度量照旧。
//!
//! 守在这道门上的几条：plain 的字节一个没变（`figures/` 的金样因此没动）、
//! 加粗真的更宽、斜体真的不宽、三种颜色套在一行斜体里各自还是斜的、
//! 属性只有 `color=` 与 `cut=` 两个键，`bold` 不会再被当成颜色名。

use helixlang::{Cut, Figure, Item, Rgba, compile, svg};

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

fn drawn(src: &str) -> String {
    svg::to_svg(&ok(src))
}

/// 一段字：起笔的 x、量出来的宽、墨、字面。
type Run = (f32, Option<f32>, Rgba, Cut);

fn runs(fig: &Figure) -> Vec<Run> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Text {
                pos,
                text_length,
                color,
                cut,
                ..
            } => Some((pos.x, *text_length, *color, *cut)),
            _ => None,
        })
        .collect()
}

/// 一句话量出来的宽：多色的行里，每段把量出来的宽写在自己身上（下一段的起点
/// 靠它），所以让这句话后面跟一段别的颜色，就把它量出来的数读出来了。
fn measured(words: &str, keys: &str) -> f32 {
    let fig = ok(&format!(
        "text (0, 0) \"{words} [x]{{color=miss}}\" size=16 {keys};"
    ));
    runs(&fig)[0].1.expect("多色的行要带上量出来的宽")
}

#[test]
fn a_plain_run_writes_nothing_it_did_not_before() {
    let out = drawn(r#"text (10, 20) "hello" size=12;"#);
    assert!(!out.contains("font-weight"), "正体不该多写属性：\n{out}");
    assert!(!out.contains("font-style"), "正体不该多写属性：\n{out}");
}

#[test]
fn the_heavy_cut_asks_for_a_weight() {
    let out = drawn(r#"text (10, 20) "[Proposition I]{cut=bold}" size=16;"#);
    assert!(out.contains("font-weight=\"700\""), "{out}");
    assert!(!out.contains("font-style"), "{out}");
}

#[test]
fn the_leaning_cut_asks_for_a_slant() {
    let out = drawn(r#"text (10, 20) "[an equilateral triangle]{cut=italic}" size=16;"#);
    assert!(out.contains("font-style=\"italic\""), "{out}");
    assert!(!out.contains("font-weight"), "{out}");
}

#[test]
fn a_run_can_be_both_at_once() {
    let out = drawn(r#"text (10, 20) "[Notice]{cut=bold-italic}" size=16;"#);
    assert!(out.contains("font-weight=\"700\""), "{out}");
    assert!(out.contains("font-style=\"italic\""), "{out}");
}

#[test]
fn the_heavy_cut_is_measured_wider() {
    let plain = measured("Proposition I", "");
    let bold = measured("[Proposition I]{cut=bold}", "");
    // 内置那份粗体对这句话宽 12px（89.79 → 101.57）：不是四舍五入的差，是
    // 一排字母真的胖了一圈。
    assert!(bold > plain * 1.08, "加粗要真的更宽：{bold} 对 {plain}");
}

#[test]
fn the_leaning_cut_is_measured_the_same() {
    let plain = measured("an equilateral triangle", "");
    let lean = measured("[an equilateral triangle]{cut=italic}", "");
    assert!(
        (lean - plain).abs() < 1e-4,
        "倾角不动进格：{lean} 对 {plain}"
    );
}

#[test]
fn a_colour_inside_a_leaning_line_stays_leaning() {
    let fig = ok(
        r#"text (10, 20) "[To construct an [equilateral triangle]{color=warm} on]{cut=italic}" size=16;"#,
    );
    let runs = runs(&fig);
    assert_eq!(runs.len(), 3, "三段：斜的普通字、斜的暖色字、斜的普通字");
    for (_, _, _, cut) in &runs {
        assert_eq!(*cut, Cut::Italic, "里面那一段也要是斜的");
    }
    assert_eq!(runs[0].2, runs[2].2, "两头是同一句话的墨");
    assert_ne!(runs[1].2, runs[0].2, "中间那段是 `warm`");
}

#[test]
fn the_next_colour_starts_after_the_heavy_word() {
    let plain = runs(&ok(r#"text (0, 100) "MMMM [after]{color=miss}" size=16;"#));
    let bold = runs(&ok(
        r#"text (0, 100) "[MMMM]{cut=bold} [after]{color=miss}" size=16;"#,
    ));
    // 两行里第二段的起点都要落在第一段量出来的宽之后：加粗的宽是另一个数，
    // 起点也就要跟着走。
    let (start, len) = (bold[0].0, bold[0].1.expect("多色的行要带上量出来的宽"));
    assert!(
        bold[1].0 >= start + len - 0.5,
        "第二段压进了第一段：{} 对 {} + {}",
        bold[1].0,
        start,
        len
    );
    assert!(
        bold[1].0 > plain[1].0 + 2.0,
        "四个粗字母要把后面推远：{} 对 {}",
        bold[1].0,
        plain[1].0
    );
}

#[test]
fn a_monospaced_heavy_run_keeps_its_grid() {
    let plain = measured("0123", "mono");
    let bold = measured("[0123]{cut=bold}", "mono");
    assert!(
        (bold - plain).abs() < 1e-4,
        "等宽的粗体是同一套进格：{bold} 对 {plain}"
    );
}

#[test]
fn bold_is_a_cut_not_a_colour() {
    // 不报"没有这个颜色"，就是这两个词在这一格是字面而不是墨。
    ok(r#"text (0, 0) "[x]{cut=bold}";"#);
    ok(r#"text (0, 0) "[x]{cut=bold-italic}";"#);
    let bad = err(r#"text (0, 0) "[x]{color=nosuch}";"#);
    assert!(bad.contains("nosuch"), "{bad}");
}
