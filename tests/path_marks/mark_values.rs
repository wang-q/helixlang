//! Path marks are expression values. Their final placement belongs to the path.

use helixlang::{
    Item, Paint, Var, Vars, compile, execute, execute_with, expr::Value, record, svg,
};

fn render(source: &str) -> String {
    svg::to_svg(&compile(source).unwrap_or_else(|d| panic!("{source}: {d:?}")))
}

#[test]
fn a_bound_mark_can_change_shape_and_position_without_mutating_the_original() {
    let result = execute(
        r#"
        8 as @n;
        "circle" | mark(at=1/4, length=@n, fill=alpha("accent",0.5)) as @dot;
        @dot | with(distance=10*@n, shape="diamond", length=2*@n) as @other;
        @other | with(at=0.75) as @third;
        draw line([0,0],[100,0], mark=[@other,@dot,@third]);
        [@dot:kind, @dot:shape, @dot:at, @dot:length, @other:distance, @third:at]
        "#,
    )
    .unwrap();
    assert_eq!(
        result.result,
        execute("['mark','circle',0.25,8,80,0.75]").unwrap().result
    );
    assert_eq!(
        svg::to_svg(&result.figure),
        render(
            r#"
            draw line([0,0],[100,0], mark=[
                mark("diamond", distance=80, length=16, fill=alpha("accent",0.5)),
                mark("circle", at=0.25, length=8, fill=alpha("accent",0.5)),
                mark("diamond", at=0.75, length=16, fill=alpha("accent",0.5))
            ]);
        "#
        )
    );
}

#[test]
fn a_computed_array_replaces_the_whole_style_field_in_written_order() {
    let src = r#"
        mark("bar", at=0, width=12) as @tick;
        options(mark=[@tick,@tick | with(at=1)], stroke="warm") as @axis;
        [0.75,0.25,0.5] | map(t => @tick | with(at=@t)) as @ticks;
        line([0,0],[120,0], style=@axis) as @base;
        draw @base;
        draw line([0,20],[80,20], style=@axis, mark=@ticks);
        draw @base | with(mark=@tick) | with(mark=[]);
    "#;
    assert_eq!(
        render(src),
        render(
            r#"
            draw line([0,0],[120,0], stroke="warm",
                mark=[mark("bar",at=0,width=12),mark("bar",at=1,width=12)]);
            draw line([0,20],[80,20], stroke="warm", mark=[
                mark("bar",distance=60,width=12),
                mark("bar",distance=20,width=12),
                mark("bar",distance=40,width=12)
            ]);
            draw line([0,0],[120,0], stroke="warm");
        "#
        )
    );
}

#[test]
fn records_from_the_host_match_calls_and_keep_their_field_types() {
    let input = Vars::from([(
        "m".into(),
        Var::Record(record([
            ("kind", Var::Text("mark".into())),
            ("shape", Var::Text("triangle".into())),
            ("at", Var::Num(0.5)),
            ("anchor", Var::Text("tip".into())),
            ("reversed", Value::Bool(true).into()),
            ("line_width", Value::Int(2).into()),
            ("stroke", Var::Text("#cc8899".into())),
            ("fill", Var::Nums(vec![0., 0., 1., 0.5])),
        ])),
    )]);
    let run = execute_with(
        "bend([0,0],[80,0], angle=35) | with(mark=@m) as @path;
         draw @path;
         @path:mark",
        &input,
    )
    .unwrap();
    assert_eq!(run.result, Some(Value::from(&input["m"])));
    assert_eq!(
        svg::to_svg(&run.figure),
        render(
            r##"draw bend([0,0],[80,0], angle=35, mark=mark("triangle",
            at=0.5, anchor="tip", reversed=true, line_width=2,
            stroke="#cc8899", fill=[0,0,1,0.5]));"##
        )
    );
}

#[test]
fn edge_arms_can_override_or_clear_shared_marks() {
    assert_eq!(
        render(
            r#"
            mark("circle", at=0.5) as @dot;
            draw edges([0,0], [
                [100,0],
                arm([0,100], mark=[]),
                arm([0,80], mark=mark("bar", at=0.75))
            ], mark=@dot);
            "#
        ),
        render(
            r#"
            draw line([0,0],[100,0], mark=mark("circle", at=0.5));
            draw line([0,0],[0,100]);
            draw line([0,0],[0,80], mark=mark("bar", distance=60));
            "#
        )
    );
}

