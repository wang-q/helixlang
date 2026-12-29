//! Whole-program results, drawing boundaries and the original expression budget.

use helixlang_engine::{
    Font, Item, Var, Vars, compile, compile_with_source_map, execute, execute_with,
    execute_with_row,
    expr::{self, Value::*},
    parse::parse_subset,
};

fn public_work() -> helixlang_engine::Options<'static> {
    helixlang_engine::Options {
        limit: 1_000_000,
        ..Default::default()
    }
}

#[test]
fn semicolons_discard_the_value_but_keep_visible_bindings() {
    for (src, result) in [
        ("10 as @x; @x + 1", Some(Int(11))),
        ("10 as @x; @x + 1;", None),
        ("10 as @x // ;", Some(Int(10))),
        ("10 as @x; null", Some(Null)),
        ("10 as @x; { 2; }", Some(Null)),
        ("10 as @x; { 20 as @x; @x }", Some(Int(20))),
    ] {
        let run = execute(src).expect(src);
        assert_eq!(run.result, result, "{src}");
        assert_eq!(run.bindings()["x"], Int(10));
        assert_eq!(run.bindings().len(), 1);
        assert!(!run.has_drawing());
        assert!(parse_subset(src).expect(src).is_empty());
    }
    let run = execute("  // ;\r\n\u{3000}[1,2] as [@a,@b] // ;").unwrap();
    assert_eq!(run.result, Some(List([Int(1), Int(2)].into())));
    assert_eq!(
        (run.bindings()["a"].clone(), run.bindings()["b"].clone()),
        (Int(1), Int(2))
    );
    for src in [";", ";; 1 as @x;; (@x + 1)", "1;;2", "1; // gap\n ;"] {
        let expected = expr::parse(src).unwrap_err();
        let d = &execute(src).unwrap_err()[0];
        let before = &src[..expected.span.start];
        let line = before.matches('\n').count() as u32 + 1;
        let col = before.rsplit('\n').next().unwrap().chars().count() as u32 + 1;
        assert_eq!((d.line, d.col), (line, col), "{src}: {d}");
        assert!(d.msg.contains("Syntax"), "{src}: {d}");
    }
}

