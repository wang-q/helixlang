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
    assert_eq!(latex, "A ->[[Fe(CN)6]^3-] [Ag(NH3)2]+");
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
    assert_eq!(
        formulas
            .iter()
            .map(|(_, s, _)| s.as_str())
            .collect::<Vec<_>>(),
        ["H2O", "CO2", "NaCl", "H2O", "H+", "OH-", "NaCl"]
    );
    assert_eq!(formulas[1].0.x, 8.);
    assert!(
        formulas[1..]
            .iter()
            .all(|(_, _, style)| *style == MathStyle::Inline)
    );
}

#[test]
fn inline_chemistry_records_keep_the_input_language_until_layout() {
    let stored = execute(r#"chem(" H2O ") as @v; [@v:kind,@v:chem]"#).unwrap();
    assert_eq!(
        stored.result,
        execute(r#"["options"," H2O "]"#).unwrap().result
    );
    let record = r#"[["kind","options"],["chem","H2O"]]"#;
    let src = format!(r#"draw row([0,0],[chem("H2O"),math("H2O"),{record}]);"#);
    let fig = compile(&src).unwrap();
    let layouts: Vec<_> = fig
        .items
        .iter()
        .map(|item| {
            let Item::Math { latex, parts, .. } = item else {
                panic!("Expected a formula")
            };
            assert_eq!(latex, "H2O");
            &parts.items
        })
        .collect();
    assert_eq!(layouts.len(), 3);
    assert_eq!(layouts[0], layouts[2]);
    assert_ne!(layouts[0], layouts[1]);
    for (field, why) in [
        (r#"["chem","Ca(OH2"]"#, "Chemical notation at byte 2"),
        (r#"["chem",2]"#, "string"),
        (r#"["chem","H"],["math","x"]"#, "exactly one"),
        (r#"["chem","H"],["text","x"]"#, "exactly one"),
    ] {
        let src = format!(r#"draw row([0,0],[[["kind","options"],{field}]]);"#);
        let d = &compile(&src).unwrap_err()[0];
        assert!(d.msg.contains(why), "{src}: {d}");
    }
}

#[test]
fn native_chemistry_obeys_the_formula_work_limit() {
    let source = "H".repeat(33_000);
    let errors = compile(&format!(r#"draw chem([0,0],"{source}");"#)).unwrap_err();
    assert!(
        errors[0].msg.contains("Layout resource limit exceeded"),
        "{errors:?}"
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
    let mut fig = compile(
        r#"
        draw chem([0,110],"Ag+(aq) + Cl-(aq) -> AgCl(s) v",size=18);
        draw chem([0,60],"N2(g) + 3H2(g) <=>[Fe][heat] 2NH3(g)",size=18);
        draw chem([0,0],"2H2O(l) -> 2H2 ^ + O2 ^",size=18);
    "#,
    )
    .unwrap();
    assert_eq!(fig.items.len(), 3);
    let svg = svg::to_svg(&fig);
    let pdf = helixlang::pdf::to_pdf(&fig).unwrap();
    #[cfg(feature = "png")]
    let png = helixlang::png::to_png(&fig, 2).unwrap();
    for item in &mut fig.items {
        let Item::Math { latex, .. } = item else {
            panic!("Expected a formula")
        };
        latex.clear();
    }
    assert!(svg.contains("<path"));
    assert_eq!(svg::to_svg(&fig), svg);
    assert!(svg::to_html(&fig, "Chemistry").contains("<path"));
    assert_eq!(helixlang::pdf::to_pdf(&fig).unwrap(), pdf);
    #[cfg(feature = "png")]
    {
        assert_eq!(helixlang::png::to_png(&fig, 2).unwrap(), png);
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

#[test]
fn phase_spacing_keeps_the_rounding_before_an_equilibrium_arrow() {
    use helixlang::ir::MathDraw;
    let fig = compile(
        r#"
        draw chem([0,0],"Na",size=18);
        draw chem([0,30],"Na(aq) <=> Na(g)",size=18);
    "#,
    )
    .unwrap();
    let [
        Item::Math { parts: na, .. },
        Item::Math {
            parts: reaction, ..
        },
    ] = &fig.items[..]
    else {
        panic!("Expected two formulas")
    };
    let MathDraw::Glyph { x, char_code, .. } = reaction.items[2] else {
        panic!("Expected state")
    };
    assert_eq!(char_code, '(' as u32);
    // Combining these two advances shifts the arrow outline by one SVG decimal.
    let mu = 1.0 / 18.0;
    assert_eq!(x, (na.width + 5.0 * mu) - 3.0 * mu);
}

#[test]
fn an_inline_binding_can_be_reused_by_the_host_without_parser_state() {
    use helixlang::{Var, Vars, execute_with};
    let saved = execute(r#"chem("A\n ->[Δ] B") as @reaction; @reaction:chem"#).unwrap();
    assert_eq!(
        saved.result,
        Some(helixexpr::Value::Text("A\n ->[Δ] B".into()))
    );
    let vars =
        Vars::from([("s".into(), Var::from(saved.bindings()["reaction"].clone()))]);
    let mut run = execute_with(
        r#"
        @s | with(color="warm") as @hot;
        draw row([0,0],[@hot]);
        draw circle([0,50],5) | label(["east",@hot]);
        @hot:chem
        "#,
        &vars,
    )
    .unwrap();
    assert_eq!(run.result, saved.result);
    let expected = compile(
        r#"
        draw row([0,0],[chem("A ->[Δ] B",color="warm")]);
        draw circle([0,50],5) | label(["east",chem("A ->[Δ] B",color="warm")]);
    "#,
    )
    .unwrap();
    run.figure.bindings.clear();
    assert_eq!(
        helixlang_render::svg::to_svg(run.figure.drawing()),
        svg::to_svg(&expected)
    );
}

#[test]
fn inline_calls_check_the_literal_and_positioned_calls_check_the_final_text() {
    let unused = r#"chem("Ca(OH2") as @unused;"#;
    let err = execute(unused).unwrap_err();
    assert!(err[0].msg.contains("Chemical notation at byte 2"));
    assert_eq!(err[0].col as usize, unused.rfind('(').unwrap() + 1);
    let fig = compile(r#"chem([1,2],"Ca(OH2") as @v; draw @v | with(text="Ca(OH)2");"#)
        .unwrap();
    assert!(matches!(&fig.items[..], [Item::Math { latex, .. }] if latex == "Ca(OH)2"));
}