#[test]
fn path_opacity_fades_inherited_and_explicit_mark_inks_once() {
    let figure = compile(
        r#"
        mark("circle", at=0.5, line_width=2) as @dot;
        draw line([0,0],[80,0], stroke=alpha("warm",0.6), opacity=0.5, mark=@dot);
        draw line([0,20],[80,20], stroke="none", opacity=0.5, mark=@dot);
        draw line([0,40],[80,40], style=options(opacity=0.5),
            mark=@dot | with(fill=alpha("accent",0.4), stroke=alpha("warm",0.6)));
        draw line([0,60],[80,60], mark=@dot);
    "#,
    )
    .unwrap();
    for (i, (fill, stroke)) in [(0.3, 0.3), (0.5, 0.5), (0.2, 0.3), (1., 1.)]
        .into_iter()
        .enumerate()
    {
        let Item::Path { style, .. } = &figure.items[2 * i + 1] else {
            panic!("expected mark")
        };
        let Some(Paint::Solid(c)) = style.fill else {
            panic!("expected fill")
        };
        assert_eq!(c.a, fill);
        assert_eq!(style.stroke.unwrap().a, stroke);
        assert_eq!(style.width, 2.);
    }
}

#[test]
fn invalid_fields_are_reported_on_the_argument_even_inside_a_path() {
    for (source, key, why) in [
        ("mark('circle',at=-0.1)", "at", "between 0 and 1"),
        ("mark('circle',at=1.000000001)", "at", "between 0 and 1"),
        ("mark('circle',at='50%')", "at", "number"),
        ("mark('circle',distance='12px')", "distance", "number"),
        ("mark('circle',distance=-1)", "distance", "negative"),
        ("mark('circle',at=0,distance=0)", "distance", "at"),
        ("mark('bar',at=0) | with(at=1,distance=2)", "distance", "at"),
        ("mark('circle',at=0.5,length=-2)", "length", "negative"),
        ("mark('circle',at=0.5,scale=0)", "scale", "positive"),
        ("mark('circle',at=0.5,width=Inf)", "width", "finite"),
        (
            "mark('circle',at=0.5,line_width=-1)",
            "line_width",
            "negative",
        ),
        ("mark('circle',at=0.5,reversed=1)", "reversed", "boolean"),
        ("mark('circle',at=0.5,flip='true')", "flip", "boolean"),
        ("mark('circle',at=0.5,stroke='warm@0.5')", "stroke", "color"),
        ("mark('circle',at=0.5,fill=[1,0,0,1.1])", "fill", "between"),
        ("mark('circle',at=0.5,shorten=true)", "shorten", "text"),
        ("mark('circle',at=0.5,shorten='both')", "shorten", "end"),
        ("mark('bar',at=0.5) | with(dash=[1,2])", "dash", "mark"),
        ("mark('bar',at=0.5,at=0.8)", "at", "Duplicate"),
        (
            "draw line([0,0],[40,0], mark=mark('bar',at=1,slant='x'));",
            "slant",
            "number",
        ),
        (
            "each [] as @x { draw line([0,0],[1,0], mark=mark('bar',widht=8)); }",
            "widht",
            "width",
        ),
    ] {
        let src = format!("'中'; {source}");
        let d = &execute(&src).expect_err(&src)[0];
        assert!(d.msg.contains(why), "{src}: {d}");
        assert_eq!(
            d.col as usize,
            src[..src.rfind(key).unwrap()].chars().count() + 1,
            "{src}: {d}"
        );
    }
}

