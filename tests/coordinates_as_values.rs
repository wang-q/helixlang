//! A point in an expression and the same value at a drawing boundary.

use helixlang::{compile, execute, expr::Value, svg::to_svg};

fn svg(src: &str) -> String {
    to_svg(&compile(src).unwrap_or_else(|e| panic!("{src}: {e:?}")))
}

fn result(src: &str) -> Value {
    execute(src)
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
        .result
        .unwrap()
}

#[test]
fn numeric_geometry_returns_ordinary_point_arrays() {
    for (call, x, y) in [
        ("polar(0,6)", 6., 0.),
        ("offset([1,2],[3,4])", 4., 6.),
        ("xy([1,2],[3,4])", 1., 4.),
        ("lerp([0,2],[8,6],0.25)", 2., 3.),
        ("lerp([1,2],[1,2],12)", 1., 2.),
        ("toward([3,4],[6,8],-5)", 0., 0.),
        ("foot([7,5],[0,1],[5,1])", 7., 1.),
    ] {
        assert_eq!(
            result(call),
            Value::List([Value::Float(x), Value::Float(y)].into()),
            "{call}"
        );
        assert_eq!(
            svg(&format!("circle {call} r=2;")),
            svg(&format!("{call} as [@x,@y]; circle [@x,@y] r=2;"))
        );
    }
    assert_eq!(
        result("polar(90,4) as [@x,@y]; abs(@x) < 1e-6 and @y == 4"),
        Value::Bool(true)
    );
    assert_eq!(
        result("toward([0,0],[5,0],3,90) as [@x,@y]; abs(@x) < 1e-6 and @y == 3"),
        Value::Bool(true)
    );
}

#[test]
fn a_named_position_resolves_in_its_drawing_frame() {
    let places = "point [0,0] name=a; point [30,0] name=b; point [12,15] name=c;";
    for (call, point) in [
        ("'a'", "[0,0]"),
        ("offset('c',[3,4])", "[15,19]"),
        ("xy('b','c')", "[30,15]"),
        ("lerp('a','b',0.25)", "[7.5,0]"),
        ("toward('b','a',10)", "[20,0]"),
        ("foot('c','a','b')", "[12,0]"),
        ("offset(xy('b','c'),[2,5])", "[32,20]"),
    ] {
        let expected = svg(&format!("{places} circle {point} r=1;"));
        assert_eq!(
            svg(&format!("{places} circle {call} r=1;")),
            expected,
            "{call}"
        );
        assert_eq!(
            svg(&format!("{call} as @p; {places} circle @p r=1;")),
            expected,
            "{call}"
        );
    }
    assert_eq!(
        svg(
            "anchor('box','east') as @p; line @p [50,0]; rect [-10,-5] [10,5] name=box;"
        ),
        svg("line [10,0] [50,0]; rect [-10,-5] [10,5] name=box;")
    );
    assert_eq!(
        svg(
            "anchor('box',0) as @p; group at=@p { circle [0,0] r=1; } rect [-10,-5] [10,5] name=box;"
        ),
        svg("circle [10,0] r=1; rect [-10,-5] [10,5] name=box;")
    );
}

#[test]
fn positions_keep_path_tangents_spacing_and_reference_points() {
    let start = "rect [-10,-5] [10,5] name=box; line [0,0] [30,40] name=s;";
    for (direct, expected) in [
        ("on_path('s',0.5)", "[15,20]"),
        ("beside('box','above',8)", "[0,13]"),
        (
            "beside(anchor('box','center'),'left above',[4,3])",
            "[-4,3]",
        ),
    ] {
        assert_eq!(
            svg(&format!("{start} circle {direct} r=1;")),
            svg(&format!("{start} circle {expected} r=1;")),
            "{direct}"
        );
    }
    assert_eq!(
        svg(&format!(
            "{start} beside('box','above') as @p; spacing 8; circle @p r=1;"
        )),
        svg(&format!("{start} circle [0,13] r=1;"))
    );
    assert_eq!(
        svg(
            "line [0,0] relative([10,0]) relative([0,5]) advance([20,0]) advance([0,10]) turn([5,0]);"
        ),
        svg("line [0,0] [10,0] [0,5] [20,0] [20,10] [20,15];")
    );
}

