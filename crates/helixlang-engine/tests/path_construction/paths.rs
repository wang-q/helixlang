//! Names on paths, and the text that hangs off them.
//!
//! `on_path("p",@t)` uses a fraction of the path's arc length. Check the
//! tangent for `sloped=true`, offsets for `above` and `below`, missing names,
//! out-of-range fractions and options applied away from a path.

use helixlang_engine::{Diag, Item, P, compile};

fn compile_ok(src: &str) -> helixlang_engine::Figure {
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

fn diags(src: &str) -> Vec<Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags,
    }
}

fn text(fig: &helixlang_engine::Figure) -> (P, f32) {
    let Some(Item::Text { pos, rotate, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Text { .. }))
    else {
        panic!("图里应该有一句字");
    };
    (*pos, *rotate)
}

fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn an_edges_bend_with_negative_angle_bows_to_the_right_of_its_chord() {
    let figure = compile_ok(
        "draw rect([0, 0],[240, 170], fill='bg');
 draw rect([120, 85], text=\"b\", name='b', stroke='text_dim');
 draw rect([196, 142], text=\"d\", name='d', stroke='text_dim');
 draw edges('b',[arm('d', angle=-30)]);",
    );
    let curve = figure
        .items
        .iter()
        .find_map(|item| match item {
            Item::Curve { p0, c1, c2, p3, .. } => Some((*p0, *c1, *c2, *p3)),
            _ => None,
        })
        .expect("the edge should compile to a curve");
    let (p0, c1, c2, p3) = curve;
    let t: f32 = 0.5;
    let u = 1.0 - t;
    let middle = P::new(
        u.powi(3) * p0.x
            + 3.0 * u.powi(2) * t * c1.x
            + 3.0 * u * t.powi(2) * c2.x
            + t.powi(3) * p3.x,
        u.powi(3) * p0.y
            + 3.0 * u.powi(2) * t * c1.y
            + 3.0 * u * t.powi(2) * c2.y
            + t.powi(3) * p3.y,
    );
    let chord = P::new(196.0 - 120.0, 142.0 - 85.0);
    let from_b = P::new(middle.x - 120.0, middle.y - 85.0);
    assert!(
        chord.x * from_b.y - chord.y * from_b.x < 0.0,
        "负角的弧应在 b→d 弦的右侧：{middle:?}"
    );
}

/// The vertical component of each control point is `0.3915 × 100 × sin(45°)`.
/// At `on_path("hb",0.5)` the cubic reaches three quarters of that height,
/// about 20.77 pixels above the chord.
#[test]
fn a_point_half_way_along_a_bend_is_its_crown() {
    let fig = compile_ok(
        "draw bend([0, 0],[100, 0], angle=45, name='hb'); draw text(on_path('hb',0.5),\"A\");",
    );
    let (pos, rotate) = text(&fig);
    assert!(close(pos.x, 50.0, 0.5), "{pos:?}");
    assert!(close(pos.y, 20.77, 0.5), "{pos:?}");
    assert_eq!(rotate, 0.0);
}

/// `t` walks the arc, not the parameter, so a two-segment `line` puts `0.5` on
/// the corner rather than half way along the first segment.
#[test]
fn t_is_the_arc_length_not_the_point_index() {
    let fig = compile_ok(
        "draw line([0, 0],[10, 0],[10, 10], name='elbow');\ndraw text(on_path('elbow',0.5),\"x\");",
    );
    let (pos, _) = text(&fig);
    assert!(close(pos.x, 10.0, 0.01), "{pos:?}");
    assert!(close(pos.y, 0.0, 0.01), "{pos:?}");
}

/// `sloped` takes the angle of the tangent, in degrees counter-clockwise, the
/// same convention as `rotate`.
#[test]
fn sloped_takes_its_angle_from_the_tangent() {
    let fig = compile_ok(
        "draw line([0, 0],[100, 100], name='up');\ndraw text(on_path('up',0.5),\"x\", sloped=true);",
    );
    let (_, rotate) = text(&fig);
    assert!(close(rotate, 45.0, 0.01), "{rotate}");
}

#[test]
fn collapsed_handles_preserve_sloped_text_and_its_offset() {
    // Reversing the curve reverses both the vertical tangent and its left normal.
    for (curve, t, angle, x) in [
        ("[0,0],[0,0],[0,1],[1000,0]", 0, 90., -10.),
        ("[1000,0],[0,1],[0,0],[0,0]", 1, -90., 10.),
    ] {
        let fig = compile_ok(&format!(
            "draw curve({curve}, name='arc');
             draw text(on_path('arc',{t}),'x', sloped=true, offset=10);"
        ));
        let (pos, rotate) = text(&fig);
        assert!(close(rotate, angle, 0.01), "t={t}: {rotate}");
        assert!(
            close(pos.x, x, 0.01) && close(pos.y, 0., 0.01),
            "t={t}: {pos:?}"
        );
    }
}

/// Positive distances follow the left normal, upwards on a rightward path.
#[test]
fn signed_offsets_move_along_the_normal() {
    let up = compile_ok(
        "draw line([0, 0],[100, 0], name='l');\ndraw text(on_path('l',0.5),\"x\", offset=10);",
    );
    let (pos, _) = text(&up);
    assert!(close(pos.y, 10.0, 0.01), "{pos:?}");

    let down = compile_ok(
        "draw line([0, 0],[100, 0], name='l');\ndraw text(on_path('l',0.5),\"x\", offset=-10);",
    );
    let (pos, _) = text(&down);
    assert!(close(pos.y, -10.0, 0.01), "{pos:?}");
}

/// A run is allowed to come before the path it hangs on, like a point before
/// the `point` that defines it.
#[test]
fn a_run_may_name_a_path_written_below_it() {
    let fig = compile_ok(
        "draw text(on_path('hb',0.5),\"A\");\ndraw bend([0, 0],[100, 0], angle=45, name='hb');",
    );
    let (pos, _) = text(&fig);
    assert!(close(pos.x, 50.0, 0.5), "{pos:?}");
}

/// Group boxes enter the name table when their body has been written. A path
/// that starts there must still become available to later path coordinates.
#[test]
fn a_path_after_a_named_group_is_walkable() {
    let fig = compile_ok(
        "draw group(name='g') { draw rect([0, 0],[100, 100], stroke='text'); }
 draw point(on_path('p',0.5),'m');
 draw line(anchor('g','east'),[200, 50], name='p');
 draw text('m',\"x\");",
    );
    let (pos, _) = text(&fig);
    assert!(
        close(pos.x, 150.25, 0.1) && close(pos.y, 50.0, 0.1),
        "{pos:?}"
    );
}

#[test]
fn a_t_outside_the_path_is_refused() {
    for bad in ["1.5", "-0.2"] {
        let src = format!(
            "draw line([0, 0],[10, 0], name='l');\ndraw text(on_path('l',{bad}),\"x\");"
        );
        let d = diags(&src);
        assert!(d[0].msg.contains("between 0 and 1"), "{}", d[0]);
        assert_eq!(d[0].line, 2, "报在用到 `t` 的那一句");
    }
}

#[test]
fn a_path_that_is_not_there_is_refused() {
    let d = diags("draw text(on_path('nope',0.5),\"x\");");
    assert!(d[0].msg.contains("No path named `nope`"), "{}", d[0]);
}

#[test]
fn a_path_name_cannot_be_reused() {
    let d = diags(
        "draw line([0, 0],[10, 0], name='l');\ndraw line([0, 0],[0, 10], name='l');",
    );
    assert!(
        d[0].msg.contains("Path name `l` is already taken"),
        "{}",
        d[0]
    );
    assert_eq!(d[0].line, 2);
}

#[test]
fn a_path_cannot_take_the_reserved_ink_name() {
    let d = diags("draw line([0, 0],[10, 0], name='ink');");
    assert!(
        d[0].msg
            .contains("`ink` is reserved for the box up to here"),
        "{}",
        d[0]
    );
}

#[test]
fn a_point_and_a_path_can_share_a_name() {
    let fig = compile_ok(
        "draw point([0, 0],'x'); draw line([0, 0],[10, 0], name='x');  draw text('x',\"point\"); draw text(on_path('x',0.5),\"path\");",
    );
    assert_eq!(fig.names["x"].at(), P::new(0.0, 0.0));
}

#[test]
fn a_shape_and_a_path_can_share_a_name() {
    let fig = compile_ok(
        "draw rect([0, 0],[10, 10], name='x');
 draw line(anchor('x','east'),[20, 5], name='x');
 draw text(anchor('x','north'),\"shape\"); draw text(on_path('x',0.5),\"path\");",
    );
    assert_eq!(fig.names["x"].at(), P::new(5.0, 5.0));
    assert_eq!(
        fig.items
            .iter()
            .filter(|item| matches!(item, Item::Text { .. }))
            .count(),
        2
    );
}

#[test]
fn sloped_off_a_path_is_refused() {
    let d = diags("draw text([10, 20],\"x\", sloped=true);");
    assert!(
        d[0].msg
            .contains("require an `on_path('path', t)` coordinate"),
        "{}",
        d[0]
    );
}

#[test]
fn sloped_and_rotate_are_one_angle_and_not_two() {
    let d = diags(
        "draw line([0, 0],[10, 0], name='l');\ndraw text(on_path('l',0.5),\"x\", sloped=true, rotate=30);",
    );
    assert!(d[0].msg.contains("cannot both be written"), "{}", d[0]);
}

#[test]
fn the_last_normal_offset_replaces_the_first() {
    let fig = compile_ok(
        "draw line([0,0],[10,0], name='s');
        draw text(on_path('s',0.5),'x', offset=4) | with(offset=-2);",
    );
    assert_eq!(text(&fig).0, P::new(5., -2.));
    for stmt in [
        "draw text([0,0],'x', offset=0);",
        "draw group(at=on_path('s',0.5), offset=2) {draw circle([0,0],1);}",
        "draw circle([0,0],1, offset=3);",
        "draw text(on_path('s',0.5),'x', offset='up');",
    ] {
        let src = format!("draw line([0,0],[10,0], name='s'); {stmt}");
        assert!(!diags(&src).is_empty(), "{src}");
    }
}

/// A name on a `rect` is an anchor; a name on a closed `line` is a walk. Same
/// word, two tables — and the walk starts where the statement started writing,
/// so a full turn comes back to that point.
#[test]
fn a_closed_line_walks_its_perimeter() {
    // A named shape is a place with eight more around it; `"r"` is its middle.
    let fig = compile_ok(
        "draw rect([0, 0],[10, 10], name='r');\ndraw text(anchor('r','north'),\"x\");",
    );
    assert_eq!(fig.names["r"].at(), P::new(5.0, 5.0));

    // A 10×10 square is 40 long: half way round is the corner opposite the
    // start, which only the closing edge could reach.
    let fig = compile_ok(
        "draw line([0, 0],[10, 0],[10, 10],[0, 10], close=true, name='l');\ndraw text(on_path('l',0.5),\"x\");",
    );
    let (pos, _) = text(&fig);
    assert!(
        close(pos.x, 10.0, 1e-3) && close(pos.y, 10.0, 1e-3),
        "{pos:?}"
    );

    // One full turn is the start again — the far end of a loop is its start.
    let fig = compile_ok(
        "draw line([0, 0],[10, 0],[10, 10],[0, 10], close=true, name='l');\ndraw text(on_path('l',1),\"x\");",
    );
    let (pos, _) = text(&fig);
    assert!(
        close(pos.x, 0.0, 1e-3) && close(pos.y, 0.0, 1e-3),
        "{pos:?}"
    );
}

/// A path with no length has no `t`: `0.5` of nothing is nowhere.
#[test]
fn a_zero_length_path_has_no_t() {
    let d =
        diags("draw line([5, 5],[5, 5], name='z');\ndraw text(on_path('z',0.5),\"x\");");
    assert!(d[0].msg.contains("has no length"), "{}", d[0]);
}

/// The two tables are separate: a `point` name does not name a path, and a path
/// name does not name a point.
/// A `point` may sit on a path as well, and the chain may run backwards like
/// any other: the point above, the path below.
#[test]
fn a_point_may_sit_on_a_path_written_below_it() {
    // A single arc spans less than one turn (`docs/spec/paths.md`).
    // A named circle provides shape anchors rather than a path for on_path.
    let fig = compile_ok(
        "draw point(on_path('arc',0.5),'middle');\ndraw text('middle',\"q\");\ndraw arc([0, 0], r=20, angle=[0,180], name='arc');",
    );
    let (pos, _) = text(&fig);
    // Halfway along a half turn is the top of the circle.
    assert!(close(pos.x, 0.0, 0.01), "{pos:?}");
    assert!(close(pos.y, 20.0, 0.01), "{pos:?}");
}

#[test]
fn points_and_paths_are_two_tables() {
    let d = diags("draw point([1, 1],'p');\ndraw text(on_path('p',0.5),\"x\");");
    assert!(d[0].msg.contains("No path named `p`"), "{}", d[0]);

    let d = diags("draw line([0, 0],[10, 0], name='l');\ndraw text('l',\"x\");");
    assert!(d[0].msg.contains("No point named `l`"), "{}", d[0]);
}

#[test]
fn runtime_named_paths_match_collected_paths_before_postprocessing() {
    for decoration in [
        "| with(arrow='end')",
        "| with(zigzag=true)",
        "| with(wave=[3,10], arrow='end')",
    ] {
        for parameter in [0.25, 0.5, 0.75, 1.0] {
            let runtime = compile_ok(&format!(
                "page options(bbox=[[0,0],[100,100]]); draw line(anchor('ink','center'),[200,50], name='edge') {decoration}; draw point(on_path('edge',{parameter}),'mark');"
            ));
            let collected = compile_ok(&format!(
                "page options(bbox=[[0,0],[100,100]]); draw line([50,50],[200,50], name='edge') {decoration}; draw point(on_path('edge',{parameter}),'mark');"
            ));
            assert_eq!(
                runtime.names.get("mark"),
                collected.names.get("mark"),
                "{decoration}, t={parameter}"
            );
        }
    }
}
