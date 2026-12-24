use helixlang::{compile, parse::parse_subset, pdf, svg};

#[test]
fn isolated_vector_group() {
    let f=compile("bbox [0,0] [30,10]; group opacity=0.5 {rect [0,0] [20,10] fill=accent stroke=none; rect [10,0] [30,10] fill=accent stroke=none;}").unwrap();
    assert!(svg::to_svg(&f).contains("<g opacity=\"0.5\">"));
    let bytes = pdf::to_pdf(&f).unwrap();
    let s = String::from_utf8_lossy(&bytes);
    for tag in ["/Subtype /Form", "/Transparency", "/ca 0.5"] {
        assert!(s.contains(tag), "{tag}");
    }
    assert!(!s.contains("/Subtype /Image"));
    #[cfg(feature = "png")]
    {
        let img = tiny_skia::Pixmap::decode_png(&helixlang::png::to_png(&f, 1).unwrap())
            .unwrap();
        assert_eq!(img.pixel(5, 5), img.pixel(15, 5));
        assert!(matches!(img.pixel(15, 5).unwrap().alpha(), 127 | 128));
    }
    assert!(compile("group opacity=2 {circle [0,0] r=2;}").is_err());
}

#[test]
fn all_opacity_inputs_check_the_interval_before_rounding() {
    for template in [
        "line [0,0] [8,8] opacity=AMOUNT;",
        "rect [0,0] [8,8] fill=warm opacity=AMOUNT;",
        "point [0,0] name=a dot opacity=AMOUNT;",
        "group opacity=AMOUNT {circle [0,0] r=2;}",
        "style dim=opacity=AMOUNT; circle [0,0] r=2 style=dim;",
        "style dim=opacity=AMOUNT; group style=dim {circle [0,0] r=2;}",
        "tree [0,0] '(A,B);' depth=10 branch={name=A opacity=AMOUNT};",
        "circle [0,0] r=3 fill=alpha('warm',AMOUNT);",
        "text [0,0] '[X]{color=warm@AMOUNT}';",
    ] {
        for n in ["0", "-0", "1", "0.25", "0.999999999"] {
            let src = template.replace("AMOUNT", n);
            compile(&src).expect(&src);
        }
        for n in ["-1", "-1e-90", "1.00000001", "1.5", "NaN", "Inf", "-Inf"] {
            let src = template.replace("AMOUNT", n);
            let d = &compile(&src).expect_err(&src)[0];
            assert!(
                d.msg.contains("opacity") && d.msg.contains("0 and 1"),
                "{src}: {d}"
            );
        }
    }
}

#[test]
fn an_invalid_opacity_is_reported_where_it_was_written() {
    for body in [
        "style dim=opacity=@a;",
        "style dim=opacity=@a; line [0,0] [8,8] style=dim opacity=0.5;",
        "circle [0,0] r=3 opacity=0.5 opacity=@a;",
        "tree [0,0] '(A,B);' depth=10 branch={name=A opacity=@a};",
        "group opacity=@a {circle [0,0] r=3;}",
    ] {
        let src = format!("each [0.5,1.00000001] as @a {{\n  {body}\n}}");
        let d = &parse_subset(&src).expect_err(&src)[0];
        assert_eq!(
            (d.line, d.col),
            (2, body.find("@a").unwrap() as u32 + 3),
            "{src}: {d}"
        );
        assert!(
            d.msg.contains("opacity") && d.msg.contains("item 2"),
            "{src}: {d}"
        );
    }
    for value in ["a", "#ffffff", "{}", "null", "'0.2'", "true", "[0,1]"] {
        let src = format!("style dim=opacity={value};");
        let d = &parse_subset(&src).expect_err(&src)[0];
        assert!(d.msg.contains("opacity"), "{src}: {d}");
    }
    parse_subset("style dim=opacity;").unwrap_err();
    compile("each [] as @i { circle [0,0] r=2 opacity=item([],0); group opacity=2 {} }")
        .unwrap();
    compile("paths anchors={opacity=[1,2]} {line [0,0] [5,6];} circle 'opacity' r=2;")
        .unwrap();
}

#[test]
fn opacity_multiplies_existing_ink_and_valid_overrides_keep_their_order() {
    let expected = compile("line [0,0] [8,8] stroke=alpha('warm',0.125);").unwrap();
    let src = "style dim=opacity=0.1;
        line [0,0] [8,8] stroke=alpha('warm',0.25) style=dim opacity=0.5 opacity=0.3;";
    assert_eq!(svg::to_svg(&compile(src).unwrap()), svg::to_svg(&expected));
}
