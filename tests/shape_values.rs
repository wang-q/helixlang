//! Shapes, labels and options cross the expression boundary as ordinary values.

use helixlang::{Item, Vars, compile, execute, execute_with, expr::Value, svg::to_svg};

fn svg(src: &str) -> String {
    to_svg(&compile(src).unwrap_or_else(|d| panic!("{src}: {d:?}")))
}

fn same(expr: &str, direct: &str) {
    let expected = svg(direct);
    let run = execute(expr).unwrap_or_else(|d| panic!("{expr}: {d:?}"));
    assert!(!run.has_drawing());
    let record = run.result.unwrap();
    for src in [
        format!("draw {expr};"),
        format!("{expr} as @g; draw @g;"),
        format!("each [{expr}] as @g {{ draw @g; }}"),
    ] {
        assert_eq!(svg(&src), expected, "{src}");
    }
    let input = Vars::from([("external".into(), record.into())]);
    let replay = execute_with("draw @external;", &input).unwrap();
    assert_eq!(to_svg(&replay.figure), expected, "{expr}");
}

#[test]
fn shape_values_replay_across_bindings_and_host_inputs() {
    for (expr, direct) in [
        (
            "[12,8] | circle(5) | stroke('warm') | width(2) | fill('track')",
            "draw circle([12,8],5) | stroke('warm') | width(2) | fill('track');",
        ),
        (
            "[12,8] | circle() | r(5) | fill(['accent','warm']) | opacity(0.5)",
            "draw circle([12,8],5) | fill(['accent','warm']) | opacity(0.5);",
        ),
        (
            "[0,0] | rect([60,30]) | corner(4) | fill('#00abff') | stroke('none')",
            "draw rect([0,0],[60,30]) | corner(4) | fill('#00abff') | stroke('none');",
        ),
        (
            "[30,20] | rect() | size([80,44]) | text('abc') | font(15) | color('accent') | anchor('west')",
            "draw rect([30,20]) | size([80,44]) | text('abc') | font(15) | color('accent') | anchor('west');",
        ),
        (
            "[20,10] | ellipse() | size([60,36]) | math('x') | stroke('warm')",
            "draw ellipse([20,10]) | size([60,36]) | math('x') | stroke('warm');",
        ),
        (
            "[20,10] | circle() | text('A') | inset(4) | minimum(32) | shadow()",
            "draw circle([20,10]) | text('A') | inset(4) | minimum(32) | shadow();",
        ),
        (
            "[20,10] | circle(32) | text('A') | split_node(text('B') | color('warm'))",
            "draw circle([20,10],32) | text('A') | split_node(text('B') | color('warm'));",
        ),
        (
            "point([5,6]) | name('p') | dot() | fill('warm')",
            "draw point([5,6],'p') | dot() | fill('warm');",
        ),
        (
            "[[1,2],[20,40],[40,6]] | rect() | fit() | pad(3)",
            "draw rect([[1,2],[20,40],[40,6]]) | fit() | pad(3);",
        ),
        (
            "[[1,2],[20,40]] | ellipse() | fit() | pad(3)",
            "draw ellipse([[1,2],[20,40]]) | fit() | pad(3);",
        ),
        (
            "[[1,2],[20,40]] | circle() | fit() | pad(3)",
            "draw circle([[1,2],[20,40]]) | fit() | pad(3);",
        ),
    ] {
        same(expr, direct);
    }
}

#[test]
fn inherited_node_options_reach_the_label_and_its_forward_anchors() {
    for kind in ["rect", "ellipse", "circle"] {
        let scene = format!(
            "draw line([0,0],anchor('badge','west'));
             draw {kind}([80,10]) | name('badge')"
        );
        let style = "options() | font(23) | inset(8) | color('warm') as @base;
                     options() | style(@base) | font(18) as @badge;";
        for (options, expected) in [
            (
                "text('node') | style(@badge)",
                "text('node') | font(18) | inset(8)",
            ),
            (
                "text('X') | style(@badge) | inset(3)",
                "text('X') | font(18) | inset(3)",
            ),
            (
                "style(@base) | math('y')",
                "math('y') | font(23) | inset(8)",
            ),
        ] {
            let source = format!("{style}\n{scene} | {options};");
            assert_eq!(
                svg(&source),
                svg(&format!("{scene} | {expected} | color('warm');")),
                "{source}"
            );
        }
    }
}

