use helixlang::{compile, parse::parse_subset, pdf, svg};

#[test]
fn isolated_vector_group() {
    let f=compile("bbox [[0,0],[30,10]]; draw group() | opacity(0.5) {draw rect([0,0],[20,10]) | fill('accent') | stroke('none'); draw rect([10,0],[30,10]) | fill('accent') | stroke('none');}").unwrap();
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
    assert!(compile("draw group() | opacity(2) {draw circle([0,0],2);}").is_err());
}

#[test]
fn all_opacity_inputs_check_the_interval_before_rounding() {
    for template in [
        "draw line([0,0],[8,8]) | opacity(AMOUNT);",
        "draw rect([0,0],[8,8]) | fill('warm') | opacity(AMOUNT);",
        "draw point([0,0],'a') | dot() | opacity(AMOUNT);",
        "draw group() | opacity(AMOUNT) {draw circle([0,0],2);}",
        "style dim= options() | opacity(AMOUNT); draw circle([0,0],2) | style('dim');",
        "style dim= options() | opacity(AMOUNT); draw group() | style('dim') {draw circle([0,0],2);}",
        "draw tree([0,0],'(A,B);') | depth(10) | branch(options() | name('A') | opacity(AMOUNT));",
        "draw circle([0,0],3) | fill(alpha('warm',AMOUNT));",
        "draw text([0,0],'[X]{color=warm@AMOUNT}');",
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
        "style dim= options() | opacity(@a);",
        "style dim= options() | opacity(@a); draw line([0,0],[8,8]) | style('dim') | opacity(0.5);",
        "draw circle([0,0],3) | opacity(0.5) | opacity(@a);",
        "draw tree([0,0],'(A,B);') | depth(10) | branch(options() | name('A') | opacity(@a));",
        "draw group() | opacity(@a) {draw circle([0,0],3);}",
    ] {
        let src = format!("each [0.5,1.00000001] as @a {{\n  {body}\n}}");
        let d = &parse_subset(&src).expect_err(&src)[0];
        assert_eq!(
            (d.line, d.col),
            (2, body.find("opacity(@a)").unwrap() as u32 + 3),
            "{src}: {d}"
        );
        assert!(
            d.msg.contains("opacity") && d.msg.contains("item 2"),
            "{src}: {d}"
        );
    }
    for value in ["'a'", "'#ffffff'", "[]", "null", "'0.2'", "true", "[0,1]"] {
        let src = format!("style dim= options() | opacity({value});");
        let d = &parse_subset(&src).expect_err(&src)[0];
        assert!(d.msg.contains("opacity"), "{src}: {d}");
    }
    parse_subset("style dim= options() | opacity();").unwrap_err();
    compile("each [] as @i { draw circle([0,0],2) | opacity(item([],0)); draw group() | opacity(2) {} }")
        .unwrap();
    compile("draw paths() | anchors([['opacity',[1,2]]]) {draw line([0,0],[5,6]);} draw circle('opacity',2);")
        .unwrap();
}

#[test]
fn opacity_multiplies_existing_ink_and_valid_overrides_keep_their_order() {
    let expected =
        compile("draw line([0,0],[8,8]) | stroke(alpha('warm',0.125));").unwrap();
    let src = "style dim= options() | opacity(0.1);
        draw line([0,0],[8,8]) | stroke(alpha('warm',0.25)) | style('dim') | opacity(0.3) | opacity(0.5);";
    assert_eq!(svg::to_svg(&compile(src).unwrap()), svg::to_svg(&expected));
}
