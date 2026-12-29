//! A skipped drawing still has a statement structure, even without values.

use helixlang_engine::{compile, parse::parse_subset};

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
fn constructor_arity_is_checked_in_skipped_and_live_statements() {
    for leg in ["hv", "vh", "sine", "cosine"] {
        same_error(&format!("draw line([0,0],{leg}());"), "Arity");
        same_error(&format!("draw line([0,0],{leg}([1,2],[3,4]));"), "Arity");
    }
    for stmt in [
        "bend", "brace", "parabola", "chart", "meet", "edges", "row", "tree",
    ] {
        same_error(&format!("draw {stmt}(@p);"), "Arity");
        same_error(&format!("draw {stmt}(@p,@q,@r);"), "Arity");
    }
    for statement in [
        "draw line(width=2, close=true);",
        "draw text();",
        "draw text(@p,@q,@s);",
        "draw math();",
        "draw math(@p,@q,@s);",
        "draw group() { each [1] as @k { draw line([@k,0],hv()); } }",
        "draw point(@p,'P',@q);",
        "draw circle(@p,1,@q);",
        "draw rect(@p,@q,1,shadow=true);",
        "draw group() { draw point(name='A'); }",
        "draw text([0,0],'x',2,size=10);",
        "draw edges([0,0],[arm()]);",
        "draw row([0,0],[math()]);",
        "options(2,width=1) as @edge;",
    ] {
        same_error(statement, "Arity");
    }
}

#[test]
fn expression_syntax_is_checked_before_inputs_are_read() {
    for body in [
        "draw circle([0,0],);",
        "draw circle(@p, r=);",
        "draw rect(@p, shadow=2,3);",
        "draw group() { draw point([0,0], name=); }",
        "draw text([0,0],'x', size=);",
        "options(width=) as @edge;",
        "draw line([0,0],hv([1,2]),, [1,2]);",
        "draw group(at=[1,2]) { draw circle(@p, fill=warm); }",
        "draw row(@p,['text',math(@x, size=1+)]);",
        "draw text([0,0],'hi', color=accent);",
        "draw circle(@p,@r)",
        "page options(left=1+);",
        "page options(bbox=[[1,2],]);",
    ] {
        same_error(body, "Syntax");
    }
}

#[test]
fn an_unexpanded_loop_does_not_make_a_path_empty() {
    let paths = "draw paths() { each [1] as @i { draw circle([@i,0],1); } }";
    assert!(!compile(paths).unwrap().items.is_empty());
    for (src, message, line, col) in [
        (format!("{paths}\n@missing"), "UnknownName", 2, 1),
        (
            "draw paths() {\n  each @missing as @i { draw circle([@i,0],1); }\n}".into(),
            "UnknownName",
            2,
            8,
        ),
        (
            "draw paths() {\n  @missing as @p; draw circle(@p,1);\n}".into(),
            "UnknownName",
            2,
            3,
        ),
        (
            "draw paths() { each [] as @i {\n  draw line([0,0],hv());\n} }".into(),
            "Arity",
            2,
            19,
        ),
        (
            "each [1,2] as @n { draw paths() {\n  each item([],0) as @i { draw line(@i); }\n} }"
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
        "draw paths() { each [] as @i { draw circle([@i,0],1); } }",
        "draw paths() { } item([],0)",
        "draw paths() { each [1] as @i { 1 as @x; } } item([],0)",
        "draw paths() { }\ndraw paths() { each @missing as @i { draw line(@i); } }",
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
    let body = "draw line(@points);
        draw line(@points,hv(@more), width=2, close=true);
        draw line([0,0], // a leg before a call
            cosine(cos(0) | if([10,20],[30,40])));
        draw paths(sides=@n, r=5) {}
        draw paths() { draw line(@points); }
        draw edges([0,0],[@tip]);
        draw row([0,0],[@label]);";
    let skipped = format!("each [] as @i {{ {body} }}");
    assert!(compile(&skipped).unwrap().items.is_empty());
    let drawing = format!(
        "[[0,0],[20,0]] as @points; [[20,20],[0,20]] as @more;
         5 as @n; [20,0] as @tip; 'A' as @label; each [1] as @i {{ {body} }}"
    );
    assert!(!compile(&drawing).unwrap().items.is_empty());
    parse_subset(
        "each [] as @i { draw line(item([],0),hv(@missing)); draw curve(@xs); draw spline(@ys); }",
    )
    .unwrap();
}

#[test]
fn a_skipped_expression_does_not_construct_or_validate_a_drawing() {
    for body in [
        "draw circle([0,0]);",
        "draw circle([0,0],3, through='a');",
        "draw rect([0,0]);",
        "draw ellipse([0,0]);",
        "draw grid([0,0],[2,2]);",
        "draw arc(r=2);",
        "draw wedge([0,0], r=10);",
        "draw bend([0,0],[1,1], angle=[5]);",
        "draw parabola([0,0],[1,2], apex=[0,1], height=5);",
        "draw line([0,0]);",
        "draw curve([0,0],[1,2]);",
        "draw spline([0,0]);",
        "draw line(hv([0,0]),[1,1]);",
        "draw line([0,0],sine(vh([1,2])));",
        "draw text([1,2],item([],0));",
        "draw text([1,2],'x', color='unknown');",
        "draw paths() { }",
        "draw group() { draw paths() { } }",
        "draw usepic('missing');",
        "draw @missing;",
    ] {
        let skipped = format!("each [] as @i {{ {body} }}");
        assert!(compile(&skipped).expect(&skipped).items.is_empty());
        let live = format!("each [1] as @i {{ {body} }}");
        let errors = compile(&live).expect_err(&live);
        assert!(!errors[0].msg.contains("Syntax"), "{live}: {errors:?}");
    }
}

#[test]
fn skipped_directives_do_not_require_a_runtime_value() {
    for body in [
        "page options();",
        "page options(width=10);",
        "page options(bbox=[[0,0]]);",
    ] {
        parse_subset(&format!("each [] as @i {{ {body} }}")).unwrap();
        assert!(parse_subset(&format!("each [1] as @i {{ {body} }}")).is_err());
    }
}

#[test]
fn required_fields_and_nonempty_pieces_are_checked_only_when_drawn() {
    for (drawing, reason) in [
        ("draw point([@i,0]);", "requires a name"),
        (
            "draw row([@i,0],[]);",
            "requires at least one piece of text or a formula",
        ),
        ("draw edges([@i,0],[]);", "requires at least one valid arm"),
    ] {
        let empty = format!("each [] as @i {{ {drawing} }}");
        assert!(compile(&empty).unwrap().items.is_empty());
        let live = format!("each [1] as @i {{ {drawing} }}");
        let d = &compile(&live).expect_err(&live)[0];
        assert!(d.msg.contains(reason), "{live}: {d}");
    }
}
