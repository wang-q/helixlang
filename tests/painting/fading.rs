//! Resolve fading names, angles and layer order from HXS.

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
    for (layer, angle) in fig.items[1..].iter().zip([0., 45.]) {
        let Item::Path { subpaths, style } = layer else {
            panic!("expected two subpaths in one layer");
        };
        assert_eq!(subpaths.len(), 2);
        assert_eq!(
            style.fading,
            Some(Fading::Side {
                side: Side::South,
                angle
            })
        );
    }
    // The overlay layers do not enlarge the stroked base.
    let plain = ok(
        "draw paths(fill='#ffffff', stroke='#ffffff', width=12)          { draw rect([0, 0],[60, 120]); draw circle([60, 120],30); };",
    );
    assert!(close(fig.bounds.max.x, plain.bounds.max.x));
    assert!(close(fig.bounds.max.y, plain.bounds.max.y));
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
        assert_eq!(straight(src), (Side::East, 0.), "{src}");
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
