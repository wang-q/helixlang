use helixlang::{Font, Vars, compile_files, expr::Value};

fn run(
    main: &str,
    lib: &str,
) -> Result<helixlang::SourceMappedFigure, Vec<helixlang::FileDiag>> {
    compile_files(
        "main.hxs",
        &[
            ("main.hxs".into(), main.into()),
            ("lib.hxs".into(), lib.into()),
        ]
        .into(),
        &Vars::new(),
        Font::builtin(),
    )
}
#[test]
fn imported_quantile_keeps_named_parameters_and_defaults() {
    let result = run(
        "import('./lib.hxs') as @q; draw circle([@q(0.5,sd=2,mean=10),0],1); @q(0.5,sd=2)",
        "dist:normal_quantile",
    )
    .unwrap();
    let out = result.execution();
    assert_eq!(out.result, Some(Value::Float(0.)));
    assert!(
        matches!(&out.figure.items[..], [helixlang::Item::Circle { center, .. }] if center.x == 10.)
    );
}

#[test]
fn imports_are_local_and_fresh() {
    for n in [2, 3] {
        let out =
            run("import('./lib.hxs') as @f; @f(1)", &format!("x => @x+{n}")).unwrap();
        assert_eq!(out.execution().result, Some(Value::Int(n + 1)));
    }
    assert!(
        run(
            "import('./lib.hxs') as @f; @f",
            "import('./main.hxs') as @m; @m"
        )
        .is_err()
    );
    for path in [
        "../lib.hxs",
        "/lib.hxs",
        "C:/lib.hxs",
        "https://site/lib.hxs",
        "lib.txt",
    ] {
        assert!(run(&format!("import('{path}') as @f; @f"), "1").is_err());
    }
}
#[test]
fn location_and_budget() {
    let e = run(
        "import('./lib.hxs') as @f;\ndraw @f(42);",
        "x => circle([0,0],2,\n  fill=@x)",
    )
    .unwrap_err();
    assert_eq!(
        (&*e[0].file, e[0].diag.line, e[0].diag.col),
        ("lib.hxs", 2, 3)
    );
    assert!(e[0].diag.msg.contains("called at main.hxs:2:6"), "{e:?}");
    assert!(
        run("import('./lib.hxs') as @f; @missing", "int('bad')").unwrap_err()[0].file
            == "main.hxs"
    );
}

#[test]
fn shared_dependency_is_read_once_and_calls_use_their_own_inputs() {
    let mut reads = Vec::new();
    let output = helixlang::compile_with_loader(
        "main.hxs",
        "import('./a.hxs') as @a; import('dir/b.hxs') as @b; [@a(1),@b(2)]",
        &Vars::new(),
        Font::builtin(),
        |id| Ok(id.into()),
        |id| {
            reads.push(id.to_string());
            Ok(match id {
                "a.hxs" => "import('./c.hxs') as @c; @c",
                "dir/b.hxs" => "import('../c.hxs') as @f; @f",
                "c.hxs" => r#"str:len(fmt("%(:600000)",0)) as @n; x=>@x+@n"#,
                _ => panic!("{id}"),
            }
            .into())
        },
    )
    .unwrap();
    assert_eq!(reads, ["a.hxs", "c.hxs", "dir/b.hxs"]);
    assert_eq!(
        output.execution().result,
        Some(Value::List(
            vec![Value::Int(600001), Value::Int(600002)].into()
        ))
    );
}

