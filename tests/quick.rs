//! `quick`: the tip's cheap way of shortening a curve.
//!
//! TikZ has two answers to "the line is not straight" and this one is the
//! simpler: instead of walking along the curve, the end slides back down the
//! tangent at the end, and the supports stay where they were — so the curve
//! inside them bends a little more (`pgfmanual-en-tikz-arrows.tex:1073-1130`).
//! Cubics follow the curve by default, as in the `bending` library. Sampled
//! waves default to the chord tangent (`docs/design/03-lines-and-tips.md`
//! and `tests/wave.rs`).

use helixlang::{Arrow, Item, P, Seg, TipMode, compile};

fn svg_of(src: &str) -> String {
    match compile(src) {
        Ok(f) => helixlang::svg::to_svg(&f),
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

fn figure(src: &str) -> helixlang::Figure {
    compile(src).unwrap_or_else(|d| {
        panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        )
    })
}

fn close(a: P, b: (f32, f32), tol: f32) -> bool {
    (a.x - b.0).abs() < tol && (a.y - b.1).abs() < tol
}

/// A quarter turn out to the east, whose end tangent is level. How much of the
/// line the tip gives up is its own `shorten`: the head's length, less its
/// inset, less the miter its notch's stroke leaves in front of that inset,
/// plus a quarter of the pen (`ir::Tip::shorten`). The tests read it from the
/// tip rather than writing it down, so the size table can move.
fn curve(mode: &str) -> helixlang::Figure {
    figure(&format!(
        "draw curve([-100, -50],[0, -50],[0, 0],[100, 0], stroke='gap', width=6, arrow=tip('Stealth', length=60, fill='none'{mode}));"
    ))
}

/// What the tip at the end of [`curve`] takes off the line.
fn cut(f: &helixlang::Figure) -> f32 {
    match &f.items[0] {
        Item::Curve { style, .. } => style.heads.end[0].shorten(6.0),
        other => panic!("expected a curve, got {other:?}"),
    }
}

/// The same for a head written at the start.
fn cut_start(f: &helixlang::Figure) -> f32 {
    match &f.items[0] {
        Item::Curve { style, .. } => style.heads.start[0].shorten(6.0),
        other => panic!("expected a curve, got {other:?}"),
    }
}

#[test]
fn the_end_slides_down_the_tangent_and_the_supports_stay() {
    let Item::Curve { p0, c1, c2, p3, .. } = &curve(", mode='quick'").items[0] else {
        panic!("expected a curve");
    };
    assert_eq!(
        (p0.x, p0.y),
        (-100.0, -50.0),
        "the other end is not touched"
    );
    assert!(
        close(*c1, (0.0, -50.0), 1e-3) && close(*c2, (0.0, 0.0), 1e-3),
        "the supports stay where they were written: {c1:?} {c2:?}"
    );
    // Back along the line to the second support point, which is the tangent at
    // the end; that line is horizontal here.
    let cut = cut(&curve(", mode='quick'"));
    assert!(
        close(*p3, (100.0 - cut, 0.0), 1e-2),
        "the end slides to (100 − {cut}, 0), it is at {p3:?}"
    );
}

#[test]
fn following_the_curve_reshapes_the_cubic_instead() {
    // The same end without `quick`: nothing is where it was written.
    let Item::Curve { c1, c2, p3, .. } = &curve("").items[0] else {
        panic!("expected a curve");
    };
    assert!(
        !close(*c1, (0.0, -50.0), 1.0) && !close(*c2, (0.0, 0.0), 1.0),
        "the cut along the curve moves both supports: {c1:?} {c2:?}"
    );
    let cut = cut(&curve(""));
    assert!(
        !close(*p3, (100.0 - cut, 0.0), 1.0),
        "and it stops at a different point: {p3:?}"
    );
}

#[test]
fn the_start_slides_the_same_way() {
    let f = figure(
        "draw curve([0, 0],[0, 50],[100, 50],[100, 0], stroke='gap', width=6, arrow=tip('Stealth', at='start', length=60, fill='none', mode='quick')) ;",
    );
    let Item::Curve { p0, c1, c2, p3, .. } = &f.items[0] else {
        panic!("expected a curve");
    };
    assert!(
        close(*c1, (0.0, 50.0), 1e-3) && close(*c2, (100.0, 50.0), 1e-3),
        "the supports stay: {c1:?} {c2:?}"
    );
    // The tangent at the start is the line to the first support point: up.
    let cut = cut_start(&f);
    assert!(
        close(*p0, (0.0, cut), 1e-2),
        "the start slides to (0, {cut}), it is at {p0:?}"
    );
    assert!(
        close(*p3, (100.0, 0.0), 1e-3),
        "the other end is not touched"
    );
}

#[test]
fn quick_beside_flex_is_flex_again() {
    // The outermost head makes the same cut when the inner one requests flex.
    let stacked = |mode: &str| {
        figure(&format!(
            "tip('Stealth', length=60, fill='none', mode='flex') as @head;
         draw curve([-100,-50],[0,-50],[0,0],[100,0], stroke='gap', width=6,
             arrow=[@head | with(mode='{mode}'), @head]);"
        ))
    };
    let Item::Curve {
        p0,
        c1,
        c2,
        p3,
        style,
        ..
    } = &stacked("quick").items[0]
    else {
        panic!("expected a curve");
    };
    let Item::Curve {
        p0: q0,
        c1: d1,
        c2: d2,
        p3: q3,
        ..
    } = &stacked("flex").items[0]
    else {
        panic!("expected a curve");
    };
    assert_eq!(
        ((p0.x, p0.y), (c1.x, c1.y), (c2.x, c2.y), (p3.x, p3.y)),
        ((q0.x, q0.y), (d1.x, d1.y), (d2.x, d2.y), (q3.x, q3.y)),
        "the quick one follows the flex"
    );
    assert!(
        !style.heads.cuts_quickly(Arrow::End),
        "and the end no longer cuts along its tangent"
    );
}

#[test]
fn a_straight_line_is_the_same_picture_written_either_way() {
    let plain = svg_of(
        "draw line([0, 0],[100, 0], stroke='gap', width=2, arrow=tip('Stealth', fill='none'));",
    );
    let quick = svg_of(
        "draw line([0, 0],[100, 0], stroke='gap', width=2, arrow=tip('Stealth', fill='none', mode='quick'));",
    );
    assert_eq!(plain, quick, "a line has no tangent to slide down");
}

#[test]
fn a_quick_cut_on_a_short_straight_polyline_does_not_fold_back() {
    let f = figure(
        "draw line([0,0],[5,0],[10,0], width=1,
            arrow=tip('Stealth', length=10, fill='none', mode='quick'));",
    );
    let Item::Line { pts, .. } = &f.items[0] else {
        panic!("expected a polyline");
    };
    assert!(pts.windows(2).all(|pair| pair[0].x < pair[1].x), "{pts:?}");
}

