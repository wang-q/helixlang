//! Drawing syntax is a small set of directives around complete expressions.

use helixlang::{compile, execute, expr::Value, parse::parse_subset, svg::to_svg};

#[test]
fn old_shape_statements_are_rejected_even_inside_empty_loops() {
    for source in [
        "text [0,0] 'A' bg=warm;",
        "math [0,0] 'x';",
        "point [0,0] name=p dot;",
        "circle [0,0] r=5;",
        "rect [0,0] [4,5];",
        "ellipse [4,5] size=[8,10];",
        "line [0,0] hv [8,10];",
        "curve [0,0] [3,4] [5,6] [0,1];",
        "spline [0,0] [1,1];",
        "bend [0,0] [8,10];",
        "parabola [0,0] [8,10];",
        "brace [0,0] [8,10];",
        "arc [0,0] r=5 from=0 to=90;",
        "wedge [0,0] outer=3 from=0 to=90;",
        "grid [0,0] [20,20] step=10;",
        "meet 'a' 'b' name=x;",
        "boolean union 'a' 'b';",
        "svg 'M0 0 L2 2';",
        "paths { circle [0,0] r=2; }",
        "group { draw circle([0,0],2); }",
        "edges [0,0] { [1,1]; }",
        "row [0,0] { 'a'; }",
        "chart [0,0] [10,10] line={x=[0,1] y=[0,1]};",
        "tree [0,0] '(A,B);' depth=20;",
        "project point={p=[1,2,3]};",
        "usepic sample;",
    ] {
        let name = source.split_whitespace().next().unwrap();
        for src in [source.to_owned(), format!("each [] as @i {{ {source} }}")] {
            let d = &parse_subset(&src).expect_err(&src)[0];
            assert!(d.msg.contains(&format!("draw {name}(")), "{src}: {d}");
        }
    }
}

#[test]
fn modifiers_never_follow_an_expression_as_bare_words_or_assignments() {
    for source in [
        "draw circle([0,0]) r=5;",
        "draw point([0,0],'a') dot;",
        "draw text([0,0],'a') #ffffff;",
        "draw text([0,0],'a') | bg=warm;",
        "draw rect([0,0],[1,2]) | fill(warm);",
        "draw group() scale=2 { draw circle([0,0],2); }",
        "style edge = width=2 stroke=accent;",
        "style edge = shadow;",
        "draw circle([0,0],3) | label({warm text='X'});",
        "draw circle([0,0],3) | label(options() | text('X') warm);",
        "draw circle([0,0],3) | label(options() | text('X') | warm());",
        "trim left=2 right=3;",
        "bbox [0,0] [1,1];",
        "clip window;",
        "draw [0,0] | circle(3)",
    ] {
        parse_subset(source).expect_err(source);
        let skipped = format!("each [] as @i {{ {source} }}");
        parse_subset(&skipped).expect_err(&skipped);
    }
}

#[test]
fn expressions_and_directives_share_a_program_without_implicit_drawing() {
    let result = execute(
        r#"
        circle([50,50],10);
        (draw => @draw | trim()) as @tidy;
        options() | color('warm') as @text_edge_v2;
        draw { ' label ' | @tidy() as @s; text([10,20],@s) } | style(@text_edge_v2);
        trim(" result ")
    "#,
    )
    .unwrap();
    assert_eq!(result.result, Some(Value::Text("result".into())));
    let direct = compile("draw text([10,20],'label') | color('warm');").unwrap();
    assert_eq!(to_svg(&result.figure), to_svg(&direct));
}

#[test]
fn a_block_expression_can_supply_the_receiver_of_a_drawing_block() {
    let actual = compile(
        r#"
        draw { [5,7] as @d; group() | at(@d) } {
            draw { circle([2,3],4) | fill("warm") };
        };
    "#,
    )
    .unwrap();
    let expected = compile("draw circle([7,10],4) | fill('warm');").unwrap();
    assert_eq!(to_svg(&actual), to_svg(&expected));
}

