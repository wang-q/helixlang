//! Text as a HelixExpr value, lowered only at an explicit draw statement.

use helixlang::{
    Font, Item, Var, Vars, compile_with_source_map, execute, execute_with, expr::Value,
    record, svg::to_svg,
};

fn svg(source: &str) -> String {
    to_svg(
        &execute(source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"))
            .figure,
    )
}

fn error(source: &str, expected: &str) -> helixlang::Diag {
    let diag = execute(source).expect_err(source).remove(0);
    assert!(diag.msg.contains(expected), "{source}: {diag}");
    diag
}

#[test]
fn constructing_binding_and_returning_a_label_do_not_draw_it() {
    let source = r#"text([4,8],"abc" | str:upper(), bg=true, size=16)"#;
    let run = execute(source).unwrap();
    assert!(!run.has_drawing());
    assert!(run.figure.items.is_empty());
    let value = run.result.unwrap();
    let saved = execute(&format!("{source} as @a;")).unwrap();
    assert!(!saved.has_drawing());
    assert_eq!(saved.result, None);
    assert_eq!(saved.bindings()["a"], value);
    assert_eq!(execute(&format!("{source};")).unwrap().result, None);
    assert_eq!(
        execute(&format!(
            "{source} as @a; [@a:kind,@a:at,@a:text,@a:bg,@a:size]"
        ))
        .unwrap()
        .result,
        execute(r#"["text",[4,8],"ABC","bg",16]"#).unwrap().result
    );
    let vars = Vars::from([("saved".into(), Var::from(value))]);
    let drawn = execute_with("draw @saved;", &vars).unwrap();
    assert!(drawn.has_drawing());
    assert_eq!(drawn.result, None);
    assert_eq!(
        to_svg(&drawn.figure),
        svg("draw text([4,8],'ABC', bg='bg', size=16);")
    );
}

#[test]
fn equivalent_labels_are_equal_as_records() {
    for source in [
        "offset(text([1,2],'A'),[2,3]) == text([3,5],'A')",
        "(text([1,2],'A', size=12, bg=true)) == (text([1,2],'A', bg=true, size=12))",
        "text([1,2],'A') as @a; (@a | with(size=10) | with(size=12)) == with(@a, size=12)",
    ] {
        assert_eq!(
            execute(source).unwrap().result,
            Some(Value::Bool(true)),
            "{source}"
        );
    }
}

#[test]
fn the_spec_examples_match_explicit_labels() {
    let (_, section) = include_str!("../../docs/spec/graphics.md")
        .split_once("## 文字的位置与正文")
        .unwrap();
    let mut examples = section
        .split("\n## ")
        .next()
        .unwrap()
        .split("```hxs\n")
        .skip(1)
        .map(|s| s.split_once("```").unwrap().0);
    let label = examples.next().unwrap();
    let (shapes, _) = label.rsplit_once("draw ").unwrap();
    assert_eq!(
        svg(label),
        svg(&format!(
            "{shapes} draw text([128,56],'解析', anchor='base', bg='bg', inset=4, color='warm');"
        ))
    );
    let reused = execute(examples.next().unwrap()).unwrap();
    assert_eq!(reused.result, Some(Value::Text("accent".into())));
    assert_eq!(
        to_svg(&reused.figure),
        svg(
            "draw text([120,20],'A', anchor='center', bg='bg', inset=4, color='warm');
         draw text([40,20],'A', anchor='center', bg='bg', inset=4, color='accent');"
        )
    );
    assert!(examples.next().is_none());
}

#[test]
fn nested_piped_and_bound_calls_share_the_text_layout() {
    let expected = svg(
        "draw text([20,10],1.235, bg='#ff660088', inset=3, color=alpha('warm',0.4), size=14);",
    );
    for label in [
        "with(with(with(with(text([20,10],1.235), bg='#ff660088'), inset=3), color=alpha('warm',0.4)), size=14)",
        "[20,10] | text(1.235, bg='#ff660088', inset=3, color='warm' | alpha(0.4), size=14)",
        "1.235 | text([20,10],_, size=9) | with(size=14, inset=3, bg=true) | with(bg='#ff660088', color=alpha('warm',0.4))",
    ] {
        for source in [
            format!("draw {label};"),
            format!("{label} as @label; draw @label;"),
            format!("draw {{ {label} as @a; @a }};"),
        ] {
            assert_eq!(svg(&source), expected, "{source}");
        }
    }
    assert_eq!(
        svg("draw text([1,2],9007199254740993, bg=true) | with(bg='none', rotate=30);"),
        svg("draw text([1,2],9007199254740993, rotate=30);")
    );
    assert_eq!(
        svg("draw text([0,0],'[a]{cut=bold}\\nb', bg=[1,0,0,0.5]);"),
        svg("draw '[a]{cut=bold}\\nb' | text([0,0],_, bg=[1,0,0,0.5]);")
    );
}

#[test]
fn constructors_and_grouped_positions_can_share_one_file() {
    let source = r#"
        draw text((offset([0,0],[2,3])),"a" | str:upper(), color='warm') | with(color='accent');
        text // Constructor with two arguments.
            ([10,0], "B") as @b;
        draw (@b);
        draw ([0,0]) | offset([20,0]) | text("C");
        text([30,0],"D");
        text([40,0],"E", bg=true)
    "#;
    let run = execute(source).unwrap();
    assert_eq!(
        run.result,
        execute("with(text([40,0],'E'), bg=true)").unwrap().result
    );
    assert_eq!(
        to_svg(&run.figure),
        svg(
            "draw text([2,3],'A', color='accent'); draw text([10,0],'B'); draw text([20,0],'C');"
        )
    );
    assert_eq!(
        svg("draw text([1,2],'a' | str:upper());"),
        svg("draw text([1,2],'A');")
    );
    error("draw text([1,2],'a' | with(bg=true));", "text");
}

#[test]
fn a_grouped_position_keeps_its_own_diagnostics() {
    for (step, cause) in [("offset()", "Arity"), ("unknown()", "UnknownName")] {
        let source = format!("draw text(([0,0]) | {step},'A');");
        let diag = error(&source, cause);
        assert_eq!((diag.line, diag.col), (1, 21), "{diag}");
    }
    for (args, reason) in [
        ("()", "Arity"),
        ("([0,0])", "Expected text"),
        ("([0,0],'a','b')", "Arity"),
    ] {
        let source = format!("draw point([0,0],'p');\ndraw text{args} | with(bg=true);");
        let diag = error(&source, reason);
        assert_eq!((diag.line, diag.col), (2, 6), "{diag}");
    }
}

#[test]
fn drawing_a_nested_call_preserves_the_expression_limit_location() {
    for value in [
        "{((self,n)=>if(@n==0,0,@self(@self,@n-1))) as @down; @down(@down,100)}",
        r#"str:len(fmt("%(:999974)中中",0))"#,
    ] {
        let expr = format!("text([0,0],{value})");
        let limited = |src: &str| {
            let diag = helixlang::WorkOptions {
                limit: 1_000_000,
                profile: None,
            }
            .execute(src, &Vars::new(), Font::builtin())
            .unwrap_err()
            .remove(0);
            assert!(diag.msg.contains("(Limit)"), "{diag}");
            diag
        };
        let standalone = limited(&expr);
        let drawn = limited(&format!("draw {expr};"));
        assert_eq!(
            (drawn.line, drawn.col),
            (standalone.line, standalone.col + 5)
        );
    }
}

#[test]
fn a_label_resolves_its_position_in_each_drawing_frame() {
    let places =
        "draw rect([-10,-5],[10,5], name='a'); draw line([0,0],[60,0], name='s');";
    for position in [
        "'a'",
        "anchor('a','east')",
        "on_path('s',0.5)",
        "beside('a','above')",
        "anchor('ink','north')",
    ] {
        let actual = format!(
            "text({position},'A') as @a; {places}
             draw group([@a], spacing=8);
             draw group(at=[12,8], scale=2, spacing=12) {{ draw @a | offset([2,3]); }}"
        );
        let expected = format!(
            "{places} draw group([text({position},'A')], spacing=8);
             draw group(at=[12,8], scale=2, spacing=12) {{ draw {position} | offset([2,3]) | text('A'); }}"
        );
        assert_eq!(svg(&actual), svg(&expected), "{actual}");
    }
}

#[test]
fn map_returns_values_and_each_draws_them_with_their_own_source_origins() {
    let source = "map([10,20], x => text([@x,0],@x, bg=true)) as @labels;
        each @labels as @label {
            draw @label | with(color=if(@label:text == 10,'warm','accent'));
        }
        count(@labels)";
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin()).unwrap();
    assert_eq!(mapped.execution().result, Some(Value::Int(2)));
    assert_eq!(
        to_svg(mapped.figure()),
        svg(
            "draw text([10,0],10, bg='bg', color='warm'); draw text([20,0],20, bg='bg', color='accent');"
        )
    );
    assert_eq!(mapped.origins().len(), 4);
    for (i, origin) in mapped.origins().iter().enumerate() {
        assert_eq!((origin.line, origin.each_copy), (3, Some(i / 2 + 1)));
    }
    let skipped = "each [] as @i { draw text(@unknown,@i, bg=1/0); }";
    assert!(execute(skipped).unwrap().figure.items.is_empty());
    error("each [] as @i { draw text(@i,'x', size=); }", "Syntax");
    error("each [] as @i { draw @i | with(bg=1+); }", "Syntax");
}

#[test]
fn the_host_can_supply_a_record_without_interpolating_source() {
    let literal = "A\"; draw 0; //";
    let vars = Vars::from([(
        "label".into(),
        Var::Record(record([
            ("kind", Var::Text("text".into())),
            ("text", Var::Text(literal.into())),
            ("at", Var::Point(1., 2.)),
            ("size", Var::Num(12.)),
        ])),
    )]);
    let run = execute_with("draw @label | with(size=16);", &vars).unwrap();
    assert!(matches!(run.figure.items.as_slice(),
        [Item::Text {text, size: 16., ..}] if text == literal
    ));
}

#[test]
fn labels_match_insets_to_the_effective_background() {
    for label in ["text([10,0],'X')", "math([10,0],'X')"] {
        let explicit = svg(&format!("draw {label} | with(bg='accent', inset=6);"));
        let styles = "options(bg='accent') as @patch;\n\
                      options(style=@patch, inset=4) as @badge;";
        for options in [
            "with(style=@patch, inset=6)",
            "with(inset=6, style=@badge)",
            "with(style=@badge, bg='accent', inset=6)",
        ] {
            let source = format!("{styles}\ndraw {label} | {options};");
            assert_eq!(svg(&source), explicit, "{source}");
        }
        let missing = format!("{styles}\ndraw {label} | with(style=@badge, bg='none');");
        assert_eq!(error(&missing, "requires a background").line, 3);
        let direct = format!("draw {label} | with(\n    inset=6);");
        let d = error(&direct, "requires a background");
        assert_eq!((d.line, d.col), (2, 5));
    }
}

#[test]
fn invalid_arguments_report_the_offending_option() {
    for (option, hint) in [
        ("bg='wram'", "warm"),
        ("color='none'", "color"),
        ("bg=[1,0,0,1.01]", "between 0 and 1"),
        ("size=-1", "negative"),
        ("size=1/0", "finite"),
        ("inset='x'", "number"),
        ("anchor='wrong'", "anchor"),
    ] {
        let source = format!("draw text([0,0],'字',\n    {option});");
        let d = error(&source, hint);
        assert_eq!((d.line, d.col), (2, 5), "{source}: {d}");
    }
    for (expr, at) in [("bg='warm','accent'", "'accent'"), ("size=", ")")] {
        let source = format!("draw text([0,0],'字',\n    {expr});");
        let d = error(&source, "Syntax");
        let col = source.lines().nth(1).unwrap().find(at).unwrap() as u32 + 1;
        assert_eq!((d.line, d.col), (2, col), "{source}: {d}");
    }
    let d = error("draw text([0,0],'字')\n  | offset([0]);", "[x,y]");
    assert_eq!((d.line, d.col), (2, 5));
    for (source, hint) in [
        ("draw text([0,0]);", "Expected text, got list"),
        ("draw text([0,0],null);", "text"),
        ("text([0,0],NaN)", "finite"),
        ("draw text([1],2);", "[x,y]"),
        ("text(advance([2,4]),'A')", "absolute point"),
        ("draw text([1,2],'x', inset=3);", "requires a background"),
        (
            "draw text([1,2],'x', bg='none', inset=3);",
            "requires a background",
        ),
        ("draw text([1,2],'x', bg=true, rotate=25);", "unturned"),
        (
            "draw group(rotate=25) { draw text([1,2],'x', bg=true); }",
            "unturned",
        ),
        ("draw text([1,2],'x') color=warm;", "Syntax"),
        ("draw text([1,2],'x')", "Expected `;`"),
        ("draw 'x';", "text"),
        ("draw [text([1,2],'x')];", "text"),
        ("draw @missing;", "UnknownName"),
    ] {
        error(source, hint);
    }
}

#[test]
fn malformed_records_cannot_bypass_validation() {
    let base = "['kind','text'],['at',[0,0]],['text','Hi']";
    for (key, hint) in [
        ("['bg','wram']", "warm"),
        ("['size',-1]", "negative"),
        ("['bad',4]", "bad"),
        ("['at',[2,2]]", "at"),
        ("['text','A']", "text"),
        ("['color']", "text"),
    ] {
        error(&format!("draw [{base},{key}];"), hint);
    }
    for source in [
        "draw [['kind','text'],['at',[0,0]]];",
        "draw [['kind','unknown'],['at',[0,0]],['text','x']];",
        "draw [['kind','text'],['at',null],['text','x']];",
        "draw [['kind','text'],['at',[0,0]],['text',true]];",
    ] {
        assert!(execute(source).is_err(), "{source}");
    }
}