#[test]
fn the_shape_supplies_its_own_content() {
    for (modifier, name) in [
        ("text('A')", "text"),
        ("math('x')", "math"),
        ("split_node('A')", "split_node"),
    ] {
        let src = format!(
            "draw circle([0,0]) | text('B') | style(options()\n  | {modifier});"
        );
        let ds = execute(&src).expect_err(&src);
        assert!(
            ds[0]
                .msg
                .contains(&format!("`{name}` cannot be used inside `style`")),
            "{src}: {ds:?}"
        );
        assert_eq!((ds[0].line, ds[0].col), (2, 5));
    }
}

#[test]
fn fit_belongs_to_the_shape_that_supplies_its_points() {
    for expr in [
        "rect([0,0],[10,20])",
        "circle([0,0],12)",
        "ellipse([0,0]) | size([10,20])",
    ] {
        let src = format!("options() | fit() as @wrap;\ndraw {expr} | style(@wrap);");
        let ds = execute(&src).expect_err(&src);
        assert!(
            ds[0].msg.contains("`fit` cannot be used inside `style`"),
            "{src}: {ds:?}"
        );
    }
}

#[test]
fn text_and_math_use_the_existing_label_formatter_and_path_options() {
    for (expr, direct) in [
        (
            "text([0,0],-1.25) | fixed(2) | prefix('v') | pad(4) | face('mono')",
            "draw text([0,0],{-1.25}) | fixed(2) | prefix('v') | pad(4) | face('mono');",
        ),
        (
            "[10,10] | text(15.4) | decimals(0) | face('serif') | color('warm')",
            "draw text([10,10],15.4) | decimals(0) | face('serif') | color('warm');",
        ),
        (
            "math([10,10],'x^2') | bg() | inset(3) | anchor('center')",
            "draw math([10,10],'x^2') | bg('bg') | inset(3) | anchor('center');",
        ),
        (
            "[10,10] | math(1.5) | fixed(3) | size(14) | color('accent')",
            "draw math([10,10],1.5) | fixed(3) | size(14) | color('accent');",
        ),
    ] {
        same(expr, direct);
    }
    let route = "draw line([0,0],[90,30]) | name('s'); ";
    assert_eq!(
        svg(&format!(
            "{route}draw on_path('s',0.5) | text('hi') | sloped() | offset(3);"
        )),
        svg(&format!(
            "{route}draw text(on_path('s',0.5),'hi') | sloped() | offset(3);"
        ))
    );
}

#[test]
fn options_and_repeatable_annotations_keep_their_order() {
    let code = "['east',text('R') | color('accent')] as @label;
        draw circle([0,0],18)
            | pin(['west','L'])
            | label(@label)
            | label([90,'T'])
            | pin(['south',text('B') | pinedge(options() | stroke('warm'))]);";
    assert_eq!(
        svg(code),
        svg(
            "draw circle([0,0],18) | pin(['west','L']) | label(['east',text('R') | color('accent')]) | label([90,'T']) | pin(['south',text('B') | pinedge(options() | stroke('warm'))]);"
        )
    );
    same(
        "circle([0,0],5) | pattern('dots') | fill('warm') | fill('accent')",
        "draw circle([0,0],5) | fill('accent');",
    );
    same(
        "circle([0,0],5) | fill('warm') | pattern('dots')",
        "draw circle([0,0],5) | pattern('dots');",
    );
}