#[test]
fn a_piped_callout_reads_one_point_before_the_label() {
    let shapes = r#"
        rect [0,0] [20,10] name=load;
        point [60,5] name=elbow;
        line anchor("load","east") "elbow" [60,30];
    "#;
    let expected = svg(&format!(r#"{shapes} text [40,13] "解析" anchor=base;"#));
    for position in [
        r#"offset(lerp(anchor("load","east"),"elbow",0.5),[0,8])"#,
        r#"anchor("load","east") | lerp("elbow",0.5) | offset([0,8])"#,
        r#""load"
            | anchor("east") // Start at the right edge.
            | lerp("elbow",0.5)
            | offset([0,8])"#,
    ] {
        let direct = format!(r#"{shapes} text {position} "解析" anchor=base;"#);
        let bound = format!(r#"{position} as @p; {shapes} text @p "解析" anchor=base;"#);
        assert_eq!(svg(&direct), expected, "{direct}");
        assert_eq!(svg(&bound), expected, "{bound}");
    }
}

#[test]
fn pipes_pass_the_point_to_the_selected_argument() {
    for (piped, expected) in [
        ("[2,4] | xy([5,6])", "[2.0,6.0]"),
        ("[2,4] | xy([5,6],_) | offset([0,8])", "[5.0,12.0]"),
        ("[2,4] | foot([0,1],[5,1]) | toward([8,1],3)", "[5.0,1.0]"),
        ("0 | polar(10) | lerp([20,4],0.5)", "[15.0,2.0]"),
    ] {
        assert_eq!(result(piped), result(expected), "{piped}");
    }
    let source = r#"
        rect [0,0] [20,10] name=box;
        line [0,0] [20,0] [20,60] name=s;
        "box" | anchor("center") | beside("above") as @p;
        spacing 8;
        group at=@p | offset([4,0]) { circle [0,0] r=2; }
        circle "s" | on_path(0.5) | offset([0,8]) r=2;
    "#;
    let expected = r#"
        rect [0,0] [20,10] name=box;
        line [0,0] [20,0] [20,60] name=s;
        circle [14,13] r=2;
        circle [20,28] r=2;
    "#;
    assert_eq!(svg(source), svg(expected));
}

#[test]
fn adjacent_pipes_each_supply_one_path_step() {
    let source = "line [0,0]
        polar(0,10) | relative()
        [0,5] | advance()
        [10,0] | advance()
        [0,3] | turn();";
    assert_eq!(svg(source), svg("line [0,0] [10,0] [0,5] [10,5] [10,8];"));
}

#[test]
fn a_bad_pipe_reports_the_failing_call() {
    for (call, hint) in [
        ("lerp([10,20])", "(Arity)"),
        ("xy(_)", "(Arity)"),
        ("offset([1])", "[x,y]"),
        ("beside('above')", "shape name or anchor"),
    ] {
        let src = format!(
            "text [1,2] | offset([0,3])\n    | {call}\n    | offset([0,8]) 'A';"
        );
        let err = execute(&src).unwrap_err();
        assert_eq!((err[0].line, err[0].col), (2, 7), "{src}: {err:?}");
        assert!(err[0].msg.contains(hint), "{src}: {err:?}");
    }
}

#[test]
fn mapped_path_uses_point_values_and_deferred_geometry() {
    let calls = r#"
        rect [0,0] [20,10] name=box;
        map(["west","north","east"],a => anchor("box",@a)) as @ends;
        line @ends stroke=accent;
        each @ends as @p { circle @p r=1; }
    "#;
    let points = r#"
        rect [0,0] [20,10] name=box;
        line [0,5] [10,10] [20,5] stroke=accent;
        circle [0,5] r=1; circle [10,10] r=1; circle [20,5] r=1;
    "#;
    assert_eq!(svg(calls), svg(points));
}

#[test]
fn geometry_rejects_wrong_types_shapes_and_undefined_directions() {
    for (call, hint) in [
        ("polar(30,-1)", "negative"),
        ("polar(30,Inf)", "finite"),
        ("polar(30)", "Arity"),
        ("offset([0,0],[3])", "[x,y]"),
        ("relative('a')", "[x,y]"),
        ("turn([0,Inf])", "finite"),
        ("toward([0,0],[0,0],1)", "direction"),
        ("foot([0,0],[1,2],[1,2])", "line"),
        ("anchor(3,'east')", "name"),
        ("beside('a','above below')", "direction"),
        ("beside('a','left',[1,2])", "axis"),
        ("beside('a','right',-1)", "negative"),
        ("on_path('a',1.1)", "between"),
        ("on_path('a',1.000000001)", "between"),
        ("xy(relative([1,2]),[0,0])", "step"),
    ] {
        let err = execute(call).expect_err(call);
        assert!(err[0].msg.contains(hint), "{call}: {err:?}");
    }
    for source in [
        "circle [['op','polar'],['args',[]]] r=1;",
        "circle [['op','unknown'],['args',[]]] r=1;",
        "circle [['op','anchor'],['args',[2,4]]] r=1;",
        "circle 'point [0,0] name=a;' r=1;",
        "each [] as @p { circle polar(1) r=1; }",
    ] {
        assert!(execute(source).is_err(), "{source}");
    }
    assert!(execute("each [] as @p { circle polar(@missing,-1) r=1; }").is_ok());
}

#[test]
fn nested_geometry_stays_in_the_local_frame_until_the_final_transform() {
    use helixlang::{Item, P};
    // At this translation a single pixel is smaller than the spacing between
    // adjacent f32 values. Two local displacements must be added before placement.
    for at in [
        "offset(offset('o',[0,-1]),[0,-1])",
        "lerp('o',offset('o',[0,-1]),2)",
        "xy('o',offset(offset('o',[0,-1]),[0,-1]))",
    ] {
        let source = format!(
            "group at=[16777216,0] rotate=90 {{
            point [0,0] name=o;
            line [0,0] {at};
        }}"
        );
        let fig = compile(&source).unwrap_or_else(|d| panic!("{source}: {d:?}"));
        let Item::Line { pts, .. } = &fig.items[0] else {
            panic!()
        };
        assert_eq!(pts[1], P::new(16_777_218., 0.), "{source}");
    }
}

#[test]
fn projection_and_distance_preserve_the_direction_of_long_and_short_vectors() {
    for n in ["1e20", "1e-30"] {
        for (src, expected) in [
            (format!("toward([0,0],[{n},0],3)"), "[3.0,0.0]"),
            (format!("foot([7,5],[0,1],[{n},1])"), "[7.0,1.0]"),
        ] {
            let point = result(&src);
            assert_eq!(point, result(expected), "{src}");
        }
    }
}

#[test]
fn interpolation_keeps_endpoints_and_representable_results() {
    for (call, expected) in [
        ("lerp([1e25,12],[1,2],1)", "[1.0,2.0]"),
        ("lerp([1e25,12],[1,2],1,0)", "[1.0,2.0]"),
        ("lerp([-3e38,4],[3e38,6],0.5)", "[0.0,5.0]"),
        ("lerp([-3e38,4],[3e38,6],0.5,0)", "[0.0,5.0]"),
    ] {
        assert_eq!(result(call), result(expected), "{call}");
    }
    for (t, x) in [(0, -3e38_f32), (1, 3e38)] {
        assert_eq!(
            result(&format!("lerp([-3e38,0],[3e38,0],{t})")),
            Value::List([Value::Float(x.into()), Value::Float(0.)].into())
        );
    }
    assert_eq!(
        result("lerp([3e38,0],[1e38,0],2) as [@x,@y]; @x < -9e37 and @x > -1.1e38"),
        Value::Bool(true)
    );
    assert!(execute("lerp([0,0],[3e38,0],2)").is_err());
    assert_eq!(
        svg(
            "point [-3e38,0] name=a; point [3e38,0] name=b; circle lerp('a','b',0.5) r=2;"
        ),
        svg("circle [0,0] r=2;")
    );
}

#[test]
fn projection_is_independent_of_endpoint_order_and_distance() {
    for (a, b, expected) in [
        ("[1e25,0]", "[0,0]", "[1.0,0.0]"),
        ("[-3e38,0]", "[3e38,0]", "[1.0,0.0]"),
        ("[90,-1e20]", "[90,1e20]", "[90.0,23.0]"),
        ("[1e25,1e25]", "[-1e25,-1e25]", "[12.0,12.0]"),
    ] {
        for (u, v) in [(a, b), (b, a)] {
            let call = format!("foot([1,23],{u},{v})");
            assert_eq!(result(&call), result(expected), "{call}");
        }
    }
    assert_eq!(
        svg(
            "point [1e25,0] name=a; point [0,0] name=b; circle foot([1,23],'a','b') r=2;"
        ),
        svg("circle [1,0] r=2;")
    );
}

#[test]
fn deferred_records_and_direct_calls_share_finite_number_checks() {
    for source in [
        "anchor('box','NaN')",
        "anchor('box','-Inf')",
        "anchor('box','1e99')",
        "xy([1,2],[['op','offset'],['args',[[3e38,0],[3e38,0]]]])",
        "xy([1,2],[['op','offset'],['args',[[1,2]]]])",
    ] {
        assert!(execute(source).is_err(), "{source}");
    }
}

#[test]
fn selecting_one_axis_cannot_hide_an_invalid_named_position() {
    for (p, call) in [
        ("[3e38,0]", "xy([1,2],offset('a',[3e38,0]))"),
        ("[0,3e38]", "xy(offset('a',[0,3e38]),[1,2])"),
        ("[0,3e38]", "xy(lerp([0,0],'a',2),[1,2])"),
        ("[3e38,0]", "xy([1,2],beside('a','right',3e38))"),
    ] {
        let src = format!("point {p} name=a;\n{call} as @p;\ncircle @p r=2;");
        let errors = execute(&src).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|d| d.line == 3 && d.msg.contains("finite numeric range")),
            "{src}: {errors:?}"
        );
    }
}