#[test]
fn a_quick_cut_that_fits_the_last_leg_keeps_the_bend() {
    let f = figure(
        "draw line([0,0],[0,60],[6,60], width=1,
            arrow=tip('Triangle', length=12, mode='quick'));",
    );
    let Item::Line { pts, .. } = &f.items[0] else {
        panic!("expected a polyline");
    };
    assert_eq!(pts[1], P::new(0.0, 60.0));
}

#[test]
fn a_quick_cut_past_a_short_leg_keeps_the_original_tangent() {
    // A normal cut would follow the bend onto the vertical leg.
    let f = figure(
        "draw line([0,0],[0,60],[1,60],[1,60], width=2,
            arrow=tip('Stealth', length=10, fill='none', mode='quick'));",
    );
    let Item::Line { pts, style, .. } = &f.items[0] else {
        panic!("expected a polyline");
    };
    let cut = style.heads.end[0].shorten(style.width);
    assert!(cut > 1.0);
    let (a, b) = (pts[pts.len() - 2], pts[pts.len() - 1]);
    assert!(close(b, (1.0 - cut, 60.0), 1e-3), "{pts:?}");
    assert!(a.x < b.x && a.y == b.y, "{pts:?}");
    assert_eq!(pts[0], P::new(0.0, 0.0));
}

