//! The binary and external HXS source must provide the same line operations.
use helixlang::{
    Font, Vars, WorkProfile, compile_files, execute, execute_with_profile, expr::Value,
    svg,
};

fn program(body: &str) -> String {
    format!("import('plot.hxs') as @plot;\n{body}")
}

#[test]
fn validity_runs_keep_zeroes_duplicates_and_whole_rows() {
    for (rows, expected) in [
        ("null", "null"),
        ("[]", "[]"),
        ("[null,null]", "[]"),
        ("[0]", "[[0]]"),
        ("[1,1,null,1]", "[[1,1],[1]]"),
        ("[null,2,0,null,null,5,null]", "[[2,0],[5]]"),
        ("[[0,1],null,[1,1],[2,3]]", "[[[0,1]],[[1,1],[2,3]]]"),
    ] {
        let src = program(&format!("@plot:data:runs({rows},r=>not is_null(@r))"));
        assert_eq!(
            execute(&src).unwrap().result,
            execute(expected).unwrap().result,
            "{rows}"
        );
    }
    let src = program("@plot:data:runs([1,2,0,3],r=>@r)");
    assert_eq!(
        execute(&src).unwrap().result,
        execute("[[1,2],[3]]").unwrap().result
    );
}

#[test]
fn predicate_is_evaluated_once_per_row_with_each_original_index() {
    let mut profile = WorkProfile::default();
    let src = program("@plot:data:runs(range(0,100),r=>\n    abs(@r)>49) | count()");
    let out =
        execute_with_profile(&src, &Vars::new(), Font::builtin(), &mut profile).unwrap();
    assert_eq!(out.result, Some(Value::Int(1)));
    assert_eq!(
        profile
            .sites
            .iter()
            .find(|((_, line, col), _)| *line == 3 && *col == 5)
            .unwrap()
            .1
            .visits,
        100
    );
    let src = program("@plot:data:runs([1,2,'bad',4],r=>abs(@r)>0)");
    let ds = compile_files(
        "main.hxs",
        &[("main.hxs".into(), src)].into(),
        &Vars::new(),
        Font::builtin(),
    )
    .unwrap_err();
    assert!(ds[0].diag.msg.contains("item 3"), "{ds:?}");
    assert!(execute(&program("@plot:data:runs(3,r=>true)")).is_err());
}

#[test]
fn a_relative_file_can_coexist_with_the_embedded_line_library() {
    let src = program(
        "import('./lines.hxs') as @own;\n@plot:data:runs([1,2,0,3],@own) as [@a,@b];\ndraw chart([0,0],[80,60]) | line(x=@a,y=@a) | line(x=@b,y=@b);",
    );
    let files = [
        ("main.hxs".into(), src),
        ("lines.hxs".into(), "r=>@r>0".into()),
    ]
    .into();
    let mapped =
        compile_files("main.hxs", &files, &Vars::new(), Font::builtin()).unwrap();
    assert_eq!(
        svg::to_svg(mapped.figure()),
        svg::to_svg(
            &helixlang::compile(
                "draw chart([0,0],[80,60]) | line(x=[1,2],y=[1,2]) | line(x=[3],y=[3]);"
            )
            .unwrap()
        )
    );
}

fn trail(points: &str, widths: &str) -> helixlang::Figure {
    helixlang::compile(&program(&format!(
        "draw @plot:geom:trail({points},{widths},'accent');"
    )))
    .unwrap()
}