#[test]
fn coordinate_inputs_cannot_lose_a_nonzero_value_when_narrowed() {
    assert_eq!(result("1e-60"), Value::Float(1e-60));
    for call in [
        "circle [1e-60,0] r=1;",
        "polar(0,-1e-60)",
        "on_path('axis',1e-60)",
        "beside('a','left',-1e-60)",
        "spacing [1,-1e-60];",
        "offset([0,0],[0,1e-60])",
    ] {
        let errors = execute(call).unwrap_err();
        assert!(
            errors[0].msg.contains("drawable range"),
            "{call}: {errors:?}"
        );
    }
    assert_eq!(result("polar(0,-0.0)"), result("[0.0,0.0]"));
}

#[test]
fn deferred_positions_obey_ordinary_record_and_destructuring_rules() {
    for (call, op, args) in [
        ("'a' | anchor('east')", "anchor", "['a','east']"),
        ("'a' | offset([1,2])", "offset", "['a',[1,2]]"),
        ("'s' | on_path(0.5)", "on_path", "['s',0.5]"),
        ("beside('a','above')", "beside", "['a','above']"),
        ("[1,2] | advance()", "advance", "[[1,2]]"),
        ("relative([1,2])", "relative", "[[1,2]]"),
        ("turn([1,2])", "turn", "[[1,2]]"),
    ] {
        let record = format!("[['op','{op}'],['args',{args}]]");
        let expected = result(&record);
        assert_eq!(result(call), expected, "{call}");
        assert_eq!(
            result(&format!("{call} as @p; [@p:op,@p:args]")),
            result(&format!("['{op}',{args}]")),
            "{call}"
        );
        for source in [
            format!("{call} as [@x,@y]; @x"),
            format!("([x,y] => @x) as @first; {call} | @first()"),
            format!("{call} as @p; line [0,0] [1,1]; @p as [@x,@y]; @x"),
        ] {
            assert_eq!(
                result(&source),
                result(&format!("['op','{op}']")),
                "{source}"
            );
        }
        assert_eq!(
            svg(&format!(
                "each [{call}] as [@x,@y] {{ text [0,0] item(@x,1); }}"
            )),
            svg(&format!("text [0,0] '{op}';"))
        );
    }
}

