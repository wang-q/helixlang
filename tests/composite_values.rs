//! Drawing scopes and compound elements use the same expression values as shapes.

use helixlang::{Font, Vars, compile, compile_with_source_map, execute, svg::to_svg};

fn svg(src: &str) -> String {
    to_svg(&compile(src).unwrap_or_else(|d| panic!("{src}: {d:?}")))
}

#[test]
fn arrays_and_drawing_blocks_have_the_same_frame() {
    let expected = svg("draw group() | at([10,20]) | scale(2) {
        draw circle([0,0],4) | fill('warm');
        draw circle([30,0],4) | fill('warm');
    }");
    let items = "map([0,30], x => circle([@x,0],4) | fill('warm')) as @dots;";
    for source in [
        "draw group(@dots) | at([10,20]) | scale(2);",
        "draw group() | at([10,20]) | scale(2) { each @dots as @dot { draw @dot; } }",
        "group() | at([10,20]) as @frame; draw @frame | scale(2) { draw item(@dots,0); draw item(@dots,1); }",
        "draw { group(@dots) | at([10,20]) } | scale(2);",
    ] {
        assert_eq!(svg(&format!("{items}{source}")), expected, "{source}");
    }
    let expected = svg(
        "draw paths() | fill('accent') { draw rect([0,0],[20,20]); draw circle([20,20],10); }",
    );
    assert_eq!(
        svg("draw paths([rect([0,0],[20,20]),circle([20,20],10)]) | fill('accent');"),
        expected
    );
    assert_eq!(
        svg("[rect([0,0],[20,20]),circle([20,20],10)] as @parts;
             draw @parts | paths() | fill('accent');"),
        expected
    );
    assert_eq!(
        svg("draw paths() | sides(6) | r(12) | at([20,20]) | fill('accent');"),
        svg("draw paths() | sides(6) | r(12) | at([20,20]) | fill('accent') {}")
    );
}

#[test]
fn blocks_keep_bindings_local_and_map_group_items_to_draw() {
    let s = "group([\n circle([0,0],8) | fill('warm')\n]) as @dot;
        7 as @x;
        draw group() | at([10,0]) {
            9 as @x;
            each [1,2] as @i { draw @dot | at([@i * @x,0]); }
        }
        @x";
    let run = compile_with_source_map(s, &Vars::new(), Font::builtin()).unwrap();
    assert_eq!(run.execution().result, execute("7").unwrap().result);
    assert_eq!(
        to_svg(run.figure()),
        svg(
            "draw circle([19,0],8) | fill('warm'); draw circle([28,0],8) | fill('warm');"
        )
    );
    assert_eq!(run.origins().len(), 2);
    for (i, origin) in run.origins().iter().enumerate() {
        assert_eq!((origin.line, origin.each_copy), (7, Some(i + 1)));
        assert!(origin.usepic.is_none());
    }
}

#[test]
fn row_and_edges_keep_each_childs_own_settings() {
    assert_eq!(
        svg(
            "draw row([10,10],['A',text('B') | color('warm'),math('x') | size(20),'\\n','C']) | size(14) | gap(3);"
        ),
        svg("color(text('B'),'warm') as @highlight;
            size(math('x'),20) as @power;
            [text('A'),@highlight,@power,'\\n',text('C')] as @words;
            draw [10,10] | row(@words) | size(14) | gap(3);")
    );
    assert_eq!(
        svg(
            "draw edges([0,0],[[30,0],arm([20,30]) | angle(25) | stroke('warm') | arrow('end')]) | width(2) | stroke('accent');"
        ),
        svg(
             "draw line([0,0],[30,0]) | width(2) | stroke('accent');
             draw bend([0,0],[20,30]) | width(2) | angle(25) | stroke('warm') | arrow('end');"
        )
    );
}

#[test]
fn relative_arms_use_the_common_start() {
    assert_eq!(
        svg("draw edges([8,4],[advance([10,0]),arm(relative([0,10])) | angle(35)]);"),
        svg("draw line([8,4],[18,4]); draw bend([8,4],[8,14]) | angle(35);")
    );
}

#[test]
fn charts_trees_and_projection() {
    assert_eq!(
        svg("options() | x([0,1,2]) as @data;
            draw chart([10,20],[210,120])
                | x_axis(options() | ticks(options() | step(1)) | grid())
                | y_axis(options() | minimum(0) | maximum(10))
                | line(@data | y([1,5,4]) | stroke('accent'))
                | scatter(@data | y([4,6,3]) | mark('Diamond') | stroke('warm'));"),
        svg(
            "draw chart([10,20],[210,120]) | x_axis(options() | ticks(options() | step(1)) | grid()) | y_axis(options() | minimum(0) | maximum(10))
            | line(options() | x([0,1,2]) | y([1,5,4]) | stroke('accent'))
            | scatter(options() | x([0,1,2]) | y([4,6,3]) | mark('Diamond') | stroke('warm'));"
        )
    );
    assert_eq!(
        svg(
            "draw tree([20,90],'((Alpha,Beta),Gamma);') | name('t') | depth(220) | gap(40) | size(14);"
        ),
        svg("'((Alpha,Beta),Gamma);' as @newick;
             [20,90] | tree(@newick) | depth(220) | gap(40) as @tree;
             draw @tree | name('t') | size(14);")
    );
    assert_eq!(svg("draw project() | view([20,15,0])
                    | face(options() | p([0,0,0]) | p([30,0,0]) | p([0,30,0]) | fill('track'))
                    | point(options() | p([2,2,2]) | r(2) | fill('warm'))
                    | line(options() | p([0,0,0]) | p([0,0,50]) | width(2))
                    | text(options() | p([30,40,50]) | text('A') | color('accent'));"),
               svg( "options() | p([0,0,0]) as @origin;
                 project() | view([20,15,0]) as @view;
                 draw @view | face(@origin | p([30,0,0]) | p([0,30,0]) | fill('track'))
                   | point(options() | p([2,2,2]) | r(2) | fill('warm'))
                   | line(@origin | p([0,0,50]) | width(2))
                   | text(options() | p([30,40,50]) | text('A') | color('accent'));"));
}

#[test]
fn directives_accept_one_expression() {
    let new = "options() | stroke('warm') | width(2) as @edge;
        page options() | bbox([[0,0],[90,90]]);
        draw line([0,0],[90,90]) | style(@edge);
        page options() | left(10) | right(80);";
    let direct = "page options() | bbox([[0,0],[90,90]]) | left(10) | right(80);
        draw line([0,0],[90,90]) | stroke('warm') | width(2);";
    assert_eq!(svg(new), svg(direct));
}

#[test]
fn malformed_composites_and_bounds() {
    for (s, reason) in [
        ("draw circle([0,0],1) {}", "block"),
        ("draw group([]) {}", "both"),
        ("draw group();", "array"),
        ("draw paths() {}", "at least one"),
        ("draw group([true]);", "text"),
        ("draw row([0,0],[]);", "at least one"),
        ("draw row([0,0],[arm([2,3])]);", "piece"),
        ("draw edges([0,0],[]);", "at least one"),
        ("draw edges([0,0],[[1,1]]) | name('s');", "name"),
        ("draw usepic('missing');", "missing"),
        (
            "draw line([0,0],[1,1]) | style(circle([0,0],1));",
            "options",
        ),
        ("page options() | bbox([[1,2]]);", "two"),
        ("page options();", "left"),
        (
            "draw group(map(range(4097), i => circle([@i,0],1)));",
            "4096",
        ),
    ] {
        let d = execute(s).expect_err(s);
        assert!(d[0].msg.contains(reason), "{s}: {d:?}");
    }
    for blocks in [0, 1, 8, 15] {
        let nested = |n| {
            format!(
                "{}draw {}circle([0,0],1){};{}",
                "draw group() {".repeat(blocks),
                "group([".repeat(n),
                "])".repeat(n),
                "}".repeat(blocks),
            )
        };
        assert_eq!(execute(&nested(16 - blocks)).unwrap().figure.items.len(), 1);
        assert!(
            execute(&nested(17 - blocks)).unwrap_err()[0]
                .msg
                .contains("16")
        );
    }
}

#[test]
fn constructor_argument_types_are_checked_before_drawing() {
    for (src, expected) in [
        ("tree([0,0],12)", "text"),
        ("usepic(12)", "text"),
        ("usepic('')", "name"),
        ("edges([0,0],'x')", "array"),
        ("row([0,0],7)", "array"),
        ("arc(4) | at([1,2])", "point"),
        ("group() | at(3) | at([0,0])", "point"),
        ("parabola([0,0],[2,0]) | apex(1) | apex([1,1])", "point"),
    ] {
        let d = &execute(src).expect_err(src)[0];
        assert!(d.msg.contains(expected), "{src}: {d}");
    }
}

#[test]
fn text_and_math_without_a_position_are_reusable_options() {
    for f in ["text", "math"] {
        let short = format!("{f}('x') | color('warm')");
        let explicit = format!("options() | {f}('x') | color('warm')");
        assert_eq!(
            execute(&short).unwrap().result,
            execute(&explicit).unwrap().result
        );
        assert_eq!(
            svg(&format!("{short} as @p; draw row([0,0],[@p]);")),
            svg(&format!("draw row([0,0],[{explicit}]);"))
        );
        assert!(compile(&format!("draw {short};")).is_err());
    }
    for part in [
        "options()",
        "text('a') | math('b')",
        "text([1,2],'a')",
        "options() | math(2)",
    ] {
        assert!(
            compile(&format!("draw row([0,0],[{part}]);")).is_err(),
            "{part}"
        );
    }
}
