//! Public HXS expression positions and host inputs.

use helixlang::{
    Font, Var, Vars,
    ast::{Coord, Stmt},
    expr::{self, Value},
    parse::parse_with,
};

fn drawing(source: &str) -> Vec<Stmt> {
    parse_with(source, &Vars::new(), Font::builtin())
        .unwrap_or_else(|e| panic!("{source}: {e:?}"))
}

fn svg(source: &str) -> String {
    let figure =
        helixlang::compile(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
    helixlang::svg::to_svg(&figure)
}

fn invalid(source: &str) -> helixlang::Diag {
    parse_with(source, &Vars::new(), Font::builtin())
        .expect_err(source)
        .remove(0)
}

fn circles(stmts: &[Stmt]) -> Vec<(f32, f32, f32)> {
    stmts
        .iter()
        .map(|stmt| {
            let Stmt::Circle {
                pts, r: Some(r), ..
            } = stmt
            else {
                panic!("{stmt:?}")
            };
            let [Coord::Abs(x, y)] = pts.as_slice() else {
                panic!("{pts:?}")
            };
            (*x, *y, *r)
        })
        .collect()
}

#[test]
fn lexical_bindings_cross_statements_and_closures_keep_their_captures() {
    let source = "10 as @x; (n => @x + @n) as @f;
        draw circle([@x, @f(1)],2);
        @x + 20 as @x; [@x, @f(2)] as [@a,@b];
        draw circle([@a, @b],{3 as @x; @x*2});";
    assert_eq!(circles(&drawing(source)), [(10., 11., 2.), (30., 12., 6.)]);
    assert!(invalid("draw circle([@x,0],1);").msg.contains('x'));
    assert!(invalid("@x + 1 as @x;").msg.contains('x'));
    assert!(invalid("[1] as [@x,@y];").msg.contains("Type"));
    invalid("10 as r;");
    assert!(drawing("10 as @x").is_empty());
    invalid("draw group() { 10 as @x }");
}

#[test]
fn bare_lambda_parameters_can_share_a_drawing_statement_name() {
    for name in helixlang::STATEMENTS
        .into_iter()
        .chain(["let", "each", "x", "行", "_"])
    {
        let src = format!("{name} // parameter\n => {{ @{name} + 1 }};");
        let program = expr::parse(&src).unwrap().bind(&[]).unwrap();
        assert_eq!(program.eval(&[]), Ok(None));
        let figure = helixlang::compile(&src).expect(&src);
        assert!(figure.items.is_empty() && figure.bindings.is_empty());
    }

    let src = "each [1,2] as @i { group => @group + @i; draw circle([@i,0],1); }";
    assert_eq!(circles(&drawing(src)), [(1., 0., 1.), (2., 0., 1.)]);
    for src in ["let x = 1;", "each [] as @x { let n = 1; }"] {
        let d = invalid(src);
        assert!(d.msg.contains("Unknown statement `let`"), "{src}: {d}");
    }
    assert!(invalid("let => ;").msg.contains("Syntax"));
}

#[test]
fn observing_bindings_does_not_change_the_public_work_or_depth_limits() {
    for (expression, name) in [
        (r#"len(fmt("%(:999974)中中",0))"#, "count"),
        ("reduce(range(96),null,(a,x)=>[@a])", "nested"),
    ] {
        let program = expr::parse(expression).unwrap().bind(&[]).unwrap();
        let expected = program.eval(&[]).unwrap().unwrap();
        let src = format!("{expression} as @{name};");
        let stmt = expr::parse(&src).unwrap().bind(&[]).unwrap();
        assert_eq!(stmt.eval(&[]), Ok(None));
        let fig = helixlang::compile(&src).expect(&src);
        assert_eq!(fig.bindings[name], expected);
        let repeated = format!("each [1,2] as @i {{ {src} draw circle([@i,0],1); }}");
        assert_eq!(circles(&drawing(&repeated)).len(), 2);
    }
    for src in [
        r#"len(fmt("%(:999975)中中",0)) as @count;"#,
        "reduce(range(97),null,(a,x)=>[@a]) as @nested;",
    ] {
        let err = expr::parse(src)
            .unwrap()
            .bind(&[])
            .unwrap()
            .eval(&[])
            .unwrap_err();
        assert_eq!(err.kind, expr::Kind::Limit);
        let diag = invalid(src);
        assert!(diag.msg.contains("(Limit)"), "{diag}");
        assert_eq!(diag.col as usize, 1 + src[..err.span.start].chars().count());
    }
}

#[test]
fn only_final_visible_targets_escape_a_statement() {
    let src = "
        [1 as @x, (n => @n+@x) as @f, 2 as @x, { 3 as @x; @x }] as @all;
        if(true, 4 as @local, null);
        false or (5 as @branch);
        n => @n as @hidden;
        draw circle([@x,@f(8)],item(@all,3));";
    let fig = helixlang::compile(src).unwrap();
    assert_eq!(fig.bindings.keys().collect::<Vec<_>>(), ["all", "f", "x"]);
    assert_eq!(fig.bindings["x"], Value::Int(2));
    assert_eq!(circles(&drawing(src)), [(2., 9., 3.)]);
    let repeated = format!("each [1,2] as @i {{ {src} }}");
    assert_eq!(circles(&drawing(&repeated)), [(2., 9., 3.); 2]);
    assert!(helixlang::compile(&repeated).unwrap().bindings.is_empty());
}

#[test]
fn blocks_and_argument_lists_obey_helixexpr_scopes() {
    let source = "10 as @x;
        draw group() { 3 as @x; draw circle([@x, 0],1); }
        draw circle([@x, { 2 as @x; @x + 1 }],@x);
        [4 as @a, @a+1] as @pair;
        draw circle([@a, item(@pair,-1)],1);";
    let result = drawing(source);
    let Stmt::Group { body, .. } = &result[0] else {
        panic!()
    };
    assert_eq!(circles(body), [(3., 0., 1.)]);
    assert_eq!(circles(&result[1..]), [(10., 3., 10.), (4., 5., 1.)]);
    invalid("draw circle([{ 2 as @t; @t }, @t],1);");
    assert_eq!(
        circles(&drawing("draw circle([3 as @t, @t],1);")),
        [(3., 3., 1.)]
    );
    assert_eq!(
        circles(&drawing("draw circle([3 as @t, @t],@t);")),
        [(3., 3., 3.)]
    );
    assert_eq!(
        circles(&drawing("draw circle([1 as @x,@x+1]) | r(@x+4);")),
        [(1., 2., 5.)]
    );
    invalid("draw circle([1 as @x,0],3); draw circle([@x,0],3);");
    invalid("draw circle({[3 as @t, @t]},@t);");
}

#[test]
fn embedded_arithmetic_and_complex_values_match_independent_execution() {
    for expression in [
        "max(10, min(2, 3)) + 1",
        "(2 + 3) * 4",
        "1e-1 * 20",
        "1 + +2",
        "1 - -2",
        "if(1 != 2,3,4)",
        "sin_deg(90)",
        "map([1,2], x => @x * 2) | sum()",
        "([x,y] => @x*@y)([2,5])",
        "item([1,2],-1)",
        "{ [[\"x\",2]] as @row; @row:x }",
        "len(q(a,b;{}))",
        "max(1, // ) ; ,\n 2) + 1",
        "16777217 - 16777216",
        "if(0 and 1/0,1,5)",
    ] {
        let program = expr::parse(expression).unwrap().bind(&[]).unwrap();
        let result = program.eval(&[]).unwrap();
        assert_eq!(result, program.optimized().eval(&[]).unwrap());
        let n = result.unwrap().as_f64().unwrap() as f32;
        let source = format!(
            "draw circle([{expression}, {expression}],{expression}) | fill('warm');"
        );
        assert_eq!(circles(&drawing(&source)), [(n, n, n)], "{expression}");
    }
}

#[test]
fn array_values_are_not_implicit_loops() {
    let input = "[10,20,30] as @rs;";
    invalid(&format!("{input} draw circle([0,0],@rs);"));
    let source = format!("{input} each @rs as @r {{ draw circle([0,0],@r); }}");
    assert_eq!(
        circles(&drawing(&source)),
        [(0., 0., 10.), (0., 0., 20.), (0., 0., 30.)]
    );
    assert!(drawing("each [] as @n { draw circle([@n,0],1); }").is_empty());
    invalid("each 3 as @n { draw circle([@n,0],1); }");
    invalid("each [[1,2],[3]] as [@x,@y] { draw circle([@x,@y],1); }");
    invalid("each [1] as @v { 2 as @local; } draw circle([@local,0],1);");
}

#[test]
fn typed_inputs_and_text_are_not_reparsed_as_source() {
    let label = "A\"; draw circle([9,9],10); // {value}";
    let vars = Vars::from([
        ("label".into(), Var::Text(label.into())),
        ("n".into(), Var::Value(Value::Int(9_007_199_254_740_993))),
    ]);
    let src = "@n-9007199254740992 as @x; draw text([@x,2],@label);";
    let stmts = parse_with(src, &vars, Font::builtin()).unwrap();
    assert!(
        matches!(&stmts[..], [Stmt::Text {at: Coord::Abs(1.,2.), text, ..}] if text == label)
    );
}

#[test]
fn error_positions_are_in_the_original_utf8_source() {
    let s = "1 as @宽;\ndraw circle([@宽,\n  @宽 + @缺失],1);";
    let d = invalid(s);
    assert_eq!((d.line, d.col), (3, 8), "{d:?}");
    assert!(d.msg.contains("缺失"));
    for expr in ["null", "[1,2]", "1/0", "sqrt(-1)", "{ 1; }", "true"] {
        let d = invalid(&format!("draw circle([{expr}, 0],1);"));
        assert_eq!((d.line, d.col), (1, 6), "{expr}: {d:?}");
    }
}

#[test]
fn host_calls_are_typed_and_do_not_override_builtins() {
    for name in [
        "rad",
        "atan2_deg",
        "clamp",
        "mix",
        "width",
        "zip_strict",
        "row_by_key",
    ] {
        assert_eq!(expr::builtin_arity(name), None, "{name}");
    }
    let result = drawing(
        r##"
        draw circle([60 | rad() | cos(), 45 | rad() | tan()],atan2_deg(2,0));
        draw circle([sin(90), clamp(4,1,2)],width("ab", 12));
        draw circle([0,0],if(1,2,rad(null))) | fill(mix("#00000000", "#ffffff", 0.5));
    "##,
    );
    let values = circles(&result);
    assert_eq!(values[0], (0.5, 1., 90.));
    assert_eq!(
        values[1],
        (
            90f32.sin(),
            2.,
            helixlang::Face::Ui.width(Font::builtin(), helixlang::Cut::Plain, "ab", 12.)
        )
    );
    let Stmt::Circle { keys, .. } = &result[2] else {
        panic!()
    };
    let Some(helixlang::ast::Value::Color(c)) = &keys[0].value else {
        panic!()
    };
    assert_eq!(c.hex(), "#80808080");
    for bad in [
        "rad('90')",
        "rad(null)",
        "rad(1/0)",
        "rad(sqrt(-1))",
        "rad([])",
        "rad()",
        "rad(1,2)",
        "atan2_deg(0,0)",
        "clamp(5,4,1)",
        "width('x',-2)",
        "width('a\nb',3)",
        "mix('missing','cool',0.5)",
        "env('HOME')",
    ] {
        let d = invalid(&format!("{bad} as @x;"));
        assert_eq!((d.line, d.col), (1, 1), "{d:?}");
    }
}

#[test]
fn rad_converts_once_and_leaves_trigonometry_to_helixexpr() {
    let trig = expr::parse("[sin(@a),cos(@a),tan(@a)]")
        .unwrap()
        .bind(&["a"])
        .unwrap();
    for angle in [0., 30., -45.25, 90., 179.999999, 360., 720., 1e50_f64] {
        let radians = angle.to_radians();
        let vars = Vars::from([("deg".into(), Var::Num(angle))]);
        let figure = helixlang::compile_with(
            "@deg | rad() as @a;
             [sin(@a), cos(@a), tan(@a)] as @values;
             sin_deg(@deg) as @builtin;",
            &vars,
        )
        .unwrap();
        assert_eq!(figure.number("a"), Some(radians));
        let expected = trig.eval(&[Value::Float(radians)]).unwrap().unwrap();
        assert_eq!(figure.bindings["values"], expected, "{angle}");
        assert_eq!(figure.number("builtin"), Some(radians.sin()));
    }
}

#[test]
fn point_arrays_are_one_path_and_iteration_preserves_rows() {
    let result = drawing(
        r##"
        [[1,2],[3,4],[5,6]] as @curve;
        draw line(@curve) | stroke('warm');
        draw line([1,2],advance([2,2]),[5,6]);
        each zip_strict(@curve, [2,3,4]) as [@p, @r] {
            draw circle(@p,@r);
        }
    "##,
    );
    let Stmt::Line { pts, .. } = &result[0] else {
        panic!()
    };
    assert_eq!(pts.len(), 3);
    assert_eq!(
        circles(&result[2..]),
        [(1., 2., 2.), (3., 4., 3.), (5., 6., 4.)]
    );
    assert!(invalid("zip_strict([1],[2,3]) as @a;").msg.contains("1, 2"));
    assert!(invalid("draw line([[1,2],[1]]);").msg.contains("2"));
    assert!(
        invalid("each [1,2] as @n { draw circle([@n,0],1); } draw circle([@n,0],2);")
            .msg
            .contains("@n")
    );
}

#[test]
fn each_headers_can_contain_other_bindings_pipes_and_comments() {
    let result = drawing(
        r#"
        [4,5] as @xs;
        each (@xs as @copy) as @n { draw circle([@n,0],1); }
        each { @xs as @a; @a | map(n => @n+2) } // as @bad {
             as @v { draw circle([@v,0],1); }
        each [1,2] as @x {
            each range(@x) as @y { draw circle([@x,@y],2); }
        }
    "#,
    );
    assert_eq!(
        circles(&result),
        [
            (4., 0., 1.),
            (5., 0., 1.),
            (6., 0., 1.),
            (7., 0., 1.),
            (1., 0., 2.),
            (2., 0., 2.),
            (2., 1., 2.)
        ]
    );
    invalid("each [1] as @x { draw circle([@x,0],2);");
    invalid("each range(4097) as @x {}");
}

#[test]
fn a_typed_table_has_explicit_row_selection_and_exact_keys() {
    let fields =
        helixlang::record([("key", Var::Text("one".into())), ("value", Var::Num(20.))]);
    let vars = Vars::from([("table".to_string(), Var::Records(vec![fields]))]);
    let source = "row_by_key(@table,'one') as @row; draw circle([@row:value,0],3);";
    assert_eq!(
        circles(&parse_with(source, &vars, Font::builtin()).unwrap()),
        [(20., 0., 3.)]
    );
    let bad = parse_with("row_by_key(@table,'two') as @x;", &vars, Font::builtin())
        .unwrap_err();
    assert!(bad[0].msg.contains("two") && bad[0].msg.contains("one"));
}

#[test]
fn an_embedded_error_points_into_the_same_token_as_the_standalone_parser() {
    for src in [
        "max(2, @missing)",
        "int('x')",
        "unknown(1)",
        "item([1], 4)",
        "1++2",
        "1--2",
        "1.",
    ] {
        let e = expr::parse(src)
            .and_then(|e| e.bind(&[]))
            .and_then(|p| p.eval(&[]))
            .unwrap_err();
        let d = invalid(&format!("draw circle([{src}, 0],2);"));
        assert_eq!(
            d.col as usize,
            14 + src[..e.span.start].chars().count(),
            "{src}: {d:?}"
        );
    }
}

#[test]
fn a_computed_anchor_is_a_name_within_coordinate_operations() {
    let source = r#"
        draw point([9,4],'t_Homo');
        draw point([12,7],'col');
        "Homo" as @genus;
        draw point(xy('col',fmt("t_%(@genus)")),'label');
    "#;
    let figure = helixlang::compile(source).unwrap();
    assert!(
        matches!(figure.names["label"],helixlang::Place::Point(p) if p.x==12. && p.y==4.)
    );
}

#[test]
fn parsed_statements_retain_original_lines_across_loop_expansion() {
    let source = "3 as @n;\n\neach range(@n) as @x {\n  draw circle([@x,0],2);\n}\ndraw text([0,2],'end');";
    assert_eq!(
        drawing(source).iter().map(Stmt::line).collect::<Vec<_>>(),
        [4, 4, 4, 6]
    );
}

#[test]
fn literals_and_bound_text_follow_the_same_escape_rules() {
    for literal in [r#""a\nb\tc\rd\\e\'""#, r#"'a\nb\"'"#, r"q(\n\(\)\\)"] {
        let program = expr::parse(literal).unwrap().bind(&[]).unwrap();
        let Some(Value::Text(expected)) = program.eval(&[]).unwrap() else {
            panic!()
        };
        let stmts = drawing(&format!(
            "{literal} as @s; draw text([0,0],{literal}); draw text([0,0],@s);"
        ));
        for stmt in stmts {
            let Stmt::Text { text, .. } = stmt else {
                panic!()
            };
            assert_eq!(&text[..], &expected[..], "{literal}");
        }
    }
}

#[test]
fn text_layout_breaks_on_decoded_newlines_and_keeps_literal_backslashes() {
    let figure = helixlang::compile(
        r#"
        draw text([0,0],"first\nsecond");
        draw text([0,0],q(first\nsecond));
        draw text([0,0],"first\\nsecond");
        draw text([0,0],"a\\\\b");
        draw math([0,0],q(\tan\theta));
        draw math([0,0],"\\tan\\theta");
    "#,
    )
    .unwrap();
    let text: Vec<_> = figure
        .items
        .iter()
        .filter_map(|it| match it {
            helixlang::Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        text,
        [
            "first",
            "second",
            r"first\nsecond",
            r"first\nsecond",
            r"a\\b"
        ]
    );
    assert_eq!(figure.items.len(), 7);
    for it in &figure.items[5..] {
        assert!(
            matches!(it, helixlang::Item::Math {latex, ..} if latex == r"\tan\theta")
        );
    }
}

#[test]
fn loop_targets_are_separate_from_the_array_expressions_final_binding() {
    let stmts = drawing(
        r#"
        [50] as @copy;
        each [1,2] as @copy as @n { draw circle([@n,0],1); }
        each [1,2] as @xs | map(n => @n + count(@xs))
             as @n { draw circle([@n,0],2); }
        draw circle([item(@copy,0),0],3);
    "#,
    );
    assert_eq!(
        circles(&stmts),
        [
            (1., 0., 1.),
            (2., 0., 1.),
            (3., 0., 2.),
            (4., 0., 2.),
            (50., 0., 3.)
        ]
    );
    let diag = invalid("each [1] as @x as x { draw circle([0,0],1); }");
    assert_eq!((diag.line, diag.col), (1, 19), "{diag}");
    invalid("each [] as [@x,@x] {}");
    invalid("each [] as @x { let r = 4; }");
    invalid("each [] as @x { draw circle([0,0],$) | r(); }");
    invalid("each [] as @x { broken [0,0]; }");
    assert!(drawing("each [] as @x { draw circle([@x,0],item([],0)); }").is_empty());
}

#[test]
fn empty_loops_still_check_delimiters_and_statement_starts() {
    for (body, bad) in [
        ("draw circle([@数,0],1));", ")"),
        ("draw group() { draw circle([0,0]],1); }", "]"),
        ("each [1] as @i { draw row([0,0],['字'])); }", ")"),
        ("draw circle([0,0],1); ?;", "?"),
    ] {
        let source = format!("each [] as @数 {{\n  {body}\n}}");
        let d = invalid(&source);
        let col = 3 + body[..body.rfind(bad).unwrap()].chars().count() as u32;
        assert_eq!((d.line, d.col), (2, col), "{d}");
        assert!(d.msg.contains(bad), "{d}");
    }
    let source = r"each [] as @数 {
        draw circle([@数,0],item([],0)); // ) ]
        draw text([0,0],'])');
        each @missing as @i { draw row([0,0],[q(樹\)])]); }
    }
    draw circle([1,2],3);";
    assert_eq!(circles(&drawing(source)), [(1., 2., 3.)]);
}