#[test]
fn an_arc_is_the_same_picture_too() {
    // An arc's end can only move along the circle it is on, so there is no
    // second way: a `quick` on it changes nothing, down to the bytes.
    let plain = svg_of(
        "draw arc([0, 0], r=80, angle=[0,90], stroke='gap', width=3, arrow=tip('Stealth', fill='none'));",
    );
    let quick = svg_of(
        "draw arc([0, 0], r=80, angle=[0,90], stroke='gap', width=3, arrow=tip('Stealth', fill='none', mode='quick'));",
    );
    assert_eq!(plain, quick);
}

#[test]
fn the_tip_still_ends_where_the_path_did() {
    // The line gave up part of itself; a `Stealth` hangs by its point, which is
    // its own ink front, so that point sits on the end the path used to have:
    // `ir::Tip::lead` is zero here. The path's old end is `(100, 0)`, which is
    // where the tip's outline starts, and its notch stays behind that.
    let svg = svg_of(
        "draw curve([-100, -50],[0, -50],[0, 0],[100, 0], stroke='gap', width=6, arrow=tip('Stealth', length=60, fill='none', mode='quick')) ;",
    );
    let head = svg
        .lines()
        .filter(|l| l.starts_with("<path"))
        .nth(1)
        .expect("a tip after the curve");
    assert!(
        head.starts_with("<path d=\"M 100 -0 L 40 ") && head.contains(" L 59.5 -0 "),
        "the tip's point is at the path's old end: {head}"
    );
}

