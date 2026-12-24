//! Where an arrow may go, and which way it points.
//!
//! The diagnostics half is the rule in `docs/HELIXLANG.md` §3.1: an `arrow` on
//! a shape with no ends is an error instead of
//! being accepted and silently dropped. A path with no length is not: TikZ puts
//! its tips on that spot, pointing up (`tests/tips_when.rs`).

use helixlang::{Diag, compile};

/// The tip-to-base direction of every arrow head in a document, in SVG
/// coordinates (y down). A head is the one path that closes with `Z`.
fn head_vectors(svg: &str) -> Vec<(f32, f32)> {
    svg.lines()
        .filter(|line| line.starts_with("<path") && line.contains(" Z\""))
        .map(|line| {
            let d = line
                .split("d=\"")
                .nth(1)
                .expect("a path has d")
                .split('"')
                .next()
                .expect("d is quoted");
            let nums: Vec<f32> = d
                .split(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().expect("a number"))
                .collect();
            let (tip, left, right) =
                ((nums[0], nums[1]), (nums[2], nums[3]), (nums[4], nums[5]));
            let base = ((left.0 + right.0) * 0.5, (left.1 + right.1) * 0.5);
            let (dx, dy) = (tip.0 - base.0, tip.1 - base.1);
            let len = dx.hypot(dy);
            (dx / len, dy / len)
        })
        .collect()
}

fn compile_ok(src: &str) -> helixlang::Figure {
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

fn ok(src: &str) {
    if let Err(diags) = compile(src) {
        panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        );
    }
}

#[test]
fn a_closed_shape_has_no_ends_to_hang_an_arrow_on() {
    for (src, shape) in [
        ("draw rect([0, 0],[10, 10]) | arrow('end');", "`rect`"),
        ("draw circle([5, 5],5) | arrow('end');", "`circle`"),
        (
            "draw wedge([0, 0]) | inner(4) | outer(8) | from(0) | to(90) | arrow('end');",
            "`wedge`",
        ),
        ("draw point([1, 1],'p') | dot() | arrow('end');", "`point`"),
        ("draw text([0, 0],\"x\") | arrow('end');", "`text`"),
        ("draw math([0, 0],\"x^2\") | arrow('end');", "`math`"),
        (
            "draw tree([0, 0],\"(A,B);\") | depth(100) | arrow('end');",
            "`tree`",
        ),
        (
            "draw line([0, 0],[10, 0],[10, 10]) | close() | arrow('end');",
            "A closed `line`",
        ),
    ] {
        let d = diags(src);
        assert_eq!(d.len(), 1, "{src} → {d:?}");
        assert!(d[0].msg.contains(shape), "{src} → {}", d[0].msg);
        assert!(
            d[0].msg.contains("has no endpoints to draw an arrow"),
            "{src} → {}",
            d[0].msg
        );
        assert_eq!(d[0].line, 1, "{src} should be reported on its own line");
    }
}

#[test]
fn an_arrow_inherited_from_a_style_is_still_reported() {
    let d = diags(
        "style f = options() | arrow('end');\ndraw rect([0, 0],[10, 10]) | style('f');",
    );
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].msg.contains("`rect`"), "{}", d[0].msg);
    assert_eq!(
        d[0].line, 2,
        "the arrow arrives from the style, the shape is here"
    );
}

/// A path whose points all sit on one spot used to be an error here. TikZ has
/// an answer for it — the tips go on the spot, pointing up
/// (`pgfmanual-en-tikz-arrows.tex:188-193`) — so the rule moved to
/// `tests/tips_when.rs`, and only `tips("proper")` silences them there.
#[test]
fn an_arrow_on_a_path_with_no_length_is_not_an_error() {
    for src in [
        "draw line([0, 0],[0, 0]) | arrow('end');",
        "draw arc([0, 0]) | r(10) | from(0) | to(0) | arrow('end');",
        "draw curve([0, 0],[0, 0],[0, 0],[0, 0]) | arrow('end');",
        "draw bend([0, 0],[0, 0]) | angle(45) | arrow('end');",
    ] {
        ok(src);
    }
}

