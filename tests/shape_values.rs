//! Shapes, labels and options cross the expression boundary as ordinary values.

use helixlang::{Item, Vars, compile, execute, execute_with, expr::Value, svg::to_svg};

fn svg(src: &str) -> String {
    to_svg(&compile(src).unwrap_or_else(|d| panic!("{src}: {d:?}")))
}

fn same(expr: &str, old: &str) {
    let expected = svg(old);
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
fn shapes_take_points_and_share_layout_with_the_statement_form() {
    for (expr, old) in [
        (
            "circle([12,8],5) | stroke('warm') | width(2) | fill('track')",
            "circle [12,8] r=5 stroke=warm width=2 fill=track;",
        ),
        (
            "[12,8] | circle() | r(5) | fill(['accent','warm']) | opacity(0.5)",
            "circle [12,8] r=5 fill=['accent','warm'] opacity=0.5;",
        ),
        (
            "rect([0,0],[60,30]) | corner(4) | fill('#00abff') | stroke('none')",
            "rect [0,0] [60,30] corner=4 fill=#00abff stroke=none;",
        ),
        (
            "[30,20] | rect() | size([80,44]) | text('abc') | font(15) | color('accent') | anchor('west')",
            "rect [30,20] size=[80,44] text='abc' font=15 color=accent anchor=west;",
        ),
        (
            "ellipse([20,10]) | size([60,36]) | math('x') | stroke('warm')",
            "ellipse [20,10] size=[60,36] math='x' stroke=warm;",
        ),
        (
            "circle([20,10]) | text('A') | inset(4) | minimum(32) | shadow()",
            "circle [20,10] text='A' inset=4 min=32 shadow;",
        ),
        (
            "circle([20,10],32) | split_node() | text('A') | lower_text('B') | lowercolor('warm')",
            "circle [20,10] r=32 split text='A' lower='B' lowercolor=warm;",
        ),
        (
            "point([5,6]) | name('p') | dot() | fill('warm')",
            "point [5,6] name=p dot fill=warm;",
        ),
        (
            "rect([[1,2],[20,40],[40,6]]) | fit() | pad(3)",
            "rect fit [1,2] [20,40] [40,6] pad=3;",
        ),
        (
            "ellipse([[1,2],[20,40]]) | fit() | pad(3)",
            "ellipse fit [1,2] [20,40] pad=3;",
        ),
        (
            "circle([[1,2],[20,40]]) | fit() | pad(3)",
            "circle fit [1,2] [20,40] pad=3;",
        ),
    ] {
        same(expr, old);
    }
}

#[test]
fn text_and_math_use_the_existing_label_formatter_and_path_options() {
    for (expr, old) in [
        (
            "text([0,0],-1.25) | fixed(2) | prefix('v') | pad(4) | mono()",
            "text [0,0] {-1.25} fixed=2 prefix='v' pad=4 mono;",
        ),
        (
            "text([10,10],15.4) | decimals(0) | face('serif') | color('warm')",
            "text [10,10] 15.4 decimals=0 face=serif color=warm;",
        ),
        (
            "math([10,10],'x^2') | display() | bg() | inset(3) | anchor('center')",
            "math [10,10] 'x^2' display bg=bg inset=3 anchor=center;",
        ),
        (
            "math([10,10],1.5) | fixed(3) | size(14) | color('accent')",
            "math [10,10] 1.5 fixed=3 size=14 color=accent;",
        ),
    ] {
        same(expr, old);
    }
    let route = "line [0,0] [90,30] name=s; ";
    assert_eq!(
        svg(&format!(
            "{route}draw on_path('s',0.5) | text('hi') | sloped() | above(3);"
        )),
        svg(&format!(
            "{route}text on_path('s',0.5) 'hi' sloped above=3;"
        ))
    );
}

#[test]
fn options_and_repeatable_annotations_keep_their_order() {
    let code = "options() | position('east') | text('R') | color('accent') as @label;
        draw circle([0,0],18)
            | pin(['west','L'])
            | label(@label)
            | label([90,'T'])
            | pin(options() | text('B') | position('south') | pinedge(options() | stroke('warm')));";
    assert_eq!(
        svg(code),
        svg(
            "circle [0,0] r=18 pin=['west','L'] label={position=east text='R' color=accent} label=[90,'T'] pin={text='B' position=south pinedge={stroke=warm}};"
        )
    );
    same(
        "circle([0,0],5) | pattern('dots') | fill('warm') | fill('accent')",
        "circle [0,0] r=5 fill=accent;",
    );
    same(
        "circle([0,0],5) | fill('warm') | pattern('dots')",
        "circle [0,0] r=5 pattern=dots;",
    );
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
        svg("circle [0,0] r=14 text='A' fill=track width=2 name=a;
        circle [45,0] r=15 text='B' fill=track width=2 name=b;
        point anchor('a','east') name=edge dot;")
    );
    assert_eq!(
        svg("point [4,0] name=p; draw circle([0,0]) | through('p');"),
        svg("point [4,0] name=p; circle [0,0] through=p;")
    );
    let host = execute("rect([0,0]) | text('A') | size([40,20])").unwrap();
    assert!(host.figure.items.is_empty());
    assert!(matches!(host.result, Some(Value::List(_))));
}

#[test]
fn grouped_coordinates_and_host_calls_keep_their_meaning() {
    let src = "circle ([0,0]) | offset([1,2]) r=5;
        rect ([0,0]) ([12,12]);";
    assert!(execute(src).is_err());
    assert_eq!(
        svg("circle ([0,0]) | offset([1,2]) r=5; rect ([0,0]) [12,12];
          circle([2,3]) | r(4) as @c; draw @c; ellipse([0,0]) | size([30,20]);"),
        svg("circle [1,2] r=5; rect [0,0] [12,12]; circle [2,3] r=4;")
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