#[test]
fn array_valued_options_keep_their_argument_boundaries_in_host_records() {
    for (call, field, value) in [
        ("dash([4,2])", "dash", "[4,2]"),
        ("dash([4,2],1)", "dash", "[[4,2],1]"),
        ("dash('dashed',1)", "dash", "['dashed',1]"),
        ("double([1,0,0,1])", "double", "[1,0,0,1]"),
        ("double([1,0,0,1],2)", "double", "[[1,0,0,1],2]"),
        ("line_join('miter',2)", "join", "['miter',2]"),
        ("pattern('dots','warm')", "pattern", "['dots','warm']"),
        ("shading('axis',90)", "shading", "['axis',90]"),
        ("fading('east',30)", "fading", "['east',30]"),
        ("gap(16,8)", "gap", "[16,8]"),
        ("support(12,0.5)", "support", "[12,0.5]"),
    ] {
        let source = format!("options() | {call} as @s; @s:{field}");
        assert_eq!(
            execute(&source).unwrap().result,
            execute(value).unwrap().result,
            "{call}"
        );
    }
    let line = "['kind','line'],['points',[[0,0],[80,0]]]";
    same(
        &format!("[{line},['dash',[[4,2],1]],['double',[[1,0,0,1],2]]]"),
        "draw line([0,0],[80,0]) | dash([4,2],1) | double([1,0,0,1],2);",
    );
    for bad in ["['dash',[[4,2],'x']]", "['double',[[1,0,0,1],-1]]"] {
        let src = format!("draw [{line},{bad}];");
        assert!(compile(&src).is_err(), "{src}");
    }
}

#[test]
fn repeated_fields_use_one_order_in_external_records_and_pipelines() {
    let circle = "['kind','circle'],['at',[0,0]],['r',12]";
    let labels = format!("[{circle},['items',[['label','A'],['pin','B']]]]");
    let direct = "draw circle([0,0],12) | label('A') | pin('B') | label('C');";
    same(&format!("{labels} | label('C')"), direct);
    let record = execute(&labels).unwrap().result.unwrap();
    let input = Vars::from([("external".into(), record.into())]);
    let run = execute_with("draw @external | label('C');", &input).unwrap();
    assert_eq!(to_svg(&run.figure), svg(direct));

    let mixed = format!("[{circle},['label','A'],['items',[['pin','B']]]]");
    for source in [
        format!("draw {mixed};"),
        format!("{mixed} | label('C')"),
        format!("draw [{circle},['pin','B']];"),
        "draw [['kind','project'],['point',options() | p([0,0,0]) | r(2)]];".into(),
        "draw project() | point([['kind','options'],['p',[0,0,0]],['r',2]]);".into(),
        "draw [['kind','chart'],['a',[0,0]],['b',[100,50]],['line',options() | x([0,1]) | y([0,1])]];".into(),
    ] {
        let ds = execute(&source).expect_err(&source);
        assert!(ds[0].msg.contains("`items`"), "{source}: {ds:?}");
    }
}

#[test]
fn reusable_shapes_have_no_identity_until_drawn() {
    let source = "(g => @g | fill('track') | width(2)) as @theme;
        circle([0,0],14) | @theme() as @node;
        draw @node | name('a') | text('A');
        draw @node | offset([45,0]) | name('b') | text('B') | r(15);
        draw anchor('a','east') | point() | name('edge') | dot();
        [@node:kind,@node:at,@node:r,@node:width]";
    let run = execute(source).unwrap();
    assert_eq!(run.result, execute("['circle',[0,0],14,2]").unwrap().result);
    assert_eq!(
        to_svg(&run.figure),
        svg(
            "draw circle([0,0],14) | text('A') | fill('track') | width(2) | name('a');
        draw circle([45,0],15) | text('B') | fill('track') | width(2) | name('b');
        draw point(anchor('a','east'),'edge') | dot();"
        )
    );
    assert_eq!(
        svg("draw point([4,0],'p'); draw circle([0,0]) | through('p');"),
        svg("draw circle([0,0],4);")
    );
    let host = execute("rect([0,0]) | text('A') | size([40,20])").unwrap();
    assert!(host.figure.items.is_empty());
    assert!(matches!(host.result, Some(Value::List(_))));
}

#[test]
fn grouped_coordinates_and_host_calls_keep_their_meaning() {
    let src = "draw circle(([0,0]) | offset([1,2]),5);
        rect ([0,0]) ([12,12]);";
    assert!(execute(src).is_err());
    assert_eq!(
        svg(
            "draw circle(([0,0]) | offset([1,2]),5); draw rect(([0,0]),[12,12]);
          circle([2,3]) | r(4) as @c; draw @c; ellipse([0,0]) | size([30,20]);"
        ),
        svg("draw circle([1,2],5); draw rect([0,0],[12,12]); draw circle([2,3],4);")
    );
    let run = execute(
        "draw circle([0,0],2) | width(width('abc',12));
        [min(5,4),max(3,7),lower('A'),upper('b'),split('a,b',','),take([1,2],1)]",
    )
    .unwrap();
    assert_eq!(
        run.result,
        execute("[4,7,'a','B',['a','b'],[1]]").unwrap().result
    );
    assert!(matches!(run.figure.items.as_slice(), [Item::Circle { .. }]));
}