/// 尖不挂在描边上：不写描边时它照样画，图里只剩它自己。这条与「只有尖的一条路
/// 径」同一条口径，细节钉在 `tests/tip_ink.rs`。
#[test]
fn an_arrow_needs_no_stroke_to_be_drawn() {
    ok("draw line([0, 0],[10, 0]) | arrow('end') | stroke('none');");
    ok("draw bend([0, 0],[10, 0]) | angle(30) | arrow('both') | stroke('none');");
}

#[test]
fn arrows_on_open_paths_are_accepted() {
    ok("draw line([0, 0],[10, 0]) | arrow('end');");
    ok("draw line([0, 0],[10, 0]) | arrow('end') | stroke('text');");
    ok("draw line([0, 0],[10, 0],[0, 0]) | arrow('both') | stroke('text');");
    ok("draw curve([0, 0],[3, 3],[7, 3],[10, 0]) | arrow('end') | stroke('text');");
    ok("draw spline([0, 0],[5, 8],[10, 0]) | arrow('end') | stroke('text');");
    ok("draw arc([0, 0]) | r(10) | from(0) | to(90) | arrow('end') | stroke('text');");
    ok("draw bend([0, 0],[10, 0]) | angle(30) | arrow('both') | stroke('text');");
    ok("draw parabola([0, 0],[10, 0]) | height(4) | arrow('end') | stroke('text');");
    ok("draw brace([0, 0],[10, 0]) | amp(4) | arrow('end') | stroke('text');");
    // A loop with no chord is not the zero-length case either: only its start
    // is blind, and `at` still has a heading there.
    ok("draw curve([0, 0],[0, 0],[100, 100],[0, 0]) | arrow('both') | stroke('text');");
}

#[test]
fn an_arrow_that_cannot_fit_its_endpoint_segment_is_rejected() {
    let src = "draw line([0, 0],[10, 0]) | arrow(\"-{Stealth[length=40, open]}\");";
    let d = diags(src);
    assert_eq!(d.len(), 1, "{src} → {d:?}");
    assert!(
        d[0].msg.contains("The arrow tip needs clipping by"),
        "{}",
        d[0].msg
    );
    assert_eq!(d[0].line, 1, "the diagnostic should point at the path");
}

#[test]
fn a_polyline_arrow_can_cut_back_across_its_last_segment() {
    let f = compile_ok(
        "draw line([0, 0],[100, 0],[101, 0]) | arrow(\"-{Stealth[length=10, open]}\");",
    );
    let helixlang::Item::Line { pts, .. } = &f.items[0] else {
        panic!("expected a polyline");
    };
    assert!(pts.last().unwrap().x < 100.0, "{pts:?}");
}

#[test]
fn two_arrow_stacks_that_overlap_are_rejected() {
    let d = diags(
        "draw line([0, 0],[10, 0]) | arrow(\"Stealth[length=10, open]-Stealth[length=10, open]\");",
    );
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(d[0].msg.contains("path length"), "{}", d[0].msg);
}

/// A cubic with `c1 == p0` and `p3 == p0` has length but no first derivative at
/// its start. The head must point along `c2 - c1`; before that it collapsed onto
/// its own tip, which `head_vectors` would divide by zero on.
#[test]
fn a_looping_curve_head_does_not_collapse() {
    let svg = helixlang::svg::to_svg(&compile_ok(
        "draw curve([0, 0],[0, 0],[100, 100],[0, 0]) | arrow('both') | stroke('text');",
    ));
    let heads = head_vectors(&svg);
    assert_eq!(heads.len(), 2, "{svg}");
    for h in &heads {
        assert!(
            h.0.is_finite() && h.1.is_finite(),
            "collapsed head: {h:?}\n{svg}"
        );
        assert!((h.0.hypot(h.1) - 1.0).abs() < 1e-4, "not unit: {h:?}");
    }
}

