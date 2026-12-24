//! A skipped drawing still has a statement structure, even without values.

use helixlang::{compile, parse::parse_subset};

fn same_error(body: &str, message: &str) {
    let mut positions = Vec::new();
    for items in ["[1]", "[]"] {
        let source = format!("each {items} as @项 {{\n  {body}\n}}");
        let d = &parse_subset(&source).expect_err(&source)[0];
        assert!(d.msg.contains(message), "{source}: {d}");
        assert_eq!(d.line, 2, "{source}: {d}");
        positions.push((d.line, d.col));
    }
    assert_eq!(positions[0], positions[1], "{body}");
}

#[test]
fn path_legs_require_a_point_expression_on_both_sides() {
    for leg in ["hv", "vh", "sine", "cosine"] {
        same_error(
            &format!("line {leg} [0,0] [1,1];"),
            "has no preceding coordinate",
        );
        same_error(
            &format!("line [0,0] {leg} width=2;"),
            "must be followed by a coordinate",
        );
        same_error(
            &format!("line [0,0] {leg} width=2 vh [2,3];"),
            "cannot use both",
        );
    }
    same_error("line width=2 close;", "at least two coordinates");
    same_error(
        "group { each [1] as @k { line [@k,0] hv; } }",
        "must be followed by a coordinate",
    );
}

#[test]
fn an_empty_block_has_the_same_diagnostic_in_a_skipped_iteration() {
    for (body, message) in [
        ("row [0,0] { }", "requires at least one text or math piece"),
        ("edges [1,1] { }", "requires at least one valid arm"),
        ("paths { }", "requires at least one path"),
        ("paths name=sides { }", "requires at least one path"),
        ("paths { 1 as @k; }", "requires at least one path"),
        ("group { paths { } }", "requires at least one path"),
    ] {
        same_error(body, message);
    }
}

#[test]
fn an_unexpanded_loop_does_not_make_a_path_empty() {
    let paths = "paths { each [1] as @i { circle [@i,0] r=1; } }";
    assert!(!compile(paths).unwrap().items.is_empty());
    for (src, message, line, col) in [
        (format!("{paths}\n@missing"), "UnknownName", 2, 1),
        (
            "paths {\n  each @missing as @i { circle [@i,0] r=1; }\n}".into(),
            "UnknownName",
            2,
            8,
        ),
        (
            "paths {\n  @missing as @p; circle @p r=1;\n}".into(),
            "UnknownName",
            2,
            3,
        ),
        (
            "paths { each [] as @i {\n  line [0,0] hv;\n} }".into(),
            "must be followed by a coordinate",
            2,
            3,
        ),
        (
            "each [1,2] as @n { paths {\n  each item([],0) as @i { line @i; }\n} }"
                .into(),
            "Bounds",
            2,
            8,
        ),
    ] {
        let errors = parse_subset(&src).expect_err(&src);
        assert_eq!(errors.len(), 1, "{src}: {errors:?}");
        let d = &errors[0];
        assert!(d.msg.contains(message), "{src}: {d}");
        assert_eq!((d.line, d.col), (line, col), "{src}: {d}");
    }
}

#[test]
fn an_empty_path_still_reports_its_own_error() {
    for src in [
        "paths { each [] as @i { circle [@i,0] r=1; } }",
        "paths { } @missing",
        "paths { each [1] as @i { 1 as @x; } } @missing",
        "paths { }\npaths { each @missing as @i { line @i; } }",
    ] {
        let errors = parse_subset(src).expect_err(src);
        assert!(
            errors[0].msg.contains("requires at least one path"),
            "{src}: {errors:?}"
        );
        assert_eq!((errors[0].line, errors[0].col), (1, 1));
    }
}

#[test]
fn point_lists_and_valid_blocks_are_checked_without_reading_inputs() {
    let body = "line @points;
        line @points width=2 hv close @more;
        line [0,0] cosine // a leg before a call
            cos(0) | if([10,20],[30,40]);
        paths sides=@n r=5 {}
        paths { line @points; }
        edges [0,0] { @tip; }
        row [0,0] { @label; }";
    let skipped = format!("each [] as @i {{ {body} }}");
    assert!(compile(&skipped).unwrap().items.is_empty());
    let drawing = format!(
        "[[0,0],[20,0]] as @points; [[20,20],[0,20]] as @more;
         5 as @n; [20,0] as @tip; 'A' as @label; each [1] as @i {{ {body} }}"
    );
    assert!(!compile(&drawing).unwrap().items.is_empty());
    parse_subset(
        "each [] as @i { line item([],0) hv @missing; curve @xs; spline @ys; }",
    )
    .unwrap();
}

