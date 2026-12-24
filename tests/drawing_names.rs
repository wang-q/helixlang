//! Name declarations are checked where the name is supplied.

use helixlang::{compile, parse::parse_subset, svg::to_svg};

#[test]
fn every_declaration_requires_nonempty_text() {
    for stmt in [
        "circle [0,0] r=5 KEY;",
        "point [0,0] KEY;",
        "rect [0,0] [8,8] KEY;",
        "ellipse [0,0] size=[8,8] KEY;",
        "line [0,0] [8,8] KEY;",
        "group KEY {circle [0,0] r=5;}",
        "paths KEY {rect [0,0] [8,8];}",
        "edges [0,0] { [8,8] KEY; }",
        "meet 'a' 'b' KEY;",
        "tree [0,0] '(A,B);' branch={KEY width=2};",
    ] {
        for key in [
            "name=123",
            "name",
            "name=''",
            "name=true",
            "name=false",
            "name=null",
            "name=[1,2]",
            "name=#ff5500",
            "name={}",
            "name={1}",
            "name=x=>@x",
        ] {
            let src = stmt.replace("KEY", key);
            let error = &parse_subset(&src).expect_err(&src)[0];
            assert!(error.msg.contains("name="), "{src}: {error}");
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
    let expected =
        to_svg(&compile("circle [0,0] r=5 name=a; line 'a' [20,10];").unwrap());
    for name in ["123", "true", "#ff5500", "#label", "a.b", "点 甲"] {
        for expr in [
            format!("'{name}'"),
            "@n".into(),
            "{@n}".into(),
            "fmt('%()',@n)".into(),
        ] {
            let src = format!(
                "'{name}' as @n; circle [0,0] r=5 name={expr}; line @n [20,10];"
            );
            assert_eq!(to_svg(&compile(&src).expect(&src)), expected, "{src}");
        }
    }
    compile("paths anchors={name=[1,2]} {line [0,0] [4,5];} circle 'name' r=1;")
        .unwrap();
}

#[test]
fn a_bad_computed_name_reports_the_declaration_in_the_failing_iteration() {
    let src = "each ['甲',42] as @id {\n  circle [0,0] r=1 name=@id;\n}";
    let error = &compile(src).unwrap_err()[0];
    assert_eq!(error.line, 2, "{error}");
    assert!(
        error.msg.contains("name=") && error.msg.contains("item 2"),
        "{error}"
    );
    parse_subset("each [] as @id { circle [0,0] r=1 name=item([],0); }").unwrap();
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
            format!("circle [0,0] r=2 name={expr};"),
            format!("circle [0,0] r=2 label={{text='X' name = {expr}}};"),
        ] {
            let d = &parse_subset(&src).expect_err(&src)[0];
            assert!(d.msg.contains(kind), "{src}: {d}");
            assert!(d.col as usize > src.find(expr).unwrap(), "{src}: {d}");
        }
    }
}

#[test]
fn reference_keys_read_the_same_nonempty_text_as_declarations() {
    let source = "'#abcdef' as @n; circle [10,0] r=2 name=@n; circle [0,0] through=@n;
        group clip=@n { rect [0,0] [20,10]; }";
    assert_eq!(
        to_svg(&compile(source).unwrap()),
        to_svg(&compile(&source.replace("#abcdef", "rim")).unwrap())
    );
    for key in ["clip", "through"] {
        for value in ["true", "''", "123", "#abcdef", "{}"] {
            let src = if key == "clip" {
                format!("group clip={value} {{circle [0,0] r=5;}}")
            } else {
                format!("circle [0,0] through={value};")
            };
            let d = &parse_subset(&src).expect_err(&src)[0];
            assert!(d.msg.contains(&format!("{key}=")), "{src}: {d}");
        }
    }
}
