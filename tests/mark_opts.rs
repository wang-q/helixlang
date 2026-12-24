//! A mark can have its own options. TikZ's `label={[red]above:X}` corresponds
//! to `label(options() | position("north") | text("X") | color("#ff0000"))`.
//!
//! 标注在 TikZ 里是又一个 node，所以它的选项是一个 node 的选项：一层墨、自己的锚、
//! 一个名字；`pin` 还多一条线，那条线自己也有样子。这门语言里 node 没有选项表
//! （一个形状就是一条语句），所以标注要的那几样另起一小张表，读在 `push_marks`
//! 那一处；表外的键照语句的规矩报「未知的键」。

use helixlang::{Anchor, Cap, Item, P, Rgba, Style, compile};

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

#[test]
fn a_mark_name_cannot_overwrite_an_existing_name() {
    let message = err("draw point([0, 0],'x');
 draw circle([50, 50],10) | label(options() | position('north') | text(\"A\") | name('x'));");
    assert!(message.contains("is already taken"), "{message}");

    let message = err(
        "draw circle([50, 50],10) | label(options() | position('north') | text(\"A\") | name('ink'));",
    );
    assert!(
        message.contains("is reserved for the box up to here"),
        "{message}"
    );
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

/// A label takes a palette name through its own `color` modifier.
#[test]
fn a_palette_name_sets_the_ink() {
    let fig = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | color('accent')) | stroke('none');",
    );
    assert_eq!(texts(&fig)[0].3, colour("accent"));
}

/// The same modifier accepts a hexadecimal color string.
#[test]
fn a_colour_literal_stands_where_the_word_does() {
    let word = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | color('accent')) | stroke('none');",
    );
    let hex = ok(&format!(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | color('{}')) | stroke('none');",
        colour("accent").hex()
    ));
    assert_eq!(
        texts(&word)[0].3.hex(),
        texts(&hex)[0].3.hex(),
        "accent 就是那个十六进制"
    );
    let lit = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | color('#ff0000')) | stroke('none');",
    );
    assert_eq!(texts(&lit)[0].3, red());
}

/// Direct calls and piped calls create the same label options.
#[test]
fn label_color_accepts_both_call_forms() {
    let piped = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | color('accent')) | stroke('none');",
    );
    let full = ok(
        "draw circle([0, 0],20) | label(color(options() | position('east') | text(\"X\"),'accent')) | stroke('none');",
    );
    assert_eq!(texts(&piped)[0], texts(&full)[0]);
}

#[test]
fn a_shape_colour_for_marks_cannot_be_none() {
    let message = err(
        "draw circle([0, 0],20) | color('none') | label(['east',\"X\"]) | stroke('none');",
    );
    assert!(message.contains("Text needs a color"), "{message}");
}

/// Override the side facing the node with `anchor("north")`, as in
/// the manual's `label={[below]180:…}`.
#[test]
fn anchor_overrides_the_facing_side() {
    let plain = ok("draw circle([0, 0],20) | label([180,\"x\"]) | stroke('none');");
    let hung = ok(
        "draw circle([0, 0],20) | label(options() | position(180) | text(\"x\") | anchor('north')) | stroke('none');",
    );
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

/// A named label box can be used by later `anchor` calls.
#[test]
fn name_makes_the_label_a_shape() {
    let fig = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | name('la')) | stroke('none'); draw line(anchor('la','west'),anchor('la','east')) | stroke('accent');",
    );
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

/// `pinedge` 收一组键，就是一条线的那些：颜色与线宽。
#[test]
fn a_pin_edge_takes_a_lines_look() {
    let fig = ok(
        "options() | stroke('accent') | width(4) as @edge;
        draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(@edge)) | stroke('none');",
    );
    let (pts, style) = &lines(&fig)[0];
    assert_eq!(pts.len(), 2, "一条细线");
    assert_eq!(style.stroke, Some(colour("accent")));
    assert_eq!(style.width, 4.0);
}

/// Pin edges also read ordinary line style keys outside the short examples.
#[test]
fn a_pin_edge_takes_dash_and_cap_style_keys() {
    let fig = ok(
        "draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(options() | dash([2,3]) | cap('round'))) | stroke('none');",
    );
    let (_, style) = &lines(&fig)[0];
    assert_eq!(style.dash.unwrap().parts(), &[2.0, 3.0]);
    assert_eq!(style.cap, Cap::Round);
}

/// Pin edges take their line options directly.
#[test]
fn a_pin_edge_refuses_a_nested_style_modifier() {
    let message = err(
        "draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(options() | style(options() | width(2)))) | stroke('none');",
    );
    assert!(
        message.contains("Key `style` cannot be used on this statement"),
        "{message}"
    );
}

