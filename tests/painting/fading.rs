//! 一层淡出罩在一句自己的墨上：TikZ 的 `path fading`（`docs/HELIXLANG.md`
//! §2.3，`DESIGN.md`「淡出」）。
//!
//! 四个方向的名字来自 fadings 库（`libraries/pgflibraryfadings.code.tex:18-38`）：每支都是
//! 一张 0bp 到 100bp 的坡，PGF 把它按路径的框铺开，框落在 25bp…75bp 上，两头那四分之一的
//! 平段落在框外面（`pgfcoretransparency.code.tex:176-206`）。所以框里量到的是一条从这一边
//! 通到那一边的直线：近的一边全无，远的一边全有，正中一半。`fading angle=` 把整条坡绕框心
//! 转过去，转在铺开之前，于是宽高不等的框上斜着的坡会被拉歪——与手册第 189 页那张 PDF 里
//! 的变换矩阵逐项对上。
//!
//! 径向的四支（`circle with fuzzy edge 10/15/20 percent`、`fuzzy ring 15 percent`，
//! `:39-57`）是同一个铺法：声明里 25bp 的那个圆落到框的内接椭圆上，停点按它折算成半径的
//! 几分之几。`circle` 是中间实、边上淡掉，`ring` 只在边上留一道窄环。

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

/// The side and the angle a straight ramp was written with.
fn straight(src: &str) -> (Side, f32) {
    match fading(src) {
        Fading::Side { side, angle } => (side, angle),
        other => panic!("这一句要的是一条直坡：{other:?}"),
    }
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
        let (got, angle) = straight(&format!(
            "draw rect([0, 0],[40, 40], fill='text', fading='{word}');"
        ));
        assert_eq!(got, side, "`fading='{word}'`");
        assert_eq!(angle, 0.0, "不写角度就是不转");
    }
}

/// `none` 是"这一句不淡"，不是第五个方向；它与不写一样。
#[test]
fn none_turns_the_ramp_off() {
    let fig = ok("draw rect([0, 0],[40, 40], fill='text', fading='none');");
    assert!(fig.items[0].style().expect("一个框").fading.is_none());
    assert!(
        !svg("draw rect([0, 0],[40, 40], fill='text', fading='none');")
            .contains("<mask ")
    );
}

/// The angle increases counterclockwise, as it does for `rotate`.
#[test]
fn the_angle_is_a_number_of_degrees() {
    let (side, angle) =
        straight("draw rect([0, 0],[40, 40], fill='text', fading=['south',45]);");
    assert_eq!(side, Side::South);
    assert!(close(angle, 45.0), "{angle}");
    // Negative angles turn the opposite way.
    let (side, angle) =
        straight("draw rect([0, 0],[40, 40], fill='text', fading=['east',-30]);");
    assert_eq!(side, Side::East);
    assert!(close(angle, -30.0), "{angle}");
}

/// 坡的两端落在框的两条边上：`south` 从上沿（白）到下沿（黑）。
#[test]
fn the_ramp_reaches_both_edges_of_the_box() {
    // 框是 (0,0)–(40,40)，写出端的 y 翻过来，于是上沿是 -40、下沿是 0。
    let [x1, y1, x2, y2] =
        ramp("draw rect([0, 0],[40, 40], fill='text', fading='south');");
    assert!(close(x1, 20.0) && close(x2, 20.0), "竖着的坡：{x1} {x2}");
    assert!(close(y1, -40.0), "透的那一头在下沿：{y1}");
    assert!(close(y2, 0.0), "实的那一头在上沿：{y2}");
    // `north` 是同一条坡倒过来。
    let [x1, y1, x2, y2] =
        ramp("draw rect([0, 0],[40, 40], fill='text', fading='north');");
    assert!(close(x1, 20.0) && close(x2, 20.0));
    assert!(close(y1, 0.0) && close(y2, -40.0), "{y1} {y2}");
    // `east` 横过来：透的那一头在右沿。
    let [x1, y1, x2, y2] =
        ramp("draw rect([0, 0],[40, 40], fill='text', fading='east');");
    assert!(close(y1, -20.0) && close(y2, -20.0), "横着的坡：{y1} {y2}");
    assert!(close(x1, 0.0) && close(x2, 40.0), "{x1} {x2}");
}