#[test]
fn invalid_imports_are_static() {
    for main in [
        "import(@path) as @f; @f",
        "if(false,import('./lib.hxs'),0)",
        "1; import('./lib.hxs') as @f; @f",
        "import('./lib.hxs') as @f; import('./lib.hxs') as @f; @f",
        "import('./lib.hxs') as @f; each [] as @i { import('./lib.hxs') as @x; }",
    ] {
        assert!(run(main, "1").is_err(), "{main}");
    }
    for lib in ["", "2 as @x;", "each [] as @x { draw @x; } 1", "@rows"] {
        let errors = run("import('./lib.hxs') as @f; 1", lib).unwrap_err();
        assert_eq!(errors[0].file, "lib.hxs");
    }
    let main = "import('./lib.hxs') as @f; @f";
    assert_eq!(
        run(main, "null").unwrap().execution().result,
        Some(Value::Null)
    );
    assert!(
        helixlang::compile(main).unwrap_err()[0]
            .msg
            .contains("file source")
    );
    let mut files = std::collections::BTreeMap::from([
        ("main.hxs".into(), main.into()),
        ("lib.hxs".into(), "1".into()),
    ]);
    let vars = Vars::from([("f".into(), helixlang::Var::Value(Value::Null))]);
    assert!(compile_files("main.hxs", &files, &vars, Font::builtin()).is_err());
    files.insert("./lib.hxs".into(), "2".into());
    assert!(compile_files("main.hxs", &files, &Vars::new(), Font::builtin()).is_err());
}

#[test]
fn callback_follows_calls_not_imports() {
    let files = [
        (
            "main.hxs".into(),
            "import('./wrap.hxs') as @f;\n1 as @长; map(['1','bad'],@f)".into(),
        ),
        ("wrap.hxs".into(), "import('./lib.hxs') as @g; @g".into()),
        ("lib.hxs".into(), "// test\n宽 => int(@宽)".into()),
    ]
    .into();
    let errors =
        compile_files("main.hxs", &files, &Vars::new(), Font::builtin()).unwrap_err();
    let d = &errors[0];
    assert_eq!((&*d.file, d.diag.line, d.diag.col), ("lib.hxs", 2, 6));
    assert!(
        d.diag
            .msg
            .ends_with("called at main.hxs:2:10 in `map` item 2"),
        "{d}"
    );
}

#[test]
fn group_styles_and_symbols_in_separate_libraries() {
    let source = include_str!("../docs/topics/groups.md")
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let (plot, rest) = source.split_once('\n').unwrap();
    let (symbol, rest) = rest.split_once(" as @symbol;").unwrap();
    let (styles, body) = rest.split_once(" as @styles;").unwrap();
    let files = [
        (
            "main.hxs".into(),
            format!("{plot}\nimport('./styles.hxs') as @styles;{body}"),
        ),
        (
            "styles.hxs".into(),
            format!("import('./symbol.hxs') as @symbol;{styles}"),
        ),
        ("symbol.hxs".into(), format!("{plot}\n{symbol}")),
    ]
    .into();
    let vars = Vars::from([(
        "groups".into(),
        helixlang::table::read(include_str!("../docs/topics/groups/groups.tsv"))
            .unwrap()
            .rows,
    )]);
    let actual = compile_files("main.hxs", &files, &vars, Font::builtin()).unwrap();
    let expected = helixlang::compile_with(source, &vars).unwrap();
    assert_eq!(
        helixlang::svg::to_svg(actual.figure()),
        helixlang::svg::to_svg(&expected)
    );
}

#[test]
fn parameterized_symbols_match_inline_drawings_and_legends() {
    let doc = include_str!("../docs/maintenance/hxs-libraries.md");
    let mut examples = doc
        .split("## 双实例与散点图例")
        .nth(1)
        .unwrap()
        .split("```hxs\n")
        .skip(1)
        .map(|part| part.split_once("\n```").unwrap().0);
    let lib = examples.next().unwrap();
    for count in [2, 28] {
        let main = examples.next().unwrap();
        let mut versions = Vec::new();
        for source in [
            lib.to_string(),
            lib.replace("@radius,fill", "@radius+1,fill"),
        ] {
            let actual = run(
                &format!("import('./lib.hxs') as @symbols;\n{main}"),
                &source,
            )
            .unwrap();
            let expected =
                helixlang::compile(&format!("{{\n{source}\n}} as @symbols;\n{main}"))
                    .unwrap();
            assert_eq!(actual.figure().items.len(), count);
            let svg = helixlang::svg::to_svg(actual.figure());
            assert_eq!(svg, helixlang::svg::to_svg(&expected));
            versions.push(svg);
        }
        assert_ne!(versions[0], versions[1]);
    }
}