#[test]
fn a_curve_arrow_follows_the_tangent_and_lands_on_the_flipped_side() {
    // `bend` (0,0) → (10,0) at 60°: the control points sit 3.915 out at 60° and
    // 120°, so the end tangent is (0.5, −0.866) — 60° below the chord. In SVG
    // that is down-right, not the chord's straight right.
    let svg = helixlang::svg::to_svg(&compile_ok(
        "draw bend([0, 0],[10, 0]) | angle(60) | arrow('end') | stroke('text');",
    ));
    let heads = head_vectors(&svg);
    assert_eq!(heads.len(), 1, "one head, got {heads:?}\n{svg}");
    // The head is put back on the end by walking out along the curve from
    // where the line stopped, which takes its turning from
    // `geom::curvature` — an average over half a unit of the path. On a bend
    // this sharp a walk of the ink the head hides in lands a degree or two off
    // the tangent at the end, so the tolerance here is looser than on the arc
    // below: what it holds is that the head follows the curve, not the chord.
    assert!((heads[0].0 - 0.5).abs() < 0.03, "x {:?}", heads[0]);
    assert!((heads[0].1 - 0.866).abs() < 0.03, "y {:?}", heads[0]);
}

#[test]
fn an_arc_gets_a_head_along_its_end_tangent() {
    let svg = helixlang::svg::to_svg(&compile_ok(
        "draw arc([0, 0]) | r(10) | from(0) | to(90) | arrow('end') | stroke('text');",
    ));
    let heads = head_vectors(&svg);
    assert_eq!(heads.len(), 1, "an arc used to get no head at all\n{svg}");
    // At 90° the tangent is (−1, 0): straight left, in both channels.
    assert!((heads[0].0 + 1.0).abs() < 0.01, "{:?}", heads[0]);
    assert!(heads[0].1.abs() < 0.01, "{:?}", heads[0]);
}

#[test]
fn both_ends_of_a_line_get_a_head() {
    let svg = helixlang::svg::to_svg(&compile_ok(
        "draw line([0, 0],[10, 0]) | arrow('both') | stroke('text');",
    ));
    assert_eq!(head_vectors(&svg).len(), 2);
}

/// Filling closes the ends with the chord, and a closed shape has no ends to
/// aim a head at — the same line as an arrow on a `rect` (docs, §10.3).
#[test]
fn an_arc_cannot_be_filled_and_arrowed() {
    let d = diags(
        "draw arc([0, 0]) | r(10) | from(0) | to(90) | fill('accent') | arrow('end') | stroke('text');",
    );
    assert_eq!(d.len(), 1, "{d:?}");
    assert!(
        d[0].msg.contains("`fill`") && d[0].msg.contains("`arrow`"),
        "{}",
        d[0]
    );
    // Either one alone is fine: a filled arc is a segment, a stroked one is a
    // line with two ends.
    ok("draw arc([0, 0]) | r(10) | from(0) | to(90) | fill('accent');");
    ok("draw arc([0, 0]) | r(10) | from(0) | to(90) | arrow('end') | stroke('text');");
}

#[test]
fn arrow_none_disables_inherited_heads_on_paths_without_ends() {
    for statement in [
        "draw rect([0,0],[20,10])",
        "draw circle([0,0],10)",
        "draw ellipse([0,0]) | size([20,10])",
        "draw line([0,0],[20,0],[20,10]) | close()",
        "draw spline([0,0],[10,10],[20,0]) | close()",
        "draw arc([0,0]) | r(10) | from(0) | to(90) | fill('accent')",
        "draw grid([0,0],[20,20],10)",
        "draw text([0,0],\"label\")",
    ] {
        ok(&format!(
            "style tipped= options() | arrow('end'); {statement} | style('tipped') | arrow('none');"
        ));
    }
    ok(
        "style tipped= options() | arrow('end'); draw paths() | style('tipped') | arrow('none') { draw circle([0,0],10); };",
    );
}
