//! 一段字换一套字面：TikZ 的 `\textbf` 与 `\emph`（`docs/DESIGN.md`）。
//!
//! 两个轴、四个值，都是**另一份字面**，但来路不同：
//!
//! - **加粗**是同一族在同一条变量轴上取的 700。字母真的更宽，一行散文宽出 13%，
//!   所以它必须参与度量：量错了，下一个颜色的起点就错了。
//! - **斜体**换的是**另一族**。CJK 字族没有斜体面：浏览器会替它合成一个假的，
//!   resvg 会干脆让这一段立正，同一份 `.hxs` 于是出两张图。所以斜体走真有斜体
//!   那一份——Arial 与 Times New Roman 的度量孪生——宽度按它自己量；中文留在这
//!   一族没有斜体字形的正体上，正是中文用楷体排强调、不歪宋体的那个做法。
//!
//! 守在这道门上的几条：plain 的字节一个没变（`figures/` 的金样因此没动）、
//! 加粗真的更宽、斜体照自己那一份量、三种颜色套在一行斜体里各自还是斜的、
//! 属性只有 `color=` 与 `cut=` 两个键，`bold` 不会再被当成颜色名。

use helixlang::{Cut, Figure, Font, Item, Rgba, compile, svg};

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
        "draw text([0, 0],\"{words} [x]{{color=miss}}\") | size(16) {keys};"
    ));
    runs(&fig)[0].1.expect("多色的行要带上量出来的宽")
}

