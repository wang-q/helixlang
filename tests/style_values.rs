//! A style is an options value. Its defaults travel with the drawing.

use helixlang::{
    Item, Vars, compile, execute, execute_with, parse::parse_subset, svg::to_svg,
};

fn svg(s: &str) -> String {
    to_svg(&compile(s).unwrap_or_else(|e| panic!("{s}: {e:?}")))
}

#[test]
fn explicit_width_wins_on_both_sides_of_style_but_functions_run_in_order() {
    let src = "
        options() | stroke('accent') | width(2) as @edge;
        (g => @g | stroke('accent') | width(2)) as @paint;
        draw line([0,0],[80,0]) | style(@edge);
        draw line([0,12],[80,12]) | width(4) | style(@edge);
        draw line([0,24],[80,24]) | style(@edge) | width(4);
        draw line([0,36],[80,36]) | width(4) | @paint();
        draw line([0,48],[80,48]) | @paint() | width(4);";
    let fig = compile(src).unwrap();
    let widths: Vec<_> = fig
        .items
        .iter()
        .map(|item| {
            let Item::Line { style, .. } = item else {
                panic!("{item:?}")
            };
            style.width
        })
        .collect();
    assert_eq!(widths, [2., 4., 4., 2., 4.]);
}

#[test]
fn options_and_styled_shapes_pass_through_host_bindings_and_functions() {
    let style =
        execute("options() | stroke('warm') | width(2) as @edge; @edge").unwrap();
    assert!(!style.has_drawing());
    assert_eq!(style.result.as_ref(), Some(&style.bindings()["edge"]));
    let vars = Vars::from([("edge".into(), style.result.unwrap().into())]);
    let result = execute_with(
        "(w => options() | style(@edge) | width(@w)) as @paint;
         [@paint(1),@paint(4)] as @styles;
         style(line([0,0],[30,0]), item(@styles,1))",
        &vars,
    )
    .unwrap();
    assert!(!result.has_drawing());
    let replay = Vars::from([("line".into(), result.result.unwrap().into())]);
    let actual = execute_with("draw @line; @line:style:width", &replay).unwrap();
    assert_eq!(actual.result, execute("4").unwrap().result);
    assert_eq!(
        to_svg(&actual.figure),
        svg("draw line([0,0],[30,0]) | stroke('warm') | width(4);")
    );
}

#[test]
fn captured_defaults_place_a_forward_reference_in_the_same_frame_as_its_target() {
    let source = "
        options() | at([30,0]) as @place;
        options() | style(@place) | scale(2) as @frame;
        draw circle('tip',3);
        options() | at([90,10]) as @place;
        draw group() | style(@frame) { draw point([5,0],'tip'); }
        draw group() | style(@place) { draw circle([5,0],4); }";
    assert_eq!(
        svg(source),
        svg("draw circle([40,0],3); draw circle([95,10],4);")
    );
}

#[test]
fn a_style_argument_must_be_an_options_value_even_without_draw() {
    for bad in [
        "'edge'",
        "null",
        "[]",
        "circle([0,0],1)",
        "[['kind','unknown']]",
    ] {
        let source = format!("line([0,0],[10,0]) | style({bad})");
        let d = &execute(&source).expect_err(&source)[0];
        assert!(d.msg.contains("options"), "{source}: {d}");
    }
    let bad = "[['kind','circle'],['at',[0,0]],['r',5],['style','old']]";
    let value = execute(bad).unwrap().result.unwrap();
    let input = Vars::from([("shape".into(), value.into())]);
    let d = &execute_with("draw @shape;", &input).unwrap_err()[0];
    assert!(d.msg.contains("options"), "{d}");
}

#[test]
fn retired_declarations_give_a_binding_hint_even_in_empty_loops() {
    assert!(!helixlang::STATEMENTS.contains(&"style"));
    for statement in [
        "style edge = options() | width(2);",
        "style old-name.v2 = options();",
    ] {
        for source in [
            statement.to_owned(),
            format!("each [] as @p {{ {statement} }}"),
        ] {
            let d = &parse_subset(&source).expect_err(&source)[0];
            assert!(
                d.msg.contains("as @") && d.msg.contains("style(@"),
                "{source}: {d}"
            );
        }
    }
    assert_eq!(
        execute("draw circle([0,0],2); (style => @style + 1)(4)")
            .unwrap()
            .result,
        execute("5").unwrap().result
    );
}

#[test]
fn the_suggested_style_binding_draws_a_visible_line() {
    let d = &parse_subset("style edge = options();").unwrap_err()[0];
    let mut examples = d.msg.split('`').skip(1).step_by(2);
    let binding = examples.next().unwrap();
    let modifier = examples.next().unwrap();
    let fig =
        compile(&format!("{binding} draw line([0,0],[10,0]) | {modifier};")).unwrap();
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("{d}");
    };
    assert!(style.stroke.is_some(), "{d}");
}

#[test]
fn bindings_in_each_are_local_and_can_select_different_defaults() {
    let source = "
        options() | stroke('warm') | width(2) as @edge;
        each [4,6] as @w {
            options() | style(@edge) | width(@w) as @edge;
            draw line([0,@w],[50,@w]) | style(@edge);
        }
        draw line([0,0],[50,0]) | style(@edge);";
    assert_eq!(
        svg(source),
        svg("
        draw line([0,4],[50,4]) | stroke('warm') | width(4);
        draw line([0,6],[50,6]) | stroke('warm') | width(6);
        draw line([0,0],[50,0]) | stroke('warm') | width(2);")
    );
}

#[test]
fn bound_defaults_report_the_style_call_that_applies_them() {
    let source = "options() | name('a') as @one;
        options() | style(@one) as @two;
        draw circle([0,0],4)
          | style(@two);";
    let d = &compile(source).unwrap_err()[0];
    assert!(
        d.msg.contains("`name` cannot be written inside `style`"),
        "{d}"
    );
    assert_eq!((d.line, d.col), (4, 13));
}

#[test]
fn styles_share_the_nesting_limit_for_option_values() {
    let chain = |n: usize| {
        format!(
            "options() | stroke('warm') as @s; {} draw line([0,0],[10,0]) | style(@s);",
            "options() | style(@s) as @s;".repeat(n - 1)
        )
    };
    assert_eq!(
        svg(&chain(16)),
        svg("draw line([0,0],[10,0]) | stroke('warm');")
    );
    let d = &compile(&chain(17)).unwrap_err()[0];
    assert!(d.msg.contains("options nested more than 16"), "{d}");
}
