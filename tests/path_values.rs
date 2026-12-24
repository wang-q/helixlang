//! Coordinates, path steps and region references survive binding and reuse.

use helixlang::{compile, execute, svg::to_svg};

fn svg(src: &str) -> String {
    to_svg(&compile(src).unwrap_or_else(|d| panic!("{src}: {d:?}")))
}

fn path(expr: &str, direct: &str) {
    let expected = svg(direct);
    assert!(
        !execute(expr)
            .unwrap_or_else(|d| panic!("{expr}: {d:?}"))
            .has_drawing()
    );
    for source in [
        format!("draw {expr};"),
        format!("{expr} as @path; draw @path;"),
    ] {
        assert_eq!(svg(&source), expected, "{source}");
    }
}

#[test]
fn point_lists_steps_and_decorations() {
    for (expr, direct) in [
        (
            "[0,0] | line(hv([20,8]),vh([40,0])) | line_join('round') | width(2) | arrow('end') | tips()",
            "draw line([0,0],hv([20,8]),vh([40,0])) | line_join('round') | width(2) | arrow('end') | tips();",
        ),
        (
            "[[0,0],sine([20,10]),cosine([40,0])] | line() | close() | fill('track')",
            "draw line([0,0],sine([20,10]),cosine([40,0])) | close() | fill('track');",
        ),
        (
            "line([0,0],[[20,8],[40,0]],advance([8,6]),relative([10,0])) | stroke('warm')",
            "draw line([0,0],[20,8],[40,0],advance([8,6]),relative([10,0])) | stroke('warm');",
        ),
        (
            "[0,0] | line([100,0]) | decorate(options() | wave() | amplitude(4) | segment_length(10))",
            "draw line([0,0],[100,0]) | decorate(options() | wave() | amplitude(4) | segment_length(10));",
        ),
        (
            "[0,0] | line([100,0]) | mark('0.5:Circle[length=8,width=8]')",
            "draw line([0,0],[100,0]) | mark('0.5:Circle[length=8,width=8]');",
        ),
        (
            "[0,0] | curve([2,10],[20,15],[40,0]) | width(2)",
            "draw curve([0,0],[2,10],[20,15],[40,0]) | width(2);",
        ),
        (
            "spline([[0,0],[10,12],[22,0]]) | close() | via('hobby')",
            "draw spline([0,0],[10,12],[22,0]) | close() | via('hobby');",
        ),
        (
            "'M0 0 L40 8 Z' | svg() | stroke('accent')",
            "draw svg('M0 0 L40 8 Z') | stroke('accent');",
        ),
    ] {
        path(expr, direct);
    }
}

#[test]
fn pairs_arcs_and_sectors() {
    for (expr, direct) in [
        (
            "[0,0] | bend([90,8]) | angle(30) | looseness(1.3) | arrow('end')",
            "draw bend([0,0],[90,8]) | angle(30) | looseness(1.3) | arrow('end');",
        ),
        (
            "[0,0] | bend([90,8]) | out(70) | in(140) | inloose(1.2) | outloose(1.5) | mindist(10)",
            "draw bend([0,0],[90,8]) | out(70) | in(140) | inloose(1.2) | outloose(1.5) | mindist(10);",
        ),
        (
            "[0,0] | parabola([90,0]) | height(30) | bendpos(0.4)",
            "draw parabola([0,0],[90,0]) | height(30) | bendpos(0.4);",
        ),
        (
            "[0,0] | parabola([90,0]) | apex([30,40])",
            "draw parabola([0,0],[90,0]) | apex([30,40]);",
        ),
        (
            "[0,0] | brace([90,8]) | amplitude(-8) | aspect(0.66)",
            "draw brace([0,0],[90,8]) | amplitude(-8) | aspect(0.66);",
        ),
        (
            "[20,10] | arc() | r(30) | from(45) | to(170)",
            "draw arc([20,10]) | r(30) | from(45) | to(170);",
        ),
        (
            "wedge() | at([10,8]) | inner(10) | outer(30) | from(0) | to(270) | fill('accent')",
            "draw wedge([10,8]) | inner(10) | outer(30) | from(0) | to(270) | fill('accent');",
        ),
        (
            "[0,0] | grid([80,60],[20,10]) | stroke('track')",
            "draw grid([0,0],[80,60],[20,10]) | stroke('track');",
        ),
        (
            "grid([0,0],[80,60]) | step(20)",
            "draw grid([0,0],[80,60],20);",
        ),
    ] {
        path(expr, direct);
    }
}

#[test]
fn named_intersections_and_boolean_operations_resolve_when_drawn() {
    let direct = "draw circle([0,0],30) | name('a'); draw circle([36,0],30) | name('b');
        draw meet('a','b') | take_side('above') | name('ab');
        draw boolean('intersection','a','b') | fill('track');
        draw text('ab','X') | bg('bg');";
    let new = "meet('a','b') | take_side('above') as @top;
        boolean('intersection','a','b') | fill('track') as @overlap;
        draw circle([0,0],30) | name('a');
        draw circle([36,0],30) | name('b');
        draw @top | name('ab');
        draw @overlap;
        draw text('ab','X') | bg();";
    assert_eq!(svg(new), svg(direct));
}

#[test]
fn a_malformed_path_reports_its_own_constraint() {
    for (expr, reason) in [
        ("line([0,0])", "at least two"),
        ("line(hv([0,0]),[8,9])", "preceding"),
        ("line([0,0],vh(hv([8,9])))", "hv"),
        ("curve([0,0],[1,1],[2,3])", "four"),
        ("spline([0,0],[1,1]) | wave(4)", "chord"),
        ("bend([0,0],[1,1]) | angle(30) | out(10)", "both"),
        ("bend([0,0],[1,1]) | mindist(-1)", "negative"),
        ("brace([0,0],[1,1]) | amplitude(0)", "zero"),
        ("parabola([0,0],[1,1]) | apex([1,2]) | height(1)", "apex"),
        ("arc() | r(20)", "from"),
        ("arc() | r(0) | from(0) | to(20)", "positive"),
        (
            "wedge([0,0]) | inner(5) | outer(4) | from(0) | to(45)",
            "smaller",
        ),
        ("grid([0,0],[1,1])", "step"),
        ("svg('M 1')", "SVG path"),
        ("meet('','b') | name('p')", "nonempty"),
        ("boolean('typo','a','b')", "typo"),
        ("vh([0,0])", "line"),
    ] {
        let errors = execute(&format!("draw {expr};")).expect_err(expr);
        assert!(errors[0].msg.contains(reason), "{expr}: {errors:?}");
    }
}

#[test]
fn reused_arrays_are_counted_before_collecting_path_points() {
    // Repeating a cheap reference can otherwise allocate the expanded path
    // before the expression engine can charge for the returned record.
    let many = vec!["@p"; 1000].join(",");
    for points in ["@v", "hv(@v)"] {
        let src = format!(
            "map(range(1001),x=>[@x,0]) as @v; {points} as @p; line([0,0],{many})"
        );
        let error = &execute(&src).unwrap_err()[0];
        assert!(error.msg.contains("point limit"), "{error}");
    }
}
