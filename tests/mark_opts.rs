//! 标注自己的选项：TikZ 的 `label={[red]above:X}`，在这里写 `label=[red]north:"X"`。
//!
//! 标注在 TikZ 里是又一个 node，所以它的选项是一个 node 的选项：一层墨、自己的锚、
//! 一个名字；`pin` 还多一条线，那条线自己也有样子。这门语言里 node 没有选项表
//! （一个形状就是一条语句），所以标注要的那几样另起一小张表，读在 `push_marks`
//! 那一处；表外的键照语句的规矩报「未知的键」。

use helixlang::{Anchor, Item, P, Rgba, Style, compile};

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

fn texts(fig: &helixlang::Figure) -> Vec<(P, Anchor, String, Rgba)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Text {
                pos,
                anchor,
                text,
                color,
                ..
            } => Some((*pos, *anchor, text.clone(), *color)),
            _ => None,
        })
        .collect()
}

fn lines(fig: &helixlang::Figure) -> Vec<(Vec<P>, Style)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, style, .. } => Some((pts.clone(), *style)),
            _ => None,
        })
        .collect()
}

fn colour(name: &str) -> Rgba {
    helixlang::palette::get(name).expect("调色板里有这个名字")
}

fn red() -> Rgba {
    Rgba::rgb(1.0, 0.0, 0.0)
}

/// 一个裸的调色板名就是这段字的墨：TikZ 写 `[red]`，词站在那里代替一个键。
#[test]
fn a_bare_colour_word_is_the_ink() {
    let fig = ok("circle (0, 0) r=20 label=[accent]east:\"X\" stroke=none;");
    assert_eq!(texts(&fig)[0].3, colour("accent"));
}

/// 颜色字面量也站在同一个位置：`[#rrggbb]` 就是 `[red]`，只是墨写出来了。
#[test]
fn a_colour_literal_stands_where_the_word_does() {
    let word = ok("circle (0, 0) r=20 label=[accent]east:\"X\" stroke=none;");
    let hex = ok(&format!(
        "circle (0, 0) r=20 label=[{}]east:\"X\" stroke=none;",
        colour("accent").hex()
    ));
    assert_eq!(
        texts(&word)[0].3.hex(),
        texts(&hex)[0].3.hex(),
        "accent 就是那个十六进制"
    );
    let lit = ok("circle (0, 0) r=20 label=[#ff0000]east:\"X\" stroke=none;");
    assert_eq!(texts(&lit)[0].3, red());
}

/// `color=` 是同一个键写全：与裸色名、字面量三种写法落在同一处。
#[test]
fn color_equals_is_the_same_ink() {
    let bare = ok("circle (0, 0) r=20 label=[accent]east:\"X\" stroke=none;");
    let full = ok("circle (0, 0) r=20 label=[color=accent]east:\"X\" stroke=none;");
    assert_eq!(texts(&bare)[0], texts(&full)[0]);
}

/// `anchor=` 换掉「背对形状」那一边：手册的 `label={[below]180:…}` 是 `anchor=north`。
#[test]
fn anchor_overrides_the_facing_side() {
    let plain = ok("circle (0, 0) r=20 label=180:\"x\" stroke=none;");
    let hung = ok("circle (0, 0) r=20 label=[anchor=north]180:\"x\" stroke=none;");
    let (p0, a0, _, _) = &texts(&plain)[0];
    let (p1, a1, _, _) = &texts(&hung)[0];
    assert_eq!(*a0, Anchor::East, "默认：字的东边贴着边框点");
    assert_eq!(p0.x, -20.0, "两种都在西边中点上");
    assert_eq!(p1.x, -20.0);
    assert_eq!(*a1, Anchor::Center, "`north` 横向居中");
    let top = -helixlang::font::ascent() * 12.0;
    assert!((p1.y - top).abs() < 1e-3, "字盒的顶落在边框点上：{}", p1.y);
    assert!(p1.y < p0.y, "比默认那一份低一截：{} vs {}", p1.y, p0.y);
}