#[test]
fn only_unquoted_drawing_delimiters_count_towards_nesting() {
    let fragment = "(".repeat(50);
    let text = format!(
        "draw text([0,0],'{fragment}'); draw text([0,0],q({}));",
        r"\(".repeat(50)
    );
    assert_eq!(drawing(&text).len(), 2);
    let nested = format!("{}1{}", "abs(".repeat(22), ")".repeat(22));
    assert!(expr::parse(&nested).is_ok());
    let source = format!("1 as @顶;\n  draw circle([{nested},0],{nested});");
    assert_eq!(circles(&drawing(&source)), [(1., 0., 1.)]);
    let excessive = format!("\n  {}{}", "draw group() {".repeat(17), "}".repeat(17));
    let d = invalid(&excessive);
    assert_eq!((d.line, d.col), (2, 240), "{d}");
}

#[test]
fn a_later_binding_error_does_not_mask_an_earlier_drawing_error() {
    let d = invalid("1 as @x;\ndraw circle([@missing,0],2);\n@later as @y;");
    assert_eq!((d.line, d.col), (2, 14), "{d}");
    assert!(d.msg.contains("@missing"), "{d}");
    let d = invalid("each [1,2] as @n {\n   draw group() { @missing as @x; }\n}");
    assert_eq!((d.line, d.col), (2, 19), "{d}");
    assert!(d.msg.contains("item 1"));
}

