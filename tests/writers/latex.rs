//! Run the new syntax through the public API with the local HelixTeX checkout.
use helixlang::{
    Item, MathStyle, compile,
    ir::{MathPart, Rgba},
    math, pdf, svg,
};

const INK: Rgba = Rgba::rgb(0., 0., 0.);

#[test]
#[ignore = "requires HelixTeX with array and mbox"]
fn arrays_in_formulas_rows_and_labels_only_need_the_ir_at_output() {
    let mut figure = compile(
        r#"
        draw math([0,80],q(\begin{array}{|r||l|}\hline x^2&=4\\\\[2pt]y&=3\mbox{ min}\\\\\hline\end{array}),size=20);
        draw row([0,10],["Domain ",math(q(\mbox{if $x\ge 0$}))],size=16);
        draw circle([160,80],6) | label(["east",math(q(\begin{array}{c}1\\\\2\end{array}))]);
        "#,
    ).unwrap();
    // The left rule is centered on the left edge of the advance.
    assert!(
        (figure.bounds.min.x + 0.4).abs() < 0.001,
        "{:?}",
        figure.bounds
    );
    let svg = svg::to_svg(&figure);
    let html = svg::to_html(&figure, "Array");
    let pdf = pdf::to_pdf(&figure).unwrap();
    #[cfg(feature = "png")]
    let png = helixlang::png::to_png(&figure, 2).unwrap();
    let mut formulas = 0;
    for item in &mut figure.items {
        if let Item::Math { latex, .. } = item {
            formulas += 1;
            latex.clear();
        }
    }
    assert_eq!(formulas, 3);
    assert!(svg.contains("<path"));
    assert_eq!(svg::to_svg(&figure), svg);
    assert_eq!(svg::to_html(&figure, "Array"), html);
    assert_eq!(pdf::to_pdf(&figure).unwrap(), pdf);
    #[cfg(feature = "png")]
    {
        assert_eq!(helixlang::png::to_png(&figure, 2).unwrap(), png);
        let error =
            helixlang::terminal::render(&figure, &Default::default()).unwrap_err();
        assert!(error.contains("cannot typeset formulas"), "{error}");
    }
}

#[test]
#[ignore = "requires HelixTeX with array and mbox"]
fn array_measurements_follow_the_article_strut_and_column_spec() {
    for style in [MathStyle::Inline, MathStyle::Display] {
        let fragment =
            math::fragment(r"\begin{array}{|c|}1\end{array}", 10., INK, style).unwrap();
        assert_eq!(fragment.view_box, [-0.2, 0., 15.4, 12.]);
        for (source, width, ascent, descent) in [
            (r"\begin{array}{cc}1&2\\3&4\end{array}", 30., 14.5, 9.5),
            (
                r"\begin{array}{|c||c|}\hline1&2\\\hline3&4\\\hline\end{array}",
                32.,
                15.1,
                10.1,
            ),
            (
                r"\begin{array}{cc}1&2\\[-2pt]3&4\end{array}",
                30.,
                13.5,
                8.5,
            ),
            (r"\scriptstyle\begin{array}{c}1\end{array}", 15., 7.75, 4.25),
        ] {
            let m = math::typeset(source, 10., INK, style).unwrap().metrics;
            assert!((m.width - width).abs() < 0.001, "{source}: {m:?}");
            assert!((m.ascent - ascent).abs() < 0.001, "{source}: {m:?}");
            assert!((m.descent - descent).abs() < 0.001, "{source}: {m:?}");
        }
    }
}

#[test]
#[ignore = "requires HelixTeX with array and mbox"]
fn mbox_restores_the_text_font_and_switches_back_for_math() {
    let typeset = |s| math::typeset(s, 10., INK, MathStyle::Display).unwrap();
    let set = typeset(r"\mathbb{A\mbox{B}C}x_{\mbox{if $v$}}");
    let glyphs: Vec<_> = set
        .parts
        .iter()
        .filter_map(|p| match p {
            MathPart::Glyph { ch, face, size, .. } => Some((*ch, face.as_str(), *size)),
            _ => None,
        })
        .collect();
    assert_eq!(
        glyphs,
        [
            ('A', "AMS-Regular", 10.),
            ('B', "Main-Regular", 10.),
            ('C', "AMS-Regular", 10.),
            ('x', "Math-Italic", 10.),
            ('i', "Main-Regular", 10.),
            ('f', "Main-Regular", 10.),
            ('v', "Math-Italic", 10.),
        ]
    );
    let width = |s| typeset(s).metrics.width;
    assert_eq!(width(r"\mbox{A B}"), width(r"\mbox{A   B}"));
    let spaces = width(r"\mbox{ A B }") - width(r"\mbox{AB}");
    assert!((spaces - 10.).abs() < 0.001, "{spaces}");
    assert_eq!(width(r"\mbox{ABC}"), width(r"\scriptstyle\mbox{ABC}"));
    let glyphs: String = typeset(r"\mbox{A|B < 0.5 > 0 \#\$\%\&\_\{\} a--b---c}")
        .parts
        .iter()
        .filter_map(|part| match part {
            MathPart::Glyph { ch, .. } => Some(*ch),
            _ => None,
        })
        .collect();
    assert_eq!(glyphs, "A|B<0.5>0#$%&_{}a–b—c");
}

