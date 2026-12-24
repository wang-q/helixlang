//! Drawing extensions must leave expression punctuation to HelixExpr.

use helixlang::{compile, execute, expr::Value, svg::to_svg};

fn svg(src: &str) -> String {
    to_svg(&compile(src).unwrap_or_else(|e| panic!("{src}: {e:?}")))
}

#[test]
fn legacy_coordinates_and_numeric_tuples_are_not_values() {
    for src in [
        "draw circle((0,0),1);",
        "draw point([1,2],'a'); draw circle((a),2);",
        "draw circle((90:10),2);",
        "90 as @a; draw circle((@a:abs(-4)),2);",
        "draw circle(([shift=(1,2)] 3,4),1);",
        "draw line([0,0],(3,4));",
        "draw circle([1,1],2) | name('a'); draw line((a.east),[4,4]);",
        "draw line([0,0],[10,0]) | name('s'); draw circle((s,0.5),1);",
        "draw rect([0,0]) | size((4,5));",
        "draw grid([0,0],[10,10]) | step(2,3);",
        "spacing 4,5;",
        "draw line([1,2],[3,4]) | dash(2,3);",
        "draw line([1,2],[3,4]) | dash((1,2,3,4));",
        "draw project() | view((0,0,0)) | point(options() | p([1,2,3]) | r(2));",
        "each [] as @p { draw circle((1,2),3); }",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
}

#[test]
fn arithmetic_pipes_and_calls_have_one_reading() {
    for src in [
        "[1,2] as @p; draw line(@p (3,4),[5,6]);",
        "[1,2] as @p; [3,4] as @d; draw line(@p + @d);",
        "draw line([1,2] ++[3,4]);",
        "draw line([1,2] +[3,4]);",
        "draw line([1,2] -| [3,4]);",
        "draw line([1,2] |- [3,4]);",
        "draw line([1,2] sin [3,4]);",
        "draw line([1,2],cos (3,4));",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
    assert_eq!(
        svg("((x,y)=>[@x*2,@y]) as @p; draw line(@p (3,4),[5,6]);"),
        svg("draw line([6,4],[5,6]);")
    );
    assert_eq!(
        svg("draw line([0,0],cos (0) | if([10,20],[30,40]));"),
        svg("draw line([0,0],[10,20]);")
    );
    let source = "[['abs',n=>[@n+10,4]]] as @a; draw circle((@a:abs(-4)),1);";
    assert_eq!(svg(source), svg("draw circle([6,4],1);"));
    assert_eq!(
        svg("draw line([0,0],offset([0,0],[1,2]),[3,4]);"),
        svg("draw line([[0,0],[1,2],[3,4]]);")
    );
}

#[test]
fn label_and_color_punctuation_is_not_an_alternate_grammar() {
    for src in [
        "draw circle([0,0],1) | label(north:'hi');",
        "draw circle([0,0],1) | label([color=warm]'hi');",
        "draw circle([0,0],1) | pin(45:'hi');",
        "draw circle([0,0],1) | fill(warm@0.5);",
        "draw circle([0,0],1) | fill('warm@0.5');",
        "draw circle([0,0],1) | fill(warm..accent);",
        "mix('warm@0.4','accent',0.5)",
    ] {
        assert!(execute(src).is_err(), "{src}");
    }
}

#[test]
fn arguments_share_bindings_and_the_whole_draw_expression_is_local() {
    let src = "[4 as @x,@x+1] as @p; draw circle([1 as @x,@x+1],@x); @x";
    let run = execute(src).unwrap();
    assert_eq!(run.result, Some(Value::Int(4)));
    assert_eq!(to_svg(&run.figure), svg("draw circle([1,2],1);"));
    assert!(execute("draw circle([1 as @x,@x+1],@x); @x").is_err());
    assert_eq!(
        svg("4 as @x; draw circle({[1 as @x,@x+1]},@x);"),
        svg("draw circle([1,2],4);")
    );
}

#[test]
fn a_bound_value_and_a_literal_have_the_same_expression_boundaries() {
    for (raw, bound) in [
        ("[2,3]", "[2,3] as @p;"),
        ("(polar(0,5))", "polar(0,5) as @p;"),
        ("[6,7] | offset([1,-1])", "offset([6,7],[1,-1]) as @p;"),
        ("anchor('a','east')", "anchor('a','east') as @p;"),
    ] {
        let direct =
            format!("draw circle([0,0],1) | name('a'); draw line({raw},[10,10]);");
        let via =
            format!("{bound} draw circle([0,0],1) | name('a'); draw line(@p,[10,10]);");
        assert_eq!(svg(&direct), svg(&via), "{raw}");
    }
}

#[test]
fn a_comma_separates_a_leading_sign_or_group_from_the_previous_argument() {
    for (literal, bound) in [
        ("draw text([0,0],-1);", "-1 as @n; draw text([0,0],@n);"),
        ("draw math([0,0],+2);", "2 as @n; draw math([0,0],@n);"),
        (
            "draw line([0,0],(x=>[@x,2])(1));",
            "[1,2] as @p; draw line([0,0],@p);",
        ),
    ] {
        assert_eq!(svg(literal), svg(bound));
    }
    for (source, kind) in [
        ("draw text([0,0] -1);", "Arity"),
        ("draw line([0,0] ([1,2]));", "Type"),
    ] {
        let d = compile(source).expect_err(source);
        assert!(d[0].msg.contains(kind), "{d:?}");
    }
}

#[test]
fn a_call_never_becomes_a_flag_when_the_body_is_skipped() {
    for gap in ["", " ", " // a comment\n "] {
        for body in [
            "draw line([0,0],[1,2]) | missing%();",
            "draw rect([0,0],[1,1]) | fill(missing%(1));",
            "draw circle([0,0],3) | name(missing%(1));",
            "draw text([0,0],missing%(1));",
        ] {
            let src = format!("each [] as @p {{ {} }}", body.replace('%', gap));
            let errors = compile(&src).expect_err(&src);
            assert!(errors[0].msg.contains("(UnknownName)"), "{src}: {errors:?}");
            assert_eq!(errors[0].line, 1);
            assert_eq!(errors[0].col as usize, src.find("missing").unwrap() + 1);
        }
    }
    assert_eq!(
        svg("draw rect([[1,2],[3,4]]) | fit() | fill('warm');"),
        svg("draw rect([{([1,2])},[3,4]]) | fit() | fill('warm');"),
    );
}

#[test]
fn a_call_followed_by_a_pipe_or_operator_is_still_an_expression() {
    for expr in ["missing (1) | abs()", "missing(1) + 2", "missing (1):key"] {
        for source in [
            expr.to_owned(),
            format!("{expr}; draw circle([0,0],2);"),
            format!("draw circle([0,0],2); {expr}"),
        ] {
            let errors = execute(&source).expect_err(&source);
            assert!(
                errors[0].msg.contains("(UnknownName)"),
                "{source}: {errors:?}"
            );
            assert_eq!(errors[0].col as usize, source.find("missing").unwrap() + 1);
        }
    }
}
