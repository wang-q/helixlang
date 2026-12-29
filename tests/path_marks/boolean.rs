use helixlang::{Item, compile, parse::parse_subset, pdf, svg};
const PAIR: &str = "draw rect([0,0],[10,10], name='a', stroke='none');draw rect([5,0],[15,10], name='b', stroke='none');";
#[test]
fn coincident_edges_and_four_operations() {
    for (op, n) in [
        ("union", 1),
        ("intersection", 1),
        ("difference", 1),
        ("xor", 2),
    ] {
        let src = format!("{PAIR} draw boolean('{op}','a','b', fill='accent');");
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
    let f=compile("draw circle([50,50],40, name='a'); draw circle([50,50],15, name='b'); draw boolean('difference','a','b', name='ring', fill='accent'); draw group(clip='ring') {draw rect([0,0],[100,100], fill='warm');}").unwrap();
    assert!(matches!(&f.items[2],Item::Path{subpaths,..} if subpaths.len()==2));
    assert!(pdf::to_pdf(&f).is_ok());
}
#[test]
fn independent_winding_rules() {
    for (rule, ok) in [("evenodd", false), ("nonzero", true)] {
        let s = format!(
            "draw paths(name='a', fillrule='{rule}') {{draw rect([0,0],[20,20]); draw rect([2,2],[18,18]);}} draw rect([5,5],[10,10], name='b'); draw boolean('intersection','a','b');"
        );
        assert_eq!(compile(&s).is_ok(), ok, "{rule}");
    }
}
#[test]
fn invalid_or_empty_regions_fail() {
    for stmt in [
        "draw boolean('xor','a','a');",
        "draw boolean('difference','a','a');",
        "draw boolean('union','a','missing');",
        "draw line([1,1],[3,2],[2,4], name='c');draw boolean('union','a','c');",
        "draw rect([10,0],[20,10], name='c');draw boolean('intersection','a','c');",
        "draw line([0,0],[1,0],[2,0], close=true, name='c');draw boolean('union','a','c');",
        "draw line([0,0],[8,8],[0,7],[6,0], close=true, name='c'); draw boolean('union','a','c');",
    ] {
        let src = format!("{PAIR}{stmt}");
        parse_subset(&src).expect(&src);
        assert!(compile(&src).is_err(), "{stmt}");
    }
}

#[test]
fn explicit_closure_and_tangency() {
    for src in [
        "draw svg(\"M0 0 H10 V10\", name='a'); draw rect([0,0],[5,5], name='b'); draw boolean('union','a','b');",
        "draw circle([0,0],10, name='a'); draw circle([20,0],10, name='b'); draw boolean('intersection','a','b');",
        "draw line([0,0],[10,0],[10,0],[10,10], close=true, name='a'); draw rect([1,1],[20,20], name='b'); draw boolean('union','a','b');",
    ] {
        parse_subset(src).expect(src);
        assert!(compile(src).is_err(), "{src}");
    }
}

#[test]
fn all_operations_use_text_expressions_for_both_operands() {
    for op in ["union", "intersection", "difference", "xor"] {
        let src = format!("{PAIR} draw boolean('{op}','a','b', fill='accent');");
        let expected = svg::to_svg(&compile(&src).unwrap());
        for operands in [
            "@left,@right",
            "@row:left,@row:right",
            "fmt('%()', @left),str:trim(' b ')",
            "' a ' | str:trim(),' b ' | str:trim()",
            "{(n => @n)('a')},{if(true,'b','a')}",
            "item(['a','b'],0),q(b)",
        ] {
            let src = format!(
                "{PAIR} 'a' as @left; 'b' as @right;
                 [['left','a'],['right','b']] as @row;
                 draw boolean('{op}',{operands}, fill='accent');"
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
            draw circle([30,30],@r, name=@n, stroke='none');
        }
        each [@names] as [@outer,@inner] {
            draw boolean('difference',@outer,@inner, name='ring', fill='accent');
        }
        draw group(clip=' ring ' | str:trim()) { draw rect([0,0],[60,60], fill='warm'); }";
    let direct = "
        draw circle([30,30],20, name='a', stroke='none');
        draw circle([30,30],8, name='b', stroke='none');
        draw boolean('difference','a','b', name='ring', fill='accent');
        draw group([rect([0,0],[60,60], fill='warm')], clip='ring');";
    assert_eq!(
        svg::to_svg(&compile(src).unwrap()),
        svg::to_svg(&compile(direct).unwrap())
    );
}

#[test]
fn invalid_names_fail_at_the_call_and_preserve_expression_errors() {
    for (expr, message) in [
        ("''", "nonempty"),
        ("' ' | str:trim()", "nonempty"),
        ("1", "nonempty"),
        ("false", "nonempty"),
        ("[1,2]", "nonempty"),
        ("anchor('a','east')", "nonempty"),
        ("@missing", "UnknownName"),
        ("missing()", "UnknownName"),
        ("abs()", "Arity"),
        ("item([],0)", "Bounds"),
    ] {
        for args in [format!("{expr},'b'"), format!("'甲',{expr}")] {
            let src = format!("draw boolean('union',{args});");
            let d = &parse_subset(&src).expect_err(&src)[0];
            assert!(d.msg.contains(message), "{src}: {d}");
            let target = if message == "nonempty" {
                "boolean"
            } else {
                expr
            };
            let col = src[..src.find(target).unwrap()].chars().count() as u32 + 1;
            assert_eq!(d.col, col, "{src}: {d}");
        }
    }
    for (src, expected) in [
        ("draw boolean('union',a,b);", "at `a` (Syntax)"),
        ("draw boolean('union','a',b);", "at `b` (Syntax)"),
        ("draw boolean('union',a,'b');", "at `a` (Syntax)"),
        ("draw boolean(union,'a','b');", "at `union` (Syntax)"),
        ("draw boolean('union','a');", "at `boolean` (Arity)"),
        (
            "each [] as @i { draw boolean('union',a,b); }",
            "at `a` (Syntax)",
        ),
    ] {
        let errors = parse_subset(src).expect_err(src);
        assert!(errors[0].msg.contains(expected), "{src}: {errors:?}");
    }
    parse_subset("each [] as @i { draw boolean('union',@missing,item([],0)); }")
        .unwrap();
    let bad = "each [] as @i { draw boolean('union',@i,abs()); }";
    assert!(parse_subset(bad).unwrap_err()[0].msg.contains("Arity"));
}

#[test]
fn a_missing_boolean_region_never_mentions_clipping() {
    for stmt in [
        "draw boolean('union','a','missing');",
        "draw point([0,0],'p'); draw boolean('union','p','b');",
        "draw line([0,0],[1,1], name='a'); draw boolean('union','a','b');",
    ] {
        let src = format!("{PAIR}{stmt}");
        parse_subset(&src).expect(&src);
        let d = &compile(&src).expect_err(&src)[0];
        assert!(!d.msg.contains("clip"), "{src}: {d}");
    }
}

#[test]
fn boolean_checks_operations_when_the_call_is_evaluated() {
    parse_subset("each [] as @i { draw boolean('minus',@i,@missing); }").unwrap();
    for src in [
        "draw boolean('minus','a','b');",
        "each [1] as @i { draw boolean('minus','a','b'); }",
    ] {
        let d = &parse_subset(src).expect_err(src)[0];
        assert!(
            d.msg.contains("Unknown boolean operation `minus`"),
            "{src}: {d}"
        );
        assert_eq!(d.col as usize, src.find("boolean").unwrap() + 1);
    }
}

#[test]
fn named_operands_accept_expressions_and_reject_invalid_names() {
    for (prefix, tail) in [
        ("draw group([circle([0,0],2)], clip=", ");"),
        ("draw meet('a',", ") | with(name='p');"),
        ("draw boolean('union','a',", ");"),
    ] {
        for operand in ["' b ' | str:trim()", "{'b'}", "@row:b"] {
            let src = format!("[['b','b']] as @row; {prefix}{operand}{tail}");
            parse_subset(&src).expect(&src);
        }
        for operand in ["b", "[0,0]", "''", "anchor('a','east')", "item([],0)"] {
            let src = format!("{prefix}{operand}{tail}");
            let d = &parse_subset(&src).expect_err(&src)[0];
            let col = if matches!(operand, "b" | "item([],0)") {
                prefix.len() + 1
            } else if let Some(at) = prefix.find("clip=") {
                at + 1
            } else {
                6
            };
            assert_eq!(d.col as usize, col, "{src}: {d}");
        }
    }
}
