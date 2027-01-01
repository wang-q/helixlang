//! What the writer is allowed to put in a file.
//!
//! The golden files pin the bytes; these pin two shapes the bytes must keep.
//! A formula used to go out as an `<svg>` inside the `<svg>`, which a browser
//! enters happily and a rasteriser may not — so the first test is that the
//! document is a single one. The second is that flattening did not quietly
//! rescale the formula: the group's corner is the corner the caller asked for.

use helixlang::ir::{Item, Rgba};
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
