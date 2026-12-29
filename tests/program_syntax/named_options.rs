//! Named drawing arguments share the host reader and return immutable records.

use helixlang::{compile, execute, expr::Value, svg::to_svg};

fn svg(source: &str) -> String {
    to_svg(&compile(source).unwrap_or_else(|e| panic!("{source}: {e:?}")))
}

#[test]
fn named_expressions_and_pipe_receivers_share_one_scope() {
    let program = r#"
        2 as @w;
        [10,0] | circle(4, width=@w + 1 as @s, fill=if(@s == 3,"warm","accent")) as @a;
        @a | offset([20,0]) | with(width=@s + 2) as @b;
        draw @a;
        draw @b;
        [@s, @a:width, @b:width, @a:fill, @a:at]
    "#;
    let run = execute(program).unwrap();
    assert_eq!(run.result, execute("[3,3,5,'warm',[10,0]]").unwrap().result);
    assert_eq!(
        to_svg(&run.figure),
        svg("
        draw circle([10,0],4, fill='warm', width=3);
        draw circle([30,0],4, fill='warm', width=5);")
    );
    assert_eq!(
        svg("draw 3 | circle([0,0], r=_+1, width=_);"),
        svg("draw circle([0,0],4, width=3);")
    );
    let names = "options(width=width('ab',12), min=min(2,3), max=max(2,3), upper=str:upper('x')) as @x;
        @x:min == 2 and @x:max == 3 and @x:upper == 'X' and @x:width > 0";
    assert_eq!(execute(names).unwrap().result, Some(Value::Bool(true)));
}

#[test]
fn computed_lambda_options_have_the_same_diagnostic_in_each_host_position() {
    let call = "first([(a=1)=>@a])(错 // option\n =2)";
    for program in [call.to_owned(), format!("draw {{{call}}};")] {
        let diag = &execute(&program).unwrap_err()[0];
        assert_eq!(diag.msg, "Unknown named argument at `错` (UnknownName)");
        assert_eq!(
            diag.col,
            program.split('错').next().unwrap().chars().count() as u32 + 1
        );
    }
}

#[test]
fn defaults_and_explicit_false_can_be_reused_and_overridden() {
    assert_eq!(
        svg("
        options(stroke='warm', width=2, shadow=true) as @edge;
        @edge | with(width=3) as @heavy;
        draw circle([0,0],5, style=@edge);
        draw circle([20,0],5, width=4, shadow=false, style=@heavy);
        draw circle([40,0],5, style=@heavy);"),
        svg("
        draw circle([0,0],5, stroke='warm', width=2, shadow=1.1);
        draw circle([20,0],5, stroke='warm', width=4);
        draw circle([40,0],5, stroke='warm', width=3, shadow=true);")
    );
    assert_eq!(
        svg("
        draw line([0,0],[5,0],[5,5], close=true) | with(close=false);
        draw text([0,10],'A', bg=true) | with(bg=false);
        draw math([0,30],'x', style=options(inline=true), inline=false);"),
        svg("
        draw line([0,0],[5,0],[5,5]);
        draw text([0,10],'A');
        draw math([0,30],'x');")
    );
    assert_eq!(
        svg("draw rect([0,0],[20,10], pattern=['dots','warm'], fill='accent');"),
        svg("draw rect([0,0],[20,10], fill='accent');")
    );
    assert_eq!(
        svg("draw rect([0,0],[20,10], fill='accent', pattern=['dots','warm']);"),
        svg("draw rect([0,0],[20,10], pattern=['dots','warm']);")
    );
}

#[test]
fn named_series_and_reusable_options_keep_order() {
    let chart =
        "chart([30,20],[260,180], x_axis=options(ticks=options(step=1),grid=true))";
    let a = format!(
        "draw {chart}
        | line(x=[0,1,2], y=[1,3,2], stroke='accent', width=2)
        | scatter(x=[0,1,2], y=[2,4,3], mark='Diamond', stroke='warm');"
    );
    let b = format!(
        "options(x=[0,1,2]) as @data;
        draw {chart}
        | line(@data | with(y=[1,3,2],stroke='accent',width=2))
        | scatter(@data | with(y=[2,4,3],mark='Diamond',stroke='warm'));"
    );
    assert_eq!(svg(&a), svg(&b));
    let tree = r#"tree([20,140],"((A:2,B:2)X:2,(C:1,D:1)Y:3,E:4);",
        mode="chronogram", depth=220, gap=34, size=14, support=[12,0.5])"#;
    assert_eq!(
        svg(&format!(
            "draw {tree} | collapse('Y') | branch(name='X',stroke='warm',width=3);"
        )),
        svg(&format!(
            "options(name='X',stroke='warm',width=3) as @branch;
                   draw {tree} | collapse('Y') | branch(@branch);"
        ))
    );
}

#[test]
fn options_are_checked_in_ordinary_calls_and_skipped_drawing_blocks() {
    for (call, key, reason) in [
        ("circle([0,0],1, storke='warm')", "storke", "stroke"),
        ("options(size=1, size=2)", "size", "Duplicate"),
        ("options(width=1, 5)", "5", "Syntax"),
        ("circle([0,0],1, fill=)", ")", "Syntax"),
        ("tree([0,0],'(A,B);', supp=12)", "supp", "Unknown"),
        ("circle([0,0],1, Width=2)", "Width", "Unknown"),
        ("options(minimum=2)", "minimum", "Unknown"),
    ] {
        for head in ["'中'; ", "each [] as @v { draw "] {
            let source = format!(
                "{head}{call};{}",
                if head.starts_with("each") { " }" } else { "" }
            );
            let diag = execute(&source).expect_err(&source).remove(0);
            let byte = source.rfind(key).unwrap();
            assert_eq!(
                diag.col as usize,
                source[..byte].chars().count() + 1,
                "{source}: {diag}"
            );
            assert!(diag.msg.contains(reason), "{source}: {diag}");
        }
    }
}

#[test]
fn positional_fields_are_set_once_and_options_are_typed() {
    for (call, reason) in [
        ("circle([0,0],3,r=4)", "r"),
        ("point([0,0],'P',name='Q')", "name"),
        ("grid([0,0],[5,5],1,step=2)", "step"),
        ("text([0,0],'A',text='B')", "text"),
        ("options(close=1)", "boolean"),
        ("options(dot='false')", "boolean"),
        ("options(support=[12,1.2])", "support"),
        ("options(style='edge')", "options"),
        ("with([1,2],width=2)", "drawing value"),
    ] {
        let diag = execute(call).expect_err(call).remove(0);
        assert!(diag.msg.contains(reason), "{call}: {diag}");
    }
    assert_eq!(
        svg("draw circle([0,0],3) | with(r=4);"),
        svg("draw circle([0,0],4);")
    );
}

#[test]
fn former_setters_do_not_survive_as_drawing_overloads() {
    for call in [
        "tree([0,0],'(A,B);') | support(12)",
        "stroke(options(),'warm')",
        "circle([0,0],3) | fill('warm')",
        "line([0,0],[8,0]) | width(2)",
        "text([0,0],'A') | anchor('west')",
        "circle([0,0],3) | text('A')",
        "text([0,0],'A') | face('mono')",
        "on_path('x',0.5) | text('A') | offset(8)",
        "options() | grid()",
        "options() | line_join('round')",
        "width('ab',size=12)",
    ] {
        execute(call).expect_err(call);
    }
}

#[test]
fn repeatable_calls_are_not_named_options_even_in_skipped_branches() {
    for name in [
        "label",
        "pin",
        "branch",
        "collapse",
        "point",
        "line",
        "bar",
        "scatter",
        "histogram",
        "tile",
    ] {
        let source = format!("if(false, options({name}=1), 0)");
        let diag = &execute(&source).expect_err(&source)[0];
        assert!(
            diag.msg.contains("Unknown named argument"),
            "{source}: {diag}"
        );
        assert_eq!(diag.col as usize, source.find(name).unwrap() + 1);
    }
}

#[test]
fn named_point_and_marker_fields_can_be_replaced_without_appending() {
    let source = "options(p=[0,0,0], mark='Diamond') as @a;
        @a | with(p=[1,2,3], mark='Circle') as @b;
        [@a:p, @a:mark, @b:p, @b:mark]";
    assert_eq!(
        execute(source).unwrap().result,
        execute("[[0,0,0],'Diamond',[1,2,3],'Circle']")
            .unwrap()
            .result
    );
    assert_eq!(
        svg("options(p=[0,0,0], r=2) as @a;
            draw project() | point(@a | with(p=[12,20,0]));"),
        svg("draw project() | point(p=[12,20,0], r=2);")
    );
    assert_eq!(
        svg("options(mark='Diamond', x=[0,1], y=[0,1]) as @a;
            draw chart([10,20],[120,100]) | scatter(@a | with(mark='Circle'));"),
        svg("draw chart([10,20],[120,100]) | scatter(x=[0,1], y=[0,1], mark='Circle');")
    );
}

#[test]
fn boolean_defaults_also_work_in_external_records() {
    assert_eq!(
        svg(
            "draw [['kind','text'],['at',[1,2]],['text','A'],['bg',true]];
            draw [['kind','circle'],['at',[10,20]],['r',8],['shadow',true]];"
        ),
        svg("draw text([1,2],'A',bg=true); draw circle([10,20],8,shadow=true);")
    );
    assert_eq!(
        svg(
            "draw circle([0,0],8) | pin(text('label', pinedge=[['kind','options'],['snake',true]]));"
        ),
        svg("draw circle([0,0],8) | pin(text('label', pinedge=options(snake=true)));")
    );
}

#[test]
fn comments_between_a_key_and_its_equals_sign_preserve_error_spans() {
    for (args, key, reason) in [
        ("widht // typo\n =2", "widht", "did you mean `width`"),
        (
            "width=2, width // again\n =3",
            "width",
            "Duplicate named argument",
        ),
        (
            "color='warm', style=options(size=2), size // wrong type\n =false",
            "size",
            "number",
        ),
    ] {
        for prefix in ["'中文'; ", "draw "] {
            let source = format!("{prefix}text([0,0],'A', {args});");
            let d = &execute(&source).expect_err(&source)[0];
            assert_eq!(
                d.col as usize,
                source[..source.rfind(key).unwrap()].chars().count() + 1,
                "{d}"
            );
            assert!(d.msg.contains(reason), "{d}");
        }
    }
}

#[test]
fn named_options_in_wrapped_calls_point_to_their_own_argument() {
    for (source, arg) in [
        (
            "draw with(circle([0,0],3, width=-1), fill='warm');",
            "width",
        ),
        ("draw offset(circle([0,0],3, width=-1),[0,1]);", "width"),
        (
            "draw chart([0,0],[120,100]) | line(_,x=[0,1],y=[0,2],join='bad');",
            "join",
        ),
        (
            "draw [0,1] | line(chart([0,0],[120,100]),x=_,y=[0,2],join='bad');",
            "join",
        ),
        (
            "draw 'x' | with(circle([0,0],30,width=-1),text=_);",
            "width",
        ),
        (
            "draw line(chart([0,0],[120,100]),x=[0,1],y=[0,2], join='bad');",
            "join",
        ),
        (
            "draw line(chart([0,0],[120,100], width=-2),x=[0,1],y=[0,2],width=1);",
            "width=-2",
        ),
        (
            "draw label(circle([0,0],5),['west',text('A', width=2)]);",
            "width",
        ),
        (
            "draw circle([0,0],5) | pin(['north',text('A', width=3)]);",
            "width",
        ),
        (
            "draw (circle([0,0],3, width=-1) | with(fill='warm'));",
            "width",
        ),
    ] {
        let diag = &execute(source).expect_err(source)[0];
        assert_eq!(
            diag.col as usize,
            source.find(arg).unwrap() + 1,
            "{source}: {diag}"
        );
    }
}

#[test]
fn external_options_follow_the_same_single_field_rules_as_calls() {
    let record = "[['kind','options'],['p',[0,0,0]]]";
    assert_eq!(
        svg(&format!("draw project() | point({record} | with(r=2));")),
        svg("draw project() | point(p=[0,0,0], r=2);")
    );
    assert_eq!(
        svg(&format!("draw project() | line({record} | p([12,20,0]));")),
        svg("draw project() | line(options() | p([0,0,0]) | p([12,20,0]));")
    );
    for key in [
        "point",
        "line",
        "bar",
        "scatter",
        "histogram",
        "tile",
        "area",
    ] {
        let source = format!("with([['kind','options'],['{key}',options()]],width=2)");
        let diag = &execute(&source).expect_err(&source)[0];
        assert!(diag.msg.contains(key), "{source}: {diag}");
    }
}

#[test]
fn disabling_categorical_keeps_other_numeric_axis_options() {
    assert_eq!(
        svg("options(categorical=true, grid=true) as @axis;
            draw chart([0,0],[200,140], x_axis=@axis | with(categorical=false))
                | line(x=[1,2], y=[1,2]);"),
        svg("draw chart([0,0],[200,140], x_axis=options(grid=true))
                | line(x=[1,2], y=[1,2]);")
    );
}

#[test]
fn duplicate_names_are_static_but_drawing_fields_need_a_call() {
    for (expr, static_error) in [
        ("circle([0,0],r=1,r=2)", true),
        ("circle([0,0],1,fil='bg')", true),
        ("window([1,2],1,1,step=1)", true),
        ("circle([0,0],1,r=2)", false),
        ("point([0,0],'a',name='b')", false),
        ("text([0,0],'a',text='b')", false),
        ("grid([0,0],[1,1],1,step=2)", false),
    ] {
        for skipped in [
            format!("if(false,{expr},1)"),
            format!("each [] as @i {{ {expr}; }}"),
        ] {
            assert_eq!(execute(&skipped).is_err(), static_error, "{skipped}");
        }
        assert!(
            execute(&format!("each [1] as @i {{ {expr}; }}")).is_err(),
            "{expr}"
        );
    }
}

#[test]
fn extracting_width_into_a_style_requires_an_explicit_stroke() {
    let direct = svg("draw circle([0,0],5,width=2);");
    assert_eq!(
        direct,
        svg("draw circle([0,0],5,style=options(width=2),stroke='text');")
    );
    for style in ["options()", "options(width=2)"] {
        let output = svg(&format!("draw circle([0,0],5,style={style});"));
        assert!(!output.contains("stroke=\"#"), "{output}");
    }
}

#[test]
fn reused_groups_register_names_for_the_whole_figure() {
    let twice = |child: &str| {
        format!(
            "group([{child}]) as @g;
        draw @g | with(at=[10,10],name='a');
        draw @g | with(at=[50,10],name='b');"
        )
    };
    assert!(compile(&twice("circle([0,0],6,name='inside')")).is_err());
    assert_eq!(compile(&twice("circle([0,0],6)")).unwrap().items.len(), 2);
}
