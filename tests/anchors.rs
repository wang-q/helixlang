//! Text and its containing shape share the same anchor names.
//! `anchor("a","north_east")` uses the same table as `anchor=north_east`.
//! The base and mid anchors follow the baseline and half the x-height.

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

fn ex() -> f32 {
    helixlang::font::x_height()
}

/// 不写就是基线、贴左：老图一个像素都不动。
#[test]
fn the_default_is_the_baseline_at_the_west_edge() {
    let (x, y, anchor) = text("draw text([7, 9],\"x\") | size(10);");
    assert_eq!((x, y), (7.0, 9.0));
    assert_eq!(anchor, Anchor::West);
}

/// `north` 把上伸线放在点上，`south` 把降部线放在点上：两者都横向居中。
#[test]
fn north_and_south_name_the_sides_of_the_line_box() {
    let (x, y, anchor) = text("draw text([0, 0],\"x\") | size(10) | anchor('north');");
    assert!((y + up() * 10.0).abs() < 1e-3, "{y}");
    assert_eq!((x, anchor), (0.0, Anchor::Center));
    let (_, y, _) = text("draw text([0, 0],\"x\") | size(10) | anchor('south');");
    assert!((y - down() * 10.0).abs() < 1e-3, "{y}");
}

/// `center` 是两维中心：基线抬半个行高，横向退半个字宽。
#[test]
fn center_is_the_middle_of_the_box() {
    let (x, y, anchor) =
        text("draw text([100, 100],\"xx\") | size(10) | anchor('center');");
    let half = -(up() - down()) * 0.5 * 10.0;
    assert!((y - 100.0 - half).abs() < 1e-3, "{y} vs {half}");
    assert_eq!(x, 100.0, "横向由 `Anchor::Center` 表达，点本身不动");
    assert_eq!(anchor, Anchor::Center);
}

/// `west` 是左边缘的中点，不是"贴左、落在基线"——纵向也挪到行心。
#[test]
fn west_is_the_middle_of_the_left_edge() {
    let (x, y, anchor) =
        text("draw text([100, 100],\"x\") | size(10) | anchor('west');");
    assert_eq!(x, 100.0);
    let half = -(up() - down()) * 0.5 * 10.0;
    assert!((y - 100.0 - half).abs() < 1e-3, "{y} vs {half}");
    assert_eq!(anchor, Anchor::West);
}

/// 一个角是两个方向的合成：`north_east` 的横向与 `east` 一样，纵向与 `north` 一样。
#[test]
fn a_corner_adds_the_two_sides_together() {
    let (x, y, anchor) =
        text("draw text([100, 100],\"xx\") | size(10) | anchor('north_east');");
    assert_eq!(x, 100.0, "东端落在点上，字往左排");
    assert!((y - 100.0 + up() * 10.0).abs() < 1e-3, "{y}");
    assert_eq!(anchor, Anchor::East);
}

/// `base` / `base_west` / `base_east` 是基线上的三种：压在基线上，横向三种排法。
#[test]
fn the_baseline_words_keep_a_line_on_its_baseline() {
    for (word, anchor, x) in [
        ("base", Anchor::Center, None),
        ("base_west", Anchor::West, Some(100.0)),
        ("base_east", Anchor::East, None),
    ] {
        let (got_x, y, got) = text(&format!(
            "draw text([100, 100],\"xx\") | size(10) | anchor('{word}');"
        ));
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
    let fig = ok("draw math([0, 0],\"x\") | size(10) | anchor('center');");
    let Item::Math { pos, metrics, .. } = &fig.items[0] else {
        panic!("应该是一个公式");
    };
    let half = -(metrics.ascent - metrics.descent) * 0.5;
    assert!((pos.y - half).abs() < 1e-3, "{} vs {half}", pos.y);
}

/// 形状的锚点与文字的锚点是同一张表：框的四边中点各放一个字，位置就在四条边上。
#[test]
fn a_label_sits_on_the_edge_its_word_names() {
    let fig = ok(
        "draw rect([100, 100]) | size([80, 40]) | name('b') | stroke('none');
 draw text(anchor('b','north'),\"n\") | anchor('south');
 draw text(anchor('b','west'),\"w\") | anchor('east');
",
    );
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
        let msg = err(&format!("draw text([0, 0],\"x\") | anchor('{word}');"));
        assert!(
            msg.contains(&format!("Unknown text anchor `{word}`")),
            "{msg}"
        );
    }
    assert!(
        err("draw text([0, 0],\"x\") | anchor('middle');")
            .contains("Unknown text anchor `middle`")
    );
}

/// The removed vertical-only modifier must fail even without a drawing.
#[test]
fn valign_says_what_to_write_instead() {
    for src in [
        "draw text([0,0],'x') | valign('middle');",
        "options() | valign('middle')",
        "valign(text([0,0],'x'),'middle')",
        "each [] as @p { draw math(@p,'x') | valign('middle'); }",
    ] {
        let msg = err(src);
        assert!(msg.contains("UnknownName"), "{src}: {msg}");
        assert!(msg.contains("`anchor('center')`"), "{src}: {msg}");
    }
}

fn shape<'a>(fig: &'a helixlang::Figure, name: &str) -> &'a helixlang::Shape {
    match fig.names.get(name) {
        Some(helixlang::Place::Shape(s)) => s,
        other => panic!("`{name}` 应该是一个形状，实际是 {other:?}"),
    }
}