/// The leader has an arrow. `shorten` cuts back the end near the shape.
#[test]
fn a_pin_edge_carries_an_arrow_and_shortens_its_near_end() {
    let plain = ok(
        "draw circle([0, 0],20) | pin(['east',\"X\"]) | pindistance(40) | stroke('none');",
    );
    let armed = ok(
        "draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(options() | arrow(\"<-\") | shorten(6)) | pindistance(40)) | stroke('none');",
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

/// 括号里的 `pindistance` 只管这一支引脚，语句上那个数照旧管别的。
#[test]
fn a_pin_distance_inside_the_bracket_is_that_pins_own() {
    let fig = ok(
        "draw circle([0, 0],20) | pindistance(30) | pin(['east',\"a\"]) | pin(options() | position('west') | text(\"b\") | pindistance(50)) | stroke('none');",
    );
    let xs: Vec<f32> = lines(&fig).into_iter().map(|(pts, _)| pts[1].x).collect();
    assert_eq!(xs, [50.0, -70.0], "东边 20+30，西边 -20-50");
}

/// A negative pin distance places its word and line endpoint inside the shape.
#[test]
fn a_negative_pin_distance_moves_the_pin_inward() {
    let fig = ok(
        "draw circle([0, 0],20) | pin(['east',\"X\"]) | pindistance(-5) | stroke('none');",
    );
    let (pts, _) = &lines(&fig)[0];
    assert_eq!(pts, &[P::new(20.0, 0.0), P::new(15.0, 0.0)]);
    assert_eq!(texts(&fig)[0].0.x, 15.0);
}

/// A negative shortening amount starts the pin edge inside its shape.
#[test]
fn a_negative_pin_shorten_extends_the_edge_into_the_shape() {
    let fig = ok(
        "draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(options() | shorten(-6))) | pindistance(40) | stroke('none');",
    );
    let (pts, _) = &lines(&fig)[0];
    assert_eq!(pts, &[P::new(14.0, 0.0), P::new(60.0, 0.0)]);
}

/// Shortening past the word endpoint crosses it and reverses the edge segment.
#[test]
fn pin_shorten_past_its_distance_reverses_the_edge() {
    let fig = ok(
        "draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(options() | shorten(60))) | pindistance(40) | stroke('none');",
    );
    let (pts, _) = &lines(&fig)[0];
    assert_eq!(pts, &[P::new(80.0, 0.0), P::new(60.0, 0.0)]);
}

/// 标注是一段字，它自己是一个 node：形状自己转了，字仍站着。手册 251 页那张
/// `[red]center:R` 里 `main node` 转了 90°、红 R 是正的，量过 PDF 的矢量。
#[test]
fn a_label_on_a_turned_box_stands_up() {
    let fig = ok(
        "draw rect([0, 0]) | size([80, 40]) | text(\"main node\") | rotate(90) | label(options() | position('center') | text(\"R\") | color('accent')) | stroke('none');",
    );
    let Item::Text { rotate, pos, .. } = fig
        .items
        .iter()
        .find(|item| matches!(item, Item::Text { text, .. } if text == "R"))
        .expect("标注那一段字")
    else {
        unreachable!()
    };
    assert_eq!(*rotate, 0.0, "形状的 `rotate` 到不了标注");
    assert_eq!(pos.x, 0.0, "仍在框心");
}

/// The outer group's `rotate` turns the entire picture, including annotations.
#[test]
fn a_label_in_a_turned_group_turns_with_the_picture() {
    let fig = ok(
        "draw group() | rotate(30) { draw rect([0, 0]) | size([80, 40]) | text(\"main node\") | label(options() | position('center') | text(\"R\") | color('accent')) | stroke('none'); }",
    );
    let Item::Text { rotate, .. } = fig
        .items
        .iter()
        .find(|item| matches!(item, Item::Text { text, .. } if text == "R"))
        .expect("标注那一段字")
    else {
        unreachable!()
    };
    assert!((rotate - 30.0).abs() < 1e-3, "{rotate}");
}

/// On manual page 251 the circle has seven labels. Use `anchor("north")` for `[below]`.
#[test]
fn the_seven_labels_of_the_manual_fit_one_shape() {
    let fig = ok(
        "draw circle([0, 0],40) | text(\"my circle\") | label(\"default\") | label([60,\"60\"]) | label(['south',\"-90\"]) | label([3,\"3\"]) | label([2,\"2\"]) | label(options() | position(180) | text(\"180\") | anchor('north')) | label([135,\"135\"]) | stroke('none');",
    );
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
    let unknown = err(
        "draw circle([0, 0],20) | label(options() | text(\"X\") | east()) | stroke('none');",
    );
    assert!(
        unknown.contains("UnknownName") && unknown.contains("east"),
        "{unknown}"
    );
    let edge_on_a_label = err(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | pinedge(options() | width(2))) | stroke('none');",
    );
    assert!(
        edge_on_a_label.contains("`pinedge` is only for `pin`"),
        "{edge_on_a_label}"
    );
    let distance_on_a_label = err(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | pindistance(9)) | stroke('none');",
    );
    assert!(
        distance_on_a_label.contains("`pindistance` is only for `pin`"),
        "{distance_on_a_label}"
    );
}