#[test]
fn fixed_coordinate_slots_are_counted_before_evaluation() {
    same_error("bbox [[0,0],item()];", "Arity");
    for stmt in ["bend", "parabola", "brace", "grid"] {
        let keys = if stmt == "grid" { " step=1" } else { "" };
        for coords in ["[0,0]", "[0,0] [1,1] [2,2]"] {
            same_error(&format!("{stmt} {coords}{keys};"), "requires two");
        }
    }
    for body in ["circle r=4;", "rect fit;", "ellipse size=[4,4];"] {
        same_error(body, "requires at least one coordinate");
    }
    let src = "each [] as @i {
        bend @a @b; parabola @a @b; brace @a @b; grid @a @b step=@n; bbox [@a,@b];
        circle fit @a @b; rect @a @b; ellipse @a size=@s;
    }";
    parse_subset(src).unwrap();
}

#[test]
fn text_and_math_have_exactly_one_body_expression() {
    for stmt in ["text", "math"] {
        same_error(
            &format!("{stmt} [0,0] font=9;"),
            "requires one string or number",
        );
        same_error(
            &format!("{stmt} [0,0] 'A' font=9 'B';"),
            "only one string or number",
        );
        let src = format!("each [] as @i {{ {stmt} @p font=@n item([],0); }}");
        parse_subset(&src).unwrap();
    }
}

#[test]
fn required_keys_and_conflicts_do_not_depend_on_the_input_values() {
    for (body, msg) in [
        ("circle [0,0];", "requires `r=`"),
        ("circle [0,0] r=2 through=a;", "cannot use both"),
        ("grid [0,0] [1,2];", "requires `step=`"),
        ("point [0,0] dot;", "requires `name=`"),
        ("meet 'a' 'b' take=above;", "requires `name=`"),
        ("arc r=5 to=90;", "requires numeric"),
        (
            "wedge center=[0,0] inner=3 outer=9 to=90;",
            "requires `center=`",
        ),
        ("trim options() | left();", "Arity"),
        ("trim options() | top(0);", "UnknownName"),
        (
            "meet 'a' 'b' take=above left name=c;",
            "`meet` accepts only",
        ),
        ("edges [0,0] name=a { [1,2]; }", "cannot share `name=`"),
        ("bend [0,0] [1,1] angle=3 out=0;", "accepts either"),
        (
            "parabola [0,0] [1,1] apex=[0,1] height=5;",
            "cannot combine",
        ),
        ("spline [0,0] [1,1] corner=3;", "cannot be used with"),
        ("text [0,0] 'abc' opacity=0.4;", "do not accept"),
        ("group { point [0,0] name; }", "`name=` requires"),
    ] {
        same_error(body, msg);
    }
    let src = "each [] as @n {
        point @p name=item([],0);
        meet @a @b name=@missing;
        circle @p through=@a;
        circle @p text=@n;
        arc r=@r from=@start to=@end;
        wedge center=@p inner=@r outer=@s from=@start to=@end;
        trim options() | right(@right);
        edges @p { @q name=@missing; }
    }";
    parse_subset(src).unwrap();
}

#[test]
fn a_bare_word_does_not_supply_a_required_value() {
    for (body, key) in [
        ("circle [0,0] r;", "r"),
        ("circle [0,0] text;", "text"),
        ("grid [0,0] [1,2] step;", "step"),
        ("arc r=3 from to=90;", "from"),
        ("wedge center inner=0 outer=3 from=0 to=90;", "center"),
        ("paths sides r=3 {}", "sides"),
    ] {
        same_error(body, &format!("`{key}=`"));
    }
    same_error("circle [0,0] fit=true;", "bare flag");
    for items in ["[]", "[1]"] {
        let src = format!(
            "each {items} as @i {{
            paths anchors={{fit=[1,2] r=[3,4]}} {{ line [0,0] [5,6]; }}
        }}"
        );
        compile(&src).expect(&src);
    }
}

#[test]
fn skipped_directives_do_not_require_a_runtime_value() {
    for body in [
        "trim options();",
        "trim options() | width(10);",
        "bbox [[0,0]];",
    ] {
        parse_subset(&format!("each [] as @i {{ {body} }}")).unwrap();
        assert!(parse_subset(&format!("each [1] as @i {{ {body} }}")).is_err());
    }
}
