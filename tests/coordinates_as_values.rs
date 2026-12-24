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
