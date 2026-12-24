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
        "point polar(0,60) name=e; point polar(90,60) name=n; point polar(180,60) name=w;
                  point polar(270,60) name=s;",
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
    let fig = ok("point polar(30,90) name=p; point polar(0,0) name=o;");
    close(named(&fig, "p"), P::new(77.942, 45.0));
    close(named(&fig, "o"), P::new(0.0, 0.0));
}

/// A full turn is a full turn: `390` and `30` are the same ray, and a negative
/// angle counts backwards instead of being refused.
#[test]
fn an_angle_may_wrap_or_count_backwards() {
    let fig = ok("point polar(390,60) name=round; point polar(-330,60) name=back;");
    close(named(&fig, "round"), P::new(51.9615, 30.0));
    close(named(&fig, "back"), P::new(51.9615, 30.0));
}

/// TikZ mirrors on a negative radius (`pgfcorepoints.code.tex:646` just
/// multiplies), and a mirrored figure looks deliberate. Ours refuses and says
/// what to write instead, because the radius is usually a computed number and a
/// negative one is nearly always a mistake in that computation.
#[test]
fn a_negative_radius_is_refused_with_the_angle_that_replaces_it() {
    for source in [
        "line [0, 0] polar(30,-5);",
        "30 as @a; circle polar(@a,-abs(5)) r=1;",
        "30 as @a; line [0,0] [10,0] turn(polar(@a,-abs(5)));",
    ] {
        let message = err(source);
        assert!(
            message.contains("Polar radius cannot be negative")
                && message.contains("180"),
            "{source}: {message}"
        );
    }
}

/// A polar coordinate is an atom like any other, so it may sit on the right of
/// `-|` and `!t!`: `(0, 0 -| 30:60)` is the point on y=0 under the ray.
#[test]
fn a_polar_coordinate_is_an_operand_like_any_other() {
    let fig = ok("line [0, 0] xy(polar(30,60),[0, 0]) name=l;");
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("应该是一条线，实际是 {:?}", fig.items[0]);
    };
    close(pts[1], P::new(51.9615, 0.0));
}

/// Written in the statement's frame: inside `group rotate=90` the ray starts
/// from the group's origin and turns with it, so `(0:60)` lands on `(0, 60)`.
#[test]
fn a_turned_group_turns_the_ray() {
    let fig = ok("group rotate=90 { point polar(0,60) name=p; }");
    close(named(&fig, "p"), P::new(0.0, 60.0));
}

/// The origin is the group's own: `at=(100, 100)` moves the ray's start, not
/// just its end.
#[test]
fn the_ray_starts_at_the_statements_origin() {
    let fig = ok("group at=[100, 100] { point polar(0,60) name=p; }");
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
    let turned = ok("group rotate=90 { point polar(30,60) name=p; }");
    close(named(&turned, "p"), P::new(-30.0, 51.9615));
    let written = ok("point [-30, 51.9615] name=p;");
    close(named(&written, "p"), P::new(-30.0, 51.9615));
}

/// The tangent example on manual page 143 (`pgfmanual-en-tikz-coordinates.tex:623-634`):
/// a point at `(3, 2)`, a circle of radius 20pt at `(1, 1)`, and the red path
/// `(a) -- (tangent 1) -- (c.center) -- (tangent 2) -- cycle`.
///
/// A tangent point is a fold of four numbers. With `u = (P - C)/d` and
/// `d = |P - C|` it is `C + (r²/d)·u ± (r·√(d² - r²)/d)·u⊥`; the manual's `P`
/// and `C` are fixed, so the two points are two expressions and no coordinate
/// system has to be added.
///
/// `r` is 20pt plus half a line width, because TikZ takes the tangent on the
/// circle through the node's `east` anchor (`tikzlibrarycalc.code.tex:441-449`)
/// and that anchor carries the default `outer sep`. With the manual's 0.4pt
/// line: 20.2pt = 42.6 px. Page 143 measures the two points at
/// `(54.045, 102.174)` and `(90.164, 29.931)`; the folds land within 0.02 px.
#[test]
fn a_tangent_from_a_point_to_a_circle_is_two_folds() {
    let fig = ok(
        "60 as @cx; 60 as @cy; 42.6 as @r;
         120 as @dx; 60 as @dy;
         sqrt(@dx*@dx + @dy*@dy) as @d;
         @r*@r / @d as @along;
         @r * sqrt(@d*@d - @r*@r) / @d as @side;
         point [@cx + @along*@dx/@d - @side*@dy/@d, @cy + @along*@dy/@d + @side*@dx/@d] name=t1;
         point [@cx + @along*@dx/@d + @side*@dy/@d, @cy + @along*@dy/@d - @side*@dx/@d] name=t2;",
    );
    let t1 = named(&fig, "t1");
    let t2 = named(&fig, "t2");
    for (name, p, pdf) in [
        ("t1", t1, P::new(54.045, 102.174)),
        ("t2", t2, P::new(90.164, 29.931)),
    ] {
        assert!(
            (p.x - pdf.x).abs() < 0.02 && (p.y - pdf.y).abs() < 0.02,
            "{name} 落在 ({}, {})，第 143 页量的是 ({}, {})",
            p.x,
            p.y,
            pdf.x,
            pdf.y
        );
    }
    // Both are on the circle and both radii are square to the tangent they end.
    let c = P::new(60.0, 60.0);
    let p = P::new(180.0, 120.0);
    for t in [t1, t2] {
        let (rx, ry) = (t.x - c.x, t.y - c.y);
        let (sx, sy) = (t.x - p.x, t.y - p.y);
        assert!(
            ((rx * rx + ry * ry).sqrt() - 42.6).abs() < 1e-3,
            "切点不在圆上"
        );
        assert!((rx * sx + ry * sy).abs() < 0.02, "半径与切线不垂直");
    }
}

