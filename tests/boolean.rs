use helixlang::{Item, compile, parse::parse_subset, pdf, svg};
const PAIR: &str =
    "rect [0,0] [10,10] name=a stroke=none;rect [5,0] [15,10] name=b stroke=none;";
#[test]
fn coincident_edges_and_four_operations() {
    for (op, n) in [
        ("union", 1),
        ("intersection", 1),
        ("difference", 1),
        ("xor", 2),
    ] {
        let src = format!("{PAIR} boolean {op} 'a' 'b' fill=accent;");
        let f = compile(&src).unwrap();
        assert!(
            matches!(f.items.last(),Some(Item::Path{subpaths,..}) if subpaths.len()==n && subpaths.iter().all(|s|s.closed)),
            "{op}"
        );
        assert!(pdf::to_pdf(&f).is_ok());
        assert_eq!(svg::to_svg(&f), svg::to_svg(&compile(&src).unwrap()));
    }
}
#[test]
fn curved_hole_can_be_reused() {
    let f=compile("circle [50,50] r=40 name=a; circle [50,50] r=15 name=b; boolean difference 'a' 'b' name=ring fill=accent; group clip=ring {rect [0,0] [100,100] fill=warm;}").unwrap();
    assert!(matches!(&f.items[2],Item::Path{subpaths,..} if subpaths.len()==2));
    assert!(pdf::to_pdf(&f).is_ok());
}
#[test]
fn independent_winding_rules() {
    for (rule, ok) in [("evenodd", false), ("nonzero", true)] {
        let s = format!(
            "paths name=a fillrule={rule} {{rect [0,0] [20,20]; rect [2,2] [18,18];}} rect [5,5] [10,10] name=b; boolean intersection 'a' 'b';"
        );
        assert_eq!(compile(&s).is_ok(), ok, "{rule}");
    }
}
#[test]
fn invalid_or_empty_regions_fail() {
    for stmt in [
        "boolean xor 'a' 'a';",
        "boolean difference 'a' 'a';",
        "boolean union 'a' 'missing';",
        "line [1,1] [3,2] [2,4] name=c;boolean union 'a' 'c';",
        "rect [10,0] [20,10] name=c;boolean intersection 'a' 'c';",
        "line [0,0] [1,0] [2,0] close name=c;boolean union 'a' 'c';",
        "line [0,0] [8,8] [0,7] [6,0] close name=c; boolean union 'a' 'c';",
    ] {
        let src = format!("{PAIR}{stmt}");
        parse_subset(&src).expect(&src);
        assert!(compile(&src).is_err(), "{stmt}");
    }
}

#[test]
fn explicit_closure_and_tangency() {
    for src in [
        "svg \"M0 0 H10 V10\" name=a; rect [0,0] [5,5] name=b; boolean union 'a' 'b';",
        "circle [0,0] r=10 name=a; circle [20,0] r=10 name=b; boolean intersection 'a' 'b';",
        "line [0,0] [10,0] [10,0] [10,10] close name=a; rect [1,1] [20,20] name=b; boolean union 'a' 'b';",
    ] {
        parse_subset(src).expect(src);
        assert!(compile(src).is_err(), "{src}");
    }
}

#[test]
fn all_operations_use_text_expressions_for_both_operands() {
    for op in ["union", "intersection", "difference", "xor"] {
        let src = format!("{PAIR} boolean {op} 'a' 'b' fill=accent;");
        let expected = svg::to_svg(&compile(&src).unwrap());
        for operands in [
            "@left @right",
            "@row:left @row:right",
            "fmt('%()', @left) trim(' b ')",
            "' a ' | trim() ' b ' | trim()",
            "{(n => @n)('a')} {if(true,'b','a')}",
            "item(['a','b'],0) q(b)",
        ] {
            let src = format!(
                "{PAIR} 'a' as @left; 'b' as @right;
                 [['left','a'],['right','b']] as @row;
                 boolean {op} {operands} fill=accent;"
            );
            assert_eq!(svg::to_svg(&compile(&src).expect(&src)), expected, "{src}");
        }
    }
}

