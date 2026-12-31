//! Check the geometry and glyph data used by all output writers.
use helixlang_figure::ir::{MathPart, MathStyle, Rgba};
const INK: Rgba = Rgba::rgb(1.0, 1.0, 1.0);

fn prepare(
    source: &str,
    ink: Rgba,
    style: MathStyle,
) -> Result<super::Prepared, String> {
    super::prepare(&super::parse(source)?, ink, style)
}

fn typeset(
    source: &str,
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<super::Typeset, String> {
    Ok(prepare(source, ink, style)?.typeset(size))
}

fn glyphs(parts: &[MathPart]) -> Vec<(char, f32, f32, f32)> {
    parts
        .iter()
        .filter_map(|part| match part {
            MathPart::Glyph { at, size, ch, .. } => Some((*ch, at.x, at.y, *size)),
            _ => None,
        })
        .collect()
}

#[test]
fn subscripts_shrink_and_stay_on_the_baseline() {
    let set = typeset("F_{ST}", 20.0, INK, MathStyle::Display).expect("typeset");
    let g = glyphs(&set.parts);
    assert_eq!(g.len(), 3, "{g:?}");

    let (base, base_x, base_y, base_size) = g[0];
    assert_eq!(base, 'F');
    assert_eq!((base_x, base_y), (0.0, 0.0), "第一个字形就在基线上");
    assert!((base_size - 20.0).abs() < 1e-3);

    for (ch, x, y, size) in &g[1..] {
        assert!(*size < base_size, "{ch} 应当是小号");
        assert!((*size / base_size - 0.7).abs() < 0.01, "{ch}: {size}");
        // A subscript drops below the baseline, but not by a whole line.
        assert!(*y < 0.0 && *y > -base_size * 0.5, "{ch} 下标落在 {y}");
        assert!(*x > base_x, "{ch} 应当排在后边");
    }
}

#[test]
fn a_fraction_has_a_bar_and_two_halves() {
    let set =
        typeset(r"\frac{Var(p)}{2}", 20.0, INK, MathStyle::Display).expect("typeset");
    let bars: Vec<_> = set
        .parts
        .iter()
        .filter_map(|part| match part {
            MathPart::Rule {
                at,
                width,
                thickness,
                ..
            } => Some((at.x, at.y, *width, *thickness)),
            _ => None,
        })
        .collect();
    assert_eq!(bars.len(), 1, "一条分式线");
    let (x, y, width, thickness) = bars[0];
    assert!(thickness > 0.0 && thickness < 2.0, "线粗 {thickness}");
    assert!(width > 0.0);

    // Numerator above the bar, denominator below it: that is the whole point of
    // returning a baseline and not a box.
    let g = glyphs(&set.parts);
    let above = g.iter().filter(|(_, _, gy, _)| *gy > y).count();
    let below = g.iter().filter(|(_, _, gy, _)| *gy < y).count();
    assert!(above >= 3, "分子 {} 个字形", above);
    assert!(below >= 1, "分母 {} 个字形", below);
    assert!(x >= 0.0 && x + width <= set.metrics.width + 1.0, "线不出盒");
}

#[test]
fn pieces_stay_inside_the_measured_box() {
    let size = 18.0;
    for latex in [
        r"F_{ST} = \frac{Var(p)}{\bar p\,\bar q}",
        r"d_N/d_S",
        r"10^{-50}",
        r"\Sigma m^{2}",
    ] {
        let set = typeset(latex, size, INK, MathStyle::Display).expect(latex);
        assert!(set.metrics.width > 0.0 && set.metrics.ascent > 0.0);
        for part in &set.parts {
            let MathPart::Glyph { at, .. } = part else {
                continue;
            };
            assert!(at.x >= -0.5, "{latex}: 字形跑到左边 {}", at.x);
            assert!(
                at.x <= set.metrics.width + 0.5,
                "{latex}: 字形跑出右边 {} > {}",
                at.x,
                set.metrics.width
            );
            assert!(at.y <= set.metrics.ascent + 1.0, "{latex}: 高出盒子");
            assert!(at.y >= -set.metrics.descent - 1.0, "{latex}: 低过盒子");
        }
    }
}

#[test]
fn variables_are_italic_and_operators_are_not() {
    // The reason formulas cannot be set in the UI font: `Var` is upright, the
    // `p` inside it is not, and `=` is neither.
    let set =
        typeset(r"\mathrm{Var}(p) = 1", 18.0, INK, MathStyle::Display).expect("typeset");
    let faces: Vec<(char, String)> = set
        .parts
        .iter()
        .filter_map(|part| match part {
            MathPart::Glyph { face, ch, .. } => Some((*ch, face.clone())),
            _ => None,
        })
        .collect();
    let face_of = |target: char| {
        faces
            .iter()
            .find(|(ch, _)| *ch == target)
            .map(|(_, face)| face.clone())
            .unwrap_or_default()
    };
    assert!(face_of('V').contains("Regular"), "正体: {}", face_of('V'));
    assert!(face_of('p').contains("Italic"), "斜体: {}", face_of('p'));
    assert!(face_of('=').contains("Regular"), "符号: {}", face_of('='));
}

#[test]
fn a_part_can_be_an_outline() {
    // Braces really are outlines — 400-odd path commands of them — so the piece
    // list has to carry that shape even though most formulas never need it.
    let set =
        typeset(r"\overbrace{1+2}", 18.0, INK, MathStyle::Display).expect("typeset");
    let paths = set
        .parts
        .iter()
        .filter(|part| matches!(part, MathPart::Path { .. }))
        .count();
    assert_eq!(paths, 1, "上花括号是一条轮廓");
}

#[test]
fn formula_rows_are_laid_out_inside_supported_environments() {
    for name in ["pmatrix", "cases", "aligned"] {
        let input = format!(r"\begin{{{name}}}1&=2\\3&=4\end{{{name}}}");
        let layout = typeset(&input, 18., INK, MathStyle::Display).unwrap();
        let parts = glyphs(&layout.parts);
        let pos = |ch| parts.iter().find(|g| g.0 == ch).unwrap().2;
        assert!(pos('1') > pos('3'), "{name}: {parts:?}");
        assert_eq!(pos('1'), pos('2'));
    }
    for bad in [
        r"\begin{tabular}{cc}a&b\end{tabular}",
        r"\begin {align}a&=b\end {align}",
    ] {
        let error = typeset(bad, 18.0, INK, MathStyle::Display).unwrap_err();
        assert!(
            error.contains("is not supported") && error.contains("environment"),
            "{bad}: {error}"
        );
    }
}

#[test]
fn row_breaks_cannot_escape_the_environment() {
    for bad in [
        r"\begin{cases}a&b\end{cases}\\c",
        r"x\\\begin{aligned}a&b\end{aligned}",
        r"\begin{matrix}a&b\cr c&d\end{matrix}",
    ] {
        let error = typeset(bad, 18.0, INK, MathStyle::Display).unwrap_err();
        assert!(
            error.contains("cannot contain line breaks"),
            "{bad}: {error}"
        );
    }
}

#[test]
fn a_radical_is_a_glyph_and_a_rule() {
    // Worth pinning: `\sqrt` is *not* an outline, so a renderer with no path
    // filler still draws it. The overbar is a rule, which is the only extra.
    let set = typeset(r"\sqrt{2}", 18.0, INK, MathStyle::Display).expect("typeset");
    let g = glyphs(&set.parts);
    assert!(g.iter().any(|(ch, _, _, _)| *ch == '√'), "根号字形: {g:?}");
    let bars = set
        .parts
        .iter()
        .filter(|part| matches!(part, MathPart::Rule { .. }))
        .count();
    assert_eq!(bars, 1, "根号上的横线");
}

#[test]
fn a_stretchy_delimiter_picks_a_bigger_face() {
    let set = typeset(r"\left(\frac{1}{2}\right)", 18.0, INK, MathStyle::Display)
        .expect("typeset");
    let faces: Vec<String> = set
        .parts
        .iter()
        .filter_map(|part| match part {
            MathPart::Glyph { face, .. } => Some(face.clone()),
            _ => None,
        })
        .collect();
    assert!(
        faces.iter().any(|f| f.starts_with("Size")),
        "伸缩括号应当来自 Size 字面: {faces:?}"
    );
    assert!(faces.iter().any(|f| f == "Main-Regular"), "数字还是正体");
}

#[test]
fn a_longer_command_does_not_hide_a_later_forbidden_command() {
    typeset(r"\textstyle x", 12.0, INK, MathStyle::Display)
        .expect("textstyle is a distinct command");
    let error = typeset(r"\textstyle \text{x}", 12.0, INK, MathStyle::Display)
        .expect_err("the later text command must be checked");
    assert!(
        error.contains("`\\text` is not allowed in a formula"),
        "{error}"
    );
}

#[test]
fn environment_names_must_match_and_nesting_keeps_row_scope() {
    let good = r"\begin{aligned}x&=\begin{pmatrix}1\\2\end{pmatrix}\\y&=3\end{aligned}";
    typeset(good, 18., INK, MathStyle::Display).unwrap();
    for bad in [
        r"\begin{cases}1\end{aligned}",
        r"\begin{cases}1",
        r"\end{cases}",
    ] {
        assert!(typeset(bad, 18., INK, MathStyle::Display).is_err());
    }
}

#[test]
fn operator_names_use_resolved_characters() {
    for style in [MathStyle::Inline, MathStyle::Display] {
        let named = typeset(r"\operatorname{\alpha}", 18., INK, style).unwrap();
        let literal = typeset(r"\operatorname{α}", 18., INK, style).unwrap();
        assert_eq!(glyphs(&named.parts), glyphs(&literal.parts));
        assert_eq!(glyphs(&named.parts)[0].0, 'α');
    }
}

#[test]
fn prepared_tex_retains_aliases_and_errors() {
    let style = MathStyle::Display;
    let prepared = prepare(r"\alpha + \sqrt{x}", INK, style).unwrap();
    let glyphs_from_alias = glyphs(&prepared.typeset(18.).parts);
    let literal = typeset("α + \\sqrt{x}", 18., INK, style).unwrap();
    assert_eq!(glyphs_from_alias, glyphs(&literal.parts));
    assert!(
        prepare(r"α+\unknown", INK, style)
            .err()
            .unwrap()
            .contains("position 3")
    );
}

#[test]
fn mathematical_letters_use_the_same_skew_and_italic_correction_as_their_glyphs() {
    for style in [MathStyle::Inline, MathStyle::Display] {
        for (unicode, ascii) in [
            (r"\hat{𝑀}", r"\hat{M}"),
            ("𝐹_i", "F_i"),
            (r"\hat{\mathit{𝑀𝑀}}", r"\hat{\mathit{MM}}"),
        ] {
            let set = |latex| typeset(latex, 18., INK, style).unwrap();
            let (a, b) = (set(unicode), set(ascii));
            assert_eq!(glyphs(&a.parts), glyphs(&b.parts), "{unicode}");
            assert_eq!(a.metrics.width, b.metrics.width, "{unicode}");
        }
    }
}

#[test]
fn literal_double_struck_letters_survive_lowering_and_use_the_ams_outlines() {
    use crate::ir::{MathDraw, font::math::FontId};
    let input = "ℂℍℕℙℚℝℤ";
    let prepared = prepare(input, INK, MathStyle::Inline).unwrap();
    let chars: String = prepared
        .items
        .iter()
        .map(|item| match item {
            MathDraw::Glyph {
                font: FontId::AmsRegular,
                char_code,
                ..
            } => char::from_u32(*char_code).unwrap(),
            _ => panic!("expected an AMS glyph"),
        })
        .collect();
    assert_eq!(chars, input);
    let explicit = typeset(r"\mathbb{CHNPQRZ}", 18., INK, MathStyle::Inline).unwrap();
    assert_eq!(
        glyphs(&prepared.typeset(18.).parts),
        glyphs(&explicit.parts)
    );
}

#[test]
fn font_commands_select_concrete_faces_before_layout() {
    for (tex, expected) in [
        (r"\mathrm{ABC}", "Main-Regular"),
        (r"\mathsf{ABC}", "SansSerif-Regular"),
        (r"\mathsfit{ABC}", "SansSerif-Italic"),
        (r"\mathbf{\mathnormal{ABC}}", "Math-Italic"),
        (r"\Bbb{ABC}", "AMS-Regular"),
        (r"\frak{ABC}", "Fraktur-Regular"),
        (r"\bm{ABC}", "Math-BoldItalic"),
    ] {
        let set = typeset(tex, 16., INK, MathStyle::Inline).unwrap();
        assert_eq!(set.parts.len(), 3, "{tex}");
        for glyph in set.parts {
            let MathPart::Glyph { face, .. } = glyph else {
                panic!("{tex}")
            };
            assert_eq!(face, expected, "{tex}");
        }
    }
}

#[test]
fn explicit_spaces_keep_their_distinct_advances() {
    let width = |tex: &str| prepare(tex, INK, MathStyle::Inline).unwrap().width;
    for (tex, em) in [
        (r"\ ", 0.25),
        (r"\space", 0.25),
        (r"\nobreakspace", 0.25),
        ("~", 0.25),
        (r"\,", 3. / 18.),
        (r"\:", 4. / 18.),
        (r"\;", 5. / 18.),
        (r"\!", -3. / 18.),
        (r"\enspace", 0.5),
        (r"\quad", 1.),
        (r"\qquad", 2.),
    ] {
        let spaced = format!("a{tex} b");
        assert!((width(&spaced) - width("ab") - em).abs() < 1e-12, "{tex}");
    }
}

#[test]
fn matrices_keep_their_own_padding_and_measure_row_rules() {
    let typeset = |s| typeset(s, 10., INK, MathStyle::Inline).unwrap();
    let empty = typeset(r"\begin{matrix}\end{matrix}");
    assert_eq!(empty.metrics.width, 0.);
    assert_eq!(empty.metrics.ascent, 0.);
    assert_eq!(empty.metrics.descent, 0.);
    let matrix =
        typeset(r"\begin{matrix}\hline1&2\\[-2pt]\hline\hdashline3&4\end{matrix}");
    assert!((matrix.metrics.width - 20.).abs() < 0.001);
    assert!((matrix.metrics.ascent - 14.9).abs() < 0.001);
    assert!((matrix.metrics.descent - 9.9).abs() < 0.001);
    let lines: Vec<_> = matrix
        .parts
        .iter()
        .filter_map(|part| match part {
            MathPart::Rule { at, dashed, .. } => Some((at.y, *dashed)),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 3);
    for ((y, dashed), (expected, dash)) in
        lines
            .into_iter()
            .zip([(14.7, false), (4.3, false), (2.3, true)])
    {
        assert_eq!(dashed, dash);
        assert!((y - expected).abs() < 0.001, "{y}");
    }
}

#[test]
fn absolute_formula_units_agree_in_fraction_bars_and_row_gaps() {
    for tex in [r"{a\above1bp b}", r"\begin{matrix}a\\[1bp]b\end{matrix}"] {
        let set =
            |unit| prepare(&tex.replace("1bp", unit), INK, MathStyle::Display).unwrap();
        let expected = set("1bp");
        for unit in ["1px", "1.00375pt"] {
            assert_eq!(set(unit).items, expected.items, "{tex} using {unit}");
        }
    }
}

#[test]
fn one_parsed_formula_can_be_prepared_in_both_styles() {
    let nodes = helixlang_syntax::tex::parse(r"\sum_{i=1}^n i").unwrap();
    let inline = super::prepare(&nodes, INK, MathStyle::Inline).unwrap();
    let display = super::prepare(&nodes, INK, MathStyle::Display).unwrap();
    assert!(display.metrics(12.).ascent > inline.metrics(12.).ascent);
}
