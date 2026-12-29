//! `offset` displaces one point in the statement's coordinate system.
//! The source reference is `pgfmanual-en-tikz-coordinates.tex:66-76`.

use helixlang_engine::{Font, Item, Library, P, Vars, ast::Coord, compile};

fn ok(src: &str) -> helixlang_engine::Figure {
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

fn named(fig: &helixlang_engine::Figure, name: &str) -> P {
    match fig.names.get(name) {
        Some(place) => place.at(),
        None => panic!("没有叫 `{name}` 的点：{:?}", fig.names.keys()),
    }
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 1e-2 && (a.y - y).abs() < 1e-2
}

#[test]
fn a_shift_moves_the_coordinate() {
    let fig = ok("draw point(offset([20, 20],[10, 0]),'a');");
    let a = named(&fig, "a");
    assert!(close(a, 30.0, 20.0), "位移加在坐标上：{a:?}");
}

#[test]
fn axis_offsets_compose_like_a_bound_vector() {
    let fig = ok("[20,20] as @p; [10,6] as @delta;
         draw point(offset(@p,@delta),'both');
         draw point(offset(@p,[10,0]),'right');
         draw point(offset(@p,[0,6]),'up');
         draw point(offset('right',[0,6]),'right_up');
         draw point(offset('up',[10,0]),'up_right');");
    assert!(close(named(&fig, "right"), 30.0, 20.0));
    assert!(close(named(&fig, "up"), 20.0, 26.0));
    let expected = named(&fig, "both");
    assert!(close(expected, 30.0, 26.0));
    assert_eq!(named(&fig, "right_up"), expected);
    assert_eq!(named(&fig, "up_right"), expected);
}

#[test]
fn a_registered_shift_and_polar_step_match_drawing_expressions() {
    let mut lib = Library::default();
    lib.register_coordinate(
        "registered",
        Coord::Shift {
            at: Box::new(Coord::Named("base".into())),
            by: Box::new(Coord::Polar {
                angle: 30.,
                radius: 60.,
            }),
        },
    )
    .unwrap();
    let fig = lib
        .compile(
            "draw point(offset('base',polar(30,60)),'drawn'); draw point([3,4],'base');",
            &Vars::new(),
            Font::builtin(),
        )
        .unwrap();
    assert_eq!(named(&fig, "registered"), named(&fig, "drawn"));
    assert!(close(named(&fig, "drawn"), 54.96, 34.0));
}

#[test]
fn a_registered_displacement_must_be_a_vector() {
    let mut lib = Library::default();
    lib.register_coordinate(
        "invalid",
        Coord::Shift {
            at: Box::new(Coord::Abs(0., 0.)),
            by: Box::new(Coord::Named("base".into())),
        },
    )
    .unwrap();
    let errors = lib
        .compile("draw point([3,4],'base');", &Vars::new(), Font::builtin())
        .unwrap_err();
    assert!(
        errors
            .iter()
            .any(|d| d.msg.contains("displacement in `Coord::Shift`")),
        "{errors:?}"
    );
}

#[test]
fn a_shift_can_be_a_polar_step() {
    let fig = ok("draw point(offset([0, 0],polar(90,10)),'a');");
    let a = named(&fig, "a");
    assert!(close(a, 0.0, 10.0), "90° 就是朝上：{a:?}");
}

#[test]
fn a_turned_group_turns_the_shift() {
    let fig = ok("draw group(rotate=90) { draw point(offset([0, 0],[10,0]),'a'); }");
    let a = named(&fig, "a");
    assert!(close(a, 0.0, 10.0), "x 方向的位移跟着组转到 y：{a:?}");
}

#[test]
fn an_offset_only_moves_its_own_point() {
    let fig = ok("draw line(offset([0, 0],[10, 0]),[0, 0], stroke='text');");
    let Some(Item::Line { pts, .. }) = fig.items.first() else {
        panic!("两点一线是 Line：{:?}", fig.items.first());
    };
    assert!(close(pts[0], 10.0, 0.0), "第一个点挪过：{:?}", pts[0]);
    assert!(close(pts[1], 0.0, 0.0), "第二个点没动：{:?}", pts[1]);
}

#[test]
fn nested_offsets_accumulate() {
    let fig = ok("draw point(offset(offset([20, 20],[10, 0]),[0, 5]),'a');");
    let a = named(&fig, "a");
    assert!(close(a, 30.0, 25.0), "{a:?}");
}

#[test]
fn a_path_step_accepts_a_computed_displacement() {
    let fig =
        ok("draw line([0, 0],advance(offset([10, 0],polar(30,10))), stroke='text');");
    let Some(Item::Line { pts, .. }) = fig.items.first() else {
        panic!("两点一线是 Line：{:?}", fig.items.first());
    };
    assert!(close(pts[0], 0.0, 0.0), "{:?}", pts[0]);
    assert!(
        close(pts[1], 18.66, 5.0),
        "位移与步子在同一个坐标系里相加：{:?}",
        pts[1]
    );
}

#[test]
fn a_shift_cannot_contain_named_drawing_options() {
    let message = err("draw point(offset([20,20],scale=2),'a');");
    assert!(message.contains("at `offset` (Arity)"), "{message}");
}

#[test]
fn offset_takes_exactly_one_displacement() {
    let message = err("draw point(offset([20,20],[10,0],[4,0]),'a');");
    assert!(message.contains("Arity"), "{message}");
}

#[test]
fn the_displacement_needs_a_closing_bracket() {
    let message = err("draw point(offset([20,20],[10,0),'a');");
    assert!(message.contains("Syntax"), "{message}");
}

#[test]
fn a_shift_takes_a_step_not_a_number() {
    let message = err("draw point(offset([20,20],10),'a');");
    assert!(message.contains("Expected a point [x,y]"), "{message}");
}