/// `name=` 让那段字的盒子进形状表，后面的一句就能从 `(名字.方位)` 起笔。
#[test]
fn name_makes_the_label_a_shape() {
    let fig = ok("circle (0, 0) r=20 label=[name=la]east:\"X\" stroke=none;\
         line (la.west) (la.east) stroke=accent;");
    let (pts, _) = lines(&fig)
        .into_iter()
        .find(|(pts, _)| pts.len() == 2 && (pts[0].x - 20.0).abs() < 1e-3)
        .expect("有一条从盒子西边起笔的线");
    assert!(
        (pts[0].x - 20.0).abs() < 1e-3 && pts[0].y.abs() < 1e-3,
        "盒子的西边就是圆的东边中点：{:?}",
        pts[0]
    );
    assert!(
        pts[1].x > pts[0].x + 3.0,
        "盒子的东边在字的右侧：{}",
        pts[1].x
    );
    assert!((pts[1].y - pts[0].y).abs() < 1e-3, "两点同一高度");
}

/// `pinedge=` 收一组键，就是一条线的那些：颜色与线宽。
#[test]
fn a_pin_edge_takes_a_lines_look() {
    let fig = ok(
        "circle (0, 0) r=20 pin=[pinedge={stroke=accent width=4}]east:\"X\" stroke=none;",
    );
    let (pts, style) = &lines(&fig)[0];
    assert_eq!(pts.len(), 2, "一条细线");
    assert_eq!(style.stroke, Some(colour("accent")));
    assert_eq!(style.width, 4.0);
}

/// 那条线也带箭头，`shorten=` 啃掉靠形状的那一头。
#[test]
fn a_pin_edge_carries_an_arrow_and_shortens_its_near_end() {
    let plain = ok("circle (0, 0) r=20 pin=east:\"X\" pindistance=40 stroke=none;");
    let armed = ok(
        "circle (0, 0) r=20 pin=[pinedge={arrow=\"<-\" shorten=6} pindistance=40]east:\"X\" \
         stroke=none;",
    );
    assert_eq!(
        lines(&plain)[0].0,
        vec![P::new(20.0, 0.0), P::new(60.0, 0.0)]
    );
    let (pts, style) = &lines(&armed)[0];
    assert_eq!(style.heads.nstart, 1, "起端一支尖");
    assert_eq!(style.heads.nend, 0);
    assert!(
        pts[0].x > 26.0 - 1e-3 && pts[0].x < 60.0,
        "线的起点离开边框：{}",
        pts[0].x
    );
    assert_eq!(pts[1], P::new(60.0, 0.0), "那一头不动");
}

/// 括号里的 `pindistance=` 只管这一支引脚，语句上那个数照旧管别的。
#[test]
fn a_pin_distance_inside_the_bracket_is_that_pins_own() {
    let fig = ok("circle (0, 0) r=20 pindistance=30 pin=east:\"a\" \
         pin=[pindistance=50]west:\"b\" stroke=none;");
    let xs: Vec<f32> = lines(&fig).into_iter().map(|(pts, _)| pts[1].x).collect();
    assert_eq!(xs, [50.0, -70.0], "东边 20+30，西边 -20-50");
}

/// 标注是一段字，它的墨跟着形状的角走：`rotate=90` 也让标注里的字转过去。
#[test]
fn a_label_on_a_turned_box_turns_with_it() {
    let fig = ok("rect (0, 0) size=(80, 40) text=\"main node\" rotate=90 \
         label=[accent]center:\"R\" stroke=none;");
    let Item::Text { rotate, .. } = fig
        .items
        .iter()
        .find(|item| matches!(item, Item::Text { text, .. } if text == "R"))
        .expect("标注那一段字")
    else {
        unreachable!()
    };
    assert_eq!(*rotate, 90.0);
}

