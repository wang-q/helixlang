//! `lerp`, `toward` and `foot` correspond to the constructions in TikZ's
//! `calc` library. A fraction is defined even for coincident endpoints.
//! An absolute distance needs a direction. A perpendicular lands on the
//! infinite line and can fall outside the segment.

use helixlang::{Figure, P, Place, compile};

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

fn named(fig: &Figure, name: &str) -> P {
    match fig.names.get(name) {
        Some(Place::Point(p)) => *p,
        other => panic!("`{name}` 应该是一个点，实际是 {other:?}"),
    }
}

fn close(a: P, b: P) {
    assert!(
        (a.x - b.x).abs() < 1e-3 && (a.y - b.y).abs() < 1e-3,
        "({}, {}) 应该是 ({}, {})",
        a.x,
        a.y,
        b.x,
        b.y
    );
}

/// For a fixed `lerp` fraction the result follows a moving endpoint.
#[test]
fn a_share_is_still_a_share() {
    let fig = ok(
        "draw point([0, 0],'a'); draw point([200, 0],'b'); draw point(lerp('a','b',0.5),'m');",
    );
    close(named(&fig, "m"), P::new(100.0, 0.0));
}

/// `toward` keeps the same distance when the endpoint moves along the ray.
#[test]
fn a_length_is_read_from_the_start_not_from_the_other_end() {
    let fig = ok("draw point([0, 0],'a');
         draw point([200, 0],'near');
         draw point([400, 0],'far');
         draw point(toward('a','near',60),'one');
         draw point(toward('a','far',60),'two');");
    close(named(&fig, "one"), P::new(60.0, 0.0));
    close(named(&fig, "two"), P::new(60.0, 0.0));
}

/// The length is the straight distance to a point, not a walk: a diagonal ray is
/// measured along itself, so the two legs are `60·cos` and `60·sin`.
#[test]
fn a_length_follows_the_ray_it_is_measured_on() {
    let fig = ok(
        "draw point([0, 0],'a'); draw point([300, 300],'b'); draw point(toward('a','b',60),'p');",
    );
    close(named(&fig, "p"), P::new(42.4264, 42.4264));
}

/// Both `toward` and `lerp` can extend the ray beyond the second point.
#[test]
fn a_length_may_pass_the_far_end() {
    let fig = ok(
        "draw point([0, 0],'a'); draw point([30, 0],'b'); draw point(toward('a','b',60),'p');",
    );
    close(named(&fig, "p"), P::new(60.0, 0.0));
}

/// A negative length walks the same ray in the opposite direction.
#[test]
fn a_negative_length_walks_backwards_from_the_start() {
    let fig = ok(
        "draw point([0, 0],'a'); draw point([200, 0],'b'); draw point(toward('a','b',-60),'p');",
    );
    close(named(&fig, "p"), P::new(-60.0, 0.0));
}

/// `toward("a","b",60,90)` turns the ray a quarter turn counterclockwise.
#[test]
fn a_turn_swings_the_ray_counterclockwise() {
    let fig = ok(
        "draw point([0, 0],'a'); draw point([200, 0],'b'); draw point(toward('a','b',60,90),'p');",
    );
    close(named(&fig, "p"), P::new(0.0, 60.0));
}

/// The turn is a rotation of the ray, so the length survives it: turning by
/// `0` is the same point, and `45` lands the same distance out.
#[test]
fn a_turn_keeps_the_length() {
    let fig = ok("draw point([0, 0],'a'); draw point([200, 0],'b');
         draw point(toward('a','b',60,0),'same');
         draw point(toward('a','b',60,45),'diag');");
    close(named(&fig, "same"), P::new(60.0, 0.0));
    close(named(&fig, "diag"), P::new(42.4264, 42.4264));
}

/// A share can be turned too: half the segment, then a quarter turn about the
/// start. This is the manual's "midpoint of A and B, turned 90° about A".
#[test]
fn a_share_can_be_turned_as_well() {
    let fig = ok(
        "draw point([0, 0],'a'); draw point([200, 0],'b'); draw point(lerp('a','b',0.5,90),'m');",
    );
    close(named(&fig, "m"), P::new(0.0, 100.0));
}

/// Check `foot("a","b","c")` against a dot product on the diagonal.
#[test]
fn a_projection_lands_on_the_line() {
    let fig = ok(
        "draw point([0, 0],'b'); draw point([90, 90],'c'); draw point([60, 0],'a');
         draw point(foot('a','b','c'),'foot');",
    );
    close(named(&fig, "foot"), P::new(30.0, 30.0));
    let message = err("draw point(foot('a',(b),'c'),'foot');");
    assert!(message.contains("at `b` (Syntax)"), "{message}");
}

/// The line, not the segment: a foot beyond the far end is an answer, not a
/// refusal. TikZ drops it on the infinite line and so do we.
#[test]
fn a_projection_may_land_outside_the_segment() {
    let fig = ok(
        "draw point([0, 0],'b'); draw point([100, 0],'c'); draw point([-40, 30],'a');
         draw point(foot('a','b','c'),'foot');",
    );
    close(named(&fig, "foot"), P::new(-40.0, 0.0));
}

/// A projection is an atom like any other, so it can head a chain: the foot,
/// then across to somewhere else.
#[test]
fn a_projection_can_start_a_chain() {
    let fig = ok(
        "draw point([0, 0],'b'); draw point([100, 0],'c'); draw point([30, 70],'a');
         draw point(offset(foot('a','b','c'),[0, 20]),'p');",
    );
    close(named(&fig, "p"), P::new(30.0, 20.0));
}

/// Distances use logical pixels, with no suffix on the expression.
#[test]
fn lengths_reject_unit_suffixes() {
    for unit in ["cm", "mm"] {
        let src = format!("draw line([0,0],toward([0,0],[60,0],1{unit}));");
        let message = err(&src);
        assert!(
            message.contains(&format!("at `{unit}` (Syntax)")),
            "{message}"
        );
    }
}

/// A length needs a ray. Two points at the same place have no direction, and a
/// point drawn at the start pretending otherwise is a picture that lies.
#[test]
fn a_length_on_an_empty_ray_is_refused() {
    let message = err("draw point([0, 0],'a'); draw line('a',toward('a','a',60));");
    assert!(
        message.contains("`toward` requires a direction"),
        "报错要说明这条射线没有方向，实际是：{message}"
    );
}

/// A share of an empty ray is not an error: half of nothing is the same point,
/// so the diag is reserved for the case that is really undefined.
#[test]
fn a_share_of_an_empty_ray_is_the_point_itself() {
    let fig = ok("draw point([0, 0],'a'); draw point(lerp('a','a',0.5),'m');");
    close(named(&fig, "m"), P::new(0.0, 0.0));
}

/// A line is named by two points; when they coincide there is nothing to drop a
/// perpendicular on, and the message says so instead of drawing at the origin.
#[test]
fn a_projection_needs_a_line() {
    let message = err(
        "draw point([0, 0],'b'); draw point([40, 40],'a'); draw line('b',foot('a','b','b'));",
    );
    assert!(
        message.contains("A projection needs a line"),
        "报错要说明这条线不存在，实际是：{message}"
    );
}

/// `anchor("a",30)` is the place a ray at thirty degrees leaves the box — the same
/// border the path trimming uses. On an 80×60 box the ray hits the east side
/// before the north one, so the point is on the right edge, above the middle.
#[test]
fn an_angle_anchor_leaves_the_border() {
    let fig = ok(
        "draw rect([0, 0]) | size([80, 60]) | name('b'); draw point(anchor('b',30),'p');",
    );
    // The box is centred on (0, 0) with half-axes 40 and 30.
    close(named(&fig, "p"), P::new(40.0, 23.094));
}

/// Forty-five degrees on a square hits the corner exactly, because both half
/// axes are reached at the same distance: `(40, 40)`.
#[test]
fn an_angle_anchor_on_a_corner_is_the_corner() {
    let fig = ok(
        "draw rect([0, 0]) | size([80, 80]) | name('b'); draw point(anchor('b',45),'p');",
    );
    close(named(&fig, "p"), P::new(40.0, 40.0));
}

/// On a box that is not square the ray meets the nearer side first, so the
/// angle anchor is on an edge, not at the corner the angle points at: 45° on an
/// 80×60 box leaves the top edge at `(30, 30)`.
#[test]
fn an_angle_anchor_stops_at_the_side_it_meets_first() {
    let fig = ok(
        "draw rect([0, 0]) | size([80, 60]) | name('b'); draw point(anchor('b',45),'p');",
    );
    close(named(&fig, "p"), P::new(30.0, 30.0));
}

/// A circle's angle anchor is on the rim, not on a box around it — the same rule
/// `anchor("b","east")` follows.
#[test]
fn an_angle_anchor_on_a_circle_is_on_the_rim() {
    let fig = ok("draw circle([0, 0],50) | name('c'); draw point(anchor('c',90),'p');");
    close(named(&fig, "p"), P::new(0.0, 50.0));
}

/// The angle is read in the shape's own frame, so a turned box has its anchors
/// turned with it: a box turned a quarter turn sends `a.0` upwards.
#[test]
fn a_turned_shape_turns_its_angle_anchors() {
    let fig = ok(
        "draw group() | rotate(90) { draw rect([0, 0]) | size([80, 60]) | name('b'); }
                  draw point(anchor('b',0),'p');",
    );
    close(named(&fig, "p"), P::new(0.0, 40.0));
}

/// A bare point has no border for a ray to leave, and the message says which
/// mistake it is rather than reporting a missing anchor word.
#[test]
fn an_angle_anchor_on_a_bare_point_is_refused() {
    let message =
        err("draw point([0, 0],'a'); draw line(anchor('a',30),anchor('a',30));");
    assert!(
        message.contains("is a point and has no anchors"),
        "报错要说明点没有方位，实际是：{message}"
    );
}

/// An anchor on a path and one on an unknown name fail differently,
/// just as `on_path` distinguishes a shape from an unknown path.
#[test]
fn an_angle_anchor_on_a_path_names_the_path() {
    let message =
        err("draw line([0, 0],[60, 60]) | name('l'); draw circle(anchor('l',30),3);");
    assert!(
        message.contains("is a path, which only supports")
            && message.contains("on_path('l', t)"),
        "报错要说明这个名字是一条路径，实际是：{message}"
    );
}
