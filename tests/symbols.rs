//! Drawing extensions must leave expression punctuation to HelixExpr.

use helixlang::{compile, execute, expr::Value, svg::to_svg};

fn svg(src: &str) -> String {
    to_svg(&compile(src).unwrap_or_else(|e| panic!("{src}: {e:?}")))
}

#[test]
fn legacy_coordinates_and_numeric_tuples_are_not_values() {
    for src in [
        "circle (0,0) r=1;",
        "point [1,2] name=a; circle (a) r=2;",
        "circle (90:10) r=2;",
        "90 as @a; circle (@a:abs(-4)) r=2;",
        "circle ([shift=(1,2)] 3,4) r=1;",
        "line [0,0] (3,4);",
        "circle [1,1] r=2 name=a; line (a.east) [4,4];",
        "line [0,0] [10,0] name=s; circle (s,0.5) r=1;",
        "rect [0,0] size=(4,5);",
        "grid [0,0] [10,10] step=2,3;",
        "spacing 4,5;",
        "line [1,2] [3,4] dash=2,3;",
        "line [1,2] [3,4] dash=(1,2,3,4);",
        "project view=(0,0,0) point={p=[1,2,3] r=2};",
        "each [] as @p { circle (1,2) r=3; }",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
}

#[test]
fn arithmetic_pipes_and_calls_have_one_reading() {
    for src in [
        "[1,2] as @p; line @p (3,4) [5,6];",
        "[1,2] as @p; [3,4] as @d; line @p + @d;",
        "line [1,2] ++[3,4];",
        "line [1,2] +[3,4];",
        "line [1,2] -| [3,4];",
        "line [1,2] |- [3,4];",
        "line [1,2] sin [3,4];",
        "line [1,2] cos (3,4);",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
    assert_eq!(
        svg("((x,y)=>[@x*2,@y]) as @p; line @p (3,4) [5,6];"),
        svg("line [6,4] [5,6];")
    );
    assert_eq!(
        svg("line [0,0] cos (0) | if([10,20],[30,40]);"),
        svg("line [0,0] [10,20];")
    );
    let source = "[['abs',n=>[@n+10,4]]] as @a; circle (@a:abs(-4)) r=1;";
    assert_eq!(svg(source), svg("circle [6,4] r=1;"));
    assert_eq!(
        svg("line [0,0] offset([0,0],[1,2]) [3,4];"),
        svg("line [[0,0],[1,2],[3,4]];")
    );
}

#[test]
fn label_and_color_punctuation_is_not_an_alternate_grammar() {
    for src in [
        "circle [0,0] r=1 label=north:'hi';",
        "circle [0,0] r=1 label=[color=warm]'hi';",
        "circle [0,0] r=1 pin=45:'hi';",
        "circle [0,0] r=1 fill=warm@0.5;",
        "circle [0,0] r=1 fill='warm@0.5';",
        "circle [0,0] r=1 fill=warm..accent;",
        "mix('warm@0.4','accent',0.5)",
    ] {
        assert!(execute(src).is_err(), "{src}");
    }
}

#[test]
fn array_elements_share_bindings_and_the_whole_slot_is_local() {
    let src = "[4 as @x,@x+1] as @p; circle [1 as @x,@x+1] r=@x; @x";
    let run = execute(src).unwrap();
    assert_eq!(run.result, Some(Value::Int(4)));
    assert_eq!(to_svg(&run.figure), svg("circle [1,2] r=4;"));
    assert!(execute("circle [1 as @x,@x+1] r=@x;").is_err());
}

#[test]
fn a_bound_value_and_a_literal_have_the_same_expression_boundaries() {
    for (raw, bound) in [
        ("[2,3]", "[2,3] as @p;"),
        ("(polar(0,5))", "polar(0,5) as @p;"),
        ("[6,7] | offset([1,-1])", "offset([6,7],[1,-1]) as @p;"),
        ("anchor('a','east')", "anchor('a','east') as @p;"),
    ] {
        let direct = format!("circle [0,0] r=1 name=a; line {raw} [10,10];");
        let via = format!("{bound} circle [0,0] r=1 name=a; line @p [10,10];");
        assert_eq!(svg(&direct), svg(&via), "{raw}");
    }
}

#[test]
fn a_block_separates_a_leading_sign_or_group_from_the_previous_argument() {
    for (literal, bound) in [
        ("text [0,0] {-1};", "-1 as @n; text [0,0] @n;"),
        ("math [0,0] {+2};", "2 as @n; math [0,0] @n;"),
        (
            "line [0,0] {(x=>[@x,2])(1)};",
            "[1,2] as @p; line [0,0] @p;",
        ),
    ] {
        assert_eq!(svg(literal), svg(bound));
    }
    for source in ["text [0,0] -1;", "line [0,0] ([1,2]);"] {
        let d = compile(source).expect_err(source);
        assert!(d[0].msg.contains("(Type)"), "{d:?}");
    }
}

#[test]
fn a_call_never_becomes_a_flag_when_the_body_is_skipped() {
    for gap in ["", " ", " // a comment\n "] {
        for body in [
            "line [0,0] missing%(1);",
            "rect [0,0] fill=missing%(1);",
            "circle [0,0] r=3 name=missing%(1);",
            "text [0,0] missing%(1);",
        ] {
            let src = format!("each [] as @p {{ {} }}", body.replace('%', gap));
            let errors = compile(&src).expect_err(&src);
            assert!(errors[0].msg.contains("(UnknownName)"), "{src}: {errors:?}");
            assert_eq!(errors[0].line, 1);
            assert_eq!(errors[0].col as usize, src.find("missing").unwrap() + 1);
        }
    }
    assert_eq!(
        svg("rect fit [1,2] [3,4] fill=warm;"),
        svg("rect fit {([1,2])} fill=warm [3,4];"),
    );
}

#[test]
fn a_call_followed_by_a_pipe_or_operator_is_still_an_expression() {
    for expr in ["missing (1) | abs()", "missing(1) + 2", "missing (1):key"] {
        for source in [
            expr.to_owned(),
            format!("{expr}; circle [0,0] r=2;"),
            format!("circle [0,0] r=2; {expr}"),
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