#[test]
#[ignore = "requires HelixTeX with array and mbox"]
fn text_box_ink_extends_past_the_first_and_last_advances() {
    let figure = compile(r"draw math([0,0],q(\mbox{jACf}),size=10);").unwrap();
    let Item::Math { metrics, .. } = &figure.items[0] else {
        panic!()
    };
    assert!((metrics.width - 20.8334).abs() < 0.001);
    assert!(
        (figure.bounds.min.x + 0.55).abs() < 0.001,
        "{:?}",
        figure.bounds
    );
    assert!((figure.bounds.max.x - (metrics.width + 0.6644)).abs() < 0.001);
    assert!((figure.bounds.max.y - 7.16).abs() < 0.001);
    assert!((figure.bounds.min.y + 2.05).abs() < 0.001);
    let [x, _, width, height] =
        math::fragment(r"\mbox{jACf}", 10., INK, MathStyle::Inline)
            .unwrap()
            .view_box;
    assert!((x - figure.bounds.min.x).abs() < 0.001);
    assert!((width - figure.bounds.size().0).abs() < 0.001);
    assert!((height - figure.bounds.size().1).abs() < 0.001);
}

#[test]
#[ignore = "requires HelixTeX with array and mbox"]
fn unsupported_syntax_has_a_source_position_before_layout() {
    for (source, bad) in [
        (r"α+\begin{array}{l|c}a&b\\c&d&e\end{array}", "&e"),
        (r"α+\begin{array}{l@{}r}a&b\end{array}", "@"),
        (r"α+\mbox{if $\message{x}$}", r"\message"),
    ] {
        let err = math::prepare(source, INK, MathStyle::Inline).unwrap_err();
        assert!(
            err.contains(&format!("position {}:", source.find(bad).unwrap())),
            "{err}"
        );
    }
    for (input, bad) in [
        (r"draw math([0,0],q(α+x\\\\y));", r"\\\\"),
        (r"draw latex([0,0],q(值 $α+x\\\\y$));", r"\\\\"),
        (r"draw latex([0,0],q(值 $\mbox{if $x\\\\y$}$));", r"\\\\"),
        (
            r"draw latex([0,0],q(值 $\begin{matrix}x\end{cases}$));",
            r"\end",
        ),
    ] {
        let err = &compile(input).expect_err(input)[0];
        let at = input.find(bad).unwrap();
        assert_eq!(
            err.col as usize,
            input[..at].chars().count() + 1,
            "{input}: {err}"
        );
    }
}

#[test]
#[ignore = "requires HelixTeX with array and mbox"]
fn math_cells_and_inner_text_boxes_own_their_delimiters_in_a_fragment() {
    let figure = compile(
        r#"
        draw latex([0,0],q(\begin{tabular}{l|r}
             \mbox{A \& B} & $\begin{array}{r|l}x&=1\\\\y&=2\end{array}$ \\\\
             \textbf{Condition} & $\mbox{if $x>0$}$
        \end{tabular}),size=16);
    "#,
    )
    .unwrap();
    let mut formulas = Vec::new();
    let mut text = Vec::new();
    for item in &figure.items {
        match item {
            Item::Math {
                latex,
                parts,
                color,
                style: MathStyle::Inline,
                ..
            } => {
                let standalone =
                    math::prepare(latex, *color, MathStyle::Inline).unwrap();
                assert_eq!(parts.items, standalone.layout.items);
                formulas.push(latex.as_str());
            }
            Item::Text { text: words, .. } => text.push(words.as_str()),
            _ => {}
        }
    }
    assert_eq!(
        formulas,
        [
            r"\begin{array}{r|l}x&=1\\y&=2\end{array}",
            r"\mbox{if $x>0$}"
        ]
    );
    assert_eq!(text, ["A & B", "Condition"]);
    assert_eq!(
        figure
            .items
            .iter()
            .filter(|i| matches!(i, Item::Line { .. }))
            .count(),
        2
    );
    pdf::to_pdf(&figure).unwrap();
    #[cfg(feature = "png")]
    helixlang::png::to_png(&figure, 2).unwrap();
}

#[test]
#[ignore = "requires HelixTeX with array and mbox"]
fn a_display_array_with_nested_math_has_the_same_ink_and_source_diagnostics() {
    let body = r"\begin{array}{r|l}x&=\frac12\\[2pt]y&=\mbox{if $x>0$}\end{array}";
    for (left, right, option) in [(r"\[", r"\]", ""), ("$", "$", ",inline=true")] {
        let wrapped = format!("{left}{body}{right}");
        super::fragments::same_output(
            &format!(
                r#"draw math([2.5,-5.5],{body:?},anchor="center",rotate=15{option});"#
            ),
            &format!(r#"draw latex([2.5,-5.5],{wrapped:?},anchor="center",rotate=15);"#),
        );
    }
    for input in [
        r"draw math([0,0],q(\begin{array}{c}a&b\end{array}));",
        r"draw latex([0,0],q(值 $\begin{array}{c}a&b\end{array}$));",
        r"draw latex([0,0],q(\textbf{值 $\mbox{if $a+\bad$}$}));",
    ] {
        let at = input.find('&').or_else(|| input.find(r"\bad")).unwrap();
        let err = &compile(input).expect_err(input)[0];
        assert_eq!(
            err.col as usize,
            input[..at].chars().count() + 1,
            "{input}: {err}"
        );
    }
}