#[test]
fn shared_work_covers_initialization_segments_and_drawing_arguments() {
    let options = || helixlang::WorkOptions {
        limit: 1_000_000,
        profile: None,
    };
    let run = |main: &str, lib: &str| {
        options().compile_with_loader(
            "main.hxs",
            main,
            &Vars::new(),
            Font::builtin(),
            |id| Ok(id.into()),
            |_| Ok(lib.into()),
        )
    };
    let costly = r#"str:len(fmt("%(:600000)",0))"#;
    let draw = format!("draw circle([0,0],{costly});");
    let loop_body = format!("each [1,2] as @i {{ {draw} }}");
    for body in [
        format!("@a + {costly}"),
        format!("@a as @宽; draw circle([0,0],1); {costly}"),
        draw.clone(),
        format!("each [{costly}] as @i {{ draw circle([0,0],1); }}"),
        format!("each [1] as @i {{ {costly} as @x; draw circle([0,0],1); }}"),
    ] {
        let main = format!("import('./lib.hxs') as @a;\n{body}");
        let errors = run(&main, costly).unwrap_err();
        let error = &errors[0].diag;
        assert!(error.msg.contains("Limit"), "{body}: {error}");
        let col = body[..body.find("fmt").unwrap()].chars().count() as u32 + 1;
        assert_eq!((error.line, error.col), (2, col), "{body}: {error}");
        run(&main, "1").unwrap();
    }
    // Without imports each iteration still has a separate budget.
    options()
        .execute(&loop_body, &Vars::new(), Font::builtin())
        .unwrap();
    let main = format!("import('./lib.hxs') as @a;\n{loop_body}");
    let errors = run(&main, "1").unwrap_err();
    assert!(errors[0].diag.msg.contains("Limit"), "{errors:?}");
}

#[test]
fn imported_graphic_closure_uses_the_drawing_host() {
    let main = "import('./lib.hxs') as @a;\ndraw @a:dot([2,3]);";
    let lib = r#"3 as @r; [["dot", p => circle(@p,@r,fill='warm')]]"#;
    let actual = run(main, lib).unwrap();
    let expected =
        helixlang::compile(&format!("{{ {lib} }} as @a;\ndraw @a:dot([2,3]);")).unwrap();
    assert_eq!(
        helixlang::svg::to_svg(actual.figure()),
        helixlang::svg::to_svg(&expected)
    );
}

#[test]
fn piped_library_functions_keep_defaults_and_named_arguments() {
    let lib = r#"3 as @radius;
        [["dot", (p,r=@radius,ink="warm")=>circle(@p,@r,fill=@ink)]]"#;
    let main = r#"import("./lib.hxs") as @symbols;
        8 as @radius;
        draw [0,0] | @symbols:dot();
        std:abs as @positive;
        each [-10,20] as @x {
            draw [@positive(@x),0] | @symbols:dot(ink="accent",r=@radius);
        }
        str:upper("ok")"#;
    let actual = run(main, lib).unwrap();
    assert_eq!(actual.execution().result, Some(Value::Text("OK".into())));
    let expected = helixlang::compile(
        r#"draw circle([0,0],3,fill="warm");
           draw circle([10,0],8,fill="accent");
           draw circle([20,0],8,fill="accent");"#,
    )
    .unwrap();
    assert_eq!(
        helixlang::svg::to_svg(actual.figure()),
        helixlang::svg::to_svg(&expected)
    );

    let errors = run(&main.replace("r=@radius);", "size=@radius);"), lib).unwrap_err();
    assert_eq!(errors[0].file, "main.hxs");
    assert!(errors[0].diag.msg.contains("UnknownName"), "{errors:?}");
    assert!(errors[0].diag.msg.contains("`size`"), "{errors:?}");
}