/// 转 45°：坡的两端各退到框心斜对角的那两处，横竖各一半的一半。
#[test]
fn a_turned_ramp_runs_corner_to_corner() {
    // 40 见方的框，转 45° 之后半步在每根轴上是 20 × sin45 = 14.14。
    let [x1, y1, x2, y2] =
        ramp("draw rect([0, 0],[40, 40], fill='text', fading=['south',45]);");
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
        ramp("draw rect([0, 0],[200, 40], fill='text', fading=['east',90]);");
    assert!(close(x1, 100.0) && close(x2, 100.0), "竖着的坡：{x1} {x2}");
    assert!(close(y1, 0.0) && close(y2, -40.0), "整条高：{y1} {y2}");
}

/// 写出端给这一句罩一层 `<mask>`：白留黑走，坡是它填的那一条 `<linearGradient>`。
#[test]
fn the_writer_puts_the_item_behind_a_mask() {
    let out = svg(
        "draw rect([0, 0],[40, 40], fill='text', stroke='text', width=3, fading='south');",
    );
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
    let out = svg("draw rect([0, 0],[40, 40], fill='text', fading='south');");
    assert!(
        out.contains("x=\"-20\" y=\"-60\" width=\"80\" height=\"80\""),
        "框 (−0,−40)–(40,0) 各往外半格：{out}"
    );
}

/// 不认识的方向词报错，并说出四个名字。
#[test]
fn an_unknown_side_is_refused() {
    let m = message("draw rect([0, 0],[40, 40], fill='text', fading='down');");
    assert!(m.contains("Unknown `fading='down'`"), "{m}");
    assert!(m.contains("`south`") && m.contains("`none`"), "{m}");
}

/// The direction is required even with an angle.
#[test]
fn the_angle_needs_a_ramp() {
    let m = message("draw rect([0, 0],[40, 40], fill='text', fading=45);");
    assert!(m.contains("`fading` requires a text name"), "{m}");
}

/// `none` names the absence of a ramp, so there is nothing for its angle to turn.
#[test]
fn a_fading_angle_cannot_rotate_no_fading() {
    let m = message("draw rect([0, 0],[40, 40], fill='text', fading=['none',45]);");
    assert!(m.contains("`fading='none'` has no fade to rotate"), "{m}");
}

/// 角度要一个数。
#[test]
fn the_angle_takes_a_number() {
    let m =
        message("draw rect([0, 0],[40, 40], fill='text', fading=['south','sideways']);");
    assert!(m.contains("`fading` requires a numeric angle"), "{m}");
}

/// 没有形状的语句不收：一句字、一个公式、一排字、一个点都没有可罩的边框。
#[test]
fn a_run_of_text_has_no_shape_to_fade() {
    let m = message("draw text([0, 0],\"a\", fading='south');");
    assert!(
        m.contains("has no shape to cover")
            || m.contains("`text` has no shape to cover")
    );
    let m = message("draw point([0, 0],'p', dot=true, fading='south');");
    assert!(m.contains("`point` has no shape to cover"), "{m}");
}