#[test]
fn names_keep_border_clipping_until_a_position_is_computed() {
    let scene = "rect [-10,-5] [10,5] name=a; rect [90,-5] [110,5] name=b;";
    let expected = |line| svg(&format!("{scene} {line}"));
    let clipped = expected("line [10,0] [90,0];");
    let center = expected("line [0,0] [90,0];");
    assert_ne!(clipped, center);
    assert_eq!(expected("line 'a' 'b';"), clipped);
    assert_eq!(expected("'a' as @p; line @p 'b';"), clipped);
    assert_eq!(expected("line 'a' | anchor('center') 'b';"), center);
    assert_eq!(expected("line 'a' | offset([0,0]) 'b';"), center);
    assert_eq!(expected("'a' | offset([0,0]) as @p; line @p 'b';"), center);
}

#[test]
fn one_deferred_position_can_be_used_in_two_frames() {
    let scene = "point [20,10] name=a;";
    let src = format!(
        "'a' | offset([5,0]) as @p; {scene}
        circle @p r=1; group rotate=90 {{ circle @p r=1; }}"
    );
    assert_eq!(
        svg(&src),
        svg(&format!("{scene} circle [25,10] r=1; circle [20,15] r=1;"))
    );
}

#[test]
fn a_path_position_keeps_its_tangent_through_bindings_and_functions() {
    use helixlang::{Item, P};
    let scene = "line [0,0] [30,40] name=s; on_path('s',0.5) as @p;";
    for (position, options, point, angle) in [
        ("@p", "sloped above=5", P::new(11., 23.), 53.1301),
        ("@p | @id()", "sloped below=5", P::new(19., 17.), 53.1301),
        ("@p | offset([0,5])", "", P::new(15., 25.), 0.),
        ("@p | offset([0,0])", "", P::new(15., 20.), 0.),
    ] {
        let src = format!("{scene} (p=>@p) as @id; text {position} 'X' {options};");
        let f = compile(&src).expect(&src);
        let Some(Item::Text { pos, rotate, .. }) = f.items.last() else {
            panic!("{src}")
        };
        assert_eq!(*pos, point, "{src}");
        assert!((rotate - angle).abs() < 1e-3, "{src}");
    }
    assert_eq!(
        svg(&format!(
            "{scene} group at=@p sloped above=5 {{circle [0,0] r=1;}}"
        )),
        svg(&format!("{scene} circle [11,23] r=1;"))
    );
}