#[test]
fn drawing_type_errors_and_syntax_errors_include_the_iteration() {
    let d = invalid("each [1,2] as @i {\n  draw circle([0,0],if(@i==2,1/0,1));\n}");
    assert_eq!((d.line, d.col), (2, 8), "{d}");
    assert!(d.msg.contains("item 2"), "{d}");
    let d = invalid("each [3] as @n {\n  invalid [1,0];\n}");
    assert_eq!((d.line, d.col), (2, 3), "{d}");
    assert!(d.msg.contains("item 1"), "{d}");
}

#[test]
fn excessive_delimiters_are_rejected_at_their_original_position() {
    let source = format!("3 as @宽;\n  draw circle([{},0],2);", "(".repeat(200));
    let d = invalid(&source);
    assert!(d.msg.contains("maximum depth"), "{d}");
    assert_eq!((d.line, d.col), (2, 126), "{d}");
}

#[test]
fn a_radius_reports_the_expression_type_and_original_column() {
    for (expression, kind) in [
        ("[1,2]", "list"),
        ("[1,2,3]", "list"),
        ("[]", "list"),
        ("true", "bool"),
        ("'3'", "string"),
        ("{2;}", "null"),
        ("{[1,2]}", "list"),
        ("1 eq 1", "bool"),
        ("1 ne 2", "bool"),
        ("1 gt 2", "bool"),
        ("1 lt 2", "bool"),
        ("1 ge 2", "bool"),
        ("1 le 2", "bool"),
        ("@pair", "list"),
        ("[[3,4],[1,2]]", "list"),
        ("map([1,2], n => @n)", "list"),
    ] {
        let source = format!("[1,2] as @pair;\n  draw circle([0,0],{expression});");
        let error = invalid(&source);
        assert_eq!((error.line, error.col), (2, 8), "{source}: {error}");
        assert!(
            error.msg.contains("`r`")
                && error.msg.contains("number")
                && error.msg.contains(kind),
            "{source}: {error}"
        );
    }
}

#[test]
fn expression_blocks_and_arrays_keep_the_inner_error() {
    for expression in [
        "{@missing}",
        "{sqrt(@missing)}",
        "[1,@missing]",
        "[1,2] | item(@missing)",
        "bogus(1)",
    ] {
        let source = format!("draw circle([0,0],{expression});");
        let e = expr::parse(expression)
            .and_then(|e| e.bind(&[]))
            .unwrap_err();
        let error = invalid(&source);
        assert_eq!(
            error.col as usize,
            19 + expression[..e.span.start].chars().count(),
            "{source}: {error}"
        );
        assert!(error.msg.contains("UnknownName"), "{source}: {error}");
    }
    let d = invalid("draw circle([0,0],{sqrt(-1)});");
    assert!(d.msg.contains("finite"), "{d}");
}