/// `name` requires text and `pinedge` requires an options value.
#[test]
fn a_value_of_the_wrong_shape_is_reported() {
    let name = err(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | name(3)) | stroke('none');",
    );
    assert!(name.contains("`name` requires nonempty text"), "{name}");
    let edge = err(
        "draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(3)) | stroke('none');",
    );
    assert!(
        edge.contains("`pinedge` requires an options value"),
        "{edge}"
    );
    let inner = err(
        "draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(options() | colour('accent'))) | stroke('none');",
    );
    assert!(inner.contains("colour"), "{inner}");
}

/// 手册的引号写法把整段字放在一对引号里（`"{yes, we can}"`、`"yes{:} we can"`）：引号里的
/// 逗号是字，不是键的分隔；引号里的冒号也是字，不当那个"方位:文字"的冒号。
#[test]
fn a_label_text_may_hold_a_comma_and_a_colon() {
    let comma = ok(
        "draw rect([0, 0]) | size([40, 20]) | label(\"yes, we can\") | stroke('none');",
    );
    assert_eq!(texts(&comma)[0].2, "yes, we can");
    let colon = ok(
        "draw rect([0, 0]) | size([40, 20]) | label(\"yes: we can\") | stroke('none');",
    );
    assert_eq!(texts(&colon)[0].2, "yes: we can");
}

/// TikZ option lists are not HelixExpr arrays.
#[test]
fn reject_tikz_option_lists_inside_a_group() {
    let braces =
        err("draw circle([0, 0],20) | label({[red]north:\"X\"}) | stroke('none');");
    assert!(braces.contains("at `red` (Syntax)"), "{braces}");
}

fn rects(fig: &helixlang::Figure) -> Vec<(P, P, Style)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Rect {
                min, max, style, ..
            } => Some((*min, *max, *style)),
            _ => None,
        })
        .collect()
}

/// `draw` 给这段字画一圈自己的框：TikZ 的 node 边框，四边各留 `inner sep`
/// （`pgfmoduleshapes.code.tex:888-889` 的初值是 `.3333em`），这里默认三分之一个字。
#[test]
fn a_draw_on_a_label_frames_its_words() {
    let fig = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | outline()) | stroke('none');",
    );
    let (min, max, style) = rects(&fig)[0];
    let (pos, _, _, _) = &texts(&fig)[0];
    let pad = 12.0 / 3.0;
    assert_eq!(style.stroke, Some(colour("text")), "框与字同一个墨");
    assert!(
        (min.x - 20.0).abs() < 1e-3,
        "框的西边落在边框点上：{}",
        min.x
    );
    let w = helixlang::text_width("X", 12.0);
    assert!(
        (max.x - (pos.x + w + pad)).abs() < 1e-3,
        "东边是字的宽再加一圈：{}，字宽 {}",
        max.x,
        w
    );
    assert!(
        (min.y - (pos.y - 12.0 * helixlang::font::descent() - pad)).abs() < 1e-3,
        "下边是字盒的下沿再加一圈：{}",
        min.y
    );
}

/// The mark's `inset` and `width` set its own padding and stroke width.
#[test]
fn inset_and_width_are_the_frames_own() {
    let tight = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | outline() | inset(1)) | stroke('none');",
    );
    let wide = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | outline() | inset(1) | width('thick')) | stroke('none');",
    );
    let a = rects(&tight)[0];
    let b = rects(&wide)[0];
    assert!(
        (a.0.x - 20.0).abs() < 1e-3 && (b.0.x - 20.0).abs() < 1e-3,
        "近边不动"
    );
    assert!(
        (b.2.width - 1.6870072).abs() < 1e-3,
        "`thick` 是 0.8pt：{}",
        b.2.width
    );
    assert!(
        (b.1.x - a.1.x).abs() < 1e-3,
        "`width` 不动框的大小：{} vs {}",
        a.1.x,
        b.1.x
    );
    // frame 的字往里让了一个 `inset`；不写 `draw` 时字边就贴着边框点。
    let pad = 12.0 / 3.0;
    let bare = ok("draw circle([0, 0],20) | label(['east',\"X\"]) | stroke('none');");
    let framed = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | outline()) | stroke('none');",
    );
    assert!((texts(&framed)[0].0.x - (texts(&bare)[0].0.x + pad)).abs() < 1e-3);
}