/// 手册第 189 页那一个：一条路径、两层淡出，一层直着往下、一层转 45°。
///
/// 主画是一层从左黑到右红的渐变加 2mm 白描边，两句重画的填充压在它上面——
/// TikZ 里那是两个 `postaction`，在这里是两句同坐标的 `paths`（`DESIGN.md`「淡出」）。
#[test]
fn the_manual_page_189_figure() {
    let src = "draw paths(fill=['#000000','#ff0000'], shading=['axis',90], stroke='#ffffff', width=12)  { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };
 draw paths(fill='#ffffff', fading='south') { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };
 draw paths(fill='#0000ff80', fading=['south',45])  { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };";
    let fig = ok(src);
    assert_eq!(fig.items.len(), 3, "三层各一句");
    // 整条路径的框是 (0,0)–(90,150)：矩形 60×120，圆心在它的右上角、半径 30。
    // 坡从 -150（上沿）走到 0（下沿），横向平分。
    let [x1, y1, x2, y2] = ramp(
        "draw paths(fill='#ffffff', fading='south') { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };",
    );
    assert!(close(x1, 45.0) && close(x2, 45.0), "{x1} {x2}");
    assert!(close(y1, -150.0) && close(y2, 0.0), "{y1} {y2}");
    // 转 45° 那一层：半步各是 45·sin45 与 75·sin45。
    let [x1, y1, x2, y2] = ramp(
        "draw paths(fill='#0000ff80', fading=['south',45])  { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };",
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
        "draw paths(fill='#ffffff', stroke='#ffffff', width=12)          { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };",
    );
    assert!(close(fig.bounds.max.x, plain.bounds.max.x));
    assert!(close(fig.bounds.max.y, plain.bounds.max.y));
}

