//! Where two things cross (`docs/DESIGN.md`).
//!
//! Circular rims and straight segments have closed forms. Cubic segments
//! use polynomial roots or subdivision.
//!
//! A line counts as the piece that was drawn, not the whole line through it —
//! which is TikZ's reading of `(B) -- (F)` as well, and the reason a circle
//! crossed once needs no `take=`.
//!
//! `take=` is not an index. Which crossing to keep is what the picture wants,
//! said with the same four words `beside` reads, so a turned group turns
//! the choice with it.

use helixlang::{P, Place, compile};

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

/// Where a name landed.
fn at(fig: &helixlang::Figure, name: &str) -> P {
    match fig.names.get(name) {
        Some(Place::Point(p)) => *p,
        other => panic!("`{name}` 应该是一个点，实际是 {other:?}"),
    }
}

/// The two circles of a compass construction, and the crossing above them.
const TRIANGLE: &str = " draw point([0, 0],'a');
draw point([75, 15],'b');
draw circle('a') | through('b') | name('d');
draw circle('b') | through('a') | name('e');
";

/// Euclid's Proposition I: two circles through each other's centre, so the
/// crossing is the third vertex of an equilateral triangle.
#[test]
fn the_crossing_is_equilateral() {
    let fig = ok(&format!(
        "{TRIANGLE}draw meet('d','e') | take_side('above') | name('c');"
    ));
    let (a, b, c) = (at(&fig, "a"), at(&fig, "b"), at(&fig, "c"));
    let side = (b.x - a.x).hypot(b.y - a.y);
    for (from, what) in [(a, "AC"), (b, "BC")] {
        let got = (c.x - from.x).hypot(c.y - from.y);
        assert!(
            (got - side).abs() < 1e-3,
            "{what} 应当等于 AB={side}，实际 {got}"
        );
    }
    assert!(
        c.y > a.y && c.y > b.y,
        "`take_side('above')` 取上面那个：{c:?}"
    );
}

/// The other crossing is the mirror of the first through the centre line, and
/// `take=below` names it.
#[test]
fn the_other_crossing_is_a_mirror() {
    let up = ok(&format!(
        "{TRIANGLE}draw meet('d','e') | take_side('above') | name('c');"
    ));
    let down = ok(&format!(
        "{TRIANGLE}draw meet('d','e') | take_side('below') | name('c');"
    ));
    let (a, b) = (at(&up, "a"), at(&up, "b"));
    let mid = P::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let (p, q) = (at(&up, "c"), at(&down, "c"));
    // Both sit on the perpendicular through the middle, at the same distance.
    let (dp, dq) = (
        (p.x - mid.x).hypot(p.y - mid.y),
        (q.x - mid.x).hypot(q.y - mid.y),
    );
    assert!((dp - dq).abs() < 1e-3, "{dp} 与 {dq} 应当一样远");
    assert!((p.x + q.x - 2.0 * mid.x).abs() < 1e-3, "关于中线对称");
    assert!((p.y + q.y - 2.0 * mid.y).abs() < 1e-3, "关于中线对称");
}

/// A direction names a side, not an order: `left` picks the crossing with the
/// smaller x, whichever the algebra happened to produce first.
#[test]
fn a_direction_is_a_side_not_an_index() {
    let fig = ok(&format!(
        "{TRIANGLE}draw meet('d','e') | take_side('left') | name('c');"
    ));
    let c = at(&fig, "c");
    let mid = (at(&fig, "a").x + at(&fig, "b").x) / 2.0;
    assert!(c.x < mid, "`left` 取左边那个：{c:?}");
}

/// `take=` is read in the statement's own frame, so a turned group turns the
/// choice with it — the same rule a relative placement follows.
#[test]
fn a_turned_group_turns_the_choice() {
    let plain = ok(&format!(
        "{TRIANGLE}draw meet('d','e') | take_side('above') | name('c');"
    ));
    let turned = ok(&format!(
        "draw group() | rotate(90) | at([400, 400]) {{ {TRIANGLE} draw meet('d','e') | take_side('above') | name('c'); }}"
    ));
    let c = at(&turned, "c");
    let p = at(&plain, "c");
    // Turning (x, y) by 90° sends it to (−y, x).
    let want = P::new(400.0 - p.y, 400.0 + p.x);
    assert!(
        (c.x - want.x).abs() < 1e-3 && (c.y - want.y).abs() < 1e-3,
        "转到 {want:?}，实际 {c:?}"
    );
}