#[test]
fn a_deferred_point_cannot_supply_two_numeric_displacements() {
    for src in [
        "anchor('a','east') as @p; offset([0,0],@p)",
        "on_path('s',0.5) as @p; line [0,0] advance(@p);",
        "offset('a',[1,2]) as @p; spacing @p;",
        "advance([3,4]) as @p; line [0,0] relative(@p);",
    ] {
        let d = &execute(src).expect_err(src)[0];
        assert!(
            d.msg.contains("[x,y]") && d.msg.contains("record"),
            "{src}: {d}"
        );
    }
}

#[test]
fn a_translated_path_point_explains_how_to_retain_the_normal() {
    for stmt in [
        "text @p 'X' sloped;",
        "text @p 'X' along;",
        "text @p 'X' above=3;",
        "text @p | offset([1,2]) 'X' along above=4;",
        "group at=@p sloped { circle [0,0] r=1; }",
    ] {
        for delta in ["[0,0]", "[0,5]"] {
            let src = format!(
                "line [0,0] [30,40] name=s;
                's' | on_path(0.5) | offset({delta}) as @p;
                {stmt}"
            );
            let diagnostics = compile(&src).expect_err(&src);
            assert_eq!(diagnostics.len(), 1, "{src}: {diagnostics:?}");
            let d = &diagnostics[0];
            assert_eq!(d.line, 3, "{src}: {d}");
            for hint in ["on_path", "offset", "above=", "below="] {
                assert!(d.msg.contains(hint), "{src}: {d}");
            }
        }
    }
    let missing = compile("text on_path('missing',0.5) 'X' sloped;").unwrap_err();
    assert_eq!(missing.len(), 1, "{missing:?}");
    assert!(missing[0].msg.contains("missing"), "{missing:?}");
    let d = &compile("text [1,2] 'X' sloped;").unwrap_err()[0];
    assert!(!d.msg.contains("offset"), "{d}");
}
