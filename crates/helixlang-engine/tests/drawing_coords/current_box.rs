//! `anchor("ink","north")`: the box of everything drawn above the statement being read.
//!
//! TikZ calls it `current bounding box`
//! (`pgfmanual-en-tikz-actions.tex:1056-1074`): a `rectangle` node whose two
//! corners are the picture's running minimum and maximum. The reserved name
//! `ink` provides the fifteen anchors of a `rect`. (`crates/helixlang-engine/tests/program_values/ink.rs` is the other
//! `ink`: the default paint a statement with no ink key gets.)
//!
//! The keepers of this file are the three edges of that box: what a statement
//! draws is *not* in its own answer, a `bbox` freezes it (PGF stops counting at
//! the end of the path that says so), and there is no box at all before the
//! first thing is drawn.

use helixlang_engine::{Figure, Item, Place, compile};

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

/// The box a `rect` item covers, as the four numbers it was written from.
fn rect_at(fig: &Figure, i: usize) -> (f32, f32, f32, f32) {
    match &fig.items[i] {
        Item::Rect { min, max, .. } => (min.x, min.y, max.x, max.y),
        other => panic!("第 {i} 条不是矩形：{other:?}"),
    }
}

fn same(got: (f32, f32, f32, f32), want: (f32, f32, f32, f32)) -> bool {
    close(got.0, want.0)
        && close(got.1, want.1)
        && close(got.2, want.2)
        && close(got.3, want.3)
}

fn shape_of<'a>(fig: &'a Figure, name: &str) -> &'a helixlang_engine::Shape {
    match fig.names.get(name) {
        Some(Place::Shape(s)) => s,
        other => panic!("`{name}` 不是一个形状：{other:?}"),
    }
}