#[test]
fn bad_records_options_and_missing_geometry_are_diagnosed() {
    for (src, reason) in [
        ("draw circle([0,0]);", "requires"),
        ("draw circle([0,0],options());", "number"),
        ("draw circle([0,0]) | through(options());", "name"),
        ("draw circle([0,0],2) | through('a');", "both"),
        ("draw point([0,0]);", "name"),
        ("draw rect([1]);", "[x,y]"),
        ("draw circle([0,0],2) | fill('wram');", "warm"),
        ("draw circle([0,0],1) | name('');", "nonempty"),
        ("draw rect([0,0],[3,4]) | opacity(1.2);", "between"),
        ("draw text([1,1],'A') | opacity(0.2);", "opacity"),
        ("draw options() | stroke('warm');", "options"),
        (
            "draw [['kind','circle'],['at',[0,0]],['r',1],['r',2]];",
            "Duplicate",
        ),
        (
            "draw [['kind','rect'],['at',[0,0]],['no_such_key',1]];",
            "no_such_key",
        ),
        (
            "each [] as @i { draw circle([0,0],1) | stroke(); }",
            "Arity",
        ),
        (
            "each [] as @i { draw rect(@i) | fillx('warm'); }",
            "UnknownName",
        ),
    ] {
        let ds = execute(src).expect_err(src);
        assert!(ds[0].msg.contains(reason), "{src}: {ds:?}");
    }
    let ds = execute("draw circle([0,0],2)\n    | fill('wram');").unwrap_err();
    assert_eq!((ds[0].line, ds[0].col), (2, 7), "{ds:?}");
}

#[test]
fn host_records_with_conflicting_singletons_have_no_order_to_resolve_them() {
    let record =
        "[['kind','circle'],['at',[0,0]],['r',8],['pattern','dots'],['fill','warm']]";
    for src in [
        format!("draw {record};"),
        format!("{record} | fill('accent')"),
    ] {
        let failure = &execute(&src).expect_err(&src)[0];
        assert!(
            failure.msg.contains("fill") && failure.msg.contains("pattern"),
            "{failure}"
        );
    }
}

#[test]
fn a_fragment_can_be_reused_as_a_row_piece_lower_half_and_annotation() {
    let code = r#"
        text("B") | size(9) | face("serif") | cut("bold") as @word;
        math("x") | size(15) | color("warm") as @term;
        draw row([0,60],[@word,@term]);
        draw circle([0,0]) | text("A") | split_node(@word)
            | label(["east",@word]) | pin(@term) | label("C");
    "#;
    let fig = compile(code).unwrap();
    let mut words = vec![];
    let mut formulas = 0;
    for item in &fig.items {
        match item {
            Item::Text {
                text,
                size,
                face,
                cut,
                ..
            } if text == "B" => {
                words.push((*size, *face, *cut));
            }
            Item::Text { text, size, .. } if text == "C" => assert_eq!(*size, 12.),
            Item::Math { latex, size, .. } if latex == "x" => {
                formulas += 1;
                assert_eq!(*size, 15.);
            }
            _ => {}
        }
    }
    assert_eq!(
        words,
        vec![(9., helixlang::Face::Serif, helixlang::Cut::Bold); 3]
    );
    assert_eq!(formulas, 2);
    for bad in [
        "label(math('x') | cut('bold'))",
        "label(text([0,0],'A'))",
        "pin(['east',text('A') | math('x')])",
        "pin(options() | color('warm'))",
        "label(['east',math('x') | size(-1)])",
        "split_node(['east','A'])",
    ] {
        let src = format!("draw circle([0,0]) | text('x') | {bad};");
        assert!(compile(&src).is_err(), "{src}");
    }
}