#[test]
fn style_and_clip_are_ordinary_modifier_calls_in_mixed_files() {
    let setup = "options() | stroke('warm') | width(3) as @frame;
        draw rect([0,0],[30,30]) | name('window');";
    let calls = "style(circle([20,20],16),@frame) as @disk;
        clip // A comment can separate the name from the arguments.
            (group([@disk]),'window') as @scene;
        draw @scene;";
    let pipeline = "draw group([circle([20,20],16) | style(@frame)]) | clip('window');";
    let expected = compile(&format!("{setup}{pipeline}")).unwrap();
    let actual = compile(&format!("{setup}{calls}")).unwrap();
    assert_eq!(to_svg(&actual), to_svg(&expected));

    let grouped = "draw clip(group([@disk]),if(true, 'window', 'missing'));";
    let source =
        format!("{setup} circle([20,20],16) | style(@frame) as @disk; {grouped}");
    assert_eq!(to_svg(&compile(&source).unwrap()), to_svg(&expected));
}

#[test]
fn clip_is_a_function_even_in_skipped_blocks() {
    for src in ["clip 'w';", "clip @window;", "each [] as @w { clip @w; }"] {
        let d = &parse_subset(src).expect_err(src)[0];
        assert!(d.msg.contains("group() | clip("), "{src}: {d}");
    }
    for src in [
        "clip('w');",
        "clip (if(true, 'w', 'missing'));",
        "each [] as @w { clip(@w); }",
    ] {
        let d = &parse_subset(src).expect_err(src)[0];
        assert!(d.msg.contains("Arity"), "{src}: {d}");
    }
    assert!(!helixlang::STATEMENTS.contains(&"clip"));
    let out = execute("draw circle([0,0],1); (clip => @clip)(2)").unwrap();
    assert_eq!(out.result, Some(Value::Int(2)));
}

#[test]
fn diagnostics_use_the_names_a_drawing_can_actually_call() {
    for (source, expected) in [
        (
            "draw line([0,0],[5,5]) | line_join('round') | miterlimit(2);",
            "line_join('miter')",
        ),
        (
            "draw line([0,0],[5,5]) | lower_text('oops');",
            "`lower_text`",
        ),
        ("draw rect([0,0],[5,5]) | split_node();", "`split_node`"),
        ("draw circle([0,0],5) | minimum(10);", "`minimum`"),
        (
            "draw line([0,0],[5,5]) | decorate('wave');",
            "options() | wave()",
        ),
        ("draw circle([0,0],5) | name(2);", "`name`"),
        (
            "draw chart([0,0],[5,5]) | x_axis(12) | line(options() | x([0,1]) | y([0,1]));",
            "`x_axis`",
        ),
    ] {
        let d = &compile(source).expect_err(source)[0];
        assert!(d.msg.contains(expected), "{source}: {d}");
        assert!(!d.msg.contains("=`"), "{d}");
    }
}

#[test]
fn migration_table_rejects_each_old_form_and_compiles_its_replacement() {
    let setup = r#"
        group([circle([0,0],2)]) as @tick;
        draw point([0,0],"a");
        draw point([60,40],"b");
        draw point([100,20],"c");
        draw line("a","b") | name("s");
        draw circle([0,0],20) | name("u");
        draw circle([26,0],20) | name("v");
    "#;
    let doc = include_str!("../docs/design/29-drawing-values.md");
    let mut count = 0;
    for row in doc
        .lines()
        .skip_while(|line| !line.starts_with("| `"))
        .take_while(|line| line.starts_with("| `"))
    {
        let (old, new) = row
            .strip_prefix("| `")
            .unwrap()
            .strip_suffix("` |")
            .unwrap()
            .split_once("` | `")
            .unwrap();
        parse_subset(old).expect_err(old);
        let statement = new.replace("\\|", "|");
        let source = format!("{setup}\n{statement}");
        compile(&source).unwrap_or_else(|errors| panic!("{statement}: {errors:?}"));
        count += 1;
    }
    assert_eq!(count, 29, "29 drawing and binding migrations");
}

#[test]
fn reuse_guide_replaces_old_declarations_and_lookups_together() {
    let mut program = String::new();
    for line in include_str!("../docs/design/30-reuse.md").lines() {
        let Some(row) = line.strip_prefix("| `") else {
            continue;
        };
        let (old, new) = row
            .strip_suffix("` |")
            .unwrap()
            .split_once("` | `")
            .unwrap();
        let old = old.replace("\\|", "|");
        compile(&old).expect_err(&old);
        program.push_str(&new.replace("\\|", "|"));
        program.push('\n');
    }
    let expected =
        compile("draw line([0,0],[8,0]) | stroke('accent'); draw circle([12,8],3);")
            .unwrap();
    assert_eq!(to_svg(&compile(&program).unwrap()), to_svg(&expected));
}
