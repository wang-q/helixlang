//! A circle whose radius is a distance (`docs/DESIGN.md`).
//!
//! TikZ's `circle through=(B)`, the `through` library. The point of it is that
//! the radius is not a number the author knows: the two points are named, and
//! the circle is the one that reaches from one to the other. Moving either point
//! moves the circle with it, which is what a construction needs.

use helixlang::{Item, Place, compile};

fn ok(src: &str) -> helixlang::Figure {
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

/// The radius the figure actually drew.
fn radius(fig: &helixlang::Figure) -> f32 {
    let Some(Item::Circle { r, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Circle { .. }))
    else {
        panic!("图里应该有一个圆");
    };
    *r
}

/// The radius of a named circle, as its anchors see it.
fn named_radius(fig: &helixlang::Figure, name: &str) -> f32 {
    match fig.names.get(name) {
        Some(Place::Shape(s)) => (s.u.0 * s.u.0 + s.u.1 * s.u.1).sqrt(),
        other => panic!("`{name}` 应该是一个形状，实际是 {other:?}"),
    }
}

#[test]
fn a_missing_point_does_not_supply_a_placeholder_center_or_radius() {
    for source in [
        "draw circle('missing',10);",
        "draw circle([0,0]) | through('missing');",
        "draw circle('missing') | fit();",
    ] {
        let errors = compile(source).unwrap_err();
        assert_eq!(errors.len(), 1, "{source}: {errors:?}");
        assert!(errors[0].msg.contains("No point named `missing`"));
    }

    let source = "draw circle('a',10); draw circle('b',10);";
    let errors = compile(source).unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert_eq!((errors[0].col, errors[1].col), (1, 22));
}

/// 3-4-5: the circle around A through B has radius 5, and no `r=5` was written.
#[test]
fn the_radius_is_the_distance_to_the_other_point() {
    let fig = ok(
        "draw point([0, 0],'a');\ndraw point([3, 4],'b');\ndraw circle('a') | through('b');",
    );
    assert!((radius(&fig) - 5.0).abs() < 1e-4, "半径是 {}", radius(&fig));
}

#[test]
fn a_through_circle_cannot_take_a_word_size_floor() {
    for key in ["min", "minw", "minh"] {
        let setter = if key == "min" { "minimum" } else { key };
        let message = err(&format!(
            "draw point([0, 0],'a'); draw point([3, 4],'b'); draw circle('a') | through('b') | {setter}(40);"
        ));
        assert!(message.contains("`through=` already fixes"), "{message}");
    }
}

#[test]
fn a_through_circle_cannot_hold_text_or_math() {
    for word in ["| text(\"x\")", "| math(\"x\")"] {
        let message = err(&format!(
            "draw point([0, 0],'a'); draw point([3, 4],'b'); draw circle('a') | through('b') {word};"
        ));
        assert!(
            message
                .contains("A text-sized circle and `through=` cannot both be written"),
            "{message}"
        );
    }
}

/// Moving the far point moves the circle: the radius is not frozen at what it
/// was when the statement was read.
#[test]
fn the_circle_follows_the_point_it_goes_through() {
    let fig = ok(
        "draw point([0, 0],'a');\ndraw point([10, 0],'b');\ndraw circle('a') | through('b');",
    );
    assert!((radius(&fig) - 10.0).abs() < 1e-4);
}

/// A name stands for a shape's centre, so `through` a circle is the distance
/// between the two centres.
#[test]
fn through_a_shape_means_through_its_centre() {
    let fig = ok(
        "draw circle([0, 0],10) | name('b');\ndraw circle([30, 40]) | through('b') | name('c');",
    );
    assert!(
        (named_radius(&fig, "c") - 50.0).abs() < 1e-4,
        "50 是 30-40-50 那条边：{}",
        named_radius(&fig, "c")
    );
}

/// A named group is a shape too: `through=` measures to its page-box centre.
#[test]
fn through_a_named_group_means_its_box_centre() {
    let fig = ok(
        "draw group() | name('g') { draw rect([0, 0],[40, 40]) | fill('text') | stroke('none'); }
 draw circle([100, 20]) | through('g') | name('c') | fill('text') | stroke('none');
 draw point(anchor('c','east'),'p');",
    );
    assert!((named_radius(&fig, "c") - 80.0).abs() < 1e-4);
    assert!((fig.names["p"].at().x - 180.0).abs() < 1e-3);
    assert!((fig.names["p"].at().y - 20.0).abs() < 1e-3);
}

/// The radius is measured to where the point **is**, not to where the group's
/// transform would put it: a name is a place on the page. So a circle inside a
/// scaled group still goes through `b` where `b` was drawn — while `r=` written
/// in that group is a length of the group, and does scale.
#[test]
fn the_circle_goes_through_the_drawn_point() {
    let fig = ok("draw point([0, 0],'a');
 draw point([10, 0],'b');
 draw group() | scale(3) { draw circle('a') | through('b') | name('c'); }");
    assert!(
        (named_radius(&fig, "c") - 10.0).abs() < 1e-3,
        "画出来的 b 在 10 处，半径就是 10：{}",
        named_radius(&fig, "c")
    );
    let written = ok("draw group() | scale(3) { draw circle([0, 0],10); }");
    assert!(
        (radius(&written) - 30.0).abs() < 1e-3,
        "`r=` 是这组自己的长度，跟着缩：{}",
        radius(&written)
    );
}

/// Both points inside the group: the radius grows with them, because the two
/// places themselves are three times further apart.
#[test]
fn two_points_of_the_same_group_carry_their_own_distance() {
    let fig = ok("draw group() | scale(3) {
 draw point([0, 0],'a');
 draw point([10, 0],'b');
 draw circle('a') | through('b') | name('c');
 }");
    assert!(
        (named_radius(&fig, "c") - 30.0).abs() < 1e-3,
        "两点都在组里，距离本来就是 30：{}",
        named_radius(&fig, "c")
    );
}

/// One radius, said once: two ways to write it is one too many.
#[test]
fn a_radius_cannot_be_written_and_reached_at_once() {
    let message =
        err("draw point([10, 0],'b');\ndraw circle([0, 0],10) | through('b');");
    assert!(
        message.contains("`circle` cannot use both `r` and `through`"),
        "{message}"
    );
}

/// `fit` measures what it wraps; `through` measures between two points.
#[test]
fn through_is_not_a_way_to_fit_a_circle() {
    let message = err("draw point([0, 0],'a');
 draw circle('a') | fit() | through('a');");
    assert!(message.contains("derives its radius"), "{message}");
}

/// The value is a name, not a pair of numbers: a radius written as `(3, 4)`
/// would be two numbers made into one, and no such thing is a distance.
#[test]
fn through_takes_a_name() {
    let message = err("draw point([0, 0],'a');\ndraw circle('a') | through(5);");
    assert!(
        message.contains("`circle` key `through=` requires a name"),
        "{message}"
    );
}

/// Without a radius there is no circle to draw, and the message says which two
/// ways there are to give one.
#[test]
fn a_circle_still_needs_a_radius() {
    let message = err("draw circle([0, 0]) | style('plain');");
    assert!(
        message
            .contains("`circle` requires a radius, `through`, `fit`, `text` or `math`"),
        "{message}"
    );
}

/// The centre is where it was asked for, and the anchor table is the circle's
/// own — `east` on the rim, not on the corner of a box around it.
#[test]
fn the_centre_stays_put() {
    let fig = ok(
        "draw point([0, 0],'a');\ndraw point([0, 8],'b');\ndraw circle('a') | through('b') | name('c');",
    );
    let east = match fig.names.get("c") {
        Some(Place::Shape(s)) => s.anchor("east").expect("east"),
        other => panic!("{other:?}"),
    };
    assert!((east.x - 8.0).abs() < 1e-4, "east 在 8 处：{east:?}");
    assert!(east.y.abs() < 1e-4, "{east:?}");
}