#[test]
fn a_plain_run_writes_nothing_it_did_not_before() {
    let out = drawn(r#"draw text([10, 20],"hello") | size(12);"#);
    assert!(!out.contains("font-weight"), "正体不该多写属性：\n{out}");
    assert!(!out.contains("font-style"), "正体不该多写属性：\n{out}");
}

#[test]
fn the_heavy_cut_asks_for_a_weight() {
    let out = drawn(r#"draw text([10, 20],"[Proposition I]{cut=bold}") | size(16);"#);
    assert!(out.contains("font-weight=\"700\""), "{out}");
    assert!(!out.contains("font-style"), "{out}");
}

#[test]
fn the_leaning_cut_asks_for_a_face_that_leans() {
    let out = drawn(
        r#"draw text([10, 20],"[an equilateral triangle]{cut=italic}") | size(16);"#,
    );
    assert!(out.contains("font-style=\"italic\""), "{out}");
    assert!(!out.contains("font-weight"), "{out}");
    // 字族栈的首项必须是真有斜体那一份：只写 `font-style` 而不换族，浏览器会
    // 在没斜体的族上合成一个假的，resvg 会让它立正。
    assert!(out.contains("font-family=\"Arial,"), "{out}");
}

#[test]
fn a_run_can_be_both_at_once() {
    let out = drawn(r#"draw text([10, 20],"[Notice]{cut=bold-italic}") | size(16);"#);
    assert!(out.contains("font-weight=\"700\""), "{out}");
    assert!(out.contains("font-style=\"italic\""), "{out}");
}

/// 形状上的 `cut=bold-italic`：一个字面名是**一个词**，不是 `bold` 减 `italic`。
///
/// 行内那份花括号里，`{cut=bold-italic}` 一直是当一整串读的（按空白切），所以
/// 这句话只在键这一侧坏过：词法把 `-` 当负号的开头，报 "`-` 不是一个数"。TikZ
/// 不必决定这件事——pgfkeys 的值是 `=` 与逗号之间的一整段文字；cetz 从 Typst
/// 拿到它——Typst 的标识符里可以有连字符。这里照后者的边界：连字符两侧都是
/// 字母时才算词的一部分。
#[test]
fn a_label_can_be_both_at_once() {
    let page = drawn(r#"draw rect([0, 0]) | text("Notice") | cut('bold-italic');"#);
    assert!(page.contains("font-weight=\"700\""), "{page}");
    assert!(page.contains("font-style=\"italic\""), "{page}");
    assert!(page.contains("font-family=\"Arial,"), "{page}");

    // 框量的是那一份字：同一句 `Notice`，斜体 34.02，粗斜体 36.67。
    let width = |src: &str| match &ok(src).items[0] {
        Item::Rect { min, max, .. } => max.x - min.x,
        other => panic!("第一件东西应当是框：{other:?}"),
    };
    let lean = width(r#"draw rect([0, 0]) | text("Notice") | cut('italic');"#);
    let heavy = width(r#"draw rect([0, 0]) | text("Notice") | cut('bold-italic');"#);
    assert!(heavy > lean + 2.0, "粗斜体要真的更宽：{heavy} 对 {lean}");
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
fn the_leaning_cut_is_measured_in_the_leaning_face() {
    let words = "an equilateral triangle";
    let plain = measured(words, "");
    let lean = measured(&format!("[{}]{{cut=italic}}", words), "");
    // 量的是它将被画成的那一份，不是正体那一份：差 1.01 px（154.00 对 152.99），
    // 大约 0.7%，两个族在同一句话上的距离。
    let face = Font::builtin_italic().width(words, 16.0);
    assert!(
        (lean - face).abs() < 1e-3,
        "斜体照斜体那份量：{lean} 对 {face}"
    );
    assert!(
        (lean - plain).abs() > 0.5,
        "两份字面宽度不同，量出来的数也不会相同：{lean} 对 {plain}"
    );
    assert!(
        (lean - plain).abs() / plain < 0.02,
        "差得不多，但确实不是同一个数：{}",
        (lean - plain) / plain
    );
}

#[test]
fn a_colour_inside_a_leaning_line_stays_leaning() {
    let fig = ok(
        r#"draw text([10, 20],"[To construct an [equilateral triangle]{color=warm} on]{cut=italic}") | size(16);"#,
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
    let plain = runs(&ok(
        r#"draw text([0, 100],"MMMM [after]{color=miss}") | size(16);"#,
    ));
    let bold = runs(&ok(
        r#"draw text([0, 100],"[MMMM]{cut=bold} [after]{color=miss}") | size(16);"#,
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
    let plain = measured("0123", "| mono()");
    let bold = measured("[0123]{cut=bold}", "| mono()");
    assert!(
        (bold - plain).abs() < 1e-4,
        "等宽的粗体是同一套进格：{bold} 对 {plain}"
    );
}

#[test]
fn bold_is_a_cut_not_a_colour() {
    // 不报"没有这个颜色"，就是这两个词在这一格是字面而不是墨。
    ok(r#"draw text([0, 0],"[x]{cut=bold}");"#);
    ok(r#"draw text([0, 0],"[x]{cut=bold-italic}");"#);
    let bad = err(r#"draw text([0, 0],"[x]{color=nosuch}");"#);
    assert!(bad.contains("nosuch"), "{bad}");
}

/// `cut=plain` 是把一段字从外面那层斜体里拿回正体——两值标记（"斜 / 不斜"）说不出这件事，
/// 所以 `cut` 的四个词是一个集合，不是一个开关。
#[test]
fn a_plain_span_inside_a_leaning_one_stands_up() {
    let fig = ok(
        r#"draw text([0, 0],"[the [sin]{cut=plain} function]{cut=italic}") | size(16);"#,
    );
    let cuts: Vec<Cut> = runs(&fig).iter().map(|run| run.3).collect();
    assert_eq!(cuts, vec![Cut::Italic, Cut::Plain, Cut::Italic]);
}

/// 形状里的字也能有切面：TikZ 把 `font=\itshape` 写在样式里，形状在这儿没有自己的字体，
/// 于是它是个键。两个轴都是另一份字面，框也就跟着那份字的宽走。
#[test]
fn a_label_carries_its_own_cut() {
    let width = |src: &str| {
        let fig = ok(src);
        match &fig.items[0] {
            Item::Rect { min, max, .. } => max.x - min.x,
            other => panic!("第一件东西应当是框：{other:?}"),
        }
    };
    let plain = width(r#"draw rect([0, 0]) | text("Hi");"#);
    let lean = width(r#"draw rect([0, 0]) | text("Hi") | cut('italic');"#);
    let heavy = width(r#"draw rect([0, 0]) | text("Hi") | cut('bold');"#);
    // 两个字只差 0.016 px（17.316 对 17.332），但那是两个数：一个正体、一个 Arial
    // 斜体。框量的是它自己那一份字，不是"差不多"。
    assert!(
        (lean - plain).abs() > 1e-3,
        "框跟着它自己那份字走：{lean} 对 {plain}"
    );
    assert!(
        (lean - plain).abs() < 0.5,
        "两个字看不出差别，但数确实是另一个：{lean} 对 {plain}"
    );
    assert!(heavy > plain + 0.5, "加粗要真的更宽：{heavy} 对 {plain}");

    let cuts: Vec<Cut> = runs(&ok(r#"draw rect([0, 0]) | text("Hi") | cut('italic');"#))
        .iter()
        .map(|run| run.3)
        .collect();
    assert_eq!(cuts, vec![Cut::Italic], "框里那一段字要是斜的");
}

/// 衬线也一样：正体是宋体那一族，斜体是 Times 那一族。差得比无衬线多——同一句
/// `unsigned integer` 从 103.25 落到 86.32——因为 Times 的字母本来就窄，而中文
/// 用楷体排强调时也是换一族、不是把宋体歪一下。
#[test]
fn a_serif_label_leaning_is_another_face() {
    let width = |src: &str| match &ok(src).items[0] {
        Item::Rect { min, max, .. } => max.x - min.x,
        other => panic!("第一件东西应当是框：{other:?}"),
    };
    let plain =
        width(r#"draw rect([0, 0]) | text("unsigned integer") | face('serif');"#);
    let lean = width(
        r#"draw rect([0, 0]) | text("unsigned integer") | face('serif') | cut('italic');"#,
    );
    assert!(
        lean < plain * 0.9,
        "Times 斜体比宋体窄得多：{lean} 对 {plain}"
    );

    let page =
        drawn(r#"draw rect([0, 0]) | text("x") | face('serif') | cut('italic');"#);
    assert!(
        page.contains("font-family=\"Times New Roman,"),
        "衬线斜体的栈要以 Times 打头：{page}"
    );
}

/// 形状里的字还能换字面：TikZ 的 `font=\itshape` 与 `font=\ttfamily` 不只是斜，
/// 是**另一份字**。等宽是一格一格量出来的，衬线比无衬线宽——所以同一个 `font=`
/// 换一个 `face=`，框的宽就变，这不是排版错了，是字真的不一样。
#[test]
fn a_label_can_change_its_face() {
    let width = |src: &str| match &ok(src).items[0] {
        Item::Rect { min, max, .. } => max.x - min.x,
        other => panic!("第一件东西应当是框：{other:?}"),
    };
    let sans = width(r#"draw rect([0, 0]) | text("unsigned") | font(20);"#);
    let serif =
        width(r#"draw rect([0, 0]) | text("unsigned") | font(20) | face('serif');"#);
    let mono =
        width(r#"draw rect([0, 0]) | text("unsigned") | font(20) | face('mono');"#);
    assert!(serif > sans + 1.0, "衬线更宽：{serif} 对 {sans}");
    assert!(mono > sans + 1.0, "八个字母的等宽是八格：{mono} 对 {sans}");

    let page = drawn(r#"draw rect([0, 0]) | text("x") | face('serif');"#);
    assert!(
        page.contains("font-family=\"Noto Serif SC"),
        "衬线要真的写进 SVG：{page}"
    );

    // `mono` 是 `face=mono` 的旧写法：两条路落成同一份图。
    let old = drawn(r#"draw text([0, 0],"0123") | mono();"#);
    let new = drawn(r#"draw text([0, 0],"0123") | face('mono');"#);
    assert_eq!(old, new, "`mono` 与 `face('mono')` 应当一模一样");

    let shape_mono = err(r#"draw rect([0, 0]) | text("unsigned") | mono();"#);
    assert!(
        shape_mono.contains("Key `mono` cannot be used on this statement"),
        "{shape_mono}"
    );
    let row_mono = err(r#"draw row([0, 0],["unsigned"]) | mono();"#);
    assert!(
        row_mono.contains("Key `mono` cannot be used on this statement"),
        "{row_mono}"
    );
    ok(r#"draw row([0, 0],["unsigned"]) | face('mono');"#);
}

/// 三个词之外的写法要说清是哪三个。
#[test]
fn an_unknown_face_names_the_three() {
    let message = err(r#"draw rect([0, 0]) | text("x") | face('oblique');"#);
    assert!(message.contains("`face` accepts"), "{message}");
}
