//! Whole-program results, drawing boundaries and the original expression budget.

use helixlang::{
    Font, Item, Var, Vars, compile, compile_with_source_map, execute, execute_with,
    expr::{self, Value::*},
    parse::parse_subset,
};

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
    assert_eq!(
        execute(";; 1 as @x;; (@x + 1)").unwrap().result,
        Some(Int(2))
    );
}

#[test]
fn the_engine_binds_before_evaluating_and_charges_one_program() {
    for src in [
        "item([],0); @missing;",
        "item([],0); abs()",
        "count(range(520000)); count(range(520000));",
        "count(range(520000)); count(range(520000))",
        "1 as @宽; @宽 + 'bad'",
        "1 +  // trailing comment\n  ",
    ] {
        let expected = expr::parse(src)
            .and_then(|tree| tree.bind(&[]))
            .and_then(|plan| plan.eval(&[]))
            .expect_err(src);
        let d = &compile(src).expect_err(src)[0];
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
        "each", "let", "trim", "group", "row", "paths", "pic", "edges",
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
        circle (@x,0) r=2;
        30 as @x;
        circle (@x,0) r=2;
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
        execute("each [] as @i { circle (@i,0) r=1; }")
            .unwrap()
            .has_drawing()
    );
    assert!(execute("point (0,0) name=p;").unwrap().has_drawing());
    assert_eq!(
        execute("trim(' hi ')").unwrap().result,
        Some(Text("hi".into()))
    );
}

#[test]
fn only_the_file_can_end_in_a_result_expression() {
    for src in [
        "circle (0,0) r=2",
        "group { 10 as @x }",
        "each [1] as @i { @i }",
        "each [] as @i { @i }",
        "pic p { 3 }",
        "1 as @x circle (@x,0) r=3;",
        "1 as @x\n2 as @y",
    ] {
        assert!(execute(src).is_err(), "{src}");
    }
    let err = compile("circle (0,0) r=3;\n  item([],0)").unwrap_err();
    assert_eq!((err[0].line, err[0].col), (2, 3));
    assert!(err[0].msg.contains("Bounds"));
    let err = compile("circle (0,0) r=3;\n item([],0); @missing").unwrap_err();
    assert!(err[0].msg.contains("UnknownName"), "{err:?}");
    let run = execute("group { { 10 as @x; @x }; } { 1; 2 }").unwrap();
    assert!(run.bindings().is_empty());
    assert_eq!(run.result, Some(Int(2)));
}

#[test]
fn library_execution_shares_the_regular_program_boundary() {
    let mut library = helixlang::Library::default();
    library.register_pic("mark", "circle (0,0) r=1;").unwrap();
    let run = library
        .execute(
            "10 as @x; usepic mark at=(@x,0); @x * 2",
            &Vars::new(),
            Font::builtin(),
        )
        .unwrap();
    assert_eq!(run.result, Some(Int(20)));
    assert_eq!(run.figure.items.len(), 1);
}