#[test]
fn expression_keys_use_the_same_drawing_types_as_constant_keys() {
    for (written, constant) in [
        (
            r##"draw circle([0,0],3) | fill("#0000ff") | stroke(('warm'));"##,
            "draw circle([0,0],3) | fill('#0000ff') | stroke('warm');",
        ),
        (
            r#"draw circle([0,0],3) | label(text(q(A)) | color('warm')) | label(math(q(\alpha)));"#,
            r#"draw circle([0,0],3) | label(text("A") | color('warm')) | label(math("\alpha"));"#,
        ),
        (
            r#""A" as @s; draw circle([0,0],3) | label(text(@s) | color('warm'));"#,
            r#"draw circle([0,0],3) | label(text("A") | color('warm'));"#,
        ),
        (
            r#"'-Stealth' as @tip; draw line([0,0],[40,0]) | arrow(@tip);"#,
            r#"draw line([0,0],[40,0]) | arrow("-Stealth");"#,
        ),
        (
            "[2,1,3,2] as @d; draw line([0,0],[40,0]) | dash(@d);",
            "draw line([0,0],[40,0]) | dash([2,1,3,2]);",
        ),
        (
            r#"'north' as @pos; 'hi' as @label; draw circle([0,0],3) | label([@pos,@label]);"#,
            r#"draw circle([0,0],3) | label(['north',"hi"]);"#,
        ),
        (
            "draw project() | view([20,30,0]) | line(options() | p([0,0,0]) | p([1,2,3]));",
            "[20,30,0] as @v; [1,2,3] as @end; draw project() | view(@v) | line(options() | p([0,0,0]) | p(@end));",
        ),
        (
            "[1,2] as @right; draw paths() | anchors([['p',[1,0]],['r',@right]]) { draw line([0,0],[10,10]); } draw circle('p',1);",
            "draw paths() | anchors([['p',[1,0]],['r',[1,2]]]) { draw line([0,0],[10,10]); } draw circle('p',1);",
        ),
        (
            "[1,2,2,0] as @cs; draw line([0,0],[10,0],[10,10],[0,10]) | close() | corner(@cs);",
            "draw line([0,0],[10,0],[10,10],[0,10]) | close() | corner([1,2,2,0]);",
        ),
        (
            "[10,20] as @s; draw rect([0,0]) | size(@s);",
            "draw rect([0,0]) | size([10,20]);",
        ),
        (
            "[10,20] as @p; draw group() | at(@p) { draw circle([0,0],1); }",
            "draw group() | at([10,20]) { draw circle([0,0],1); }",
        ),
        (
            "[1,0,0,1,10,20] as @m; draw paths() | affine(@m) { draw rect([0,0],[2,3]); }",
            "draw paths() | affine([1,0,0,1,10,20]) { draw rect([0,0],[2,3]); }",
        ),
    ] {
        assert_eq!(svg(written), svg(constant), "{written}");
    }
}

#[test]
fn trig_calls_are_points_when_the_expression_supplies_a_point() {
    for (value, x, y) in [
        ("cos(0) | if([10,20],[30,40])", 10., 20.),
        ("sin (0) | if([10,20],[30,40])", 30., 40.),
        ("cos // argument\n (0) | range(3)", 1., 2.),
        ("sin(max(1,2)) + 1 | if([10,20],[30,40])", 10., 20.),
    ] {
        let direct = format!("draw line([0,0],{value});");
        let bound = format!("{value} as @p; draw line([0,0],@p);");
        let expected = svg(&format!("draw line([0,0],[{x},{y}]);"));
        assert_eq!(svg(&direct), expected, "{value}");
        assert_eq!(svg(&bound), expected, "{value}");
        assert_eq!(
            svg(&format!("draw line({value},[0,0]);")),
            svg(&format!("draw line([{x},{y}],[0,0]);")),
        );
    }
    let error = invalid("draw line([0,0],cos(0) | missing());");
    assert_eq!(error.col, 26, "{error}");
    assert!(error.msg.contains("UnknownName"), "{error}");
}

#[test]
fn path_legs_are_calls_even_with_a_gap_before_the_arguments() {
    for leg in ["hv", "vh", "sine", "cosine"] {
        let expected = svg(&format!("draw line([0,0],{leg}([10,20]));"));
        for gap in ["", " ", " // argument\n  "] {
            for point in [
                "{([10,20])}",
                "offset([10,12],[0,8])",
                "[10,12] | offset([0,8])",
            ] {
                let call = format!("{leg}{gap}({point})");
                for src in [
                    format!("draw line([0,0],{call});"),
                    format!("{call} as @p; draw line([0,0],@p);"),
                ] {
                    assert_eq!(svg(&src), expected, "{src}");
                }
            }
            for (call, kind) in [
                (format!("{leg}{gap}()"), "Arity"),
                (format!("{leg}x{gap}([10,20])"), "UnknownName"),
            ] {
                for source in [
                    format!("{call} as @p; draw line([0,0],@p);"),
                    format!("draw line([0,0],{call});"),
                    format!("each [] as @i {{ draw line([@i,0],{call}); }}"),
                ] {
                    let error = invalid(&source);
                    assert!(error.msg.contains(kind), "{source}: {error}");
                    assert_eq!(error.line, 1, "{source}");
                    assert_eq!(
                        error.col as usize,
                        source.find(leg).unwrap() + 1,
                        "{source}"
                    );
                }
            }
        }
    }
}

#[test]
fn row_pieces_keep_expression_errors_inside_text_and_math() {
    for (expression, word, kind) in [
        ("text(map([1], x=>@x))", "text", "Expected text, got list"),
        ("math(mean([1,2]))", "math", "Expected text, got float"),
        ("max(@missing, 1)", "@missing", "UnknownName"),
        ("mean([item([],0)])", "item", "Bounds"),
        ("text(mathx=>@mathx)", "text", "Expected text, got lambda"),
    ] {
        let src = format!("draw row([0,0],['甲',\n  {expression}]);");
        let d = invalid(&src);
        assert!(d.msg.contains(kind), "{src}: {d}");
        assert_eq!(
            (d.line, d.col),
            (2, expression.find(word).unwrap() as u32 + 3)
        );
    }
    for gap in ["", " ", " // argument\n  "] {
        for (name, kind) in [
            ("map", "Arity"),
            ("mathx", "UnknownName"),
            ("width", "Arity"),
        ] {
            for items in ["[1]", "[]"] {
                let src = format!(
                    "each {items} as @项 {{ draw row([0,0],[\n  {name}{gap}('x')]); }}"
                );
                let d = invalid(&src);
                assert!(d.msg.contains(kind), "{src}: {d}");
                assert_eq!((d.line, d.col), (2, 3), "{src}: {d}");
            }
        }
    }
}

#[test]
fn row_formula_takes_a_text_expression() {
    let expected = svg("draw row([0,0],['3',math('x')]);");
    for formula in [
        "'x'",
        "{('x')}",
        "max(1,2) | if('x','y')",
        "// formula\n @f",
    ] {
        let src =
            format!("'x' as @f; draw row([0,0],[max(2,3) | str(),math({formula})]);");
        assert_eq!(svg(&src), expected, "{src}");
    }
}

#[test]
fn trig_steps_accept_literal_computed_and_named_points() {
    for op in ["sine", "cosine"] {
        let source = format!("draw line([0,0],{op}([20,10]));");
        let expected = svg(&source);
        for point in [
            "[20,10]",
            "[max(20,10),10]",
            "{([20,10])}",
            "'end'",
            "{(@name)}",
        ] {
            let src = format!(
                "draw point([20,10],'end'); 'end' as @name; draw line([0,0],{op}({point}));"
            );
            assert_eq!(svg(&src), expected, "{src}");
        }
        assert_eq!(
            svg(&format!("draw line([0,0],{op}(polar(0,20)));")),
            svg(&format!("draw line([0,0],{op}([20,0]));")),
        );
    }
}