/// 装字的框也有基线，就是框里那行字的基线：`size=` 定死框，字的基线仍是它自己的。
#[test]
fn a_box_answers_the_baseline_of_its_words() {
    let fig = ok("draw rect([0, 0]) | size([120, 60]) | text(\"Xy\") | name('a');");
    let a = shape(&fig, "a");
    let line = (down() - up()) * 0.5 * 12.0;
    assert!((a.anchor("base").unwrap().y - line).abs() < 1e-3);
    assert!((a.anchor("base_west").unwrap().x + 60.0).abs() < 1e-3);
    assert!((a.anchor("base_east").unwrap().x - 60.0).abs() < 1e-3);
    assert_eq!(
        a.anchor("base").unwrap().y,
        a.anchor("base_east").unwrap().y
    );
}

/// 框被 `min=` 撑高，字还在中间，基线也就不跟着挪。
#[test]
fn a_taller_floor_does_not_move_the_baseline() {
    let fig = ok("draw rect([0, 0]) | text(\"x\") | name('a');
 draw rect([200, 0]) | text(\"x\") | minimum(100) | name('b');");
    let (a, b) = (shape(&fig, "a"), shape(&fig, "b"));
    assert!(
        (a.anchor("base").unwrap().y - b.anchor("base").unwrap().y).abs() < 1e-3,
        "{:?} {:?}",
        a.anchor("base"),
        b.anchor("base")
    );
}

/// 没有字的框没有自己的基线，`base` 就是中心——PGF 的 `coordinate` 形状同此。
#[test]
fn a_box_with_no_words_keeps_its_base_in_the_middle() {
    let fig = ok("draw rect([0, 0]) | size([20, 20]) | name('a');");
    let a = shape(&fig, "a");
    assert_eq!(a.anchor("base").unwrap(), a.center);
}

/// 一个框挂在另一个的 `base_east` 上，两行字就落在一条基线上，框高矮不论。
#[test]
fn two_boxes_chain_on_one_baseline() {
    let fig = ok("draw rect([0, 0]) | size([80, 40]) | text(\"Xy\") | name('a');
 draw rect(beside(anchor('a','base_east'),'right',40)) | text(\"p\") | anchor('base_west') | name('b');");
    let (a, b) = (shape(&fig, "a"), shape(&fig, "b"));
    let (aw, be) = (
        a.anchor("base_east").unwrap(),
        b.anchor("base_west").unwrap(),
    );
    assert!((be.y - aw.y).abs() < 1e-3, "{aw:?} {be:?}");
    assert!((be.x - aw.x - 40.0).abs() < 1e-3, "{aw:?} {be:?}");
}

/// 圆的基线也一样：`base_east` 落在最东那一点的高度上，不是包围盒的角。
#[test]
fn a_circle_answers_its_baseline_on_the_rim() {
    let fig = ok("draw circle([0, 0],30) | text(\"x\") | name('c');");
    let c = shape(&fig, "c");
    let line = (down() - up()) * 0.5 * 12.0;
    let east = c.anchor("base_east").unwrap();
    assert!((east.x - 30.0).abs() < 1e-3, "{east:?}");
    assert!((east.y - line).abs() < 1e-3, "{east:?}");
}

/// 转过 90° 的组里，基线跟着框一起转：`base_east` 成了上方那一点。
#[test]
fn a_turned_group_turns_the_baseline_with_the_box() {
    let fig = ok(
        "draw group() | rotate(90) { draw rect([0, 0]) | size([100, 40]) | text(\"x\") | name('a'); }",
    );
    let a = shape(&fig, "a");
    let line = (down() - up()) * 0.5 * 12.0;
    let east = a.anchor("base_east").unwrap();
    assert!((east.y - 50.0).abs() < 1e-3, "{east:?}");
    assert!((east.x + line).abs() < 1e-3, "{east:?}");
}

/// `mid` 在基线上面半个 x，不是半行高：它量的是小写字母，行盒有多高与它无关。
#[test]
fn mid_is_half_an_x_above_the_baseline() {
    let (x, y, anchor) = text("draw text([100, 100],\"x\") | size(10) | anchor('mid');");
    let shift = -ex() * 0.5 * 10.0;
    assert!((y - 100.0 - shift).abs() < 1e-3, "{y} vs {shift}");
    assert_eq!((x, anchor), (100.0, Anchor::Center));
    // 它既不是基线，也不是两维中心：三个词说的是三条线。
    assert!(y < 100.0, "在基线上面：{y}");
    assert!(y > 100.0 - (up() - down()) * 0.5 * 10.0, "在行心下面：{y}");
}

/// 一条线上三个词：`mid` 横向居中，`mid_west` / `mid_east` 是这条线的两端。
#[test]
fn the_mid_words_keep_one_line_and_three_columns() {
    for (word, anchor, x) in [
        ("mid", Anchor::Center, None),
        ("mid_west", Anchor::West, Some(100.0)),
        ("mid_east", Anchor::East, None),
    ] {
        let (got_x, y, got) = text(&format!(
            "draw text([100, 100],\"xx\") | size(10) | anchor('{word}');"
        ));
        let shift = -ex() * 0.5 * 10.0;
        assert!((y - 100.0 - shift).abs() < 1e-3, "`{word}` 的高度：{y}");
        assert_eq!(got, anchor, "`{word}` 的横向");
        if let Some(x) = x {
            assert_eq!(got_x, x);
        }
    }
}

/// 框也答自己的 `mid`：基线上面半个 x，`min=` 把框撑多高都不挪它。
#[test]
fn a_box_answers_the_middle_of_its_x() {
    let fig = ok(
        "draw rect([0, 0]) | size([120, 60]) | text(\"x\") | name('a');
 draw rect([200, 0]) | text(\"x\") | minimum(200) | name('b');",
    );
    let (a, b) = (shape(&fig, "a"), shape(&fig, "b"));
    let line = (down() - up()) * 0.5 * 12.0 + ex() * 0.5 * 12.0;
    assert!((a.anchor("mid").unwrap().y - line).abs() < 1e-3);
    assert!((a.anchor("mid_west").unwrap().x + 60.0).abs() < 1e-3);
    assert!((a.anchor("mid_east").unwrap().x - 60.0).abs() < 1e-3);
    assert!(
        (a.anchor("mid").unwrap().y - b.anchor("mid").unwrap().y).abs() < 1e-3,
        "框撑高了，mid 还在原处：{:?} {:?}",
        a.anchor("mid"),
        b.anchor("mid")
    );
}

/// 没有字的框没有 x 可量，`mid` 就是中心——与 `base` 同一点，不是"半个 x 上面"。
#[test]
fn a_box_with_no_words_keeps_its_mid_in_the_middle() {
    let fig = ok("draw rect([0, 0]) | size([20, 20]) | name('a');");
    let a = shape(&fig, "a");
    assert_eq!(a.anchor("mid").unwrap(), a.center);
    assert_eq!(a.anchor("mid"), a.anchor("base"));
}

/// 一个框挂在另一个的 `mid_east` 上，两行字的中线就对齐，框高矮不论。
#[test]
fn two_boxes_chain_on_one_mid_line() {
    let fig = ok("draw rect([0, 0]) | size([70, 90]) | text(\"Xy\") | name('a');
 draw rect(beside(anchor('a','mid_east'),'right',30)) | size([60, 50]) | text(\"p\") | anchor('mid_west') | name('b');");
    let (a, b) = (shape(&fig, "a"), shape(&fig, "b"));
    let (ae, bw) = (a.anchor("mid_east").unwrap(), b.anchor("mid_west").unwrap());
    assert!((bw.y - ae.y).abs() < 1e-3, "{ae:?} {bw:?}");
    assert!((bw.x - ae.x - 30.0).abs() < 1e-3, "{ae:?} {bw:?}");
    // 两个框各自的中线也落在同一高度：挂的是同一条线，不是同一个角。
    assert!(
        (a.anchor("mid").unwrap().y - b.anchor("mid").unwrap().y).abs() < 1e-3,
        "{:?} {:?}",
        a.anchor("mid"),
        b.anchor("mid")
    );
}

/// 公式的 `mid` 用外面那个字号的 x：`ex` 是段落的，不是公式自己的。
#[test]
fn a_formula_takes_its_ex_from_the_text_face() {
    let fig = ok("draw math([0, 0],\"x\") | size(10) | anchor('mid');");
    let Item::Math { pos, metrics, .. } = &fig.items[0] else {
        panic!("应该是一个公式");
    };
    let shift = -ex() * 0.5 * 10.0;
    assert!((pos.y - shift).abs() < 1e-3, "{} vs {shift}", pos.y);
    // 公式的盒子比那半个 x 高得多，所以 `mid` 不是它的中心：两个数不一样。
    assert!(
        pos.y < -(metrics.ascent - metrics.descent) * 0.5,
        "{} 应该比行心低",
        pos.y
    );
}

/// 转过 90° 的组里，中线跟着框一起转：`mid_east` 成了上方那一点。
#[test]
fn a_turned_group_turns_the_mid_line_with_the_box() {
    let fig = ok(
        "draw group() | rotate(90) { draw rect([0, 0]) | size([100, 40]) | text(\"x\") | name('a'); }",
    );
    let a = shape(&fig, "a");
    let line = (down() - up()) * 0.5 * 12.0 + ex() * 0.5 * 12.0;
    let east = a.anchor("mid_east").unwrap();
    assert!((east.y - 50.0).abs() < 1e-3, "{east:?}");
    assert!((east.x + line).abs() < 1e-3, "{east:?}");
}
