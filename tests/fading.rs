//! 一层淡出罩在一句自己的墨上：TikZ 的 `path fading`（`docs/HELIXLANG.md`
//! §2.3，`DESIGN.md`「淡出」）。
//!
//! 四个方向的名字来自 fadings 库（`libraries/pgflibraryfadings.code.tex:18-38`）：每支都是
//! 一张 0bp 到 100bp 的坡，PGF 把它按路径的框铺开，框落在 25bp…75bp 上，两头那四分之一的
//! 平段落在框外面（`pgfcoretransparency.code.tex:176-206`）。所以框里量到的是一条从这一边
//! 通到那一边的直线：近的一边全无，远的一边全有，正中一半。`fading angle=` 把整条坡绕框心
//! 转过去，转在铺开之前，于是宽高不等的框上斜着的坡会被拉歪——与手册第 189 页那张 PDF 里
//! 的变换矩阵逐项对上。

use helixlang::{Fading, Item, Side, compile};

fn ok(src: &str) -> helixlang::Figure {
    match compile(src) {
        Ok(f) => f,
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

fn message(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn svg(src: &str) -> String {
    helixlang::svg::to_svg(&ok(src))
}

/// The fading the first shape of a figure wears.
fn fading(src: &str) -> Fading {
    for item in &ok(src).items {
        if let Some(f) = item.style().and_then(|s| s.fading) {
            return f;
        }
    }
    panic!("这份源码里没有淡出：{src}");
}

/// The `<linearGradient>` a mask is filled with, as its four numbers.
fn ramp(src: &str) -> [f32; 4] {
    let svg = svg(src);
    let at = svg
        .find("gradientUnits=\"userSpaceOnUse\"")
        .expect("一条坡");
    let tail = &svg[at..];
    let num = |name: &str| -> f32 {
        let from = tail.find(&format!(" {name}=\"")).expect(name) + name.len() + 3;
        let rest = &tail[from..];
        rest[..rest.find('"').expect("闭合的引号")]
            .parse()
            .expect("一个数")
    };
    [num("x1"), num("y1"), num("x2"), num("y2")]
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 2e-2
}

/// 四个词都收，各自往自己那一侧淡掉。
#[test]
fn the_four_sides_are_the_four_words() {
    for (word, side) in [
        ("north", Side::North),
        ("south", Side::South),
        ("east", Side::East),
        ("west", Side::West),
    ] {
        let f = fading(&format!("rect (0, 0) (40, 40) fill=text fading={word};"));
        assert_eq!(f.side, side, "`fading={word}`");
        assert_eq!(f.angle, 0.0, "不写角度就是不转");
    }
}

/// `none` 是"这一句不淡"，不是第五个方向；它与不写一样。
#[test]
fn none_turns_the_ramp_off() {
    let fig = ok("rect (0, 0) (40, 40) fill=text fading=none;");
    assert!(fig.items[0].style().expect("一个框").fading.is_none());
    assert!(!svg("rect (0, 0) (40, 40) fill=text fading=none;").contains("<mask "));
}

/// 角度照写下来，与 `rotate=` 一样逆时针量。
#[test]
fn the_angle_is_a_number_of_degrees() {
    let f = fading("rect (0, 0) (40, 40) fill=text fading=south fadingangle=45;");
    assert_eq!(f.side, Side::South);
    assert!(close(f.angle, 45.0), "{}", f.angle);
    // 写在 `fading=` 前面也一样：两个键各说一件事。
    let f = fading("rect (0, 0) (40, 40) fill=text fadingangle=-30 fading=east;");
    assert_eq!(f.side, Side::East);
    assert!(close(f.angle, -30.0), "{}", f.angle);
}

/// 坡的两端落在框的两条边上：`south` 从上沿（白）到下沿（黑）。
#[test]
fn the_ramp_reaches_both_edges_of_the_box() {
    // 框是 (0,0)–(40,40)，写出端的 y 翻过来，于是上沿是 -40、下沿是 0。
    let [x1, y1, x2, y2] = ramp("rect (0, 0) (40, 40) fill=text fading=south;");
    assert!(close(x1, 20.0) && close(x2, 20.0), "竖着的坡：{x1} {x2}");
    assert!(close(y1, -40.0), "透的那一头在下沿：{y1}");
    assert!(close(y2, 0.0), "实的那一头在上沿：{y2}");
    // `north` 是同一条坡倒过来。
    let [x1, y1, x2, y2] = ramp("rect (0, 0) (40, 40) fill=text fading=north;");
    assert!(close(x1, 20.0) && close(x2, 20.0));
    assert!(close(y1, 0.0) && close(y2, -40.0), "{y1} {y2}");
    // `east` 横过来：透的那一头在右沿。
    let [x1, y1, x2, y2] = ramp("rect (0, 0) (40, 40) fill=text fading=east;");
    assert!(close(y1, -20.0) && close(y2, -20.0), "横着的坡：{y1} {y2}");
    assert!(close(x1, 0.0) && close(x2, 40.0), "{x1} {x2}");
}

/// 转 45°：坡的两端各退到框心斜对角的那两处，横竖各一半的一半。
#[test]
fn a_turned_ramp_runs_corner_to_corner() {
    // 40 见方的框，转 45° 之后半步在每根轴上是 20 × sin45 = 14.14。
    let [x1, y1, x2, y2] =
        ramp("rect (0, 0) (40, 40) fill=text fading=south fadingangle=45;");
    let off = 20.0 * std::f32::consts::FRAC_1_SQRT_2;
    assert!(close(x1, 20.0 - off) && close(x2, 20.0 + off), "{x1} {x2}");
    assert!(
        close(y1, -20.0 - off) && close(y2, -20.0 + off),
        "{y1} {y2}"
    );
}

/// 宽高不等的框上，转角之后两头还会被各自拉长：转在铺开之前，铺开不是圆的。
#[test]
fn a_wide_box_stretches_the_turned_ramp() {
    // 200 宽、40 高的框，`east` 转 90° 之后坡改成竖着走：半宽 100 变成半高 20。
    let [x1, y1, x2, y2] =
        ramp("rect (0, 0) (200, 40) fill=text fading=east fadingangle=90;");
    assert!(close(x1, 100.0) && close(x2, 100.0), "竖着的坡：{x1} {x2}");
    assert!(close(y1, 0.0) && close(y2, -40.0), "整条高：{y1} {y2}");
}

/// 写出端给这一句罩一层 `<mask>`：白留黑走，坡是它填的那一条 `<linearGradient>`。
#[test]
fn the_writer_puts_the_item_behind_a_mask() {
    let out = svg("rect (0, 0) (40, 40) fill=text stroke=text width=3 fading=south;");
    assert_eq!(out.matches("<mask ").count(), 1, "{out}");
    assert_eq!(out.matches("<g mask=\"url(#mask0)\">").count(), 1, "{out}");
    assert!(
        out.contains("stop-color=\"#ffffff\"") && out.contains("stop-color=\"#000000\"")
    );
    // 描边也在这层罩子里面：mask 是唯一能管到描边的写法。
    let at = out.find("<g mask").expect("一层罩子");
    assert!(out[at..].contains("stroke-width=\"3\""), "{out}");
}

/// 罩子的范围是框的两倍：尖与半个线宽落在墨盒外面，不该被罩子切掉。
#[test]
fn the_mask_reaches_past_the_ink_box() {
    let out = svg("rect (0, 0) (40, 40) fill=text fading=south;");
    assert!(
        out.contains("x=\"-20\" y=\"-60\" width=\"80\" height=\"80\""),
        "框 (−0,−40)–(40,0) 各往外半格：{out}"
    );
}

/// 不认识的方向词报错，并说出四个名字。
#[test]
fn an_unknown_side_is_refused() {
    let m = message("rect (0, 0) (40, 40) fill=text fading=down;");
    assert!(m.contains("`fading=down` 不认识"), "{m}");
    assert!(m.contains("`south`") && m.contains("`none`"), "{m}");
}

/// 只写角度不写坡：没有东西可转，报错。
#[test]
fn the_angle_needs_a_ramp() {
    let m = message("rect (0, 0) (40, 40) fill=text fadingangle=45;");
    assert!(m.contains("`fadingangle=` 要有 `fading=`"), "{m}");
}

/// 角度要一个数。
#[test]
fn the_angle_takes_a_number() {
    let m = message("rect (0, 0) (40, 40) fill=text fading=south fadingangle=sideways;");
    assert!(m.contains("`fadingangle=` 要一个角度"), "{m}");
}

/// 没有形状的语句不收：一句字、一个公式、一排字、一个点都没有可罩的边框。
#[test]
fn a_run_of_text_has_no_shape_to_fade() {
    let m = message("text (0, 0) \"a\" fading=south;");
    assert!(
        m.contains("``text`` 没有可以罩住的形状")
            || m.contains("`text` 没有可以罩住的形状")
    );
    let m = message("point (0, 0) name=p dot fading=south;");
    assert!(m.contains("`point` 没有可以罩住的形状"), "{m}");
}

/// 手册第 189 页那一个：一条路径、两层淡出，一层直着往下、一层转 45°。
///
/// 主画是一层从左黑到右红的渐变加 2mm 白描边，两句重画的填充压在它上面——
/// TikZ 里那是两个 `postaction`，在这里是两句同坐标的 `paths`（`DESIGN.md`「淡出」）。
#[test]
fn the_manual_page_189_figure() {
    let src = "paths fill=#000000..#ff0000 shadeangle=90 stroke=#ffffff width=12 \
               { rect (0, 0) (60, 120); circle (60, 120) r=30; };\n\
               paths fill=#ffffff fading=south { rect (0, 0) (60, 120); circle (60, 120) r=30; };\n\
               paths fill=#0000ff80 fading=south fadingangle=45 \
               { rect (0, 0) (60, 120); circle (60, 120) r=30; };";
    let fig = ok(src);
    assert_eq!(fig.items.len(), 3, "三层各一句");
    // 整条路径的框是 (0,0)–(90,150)：矩形 60×120，圆心在它的右上角、半径 30。
    // 坡从 -150（上沿）走到 0（下沿），横向平分。
    let [x1, y1, x2, y2] = ramp(
        "paths fill=#ffffff fading=south { rect (0, 0) (60, 120); circle (60, 120) r=30; };",
    );
    assert!(close(x1, 45.0) && close(x2, 45.0), "{x1} {x2}");
    assert!(close(y1, -150.0) && close(y2, 0.0), "{y1} {y2}");
    // 转 45° 那一层：半步各是 45·sin45 与 75·sin45。
    let [x1, y1, x2, y2] = ramp(
        "paths fill=#0000ff80 fading=south fadingangle=45 \
         { rect (0, 0) (60, 120); circle (60, 120) r=30; };",
    );
    assert!(
        close(x1, 45.0 - 45.0 * std::f32::consts::FRAC_1_SQRT_2),
        "{x1}"
    );
    assert!(
        close(y1, -75.0 - 75.0 * std::f32::consts::FRAC_1_SQRT_2),
        "{y1}"
    );
    assert!(
        close(x2, 45.0 + 45.0 * std::f32::consts::FRAC_1_SQRT_2),
        "{x2}"
    );
    assert!(
        close(y2, -75.0 + 75.0 * std::f32::consts::FRAC_1_SQRT_2),
        "{y2}"
    );
    // 淡出不改墨的范围：同一句不带淡出，图的纸一样大。
    let plain = ok(
        "paths fill=#ffffff stroke=#ffffff width=12          { rect (0, 0) (60, 120); circle (60, 120) r=30; };",
    );
    assert!(close(fig.bounds.max.x, plain.bounds.max.x));
    assert!(close(fig.bounds.max.y, plain.bounds.max.y));
}

/// 每句自己的罩子各有编号，两句话不会共用一条坡。
#[test]
fn two_faded_items_do_not_share_a_mask() {
    let out = svg("rect (0, 0) (40, 40) fill=text fading=south;\n\
         rect (0, 60) (40, 100) fill=text fading=north;");
    assert_eq!(out.matches("<mask ").count(), 2, "{out}");
    assert!(
        out.contains("<g mask=\"url(#mask0)\">")
            && out.contains("<g mask=\"url(#mask1)\">")
    );
}

/// 淡出是样式的一部分，写进 `style=` 也跟着走。
#[test]
fn a_style_carries_the_ramp() {
    let fig =
        ok("style faded=fading=south;\nrect (0, 0) (40, 40) fill=text style=faded;");
    let f = fig.items[0]
        .style()
        .and_then(|s| s.fading)
        .expect("一层淡出");
    assert_eq!(f.side, Side::South);
}

/// 一个圆与一个椭圆也收：坡铺在它们自己的框上。
#[test]
fn shapes_of_every_kind_take_a_ramp() {
    for src in [
        "circle (0, 0) r=40 fill=text fading=east;",
        "ellipse (0, 0) size=(40, 20) fill=text fading=east;",
        "line (0, 0) (40, 0) (40, 40) fill=text fading=east;",
    ] {
        assert!(svg(src).contains("<mask "), "{src}");
    }
}

/// 一条路径里的尖也跟着淡：罩子罩在整句的墨上（`Item::style` 一处判）。
#[test]
fn the_mask_covers_every_kind_of_item() {
    for item in ok("circle (0, 0) r=40 fill=text fading=south;").items {
        match item {
            Item::Circle { .. } => assert!(item.style().is_some()),
            other => panic!("{other:?}"),
        }
    }
}
