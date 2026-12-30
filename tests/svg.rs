//! What the writer is allowed to put in a file.
//!
//! The golden files pin the bytes; these pin two shapes the bytes must keep.
//! A formula used to go out as an `<svg>` inside the `<svg>`, which a browser
//! enters happily and a rasteriser may not — so the first test is that the
//! document is a single one. The second is that flattening did not quietly
//! rescale the formula: the group's corner is the corner the caller asked for.

use helixlang::ir::{Item, MathDraw, Rgba};
use helixlang::{compile, pdf, svg};

fn drawn(src: &str) -> String {
    let figure = match compile(src) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    svg::to_svg(&figure)
}

#[test]
fn a_formula_is_not_a_document_inside_the_document() {
    let out = drawn(
        r#"draw math([40, 60],"x^2", size=16); draw math([40, 20],"\frac{1}{2}", size=16);"#,
    );
    assert_eq!(
        out.matches("<svg").count(),
        1,
        "根之外不该还有 svg：\n{out}"
    );
    assert_eq!(out.matches("</svg>").count(), 1);
    assert!(
        out.matches("<path").count() >= 2,
        "公式的路径要留在文件里：\n{out}"
    );
}

#[test]
fn a_formula_sits_at_the_corner_the_caller_asked_for() {
    let out = drawn(r#"draw math([200, 100],"x", size=20);"#);
    let start =
        out.find("translate(").expect("公式应当写成一条平移的 g") + "translate(".len();
    let rest = &out[start..];
    let end = rest.find(')').expect("translate 要收尾");
    let at: Vec<f32> = rest[..end]
        .split_whitespace()
        .map(|v| v.parse().expect("translate 只有两个数"))
        .collect();
    assert_eq!(at[0], 200.0, "`anchor='base_west'` 的左边就是给的 x");
    assert!(
        at[1] < -100.0 && at[1] > -140.0,
        "y 是基线上移一个 ascent，落在 -100 与 -140 之间，实际 {}",
        at[1]
    );
}

#[test]
fn a_nonpositive_size_ir_formula_is_not_written() {
    use helixlang::ir::Item;

    let mut figure =
        compile(r#"draw math([40, 60],"x", size=16);"#).expect("公式应当编译");
    let Item::Math { size, .. } = &mut figure.items[0] else {
        panic!("没有公式");
    };
    *size = 0.0;
    let out = svg::to_svg(&figure);
    assert!(
        !out.contains("<g transform=\"translate("),
        "零字号公式不输出：\n{out}"
    );
}

#[test]
fn writers_ignore_formula_source_after_compilation() {
    let mut fig =
        compile(r#"draw math([40,60],"\frac{x}{y}",size=16,rotate=23);"#).unwrap();
    let expected = svg::to_svg(&fig);
    let pdf = pdf::to_pdf(&fig).unwrap();
    #[cfg(feature = "png")]
    let png = helixlang::png::to_png(&fig, 2).unwrap();
    for source in ["", r"\unknown", "y"] {
        let Item::Math { latex, style, .. } = &mut fig.items[0] else {
            panic!("Expected a formula")
        };
        *latex = source.into();
        *style = helixlang::MathStyle::Inline;
        assert_eq!(svg::to_svg(&fig), expected);
        assert_eq!(pdf::to_pdf(&fig).unwrap(), pdf);
        #[cfg(feature = "png")]
        assert_eq!(helixlang::png::to_png(&fig, 2).unwrap(), png);
    }
}

#[test]
fn nothing_carries_an_id() {
    let out = drawn(
        r#"draw math([0, 0],"\sqrt{2}", size=14); draw math([0, 40],"\alpha + \beta", size=14);"#,
    );
    assert!(
        !out.contains("id=\""),
        "文件里不该有 id：同一张图的两份公式会撞同一个名字：\n{out}"
    );
}

#[test]
fn all_writers_use_formula_part_colors() {
    let mut figure = compile(r#"draw math([0, 0],"x", size=16, color='warm');"#)
        .expect("公式应当编译");
    let Item::Math { color, parts, .. } = &mut figure.items[0] else {
        panic!("没有公式");
    };
    *color = Rgba::with_alpha(1.0, 0.0, 0.0, 0.25);
    for part in &mut parts.items {
        match part {
            MathDraw::Glyph { color, .. }
            | MathDraw::Line { color, .. }
            | MathDraw::Rect { color, .. }
            | MathDraw::Path { color, .. } => {
                *color = Rgba::with_alpha(0.0, 1.0, 0.0, 0.5)
            }
        }
    }

    let svg = svg::to_svg(&figure);
    assert!(svg.contains("rgba(0,255,0,0.5)"), "{svg}");
    assert!(!svg.contains("rgba(255,0,0,0.25)"), "{svg}");
    let pdf = String::from_utf8_lossy(&pdf::to_pdf(&figure).expect("PDF 应当写出"))
        .into_owned();
    assert!(
        pdf.contains("0 1 0 rg") && pdf.contains("/ca 0.5"),
        "PDF uses MathDraw color including alpha: {pdf}"
    );
    #[cfg(feature = "png")]
    {
        let bytes = helixlang::png::to_png(&figure, 2).unwrap();
        let png = tiny_skia::Pixmap::decode_png(&bytes).unwrap();
        let ink = png.pixels().iter().max_by_key(|p| p.alpha()).unwrap();
        assert_eq!((ink.red(), ink.blue()), (0, 0));
        assert!(ink.green() > 0 && ink.green() == ink.alpha());
        assert!(ink.alpha() <= 128);
    }
}

#[test]
fn math_outline_stroke_width_scales_with_formula_size() {
    let small = drawn(r#"draw math([0, 0],"\angl{ABC}", size=10);"#);
    let large = drawn(r#"draw math([0, 0],"\angl{ABC}", size=30);"#);
    assert!(
        small.contains("stroke-width=\"0.4\""),
        "10px 公式的轮廓线宽应为 0.4：{small}"
    );
    assert!(
        large.contains("stroke-width=\"1.2\""),
        "30px 公式的轮廓线宽应为 1.2：{large}"
    );
}

#[test]
fn svg_and_pdf_clamp_finite_ir_colour_channels() {
    let mut figure =
        compile("draw line([0, 0],[10, 0], stroke='text');").expect("图应当编译");
    let Item::Line { style, .. } = &mut figure.items[0] else {
        panic!("没有路径");
    };
    style.stroke = Some(Rgba::with_alpha(1.5, -0.5, 0.25, 1.0));

    let svg = svg::to_svg(&figure);
    assert!(
        svg.contains("stroke=\"#ff0040\""),
        "SVG 将 RGB 通道钳制到范围内：{svg}"
    );
    let bytes = pdf::to_pdf(&figure).expect("PDF 应当写出");
    let pdf = String::from_utf8_lossy(&bytes);
    assert!(
        pdf.contains("1 0 0.25 RG"),
        "PDF 将 RGB 通道钳制到范围内：{pdf}"
    );
}

/// 点写的是谁的颜色就画谁的。写出端从前给它留了一个 accent 蓝的兜底，那等于替
/// 作者决定了一个颜色；现在没墨的点在编译期就报错，它自己也不画了。
#[test]
fn a_dot_is_written_in_the_colour_it_was_given() {
    let out = drawn("draw point([5, 5],'a', dot=true, fill='warm');");
    assert!(
        out.contains(r##"<circle cx="5" cy="-5" r="2" fill="#ffb861"/>"##),
        "圆点用的是 warm：\n{out}"
    );
    assert!(!out.contains("#73d9ff"), "不该有 accent 兜底：\n{out}");
}

/// 手搓的图元没有编译期把关，写出端也不替它挑颜色：一个都没写就不画。
#[test]
fn a_dot_with_no_colour_is_not_drawn_in_some_other_one() {
    use helixlang::{Figure, Item, P, Style};
    let mut figure = Figure::default();
    figure.items.push(Item::Point {
        pos: P::new(5.0, 5.0),
        name: "a".into(),
        dot: true,
        style: Style::default(),
    });
    let out = svg::to_svg(&figure);
    assert!(!out.contains("<circle"), "没墨的点不该出现：\n{out}");
}

/// `join` and `cap` are independent. SVG defaults to miter with a limit of
/// four line widths, so write TikZ's limit of ten explicitly.
#[test]
fn a_join_writes_its_type_and_keeps_the_ceiling() {
    let out = drawn("draw line([0, 0],[20, 30],[40, 0], width=10);");
    assert!(
        out.contains(r#"stroke-miterlimit="10""#),
        "默认的 miter 要把上限写出来：\n{out}"
    );
    assert!(!out.contains("stroke-linejoin"), "默认值不写：\n{out}");

    let out = drawn("draw line([0, 0],[20, 30],[40, 0], width=10, join='round');");
    assert!(out.contains(r#"stroke-linejoin="round""#), "圆角：\n{out}");
    assert!(
        !out.contains("stroke-miterlimit"),
        "圆角用不上上限：\n{out}"
    );

    let out = drawn("draw line([0, 0],[20, 30],[40, 0], width=10, join='bevel');");
    assert!(out.contains(r#"stroke-linejoin="bevel""#), "斜切：\n{out}");
}

/// 三个端头各有各的名字：TikZ 的 `rect` 就是 SVG 的 `square`，一个说方角、一个说方块。
/// 默认的 `butt` 两处相同，写出来只会让文件多一个默认值。
#[test]
fn a_cap_names_the_end_svg_knows_it_by() {
    let out = drawn("draw line([0, 0],[20, 0], width=10);");
    assert!(!out.contains("stroke-linecap"), "默认的 butt 不写：\n{out}");

    let out = drawn("draw line([0, 0],[20, 0], width=10, cap='rect');");
    assert!(out.contains(r#"stroke-linecap="square""#), "方角：\n{out}");

    let out = drawn("draw line([0, 0],[20, 0], width=10, cap='round');");
    assert!(out.contains(r#"stroke-linecap="round""#), "半圆：\n{out}");
}

/// Draw the full width with `stroke`, then the original width with `double`.
/// Only the first pass fills the face.
#[test]
fn a_doubled_stroke_is_one_path_drawn_twice() {
    let out = drawn(
        "draw line([0, 0],[20, 0], width=2, double='bg', stroke='text', fill='text');",
    );
    assert_eq!(
        out.matches("<path").count(),
        2,
        "双线要写出两个元素：\n{out}"
    );
    assert!(
        out.contains("stroke-width=\"6\""),
        "外圈是三个线宽：\n{out}"
    );
    assert!(out.contains("stroke-width=\"2\""), "芯是一个线宽：\n{out}");
    assert_eq!(
        out.matches("fill=\"none\"").count(),
        1,
        "只有第一遍带面，第二遍是描边：\n{out}"
    );
}

/// 芯宽是第二遍的线宽，边框仍是各一个线宽：外圈 = 2 × 线宽 + 芯。
#[test]
fn a_core_of_its_own_widens_the_doubled_pile() {
    let out =
        drawn("draw line([0, 0],[20, 0], width=2, double=['bg',7], stroke='text');");
    assert!(
        out.contains("stroke-width=\"11\""),
        "外圈是两倍线宽加芯宽：\n{out}"
    );
    assert!(out.contains("stroke-width=\"7\""), "芯是 `core`：\n{out}");
}

/// With `centers=6` and a stroke width of two, the core is four and the outer
/// width is eight (`pgfmanual-en-tikz-actions.tex:563`).
#[test]
fn a_centre_distance_is_the_core_plus_one_border() {
    let out = drawn(
        "draw line([0, 0],[20, 0], width=2, double='bg', centers=6, stroke='text');",
    );
    assert!(
        out.contains("stroke-width=\"8\""),
        "外圈是线宽加中心距：\n{out}"
    );
    assert!(
        out.contains("stroke-width=\"4\""),
        "芯是中心距减线宽：\n{out}"
    );
}

/// Without `centers` the core matches the line width, spacing the strokes two widths apart.
#[test]
fn without_a_centre_distance_the_core_is_the_line_width() {
    let out = drawn("draw line([0, 0],[20, 0], width=2, double='bg', stroke='text');");
    assert!(out.contains("stroke-width=\"6\""), "外圈三个线宽：\n{out}");
    assert!(out.contains("stroke-width=\"2\""), "芯一个线宽：\n{out}");
}

/// miter 的上限总要写出来：SVG 的默认是 4，不是 TikZ 的 10。
#[test]
fn the_miter_ceiling_is_written_and_can_be_moved() {
    let out = drawn("draw line([0, 0],[20, 0],[0, 5], width=4);");
    assert!(
        out.contains(r#"stroke-miterlimit="10""#),
        "默认是十倍线宽：\n{out}"
    );
    let out = drawn("draw line([0, 0],[20, 0],[0, 5], width=4, join=['miter',25]);");
    assert!(
        out.contains(r#"stroke-miterlimit="25""#),
        "写了的数照抄：\n{out}"
    );
}

/// 数圈规则只跟面走：没有面的路径写不写它都一样，所以不写出来。
#[test]
fn the_fill_rule_is_only_written_where_there_is_a_fill() {
    let out =
        drawn("draw line([0, 0],[20, 30],[40, 0], fill='text', fillrule='evenodd');");
    assert!(
        out.contains(r#"fill-rule="evenodd""#),
        "有面才写规则：\n{out}"
    );

    let out =
        drawn("draw line([0, 0],[20, 30],[40, 0], stroke='text', fillrule='evenodd');");
    assert!(!out.contains("fill-rule"), "没有面，规则无从谈起：\n{out}");

    let out = drawn("draw line([0, 0],[20, 30],[40, 0], fill='text');");
    assert!(!out.contains("fill-rule"), "默认的 nonzero 不写：\n{out}");
}

/// `sweep-flag` 是转向的符号，`large-arc` 是转角的大小。两处以前都是"把负差
/// 折成正角、flag 一律写 0"，`0 → −90` 因此画成错方向的四分之一。
#[test]
fn an_arc_writes_its_direction_in_the_sweep_flag() {
    let out = drawn("draw arc([0, 0], r=10, angle=[0,90]);");
    assert!(out.contains("A 10 10 0 0 0"), "逆时针是 0：\n{out}");
    let out = drawn("draw arc([0, 0], r=10, angle=[0,-90]);");
    assert!(out.contains("A 10 10 0 0 1"), "顺时针是 1：\n{out}");
    let out = drawn("draw arc([0, 0], r=10, angle=[0,-270]);");
    assert!(out.contains("A 10 10 0 1 1"), "过半圈、顺时针：\n{out}");
    let out = drawn("draw arc([0, 0], r=10, angle=[0,270]);");
    assert!(out.contains("A 10 10 0 1 0"), "过半圈、逆时针：\n{out}");
}

/// The phase in `dash=[pattern,phase]` has the sign used by SVG's `stroke-dashoffset`.
#[test]
fn a_dash_phase_is_the_offset_into_the_pattern() {
    let out = drawn("draw line([0, 0],[100, 0], dash=[[20,10],10]);");
    assert!(out.contains(r#"stroke-dasharray="20 10""#), "{out}");
    assert!(
        out.contains(r#"stroke-dashoffset="10""#),
        "相位写进偏移：\n{out}"
    );

    let out = drawn("draw line([0, 0],[100, 0], dash=[20,10]);");
    assert!(!out.contains("dashoffset"), "零相位不写：\n{out}");

    let out =
        drawn("draw line([0, 0],[100, 0], dash=[[20,10],5]) | with(dash='solid');");
    assert!(!out.contains("dashoffset"), "没有虚线就没有相位：\n{out}");
}

#[test]
fn text_preserves_measured_edge_and_repeated_spaces() {
    for source in [
        r#"draw text([0,0],"  a b  ", anchor='base_east');"#,
        r#"draw text([0,0],"a  b");"#,
        r#"draw text([0,0],"[a  b]{color=warm} c");"#,
        r#"draw rect([0,0], text="a  b");"#,
        r#"draw row([0,0],["a  b"]);"#,
    ] {
        let output = drawn(source);
        assert!(output.contains("white-space=\"pre\""), "{source}: {output}");
    }
    let output = drawn(r#"draw text([0,0],"a b");"#);
    assert!(!output.contains("white-space="), "{output}");
}

#[test]
fn an_accessible_name_is_escaped_once_and_leaves_source_links_untouched() {
    let src = "draw chart([0,0],[180,90],x_axis=options(window=[1,3])) | scatter(x=[0,2,4],y=[1,2,3]);";
    let chart = helixlang::compile_with_source_map(
        src,
        &helixlang::Vars::new(),
        helixlang::Font::builtin(),
    )
    .unwrap();
    let plain = svg::to_svg_with_source_map(chart.figure(), chart.origins()).unwrap();
    let labeled = svg::with_alt(plain.clone(), "A & B\t<\"C\">\r\n增长").unwrap();
    let attributes =
        " role=\"img\" aria-label=\"A &amp; B&#9;&lt;&quot;C&quot;&gt;&#13;&#10;增长\"";
    assert!(labeled.lines().next().unwrap().contains(attributes));
    assert!(labeled.contains("data-hxs-line="));
    assert_eq!(labeled.replace(attributes, ""), plain);
    assert!(svg::with_alt(labeled, "other").is_err());
    assert!(svg::with_alt(plain.clone(), "\n   ").is_err());
    assert!(
        svg::with_alt(plain, "bad\u{0001}")
            .unwrap_err()
            .contains("U+0001")
    );
    assert!(svg::with_alt("other".into(), "text").is_err());
}

#[test]
fn source_free_formulas_keep_their_ink_when_reordered() {
    let mut fig = compile(r#"draw math([12,36],"a"); draw math([24,36],"b");"#).unwrap();
    let mut expected = fig.clone();
    for item in &mut fig.items {
        let Item::Math { latex, .. } = item else {
            panic!("Expected a formula")
        };
        latex.clear();
    }
    for _ in 0..2 {
        assert_eq!(svg::to_svg(&fig), svg::to_svg(&expected));
        assert_eq!(pdf::to_pdf(&fig).unwrap(), pdf::to_pdf(&expected).unwrap());
        #[cfg(feature = "png")]
        assert_eq!(
            helixlang::png::to_png(&fig, 2).unwrap(),
            helixlang::png::to_png(&expected, 2).unwrap()
        );
        fig.items.swap(0, 1);
        expected.items.swap(0, 1);
    }
}

#[test]
fn formula_fallbacks_and_zero_height_baselines_use_ir() {
    use helixlang::{MathStyle, math};
    let ink = Rgba::rgb(1., 1., 1.);
    for ch in ['汉', '🙂'] {
        let frag = math::fragment(&ch.to_string(), 18., ink, MathStyle::Inline).unwrap();
        assert_eq!(frag.view_box[2], 18.);
        assert!(
            frag.body.contains("<path")
                || frag.body.contains("<image")
                || frag.body.contains(ch)
        );
    }
    let mut layout = math::prepare("x", ink, MathStyle::Inline).unwrap();
    layout.layout.baseline = 0.;
    let frag = layout.fragment(16.);
    assert_eq!(frag.ascent, 0.);
    assert!(frag.view_box[3] > 0.);
    assert!(layout.typeset(16.).metrics.ascent > 0.);
}

#[test]
fn manual_ir_preserves_rule_dashes_across_writers() {
    use helixlang::{Anchor, Bounds, Figure, MathStyle, P, ir::MathLayout};
    let ink = Rgba::rgb(0., 0., 0.);
    let make = |dashed| {
        let parts = MathLayout {
            width: 3.,
            height: 1.,
            depth: 0.,
            baseline: 1.,
            axis: 0.25,
            items: vec![MathDraw::Line {
                x: 0.,
                y: 0.5,
                width: 3.,
                thickness: 0.1,
                color: ink,
                dashed,
            }],
        };
        Figure {
            items: vec![Item::Math {
                pos: P::new(0., 0.),
                anchor: Anchor::West,
                rotate: 0.,
                latex: String::new(),
                size: 20.,
                style: MathStyle::Display,
                color: ink,
                metrics: parts.metrics(20.),
                parts,
            }],
            bounds: Bounds {
                min: P::new(0., 0.),
                max: P::new(60., 20.),
            },
            ..Default::default()
        }
    };
    let dashed = make(true);
    let mut expanded = dashed.clone();
    let Item::Math { parts, .. } = &mut expanded.items[0] else {
        unreachable!()
    };
    parts.baseline = 0.;
    assert_eq!(svg::to_svg(&expanded), svg::to_svg(&dashed));
    assert!(svg::to_svg(&dashed).contains("stroke-dasharray=\"6 6\""));
    let bytes = pdf::to_pdf(&dashed).unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("[6 6] 0 d"));
    #[cfg(feature = "png")]
    {
        let bytes = helixlang::png::to_png(&dashed, 1).unwrap();
        let image = tiny_skia::Pixmap::decode_png(&bytes).unwrap();
        assert_eq!(image.pixel(3, 10).unwrap().alpha(), 255);
        assert_eq!(image.pixel(9, 10).unwrap().alpha(), 0);
    }
}