#[test]
fn a_point_reference_before_a_coordinate_is_not_a_function_call() {
    let result = drawing(
        "[1,2] as @p; draw line(@p,[3,4]); draw line(@p,advance([1,0])); draw line(@p,relative([1,0]));",
    );
    let Stmt::Line { pts, .. } = &result[0] else {
        panic!()
    };
    assert!(matches!(
        pts.as_slice(),
        [Coord::Abs(1., 2.), Coord::Abs(3., 4.)]
    ));
    let result = drawing("((x,y) => @x+@y) as @f; draw circle([@f (1,2),0],@f (2,3));");
    assert_eq!(circles(&result), [(3., 0., 5.)]);
}

#[test]
fn repeated_slots_observe_local_functions_quoted_inputs_and_per_item_values() {
    let source = r#"
        each [1,3] as @row {
            (i => @row * 10 + @i) as @offset;
            each range(@row) as @i {
                @offset(@i) as @n;
                draw circle([@n + @"base x", @offset(@row)],if(@i==0, 2, 4));
                draw text([@n,0],fmt("x=%(@n)"));
            }
        }
    "#;
    for base in [5., 50.] {
        let inputs = Vars::from([("base x".to_string(), Var::Num(base))]);
        let stmts = parse_with(source, &inputs, Font::builtin()).unwrap();
        assert_eq!(stmts.len(), 8);
        for (pair, (x, y, r)) in stmts.as_chunks::<2>().0.iter().zip([
            (10., 11., 2.),
            (30., 33., 2.),
            (31., 33., 4.),
            (32., 33., 4.),
        ]) {
            assert_eq!(circles(&pair[..1]), [((x + base) as f32, y, r)]);
            assert!(
                matches!(&pair[1], Stmt::Text {text,..} if text == &format!("x={x}"))
            );
        }
    }
}

#[test]
fn repeated_points_keep_the_same_boundaries_for_every_item() {
    for (items, non_callable, non_point) in [
        ("[1,2], ((x,y)=>[@x*2,@y])", 1, 2),
        ("((x,y)=>[@x*2,@y]), [7,8]", 2, 1),
    ] {
        for (body, index) in [
            ("draw line(@p (3,4),[5,6]);", non_callable),
            ("draw line(@p,[3,4],[5,6]);", non_point),
        ] {
            let src = format!("each [{items}] as @p {{ {body} }}");
            let d = invalid(&src);
            assert!(
                d.msg.contains(&format!("`each` item {index}")),
                "{src}: {d}"
            );
        }
    }
    let calls =
        "each [(x,y)=>[@x,@y],(x,y)=>[2*@x,@y]] as @f { draw line(@f (3,4),[5,6]); }";
    assert_eq!(
        svg(calls),
        svg("draw line([3,4],[5,6]); draw line([6,4],[5,6]);")
    );
}

#[test]
fn a_reused_point_call_keeps_both_original_locations() {
    let src = "each [1,2] as @数 {
        draw line([0,0],{ x => [@数,int(@x)] }
            (if(@数 == 1,4,'bad')),[3,4]);
    }";
    let error = invalid(src);
    assert_eq!((error.line, error.col), (2, 36), "{error}");
    for expected in ["int", "line 3, column 13", "`each` item 2"] {
        assert!(error.msg.contains(expected), "{error}");
    }
}

#[test]
fn a_checked_empty_loop_can_later_draw_and_fail_per_item() {
    let src = "each [[],[],[2],[],[4,0],[]] as @xs {
        each @xs as @x {
            (@x + 2) as @y;
            draw circle([@x,@y],if(@x,1,item([],0)));
        }
    }";
    let error = invalid(src);
    assert_eq!((error.line, error.col), (4, 41), "{error}");
    assert!(
        error.msg.contains("Bounds") && error.msg.contains("`each` item 2"),
        "{error}"
    );
    let ok = src.replace("[4,0]", "[4,6]");
    assert_eq!(
        circles(&drawing(&ok)),
        [(2., 4., 1.), (4., 6., 1.), (6., 8., 1.)]
    );
}

#[test]
fn repeated_slots_do_not_share_errors_or_masks() {
    let error =
        invalid("each [1,0,2] as @n {\n  draw circle([0,0],if(@n,1,item([],0)));\n}");
    assert_eq!((error.line, error.col), (2, 29));
    assert!(error.msg.contains("`each` item 2"), "{error}");
    let error = invalid("each [3,4] as @x { draw circle([@1 + @missing,0],1); }");
    assert!(error.msg.contains("Bounds"), "{error}");
}

#[test]
fn cached_binding_programs_preserve_exports_and_the_original_error_excerpt() {
    let src = "each [1,4] as @i {
        [@i as @x, @i+1] as [@left,@right];
        { @x+2 as @x; @x } as @local;
        draw circle([@left + @x, @right],@local);
    }";
    assert_eq!(circles(&drawing(src)), [(2., 2., 3.), (8., 5., 6.)]);
    let error = invalid("each [1,'x'] as @i {\n    @i + 3 as @value;\n}");
    assert_eq!((error.line, error.col), (2, 8));
    assert!(error.msg.contains("`each` item 2"), "{error}");
    assert!(!error.msg.contains("[@value]"), "{error}");
}

#[test]
fn unicode_space_is_allowed_at_both_edges_of_a_drawing_expression() {
    let src = "\u{3000}2\u{3000}as\u{3000}@宽;\r\n\tdraw circle([\u{3000}@宽\u{3000}+\u{2002}1\u{3000},\u{00a0}2\u{3000}],2)\u{3000};";
    assert_eq!(circles(&drawing(src)), [(3., 2., 2.)]);
    let error = invalid(
        "\u{3000}1 as @宽;\n\u{3000}draw circle([@宽\u{3000}+\u{3000}@缺,0],1);",
    );
    assert_eq!((error.line, error.col), (2, 20), "{error}");
    assert!(error.msg.contains("@缺"));
}

#[test]
fn list_valued_calls_and_fields_end_before_the_following_point() {
    for point in [
        "[1,2]",
        "([1,2])",
        "item([[1,2]],0)",
        "first([[1,2]])",
        "if(true,[1,2],null)",
        "@record:p",
        "@record:'p'",
        "@f (1,2)",
        "((x,y)=>[@x,@y]) (1,2)",
        "{ (x,y)=>[@x,@y] } (1,2)",
    ] {
        let src = format!(
            "[['p',[1,2]]] as @record; ((x,y)=>[@x,@y]) as @f;
             draw line({point},[3,4],[5,6]);"
        );
        let stmts = drawing(&src);
        let [Stmt::Line { pts, .. }] = stmts.as_slice() else {
            panic!("expected a line from {point}");
        };
        assert_eq!(
            pts,
            &[Coord::Abs(1., 2.), Coord::Abs(3., 4.), Coord::Abs(5., 6.)],
            "{point}"
        );
    }
    let figure = helixlang::compile(
        "draw point([3,4],'end'); draw rect(item([[1,2]],0), // keep the name\n 'end') | fill('warm');",
    )
    .unwrap();
    assert!(
        matches!(figure.items.last(), Some(helixlang::Item::Rect { min, max, .. }) if min.x == 1. && max.y == 4.)
    );
}

#[test]
fn whitespace_does_not_cancel_a_postfix_call_or_turn_not_into_a_flag() {
    for radius in [
        "{ n => @n + 2 } (1)",
        "if(true, n => @n + 2, null) (1)",
        "([['f',n => @n + 2]]):f (1)",
        "([['f',n => @n + 2]]):'f' (1)",
    ] {
        let src = format!("draw circle([0,0],{radius});");
        assert_eq!(circles(&drawing(&src)), [(0., 0., 3.)], "{src}");
    }
    let d = invalid("draw circle([0,0],not (1));");
    assert!(d.msg.contains("bool"), "{d}");
    let d = invalid("draw circle([0,0],missing (1));");
    assert_eq!(d.col, 19, "{d}");
    assert!(d.msg.contains("missing"), "{d}");
    drawing(
        "draw rect([0,0],[2,2]) | fill('warm'); draw rect(['a','b']) | fit(); draw circle([2,3],1);",
    );
}