#[test]
fn graph_boundaries_include_the_entry() {
    let limits = helixlang::expr::imports::Limits::default();
    for extra in [0, 1] {
        let depth = limits.depth + extra;
        let mut files = std::collections::BTreeMap::new();
        for i in 0..depth {
            files.insert(
                format!("{i}.hxs"),
                format!("import('./{}.hxs') as @next; @next", i + 1),
            );
        }
        files.insert(format!("{depth}.hxs"), "1".into());
        assert_eq!(
            compile_files("0.hxs", &files, &Vars::new(), Font::builtin()).is_ok(),
            extra == 0
        );
        let mut main = String::new();
        files.clear();
        for i in 1..limits.files + extra {
            main.push_str(&format!("import('./{i}.hxs') as @a{i};\n"));
            files.insert(format!("{i}.hxs"), "1".into());
        }
        files.insert("main.hxs".into(), main + "1");
        assert_eq!(
            compile_files("main.hxs", &files, &Vars::new(), Font::builtin()).is_ok(),
            extra == 0
        );
        let main = "import('./lib.hxs') as @f; @f";
        let source =
            "1//".to_owned() + &" ".repeat(limits.bytes - main.len() - 3 + extra);
        assert_eq!(run(main, &source).is_ok(), extra == 0);
        let main = format!(
            "import('./lib.hxs') as @f; each range(0,{}) as @i {{ draw @f; }}",
            4096 + extra
        );
        assert_eq!(run(&main, "circle([0,0],1)").is_ok(), extra == 0);
    }
}

#[test]
fn library_diagnostics_explain_the_offending_token() {
    for (lib, reason) in [
        ("draw circle([0,0],1); 1", "drawing statement `draw`"),
        ("@missing", "missing"),
        ("first([(a=1)=>@a])(错=2)", "Unknown named argument at `错`"),
        ("1 as @x;", "no result"),
        ("int('bad')", "Type"),
    ] {
        let errors = run("import('./lib.hxs') as @lib; 1", lib).unwrap_err();
        let d = &errors[0];
        assert!(d.diag.msg.contains(reason), "{d}");
        assert!(d.diag.msg.contains("imported at main.hxs:1:8"), "{d}");
        assert!(!d.diag.msg.contains("at bytes"), "{d}");
    }
}

#[test]
fn loader_honors_the_limit_without_imports_and_clears_early_failures() {
    let mut profile = helixlang::WorkProfile::default();
    let run = |src: &str, profile: &mut helixlang::WorkProfile| {
        helixlang::WorkOptions {
            limit: 1,
            profile: Some(profile),
        }
        .compile_with_loader(
            "main.hxs",
            src,
            &Vars::new(),
            Font::builtin(),
            |_| unreachable!(),
            |_| unreachable!(),
        )
    };
    let err = run("abs(1)", &mut profile).unwrap_err();
    assert!(err[0].diag.msg.contains("work budget exhausted"));
    assert_eq!((profile.budgets, profile.charged), (1, 1));
    run("import('missing.hxs') as @m; 1", &mut profile).unwrap_err();
    assert_eq!((profile.budgets, profile.charged), (0, 0));
}

#[test]
fn an_imported_shape_renders_like_the_inline_value() {
    let actual = run(
        "import('./lib.hxs') as @mark; draw @mark; @mark",
        "circle([1,2],3,fill='warm')",
    )
    .unwrap();
    let expected = helixlang::compile("draw circle([1,2],3,fill='warm');").unwrap();
    let svg = helixlang::svg::to_svg(&expected);
    assert_eq!(helixlang::svg::to_svg(actual.figure()), svg);

    let value = actual.execution().result.clone().unwrap();
    let vars = Vars::from([("mark".into(), helixlang::Var::Value(value))]);
    let from_host = helixlang::compile_with("draw @mark;", &vars).unwrap();
    assert_eq!(helixlang::svg::to_svg(&from_host), svg);
}
