//! `(30:60)`: a point by angle and distance (`docs/DESIGN.md` §极坐标).
//!
//! TikZ has two polar systems because it has two kinds of number: with a unit
//! (`(30:1cm)`) the radius is a length, without one (`(2,30:1)`) it is a
//! multiplier on the x and y unit vectors. We have one kind, so there is one
//! form and no way to write the wrong one: degrees counterclockwise from `+x`,
//! radius in the same pixels as every other length.
//!
//! What this file guards: the arithmetic, that a negative radius is refused
//! (TikZ allows it, and a mirror is a plausible-looking wrong picture), and that
//! a polar coordinate is written in the statement's own frame — a turned group
//! turns the ray with it, which is the same rule `-|` and `!t!` follow.

use helixlang::{Item, P, Place, compile};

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

fn named(fig: &helixlang::Figure, name: &str) -> P {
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

/// Ninety degrees is straight up, and y points up on this canvas: `(90:60)` is
/// `(0, 60)`, not `(0, -60)`.
#[test]
fn an_angle_is_degrees_counterclockwise_from_x() {
    let fig = ok(
        "point (0:60) name=e; point (90:60) name=n; point (180:60) name=w;
                  point (270:60) name=s;",
    );
    close(named(&fig, "e"), P::new(60.0, 0.0));
    close(named(&fig, "n"), P::new(0.0, 60.0));
    close(named(&fig, "w"), P::new(-60.0, 0.0));
    close(named(&fig, "s"), P::new(0.0, -60.0));
}

/// The radius is a length, not a fraction of something: thirty degrees at
/// ninety puts the point three quarters of the way out on both axes.
#[test]
fn the_radius_is_the_distance_from_the_origin() {
    let fig = ok("point (30:90) name=p; point (0:0) name=o;");
    close(named(&fig, "p"), P::new(77.942, 45.0));
    close(named(&fig, "o"), P::new(0.0, 0.0));
}

/// A full turn is a full turn: `390` and `30` are the same ray, and a negative
/// angle counts backwards instead of being refused.
#[test]
fn an_angle_may_wrap_or_count_backwards() {
    let fig = ok("point (390:60) name=round; point (-330:60) name=back;");
    close(named(&fig, "round"), P::new(51.9615, 30.0));
    close(named(&fig, "back"), P::new(51.9615, 30.0));
}

/// TikZ mirrors on a negative radius (`pgfcorepoints.code.tex:646` just
/// multiplies), and a mirrored figure looks deliberate. Ours refuses and says
/// what to write instead, because the radius is usually a computed number and a
/// negative one is nearly always a mistake in that computation.
#[test]
fn a_negative_radius_is_refused_with_the_angle_that_replaces_it() {
    let message = err("line (0, 0) (30:-5);");
    assert!(
        message.contains("半径是负数") && message.contains("(210:5)"),
        "报错要说明半径不能为负，并给出加 180° 的写法，实际是：{message}"
    );
}

/// A polar coordinate is an atom like any other, so it may sit on the right of
/// `-|` and `!t!`: `(0, 0 -| 30:60)` is the point on y=0 under the ray.
#[test]
fn a_polar_coordinate_is_an_operand_like_any_other() {
    let fig = ok("line (0, 0) (0, 0 -| 30:60) name=l;");
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("应该是一条线，实际是 {:?}", fig.items[0]);
    };
    close(pts[1], P::new(51.9615, 0.0));
}

/// Written in the statement's frame: inside `group rotate=90` the ray starts
/// from the group's origin and turns with it, so `(0:60)` lands on `(0, 60)`.
#[test]
fn a_turned_group_turns_the_ray() {
    let fig = ok("group rotate=90 { point (0:60) name=p; }");
    close(named(&fig, "p"), P::new(0.0, 60.0));
}

/// The origin is the group's own: `at=(100, 100)` moves the ray's start, not
/// just its end.
#[test]
fn the_ray_starts_at_the_statements_origin() {
    let fig = ok("group at=(100, 100) { point (0:60) name=p; }");
    close(named(&fig, "p"), P::new(160.0, 100.0));
}

/// A turned basis is a turned group, because a basis vector is a number here.
///
/// The manual's last `xyz polar` example sets `x={(0cm,1cm)}` and
/// `y={(-1cm,0cm)}` and draws `(30:1) … (180:1)`
/// (`pgfmanual-en-tikz-coordinates.tex:284-291`, page 139): the x-vector points
/// up and the y-vector points left, which is the default frame turned 90°. The
/// first vertex lands on `(-30, 51.96)` — half the x-vector in length, the same
/// way `(30:60)` turned 90° does. Writing those numbers is the whole of what a
/// basis would buy, so the two spellings have to agree to the last digit.
#[test]
fn a_turned_basis_is_a_turned_group() {
    let turned = ok("group rotate=90 { point (30:60) name=p; }");
    close(named(&turned, "p"), P::new(-30.0, 51.9615));
    let written = ok("point (-30, 51.9615) name=p;");
    close(named(&written, "p"), P::new(-30.0, 51.9615));
}
