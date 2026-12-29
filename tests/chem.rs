//! Native chemical notation, independent of the LaTeX command entry point.

use helixlang::{Item, MathStyle, compile, execute, svg};

#[test]
fn standalone_formulas_and_equations_match_the_layout_reference() {
    let digest = helixexpr::parse("str:sha256(@svg)")
        .unwrap()
        .bind(&["svg"])
        .unwrap();
    let mut actual = String::new();
    for input in [
        "H2O",
        "Ca(OH)2",
        "Fe^3+",
        "NH4+",
        "Fe^{3+}",
        "^{14}_{6}C",
        "[Fe(CN)6]^3-",
        "CuSO4 * 5 H2O",
        "CuSO4·5H2O",
        "K4[Fe(CN)6]",
        "Fe3+",
        "CrO4^2-",
        "1/2 O2 + H2 -> H2O",
        "H2 ^",
        "Ag+(aq) + Cl-(aq) -> AgCl(s) v",
        "2H2O(l) -> 2H2 ^ + O2 ^",
        "0.5O2 + H2 -> H2O",
        "Fe^3+ + e- -> Fe^2+",
        "A ->[][heat] B",
        "A ->[Δ] B",
        "A ->[hν] B",
        "A ->[80 °C] B",
        "NH4+ + OH- -> NH3 + H2O",
        "2H2 + O2 -> 2H2O",
        "N2 + 3H2 <=>[Fe][heat] 2NH3",
        "A ->[H2O] B",
        "A->B->C",
        "A ->[Pt] B",
        "A <- B",
        "A <-> B",
        "A <--> B",
        "A <=>> B",
        "A <<=> B",
    ] {
        actual.push_str(input);
        for inline in [false, true] {
            let options = format!(r#"size=24, color="warm", inline={inline}"#);
            let hxs = format!(r#"draw chem([4,5],"{input}", {options});"#);
            let fig = compile(&hxs).unwrap_or_else(|d| panic!("{input}: {d:?}"));
            let helixexpr::Value::Text(hash) = digest
                .eval(&[helixexpr::Value::Text(svg::to_svg(&fig).into())])
                .unwrap()
                .unwrap()
            else {
                panic!("Expected a digest")
            };
            actual.push('\t');
            actual.push_str(&hash);
        }
        actual.push('\n');
    }
    assert_eq!(actual, include_str!("golden/chem.tsv"));
}

#[test]
fn conditions_and_complex_ions_use_balanced_square_brackets() {
    let a = compile(r#"draw chem([0,0],"A ->[[Fe(CN)6]^3-] [Ag(NH3)2]+");"#).unwrap();
    let Item::Math { latex, .. } = &a.items[0] else {
        panic!("Expected a formula")
    };
    assert!(latex.contains(r"\xrightarrow{[\mathrm"));
    assert!(latex.contains(r"\mathrm{Ag}"));
    assert!(!latex.contains(r"\ce"));
    assert!(svg::to_svg(&a).contains("<path"));
}

#[test]
fn chemical_values_retain_their_source_and_support_inline_contexts() {
    let stored = execute(r#"chem([2,4],"H2O") as @v; [@v:kind,@v:at,@v:text]"#).unwrap();
    assert!(!stored.has_drawing());
    assert_eq!(
        stored.result,
        execute(r#"["chem",[2,4],"H2O"]"#).unwrap().result
    );
    let fig = compile(
        r#"
        "H2O" as @water;
        chem([0,0],@water, size=16) as @v;
        draw @v;
        draw @v | offset([8,32]) | with(text="CO2", inline=true);
        draw row([0,65],["Salt ",chem("NaCl",color="warm")," in ",chem(@water)]);
        draw circle([0,100],10) | label(["north",chem("H+")]);
        draw circle([60,100],10) | pin(["east",chem("OH-")]);
        draw circle([100,100],text="Salt",split=chem("NaCl"));
    "#,
    )
    .unwrap();
    let formulas: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Math {
                pos, latex, style, ..
            } => Some((pos, latex, *style)),
            _ => None,
        })
        .collect();
    assert_eq!(formulas.len(), 7);
    assert_eq!(formulas[0].2, MathStyle::Display);
    assert!(formulas[0].1.contains(r"\mathrm{H}"));
    assert!(formulas[1].1.contains(r"\mathrm{C}"));
    assert_eq!(formulas[1].0.x, 8.);
    assert!(
        formulas[1..]
            .iter()
            .all(|(_, _, style)| *style == MathStyle::Inline)
    );
}

#[test]
fn native_diagnostics_include_the_input_offset_without_changing_math() {
    for (source, pos) in [
        ("", 0),
        ("Ca(OH2", 2),
        ("H2O)", 3),
        ("C()", 2),
        ("Fe^3", 4),
        ("Cl++", 3),
        ("A+B", 2),
        ("N2 ->", 5),
        ("H2 + O2 -> 2Ca(OH2", 14),
        ("A ->[Fe B", 4),
        ("H2-O", 3),
        ("A => B", 2),
        ("H2O + ", 6),
        ("A ->[x][y][z] B", 10),
        ("A ->[\\bad] B", 5),
        ("H2O(foo)", 4),
        ("Na[Cl)", 5),
        ("Fe^", 3),
        ("A ->[] B", 5),
        ("A ->[Pt][] B", 9),
        ("1/0H2O", 2),
        ("1/H2O", 2),
        ("0.H2O", 2),
        ("CuSO4·5Ca(OH2", 10),
        ("A ->[H2O + H2] B", 8),
        ("A ->[Ca(OH2] B", 7),
        ("2e", 1),
        ("e+", 0),
        ("Cl^2-2", 5),
        ("NaCl + λ", 7),
        ("A ->[Δ] B + C)", 14),
    ] {
        for hxs in [
            format!("draw chem([0,0],{source:?});"),
            format!("draw row([0,0],[chem({source:?})]);"),
        ] {
            let err = compile(&hxs).expect_err(&hxs);
            assert!(
                err[0].msg.contains(&format!("byte {pos}:")),
                "{hxs}: {err:?}"
            );
        }
    }
    for cmd in [r"\ce{H2O}", r"\pu{1 mol}", r"\tripledash"] {
        let errors = compile(&format!("draw math([0,0],q({cmd}));")).unwrap_err();
        assert!(
            errors[0].msg.contains("Undefined control sequence"),
            "{errors:?}"
        );
    }
    for s in [
        r#"draw chem([0,0],2);"#,
        r#"draw chem("H2O");"#,
        r#"draw chem([0,0],"NaCl",fixed=1);"#,
        r#"draw chem([0,0],"NaCl",size=0) | with(text="C(");"#,
        r#"draw row([0,0],[chem(2)]);"#,
        r#"draw row([0,0],[chem("NaCl",cut="bold")]);"#,
        r#"draw chem([0,0],q(\ce{NaCl}));"#,
        r#"draw chem([0,0],"C",inline=1);"#,
    ] {
        assert!(compile(s).is_err(), "{s}");
    }
}

#[test]
fn invalid_styles_refer_to_the_formula_and_offer_usable_alternatives() {
    for (src, expected) in [
        (
            r#"draw chem([0,0],"H2O",fill="warm");"#,
            "A formula has no face",
        ),
        (
            r#"draw chem([0,0],"H2O",stroke="warm");"#,
            "A formula has no stroke",
        ),
        (
            r#"draw chem([0,0],"H2O",opacity=0.5);"#,
            "Text and formulas",
        ),
        (
            r#"options(opacity=0.5) as @s; draw chem([0,0],"H2O",style=@s);"#,
            "color=alpha(",
        ),
        (
            r#"draw row([0,0],[chem([1,2],"H2O")]);"#,
            "`chem` value without a position",
        ),
    ] {
        let d = &compile(src).unwrap_err()[0];
        assert!(d.msg.contains(expected), "{src}: {d}");
        assert!(!d.msg.contains("empty string"), "{src}: {d}");
    }
}

#[test]
fn precipitation_and_equilibrium_render_on_all_graphical_backends() {
    let fig = compile(
        r#"
        draw chem([0,110],"Ag+(aq) + Cl-(aq) -> AgCl(s) v",size=18);
        draw chem([0,60],"N2(g) + 3H2(g) <=>[Fe][heat] 2NH3(g)",size=18);
        draw chem([0,0],"2H2O(l) -> 2H2 ^ + O2 ^",size=18);
    "#,
    )
    .unwrap();
    assert_eq!(fig.items.len(), 3);
    assert!(svg::to_svg(&fig).contains("<path"));
    assert!(svg::to_html(&fig, "Chemistry").contains("<path"));
    assert!(helixlang::pdf::to_pdf(&fig).is_ok());
    #[cfg(feature = "png")]
    {
        assert!(helixlang::png::to_png(&fig, 2).is_ok());
        let err = helixlang::terminal::render(&fig, &Default::default()).unwrap_err();
        assert!(err.contains("cannot typeset formulas"));
    }
}

#[test]
fn chemical_errors_locate_literals_in_the_drawing_and_computed_inputs_at_use() {
    for (source, bad) in [
        (
            r#"draw row([0,0],[chem("CuSO4·5Ca(OH2",color="warm")]);"#,
            "(",
        ),
        (
            r#"draw circle([0,0],3) | label(["east",chem("Cl++")]);"#,
            "+",
        ),
        (r#"draw [0,0] | chem("Ca(OH2");"#, "("),
        (r#"draw [0,0] | chem(_,"Ca(OH2");"#, "("),
        (r#"draw "Ca(OH2" | chem([0,0],_);"#, "(OH"),
        (
            r#"chem([0,0],"C") as @v; draw @v | with(text="Ca(OH2");"#,
            "(",
        ),
        (r#"draw chem([0,0],"CuSO4·5Ca(OH2");"#, "("),
        (r#"draw chem([0,0],'A ->[Δ] B + C)', size=12);"#, ")'"),
        (r#"draw chem([0,0],q(Ca\(OH\)2 + O]));"#, "]"),
        (r#"draw chem([0,0],"NH4+\t+ OH- -> C]");"#, "]"),
        (r#"draw chem([0,0],"Ca(OH2" | str:upper());"#, "\"Ca"),
    ] {
        let diag = &compile(source).unwrap_err()[0];
        let column = source[..source.rfind(bad).unwrap()].chars().count() + 1;
        assert_eq!(diag.col as usize, column, "{source}: {diag}");
    }
    let d =
        &compile("\"Ca(OH2\" as @input;\n  draw chem([0,0],@input);").unwrap_err()[0];
    assert_eq!((d.line, d.col), (2, 19));
    let replaced = r#"draw chem([0,0],"H2O") | offset([1,2]) | with(text="Ca(OH2");"#;
    let d = &compile(replaced).unwrap_err()[0];
    assert_eq!(d.col as usize, replaced.rfind('(').unwrap() + 1);
    assert!(d.msg.contains("byte 2:"), "{d}");
}