#[test]
fn computed_region_names_can_be_reused_in_a_loop_and_a_clip() {
    let src = "
        ['外 圈', '#ff5500'] as @names;
        each @names | zip_strict([20,8]) as [@n,@r] {
            circle [30,30] r=@r name=@n stroke=none;
        }
        each [@names] as [@outer,@inner] {
            boolean difference @outer @inner name='ring' fill=accent;
        }
        clip ' ring ' | trim();
        rect [0,0] [60,60] fill=warm;";
    let direct = "
        circle [30,30] r=20 name=a stroke=none;
        circle [30,30] r=8 name=b stroke=none;
        boolean difference 'a' 'b' name=ring fill=accent;
        clip 'ring'; rect [0,0] [60,60] fill=warm;";
    assert_eq!(
        svg::to_svg(&compile(src).unwrap()),
        svg::to_svg(&compile(direct).unwrap())
    );
}

#[test]
fn invalid_names_fail_at_the_operand_and_preserve_expression_errors() {
    for (expr, message) in [
        ("''", "nonempty"),
        ("' ' | trim()", "nonempty"),
        ("1", "nonempty"),
        ("false", "nonempty"),
        ("[1,2]", "nonempty"),
        ("anchor('a','east')", "nonempty"),
        ("@missing", "UnknownName"),
        ("missing()", "UnknownName"),
        ("abs()", "Arity"),
        ("item([],0)", "Bounds"),
    ] {
        for args in [format!("{expr} 'b'"), format!("'甲' {expr}")] {
            let src = format!("boolean union {args};");
            let d = &parse_subset(&src).expect_err(&src)[0];
            assert!(d.msg.contains(message), "{src}: {d}");
            let col = src[..src.find(expr).unwrap()].chars().count() as u32 + 1;
            assert_eq!(d.col, col, "{src}: {d}");
        }
    }
    for src in [
        "boolean union a b;",
        "boolean union 'a' b;",
        "boolean union a 'b';",
        "boolean 'union' 'a' 'b';",
        "boolean union 'a';",
        "each [] as @i { boolean union a b; }",
    ] {
        parse_subset(src).expect_err(src);
    }
    parse_subset("each [] as @i { boolean union @missing item([],0); }").unwrap();
    let bad = "each [] as @i { boolean union @i abs(); }";
    assert!(parse_subset(bad).unwrap_err()[0].msg.contains("Arity"));
}

#[test]
fn a_missing_boolean_region_never_mentions_clipping() {
    for stmt in [
        "boolean union 'a' 'missing';",
        "point [0,0] name=p; boolean union 'p' 'b';",
        "line [0,0] [1,1] name=a; boolean union 'a' 'b';",
    ] {
        let src = format!("{PAIR}{stmt}");
        parse_subset(&src).expect(&src);
        let d = &compile(&src).expect_err(&src)[0];
        assert!(!d.msg.contains("clip"), "{src}: {d}");
    }
}

#[test]
fn operation_names_are_checked_before_region_lookup_even_in_empty_loops() {
    for src in [
        "boolean minus 'a' 'b';",
        "each [] as @i { boolean minus @i @missing; }",
        "each [1] as @i { boolean minus @i @missing; }",
    ] {
        let d = &parse_subset(src).expect_err(src)[0];
        assert!(
            d.msg.contains("Unknown boolean operation `minus`"),
            "{src}: {d}"
        );
        assert_eq!(d.col as usize, src.find("minus").unwrap() + 1);
    }
}

#[test]
fn named_operands_have_the_same_boundaries_in_region_and_intersection_statements() {
    for prefix in ["clip ", "meet 'a' ", "boolean union 'a' "] {
        let tail = if prefix.starts_with("meet") {
            " name=p;"
        } else {
            ";"
        };
        let src = format!("{prefix}b{tail}");
        let d = &parse_subset(&src).expect_err(&src)[0];
        assert!(d.msg.contains("quoted name"), "{src}: {d}");
        for operand in ["' b ' | trim()", "{'b'}", "@row:b"] {
            let src = format!("[['b','b']] as @row; {prefix}{operand}{tail}");
            parse_subset(&src).expect(&src);
        }
        for operand in ["[0,0]", "''", "anchor('a','east')", "item([],0)"] {
            let src = format!("{prefix}{operand}{tail}");
            let d = &parse_subset(&src).expect_err(&src)[0];
            assert_eq!(d.col as usize, prefix.len() + 1, "{src}: {d}");
        }
    }
}