/// 每句自己的罩子各有编号，两句话不会共用一条坡。
#[test]
fn two_faded_items_do_not_share_a_mask() {
    let out = svg("draw rect([0, 0],[40, 40], fill='text', fading='south');
 draw rect([0, 60],[40, 100], fill='text', fading='north');");
    assert_eq!(out.matches("<mask ").count(), 2, "{out}");
    assert!(
        out.contains("<g mask=\"url(#mask0)\">")
            && out.contains("<g mask=\"url(#mask1)\">")
    );
}

/// A named `style` can supply the fade.
#[test]
fn a_style_carries_the_ramp() {
    let fig = ok(
        "options(fading='south') as @faded;\ndraw rect([0, 0],[40, 40], fill='text', style=@faded);",
    );
    let (side, _) = match fig.items[0]
        .style()
        .and_then(|s| s.fading)
        .expect("一层淡出")
    {
        Fading::Side { side, angle } => (side, angle),
        other => panic!("这一句要的是一条直坡：{other:?}"),
    };
    assert_eq!(side, Side::South);
}

/// 一个圆与一个椭圆也收：坡铺在它们自己的框上。
#[test]
fn shapes_of_every_kind_take_a_ramp() {
    for src in [
        "draw circle([0, 0],40, fill='text', fading='east');",
        "draw ellipse([0, 0], size=[40, 20], fill='text', fading='east');",
        "draw line([0, 0],[40, 0],[40, 40], fill='text', fading='east');",
    ] {
        assert!(svg(src).contains("<mask "), "{src}");
    }
}

/// 一条路径里的尖也跟着淡：罩子罩在整句的墨上（`Item::style` 一处判）。
#[test]
fn the_mask_covers_every_kind_of_item() {
    for item in ok("draw circle([0, 0],40, fill='text', fading='south');").items {
        match item {
            Item::Circle { .. } => assert!(item.style().is_some()),
            other => panic!("{other:?}"),
        }
    }
}

/// 四个径向的名字，各自带着库里声明的那两个停点。
#[test]
fn the_circular_names_are_the_library_declarations() {
    for (word, fade) in [
        (
            "circle with fuzzy edge 10 percent",
            Fading::Circle { solid: 0.90 },
        ),
        (
            "circle with fuzzy edge 15 percent",
            Fading::Circle { solid: 0.85 },
        ),
        (
            "circle with fuzzy edge 20 percent",
            Fading::Circle { solid: 0.80 },
        ),
        ("fuzzy ring 15 percent", Fading::Ring { solid: 0.85 }),
    ] {
        let src = format!("draw rect([0, 0],[40, 40], fill='text', fading=\"{word}\");");
        assert_eq!(fading(&src), fade, "`fading='{word}'`");
    }
}

/// 径向的坡铺在框的内接椭圆上：单位圆的渐变被框的两条半轴放大。
#[test]
fn a_circular_ramp_is_stretched_over_the_box() {
    let out = svg(
        "draw rect([0, 0],[40, 40], fill='text', fading=\"circle with fuzzy edge 15 percent\");",
    );
    assert!(out.contains("<radialGradient "), "{out}");
    // 框是 (0,0)–(40,40)，写出端的 y 翻过来，于是框心是 (20, −20)、半轴各 20。
    assert!(
        out.contains("gradientTransform=\"translate(20 -20) scale(20 20)\""),
        "{out}"
    );
    // 窄框上同一个圆变成横着的椭圆：半轴跟着框走。
    let out = svg(
        "draw rect([0, 0],[200, 40], fill='text', fading=\"circle with fuzzy edge 15 percent\");",
    );
    assert!(
        out.contains("gradientTransform=\"translate(100 -20) scale(100 20)\""),
        "{out}"
    );
}

/// 圆的停点：中间实，八成五以外线性淡到边上。
#[test]
fn the_circle_is_solid_in_the_middle_and_gone_at_the_edge() {
    let out = svg(
        "draw rect([0, 0],[40, 40], fill='text', fading=\"circle with fuzzy edge 15 percent\");",
    );
    assert!(
        out.contains("<stop offset=\"0\" stop-color=\"#ffffff\"/>")
            && out.contains("<stop offset=\"0.85\" stop-color=\"#ffffff\"/>")
            && out.contains("<stop offset=\"1\" stop-color=\"#000000\"/>"),
        "{out}"
    );
}

/// 环的四个停点：中心空、`0.85` 处还是空、`0.925` 最亮、边上又归零。
#[test]
fn the_ring_is_gone_on_both_sides_of_a_thin_band() {
    let out = svg(
        "draw rect([0, 0],[40, 40], fill='text', fading=\"fuzzy ring 15 percent\");",
    );
    let at = out.find("<radialGradient ").expect("一条径向的坡");
    let ramp = &out[at..];
    let stops: Vec<&str> = ramp
        .split("<stop ")
        .skip(1)
        .map(|s| &s[..s.find("/>").expect("一个停点")])
        .collect();
    assert_eq!(stops.len(), 4, "{ramp}");
    assert!(stops[0].contains("offset=\"0\"") && stops[0].contains("#000000"));
    assert!(stops[1].contains("offset=\"0.85\"") && stops[1].contains("#000000"));
    assert!(stops[2].contains("offset=\"0.93\"") && stops[2].contains("#ffffff"));
    assert!(stops[3].contains("offset=\"1\"") && stops[3].contains("#000000"));
}

/// 径向的淡出没有转角可给：角度只转四个方向词写的那条直坡。
#[test]
fn a_circular_ramp_takes_no_angle() {
    let m = message(
        "draw rect([0, 0],[40, 40], fill='text', fading=[\"fuzzy ring 15 percent\",45]);",
    );
    assert!(m.contains("Only a directional `fading`"), "{m}");
}

/// 不认识的名字要报错，并把径向的四个名字一起说出来。
#[test]
fn a_name_the_fadings_library_does_not_have_is_refused() {
    let m = message("draw rect([0, 0],[40, 40], fill='text', fading='circle');");
    assert!(m.contains("Unknown `fading='circle'`"), "{m}");
    assert!(
        m.contains("circle with fuzzy edge 15 percent")
            && m.contains("fuzzy ring 15 percent"),
        "{m}"
    );
}

/// 手册第 188 页那颗按钮：一句话叠四层，从影子到亮边。
///
/// TikZ 那边是这个样式里四个 `preaction` 加主画（`button/.style`，
/// `pgfmanual-en-tikz-actions.tex:1355-1380`）；写下的次序就是叠的次序，所以这里是
/// 四句同坐标的语句：影子、图案、亮面、边环。尺寸照第 188 页 PDF 的矢量量：
/// 大按钮半径 32.15pt（67.8）、小按钮 24.05pt（50.7），影子往右下挪 1mm。
#[test]
fn the_manual_page_188_buttons() {
    let src = " draw circle([138, 54],68, fill='#000000', fading=\"circle with fuzzy edge 20 percent\", opacity=0.5);
 draw circle([132, 60],68, pattern='horizontal-lines-light-blue', fading=\"circle with fuzzy edge 15 percent\");
 draw circle([132, 60],68, fill=['#ffffff','#808080'], shading=['axis',45], fading=\"circle with fuzzy edge 15 percent\", opacity=0.2);
 draw circle([132, 60],68, fill=['#f2f2f2','#333333'], shading=['axis',45], fading=\"fuzzy ring 15 percent\");
 draw circle([66, 84],51, fill='#000000', fading=\"circle with fuzzy edge 20 percent\", opacity=0.5);
 draw circle([60, 90],51, pattern='crosshatch-dots-light-steel-blue', fading=\"circle with fuzzy edge 15 percent\");
 draw circle([60, 90],51, fill=['#ffffff','#808080'], shading=['axis',45], fading=\"circle with fuzzy edge 15 percent\", opacity=0.2);
 draw circle([60, 90],51, fill=['#f2f2f2','#333333'], shading=['axis',45], fading=\"fuzzy ring 15 percent\");";
    let fig = ok(src);
    assert_eq!(fig.items.len(), 8, "两个按钮各四层");
    // 影子是同一颗圆挪了 1mm，填黑、半透明。
    let out = svg(src);
    assert!(
        out.contains("<circle cx=\"138\" cy=\"-54\" r=\"68\" fill=\"#00000080\"/>"),
        "{out}"
    );
    // 图案那一层不带描边：瓦片只画面。
    assert!(out.contains("fill=\"url(#pat0)\""), "{out}");
    assert!(out.contains("fill=\"url(#pat1)\""), "{out}");
    // 中间亮面那一层是两成透明的白到灰。
    assert!(out.contains("stop-color=\"#ffffff33\""), "{out}");
    // 四层各有自己的一层罩子。
    assert_eq!(out.matches("<mask ").count(), 8, "{out}");
}

#[test]
fn fading_covers_the_arrow_even_without_a_visible_shaft() {
    let fig = ok(
        "draw line([0,0],[100,0],stroke='none',arrow=tip('Stealth'),fading='south');",
    );
    assert!(fig.bounds.min.x > 80.);
    let svg = helixlang::svg::to_svg(&fig);
    let (_, masked) = svg.split_once(r#"<g mask="url(#mask0)">"#).unwrap();
    let (body, rest) = masked.split_once("</g>").unwrap();
    assert_eq!(body.matches("<path ").count(), 2);
    assert!(!rest.contains("<path "));
    let pdf = helixlang::pdf::to_pdf(&fig).unwrap();
    assert!(pdf.windows(6).any(|s| s == b"/SMask"));
    #[cfg(feature = "png")]
    {
        let bytes = helixlang::png::to_png(&fig, 4).unwrap();
        let pixels = tiny_skia::Pixmap::decode_png(&bytes).unwrap();
        let mut halves = [0u64; 2];
        for y in 0..pixels.height() {
            for x in 0..pixels.width() {
                halves[usize::from(y >= pixels.height() / 2)] +=
                    u64::from(pixels.pixel(x, y).unwrap().alpha());
            }
        }
        assert!(halves[0] > halves[1] && halves[1] > 0);
    }
}

#[test]
fn nested_masks_skip_empty_ink_and_restart_for_each_document() {
    let source = "draw line([0,0],[100,0],fading='south',arrow='end');
        draw group(opacity=0.5) {
            draw rect([0,0],[10,10],stroke='none',fading='north');
            draw circle([40,40],10,fill='warm',fading='east');
        }
        draw line([0,0],[10,20],fading='west');";
    let out = svg(source);
    assert_eq!(out, svg(source));
    assert_eq!(out.matches("<mask ").count(), 3);
    for n in 0..3 {
        assert_eq!(out.matches(&format!("id=\"mask{n}\"")).count(), 1);
        assert_eq!(out.matches(&format!("url(#mask{n})")).count(), 1);
    }
}