/// 手册 251 页那张：一个圆挂七段字，`[below]` 那一份用 `anchor=north` 写。
#[test]
fn the_seven_labels_of_the_manual_fit_one_shape() {
    let fig = ok("circle (0, 0) r=40 text=\"my circle\" \
         label=\"default\" label=60:\"60\" label=south:\"-90\" label=3:\"3\" label=2:\"2\" \
         label=[anchor=north]180:\"180\" label=135:\"135\" stroke=none;");
    let got = texts(&fig);
    let order: Vec<&str> = got.iter().map(|t| t.2.as_str()).collect();
    assert_eq!(
        order,
        ["my circle", "default", "60", "-90", "3", "2", "180", "135"],
        "按写下的次序排"
    );
    // 两度那一跳：2° 的字竖直居中，3° 的用西南角，所以两者一上一下。
    assert_eq!(got[4].1, Anchor::West, "2° 是 west");
    assert_eq!(got[5].1, Anchor::West, "3° 也是 west");
    assert!(got[5].0.y < got[4].0.y, "3° 的低一截");
    assert_eq!(got[6].1, Anchor::Center, "180° 那一份是 anchor=north");
}

/// 错了就说在哪儿：括号里的键不属于标注，`pinedge` 不属于 `label`。
#[test]
fn a_key_outside_the_table_is_reported() {
    let unknown = err("circle (0, 0) r=20 label=[east]\"X\" stroke=none;");
    assert!(unknown.contains("未知的键 `east`"), "{unknown}");
    let edge_on_a_label =
        err("circle (0, 0) r=20 label=[pinedge={width=2}]east:\"X\" stroke=none;");
    assert!(
        edge_on_a_label.contains("`pinedge=` 只给 `pin=`"),
        "{edge_on_a_label}"
    );
    let distance_on_a_label =
        err("circle (0, 0) r=20 label=[pindistance=9]east:\"X\" stroke=none;");
    assert!(
        distance_on_a_label.contains("`pindistance=` 只给 `pin=`"),
        "{distance_on_a_label}"
    );
}

/// 值的形状错了也各有一句：`name=` 要标识，`pinedge=` 要一组键。
#[test]
fn a_value_of_the_wrong_shape_is_reported() {
    let name = err("circle (0, 0) r=20 label=[name]east:\"X\" stroke=none;");
    assert!(name.contains("`name=` 后面要一个标识"), "{name}");
    let edge = err("circle (0, 0) r=20 pin=[pinedge=3]east:\"X\" stroke=none;");
    assert!(edge.contains("`pinedge=` 要一组键"), "{edge}");
    let inner =
        err("circle (0, 0) r=20 pin=[pinedge={colour=accent}]east:\"X\" stroke=none;");
    assert!(inner.contains("colour"), "{inner}");
}

/// 手册的引号写法把整段字放在一对引号里（`"{yes, we can}"`、`"yes{:} we can"`）：引号里的
/// 逗号是字，不是键的分隔；引号里的冒号也是字，不当那个"方位:文字"的冒号。
#[test]
fn a_label_text_may_hold_a_comma_and_a_colon() {
    let comma = ok("rect (0, 0) size=(40, 20) label=\"yes, we can\" stroke=none;");
    assert_eq!(texts(&comma)[0].2, "yes, we can");
    let colon = ok("rect (0, 0) size=(40, 20) label=\"yes: we can\" stroke=none;");
    assert_eq!(texts(&colon)[0].2, "yes: we can");
}

/// 照抄 TikZ 的花括号会多套一层，报一句指回正确的写法。
#[test]
fn the_manuals_braces_are_one_level_too_many() {
    let braces = err("circle (0, 0) r=20 label={[red]north:\"X\"} stroke=none;");
    assert!(braces.contains("去掉花括号"), "{braces}");
    assert!(braces.contains("label=[red]north"), "{braces}");
}