#[test]
fn width_is_perpendicular_to_the_segment_and_caps_have_half_width() {
    use helixlang::{Item, P};
    for (points, widths) in [("[[0,0],[3,4]]", "[2,6]"), ("[[3,4],[0,0]]", "[6,2]")] {
        let fig = trail(points, widths);
        assert_eq!(fig.items.len(), 3);
        let Item::Line {
            pts, closed: true, ..
        } = &fig.items[0]
        else {
            panic!()
        };
        assert_eq!(pts.len(), 4);
        for (x, y) in [(-0.8, 0.6), (0.6, 5.8), (5.4, 2.2), (0.8, -0.6)] {
            assert!(
                pts.iter()
                    .any(|p| (p.x - x).abs() < 0.001 && (p.y - y).abs() < 0.001),
                "{pts:?}"
            );
        }
        for (p, radius) in [(P::new(0., 0.), 1.), (P::new(3., 4.), 3.)] {
            assert!(fig.items.iter().any(
                |it| matches!(it,Item::Circle{center,r,..} if *center==p && *r==radius)
            ));
        }
    }
    let fig = trail("[[2,1],[2,7],[2,7],[7,7]]", "[0,4,2,6]");
    assert_eq!(fig.items.len(), 5);
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!()
    };
    assert!(pts.contains(&P::new(0., 7.)) && pts.contains(&P::new(4., 7.)));
    assert_eq!(pts.iter().filter(|p| p.y == 1. && p.x == 2.).count(), 2);
    assert!(trail("[[0,0],[1,2]]", "[0,0]").items.is_empty());
    assert!(trail("[]", "[]").items.is_empty());
    assert_eq!(trail("[[1,1]]", "[2]").items.len(), 1);
}

#[test]
fn invalid_widths_and_coordinates_fail_before_drawing_the_group() {
    for (points, widths, part) in [
        ("[[0,0],[1,1]]", "[1]", "equal lengths"),
        ("[[0,0],[1,1]]", "[1,-1]", "nonnegative_width"),
        ("[[0,0]]", "[null]", "nonnegative_width"),
        ("[[0,0]]", "[1/0]", "nonnegative_width"),
        ("[[1/0,0]]", "[0]", "finite_point"),
        ("[[0,1,2]]", "[1]", "2"),
    ] {
        let src = program(&format!("@plot:geom:trail({points},{widths},'warm')"));
        let files = [("main.hxs".into(), src)].into();
        let errors = compile_files("main.hxs", &files, &Vars::new(), Font::builtin())
            .unwrap_err();
        let d = &errors[0];
        assert_eq!(d.file, "std:geom/paths.hxs");
        assert!(
            d.diag.msg.contains(part) && d.diag.msg.contains("main.hxs:2:"),
            "{d}"
        );
        if widths == "[1,-1]" {
            assert!(d.diag.msg.contains("item 2"), "{d}");
        }
    }
}

#[test]
fn label_centers_follow_the_input_order_and_fit_between_both_edges() {
    for (ys, want) in [
        ("[]", "[]"),
        ("null", "null"),
        ("[40]", "[40]"),
        ("[-4]", "[0]"),
        ("[30,3,13]", "[30,3,13]"),
        ("[30,1,1]", "[30,1,11]"),
        ("[35,35,35,35]", "[10,20,30,40]"),
        ("[35,0,35,20,35]", "[20,0,30,10,40]"),
    ] {
        let src = program(&format!("@plot:position:spread({ys},10,0,40)"));
        assert_eq!(
            execute(&src).unwrap().result,
            execute(want).unwrap().result,
            "{ys}"
        );
    }
    for args in [
        "[12,17,22],10,5,22",
        "[3],1,2,0",
        "[2,3],-1,0,4",
        "[1/0],1,0,3",
        "[null],10,0,40",
        "[0,1],0,0,100",
    ] {
        let src = program(&format!("@plot:position:spread({args})"));
        assert!(execute(&src).is_err(), "{args}");
    }
}

#[test]
fn spread_rejects_coincident_labels_after_rounding() {
    let src = program("@plot:position:spread([1e308,1e308],2,0,1e308)");
    assert!(execute(&src).is_err());
    let src = program("@plot:position:spread([1e308,1e308],10,0,30)");
    assert_eq!(
        execute(&src).unwrap().result,
        execute("[20,30]").unwrap().result
    );
}