/// Two crossings and no word to choose between them is a question, not an
/// answer: say so rather than picking one.
#[test]
fn two_crossings_need_a_word() {
    let message = err(&format!("{TRIANGLE}draw meet('d','e') | name('c');"));
    assert!(
        message.contains("The two circles meet at two points"),
        "{message}"
    );
}

/// Circles that do not reach each other have no crossing, and the message gives
/// the two numbers that say why.
#[test]
fn circles_that_are_apart_do_not_meet() {
    let message = err("draw point([0, 0],'a');
 draw point([100, 0],'b');
 draw circle('a',10) | name('d');
 draw circle('b',10) | name('e');
 draw meet('d','e') | take_side('above') | name('c');");
    assert!(message.contains("do not intersect"), "{message}");
    assert!(message.contains("100"), "圆心距要说出来：{message}");
}

/// One circle inside the other, touching nothing.
#[test]
fn one_circle_inside_another_does_not_meet() {
    let message = err("draw circle([0, 0],40) | name('d');
 draw circle([5, 0],10) | name('e');
 draw meet('d','e') | take_side('above') | name('c');");
    assert!(message.contains("do not intersect"), "{message}");
}

/// A tangent pair crosses in one place, so no word is needed — and none would
/// change the answer.
#[test]
fn a_tangent_pair_meets_without_a_word() {
    let fig = ok("draw circle([0, 0],10) | name('d');
 draw circle([20, 0],10) | name('e');
 draw meet('d','e') | name('c');");
    let c = at(&fig, "c");
    assert!((c.x - 10.0).abs() < 1e-3 && c.y.abs() < 1e-3, "{c:?}");
}

/// A box is not a circle: it has no single radius to intersect with.
#[test]
fn a_box_is_not_a_circle() {
    let message = err("draw rect([0, 0],[20, 20]) | name('d');
 draw circle([30, 10],20) | name('e');
 draw meet('d','e') | take_side('above') | name('c');");
    assert!(message.contains("is a box"), "{message}");
}

#[test]
fn meet_arity_diagnostic_names_geometric_objects_not_only_circles() {
    let message = err("draw circle([0, 0],10) | name('d'); draw meet('d') | name('c');");
    assert!(
        message.contains("Arity") && message.contains("meet"),
        "{message}"
    );
}

/// A point on a shape cannot stand in for the name of that shape.
#[test]
fn meet_wants_two_names() {
    let message = err("draw circle([0, 0],10) | name('d');
 draw circle([10, 0],10) | name('e');
 draw meet('d',anchor('d','center')) | take_side('above') | name('c');");
    assert!(message.contains("two nonempty text names"), "{message}");
}

#[test]
fn meet_rejects_a_name_shared_by_a_place_and_a_path() {
    let message = err("draw circle([0, 0],10) | name('x');
 draw line([-20, 0],[20, 0]) | name('x');
 draw circle([0, 10],10) | name('y');
 draw meet('x','y') | take_side('right') | name('cross');");
    assert!(
        message.contains("is both a place name and a path name"),
        "{message}"
    );
}

/// A name is one thing: the crossing cannot quietly take a word already spoken
/// for.
#[test]
fn a_crossing_cannot_take_a_taken_name() {
    let message = err(&format!(
        "{TRIANGLE}draw point([0, 0],'c');\ndraw meet('d','e') | take_side('above') | name('c');"
    ));
    assert!(message.contains("is already taken"), "{message}");
}

/// `take=` is one of the four words, and a typo is told which four.
#[test]
fn take_is_one_of_four_words() {
    let message = err(&format!(
        "{TRIANGLE}draw meet('d','e') | take_side('up') | name('c');"
    ));
    assert!(message.contains("`above`"), "{message}");
}

/// A compound direction is not a fifth spelling for `take=`.
#[test]
fn take_rejects_compound_directions() {
    let message = err(&format!(
        "{TRIANGLE}draw meet('d','e') | take_side('above') | left(1) | name('c');"
    ));
    assert!(
        message.contains("`meet` accepts only `take_side` and `name`"),
        "{message}"
    );
    assert!(message.contains("`left`"), "{message}");
}

// ---------------------------------------------------------------------------
// A rim and a stroke.
//
// The stroke is anything with `name=` on it: `line`, and later `bend` and `arc`
// when those learn to be crossed. Only the piece that was written counts, which
// is TikZ's reading of `(B) -- (F)` too — and which is why a circle crossed once
// needs no word from the author.
// ---------------------------------------------------------------------------

/// One end inside the rim and one end outside: a single crossing, so the
/// statement says nothing about which one it wants.
#[test]
fn a_stroke_that_leaves_the_rim_crosses_it_once() {
    let fig = ok("draw circle([0, 0],10) | name('c');
 draw line([0, 0],[40, 0]) | name('ray');
 draw meet('c','ray') | name('g');");
    let g = at(&fig, "g");
    assert!((g.x - 10.0).abs() < 1e-3 && g.y.abs() < 1e-3, "{g:?}");
}

/// Either name may come first: which side of the `meet` a thing is written on
/// says nothing about the figure.
#[test]
fn the_two_sides_of_a_meet_are_interchangeable() {
    let fig = ok("draw circle([0, 0],10) | name('c');
 draw line([0, 0],[40, 0]) | name('ray');
 draw meet('ray','c') | name('g');");
    let g = at(&fig, "g");
    assert!((g.x - 10.0).abs() < 1e-3 && g.y.abs() < 1e-3, "{g:?}");
}

/// A chord through the middle crosses twice, and then the word decides.
#[test]
fn a_chord_crosses_twice() {
    let fig = ok("draw circle([0, 0],10) | name('c');
 draw line([-20, 0],[20, 0]) | name('chord');
 draw meet('c','chord') | take_side('right') | name('east');
 draw meet('c','chord') | take_side('left') | name('west');");
    let (e, w) = (at(&fig, "east"), at(&fig, "west"));
    assert!((e.x - 10.0).abs() < 1e-3 && e.y.abs() < 1e-3, "{e:?}");
    assert!((w.x + 10.0).abs() < 1e-3 && w.y.abs() < 1e-3, "{w:?}");
}

/// Two crossings and no word is the one thing `meet` will not guess.
#[test]
fn a_chord_without_a_word_says_so() {
    let message = err("draw circle([0, 0],10) | name('c');
 draw line([-20, 0],[20, 0]) | name('chord');
 draw meet('c','chord') | name('east');");
    assert!(
        message.contains("The line and the circle meet at two points"),
        "{message}"
    );
}

/// The piece that was drawn is the piece that counts: a stroke that would reach
/// the rim if it were extended does not reach it.
#[test]
fn a_stroke_stops_where_it_stops() {
    let message = err("draw circle([100, 0],10) | name('c');
 draw line([0, 0],[40, 0]) | name('short');
 draw meet('c','short') | name('g');");
    assert!(message.contains("do not intersect"), "{message}");
    assert!(message.contains("60"), "最近距离要说出来：{message}");
}

/// A vertex joins two segments and both of them find the same place: one
/// crossing, not two.
#[test]
fn a_vertex_on_the_rim_is_one_crossing() {
    let fig = ok("draw circle([0, 0],10) | name('c');
 draw line([0, 0],[10, 0],[10, 30]) | name('bent');
 draw meet('c','bent') | name('g');");
    let g = at(&fig, "g");
    assert!((g.x - 10.0).abs() < 1e-3 && g.y.abs() < 1e-3, "{g:?}");
}

#[test]
fn a_near_endpoint_rim_crossing_snaps_to_the_segment() {
    let fig = ok("draw circle([11.00005, 0],1) | name('rim');
 draw line([0, 0],[10, 0]) | name('segment');
 draw meet('rim','segment') | name('cross');");
    assert_eq!(at(&fig, "cross"), P::new(10.0, 0.0));
}

/// A closed stroke is a stroke like any other, and its closing edge is the last
/// segment of it: a `meet` against a loop sees all three sides of this
/// triangle, including the hypotenuse the statement never wrote out.
#[test]
fn a_closed_stroke_keeps_its_closing_edge() {
    // The rim sits on the hypotenuse `y = x`, 5 from each of the other sides,
    // which miss. Both roots land on the closing edge the statement never wrote.
    let fig = ok(
        "draw line([0, 0],[20, 0],[20, 20]) | close() | name('hull');
 draw circle([5, 5],3) | name('c');
 draw meet('c','hull') | take_side('above') | name('g');",
    );
    let g = at(&fig, "g");
    let d = 3.0 / 2.0f32.sqrt();
    assert!(
        (g.x - (5.0 + d)).abs() < 1e-3 && (g.y - (5.0 + d)).abs() < 1e-3,
        "{g:?}"
    );
}

/// A stroke with no ink is still a path: `stroke=none` takes the ink away, not
/// the geometry, which is how a construction line is named without being seen.
#[test]
fn a_stroke_with_no_ink_is_still_a_path() {
    let fig = ok("draw circle([0, 0],10) | name('c');
 draw line([0, 0],[40, 0]) | name('ray') | stroke('none');
 draw meet('c','ray') | name('g');");
    let g = at(&fig, "g");
    assert!((g.x - 10.0).abs() < 1e-3, "{g:?}");
}

/// A group moves the rim and the chord together, because both are read in world
/// space by the time `meet` asks.
#[test]
fn a_group_shifts_the_rim_and_the_chord_together() {
    let fig = ok("draw group() | at([100, 0]) {
 draw circle([0, 0],10) | name('c');
 draw line([-20, 0],[20, 0]) | name('chord');
 draw meet('c','chord') | take_side('right') | name('g');
 }");
    let g = at(&fig, "g");
    assert!((g.x - 110.0).abs() < 1e-3 && g.y.abs() < 1e-3, "{g:?}");
}

#[test]
fn circle_against_a_curve_is_still_unsupported() {
    let message = err("draw circle([0, 0],10) | name('c');
 draw bend([0, -20],[0, 20]) | angle(40) | name('swell');
 draw meet('c','swell') | name('g');");
    assert!(
        message.contains("currently handles only straight segments"),
        "{message}"
    );
}

/// Two strokes cross where their pieces cross, and the answer is the crossing
/// itself rather than anything the two lines would do if they were longer.
#[test]
fn two_strokes_cross_where_their_pieces_cross() {
    let fig = ok("draw line([0, 0],[100, 100]) | name('up');
 draw line([0, 100],[100, 0]) | name('down');
 draw meet('up','down') | name('x');");
    let x = at(&fig, "x");
    assert!(
        (x.x - 50.0).abs() < 1e-3 && (x.y - 50.0).abs() < 1e-3,
        "{x:?}"
    );
}

#[test]
fn a_near_endpoint_stroke_crossing_snaps_to_the_segment() {
    let fig = ok("draw line([0, 0],[10, 0]) | name('a');
 draw line([10.00005, -1],[10.00005, 1]) | name('b');
 draw meet('a','b') | name('cross');");
    assert_eq!(at(&fig, "cross"), P::new(10.0, 0.0));
}

/// The piece that was drawn is the piece that counts, the same as with a rim:
/// two pieces that would cross if extended do not cross.
#[test]
fn two_strokes_that_stop_short_do_not_meet() {
    let message = err("draw line([0, 0],[20, 20]) | name('up');
 draw line([60, 20],[80, 0]) | name('down');
 draw meet('up','down') | name('x');");
    assert!(message.contains("do not intersect"), "{message}");
}

/// Parallel edges have no determinant to divide by, so they are skipped rather
/// than solved; a stroke whose every edge is parallel to the other's has no
/// crossing at all.
#[test]
fn parallel_strokes_do_not_meet() {
    let message = err("draw line([0, 0],[100, 0]) | name('a');
 draw line([0, 20],[100, 20]) | name('b');
 draw meet('a','b') | name('x');");
    assert!(message.contains("do not intersect"), "{message}");
}

/// A V crossed by a straight line crosses it twice, and then the word decides
/// which one the picture wants.
#[test]
fn a_polyline_can_cross_twice() {
    let fig = ok("draw line([0, 0],[50, 100],[100, 0]) | name('v');
 draw line([0, 50],[100, 50]) | name('bar');
 draw meet('v','bar') | take_side('left') | name('west');
 draw meet('v','bar') | take_side('right') | name('east');");
    let (w, e) = (at(&fig, "west"), at(&fig, "east"));
    assert!(
        (w.x - 25.0).abs() < 1e-3 && (w.y - 50.0).abs() < 1e-3,
        "{w:?}"
    );
    assert!(
        (e.x - 75.0).abs() < 1e-3 && (e.y - 50.0).abs() < 1e-3,
        "{e:?}"
    );
}

/// Both sides of a crossing are named the same way: a `meet` does not care which
/// stroke was written first.
#[test]
fn the_two_strokes_of_a_meet_are_interchangeable() {
    let a = ok("draw line([0, 0],[100, 100]) | name('up');
 draw line([0, 100],[100, 0]) | name('down');
 draw meet('up','down') | name('x');");
    let b = ok("draw line([0, 0],[100, 100]) | name('up');
 draw line([0, 100],[100, 0]) | name('down');
 draw meet('down','up') | name('x');");
    assert_eq!(at(&a, "x"), at(&b, "x"));
}

/// A closed stroke brings its closing edge, so a loop can be crossed through the
/// edge that was never written as a segment. The bar crosses the upright edge at
/// `(100, 50)` and the closing hypotenuse at `(50, 50)`; asking for the left one
/// asks for the edge that only `close` supplies.
#[test]
fn a_loop_crosses_through_its_closing_edge() {
    let fig = ok(
        "draw line([0, 0],[100, 0],[100, 100]) | close() | name('tri');
 draw line([-20, 50],[120, 50]) | name('bar');
 draw meet('tri','bar') | take_side('left') | name('west');",
    );
    let west = at(&fig, "west");
    assert!(
        (west.x - 50.0).abs() < 1e-3 && (west.y - 50.0).abs() < 1e-3,
        "{west:?}"
    );
}

#[test]
fn a_rim_keeps_all_distinct_crossings_of_a_dense_polyline() {
    let count = 512;
    let points = (0..count)
        .map(|i| {
            let angle = std::f32::consts::TAU * i as f32 / count as f32;
            let radius = if i % 2 == 0 { 9.0 } else { 11.0 };
            format!("[{:.7},{:.7}]", radius * angle.cos(), radius * angle.sin())
        })
        .collect::<Vec<_>>()
        .join(",");
    let message = err(&format!(
        "draw circle([0,0],10) | name('rim');\ndraw line({points}) | name('stroke');\ndraw meet('rim','stroke') | name('cross');"
    ));
    assert!(message.contains("meet at 511 points"), "{message}");
}

/// A point is a place, not an edge: there is nothing there to cross.
#[test]
fn a_point_is_not_an_edge() {
    let message = err("draw point([0, 0],'p');
 draw line([-20, 0],[20, 0]) | name('chord');
 draw meet('p','chord') | name('g');");
    assert!(message.contains("is a point"), "{message}");
}

#[test]
fn two_long_strokes_are_rejected_before_the_pair_search_exceeds_its_budget() {
    let points_a = (0..1_002)
        .map(|x| format!("[{x},0]"))
        .collect::<Vec<_>>()
        .join(",");
    let points_b = (0..1_002)
        .map(|x| format!("[{x},100]"))
        .collect::<Vec<_>>()
        .join(",");
    let source = format!(
        "draw line({points_a}) | name('a');\ndraw line({points_b}) | name('b');\ndraw meet('a','b') | name('c');"
    );
    let diagnostics =
        helixlang::compile(&source).expect_err("pair budget should be enforced");
    assert_eq!(diagnostics[0].line, 3);
    assert!(
        diagnostics[0].msg.contains("limited to 1000000 pairs"),
        "{diagnostics:?}"
    );
}

#[test]
fn many_distinct_stroke_crossings_keep_the_multiple_intersection_diagnostic() {
    let n = 64;
    let mut a = Vec::new();
    let mut b = Vec::new();
    for i in 0..n {
        a.push(format!("[{i},0]"));
        a.push(format!("[{i},{n}]"));
        let left = if i % 2 == 0 { 0 } else { n - 1 };
        let right = if i % 2 == 0 { n - 1 } else { 0 };
        b.push(format!("[{left},{i}]"));
        b.push(format!("[{right},{i}]"));
    }
    let source = format!(
        "draw line({}) | name('a');\ndraw line({}) | name('b');\ndraw meet('a','b') | name('c');",
        a.join(","),
        b.join(",")
    );
    let diagnostics =
        helixlang::compile(&source).expect_err("the paths cross many times");
    assert!(diagnostics[0].msg.contains("meet at"), "{diagnostics:?}");
}

#[test]
fn cubic_line_keeps_three_roots_and_clips_the_segment() {
    let paths = "draw curve([0,-9],[40,13],[80,-13],[120,9]) | name('s');
                 draw line([0,0],[120,0]) | name('axis');";
    let message = err(&format!("{paths} draw meet('s','axis') | name('m');"));
    assert!(message.contains("3 points"), "{message}");
    let fig = ok(&format!(
        "{paths}
        draw meet('s','axis') | take_side('left') | name('l');
        draw meet('axis','s') | take_side('right') | name('r');
        draw line([50,0],[70,0]) | name('piece');
        draw meet('s','piece') | name('m');"
    ));
    for (name, x) in [("l", 30.), ("m", 60.), ("r", 90.)] {
        assert!((at(&fig, name).x - x).abs() < 1e-3);
    }
}

#[test]
fn cubic_tangencies_are_single_hits_even_off_the_midpoint() {
    let fig = ok("draw curve([0,10],[30,-10],[60,0],[90,40]) | name('a');
                draw curve([0,-10],[30,10],[60,0],[90,-40]) | name('b');
                draw line([0,0],[90,0]) | name('c');
                draw meet('a','b') | name('p');
                draw meet('c','a') | name('q');");
    for name in ["p", "q"] {
        let p = at(&fig, name);
        assert!((p.x - 30.).abs() < 1e-3 && p.y.abs() < 1e-3, "{p:?}");
    }
}

#[test]
fn two_cubics_choose_by_direction_in_either_order() {
    let fig = ok("draw curve([0,0],[40,80],[80,80],[120,0]) | name('a');
                draw curve([0,90],[40,10],[80,10],[120,90]) | name('b');
                draw meet('a','b') | take_side('left') | name('l');
                draw meet('b','a') | take_side('right') | name('r');");
    for (name, x) in [("l", 30.), ("r", 90.)] {
        let p = at(&fig, name);
        assert!((p.x - x).abs() < 1e-3 && (p.y - 45.).abs() < 1e-3, "{p:?}");
    }
}

#[test]
fn shared_cubic_vertices_are_counted_once_and_overlaps_are_diagnosed() {
    let fig = ok(
        "draw curve([0,0],[10,20],[20,20],[30,0],[40,-20],[50,-20],[60,0]) | name('a');
                draw line([10,0],[50,0]) | name('b'); draw meet('a','b') | name('m');",
    );
    assert_eq!(at(&fig, "m"), P::new(30., 0.));
    for other in [
        "draw line([20,0],[50,0])",
        "draw curve([30,0],[20,0],[10,0],[0,0])",
    ] {
        let msg = err(&format!(
            "draw curve([0,0],[10,0],[20,0],[30,0]) | name('a');
                         {other} | name('b'); draw meet('a','b') | name('m');"
        ));
        assert!(msg.contains("overlap"), "{msg}");
    }
}

#[test]
fn close_curves_with_overlapping_control_boxes_stay_disjoint() {
    let msg = err("draw curve([0,10],[30,-10],[60,0],[90,40]) | name('a');
             draw curve([0,-10.0001],[30,9.9999],[60,-0.0001],[90,-40.0001]) | name('b');
             draw meet('a','b') | name('p');");
    assert!(msg.contains("do not intersect"), "{msg}");
}

#[test]
fn equal_paths_are_not_a_finite_set_of_crossings() {
    let msg = err("draw curve([0,0],[20,40],[40,-20],[60,0]) | name('a');
              draw meet('a','a') | name('p');");
    assert!(msg.contains("overlap"), "{msg}");
}

#[test]
fn oblique_tangent_and_rotated_direction() {
    let fig = ok("draw group() | rotate(90) {
    draw curve([0,10],[30,20],[60,60],[90,130]) | name('a');
    draw curve([0,-10],[30,40],[60,60],[90,50]) | name('b');
    draw meet('a','b') | name('p');
    draw line([0,10],[90,100]) | name('axis');
    draw meet('axis','a') | take_side('right') | name('q');
 }");
    let p = at(&fig, "p");
    assert!(
        (p.x + 30.).abs() < 1e-3 && (p.y - 30.).abs() < 1e-3,
        "{p:?}"
    );
    let q = at(&fig, "q");
    assert!(
        (q.x + 70.).abs() < 1e-3 && (q.y - 60.).abs() < 1e-3,
        "{q:?}"
    );
}

#[test]
fn a_self_crossing_has_one_position_for_two_parameters() {
    let fig = ok("draw curve([0,-9],[80,13],[80,-13],[0,9]) | name('loop');
                draw line([45,-10],[45,10]) | name('axis');
                draw meet('loop','axis') | name('m');");
    let p = at(&fig, "m");
    assert!((p.x - 45.).abs() < 1e-3 && p.y.abs() < 1e-3, "{p:?}");
}

#[test]
fn a_closed_cubic_includes_the_straight_return_edge() {
    let fig = ok(
        "draw line([0,0],sine([60,60]),cosine([120,0])) | close() | name('arch');
                draw line([60,-10],[60,70]) | name('axis');
                draw meet('arch','axis') | take_side('below') | name('base');
                draw meet('arch','axis') | take_side('above') | name('peak');",
    );
    assert_eq!(at(&fig, "base"), P::new(60., 0.));
    assert_eq!(at(&fig, "peak"), P::new(60., 60.));
}