#[test]
fn reserved_sign_pairs_in_numeric_slots_report_the_public_syntax_error() {
    for expr in ["1++2", "1--2", "1 ++ 2", "1 -- 2", "++2", "--2"] {
        let err = expr::parse(expr).unwrap_err();
        for (left, right) in [("draw circle([", ",0],1);"), ("draw circle([0,0],", ");")]
        {
            let d = invalid(&format!("{left}{expr}{right}"));
            assert_eq!(
                d.col as usize,
                left.len() + err.span.start + 1,
                "{expr}: {d}"
            );
            assert!(d.msg.contains("Syntax"), "{expr}: {d}");
        }
    }
    drawing("[1,2] as @a; draw line(@a,advance([3,4]),relative([2,1]),advance(@a));");
}

#[test]
fn a_local_function_failure_reports_definition_and_call() {
    let source =
        "1 as @宽;\n(n => @宽 + int(@n)) as @f;\n\n  draw circle([0,0],@f('bad'));";
    let error = invalid(source);
    assert_eq!((error.line, error.col), (2, 12), "{error}");
    assert!(
        error.msg.contains("int") && error.msg.contains("line 4"),
        "{error}"
    );
}

#[test]
fn a_host_function_cannot_borrow_a_position_in_an_unrelated_drawing() {
    let other = helixlang::compile("(x => int('bad')) as @failed;").unwrap();
    let mut functions = vec![other.bindings["failed"].clone()];
    for label in [
        None,
        Some("0"),
        Some("hxs"),
        Some("9876543"),
        Some("other program"),
    ] {
        let mut expression = expr::parse("arg => int('bad')").unwrap();
        if let Some(label) = label {
            expression = expression.with_source_id(label);
        }
        functions.push(expression.bind(&[]).unwrap().eval(&[]).unwrap().unwrap());
    }
    for function in functions {
        let vars = Vars::from([("f".into(), Var::Value(function))]);
        for (source, marker) in [
            ("draw circle([0,0],@f(1));", "@f"),
            ("draw circle([0,0],sum(map([1,2],@f)));", "map"),
        ] {
            let src = format!("1 as @宽;\n\n  {source}");
            let errors = parse_with(&src, &vars, Font::builtin()).unwrap_err();
            let d = &errors[0];
            assert_eq!(
                (d.line, d.col),
                (3, 3 + source.find(marker).unwrap() as u32),
                "{d}"
            );
            assert!(
                d.msg.contains("external function") && d.msg.contains("Type"),
                "{d}"
            );
            if marker == "map" {
                assert!(d.msg.contains("`map` item 1"), "{d}");
            }
        }
    }
}

#[test]
fn a_nested_failure_includes_the_drawing_statement_that_triggered_it() {
    let source =
        "(n => int(@n)) as @f;\n(n => @f(@n)) as @g;\n  draw circle([0,0],@g('bad'));";
    let error = invalid(source);
    assert_eq!((error.line, error.col), (1, 7), "{error}");
    assert!(error.msg.contains("line 3, column 21"), "{error}");

    let other = helixlang::compile("(x => rad(@x)) as @angle;").unwrap();
    let vars = Vars::from([("f".into(), Var::Value(other.bindings["angle"].clone()))]);
    let source = "(n => @f(@n)) as @g;\n  draw circle([0,0],@g('bad'));";
    let error = parse_with(source, &vars, Font::builtin())
        .unwrap_err()
        .remove(0);
    assert_eq!((error.line, error.col), (1, 7), "{error}");
    for expected in ["external function", "rad", "line 2, column 21"] {
        assert!(error.msg.contains(expected), "{error}");
    }
}

#[test]
fn a_required_header_point_can_start_with_a_block() {
    for (source, expanded) in [
        ("draw row({[1,2]},['hello']);", "draw row([1,2],['hello']);"),
        (
            "draw edges({ [1,2] as @p; @p },[[3,4]]);",
            "draw edges([1,2],[[3,4]]);",
        ),
        (
            "draw row( // point\n {[1,2]} | offset([2,3]),[{'ok'}]) | size(8);",
            "draw row([3,5],['ok']) | size(8);",
        ),
        (
            "draw edges(not {false} | if([1,2],[3,4]),[{[5,6]}]) | width(1);",
            "draw edges([1,2],[[5,6]]) | width(1);",
        ),
        (
            "each [1,2] as @i { draw group() { draw row({[@i,2]},['a']); } }",
            "draw row([1,2],['a']); draw row([2,2],['a']);",
        ),
    ] {
        assert_eq!(svg(source), svg(expanded), "{source}");
    }
    drawing("each [] as @i { draw row({[@i,2]},['a']); draw edges({[@i,0]},[[4,5]]); }");
    let e = invalid("draw row({\n  [1,@missing]\n},['a']);");
    assert_eq!((e.line, e.col), (2, 6), "{e}");
    let e = invalid("each [] as @i { draw edges({abs()},[[1,2]]); }");
    assert!(e.msg.contains("Arity"), "{e}");
}

#[test]
fn expression_blocks_in_headers_end_before_the_drawing_body() {
    for (source, expanded) in [
        (
            "draw group() | scale(1 + {2 as @n; @n}) { draw circle([0,0],2); }",
            "draw group() | scale(3) { draw circle([0,0],2); }",
        ),
        (
            "draw group() | rotate(-{30}) { draw circle([8,0],3); }",
            "draw group() | rotate(-30) { draw circle([8,0],3); }",
        ),
        (
            "draw row([0,0],['ok']) | size(2 ** {3});",
            "draw row([0,0],['ok']) | size(8);",
        ),
        (
            "draw edges([0,0],[[5,6]]) | width(6 / {3});",
            "draw edges([0,0],[[5,6]]) | width(2);",
        ),
        (
            "draw paths() | width(1+{2}) { draw circle([0,0],1); }",
            "draw paths() | width(3) { draw circle([0,0],1); }",
        ),
        (
            "draw group() | scale(1+{2}) | rotate(4*{5}) { 7 as @n; draw circle([@n,0],2); }",
            "draw group() | scale(3) | rotate(20) { draw circle([7,0],2); }",
        ),
    ] {
        assert_eq!(svg(source), svg(expanded), "{source}");
    }
    for name in ["and", "eq", "not", "as"] {
        drawing(&format!(
            "draw group() | name('{name}') {{ 2 as @r; draw circle([0,0],@r); }}"
        ));
        drawing(&format!(
            "group([circle([0,0],2)]) as @{name}; draw @{name} | at([0,0]);"
        ));
    }
    let err =
        invalid("draw group() | scale(2 + {\n  @missing\n}) { draw circle([0,0],1); }");
    assert_eq!((err.line, err.col), (2, 3), "{err}");
}

#[test]
fn not_can_take_a_block_operand_in_a_drawing_header() {
    for (source, expanded) in [
        (
            "draw group() | scale(not {false} | if(2,3)) { draw circle([8,0],2); }",
            "draw group() | scale(2) { draw circle([8,0],2); }",
        ),
        (
            "each [0,1] as @i { draw row([0,0],['A']) | size(not {@i} | if(12,14)); }",
            "draw row([0,0],['A']) | size(12); draw row([0,0],['A']) | size(14);",
        ),
        (
            "draw edges([0,0],[[5,6]]) | tips(not {false}) | width(2);",
            "draw edges([0,0],[[5,6]]) | tips(true) | width(2);",
        ),
        (
            "draw edges([0,0],[[5,6]]) | tips(not {false});",
            "draw edges([0,0],[[5,6]]) | tips(true);",
        ),
        (
            "draw edges([0,0],[[5,6]]) | tips(not {false}) | shadow();",
            "draw edges([0,0],[[5,6]]) | tips(true) | shadow();",
        ),
        (
            "draw edges([0,0],[[5,6]]) | tips(not {{false}}) | dashexpand() | dash([2,3]);",
            "draw edges([0,0],[[5,6]]) | tips(true) | dashexpand() | dash([2,3]);",
        ),
        (
            "draw group() | scale(not {{1}} - 1 | if(2,3)) { draw circle([8,0],2); }",
            "draw group() | scale(2) { draw circle([8,0],2); }",
        ),
        (
            "draw group() | scale(not {x => @x}(false) | if(2,3)) { draw circle([8,0],2); }",
            "draw group() | scale(2) { draw circle([8,0],2); }",
        ),
        (
            "draw edges([0,0],[[5,6]]) | tips(not {{false}});",
            "draw edges([0,0],[[5,6]]) | tips(true);",
        ),
        (
            "draw paths() | width(not // test\n{true} or true | if(2,3)) { draw circle([0,0],2); }",
            "draw paths() | width(2) { draw circle([0,0],2); }",
        ),
    ] {
        assert_eq!(svg(source), svg(expanded), "{source}");
    }
    let error = invalid(
        "draw group() | scale(not {\n @missing\n} | int()) { draw circle([0,0],1); }",
    );
    assert_eq!((error.line, error.col), (2, 2), "{error}");
}