#[test]
fn program_results_keep_the_target_float_and_only_format_on_request() {
    for source in ["exp(1.0)", "exp(int(true))"] {
        let Some(Float(expected)) = expr::parse(source)
            .unwrap()
            .bind(&[])
            .unwrap()
            .eval(&[])
            .unwrap()
        else {
            panic!("expected a float for {source}")
        };
        for prefix in ["", "draw circle([0,0],1); "] {
            let run = execute(&format!("{prefix}{source}")).unwrap();
            let Some(Float(actual)) = run.result else {
                panic!("expected a float")
            };
            assert_eq!(actual.to_bits(), expected.to_bits());
            let formatted =
                execute(&format!(r#"{prefix}fmt("%(:.6)",{source})"#)).unwrap();
            assert_eq!(formatted.result, Some(Text("2.718282".into())));
        }
    }
}

#[test]
fn a_display_limit_leaves_the_typed_result_available() {
    let run = execute("range(0,200000)").unwrap();
    assert_eq!(run.result_text(), Err(expr::Kind::Limit));
    assert!(matches!(run.result, Some(List(items)) if items.len() == 200_000));
}

#[test]
fn the_engine_binds_before_evaluating_and_charges_one_program() {
    for src in [
        "item([],0); @missing;",
        "item([],0); abs()",
        "count(range(0,520000)); count(range(0,520000));",
        "count(range(0,520000)); count(range(0,520000))",
        "1 as @宽; @宽 + 'bad'",
        "1 +  // trailing comment\n  ",
    ] {
        let expected = expr::parse(src)
            .and_then(|tree| tree.bind(&[]))
            .and_then(|plan| plan.eval(&[]))
            .expect_err(src);
        let d = &public_work()
            .execute(src, &Vars::new(), Font::builtin())
            .expect_err(src)[0];
        let prefix = &src[..expected.span.start];
        let line = prefix.matches('\n').count() as u32 + 1;
        let col = prefix.rsplit('\n').next().unwrap().chars().count() as u32 + 1;
        assert_eq!((d.line, d.col), (line, col), "{src}: {d}");
        assert!(
            d.msg.contains(&format!("({:?})", expected.kind)),
            "{src}: {d}"
        );
    }
}

#[test]
fn a_program_can_return_a_closure_and_shadow_an_input() {
    let vars = Vars::from([("n".into(), Var::from(Int(9007199254740993)))]);
    let run = execute_with("@n+1 as @n; circle => @circle + @n", &vars).unwrap();
    assert_eq!(run.bindings()["n"], Int(9007199254740994));
    let Some(Lambda(f)) = run.result else {
        panic!()
    };
    assert_eq!(f.call(vec![Int(3)]), Ok(Int(9007199254740997)));
    for arg in [
        "draw", "each", "layer", "page", "bbox", "let", "trim", "group", "row", "paths",
        "pic", "edges",
    ] {
        let src = format!("{arg} => @{arg}");
        let Some(Lambda(f)) = execute(&src).expect(&src).result else {
            panic!()
        };
        assert_eq!(f.call(vec![Int(8)]), Ok(Int(8)));
    }
}

#[test]
fn grouping_parentheses_in_a_program_follow_the_expression_parser() {
    // HelixExpr can discard redundant pairs without adding evaluation depth.
    let wrap = |text: &str| format!("{}{text}{}", "(".repeat(512), ")".repeat(512));
    let src = format!("{} as @x; {}", wrap("4"), wrap("@x * 3"));
    let expected = expr::parse(&src)
        .unwrap()
        .bind(&[])
        .unwrap()
        .eval(&[])
        .unwrap();
    let run = execute(&src).unwrap();
    assert_eq!(run.result, expected);
    assert_eq!(run.bindings()["x"], Int(4));
    assert!(!run.has_drawing());
    assert!(parse_subset(&src).unwrap().is_empty());
    let err = execute(&wrap("@missing")).unwrap_err();
    assert_eq!(err[0].col, 513);
    assert!(err[0].msg.contains("UnknownName"));
}

#[test]
fn drawings_keep_their_lexical_inputs_and_return_a_separate_value() {
    let src = "10 as @x; (n => @n + @x) as @offset;
        draw circle([@x,0],2);
        30 as @x;
        draw circle([@x,0],2);
        [@offset(1),@x] as @pair";
    let run = execute(src).unwrap();
    assert!(run.has_drawing());
    assert_eq!(run.result, Some(List([Int(11), Int(30)].into())));
    assert_eq!(run.bindings()["pair"], *run.result.as_ref().unwrap());
    assert_eq!(run.bindings()["x"], Int(30));
    assert_eq!(run.figure.items.len(), 2);
    for (item, x) in run.figure.items.iter().zip([10., 30.]) {
        assert!(matches!(item, Item::Circle { center, .. } if center.x == x));
    }
    let mapped = compile_with_source_map(src, &Vars::new(), Font::builtin()).unwrap();
    assert_eq!(mapped.execution().result, run.result);
    assert_eq!(mapped.origins()[0].line, 2);
    assert_eq!(mapped.origins()[1].line, 4);
    assert_eq!(mapped.figure().bindings["pair"], run.bindings()["pair"]);
    assert!(
        execute("each [] as @i { draw circle([@i,0],1); }")
            .unwrap()
            .has_drawing()
    );
    assert!(execute("draw point([0,0],'p');").unwrap().has_drawing());
    assert_eq!(
        execute("str:trim(' hi ')").unwrap().result,
        Some(Text("hi".into()))
    );
}

#[test]
fn only_the_file_can_end_in_a_result_expression() {
    for src in [
        "draw circle([0,0],2)",
        "draw group() { 10 as @x }",
        "each [1] as @i { @i }",
        "each [] as @i { @i }",
        "draw paths() { 3 }",
        "1 as @x circle [@x,0] r=3;",
        "1 as @x\n2 as @y",
    ] {
        assert!(execute(src).is_err(), "{src}");
    }
    let err = compile("draw circle([0,0],3);\n  item([],0)").unwrap_err();
    assert_eq!((err[0].line, err[0].col), (2, 3));
    assert!(err[0].msg.contains("Bounds"));
    let err = compile("draw circle([0,0],3);\n item([],0); @missing").unwrap_err();
    assert!(err[0].msg.contains("UnknownName"), "{err:?}");
    let run = execute("draw group() { { 10 as @x; @x }; } { 1; 2 }").unwrap();
    assert!(run.bindings().is_empty());
    assert_eq!(run.result, Some(Int(2)));
}

#[test]
fn library_execution_shares_the_regular_program_boundary() {
    let mut library = helixlang_engine::Library::default();
    library
        .register_pic("mark", "draw circle([0,0],1);")
        .unwrap();
    let run = library
        .execute(
            "10 as @x; draw usepic('mark', at=[@x,0]); @x * 2",
            &Vars::new(),
            Font::builtin(),
        )
        .unwrap();
    assert_eq!(run.result, Some(Int(20)));
    assert_eq!(run.figure.items.len(), 1);
}

#[test]
fn registered_pictures_require_statements_like_drawing_blocks() {
    let mut library = helixlang_engine::Library::default();
    for (body, at) in [
        ("1 as @r", (1, 8)),
        ("draw circle([0,0],2);\n  null // result", (2, 7)),
        ("{ 1; 2 }", (1, 9)),
        ("item([],0)", (1, 11)),
    ] {
        let diag = library.register_pic("mark", body).unwrap_err();
        assert_eq!((diag[0].line, diag[0].col), at, "{body}");
        assert!(diag[0].msg.contains("Expected `;`"), "{body}: {diag:?}");
        assert!(execute(&format!("draw group() {{ {body}\n}}")).is_err());
    }
    library
        .register_pic("mark", "4 as @r; draw circle([0,0],@r); null;")
        .unwrap();
    let run = library
        .execute("draw usepic('mark'); null", &Vars::new(), Font::builtin())
        .unwrap();
    assert!(matches!(run.figure.items[0], Item::Circle {r, ..} if r == 4.));
    assert_eq!(run.result, Some(Null));
    assert!(run.bindings().is_empty());
}

#[test]
fn current_rows_use_the_public_binding_order_and_keep_field_types() {
    let headers = ["id", "x", "x", "unit.price", "", "__tag"];
    let row = [
        Text("001\t2\t4\t9007199254740993\t\t6".into()),
        Text("001".into()),
        Int(2),
        Int(4),
        Int(9007199254740993),
        Null,
        Int(6),
    ];
    let vars = Vars::from([
        ("x".into(), Var::from(Int(99))),
        ("base".into(), Var::from(Int(10))),
    ]);
    for src in [
        r#"[@0,@id,@1,@x,@2,@3,@"unit.price",@4,@"",@base]"#,
        r#"@x + @base as @x; [@x,@2,@3]"#,
        r#"30 as @__tag; [@__tag,@"__tag",@6]"#,
        r#"fmt("%(@id) %(@3) %(@base)")"#,
        r#"@2 as @x; (n => @x + @3 + @n) as @f; @f(@base)"#,
    ] {
        let mut inputs = row.to_vec();
        inputs.extend([Int(10), Int(99)]);
        let expected = expr::parse(src)
            .unwrap()
            .bind_row(&headers, &["base", "x"])
            .unwrap()
            .eval(&inputs)
            .unwrap();
        let output = execute_with_row(src, &vars, &headers, &row).expect(src);
        assert_eq!(output.result, expected, "{src}");
        assert!(!output.bindings().contains_key("id"));
        assert!(!output.bindings().contains_key("base"));
    }
    let empty = Vars::new();
    let err = execute_with_row("@0", &empty, &headers, &row[1..]).unwrap_err();
    assert!(err[0].msg.contains("Arity"));
    for src in ["@0", "@1"] {
        assert!(execute(src).unwrap_err()[0].msg.contains("Bounds"));
    }
    assert!(
        execute_with_row("@7", &empty, &headers, &row).unwrap_err()[0]
            .msg
            .contains("Bounds")
    );
    let output = execute_with_row("@0", &empty, &[], &[Text("".into())]).unwrap();
    assert_eq!(output.result, Some(Text("".into())));
}

#[test]
fn current_columns_are_visible_to_drawings_and_do_not_replace_locals() {
    let row = [Text("2\t8".into()), Int(2), Int(8)];
    let vars = Vars::from([("x".into(), Var::from(Int(50)))]);
    let src = "draw circle([@x,0],@2);
        @x + 1 as @x;
        draw circle([@x + @1,0],@y);
        each [@x,@2] as @x { draw circle([@x,0],2); }
        [@x,@1,@y,@0]";
    let output = execute_with_row(src, &vars, &["x", "y"], &row).unwrap();
    assert_eq!(
        output.result,
        Some(List([Int(3), Int(2), Int(8), row[0].clone()].into()))
    );
    assert_eq!(output.bindings().len(), 1);
    assert_eq!(output.figure.items.len(), 4);
    for (item, x) in output.figure.items.iter().zip([2., 5., 3., 8.]) {
        assert!(matches!(item, Item::Circle {center,..} if center.x == x));
    }
}

#[test]
fn quoted_stream_names_still_read_the_input_across_a_drawing() {
    let row = [Text("6".into()), Int(6)];
    let vars = Vars::new();
    let src = r#"30 as @__x; draw circle([@__x,@"__x"],1); [@__x,@"__x",@1]"#;
    let output = execute_with_row(src, &vars, &["__x"], &row).unwrap();
    assert_eq!(output.result, Some(List([Int(30), Int(6), Int(6)].into())));
    assert!(matches!(&output.figure.items[0], Item::Circle {center, ..}
        if center.x == 30. && center.y == 6.));
    let src = r#"30 as @__x; draw circle([0,0],1); [@__x,@"__x"]"#;
    let vars = Vars::from([("__x".into(), Var::from(Int(4)))]);
    let output = execute_with(src, &vars).unwrap();
    assert_eq!(output.result, Some(List([Int(30), Int(4)].into())));
    assert!(execute(src).unwrap_err()[0].msg.contains("UnknownName"));

    let src = r#"9 as @__数; draw circle([0,0],1);
        [@__数, @'__数', @":0", @"__数", @1]"#;
    let values = [Text("2\t8".into()), Int(2), Int(8)];
    let output = execute_with_row(src, &vars, &["__数", ":0"], &values).unwrap();
    assert_eq!(
        output.result,
        Some(List([Int(9), Int(2), Int(8), Int(2), Int(2)].into()))
    );
}

#[test]
fn current_row_diagnostics_keep_original_quoted_names_and_call_sites() {
    let vars = Vars::new();
    let src = r#"30 as @__原文; draw circle([0,0],1);
        [@__原文,@"__原文",@"__x"]"#;
    let err = execute_with_row(src, &vars, &["__x"], &[Null, Int(2)]).unwrap_err();
    assert_eq!((err[0].line, err[0].col), (2, 16));
    assert!(
        err[0].msg.contains(r#"@"__原文"` (UnknownName)"#),
        "{err:?}"
    );
    let src = r#"30 as @__原文; draw circle([0,0],1);
        (x => [@__原文,@"__原文",item([],@x)]) as @f;
        draw circle([0,1],1);
        @f(0)"#;
    let err = execute_with_row(src, &vars, &["__原文"], &[Null, Int(6)]).unwrap_err();
    let col = src
        .lines()
        .nth(1)
        .unwrap()
        .split("item(")
        .next()
        .unwrap()
        .chars()
        .count()
        + 1;
    assert_eq!((err[0].line, err[0].col), (2, col as u32));
    assert!(err[0].msg.contains("(Bounds)"), "{err:?}");
    assert!(err[0].msg.contains("line 4, column 9"), "{err:?}");
}

#[test]
fn repeated_drawing_positions_use_lexical_values_and_the_original_column() {
    let src = r#"each [3,5] as @__数 {
        (@__数 + @"__数") as @sum;
        draw circle([@sum,@__数],@'__数');
    }
    @__数"#;
    let vars = Vars::from([("__数".into(), Var::from(Int(2)))]);
    for output in [
        execute_with(src, &vars).unwrap(),
        execute_with_row(
            src,
            &Vars::new(),
            &["__数", "__数"],
            &[Null, Int(2), Int(8)],
        )
        .unwrap(),
    ] {
        assert_eq!(output.result, Some(Int(2)));
        assert!(output.bindings().is_empty());
        assert_eq!(output.figure.items.len(), 2);
        for (item, y) in output.figure.items.iter().zip([3., 5.]) {
            assert!(
                matches!(item, Item::Circle {center, ..} if center.x == y + 2. && center.y == y)
            );
        }
    }
}

#[test]
fn redundant_parentheses_also_collapse_around_embedded_expressions() {
    let wrap = |text: &str| format!("{}{text}{}", "(".repeat(512), ")".repeat(512));
    let x = wrap("4");
    let y = wrap("@x * 3");
    let src = format!("{x} as @x; draw circle([{x},{y}],{x}); {y}");
    let output = execute(&src).unwrap();
    assert_eq!(output.result, Some(Int(12)));
    assert_eq!(output.bindings()["x"], Int(4));
    assert!(matches!(&output.figure.items[0], Item::Circle {center, ..}
        if center.x == 4. && center.y == 12.));
    let src = format!("draw circle([{},0],1);", wrap("@missing"));
    let err = execute(&src).unwrap_err();
    assert_eq!(err[0].col as usize, src.find("@missing").unwrap() + 1);
    assert!(err[0].msg.contains("UnknownName"));
}

#[test]
fn loop_targets_keep_their_spelling_and_reject_trailing_tokens() {
    for (target, token, kind) in [
        ("[@项, @项]", "@项", "Duplicate"),
        ("@项 extra", "extra", "Syntax"),
        ("[@项, 1]", "1", "Syntax"),
    ] {
        let text = format!("each [] as {target} {{ }}");
        let err = execute(&text).unwrap_err();
        let pos = text.rfind(token).unwrap();
        assert_eq!(err[0].col, text[..pos].chars().count() as u32 + 1, "{text}");
        assert!(err[0].msg.contains(kind), "{text}: {err:?}");
    }
}

#[test]
fn drawings_preserve_the_shared_programs_first_error_and_budget() {
    for (before, after, kind, offending) in [
        ("(n => @n) as @f;", "if(true,1,@f())", "Arity", "@f"),
        (
            "((x,y) => @y) as @f;",
            "if(true,0,map([], @f))",
            "Arity",
            "map",
        ),
        ("item([],0);", "@missing", "UnknownName", "@missing"),
        ("item([],0);", "abs()", "Arity", "abs"),
        (
            "count(range(0,520000));",
            "count(range(0,520000))",
            "Limit",
            "range",
        ),
    ] {
        for drawing in [
            "",
            "draw circle([0,0],1);",
            "draw group() { draw circle([2,3],4); }",
            "each [] as @n {}",
        ] {
            let src = format!("{before}\n{drawing}\n  {after}");
            let err = public_work()
                .execute(&src, &Vars::new(), Font::builtin())
                .expect_err(&src);
            let col = 3 + after[..after.find(offending).unwrap()].chars().count() as u32;
            assert_eq!((err[0].line, err[0].col), (3, col), "{src}: {err:?}");
            assert!(err[0].msg.contains(kind), "{src}: {err:?}");
        }
    }
}

#[test]
fn mixed_programs_keep_dynamic_calls_and_lexical_rebindings() {
    for assignment in [
        "(n => @n) as @__f;",
        "[(n => @n)] as [@__f];",
        "if(true,n => @n,null) as @__f;",
    ] {
        let src = format!("{assignment} draw circle([0,0],1); if(true,1,@__f())");
        assert_eq!(execute(&src).expect(&src).result, Some(Int(1)));
    }
    let src = "1 as @x; (n=>@x+@n) as @f; draw circle([@f(2),0],1);
        @f as @old; 3 as @x; (n=>@x+@n) as @f;
        draw circle([@f(2),0],1); [@old(2),@f(2),@x]";
    let output = execute(src).unwrap();
    assert_eq!(output.result, Some(List([Int(3), Int(5), Int(3)].into())));
    assert_eq!(output.figure.items.len(), 2);
    for (item, x) in output.figure.items.iter().zip([3., 5.]) {
        assert!(matches!(item, Item::Circle {center,..} if center.x == x));
    }
}

#[test]
fn each_iteration_has_a_single_independent_expression_budget() {
    let src = "each [1,2] as @i {
        count(range(0,520000)) as @n;
        draw circle([@i,0],1);
        @n + @i as @k;
    }";
    let run =
        |source: &str| public_work().execute(source, &Vars::new(), Font::builtin());
    assert_eq!(run(src).unwrap().figure.items.len(), 2);
    let err = run(&src.replace("@n + @i", "count(range(0,520000))")).unwrap_err();
    assert_eq!((err[0].line, err[0].col), (4, 15));
    assert!(
        err[0].msg.contains("Limit") && err[0].msg.contains("item 1"),
        "{err:?}"
    );
}

#[test]
fn a_known_name_cannot_be_used_before_its_binding_in_the_same_scope() {
    for src in [
        "@later; draw circle([0,0],1); 3 as @later;",
        "draw circle([@later,0],1); 3 as @later;",
        "draw group() { draw circle([0,0],1); 3 as @later; } @later",
    ] {
        let err = execute(src).unwrap_err();
        assert!(
            err[0].msg.contains("@later") && err[0].msg.contains("UnknownName"),
            "{src}: {err:?}"
        );
    }
}

#[test]
fn static_local_calls_are_checked_in_parameters_and_nested_scopes() {
    for body in [
        "draw circle([if(true,2,@f()),0],1);",
        "draw circle([0,0],if(true,1,@f()));",
        "draw text([0,0],if(true,'x',@f()));",
        "each if(true,[1],@f()) as @n {}",
        "draw group() { @f as @alias; if(true,0,@alias()); }",
        "each [2] as @x { if(true,@x,@f()); }",
        "each [] as @x { if(true,@x,@f()); }",
    ] {
        let src = format!("(n=>@n) as @f;\n{body}");
        let err = execute(&src).expect_err(&src);
        assert_eq!(err[0].line, 2, "{body}: {err:?}");
        assert!(err[0].msg.contains("Arity"), "{body}: {err:?}");
    }
    for body in [
        "draw circle([if(true,2,@__f()),0],1);",
        "draw group() { 3 as @f; if(true,0,@f()); }",
        "each [1] as @f { draw circle([0,0],if(true,@f,@f())); }",
        "each [1] as @x { [@f] as [@g]; if(true,@x,@g()); }",
    ] {
        let src = format!("(n=>@n) as @f; @f as @__f;\n{body}");
        execute(&src).expect(&src);
    }
}

#[test]
fn a_late_static_error_does_not_run_an_earlier_calculation_or_hide_an_earlier_missing_input()
 {
    for (draw, expected) in [
        ("draw circle([@x,0],1);", "@later"),
        ("draw circle([@x,@missing],1);", "@missing"),
        ("draw circle([item([],0),0],1);", "@later"),
        ("draw circle([@missing,0],1);", "@missing"),
        ("draw group() { draw circle([@x,@missing],1); }", "@missing"),
        (
            "draw group(scale=@missing) { draw circle([0,0],1); }",
            "@missing",
        ),
        ("draw group() { @missing as @value; }", "@missing"),
        ("each @missing as @i { draw circle([@i,0],1); }", "@missing"),
        ("each [] as @i { draw circle([@missing,0],1); }", "@later"),
        ("each [1] as @i { draw circle([@i,0],abs()); }", "abs"),
    ] {
        let src = format!("item([],0) as @x;\n{draw}\n@later");
        let d = &execute(&src).unwrap_err()[0];
        assert!(
            d.msg.contains(expected)
                && d.msg.contains(if expected == "abs" {
                    "Arity"
                } else {
                    "UnknownName"
                }),
            "{src}: {d}"
        );
    }
}

#[test]
fn inserted_drawings_do_not_force_unused_closures_or_shift_the_last_unit_of_work() {
    for drawn in ["draw circle([0,0],1);", "draw circle([@n,0],1);"] {
        let vars = Vars::from([("n".into(), Var::from(Int(2)))]);
        let hidden = format!(
            r#"(n => @n) as @f; {drawn} str:len(fmt("%(:999974)中中",0)) as @f;"#
        );
        let run = public_work()
            .execute(&hidden, &vars, Font::builtin())
            .unwrap();
        assert_eq!(run.bindings()["f"], Int(999976));
        let visible =
            format!(r#"(n => @n) as @f; {drawn} str:len(fmt("%(:999974)中中",0));"#);
        let err = public_work()
            .execute(&visible, &vars, Font::builtin())
            .unwrap_err();
        assert_eq!((err[0].line, err[0].col), (1, 2), "{err:?}");
        assert!(err[0].msg.contains("Limit"), "{err:?}");
    }
}
