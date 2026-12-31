//! A LaTeX fragment uses ordinary text and already laid out inline formulas.
use helixlang::{Cut, Face, Item, MathStyle, compile, pdf, svg};

#[test]
fn a_caption_has_the_same_baselines_and_output_as_a_row() {
    let caption = compile(r#"draw latex([10,20],q(\textbf{Area.} A circle of radius $r$ has area $\pi r^2$.),size=17,face="serif",color="warm");"#).unwrap();
    let row = compile(r#"draw row([10,20],[text("Area.",cut="bold")," A circle of radius ",math("r")," has area ",math(q(\pi r^2)),"."],gap=0,size=17,face="serif",color="warm");"#).unwrap();
    assert_eq!(caption.items.len(), 6);
    assert_eq!(svg::to_svg(&caption), svg::to_svg(&row));
    assert_eq!(pdf::to_pdf(&caption).unwrap(), pdf::to_pdf(&row).unwrap());
    #[cfg(feature = "png")]
    assert_eq!(
        helixlang::png::to_png(&caption, 2).unwrap(),
        helixlang::png::to_png(&row, 2).unwrap()
    );
}

#[test]
fn scope_ends_at_the_closing_brace_and_text_stays_literal() {
    let fig = compile(r#"draw latex([0,0],q(\textbf{A\emph{B\emph{C}}D}\texttt{E}F \$5 \& 10\% [note]\{cut=bold\} $x^2$));"#).unwrap();
    let runs: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text {
                text, face, cut, ..
            } => Some((text.as_str(), *face, *cut)),
            _ => None,
        })
        .collect();
    assert_eq!(
        runs,
        [
            ("A", Face::Ui, Cut::Bold),
            ("B", Face::Ui, Cut::BoldItalic),
            ("CD", Face::Ui, Cut::Bold),
            ("E", Face::Mono, Cut::Plain),
            ("F $5 & 10% [note]{cut=bold}", Face::Ui, Cut::Plain),
        ]
    );
    assert!(matches!(fig.items.last(), Some(Item::Math {
            latex, style: MathStyle::Inline, ..
        }) if latex == "x^2"));
    let plain = compile(r#"draw text([0,0],"cost $x$");"#).unwrap();
    assert!(matches!(&plain.items[0], Item::Text { text,.. } if text == "cost $x$"));
    assert!(compile(r"draw math([0,0],q(\textbf{Area.}));").is_err());
}

#[test]
fn invalid_input_never_turns_into_a_literal_label() {
    for bad in [
        r"\input{secret}",
        r"\newcommand{\hi}{a}",
        r"\documentclass{article}",
        r"\begin{document}a\end{document}",
        r"\textbf",
        r"\textit{A",
        "a}",
        r"$$x$$",
        r"$x",
        r"a_b",
        "a^b",
        "A&B",
        "#1",
        r"$\textbf{x}$",
        r"$\sqrt{$",
        r"\textbfExtra{typo}",
        r"\mbox{a\\b}",
    ] {
        let src = format!(r#"draw latex([0,0],{bad:?},size=0);"#);
        let err = compile(&src).expect_err(&src);
        assert!(err[0].msg.contains("LaTeX"), "{src}: {err:?}");
    }
    let err = compile(r"draw latex([0,0],q(半径 \unknown{x}));").unwrap_err();
    assert_eq!(
        err[0].col,
        "draw latex([0,0],q(半径 ".chars().count() as u32 + 1
    );
    assert!(err[0].msg.contains("byte 7"), "{err:?}");
}

fn positions(fig: &helixlang::Figure) -> Vec<(&str, f32, f32)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, text, .. } => Some((text.as_str(), pos.x, pos.y)),
            Item::Math { pos, latex, .. } => Some((latex.as_str(), pos.x, pos.y)),
            _ => None,
        })
        .collect()
}