#[test]
fn ink_is_what_was_drawn_above_the_statement() {
    // The manual's figure: two circles, then a rectangle around what they cover.
    // The box is the ink, so each circle brings half a line width of stroke.
    let fig = ok("draw circle([0, 0],10);
draw circle([80, 40],20);
 draw rect(anchor('ink','south_west'),anchor('ink','north_east'));");
    assert!(same(rect_at(&fig, 2), (-10.5, -10.5, 100.5, 60.5)));
}

#[test]
fn computed_box_names_use_the_same_geometry_as_literals() {
    let src = r#"
        fmt("%()k","in") as @box;
        draw circle([10,20],10);
        anchor(@box,"north_east") as @corner;
        draw rect(anchor(@box,"south_west"),@corner);
        draw circle([50,30],5);
        draw point(@corner,'updated');
        draw rect(@box, fit=true, pad=0);
    "#;
    let fig = ok(src);
    assert!(same(rect_at(&fig, 1), (-0.5, 9.5, 20.5, 30.5)));
    assert!(same(rect_at(&fig, 3), (-1., 9., 55.5, 35.5)));
    assert_eq!(
        fig.names["updated"].at(),
        helixlang_engine::P::new(55.5, 35.5)
    );
    let before = err(r#"draw circle(anchor(fmt("%()k","in"),"north"),1);"#);
    assert!(before.contains("nothing has been drawn"), "{before}");
}

#[test]
fn a_caller_supplied_box_name_works_in_a_group_and_a_clip() {
    use helixlang_engine::{Font, Var, Vars, compile_with_source_map};
    let src = r#"
        draw rect([0,0],[40,20], fill='bg');
        draw group(name='outline') {
            draw rect(anchor(@box,"south_west"),anchor(@box,"north_east"), fill='warm');
        }
        draw group([circle([30,10],30)], clip=@box);
    "#;
    let inputs = Vars::from([("box".into(), Var::Text("ink".into()))]);
    let mapped = compile_with_source_map(src, &inputs, Font::builtin()).unwrap();
    let fig = mapped.figure();
    assert!(same(rect_at(fig, 1), (0., 0., 40., 20.)));
    assert!(matches!(fig.items[2], Item::Clip { .. }));
    assert!(close(shape_of(fig, "outline").u.0, 20.));
}

#[test]
fn a_registered_picture_can_read_the_box_of_the_drawing() {
    use helixlang_engine::{Font, Library, Vars};
    let mut library = Library::default();
    library
        .register_pic("frame", r#"draw rect("ink", fit=true, pad=2);"#)
        .unwrap();
    let fig = library
        .compile(
            "draw circle([0,0],10); draw usepic('frame');",
            &Vars::new(),
            Font::builtin(),
        )
        .unwrap();
    assert!(same(rect_at(&fig, 1), (-12.5, -12.5, 12.5, 12.5)));
}

#[test]
fn a_cached_box_tracks_changes_in_visibility_and_grouping() {
    let fig = ok(r#"
        fmt("%()k","in") as @box;
        draw rect([0,0],[20,20], fill='bg');
        draw group(floating=true) {
            draw rect([80,80],[90,90], fill='warm');
            draw point(anchor(@box,"north_east"),'inside');
        }
        draw point(anchor(@box,"north_east"),'outside');
        draw group(opacity=0.5) {
            draw rect([20,20],[30,30], fill='warm');
            draw point(anchor(@box,"north_east"),'first');
            draw rect([30,30],[40,40], fill='warm');
        }
        draw rect(@box, fit=true, pad=0);
    "#);
    assert_eq!(fig.names["inside"].at(), helixlang_engine::P::new(90., 90.));
    assert_eq!(
        fig.names["outside"].at(),
        helixlang_engine::P::new(20., 20.)
    );
    assert_eq!(fig.names["first"].at(), helixlang_engine::P::new(30., 30.));
    assert!(same(rect_at(&fig, 3), (0., 0., 40., 40.)));
}

#[test]
fn a_statement_is_not_in_its_own_box() {
    // The rectangle that reads the box is written after the box is measured, so
    // its own stroke is not in it: the four numbers are the first rectangle's,
    // half a line width out.
    let fig = ok("draw rect([0, 0],[40, 20]);
 draw rect(anchor('ink','south_west'),anchor('ink','north_east'), stroke='none');");
    assert!(same(rect_at(&fig, 1), (-0.5, -0.5, 40.5, 20.5)));
}

#[test]
fn the_box_grows_as_the_file_goes_on() {
    // The manual's second box: it takes in the third circle *and* the first
    // rectangle, which is by then just another thing drawn.
    let fig = ok("draw circle([0, 0],10);
 draw circle([80, 40],20);
 draw rect(anchor('ink','south_west'),anchor('ink','north_east'));
 draw circle([140, -40],10);
 draw rect(anchor('ink','south_west'),anchor('ink','north_east'), width=3);");
    assert!(same(rect_at(&fig, 4), (-11.0, -50.5, 150.5, 61.0)));
}

#[test]
fn ink_is_a_shape_with_fifteen_anchors() {
    // One word, the same table a named box uses: `north`, a corner and the two
    // side midpoints all answer.
    let fig = ok("draw rect([0, 0],[60, 40], fill='bg');
 draw text(anchor('ink','north'),\"上\", anchor='south');
 draw text(anchor('ink','south_east'),\"角\", anchor='north_east');
 draw line(anchor('ink','west'),anchor('ink','east'));");
    let Item::Line { pts, .. } = &fig.items[3] else {
        panic!("第四条不是线");
    };
    assert!(
        close(pts[0].x, 0.0) && close(pts[0].y, 20.0),
        "{:?}",
        pts[0]
    );
    assert!(
        close(pts[1].x, 60.0) && close(pts[1].y, 20.0),
        "{:?}",
        pts[1]
    );
}

#[test]
fn ink_can_be_fitted_around() {
    // `fit` reads a named shape's four corners, and `ink` is a shape for that
    // purpose: the ellipse wraps the box and adds its own `pad`.
    let fig = ok(
        "draw rect([10, 10],[60, 40], fill='bg');\ndraw ellipse('ink', fit=true, pad=5, name='wrap');",
    );
    let s = shape_of(&fig, "wrap");
    assert!(close(s.center.x, 35.0) && close(s.center.y, 25.0), "{s:?}");
    assert!(close(s.u.0, 30.0) && close(s.v.1, 20.0), "{s:?}");
}

#[test]
fn a_box_measured_from_ink_can_be_named() {
    // Its size is only known while it is written, so the name lands at the end
    // of that statement — the rule `group(name="box")` follows.
    let fig = ok("draw circle([0, 0],10);
 draw rect(anchor('ink','south_west'),anchor('ink','north_east'), name='all');
 draw text(anchor('all','north'),\"整体\", anchor='south');");
    let s = shape_of(&fig, "all");
    assert!(close(s.center.x, 0.0) && close(s.center.y, 0.0), "{s:?}");
    assert!(close(s.u.0, 10.5) && close(s.v.1, 10.5), "{s:?}");
}

#[test]
fn a_line_from_ink_stops_at_its_border() {
    // A bare `"ink"` is the middle of the box, and an end that names a shape is
    // trimmed to its border like any other: the line leaves the east side.
    let fig = ok("draw rect([0, 0],[40, 40], fill='bg');\ndraw line('ink',[200, 20]);");
    let Item::Line { pts, .. } = &fig.items[1] else {
        panic!("第二条不是线");
    };
    assert!(
        close(pts[0].x, 40.0) && close(pts[0].y, 20.0),
        "{:?}",
        pts[0]
    );
}

#[test]
fn a_written_bbox_freezes_ink() {
    // PGF stops counting at the end of the path that says `use as bounding box`,
    // so the node answers with that frame from then on, however much is drawn
    // afterwards.
    let fig = ok("draw circle([0, 0],10);
 page options(bbox=[[0, 0],[100, 100]]);
 draw circle([200, 0],10);
 draw rect(anchor('ink','south_west'),anchor('ink','north_east'), stroke='none');");
    assert!(same(rect_at(&fig, 2), (-10.5, -10.5, 100.0, 100.0)));
}

#[test]
fn a_trim_does_not_move_ink() {
    // The horizontal page limits leave the measured ink unchanged.
    let fig = ok("draw line([-40, 0],[60, 0]);
page options(left=0);
 draw rect(anchor('ink','south_west'),anchor('ink','north_east'), stroke='none');");
    assert!(same(rect_at(&fig, 1), (-40.5, -0.5, 60.5, 0.5)));
}

#[test]
fn ink_before_anything_is_drawn_is_refused() {
    let msg = err("draw text(anchor('ink','north'),\"x\");");
    assert!(
        msg.contains("nothing has been drawn before this statement"),
        "{msg}"
    );
}

#[test]
fn the_word_is_not_the_author_s() {
    let msg = err("draw rect([0, 0],[40, 20], name='ink');");
    assert!(msg.contains("is reserved for the box up to here"), "{msg}");
}

#[test]
fn ink_is_not_a_path() {
    let msg = err("draw rect([0, 0],[40, 20]);\ndraw text(on_path('ink',0.5),\"x\");");
    assert!(
        msg.contains("has anchors but no endpoints or path parameter"),
        "{msg}"
    );
}
