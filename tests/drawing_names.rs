//! Name declarations are checked where the name is supplied.

use helixlang::{compile, parse::parse_subset, svg::to_svg};

#[test]
fn every_declaration_requires_nonempty_text() {
    for stmt in [
        "draw circle([0,0],5) KEY;",
        "draw point([0,0]) KEY;",
        "draw rect([0,0],[8,8]) KEY;",
        "draw ellipse([0,0]) | size([8,8]) KEY;",
        "draw line([0,0],[8,8]) KEY;",
        "draw group() KEY {draw circle([0,0],5);}",
        "draw paths() KEY {draw rect([0,0],[8,8]);}",
        "draw edges([0,0],[arm([8,8]) KEY]);",
        "draw meet('a','b') KEY;",
        "draw tree([0,0],'(A,B);') | branch(options() KEY | width(2));",
    ] {
        for key in [
            "| name(123)",
            "| name()",
            "| name('')",
            "| name(true)",
            "| name(false)",
            "| name(null)",
            "| name([1,2])",
            "| name(1.25)",
            "| name(options())",
            "| name({1})",
            "| name(x=>@x)",
        ] {
            let src = stmt.replace("KEY", key);
            let error = &parse_subset(&src).expect_err(&src)[0];
            assert!(error.msg.contains("name"), "{src}: {error}");
            let start = src.find("name").unwrap() + 1;
            assert!(
                (start..=start + 5).contains(&(error.col as usize)),
                "{src}: {error}"
            );
        }
    }
}

#[test]
fn text_keeps_its_spelling_in_names_and_references() {
    let expected = to_svg(
        &compile("draw circle([0,0],5) | name('a'); draw line('a',[20,10]);").unwrap(),
    );
    for name in ["123", "true", "#ff5500", "#label", "a.b", "点 甲"] {
        for expr in [
            format!("'{name}'"),
            "@n".into(),
            "{@n}".into(),
            "fmt('%()',@n)".into(),
        ] {
            let src = format!(
                "'{name}' as @n; draw circle([0,0],5) | name({expr}); draw line(@n,[20,10]);"
            );
            assert_eq!(to_svg(&compile(&src).expect(&src)), expected, "{src}");
        }
    }
    compile("draw paths() | anchors([['name',[1,2]]]) {draw line([0,0],[4,5]);} draw circle('name',1);")
        .unwrap();
}

#[test]
fn a_bad_computed_name_reports_the_declaration_in_the_failing_iteration() {
    let src = "each ['甲',42] as @id {\n  draw circle([0,0],1) | name(@id);\n}";
    let error = &compile(src).unwrap_err()[0];
    assert_eq!(error.line, 2, "{error}");
    assert!(
        error.msg.contains("name") && error.msg.contains("item 2"),
        "{error}"
    );
    parse_subset("each [] as @id { draw circle([0,0],1) | name(item([],0)); }").unwrap();
}

#[test]
fn an_invalid_expression_is_not_a_bare_name_flag() {
    for (expr, kind) in [
        ("@missing", "UnknownName"),
        ("abs()", "Arity"),
        ("1+", "Syntax"),
        ("item([],0)", "Bounds"),
    ] {
        for src in [
            format!("draw circle([0,0],2) | name({expr});"),
            format!(
                "draw circle([0,0],2) | label(options() | text('X') | name({expr}));"
            ),
        ] {
            let d = &parse_subset(&src).expect_err(&src)[0];
            assert!(d.msg.contains(kind), "{src}: {d}");
            assert!(d.col as usize > src.find(expr).unwrap(), "{src}: {d}");
        }
    }
}

#[test]
fn reference_keys_read_the_same_nonempty_text_as_declarations() {
    let source = "'#abcdef' as @n; draw circle([10,0],2) | name(@n); draw circle([0,0]) | through(@n);
        draw group() | clip(@n) { draw rect([0,0],[20,10]); }";
    assert_eq!(
        to_svg(&compile(source).unwrap()),
        to_svg(&compile(&source.replace("#abcdef", "rim")).unwrap())
    );
    for key in ["clip", "through"] {
        for value in ["true", "''", "123", "[1,2]", "options()"] {
            let src = if key == "clip" {
                format!("draw group() | clip({value}) {{draw circle([0,0],5);}}")
            } else {
                format!("draw circle([0,0]) | through({value});")
            };
            let d = &parse_subset(&src).expect_err(&src)[0];
            assert!(d.msg.contains(&format!("`{key}`")), "{src}: {d}");
        }
    }
}