#[test]
fn spaces_wrap_but_fonts_groups_and_punctuation_do_not() {
    let f = compile(
        r#"draw latex([7,30],q(aa b\textbf{b}b ee),face="mono",size=10,textwidth=25);"#,
    )
    .unwrap();
    assert_eq!(
        positions(&f),
        [
            ("aa", 7., 30.),
            ("b", 7., 18.),
            ("b", 13., 18.),
            ("b", 19., 18.),
            ("ee", 7., 6.)
        ]
    );
    let f =
        compile(r#"draw latex([4,30],q(ABC $x^2$.),face="mono",size=10,textwidth=25);"#)
            .unwrap();
    let p = positions(&f);
    assert_eq!((p[0].0, p[1].0, p[2].0), ("ABC", "x^2", "."));
    assert!(p[0].2 > p[1].2);
    assert_eq!(p[1].2, p[2].2);
    for word in [
        "abc",
        r"a\textbf{b}c",
        "a~b",
        r"\mbox{a b}",
        r"$x+y+z$",
        r"\parbox{4em}{word}",
    ] {
        let src =
            format!(r#"draw latex([0,0],{word:?},textwidth=17,size=10,face="mono");"#);
        let err = &compile(&src).expect_err(&src)[0];
        assert!(
            err.msg.contains("needs") && err.msg.contains("17"),
            "{src}: {err}"
        );
    }
}

#[test]
fn alignment_applies_to_the_entire_column_and_preserves_forced_breaks() {
    for (align, expected) in [
        ("left", [40., 40.]),
        ("center", [52., 49.]),
        ("right", [64., 58.]),
    ] {
        let src = format!(
            r#"draw latex([70,20],q(a\\\\bb),face="mono",size=10,textwidth=30,anchor="base_east",align="{align}");"#
        );
        let f = compile(&src).unwrap();
        assert_eq!(
            positions(&f),
            [("a", expected[0], 20.), ("bb", expected[1], 8.)],
            "{align}"
        );
    }
    let f = compile(
        r#"draw latex([0,20],q(a b c d\\\\e f),textwidth=26,align="justify",face="mono",size=10);"#,
    )
    .unwrap();
    assert_eq!(
        positions(&f),
        [
            ("a", 0., 20.),
            ("b", 20., 20.),
            ("c d", 0., 8.),
            ("e f", 0., -4.)
        ]
    );
    for code in [r#""a\n\nb""#, r"q(a\par b)", r"q(a\newline b)"] {
        let f = compile(&format!("draw latex([0,20],{code},size=10);")).unwrap();
        assert_eq!(positions(&f), [("a", 0., 20.), ("b", 0., 8.)]);
    }
}

#[test]
fn horizontal_boxes_and_paragraph_boxes_are_atomic() {
    let f =
        compile(r#"draw latex([0,20],q(A\mbox{ B }C),face="mono",size=10);"#).unwrap();
    assert_eq!(
        positions(&f),
        [("A", 0., 20.), ("B", 12., 20.), ("C", 24., 20.)]
    );
    let f =
        compile(r#"draw latex([0,20],q(A\parbox{2em}{ab cd}B),face="mono",size=10);"#)
            .unwrap();
    let p = positions(&f);
    assert_eq!((p[0], p[3]), (("A", 0., 20.), ("B", 26., 20.)));
    assert_eq!((p[1].1, p[2].1), (6., 6.));
    assert!((p[1].2 - p[2].2 - 12.).abs() < 0.001);
    assert!(p[1].2 > p[0].2 && p[2].2 < p[0].2);
    let f = compile(
        r#"draw latex([0,20],q(A\parbox[t]{20pt}{ab cd}B),face="mono",size=10);"#,
    )
    .unwrap();
    assert_eq!(
        positions(&f),
        [
            ("A", 0., 20.),
            ("ab", 6., 20.),
            ("cd", 6., 8.),
            ("B", 26., 20.)
        ]
    );
    for bad in [
        r"\parbox{-1em}{a}",
        r"\parbox{2}{a}",
        r"\parbox{1em}{too long}",
        r"\parbox[z]{2em}{x}",
        r"\parbox{2em}",
    ] {
        let src = format!("draw latex([0,0],{bad:?});");
        assert!(compile(&src).is_err(), "{src}");
    }
}

#[test]
fn tabular_columns_measure_real_text_and_rules_without_padding_short_rows() {
    let f = compile(
        r#"draw latex([0,0],q(A\begin{tabular}{|r||l|}\hline 1&aa\\\\\hline 22&b\\\\3\\\\\hline\end{tabular}B),face="mono",size=10);"#,
    )
    .unwrap();
    let p = positions(&f);
    assert_eq!(p.len(), 7);
    assert_eq!(p[0], ("A", 0., 0.));
    assert_eq!(p[6], ("B", 56., 0.));
    assert_eq!(p[1].1, 18.);
    assert_eq!(p[2].1, 38.);
    assert_eq!(p[3].1, 12.);
    assert_eq!(p[4].1, 38.);
    assert_eq!(p[5].1, 18.);
    assert!((p[1].2 - p[3].2 - 12.4).abs() < 0.001);
    assert!((p[3].2 - p[5].2 - 12.).abs() < 0.001);
    let mut vertical = Vec::new();
    let mut horizontal = Vec::new();
    for item in &f.items {
        if let Item::Line { pts, style, .. } = item {
            assert!((style.width - 0.4).abs() < 0.001);
            if pts[0].x == pts[1].x {
                vertical.push(pts[0].x);
                assert!(((pts[0].y - pts[1].y).abs() - 12.).abs() < 0.001);
            } else {
                horizontal.push(pts[0].y);
                assert_eq!((pts[0].x, pts[1].x), (6., 56.));
            }
        }
    }
    assert_eq!(horizontal.len(), 3);
    assert_eq!(
        vertical,
        [6., 30., 32., 56., 6., 30., 32., 56., 6., 30., 32.]
    );
    for (content, expected) in [(r"1\\2", 18.), (r"1&\\2", 30.), (r"1&2\\3&4", 36.)] {
        let src = format!(r"\begin{{tabular}}{{cc}}{content}\end{{tabular}}X");
        let f = compile(&format!(
            r#"draw latex([0,0],{src:?},face="mono",size=10);"#
        ))
        .unwrap();
        assert_eq!(positions(&f).last().unwrap().1, expected);
    }
}

#[test]
fn tabular_aligns_baselines_and_rotates_the_rules_with_the_text() {
    for (baseline, row) in [("t", 0), ("b", 2)] {
        let src = format!(
            r#"draw latex([0,0],q(\begin{{tabular}}[{baseline}]{{c|c}}$x$&abc\\\\[2pt]2&3\end{{tabular}}),size=10);"#
        );
        let f = compile(&src).unwrap();
        let p = positions(&f);
        assert!(p[row].2.abs() < 0.001);
        assert!((p[0].2 - p[2].2 - 14.).abs() < 0.001);
    }
    let f = compile(
        r#"draw latex([100,100],q(\begin{tabular}{|c|}a\\\\b\end{tabular}),size=10,anchor="center",rotate=90);"#,
    )
    .unwrap();
    let horizontal = f.items.iter().filter(|item| {
        matches!(item, Item::Line { pts, .. } if (pts[0].y - pts[1].y).abs() < 0.001)
    });
    assert_eq!(horizontal.count(), 4);
    let p = positions(&f);
    // Each unrotated text origin is measured from its own center. After
    // turning, the two centers differ by the original baseline distance.
    let center = |(word, x, _): (&str, f32, f32)| {
        x + Face::Ui.width(&f.font, Cut::Plain, word, 10.) / 2.
    };
    assert!((center(p[1]) - center(p[0]) - 12.).abs() < 0.001, "{p:?}");
    assert!((p[1].2 - p[0].2).abs() < 1.);
}

#[test]
fn lists_indent_wrapped_lines_and_place_the_next_paragraph_below_them() {
    let f = compile(
        r#"draw latex([0,100],q(Head\begin{enumerate}\item ab cd ef\item $x$\end{enumerate}Tail),face="mono",textwidth=42,size=10);"#,
    )
    .unwrap();
    let p = positions(&f);
    assert_eq!(
        p.iter().map(|p| p.0).collect::<Vec<_>>(),
        ["Head", "1.", "ab", "cd", "ef", "2.", "x", "Tail"]
    );
    assert_eq!(p[0].1, p[7].1);
    assert_eq!(p[1].1, p[5].1);
    assert_eq!(p[1].2, p[2].2);
    assert_eq!(p[5].2, p[6].2);
    assert!(p[1].1 < p[2].1);
    for index in [3, 4, 6] {
        assert_eq!(p[index].1, p[2].1);
    }
    for (a, b) in [(0, 1), (2, 3), (3, 4), (4, 5), (6, 7)] {
        assert!(p[a].2 > p[b].2, "{p:?}");
    }
    let f = compile(
        r#"draw latex([0,0],q(\begin{itemize}\item North\item South\end{itemize}),color="warm");"#,
    )
    .unwrap();
    assert_eq!(
        f.items
            .iter()
            .filter(|i| matches!(i, Item::Circle { .. }))
            .count(),
        2
    );
    pdf::to_pdf(&f).unwrap();
    #[cfg(feature = "png")]
    helixlang::png::to_png(&f, 2).unwrap();
}

#[test]
fn nested_lists_keep_their_numbering_and_local_indents() {
    let f = compile(
        r#"draw latex([0,0],q(\begin{enumerate}\item one\begin{enumerate}\item A \item B\end{enumerate}\item two\end{enumerate}),textwidth=140);"#,
    )
    .unwrap();
    let p = positions(&f);
    assert_eq!(
        p.iter().map(|p| p.0).collect::<Vec<_>>(),
        ["1.", "one", "(a)", "A", "(b)", "B", "2.", "two"]
    );
    assert!(p[1].1 < p[3].1 && p[3].1 == p[5].1 && p[1].1 == p[7].1);
    let bad = r"draw latex([0,0],q(\begin{itemize}\item abc\end{itemize}),textwidth=3);";
    assert!(compile(bad).unwrap_err()[0].msg.contains("width"));
}

#[test]
fn fragment_diagnostics_follow_the_decoded_string_to_the_source() {
    for (src, bad) in [
        (r"draw latex([0,0],q(\textbf{半径} \bad));", r"\bad"),
        (r#"draw latex([0,0],"\\textbf{半径} \\bad");"#, r"\\bad"),
        (r#"draw latex([0,0],"\emph{x} \bad");"#, r"\bad"),
        (r"draw [0,0] | latex(q(外层 \(x\) \unknown));", r"\unknown"),
        (
            r#"draw latex([0,0],"ok") | with(text=q(\textit{a} \bad));"#,
            r"\bad",
        ),
        (r#"q(\textit{a}\bad) as @s; draw latex([0,0],@s);"#, "@s"),
    ] {
        let err = &compile(src).expect_err(src)[0];
        let col = src[..src.rfind(bad).unwrap()].chars().count() + 1;
        assert_eq!(err.col as usize, col, "{src} -> {err}");
    }
}

#[test]
fn fragments_are_reusable_annotation_values() {
    let stored =
        helixlang::execute(r#"latex(q(\textbf{Area} $x$)) as @v; [@v:kind,@v:latex]"#)
            .unwrap();
    assert_eq!(
        stored.result,
        helixlang::execute(r#"["options",q(\textbf{Area} $x$)]"#)
            .unwrap()
            .result
    );
    let f = compile(
        r#"
        latex(q(\textbf{Area} $x$),size=16) as @caption;
        draw circle([0,0],8)
            | label(["north",@caption | with(name="top",outline=true)])
            | pin(["east",@caption]);
        draw line(anchor("top","east"),[100,120]);
        draw row([0,-42],["start",@caption,"end"],gap=2);
        draw circle([100,20],text="x",split=@caption);
        "#,
    )
    .unwrap();
    let mut items = positions(&f);
    items.retain(|p| p.0 == "Area");
    assert_eq!(items.len(), 4);
    assert_eq!(
        f.items
            .iter()
            .filter(|item| matches!(item, Item::Math { latex, size: 16., .. } if latex == "x"))
            .count(),
        4
    );
    assert_eq!(
        f.items
            .iter()
            .filter(
                |item| matches!(item, Item::Text { cut: Cut::Bold, text, .. } if text == "Area")
            )
            .count(),
        4
    );
    pdf::to_pdf(&f).unwrap();
    let frame = compile(
        r#"draw circle([0,0],10) | label(["east",latex("one two",textwidth=60,outline=true,inset=2)]);"#,
    )
    .unwrap();
    let (min, max) = frame
        .items
        .iter()
        .find_map(|item| match item {
            Item::Rect { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .unwrap();
    assert!(((max.x - min.x) - 64.).abs() < 0.001);
}

#[test]
fn a_table_is_a_single_rotatable_row_cell() {
    let f = compile(
        r#"draw row([30,60],["a",latex(q(\begin{tabular}{|r|}$x$\\\\$y$\end{tabular})),"b","\n","q","z","r"],matrix=true,rotate=90);"#,
    )
    .unwrap();
    assert_eq!(positions(&f).len(), 7);
    let horizontal = f.items.iter().filter(|item| {
        matches!(item, Item::Line { pts, .. } if (pts[0].y - pts[1].y).abs() < 0.0001)
    });
    assert_eq!(horizontal.count(), 4);
    let g = compile(r#"draw row([30,10],[latex(q(A $x$))],gap=0,rotate=22);"#).unwrap();
    let h = compile(r#"draw latex([30,10],q(A $x$),rotate=22);"#).unwrap();
    assert_eq!(svg::to_svg(&g), svg::to_svg(&h));
}

#[test]
fn inline_records_are_checked_before_layout() {
    for bad in [
        r#"draw latex("x");"#,
        r#"draw latex([0,0],2);"#,
        r#"draw row([0,0],[latex(2)]);"#,
        r#"draw row([0,0],[latex("$x$",inline=true)]);"#,
        r#"draw row([0,0],[[["kind","options"],["latex","x"],["text","Y"]]]);"#,
        r#"draw row([0,0],[[["kind","options"],["latex",true]]]);"#,
        r#"draw circle([0,0],3) | label(latex(q(\input{x})));"#,
        r#"draw circle([0,0],3) | label(latex(q($\input{x}$)));"#,
        r#"latex(q(\textbf{A)) as @unused;"#,
        r#"draw latex([0,0],"abc",stroke="red");"#,
        r#"draw latex([0,0],"abc",textwidth=0);"#,
        r#"draw latex([0,0],"abc",bg=true,rotate=10);"#,
    ] {
        assert!(compile(bad).is_err(), "{bad}");
    }
    let f =
        compile(r#"draw [0,0] | latex(q(\textbf{x} $y$)) | with(text="a");"#).unwrap();
    assert_eq!(positions(&f), [("a", 0., 0.)]);
}

#[test]
fn comment_lines_do_not_insert_spaces_or_end_paragraphs() {
    for (body, expected) in [
        ("a% x\n    b", "ab"),
        ("a % x\n    b", "a b"),
        ("a% x\r\n % y\r\n    b", "ab"),
        ("a\n% x\n   b", "a b"),
        ("a\\% b", "a% b"),
    ] {
        let f = compile(&format!(r#"draw latex([0,0],{body:?});"#)).unwrap();
        assert_eq!(positions(&f), [(expected, 0., 0.)], "{body:?}");
    }
}

#[test]
fn row_spacing_stays_with_the_last_wrapped_line_and_respects_baselines() {
    for (body, ys) in [
        (r"a b c\\ [2pt]d", vec![20., 8., -6.]),
        (r"a b c\\[-0.1em]d", vec![20., 8., -3.]),
        (r"\parbox[t]{2em}{aa\\[2pt]b}", vec![20., 6.]),
        (r"\parbox[b]{2em}{aa\\[2pt]b}", vec![34., 20.]),
        (
            r"\begin{tabular}[t]{c}A\\ [2pt]B\end{tabular}",
            vec![20., 6.],
        ),
    ] {
        let src =
            format!(r#"draw latex([0,20],{body:?},size=10,face="mono",textwidth=20);"#);
        let f = compile(&src).unwrap_or_else(|e| panic!("{body}: {e:?}"));
        assert_eq!(
            positions(&f).iter().map(|p| p.2).collect::<Vec<_>>(),
            ys,
            "{body}"
        );
    }
    for bad in [r"a\\[huge]b", r"a\\[1]b", r"a\\[2pt", r"\mbox{a\\[1em]b}"] {
        let src = format!("draw latex([0,0],{bad:?});");
        assert!(compile(&src).is_err(), "{bad}");
    }
}

#[test]
fn fragment_limits_cover_nested_boxes_lists_and_expanded_tables() {
    for (open, close) in [
        (r"\parbox{6em}{", "}"),
        (r"\begin{tabular}{c}", r"\end{tabular}"),
        (r"\mbox{", "}"),
    ] {
        let s = format!("{}{}{}", open.repeat(32), "$a$", close.repeat(32));
        let f = compile(&format!("draw latex([0,0],{s:?});")).unwrap();
        assert_eq!(positions(&f).len(), 1);
        let deep = format!("{open}{s}{close}");
        let err = compile(&format!("draw latex([0,0],{deep:?});")).unwrap_err();
        assert!(err[0].msg.contains("nesting"));
    }
    let many = format!(
        r"\begin{{tabular}}{{{}c}}{}\end{{tabular}}",
        "|".repeat(256),
        r"1\\".repeat(256)
    );
    let err = compile(&format!("draw latex([0,0],{many:?});")).unwrap_err();
    assert!(err[0].msg.contains("limit"), "{err:?}");
    let inner = format!(
        r"\begin{{enumerate}}{}\end{{enumerate}}",
        r"\item X".repeat(27)
    );
    let too_many = format!(r"\begin{{enumerate}}\item A{inner}\end{{enumerate}}");
    let deep = format!(
        "{}X{}",
        r"\begin{enumerate}\item ".repeat(5),
        r"\end{enumerate}".repeat(5)
    );
    for (s, why) in [(too_many, "26"), (deep, "four")] {
        let err = compile(&format!("draw latex([0,0],{s:?});")).unwrap_err();
        assert!(err[0].msg.contains(why), "{err:?}");
    }
}

#[test]
fn wrapping_uses_the_same_cjk_and_punctuation_rules_across_font_boundaries() {
    for (body, expected) in [
        ("甲乙丙丁。", vec!["甲乙", "丙", "丁。"]),
        (r"甲乙\textbf{丙}丁。", vec!["甲乙", "丙", "丁。"]),
        ("甲（乙）丁", vec!["甲", "（乙）", "丁"]),
        ("甲乙丙丁", vec!["甲乙", "丙丁"]),
        ("aa-bb", vec!["aa-", "bb"]),
    ] {
        let width = if body.contains(['（', '-']) { 18 } else { 12 };
        let src = format!(
            r#"draw latex([0,0],{body:?},face="mono",size=10,textwidth={width},align="justify");"#
        );
        let f = compile(&src).unwrap_or_else(|e| panic!("{body}: {e:?}"));
        let p = positions(&f);
        assert_eq!(
            p.iter().map(|p| p.0).collect::<Vec<_>>(),
            expected,
            "{body}"
        );
        assert!(
            p.windows(2).all(|pair| pair[0].2 > pair[1].2),
            "{body}: {p:?}"
        );
    }
    let f = compile(r#"draw latex([0,0],"半径$r$。",size=10,textwidth=20);"#).unwrap();
    let p = positions(&f);
    assert_eq!(p[0], ("半径", 0., 0.));
    assert!(p[1].2 < p[0].2);
    assert_eq!(p[1].2, p[2].2);
    for bad in ["甲~乙", r"\mbox{甲乙}", r"甲\textbf{。}", "( a", "a ,"] {
        let src =
            format!(r#"draw latex([0,0],{bad:?},size=10,face="mono",textwidth=10);"#);
        assert!(compile(&src).is_err(), "{src}");
    }
}

#[test]
fn prose_uses_the_drawing_font_without_introducing_unavailable_glyphs() {
    let mut f =
        compile(r#"draw latex([0,0],q(\texttt{a--b} --- $x$),size=16);"#).unwrap();
    let expected = compile(
        r#"draw row([0,0],[text("a--b",face="mono")," --- ",math("x")],size=16,gap=0);"#,
    )
    .unwrap();
    let html = svg::to_html(&expected, "ASCII");
    assert_eq!(svg::to_html(&f, "ASCII"), html);
    for item in &mut f.items {
        if let Item::Math { latex, .. } = item {
            latex.clear();
        }
    }
    assert_eq!(svg::to_html(&f, "ASCII"), html);
    assert_eq!(pdf::to_pdf(&f).unwrap(), pdf::to_pdf(&expected).unwrap());
    #[cfg(feature = "png")]
    {
        assert_eq!(
            helixlang::png::to_png(&f, 2).unwrap(),
            helixlang::png::to_png(&expected, 2).unwrap()
        );
        let err = helixlang::terminal::render(&f, &Default::default()).unwrap_err();
        assert!(err.contains("cannot typeset formulas"), "{err}");
    }
}

#[test]
fn empty_math_and_empty_items_are_not_visible_contents() {
    for bad in [
        "$% commented out\n$",
        r"\begin{itemize}\item \textbf{}\end{itemize}",
        r"\begin{enumerate}\item {}\end{enumerate}",
        r"\mbox{\par misplaced}",
        r"\mbox{\textbf{\par x}}",
    ] {
        let src = format!("draw latex([0,0],{bad:?});");
        assert!(compile(&src).is_err(), "{bad}");
    }
}

#[test]
fn host_bindings_and_source_maps_preserve_the_original_fragment() {
    use helixlang::{Font, Var, Vars, compile_with_source_map, execute};
    let saved =
        execute(r#"latex(q(\textbf{Area} $x$)) as @caption; @caption:latex"#).unwrap();
    assert_eq!(
        saved.result,
        Some(helixexpr::Value::Text(r"\textbf{Area} $x$".into()))
    );
    let vars = Vars::from([(
        "note".into(),
        Var::from(saved.bindings()["caption"].clone()),
    )]);
    let mapped = compile_with_source_map(
        r#"each [1,2] as @i {
    draw row([0,@i*25],[@note | with(color="warm")]);
}
draw latex([0,0],q(\begin{tabular}{|l|}\hline A $x$\end{tabular}));"#,
        &vars,
        Font::builtin(),
    )
    .unwrap();
    let figure = mapped.figure();
    assert_eq!(mapped.origins().len(), figure.items.len());
    assert_eq!(mapped.origins().len(), 9);
    for (i, origin) in mapped.origins().iter().enumerate() {
        let expected = if i < 4 {
            (2, Some(1 + i / 2))
        } else {
            (4, None)
        };
        assert_eq!((origin.line, origin.each_copy), expected);
    }
    let plain = compile(
        r#"draw latex([0,25],q(\textbf{Area} $x$),color="warm");
        draw latex([0,50],q(\textbf{Area} $x$),color="warm");
        draw latex([0,0],q(\begin{tabular}{|l|}\hline A $x$\end{tabular}));"#,
    )
    .unwrap();
    assert_eq!(svg::to_svg(figure), svg::to_svg(&plain));
}

#[test]
fn a_long_run_advances_the_following_formula_by_its_measured_width() {
    let prose = "a b c ".repeat(1000);
    for (face, size) in [("mono", 12), ("serif", 17), ("sans", 12)] {
        let fragment = compile(&format!(
            r#"draw latex([9,25],"{prose}$x$",face="{face}",size={size});"#
        ))
        .unwrap();
        let row = compile(&format!(
            r#"draw row([9,25],["{prose}",math("x")],gap=0,face="{face}",size={size});"#
        ))
        .unwrap();
        assert_eq!(positions(&fragment)[1], positions(&row)[1], "{face}");
        assert!(svg::to_svg(&fragment) == svg::to_svg(&row), "{face}");
    }
}

#[test]
fn a_long_run_fits_its_exact_width_and_wraps_at_the_last_space() {
    let font = helixlang::Font::builtin();
    let prose = "a b c ".repeat(1000);
    let prose = prose.trim_end();
    for face in [Face::Mono, Face::Serif, Face::Ui] {
        let width = face.width(font, Cut::Plain, prose, 12.);
        for (limit, count) in [(width, 1), (width - 1., 2)] {
            let f = compile(&format!(
                r#"draw latex([9,25],"{prose}",face="{}",size=12,textwidth={limit});"#,
                face.word()
            ))
            .unwrap();
            let runs = positions(&f);
            assert_eq!(runs.len(), count, "{face:?} at {limit}");
            if count > 1 {
                assert_eq!(runs[1].0, "c");
            }
        }
    }
}

#[test]
fn justification_distributes_the_gap_without_shifting_the_right_edge() {
    let prose = "a b c ".repeat(1000);
    let face = Face::Mono;
    let font = helixlang::Font::builtin();
    let width = face.width(font, Cut::Plain, prose.trim_end(), 12.) + 4.;
    let f = compile(&format!(
        r#"draw latex([0,0],"{prose}last",face="mono",size=12,textwidth={width},align="justify");"#
    )).unwrap();
    let runs = positions(&f);
    assert_eq!(runs.len(), 3001);
    assert_eq!(
        runs[2999],
        (
            "c",
            (width - face.width(font, Cut::Plain, "c", 12.)).round(),
            0.
        )
    );
    assert_eq!(runs[3000].0, "last");
}

#[test]
fn rotated_caption_and_row_agree_before_the_writer_rounds_coordinates() {
    for angle in [28, 90, -43] {
        let caption = compile(&format!(
            r#"draw latex([9,25],"Area $x$.",size=10,rotate={angle});"#
        ))
        .unwrap();
        let row = compile(&format!(
            r#"draw row([9,25],["Area ",math("x"),"."],gap=0,size=10,rotate={angle});"#
        ))
        .unwrap();
        let a = positions(&caption);
        let b = positions(&row);
        assert_eq!(a.len(), 3);
        assert_eq!(a.len(), b.len());
        for ((text, x, y), (word, u, v)) in a.into_iter().zip(b) {
            assert_eq!(text, word);
            assert!((x - u).abs() < 0.0001 && (y - v).abs() < 0.0001);
        }
    }
}

#[test]
fn shape_text_and_fragments_share_the_same_column_boundary() {
    for (width, lines) in [(17.9995, 1), (17.998, 2)] {
        let shape = compile(&format!(
            r#"draw rect([0,0],text="a b",face="mono",font=10,textwidth={width});"#
        ))
        .unwrap();
        let fragment = compile(&format!(
            r#"draw latex([0,0],"a b",face="mono",size=10,textwidth={width});"#
        ))
        .unwrap();
        let shape = positions(&shape);
        assert_eq!(shape.len(), lines);
        assert!(
            positions(&fragment)
                .iter()
                .map(|p| p.0)
                .eq(shape.iter().map(|p| p.0)),
            "{width}"
        );
    }
}

#[test]
fn text_in_an_inline_box_keeps_its_width_before_a_formula() {
    let plain = compile(r#"draw row([0,0],["Area",math("x")],gap=0);"#).unwrap();
    for src in [
        r#"draw row([0,0],[latex("Area"),math("x")],gap=0);"#,
        r"draw latex([0,0],q(\mbox{Area}$x$));",
        r"draw latex([0,0],q(\mbox{\mbox{Area}}$x$));",
    ] {
        let f = compile(src).unwrap();
        assert_eq!(positions(&f), positions(&plain), "{src}");
        assert!(
            matches!(
                f.items[0],
                Item::Text {
                    text_length: Some(_),
                    ..
                }
            ),
            "{src}"
        );
        assert!(svg::to_svg(&f) == svg::to_svg(&plain), "{src}");
        assert!(
            pdf::to_pdf(&f).unwrap() == pdf::to_pdf(&plain).unwrap(),
            "{src}"
        );
    }
}

pub(super) fn same_output(math: &str, latex: &str) {
    let a = compile(math).unwrap_or_else(|e| panic!("{math}: {e:?}"));
    let b = compile(latex).unwrap_or_else(|e| panic!("{latex}: {e:?}"));
    assert_eq!(a.items.len(), b.items.len());
    assert_eq!(a.bounds, b.bounds, "{latex}");
    assert_eq!(
        format!("{:?}", a.items),
        format!("{:?}", b.items),
        "{latex}"
    );
    assert_eq!(svg::to_svg(&a), svg::to_svg(&b), "{latex}");
    assert_eq!(
        svg::to_html(&a, "Figure"),
        svg::to_html(&b, "Figure"),
        "{latex}"
    );
    assert!(
        pdf::to_pdf(&a).unwrap() == pdf::to_pdf(&b).unwrap(),
        "{latex}"
    );
    #[cfg(feature = "png")]
    assert!(
        helixlang::png::to_png(&a, 2).unwrap() == helixlang::png::to_png(&b, 2).unwrap(),
        "{latex}"
    );
}

#[test]
fn math_is_a_fragment_with_implied_delimiters() {
    for expr in [
        r"\sum_{i=1}^{n} a_i",
        r"\frac{1}{\sqrt{x}}",
        r"\left(\alpha+x^2\right)",
        r"\begin{matrix}a&b\\c&d\end{matrix}",
    ] {
        for options in [
            r#"anchor="base_east",rotate=31"#,
            r#"anchor="center",bg="warm",inset=3"#,
            r#"anchor="west""#,
        ] {
            for (left, right, style) in [
                (r"\[", r"\]", ""),
                ("$", "$", ",inline=true"),
                (r"\(", r"\)", ",inline=true"),
            ] {
                let math = format!(
                    r#"draw math([2.75,-7.5],{expr:?},size=16,color="text",{options}{style});"#
                );
                let body = format!("{left}{expr}{right}");
                let latex = format!(
                    r#"draw latex([2.75,-7.5],{body:?},size=16,color="text",{options});"#
                );
                same_output(&math, &latex);
            }
        }
    }
}

#[test]
fn math_and_latex_use_the_same_boxes_in_every_inline_context() {
    let drawing = r#"
    draw row([1.7,9.2],["A",@term,"B"],rotate=15,gap=3);
    draw circle([21.25,55],8) | label(["north",@term | with(outline=true,name="cap")]) | pin(["east",@term]);
    draw line(anchor("cap","west"),[0,90]);
    draw circle([100.75,40],text="x",split=@term);
    "#;
    same_output(
        &format!(r#"math(q(\sum_i x_i),size=15) as @term; {drawing}"#),
        &format!(r#"latex(q($\sum_i x_i$),size=15) as @term; {drawing}"#),
    );
}

#[test]
fn both_initial_modes_report_math_errors_at_the_original_control_word() {
    for (s, needle) in [
        (r"draw math([0,0],q(α+\bad));", r"\bad"),
        (r"draw latex([0,0],q(标注 $α+\bad$));", r"\bad"),
        (r#"draw latex([0,0],"\\textbf{值 $α+\\bad$}");"#, r"\\bad"),
        (r"draw [0,0] | math(q(x+\bad));", r"\bad"),
        (r"draw circle([0,0],math=q(α+\bad));", r"\bad"),
        (r#"draw rect([0,0]) | with(math="x+\\bad");"#, r"\\bad"),
        (r#"draw math([0,0],"x") | with(text=q(y+\bad));"#, r"\bad"),
        (r"draw row([0,0],[latex(q(值 $x+\bad$))]);", r"\bad"),
        (r"draw circle([0,0],8) | label(math(q(x+\bad)));", r"\bad"),
    ] {
        let e = &compile(s).expect_err(s)[0];
        assert_eq!(
            e.col as usize,
            s[..s.find(needle).unwrap()].chars().count() + 1,
            "{s}: {e}"
        );
        assert!(e.msg.contains(r"\bad"), "{s}: {e}");
    }
}

#[test]
fn a_single_formula_stays_upright_in_a_rotated_shape_or_annotation() {
    let drawing = r#"draw group(rotate=37) {
        draw circle([10.5,20.7],text="A",split=@term)
            | label(["east",@term | with(name="term")]) | pin(["south",@term]);
        draw line(anchor("term","west"),[50,15]);
        draw rect([45,40],math="x^2");
        draw circle([55,60],text="B",split=latex("rate $r$"));
    }"#;
    let math = format!(r#"math("x^2") as @term; {drawing}"#);
    let latex = format!(r#"latex("$x^2$") as @term; {drawing}"#);
    same_output(&math, &latex);
    let fig = compile(&math).unwrap();
    let angles: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Math { rotate, .. } = item {
                Some(*rotate)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(angles, [0., 0., 0., 0., 37.]);
}

#[test]
fn formula_line_endings_are_handled_by_tex_in_rows_and_labels() {
    let drawing = r#"
    draw row([0.25,0],["A",@term]);
    draw circle([50,40],8) | label(@term) | pin(["east",@term]);
    "#;
    let math = format!(r#"math("x% note\n + y") as @term; {drawing}"#);
    let latex = format!(r#"latex(" $x% note\n + y$ ") as @term; {drawing}"#);
    same_output(&math, &latex);
    let err = compile(r#"draw circle([50,40],8) | label("A\nB");"#).unwrap_err();
    assert!(err[0].msg.contains("single line"));
}

#[test]
fn internal_break_hints_have_no_width_and_are_not_public_commands() {
    for expr in [
        r"a\ne b",
        r"a\neq b",
        "a≠b",
        r"a\not=b",
        r"f\colon A\to B",
        r"a\equiv b\pmod n",
        r"x\mod y",
        r"z\pod 2",
    ] {
        let wrapped = format!("${expr}$");
        same_output(
            &format!("draw math([0,0],{expr:?},inline=true);"),
            &format!("draw latex([0,0],{wrapped:?});"),
        );
    }
    let layout = |s| {
        helixlang::math::prepare(s, helixlang::Rgba::rgb(0., 0., 0.), MathStyle::Inline)
            .unwrap()
            .layout
    };
    let neq = layout(r"a\neq b");
    let eq = layout("a=b");
    assert_eq!(neq.width, eq.width);
    assert!(neq.items.len() > eq.items.len());
    assert_eq!(neq.items, layout("a≠b").items);
    assert_eq!(neq.items, layout(r"a\ne b").items);
    for name in [r"\nobreak", r"\allowbreak"] {
        for input in [
            format!("draw math([0,0],{name:?});"),
            format!("draw latex([0,0],q(${name}$));"),
        ] {
            let err = &compile(&input).expect_err(&input)[0];
            assert!(err.msg.contains("not allowed in a formula"), "{err}");
        }
    }
}