/// The barycentric diagram on manual page 140 (`pgfmanual-en-tikz-coordinates.tex:341-350`):
/// three corners at polar positions and ten labels at weighted averages of them.
/// A barycentric point is `(a1*v1+...)/(a1+...)`; the corners are three fixed numbers,
/// so each label is two expressions away. The picture is drawn with `point` and
/// `text` plus a closed `line`: no coordinate system has to be added.
///
/// The ten positions are checked against the PDF's vector text boxes on page 140:
/// every horizontal coordinate agrees to the last digit; the printed glyph boxes
/// sit 0.64-1.46pt lower because their centre is the box centre, not the baseline
/// the label is written at.
#[test]
fn a_barycentric_diagram_is_ten_weighted_averages() {
    let fig = ok(
        "0 as @cx; 180 as @cy;
         180 * cos_deg(210) as @sx; 180 * sin_deg(210) as @sy;
         180 * cos_deg(-30) as @fx; 180 * sin_deg(-30) as @fy;
         point [@cx, @cy] name=content;
         point [@sx, @sy] name=structure;
         point [@fx, @fy] name=form;
         line 'content' 'structure' 'form' close stroke=text_dim width=2;
         point [(0.5*@cx + 0.1*@sx + 1*@fx)/1.6, (0.5*@cy + 0.1*@sy + 1*@fy)/1.6] name=postscript;
         point [(1*@cx + 0*@sx + 0.4*@fx)/1.4, (1*@cy + 0*@sy + 0.4*@fy)/1.4] name=dvi;
         point [(0.5*@cx + 0.5*@sx + 1*@fx)/2, (0.5*@cy + 0.5*@sy + 1*@fy)/2] name=pdf;
         point [(0*@cx + 0.25*@sx + 1*@fx)/1.25, (0*@cy + 0.25*@sy + 1*@fy)/1.25] name=css;
         point [(0.5*@cx + 1*@sx + 0*@fx)/1.5, (0.5*@cy + 1*@sy + 0*@fy)/1.5] name=xml;
         point [(0.5*@cx + 1*@sx + 0.4*@fx)/1.9, (0.5*@cy + 1*@sy + 0.4*@fy)/1.9] name=html;
         point [(1*@cx + 0.2*@sx + 0.8*@fx)/2, (1*@cy + 0.2*@sy + 0.8*@fy)/2] name=tex;
         point [(1*@cx + 0.6*@sx + 0.8*@fx)/2.4, (1*@cy + 0.6*@sy + 0.8*@fy)/2.4] name=latex;
         point [(0.8*@cx + 0.8*@sx + 1*@fx)/2.6, (0.8*@cy + 0.8*@sy + 1*@fy)/2.6] name=word;
         point [(1*@cx + 0.05*@sx + 0.05*@fx)/1.1, (1*@cy + 0.05*@sy + 0.05*@fy)/1.1] name=ascii;",
    );
    close(named(&fig, "content"), P::new(0.0, 180.0));
    close(named(&fig, "structure"), P::new(-155.8846, -90.0));
    close(named(&fig, "form"), P::new(155.8846, -90.0));
    close(named(&fig, "postscript"), P::new(87.6851, -5.6250));
    close(named(&fig, "dvi"), P::new(44.5384, 102.8571));
    close(named(&fig, "pdf"), P::new(38.9711, -22.5000));
    close(named(&fig, "css"), P::new(93.5307, -90.0000));
    close(named(&fig, "xml"), P::new(-103.923, 0.0));
    close(named(&fig, "html"), P::new(-49.2267, -18.9474));
    close(named(&fig, "tex"), P::new(46.7654, 45.0000));
    close(named(&fig, "latex"), P::new(12.9904, 22.5000));
    close(named(&fig, "word"), P::new(11.9911, -6.9231));
    close(named(&fig, "ascii"), P::new(0.0, 155.4545));
}