#[test]
fn bare_not_before_a_drawing_body_keeps_its_name_across_line_breaks() {
    for source in [
        "draw group() | name('not') {\ndraw circle([0,0],1);\n} draw line('not',[3,4]);",
        "draw group() | name('not') { draw circle([0,0],1); } -1 as @x; draw circle([@x,0],1);",
        "draw group() | name('not') { draw circle([0,0],1); } {1};",
        "draw group() | name('not') { draw circle([0,0],1); } {x => @x}(2);",
        "draw group() | name('not') { draw circle([0,0],1); } options() | stroke('warm') as @x;",
        "draw group() | name('not') { draw circle([0,0],1); } min(1,3);",
        "draw group() | name('not') { draw circle([0,0],1); } shadow => @shadow;",
        "draw group() | name('not') { draw circle([0,0],1); } eq => @eq+1;",
        "draw circle([0,0],5) | name('not'); draw group() | clip('not') { draw circle([0,0],1); } +1;",
        "draw point([1,2],'not') | dot(); draw line('not',[4,5]);",
        "options() | color('warm') as @not; draw row([0,0],['A']) | style(@not);",
        "options() | color('warm') as @not; draw row([0,0],['A']) | style(@not); {2};",
        "options() | color('warm') as @not; draw row([0,0],['A']) | style(@not); -1;",
        "options() | opacity(0.5) as @not; draw group() | style(@not) { draw circle([0,0],1); } {1};",
        "options() | stroke('warm') as @not; draw edges([0,0],[[1,2]]) | style(@not);",
        "group([circle([0,0],1)]) as @not; draw @not | at([1,2]);",
    ] {
        assert_eq!(svg(source), svg(&source.replace("not", "near")), "{source}");
    }
}

#[test]
fn relative_steps_accept_the_same_computed_endpoints_as_absolute_ones() {
    for op in ["relative", "advance"] {
        let expected = svg(&format!("draw line([1,2],{op}([3,4]),relative([1,0]));"));
        for point in [
            "[3,4]",
            "@p",
            "(@p)",
            "{[3,4]}",
            "item([[3,4]],0)",
            "if(true,@p,[7,8])",
        ] {
            for start in ["([1,2])", "[1,2]", "first([[1,2]])"] {
                let src = format!(
                    "[3,4] as @p; draw line({start},{op}({point}),relative([1,0]));"
                );
                assert_eq!(svg(&src), expected, "{src}");
            }
        }
    }
}

#[test]
fn short_circuited_calls_keep_their_arguments_across_whitespace() {
    for expr in [
        "true or 1 (2) | if(2,-1)",
        "true or 'x' // skipped call\n (2) | if(2,-1)",
        "true or [1,2] (2) | if(2,-1)",
        "true or 1 (2,3) | if(2,-1)",
        "false and 1 (2) | if(-1,2)",
    ] {
        let direct = format!("draw circle([{expr},0],{expr});");
        let bound = format!("{expr} as @n; draw circle([@n,0],@n);");
        assert_eq!(circles(&drawing(&bound)), [(2., 0., 2.)], "{expr}");
        assert_eq!(svg(&direct), svg(&bound), "{expr}");
    }
    assert_eq!(
        svg("draw 1 | circle([2,3],_);"),
        svg("draw circle([2,3],1);")
    );
}

#[test]
fn field_selectors_survive_short_circuiting_in_drawing_arguments() {
    for key in ["value", "'a b'", "\"null\"", "value (1,2)"] {
        let expr = format!("true or 1:{key}");
        for (template, expected) in [
            ("draw circle([E | if(5,6),0],1);", "draw circle([5,0],1);"),
            ("draw circle([0,0],E | if(5,6));", "draw circle([0,0],5);"),
            (
                "draw line([0,0],E | if([1,2],[3,4]));",
                "draw line([0,0],[1,2]);",
            ),
            ("draw text([0,0],E | if('x','y'));", "draw text([0,0],'x');"),
        ] {
            let direct = template.replace('E', &expr);
            assert_eq!(svg(&direct), svg(expected), "{direct}");
            assert!(drawing(&format!("each [] as @i {{ {direct} }}")).is_empty());
        }
    }
    for src in [
        "draw circle([@r:@bad,0],1);",
        "draw circle([0,0],@r:@bad);",
        "draw circle([0,0],1:@bad);",
        "draw text([0,0],@r:@bad);",
    ] {
        let error = invalid(src);
        assert!(
            error.msg.contains("Syntax") && error.msg.contains("@bad"),
            "{src}: {error}"
        );
    }
    let error = invalid("draw circle([0,0],1:foo);");
    assert!(error.msg.contains("Type"), "{error}");
}

#[test]
fn angles_radii_and_label_positions_can_use_field_calls() {
    for (body, expected) in [
        (
            "draw circle(polar(@a,abs(-3)),1);",
            "draw circle(polar(90,3),1);",
        ),
        (
            "draw circle(polar(@r:angle,abs(-3)),1);",
            "draw circle(polar(90,3),1);",
        ),
        (
            "draw circle(polar(@r:angle,@r:radius),1);",
            "draw circle(polar(90,3),1);",
        ),
        (
            "draw circle([0,0],2) | label([@a,'x']);",
            "draw circle([0,0],2) | label([90,'x']);",
        ),
        (
            "draw circle([0,0],2) | label([@a,q(x)]);",
            "draw circle([0,0],2) | label([90,'x']);",
        ),
        (
            "draw circle([0,0],2) | pin([@r:angle,concat('x','y')]);",
            "draw circle([0,0],2) | pin([90,'xy']);",
        ),
        (
            "draw line([0,0],[10,0],turn(polar(@a,abs(-2))));",
            "draw line([0,0],[10,0],turn(polar(90,2)));",
        ),
        (
            "draw line([0,0],[10,0],turn(polar(@r:abs(1)+1,4)));",
            "draw line([0,0],[10,0],turn(polar(12,4)));",
        ),
        (
            "draw line([0,0],[10,0],turn([@r:pos(1) | item(0),2]));",
            "draw line([0,0],[10,0],turn([1,2]));",
        ),
        (
            "draw line([0,0],[10,0],turn(polar(@r:abs(1),abs(-2))));",
            "draw line([0,0],[10,0],turn(polar(11,2)));",
        ),
        (
            "draw line([0,0],[10,0],turn(polar(@a,abs(-2)+@r:radius)));",
            "draw line([0,0],[10,0],turn(polar(90,5)));",
        ),
        (
            "draw line([0,0],[10,0],turn(polar(90,abs(-2)+@r:f(1))));",
            "draw line([0,0],[10,0],turn(polar(90,4)));",
        ),
        (
            "draw line([0,0],[10,0],turn(polar(@a,abs(-2)+@r:f(1))));",
            "draw line([0,0],[10,0],turn(polar(90,4)));",
        ),
        (
            "draw line([0,0],[10,0],turn(polar(@r:f(1)+2,abs(-4))));",
            "draw line([0,0],[10,0],turn(polar(4,4)));",
        ),
        (
            "draw line([0,0],lerp([0,0],[1,3],0.5,@a));",
            "draw line([0,0],lerp([0,0],[1,3],0.5,90));",
        ),
        (
            "draw line('a',lerp('a','b',0.5,@a));",
            "draw line('a',lerp('a','b',0.5,90));",
        ),
        (
            "draw line('a',xy(@r:name(1),'a'));",
            "draw line('a',xy('b','a'));",
        ),
        (
            "draw line('a',lerp('a',@r:name(1),0.5));",
            "draw line('a',lerp('a','b',0.5));",
        ),
        ("draw circle([@r:abs(2),0],1);", "draw circle([12,0],1);"),
        ("draw circle(@r:pos(3),1);", "draw circle([3,4],1);"),
    ] {
        let defs = "90 as @a;
            [['angle',90],['radius',3],['abs',n=>@n+10],
             ['pos',n=>[@n,4]],['f',n=>@n+1],['name',n=>'b']] as @r;
            draw point([0,0],'a'); draw point([10,0],'b');";
        assert_eq!(
            svg(&format!("{defs} {body}")),
            svg(&format!("{defs} {expected}")),
            "{body}"
        );
        assert!(drawing(&format!("each [] as @i {{ {defs} {body} }}")).is_empty());
    }
}

