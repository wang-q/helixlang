//! `page` sets the picture frame and its horizontal limits. The frame
//! includes prior ink, and later drawings keep their original geometry.

use helixlang::{Figure, Item, compile, svg};

fn ok(src: &str) -> Figure {
    match compile(src) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

fn err(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.02
}

/// The frame, as the four numbers the SVG writes.
fn frame(src: &str) -> (f32, f32, f32, f32) {
    let fig = ok(src);
    let (w, h) = fig.size();
    (fig.bounds.min.x, fig.bounds.min.y, w, h)
}

fn same(got: (f32, f32, f32, f32), want: (f32, f32, f32, f32)) -> bool {
    close(got.0, want.0)
        && close(got.1, want.1)
        && close(got.2, want.2)
        && close(got.3, want.3)
}

#[test]
fn a_page_value_has_no_effect_until_applied() {
    let setup = "options(bbox=[[0,0],[30,20]]) as @paper;";
    let circle = "draw circle([50,10],5);";
    let apply = "page @paper;";
    assert_eq!(frame(&format!("{setup} {circle}")), frame(circle));
    assert_eq!(
        frame(&format!("{setup} {apply} {circle}")),
        (0., 0., 30., 20.)
    );
    assert_eq!(
        frame(&format!("{setup} {circle} {apply}")),
        (0., 0., 55.5, 20.)
    );

    let result = helixlang::execute("options(bbox=[[0,0],[4,2]], right=3)").unwrap();
    assert!(!result.has_drawing());
    assert!(result.result.is_some());
    assert!(
        helixlang::execute("page options(bbox=[[0,0],[4,2]]);")
            .unwrap()
            .has_drawing()
    );
}

#[test]
fn page_applies_the_last_option_per_key_and_preserves_other_sides() {
    let setup = "options(bbox=[[0,0],[4,2]]) as @base;
        (w => @base | with(bbox=[[0,0],[@w,30]], right=@w-2)) as @paper;";
    for use_page in [
        "page @paper(50) | with(left=2) | with(left=3);",
        "page options(left=3); page @paper(50);",
        "page (with(@paper(50), left=3));",
        "page { @paper(50) | with(left=3) };",
        "page @paper(50); each [2,3] as @x { page options(left=@x); }",
    ] {
        assert_eq!(
            frame(&format!("{setup} {use_page}")),
            (3., 0., 45., 30.),
            "{use_page}"
        );
    }
    let errors = compile("page options(left=30);\npage options(bbox=[[0,0],[30,20]]);")
        .unwrap_err();
    assert_eq!(errors[0].line, 1);
    assert!(errors[0].msg.contains("removes the whole figure"));
}

#[test]
fn page_resolves_deferred_corners_without_moving_ink() {
    let fig = ok("options(bbox=['p',beside('p','above right')]) as @paper;
        page @paper | with(left=12, right=50);
        draw point([1,2],'p');
        draw circle(anchor('ink','east'),2);");
    assert_eq!(fig.size(), (38., 60.));
    assert!(
        matches!(fig.items.as_slice(), [Item::Circle {center,..}] if center.x == 61. && center.y == 32.)
    );
}

#[test]
fn page_limits_follow_the_same_numeric_rules_as_corner_coordinates() {
    for option in ["left=1e-60", "right=-1e-60", "bbox=[[1e-60,0],[10,20]]"] {
        let msg = err(&format!("page options({option});"));
        assert!(msg.contains("drawable range"), "{option}: {msg}");
    }
    assert_eq!(
        frame("page options(bbox=[[-30,0],[10,8]], left=-20, right=-5);"),
        (-20., 0., 15., 8.)
    );
}

#[test]
fn a_page_between_strokes_preserves_forward_path_lookups() {
    let fig = ok("draw circle(on_path('tail',0.5),1);
        draw line([0,0],[10,0]);
        page options(bbox=[[-5,-5],[30,10]]);
        draw line(turn([10,0]), name='tail');");
    assert!(
        matches!(fig.items[0], Item::Circle { center, .. } if center.x == 15. && center.y == 0.)
    );
}

#[test]
fn a_host_page_changes_neither_layer_splits_nor_item_origins() {
    use helixlang::{Font, Var, Vars, compile_with_source_map, execute};
    let paper = execute("options(bbox=[[0,0],[100,50]], left=5)")
        .unwrap()
        .result
        .unwrap();
    let vars = Vars::from([("paper".into(), Var::from(paper))]);
    let mapped = compile_with_source_map(
        "page @paper;\nlayer 0;\ndraw circle([10,10],4);\nlayer 1;\npage options(right=95);\ndraw circle([90,10],4);\n@paper:left",
        &vars, Font::builtin(),
    ).unwrap();
    assert_eq!(mapped.figure().size(), (90., 50.));
    assert_eq!(mapped.figure().splits, [1]);
    assert_eq!(
        mapped.origins().iter().map(|s| s.line).collect::<Vec<_>>(),
        [3, 6]
    );
    assert_eq!(
        mapped.execution().result,
        Some(helixlang::expr::Value::Int(5))
    );
}

#[test]
fn page_rejects_malformed_values_and_inapplicable_options() {
    for source in [
        "page [[0,0],[20,20]];",
        "page circle([0,0],3);",
        "page options(style=options(left=5));",
        "page options(bbox=[[0,0],[20,20]], clip='w');",
        "page options(bbox=[relative([0,0]),[1,1]]);",
        "page options(bbox=[[0,0]]) | with(bbox=[[0,0],[1,1]]);",
        "page options(bbox=[[0,0],[1,1]], right=1e80);",
        "page options(left=1, spacing=1);",
        "page [['kind','options'],['bbox',[[0,0]]]];",
        "page [['kind','options'],['left',1],['left',2]];",
        "draw group() { page options(left=0, bbox=[[0,0],[20,10]]); }",
        "draw circle([0,0],5, bbox=[[0,0],[20,20]]);",
        "draw group([], style=options(bbox=[[0,0],[4,8]]));",
        "each [1,2] as @i { page options(bbox=[[0,0],[@i,@i]]); }",
    ] {
        assert!(compile(source).is_err(), "{source}");
    }
}

#[test]
fn only_the_four_directives_are_reserved_in_mixed_programs() {
    assert_eq!(
        helixlang::STATEMENTS.as_slice(),
        ["draw", "each", "layer", "page"]
    );
    for statement in [
        "bbox [[0,0],[30,20]];",
        "trim options(left=0);",
        "trim @paper;",
    ] {
        let head = statement.split_whitespace().next().unwrap();
        for source in [
            statement.to_string(),
            format!("each [] as @v {{ {statement} }}"),
        ] {
            let message = err(&source);
            assert!(
                message.contains(&format!("Unknown statement `{head}`")),
                "{source}: {message}"
            );
        }
    }
    let run = helixlang::execute(
        "str:trim ('  a ') as @a;
        with(options(), bbox=[[0,0],[5,3]]) as @page;
        page @page;
        (trim => @trim) as @id;
        fmt('%()%()',@id(@a),' b ' | str:trim())",
    )
    .unwrap();
    assert_eq!(run.result, Some(helixlang::expr::Value::Text("ab".into())));
}

#[test]
fn bbox_keeps_the_box_it_wrote() {
    // TikZ's first example: the picture is one unit square while the line runs
    // from 1 to 4 across it.
    let got =
        frame("page options(bbox=[[0, 0],[120, 80]]);\ndraw line([0, 0],[240, 80]);");
    assert!(same(got, (0.0, 0.0, 120.0, 80.0)), "{got:?}");
}

#[test]
fn bbox_takes_in_what_was_drawn_before() {
    // The box is not made smaller by what already happened: the rectangle's ink
    // reaches half a line width outside its corners, and that half counts.
    let got =
        frame("draw rect([10, 10],[50, 40]);\npage options(bbox=[[20, 20],[80, 60]]);");
    assert!(same(got, (9.5, 9.5, 70.5, 50.5)), "{got:?}");
}

#[test]
fn everything_after_a_bbox_is_drawn_but_not_counted() {
    let fig = ok("page options(bbox=[[0, 0],[60, 60]]);\ndraw circle([200, 60],30);");
    assert_eq!(fig.items.len(), 1, "圆还在图里");
    assert!(same(
        frame("page options(bbox=[[0, 0],[60, 60]]);\ndraw circle([200, 60],30);"),
        (0.0, 0.0, 60.0, 60.0)
    ));
}

#[test]
fn bbox_draws_nothing() {
    let fig = ok("page options(bbox=[[0, 0],[120, 80]]);");
    assert!(fig.items.is_empty(), "图的框不是一条图元");
    assert!(same(
        frame("page options(bbox=[[0, 0],[120, 80]]);"),
        (0.0, 0.0, 120.0, 80.0)
    ));
}

#[test]
fn bbox_is_written_into_the_view_box() {
    let svg = svg::to_svg(&ok(
        "page options(bbox=[[0, 0],[120, 80]]);\ndraw line([0, 0],[240, 0]);",
    ));
    assert!(
        svg.starts_with(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 -80 120 80\""
        ),
        "{svg}"
    );
}

#[test]
fn a_second_bbox_is_refused() {
    // PGF clears the flag at the end of the path that says it, so nothing after
    // that point is counted — a second `bbox` has nothing left to measure.
    let msg = err(
        "page options(bbox=[[0, 0],[60, 60]]);\npage options(bbox=[[0, 0],[90, 90]]);",
    );
    assert!(msg.contains("already set by the earlier `bbox`"), "{msg}");
}

#[test]
fn bbox_inside_a_group_is_refused() {
    let msg = err("draw group() {\n  page options(bbox=[[0, 0],[60, 60]]);\n}");
    assert!(msg.contains("`page` is only allowed at top level"), "{msg}");
}

#[test]
fn bbox_wants_two_corners_and_no_keys() {
    let msg = err("page options(bbox=[[0, 0]]);");
    assert!(msg.contains("requires two corner coordinates"), "{msg}");
    let msg = err("page options(bbox=[[0, 0],[60, 60]], name='page');");
    assert!(msg.contains("`page` accepts only"), "{msg}");
}

#[test]
fn trim_cuts_the_left_edge() {
    // The manual's grid: drawn from -1 to 3, the left of x=0 dropped.
    let got = frame("draw grid([-60, -60],[180, 120],60);\npage options(left=0);");
    assert!(same(got, (0.0, -60.5, 180.5, 181.0)), "{got:?}");
}

#[test]
fn trim_cuts_both_edges() {
    let got =
        frame("draw grid([-60, -60],[180, 120],60);\npage options(left=0, right=120);");
    assert!(same(got, (0.0, -60.5, 120.0, 181.0)), "{got:?}");
}

#[test]
fn trim_sits_on_top_of_a_bbox() {
    let got = frame(
        "page options(bbox=[[0, 0],[200, 100]]);\npage options(left=40, right=160);",
    );
    assert!(same(got, (40.0, 0.0, 120.0, 100.0)), "{got:?}");
}

#[test]
fn a_later_trim_wins_on_the_side_it_writes() {
    let got = frame(
        "page options(bbox=[[0, 0],[200, 100]]);\npage options(left=10, right=90);\npage options(right=80);",
    );
    assert!(same(got, (10.0, 0.0, 70.0, 100.0)), "{got:?}");
}

#[test]
fn a_trim_that_leaves_nothing_is_refused() {
    let msg = err("draw circle([0, 0],20);\npage options(left=100);");
    assert!(msg.contains("removes the whole figure"), "{msg}");
    let msg =
        err("page options(bbox=[[0, 0],[100, 100]]);\npage options(left=80, right=20);");
    assert!(msg.contains("removes the whole figure"), "{msg}");
    let msg =
        err("page options(bbox=[[0, 0],[100, 100]]);\npage options(left=50, right=50);");
    assert!(
        msg.contains("removes the whole figure"),
        "零宽的纸张也要拒绝：{msg}"
    );
}

#[test]
fn page_checks_side_types_and_requires_a_page_option() {
    let msg = err("draw circle([0, 0],20);\npage options(left='abc');");
    assert!(msg.contains("`left` requires a number"), "{msg}");
    let msg = err("draw circle([0, 0],20);\npage options();");
    assert!(
        msg.contains("`page` requires `bbox`, `left` or `right`"),
        "{msg}"
    );
    let msg = err("draw circle([0, 0],20);\npage options(width=10);");
    assert!(
        msg.contains("`page` accepts only `bbox`, `left` and `right`"),
        "{msg}"
    );
}

#[test]
fn trim_inside_a_group_is_refused() {
    let msg = err("draw circle([0, 0],20);\ndraw group() {\n  page options(left=0);\n}");
    assert!(msg.contains("`page` is only allowed at top level"), "{msg}");
}

#[test]
fn a_frame_smaller_than_its_ink_leaves_the_ink_alone() {
    // A smaller page still retains the complete stroke.
    let fig = ok("page options(bbox=[[0, 0],[120, 80]]);\ndraw line([0, 0],[240, 80]);");
    let Some(Item::Line { pts, .. }) = fig.items.first() else {
        panic!("图里应该有一条线");
    };
    assert_eq!(pts.len(), 2);
    assert!(close(pts[1].x, 240.0), "线仍画到 240");
}

#[test]
fn invalid_ink_keeps_the_following_trim_diagnostic() {
    let errors = compile(
        "page options(left=100);
draw circle([0,0],4);
draw circle([0,0],4,width='bogus');",
    )
    .unwrap_err();
    assert_eq!(errors.len(), 2);
    assert!(errors[0].msg.contains("width='bogus'"));
    assert!(errors[1].msg.contains("right edge (4.5)"));
}