/// `anchor("name","west")` follows the full frame of a boxed label.
#[test]
fn a_framed_label_is_named_by_its_frame() {
    let framed = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | outline() | name('la')) | stroke('none'); draw line(anchor('la','west'),[0, 40]) | stroke('accent');",
    );
    let (pts, _) = lines(&framed)
        .into_iter()
        .find(|(p, _)| p.len() == 2 && (p[1].y - 40.0).abs() < 1e-3)
        .expect("一条从框的西边起笔的线");
    assert!(
        (pts[0].x - 20.0).abs() < 1e-3,
        "框的西边就是圆的东沿：{}",
        pts[0].x
    );
}

/// 手册 250 页那一对：同一句话，第二张多写 `absolute`。形状转了 80°，没有
/// `absolute` 时标注去它自己的 east（纸上朝下偏右），有了就去纸上的正东。
#[test]
fn the_manuals_absolute_pair_moves_the_place_not_the_words() {
    let body = "draw rect([0, 0]) | size([80, 26]) | text(\"main node\") | stroke('none') | rotate(-80)";
    let local = ok(&format!(
        "{body} | label(options() | position('east') | text(\"label\") | color('#ff0000') | outline());"
    ));
    let paper = ok(&format!(
        "{body} | label(options() | position('east') | text(\"label\") | color('#ff0000') | outline() | absolute());"
    ));
    let find = |fig: &helixlang::Figure| {
        let item = fig
            .items
            .iter()
            .find(|item| matches!(item, Item::Text { text, .. } if text == "label"))
            .expect("标注那一段字");
        match item {
            Item::Text { pos, rotate, .. } => (*pos, *rotate),
            _ => unreachable!(),
        }
    };
    let (a, ra) = find(&local);
    let (b, rb) = find(&paper);
    assert_eq!(ra, 0.0, "两张的字都站着");
    assert_eq!(rb, 0.0);
    assert!(
        a.y < -20.0,
        "没有 `absolute`：去了转过的东边，在下方 {}",
        a.y
    );
    let bare = ok(&format!("{body} | label(['east',\"label\"]);"));
    let (flat, _, _, _) = &texts(&bare)[0];
    assert!(
        (b.y - flat.y).abs() < 1e-3,
        "有了 `absolute`：在正东，与不转时同一个高度"
    );
    assert!(b.x > a.x, "{} vs {}", a.x, b.x);
    for fig in [&local, &paper] {
        let (min, max, _) = rects(fig)[0];
        assert!(
            max.x - min.x < 60.0 && max.y - min.y < 30.0,
            "框是正的、贴着字：{} × {}",
            max.x - min.x,
            max.y - min.y
        );
    }
}

/// The outer group's `rotate` turns the frame into a closed four-corner path.
#[test]
fn a_frame_turns_with_the_picture() {
    let fig = ok(
        "draw group() | rotate(30) { draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | outline()) | stroke('none'); }",
    );
    let frame = fig
        .items
        .iter()
        .find_map(|item| match item {
            Item::Line { pts, closed, .. } if *closed && pts.len() == 4 => {
                Some(pts.clone())
            }
            _ => None,
        })
        .expect("一圈四角的框");
    // 四条边的长与不转时一样，只是转了 30°；离形状最近的那一只角落在
    // 转过的边框点上——纸上它是东南角，字的锚也从东南来。
    let plain = ok(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | outline()) | stroke('none');",
    );
    let (min, max, _) = rects(&plain)[0];
    let (w, h) = (max.x - min.x, max.y - min.y);
    let side = |a: P, b: P| ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
    let mut seen: Vec<f32> =
        (0..4).map(|i| side(frame[i], frame[(i + 1) % 4])).collect();
    let mut want = vec![w, h, w, h];
    seen.sort_by(|a, b| a.partial_cmp(b).unwrap());
    want.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for (got, want) in seen.iter().zip(&want) {
        assert!((got - want).abs() < 0.01, "{} vs {}", got, want);
    }
    let (sin, cos) = 30f32.to_radians().sin_cos();
    let point = P::new(20.0 * cos, 20.0 * sin);
    assert!(
        frame
            .iter()
            .any(|p| (p.x - point.x).abs() < 0.01 && (p.y - point.y).abs() < 0.01),
        "转过的东沿该有框的一角：{:?}，实得 {:?}",
        point,
        frame
    );
}

/// Frame options require `outline()`, which takes no extra arguments.
#[test]
fn a_frame_key_without_a_frame_is_reported() {
    let inset = err(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | inset(3)) | stroke('none');",
    );
    assert!(inset.contains("has no `outline`"), "{inset}");
    let width = err(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | width(2)) | stroke('none');",
    );
    assert!(width.contains("has no `outline`"), "{width}");
    let valued = err(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | outline('red')) | stroke('none');",
    );
    assert!(
        valued.contains("Arity") && valued.contains("outline"),
        "{valued}"
    );
}