/// The middle of the last path in the document, read back into the figure's
/// frame (the writer flips y). A barb's outline starts and ends on its two
/// back corners, so their mean is the point its axis runs through.
fn last_axis(svg: &str) -> (f32, f32) {
    let line = svg.lines().rfind(|l| l.starts_with("<path")).unwrap();
    let d = line
        .split("d=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let nums: Vec<f32> = d
        .split(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<f32>().unwrap())
        .collect();
    let at = |i: usize| (nums[2 * i], -nums[2 * i + 1]);
    let (a, b) = (at(0), at(nums.len() / 2 - 1));
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

#[test]
fn stacked_tips_of_a_quick_end_leave_the_curve() {
    // The manual's second complaint: shifting along the tangent is fine for one
    // tip and wrong for three, because the third one no longer lies on the
    // curve (`pgfmanual-en-tikz-arrows.tex:1115-1129`). The end's tangent here
    // is level, so a stack that left the curve shows up as a y away from zero.
    let stack = |mode: &str| {
        let src = format!(
            "tip('to', mode='{mode}', sep=0) as @barb;
             draw curve([-100,-50],[0,-50],[0,0],[100,0], stroke='gap', width=4,
                 arrow=[@barb,@barb,@barb]);"
        );
        last_axis(&svg_of(&src))
    };
    let quick = stack("quick");
    let flex = stack("flex");
    assert!(
        quick.1.abs() < 0.5,
        "a quick stack slides down one line: {quick:?}"
    );
    assert!(
        flex.1.abs() > 1.0,
        // The barbs are the library's `3.75t` long, so a stack of three only
        // reaches back to where the curve has begun to turn: a little over a
        // unit of y is what the third one leaves the level tangent by.
        "a flex stack follows the curve, which turns here: {flex:?}"
    );
    assert!(
        quick.1.abs() < flex.1.abs() / 4.0,
        "the whole point of the manual's second picture"
    );
}

#[test]
fn each_end_of_a_spline_answers_for_itself() {
    // Two ends, two pieces: a `quick` at the start says nothing about the end,
    // which follows the curve as it always did.
    let f = figure(
        "tip('Stealth', length=40, fill='none') as @head;
         draw spline([0,0],[50,60],[100,0], stroke='gap', width=4,
             arrow=[@head | with(at='start', mode='quick'), @head]);",
    );
    let Item::Path { subpaths, style } = &f.items[0] else {
        panic!("expected a path");
    };
    let moved_start = subpaths[0].start;
    let segs = &subpaths[0].segs;
    assert!(style.heads.cuts_quickly(Arrow::Start));
    assert!(!style.heads.cuts_quickly(Arrow::End));
    // What the spline itself would have drawn, with no tips at all.
    let Item::Path { subpaths, .. } =
        &figure("draw spline([0, 0],[50, 60],[100, 0], stroke='gap', width=4);").items
            [0]
    else {
        panic!("expected a path");
    };
    let s = &subpaths[0].segs;
    let (Seg::Curve { c1, c2, .. }, Seg::Curve { c1: e1, c2: e2, .. }) =
        (&segs[0], &segs[segs.len() - 1])
    else {
        panic!("expected two curves");
    };
    let (Seg::Curve { c1: n1, c2: n2, .. }, Seg::Curve { c1: m1, c2: m2, .. }) =
        (&s[0], &s[s.len() - 1])
    else {
        panic!("expected two curves");
    };
    // The first piece keeps the supports it was written with.
    assert!(
        (c1.x - n1.x).abs() < 1e-3 && (c1.y - n1.y).abs() < 1e-3,
        "the first piece kept its supports: {c1:?} vs {n1:?}"
    );
    assert!(
        (c2.x - n2.x).abs() < 1e-3 && (c2.y - n2.y).abs() < 1e-3,
        "and its second one: {c2:?} vs {n2:?}"
    );
    let cut = style.heads.start[0].shorten(4.0);
    let handle_len = n1.x.hypot(n1.y);
    assert!(
        close(
            moved_start,
            (n1.x / handle_len * cut, n1.y / handle_len * cut),
            1e-2
        ),
        "quick follows the tangent beyond the first segment when needed: {:?}",
        moved_start
    );
    // The last piece was reshaped by the end's curve-following cut.
    assert!(
        (e1.x - m1.x).abs() > 0.5 || (e1.y - m1.y).abs() > 0.5,
        "the last piece was reshaped: {e1:?} vs {m1:?}"
    );
    assert!(
        (e2.x - m2.x).abs() > 0.5 || (e2.y - m2.y).abs() > 0.5,
        "and so was its second support: {e2:?} vs {m2:?}"
    );
}

#[test]
fn the_manual_example_on_a_wall() {
    // The figure teaches one thing: the red line is no longer the line it was,
    // and the sharper curvature sits near the tip
    // (`pgfmanual-en-tikz-arrows.tex:1107-1113`). Two curves that start and end
    // the same would not show it, so the middle has to differ.
    let wall = "draw line([-100, 0],[100, 0], stroke='text_dim', width=6);\n";
    let body = |mode: &str| {
        format!(
            "{wall}draw curve([-100,-50],[0,-50],[0,0],[100,0], stroke='text', width=6) \
             | with(arrow=tip('Stealth', length=60, fill='none', stroke='accent'{mode}));"
        )
    };
    let quick = svg_of(&body(", mode='quick'"));
    let plain = svg_of(&body(""));
    assert_ne!(quick, plain, "the two curves are drawn differently");
    let f = figure(&body(", mode='quick'"));
    let Item::Curve { c1, c2, style, .. } = &f.items[1] else {
        panic!("expected the curve after the wall");
    };
    assert!(
        close(*c1, (0.0, -50.0), 1e-3) && close(*c2, (0.0, 0.0), 1e-3),
        "quick keeps the supports it was given: {c1:?} {c2:?}"
    );
    assert_eq!(style.heads.end[0].mode, TipMode::Quick);
    assert!(style.heads.cuts_quickly(Arrow::End));
}