#[test]
fn path_marks_and_chart_shapes_cannot_be_interchanged() {
    for (value, why) in [
        ("'50%:circle'", "mark("),
        ("'Diamond'", "mark("),
        ("[mark('bar',at=0), 'circle']", "mark("),
        ("[tip('Bar')]", "mark("),
        ("[['kind','mark'],['at',0]]", "shape"),
        ("[['kind','mark'],['shape','bar']]", "distance"),
        (
            "[['kind','mark'],['shape','bar'],['at',0],['at',1]]",
            "Duplicate",
        ),
        (
            "[['kind','mark'],['shape','bar'],['at',0],['items',[]]]",
            "items",
        ),
        (
            "[['kind','mark'],['shape','bar'],['at',0],['distance',1]]",
            "distance",
        ),
    ] {
        let src = format!("draw line([0,0],[40,0], mark={value});");
        let d = &compile(&src).expect_err(&src)[0];
        assert!(d.msg.contains(why), "{src}: {d}");
        assert_eq!(d.col as usize, src.find("mark=").unwrap() + 1, "{d}");
    }
    for src in [
        "mark('circle')",
        "mark('50%:circle')",
        "options(mark='50%:circle')",
        "draw line([0,0],[40,0]) | mark('50%:circle');",
        "draw [['kind','line'],['points',[[0,0],[10,0]]],['mark','50%:circle']];",
        "draw line([0,0],[40,0], style=options(mark='Diamond'));",
        "draw mark('circle',at=0.5);",
        "mark('bar',at=0) | offset([0,1])",
        "draw line([0,0],[40,0],arrow=mark('stealth',at=1));",
        "draw circle([0,0],3, mark=mark('circle',at=0.5));",
        "[['kind','mark'],['shape','bar'],['at',2]] | with(at=0.5)",
        "draw [['kind','line'],['points',[[0,0],[10,0]]],['items',[['mark',mark('bar',at=0.5)]]]];",
    ] {
        execute(src).expect_err(src);
    }
}

#[test]
fn a_chart_points_to_the_shape_name_and_a_path_points_to_the_bad_array_item() {
    let chart = "draw chart([0,0],[80,80]) | scatter(x=[1,2], y=[3,4],
        mark=mark('bar',at=0));";
    let d = &compile(chart).unwrap_err()[0];
    assert!(d.msg.contains("mark='Diamond'"), "{d}");
    assert_eq!((d.line, d.col), (2, 9));

    for invalid in [
        "'Diamond'",
        "[['kind','mark'],['shape','bar'],['at',-1]]",
        "mark('circle',distance=21)",
        "mark('circle',at=0,shorten='start')",
    ] {
        let source = format!(
            "mark('bar', at=0.1, shorten='start') as @one;
             draw line([0,0],[20,0], mark=[@one,{invalid}]);"
        );
        let d = &compile(&source).expect_err(&source)[0];
        assert!(d.msg.contains("`mark` item 2"), "{source}: {d}");
        assert_eq!(d.line, 2);
    }
}

#[test]
fn the_receiving_path_reports_geometry_errors_at_its_mark_field() {
    for (source, site) in [
        (
            "draw line([0,0],[20,0],\n  mark=mark('circle', distance=21));",
            (2, 3),
        ),
        (
            "mark('circle', distance=21) as @dot;\ndraw line([0,0],[20,0])\n    | with(mark=@dot);",
            (3, 12),
        ),
        (
            "options(mark=mark('circle',distance=21)) as @s;\ndraw line([0,0],[20,0],\n  style=@s);",
            (3, 3),
        ),
    ] {
        let d = &compile(source).expect_err(source)[0];
        assert!(d.msg.contains("past the path's end"), "{source}: {d}");
        assert_eq!((d.line, d.col), site, "{source}: {d}");
    }
}

#[test]
fn repeated_mark_arrays_obey_drawing_limits() {
    let src = "mark('bar', at=0.5) as @tick;
        draw line([0,0],[10,0], mark=map(range(0,4097), i => @tick));";
    let d = &helixlang::parse::parse_subset(src).expect_err("oversized array")[0];
    assert!(d.msg.contains("4096"), "{d}");

    let src = "mark('bar', at=0.5) as @tick;
        options(mark=map(range(0,1024), i => @tick)) as @s;
        each range(0,65) as @y { draw line([0,@y],[10,@y], style=@s); }";
    let d = &helixlang::parse::parse_subset(src).expect_err("too many marks")[0];
    assert!(d.msg.contains("65536"), "{d}");

    let src = "mark('bar', at=0.5) as @tick;
        draw paths(map(range(0,65), i => line([0,@i],[10,@i])),
            mark=map(range(0,1024), i => @tick));";
    let d = &compile(src).expect_err("too many subpath marks")[0];
    assert!(d.msg.contains("65536"), "{d}");
}
