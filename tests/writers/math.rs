//! Check the facade, documented restrictions and cross-format output.
use helixlang::{
    MathStyle,
    ir::{MathPart, Rgba},
    math,
};
const INK: Rgba = Rgba::rgb(1.0, 1.0, 1.0);

#[test]
fn formula_border_ink_can_extend_past_the_advance_even_after_rotation() {
    use helixlang::{Item, bounds_of, ir::MathDraw};
    for angle in [0, 90] {
        let mut fig = helixlang::compile(&format!(
            r#"draw math([100,40],"1",size=20,anchor="base_east",rotate={angle});"#
        ))
        .unwrap();
        let Item::Math { parts, .. } = &mut fig.items[0] else {
            panic!()
        };
        parts.items.push(MathDraw::Rect {
            x: -0.02,
            y: 0.,
            width: 0.04,
            height: parts.height + parts.depth,
            color: INK,
        });
        let [left, _, width, _] = helixlang::svg::formula_fragment(parts, 20.).view_box;
        assert!((left + 0.4).abs() < 0.001, "{left}");
        assert!((left + width - 10.).abs() < 0.001, "{width}");
        let ink = bounds_of(&fig.items, &fig.font).unwrap();
        let advance = fig.bounds;
        let overhang = if angle == 0 {
            advance.min.x - ink.min.x
        } else {
            advance.min.y - ink.min.y
        };
        assert!((overhang - 0.4).abs() < 0.001, "{angle}: {ink:?}");
        assert!((advance.max.x - ink.max.x).abs() < 0.001);
        assert!((advance.max.y - ink.max.y).abs() < 0.001);
    }
}

#[test]
fn deeply_nested_formulas_return_a_diagnostic_at_the_math_statement() {
    let nested =
        |depth: usize| format!("{}x{}", r"\sqrt{".repeat(depth), "}".repeat(depth));
    let supported = format!("draw math([0,0],\"{}\");", nested(32));
    assert!(
        helixlang::compile(&supported).is_ok(),
        "32 nested roots should typeset"
    );

    let excessive = format!("draw math([0,0],\"{}\");", nested(64));
    let diagnostics =
        helixlang::compile(&excessive).expect_err("engine recursion is bounded");
    assert_eq!(diagnostics[0].line, 1);
    assert!(
        diagnostics[0].msg.contains("Formula typesetting failed"),
        "{diagnostics:?}"
    );
}

#[test]
fn formula_commands_are_checked_before_expansion_in_both_outputs() {
    let source = r"α+\frac{1}{\message{x}}";
    for style in [MathStyle::Inline, MathStyle::Display] {
        let err = math::typeset(source, 12.0, INK, style).unwrap_err();
        assert!(err.contains("position 12"), "{err}");
        assert!(
            err.contains("`\\message` is not allowed in a formula"),
            "{err}"
        );
        assert_eq!(math::fragment(source, 12.0, INK, style).err(), Some(err));
    }
}

#[test]
fn the_box_outside_is_still_the_figures_business() {
    for bad in [
        r"\color{red} x",
        r"\textcolor{red}{x}",
        r"\colorbox{red}{x}",
        r"\Huge x",
        r"\normalsize x",
        r"\text{x}",
        r"\hspace{1em} x",
        r"\raisebox{1em}{x}",
        r"\rule{1em}{1em}",
        r"\fbox{x}",
    ] {
        let err = math::typeset(bad, 12.0, INK, MathStyle::Display).expect_err(bad);
        assert!(err.contains("not allowed in a formula"), "{bad}: {err}");
    }
}

/// The measured box of the first (and only) formula a source compiles to.
fn boxed(src: &str) -> helixlang::MathBox {
    let figure = helixlang::compile(src).unwrap_or_else(|d| panic!("{src}: {d:?}"));
    match figure.items.first() {
        Some(helixlang::Item::Math { metrics, .. }) => *metrics,
        other => panic!("expected one formula, got {other:?}"),
    }
}