#[test]
fn grouped_expressions_and_postfix_calls_take_precedence_over_point_names() {
    for value in [
        "('x') | len() | if([1,2],[3,4])",
        "('x') as @name | len() | if([1,2],[3,4])",
        "([[1,2]] | first() as [@x,@y]) | if(true,_,null)",
        "(true or 1 (2)) | if([1,2],-1)",
        "true or 1 (2) | if([1,2],-1)",
        "(x => [@x,2]) (1)",
        "if(true,x => [@x,2],null) (1) | if(true,_,null)",
    ] {
        for stmt in [
            "draw circle(P,1);",
            "draw line([0,0],{P});",
            "draw line(P,polar(30,40));",
        ] {
            let direct = stmt.replace('P', value);
            let bound = format!("({value}) as @p; {}", stmt.replace('P', "@p"));
            assert_eq!(svg(&direct), svg(&bound), "{value}");
            assert!(drawing(&format!("each [] as @i {{ {direct} }}")).is_empty());
        }
    }
    for value in ["('a')", "(@n)", "{'a'}", "@n"] {
        let src = format!(
            "draw point([1,2],'a'); 'a' as @n; draw line([0,0],{{{value}}},relative([3,4]));"
        );
        assert_eq!(svg(&src), svg("draw line([0,0],[1,2],[4,6]);"), "{src}");
    }
}

#[test]
fn a_point_name_cannot_hide_a_longer_expression_error() {
    for (value, word, kind) in [
        ("('x') | missing()", "missing", "UnknownName"),
        ("(true or 1) | abs(1,2)", "abs", "Arity"),
        ("('x') | if(@missing,[3,4])", "@missing", "UnknownName"),
        ("('x') | if(item([],0),[3,4])", "item", "Bounds"),
        ("(x => [@x,2]) (2,3)", "(2,3)", "Arity"),
        ("(@f) (2,3)", "(2,3)", "Arity"),
    ] {
        let src = format!("(x => [@x,2]) as @f; draw line([0,0],{{{value}}});");
        let d = invalid(&src);
        assert_eq!(d.col, src.rfind(word).unwrap() as u32 + 1, "{src}: {d}");
        assert!(d.msg.contains(kind), "{src}: {d}");
    }
}

#[test]
fn skipped_arguments_still_check_expression_syntax_and_calls() {
    for (body, word, kind) in [
        ("draw circle([1+,0],1);", ",0]", "Syntax"),
        ("draw circle([0,0],abs());", "abs", "Arity"),
        ("draw circle(polar(90,abs()),1);", "abs", "Arity"),
        (
            "[1,2] as @p; draw line(@p,polar(90,abs()));",
            "abs",
            "Arity",
        ),
        (
            "draw circle(polar(-30,missing(1)),1);",
            "missing",
            "UnknownName",
        ),
        ("draw circle([0,0],1) | label([90,abs()]);", "abs", "Arity"),
        (
            "draw line([0,0],[1,1],turn(polar(90,abs())));",
            "abs",
            "Arity",
        ),
        (
            "90 as @a; draw line([0,0],[1,1],turn(polar(@a,abs())));",
            "abs",
            "Arity",
        ),
        ("draw circle([0,0],{1+});", "}", "Syntax"),
        (
            "draw circle([0,0],if(true,1,missing()));",
            "missing",
            "UnknownName",
        ),
        ("draw circle([0,0],if(true,1,@f()));", "@f", "Arity"),
        ("draw text([0,0],concat('文', 1+));", "))", "Syntax"),
        ("draw line([0,0],[1,abs()]);", "abs", "Arity"),
        (
            "draw group() | scale(abs()) { draw circle([0,0],1); }",
            "abs",
            "Arity",
        ),
        (
            "draw group() { each [1] as @n { draw circle([@n,0],abs()); } }",
            "abs",
            "Arity",
        ),
        ("draw row([0,0],[fmt('a',abs())]);", "abs", "Arity"),
        ("draw edges([0,0],[[abs(),1]]);", "abs", "Arity"),
        ("draw circle([0,0],+);", ")", "Syntax"),
        ("draw line(@f (1,2),[3,4]);", "@f", "Arity"),
        ("draw line(@'f' (1,2),[3,4]);", "@'f'", "Arity"),
        (
            "draw line([0,0],'x' | missing());",
            "missing",
            "UnknownName",
        ),
        ("draw line([0,0],{(@f) (1,2)});", "(", "Arity"),
        ("draw circle([0,0],not);", ")", "Syntax"),
    ] {
        for items in ["[]", "[1]"] {
            let src = format!("(x => @x) as @f; each {items} as @项 {{\n  {body}\n}}");
            let d = invalid(&src);
            let col = body[..body.rfind(word).unwrap()].chars().count() as u32 + 3;
            assert_eq!((d.line, d.col), (2, col), "{src}: {d}");
            assert!(d.msg.contains(kind), "{src}: {d}");
        }
    }
}

#[test]
fn skipped_arguments_do_not_read_inputs_or_execute_their_expressions() {
    let body = "each [] as @i {
        draw circle([@i,@missing],item([],0));
        draw text([0,0],q(,; // not a comment));
        draw group() | scale(item([],0)) { draw circle([0,0],width(10,'x')); }
        each @missing as @x { draw row([0,0],[fmt('%s',@x)]); }
        draw line([0,0],cosine([20,10]),advance([2,3]));
        draw line(@p,[3,4],relative([5,6]));
    }";
    assert!(drawing(body).is_empty());
    let err = invalid("each [1] as @i { draw circle([@i,0],item([],0)); }");
    assert!(
        err.msg.contains("Bounds") && err.msg.contains("item 1"),
        "{err}"
    );
    let src = "each [[],[3],[4],[]] as @xs {
        each @xs as @n {
            @n + 1 as @y;
            draw circle([@n,@y],1);
        }
    }";
    assert_eq!(circles(&drawing(src)), [(3., 4., 1.), (4., 5., 1.)]);
}

#[test]
fn skipped_drawings_keep_path_and_style_punctuation() {
    for body in [
        "draw circle(polar(0,2),3) | fill(alpha('warm',0.25)) | stroke(alpha('text',0.6));",
        "draw line([0,0],advance(offset([10,0],polar(90,10)))) | dash('densely-dashed');",
        "draw point([1,2],'not'); draw line('not',[3,4]);",
        "options() | color('warm') as @not; draw row([0,0],['A']) | style(@not);",
        "draw line([0,0],[1,1]) | width('very-thick') | decorate(options() | zigzag() | step(1));",
        "draw circle([0,0],abs (-2)) | fill('#aabbcc');",
        "[1,2] as @p; draw line(@p,polar(90,5),relative(polar(90,3)));",
        "[1,2] as @p; draw line(@p,relative(polar(90,3)),advance(@p));",
        "[1,2] as @p; draw line(@p,relative([2,1]),advance(@p));",
    ] {
        assert!(!drawing(body).is_empty());
        assert!(drawing(&format!("each [] as @项 {{ {body} }}")).is_empty());
    }
}
