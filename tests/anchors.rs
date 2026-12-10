//! `anchor=` 在一行字上收九个方位，与形状读的是同一张表（TikZ 的 node anchor）。
//!
//! 老的三分写法（`w` / `c` / `e`）只管横向，纵向一律落在基线：`anchor=c` 读起来像
//! "居中"，实际是"基线居中"，`anchor=e` 也不是"东边中点"。现在一个词说两维：
//! `north` 是行盒的顶、`south` 是底、`center` 是两维中心，`base` 与 `base_west` /
//! `base_east` 留给基线。形状的九点、坐标的 `(a.north_east)` 与这里共用一张表，
//! 所以同一个词在两处指的是同一个点。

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

fn text(src: &str) -> (f32, f32, Anchor) {
    let fig = ok(src);
    let Item::Text { pos, anchor, .. } = &fig.items[0] else {
        panic!("应该是一段文字");
    };
    (pos.x, pos.y, *anchor)
}

fn up() -> f32 {
    helixlang::font::ascent()
}

fn down() -> f32 {
    helixlang::font::descent()
}

/// 不写就是基线、贴左：老图一个像素都不动。
#[test]
fn the_default_is_the_baseline_at_the_west_edge() {
    let (x, y, anchor) = text("text (7, 9) \"x\" size=10;");
    assert_eq!((x, y), (7.0, 9.0));
    assert_eq!(anchor, Anchor::West);
}

/// `north` 把上伸线放在点上，`south` 把降部线放在点上：两者都横向居中。
#[test]
fn north_and_south_name_the_sides_of_the_line_box() {
    let (x, y, anchor) = text("text (0, 0) \"x\" size=10 anchor=north;");
    assert!((y + up() * 10.0).abs() < 1e-3, "{y}");
    assert_eq!((x, anchor), (0.0, Anchor::Center));
    let (_, y, _) = text("text (0, 0) \"x\" size=10 anchor=south;");
    assert!((y - down() * 10.0).abs() < 1e-3, "{y}");
}

/// `center` 是两维中心：基线抬半个行高，横向退半个字宽。
#[test]
fn center_is_the_middle_of_the_box() {
    let (x, y, anchor) = text("text (100, 100) \"xx\" size=10 anchor=center;");
    let half = -(up() - down()) * 0.5 * 10.0;
    assert!((y - 100.0 - half).abs() < 1e-3, "{y} vs {half}");
    assert_eq!(x, 100.0, "横向由 `Anchor::Center` 表达，点本身不动");
    assert_eq!(anchor, Anchor::Center);
}

/// `west` 是左边缘的中点，不是"贴左、落在基线"——纵向也挪到行心。
#[test]
fn west_is_the_middle_of_the_left_edge() {
    let (x, y, anchor) = text("text (100, 100) \"x\" size=10 anchor=west;");
    assert_eq!(x, 100.0);
    let half = -(up() - down()) * 0.5 * 10.0;
    assert!((y - 100.0 - half).abs() < 1e-3, "{y} vs {half}");
    assert_eq!(anchor, Anchor::West);
}

/// 一个角是两个方向的合成：`north_east` 的横向与 `east` 一样，纵向与 `north` 一样。
#[test]
fn a_corner_adds_the_two_sides_together() {
    let (x, y, anchor) = text("text (100, 100) \"xx\" size=10 anchor=north_east;");
    assert_eq!(x, 100.0, "东端落在点上，字往左排");
    assert!((y - 100.0 + up() * 10.0).abs() < 1e-3, "{y}");
    assert_eq!(anchor, Anchor::East);
}

/// `base` / `base_west` / `base_east` 是基线上的三种：形状没有基线，这三词只给字。
#[test]
fn the_baseline_words_keep_a_line_on_its_baseline() {
    for (word, anchor, x) in [
        ("base", Anchor::Center, None),
        ("base_west", Anchor::West, Some(100.0)),
        ("base_east", Anchor::East, None),
    ] {
        let (got_x, y, got) =
            text(&format!("text (100, 100) \"xx\" size=10 anchor={word};"));
        assert_eq!(y, 100.0, "`{word}` 的基线就在点上");
        assert_eq!(got, anchor, "`{word}` 的横向");
        if let Some(x) = x {
            assert_eq!(got_x, x);
        }
    }
}

/// 公式也走这一张表：`center` 用的是引擎量出来的包围盒，不是行盒的估值。
#[test]
fn a_formula_centres_on_its_measured_box() {
    let fig = ok("math (0, 0) \"x\" size=10 anchor=center;");
    let Item::Math { pos, metrics, .. } = &fig.items[0] else {
        panic!("应该是一个公式");
    };
    let half = -(metrics.ascent - metrics.descent) * 0.5;
    assert!((pos.y - half).abs() < 1e-3, "{} vs {half}", pos.y);
}

/// 形状的锚点与文字的锚点是同一张表：框的四边中点各放一个字，位置就在四条边上。
#[test]
fn a_label_sits_on_the_edge_its_word_names() {
    let fig = ok("rect (100, 100) size=(80, 40) name=b stroke=none;\n\
                  text (b.north) \"n\" anchor=south;\n\
                  text (b.west) \"w\" anchor=east;\n");
    let mut texts = fig.items.iter().filter_map(|item| match item {
        Item::Text { pos, .. } => Some(*pos),
        _ => None,
    });
    let n = texts.next().expect("北边那个字");
    assert!((n.y - 120.0 - down() * 12.0).abs() < 1e-3, "{n:?}");
    let w = texts.next().expect("西边那个字");
    assert!((w.x - 60.0).abs() < 1e-3, "{w:?}");
}

/// 老的三分写法不再收：它们只说了一半，留着就有人以为 `c` 是"居中"。
#[test]
fn the_three_way_spelling_is_gone() {
    for word in ["w", "c", "e"] {
        let msg = err(&format!("text (0, 0) \"x\" anchor={word};"));
        assert!(msg.contains(&format!("`anchor={word}` 不认识")), "{msg}");
    }
    assert!(err("text (0, 0) \"x\" anchor=middle;").contains("`anchor=middle`"));
}

/// `valign=` 并进了 `anchor=`，报错里给出今天该写的那一个词。
#[test]
fn valign_says_what_to_write_instead() {
    let msg = err("text (0, 0) \"x\" valign=middle;");
    assert!(msg.contains("`anchor=center`"), "{msg}");
}

/// 形状没有基线：`anchor=base` 在框上报错，不静默当成 `center`。
#[test]
fn a_box_has_no_baseline() {
    let msg = err("rect (0, 0) size=(20, 20) anchor=base;");
    assert!(msg.contains("`anchor=base` 不认识"), "{msg}");
}