#[test]
fn a_sum_stacks_its_limits_only_when_it_stands_alone() {
    // Display style puts the limits over and under the operator; text style
    // pushes them to its right. So the standing formula is taller and the
    // inline one is wider — the same formula, two shapes.
    let display = boxed(r#"draw math([0, 0],"\sum_{i=1}^{n} x_{i}", size=20);"#);
    let inline =
        boxed(r#"draw math([0, 0],"\sum_{i=1}^{n} x_{i}", inline=true, size=20);"#);
    assert!(
        display.ascent > inline.ascent + 2.0,
        "display {} vs inline {}",
        display.ascent,
        inline.ascent
    );
    assert!(
        display.width < inline.width - 1.0,
        "display {} vs inline {}",
        display.width,
        inline.width
    );
}

#[test]
fn a_fraction_is_full_size_when_display_and_cramped_when_inline() {
    let display = boxed(r#"draw math([0, 0],"\frac{a}{b}", size=20);"#);
    let inline = boxed(r#"draw math([0, 0],"\frac{a}{b}", inline=true, size=20);"#);
    assert!(
        display.ascent > inline.ascent + 1.0,
        "display {} vs inline {}",
        display.ascent,
        inline.ascent
    );
    assert!(
        display.descent > inline.descent + 1.0,
        "display {} vs inline {}",
        display.descent,
        inline.descent
    );
}

#[test]
fn a_formula_stands_alone_unless_it_asks_for_inline() {
    // The default is display, which is the opposite of TeX's own default: a
    // figure has no prose line to sit inside.
    let plain = boxed(r#"draw math([0, 0],"\sum_{i=1}^{n} x_{i}");"#);
    let inline = boxed(r#"draw math([0, 0],"\sum_{i=1}^{n} x_{i}", inline=true);"#);
    assert!(plain.ascent > inline.ascent + 2.0);
}

#[test]
fn a_flag_requires_a_boolean() {
    let diags =
        helixlang::compile(r#"draw math([0, 0],"x", inline=1);"#).expect_err("value");
    assert!(diags.iter().any(|d| d.msg.contains("boolean")), "{diags:?}");
}

#[test]
fn special_alphabets_resolve_to_embedded_glyphs() {
    for latex in [r"\mathbb{R}", r"\mathcal{F}"] {
        let set = math::typeset(latex, 18.0, INK, MathStyle::Display).expect(latex);
        let mut count = 0;
        for part in &set.parts {
            if let MathPart::Glyph { face, ch, .. } = part {
                let bytes = math::font_bytes(face).expect("embedded math face");
                let font = ttf_parser::Face::parse(&bytes, 0).expect("valid font");
                assert!(font.glyph_index(*ch).is_some(), "{latex}: {face} {ch:?}");
                count += 1;
            }
        }
        assert!(count > 0, "{latex}");
        let src = format!(r#"draw math([0, 0],"{latex}");"#);
        let fig = helixlang::compile(&src).expect("formula compiles");
        assert!(helixlang::pdf::to_pdf(&fig).is_ok(), "{latex}");
        assert!(helixlang::svg::to_svg(&fig).contains("<path"), "{latex}");
    }
}

#[test]
fn labelled_arrows_fit_both_rows_with_a_filled_outline() {
    for name in [
        "xleftarrow",
        "xrightarrow",
        "xLeftarrow",
        "xRightarrow",
        "xleftrightarrow",
        "xLeftrightarrow",
        "xhookleftarrow",
        "xhookrightarrow",
        "xmapsto",
        "xrightharpoondown",
        "xrightharpoonup",
        "xleftharpoondown",
        "xleftharpoonup",
        "xrightleftharpoons",
        "xleftrightharpoons",
        "xlongequal",
        "xtwoheadrightarrow",
        "xtwoheadleftarrow",
        "xtofrom",
        "xrightleftarrows",
        "xrightequilibrium",
        "xleftequilibrium",
    ] {
        let set = |labels: &str| {
            let src = format!(r"\{name}{labels}");
            math::typeset(&src, 20., INK, MathStyle::Display).expect(&src)
        };
        let short = set("{a}");
        for long in [set("[a+b+c+d+e+f]{x}"), set("[x]{a+b+c+d+e+f}")] {
            assert!(long.metrics.width > short.metrics.width, "{name}");
            assert!(
                long.parts.iter().any(|part| matches!(
                    part, MathPart::Path { fill: true, cmds, .. } if !cmds.is_empty()
                )),
                "{name}"
            );
        }
    }
}

#[test]
fn hxs_keeps_mathematical_letters_and_digits_in_resolved_glyphs() {
    use helixlang::{Item, ir::MathDraw};
    let fig = helixlang::compile("draw math([0,0],'𝐀+𝑥+𝟶+ℝ');").unwrap();
    let [Item::Math { parts, .. }] = fig.items.as_slice() else {
        panic!("Expected one resolved formula")
    };
    let characters: String = parts
        .items
        .iter()
        .map(|part| match part {
            MathDraw::Glyph { char_code, .. } => char::from_u32(*char_code).unwrap(),
            _ => panic!("Expected a glyph"),
        })
        .collect();
    assert_eq!(characters, "𝐀+𝑥+𝟶+ℝ");
}

#[test]
fn explicit_alphabets_inside_a_font_command_reach_all_writers() {
    let compile = |formula| {
        helixlang::compile(&format!(r"draw math([0,0],q({formula}));")).unwrap()
    };
    let styled = compile(r"\mathbf{L𝔸𝑥𝒜𝟷R}");
    let separate = compile(r"\mathbf{L}𝔸𝑥𝒜𝟷\mathbf{R}");
    let svg = helixlang::svg::to_svg(&styled);
    assert_eq!(svg.matches("<path ").count(), 6);
    assert_eq!(svg, helixlang::svg::to_svg(&separate));
    assert_eq!(
        helixlang::pdf::to_pdf(&styled).unwrap(),
        helixlang::pdf::to_pdf(&separate).unwrap()
    );
    #[cfg(feature = "png")]
    assert_eq!(
        helixlang::png::to_png(&styled, 2).unwrap(),
        helixlang::png::to_png(&separate, 2).unwrap()
    );
}

#[test]
fn operator_names_and_font_runs_respect_explicit_math_characters() {
    for (latex, expected) in [
        (
            r"\operatorname{a𝑥𝐀}",
            ["Main-Regular", "Math-Italic", "Main-Bold"],
        ),
        (
            r"\operatorname{aℝα}",
            ["Main-Regular", "AMS-Regular", "Math-Italic"],
        ),
        (r"\mathbf{aℝC}", ["Main-Bold", "AMS-Regular", "Main-Bold"]),
    ] {
        let set = math::typeset(latex, 18., INK, MathStyle::Display).unwrap();
        let faces: Vec<_> = set
            .parts
            .iter()
            .filter_map(|part| match part {
                MathPart::Glyph { face, .. } => Some(face.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(faces, expected, "{latex}");
        let fig = helixlang::compile(&format!(r"draw math([0,0],q({latex}));")).unwrap();
        helixlang::pdf::to_pdf(&fig).unwrap();
        #[cfg(feature = "png")]
        helixlang::png::to_png(&fig, 1).unwrap();
    }
}
