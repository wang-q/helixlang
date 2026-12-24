//! The picture's frame: `bbox` writes it down, `trim` cuts it
//! (`docs/DESIGN.md`).
//!
//! Two statements about the paper rather than about the drawing. `bbox` says
//! where the picture ends, so a line that runs past it is shown cut at the edge;
//! `trim` moves one of the two vertical edges inwards. Neither draws anything,
//! and neither changes an item: the ink stays where it was and the frame the
//! SVG writes into `viewBox` is what changes.
//!
//! The keepers of this file are the edges of that: what was drawn *before* a
//! `bbox` still counts, a second one cannot move the frame (PGF has stopped
//! counting by then), and a `trim` that leaves nothing is an error rather than
//! an empty page.

use helixlang::{Figure, Item, compile, svg};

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

/// The frame, as the four numbers the SVG writes.
fn frame(src: &str) -> (f32, f32, f32, f32) {
    let fig = ok(src);
    let (w, h) = fig.size();
    (fig.bounds.min.x, fig.bounds.min.y, w, h)
}

fn same(got: (f32, f32, f32, f32), want: (f32, f32, f32, f32)) -> bool {
    close(got.0, want.0)
        && close(got.1, want.1)
        && close(got.2, want.2)
        && close(got.3, want.3)
}

#[test]
fn bbox_keeps_the_box_it_wrote() {
    // TikZ's first example: the picture is one unit square while the line runs
    // from 1 to 4 across it.
    let got = frame("bbox [[0, 0],[120, 80]];\ndraw line([0, 0],[240, 80]);");
    assert!(same(got, (0.0, 0.0, 120.0, 80.0)), "{got:?}");
}

#[test]
fn bbox_takes_in_what_was_drawn_before() {
    // The box is not made smaller by what already happened: the rectangle's ink
    // reaches half a line width outside its corners, and that half counts.
    let got = frame("draw rect([10, 10],[50, 40]);\nbbox [[20, 20],[80, 60]];");
    assert!(same(got, (9.5, 9.5, 70.5, 50.5)), "{got:?}");
}

#[test]
fn everything_after_a_bbox_is_drawn_but_not_counted() {
    let fig = ok("bbox [[0, 0],[60, 60]];\ndraw circle([200, 60],30);");
    assert_eq!(fig.items.len(), 1, "圆还在图里");
    assert!(same(
        frame("bbox [[0, 0],[60, 60]];\ndraw circle([200, 60],30);"),
        (0.0, 0.0, 60.0, 60.0)
    ));
}

#[test]
fn bbox_draws_nothing() {
    let fig = ok("bbox [[0, 0],[120, 80]];");
    assert!(fig.items.is_empty(), "图的框不是一条图元");
    assert!(same(
        frame("bbox [[0, 0],[120, 80]];"),
        (0.0, 0.0, 120.0, 80.0)
    ));
}

#[test]
fn bbox_is_written_into_the_view_box() {
    let svg = svg::to_svg(&ok("bbox [[0, 0],[120, 80]];\ndraw line([0, 0],[240, 0]);"));
    assert!(
        svg.starts_with(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 -80 120 80\""
        ),
        "{svg}"
    );
}

#[test]
fn a_second_bbox_is_refused() {
    // PGF clears the flag at the end of the path that says it, so nothing after
    // that point is counted — a second `bbox` has nothing left to measure.
    let msg = err("bbox [[0, 0],[60, 60]];\nbbox [[0, 0],[90, 90]];");
    assert!(msg.contains("already set by the earlier `bbox`"), "{msg}");
}

#[test]
fn bbox_inside_a_group_is_refused() {
    let msg = err("draw group() {\n  bbox [[0, 0],[60, 60]];\n}");
    assert!(msg.contains("`bbox` is only allowed at top level"), "{msg}");
}

#[test]
fn bbox_wants_two_corners_and_no_keys() {
    let msg = err("bbox [[0, 0]];");
    assert!(msg.contains("requires two corner coordinates"), "{msg}");
    let msg = err("bbox [[0, 0],[60, 60]] | name('page');");
    assert!(msg.contains("drawing value"), "{msg}");
}

#[test]
fn trim_cuts_the_left_edge() {
    // The manual's grid: drawn from -1 to 3, the left of x=0 dropped.
    let got = frame("draw grid([-60, -60],[180, 120],60);\ntrim options() | left(0);");
    assert!(same(got, (0.0, -60.5, 180.5, 181.0)), "{got:?}");
}

#[test]
fn trim_cuts_both_edges() {
    let got = frame(
        "draw grid([-60, -60],[180, 120],60);\ntrim options() | left(0) | right(120);",
    );
    assert!(same(got, (0.0, -60.5, 120.0, 181.0)), "{got:?}");
}

#[test]
fn trim_sits_on_top_of_a_bbox() {
    let got =
        frame("bbox [[0, 0],[200, 100]];\ntrim options() | left(40) | right(160);");
    assert!(same(got, (40.0, 0.0, 120.0, 100.0)), "{got:?}");
}

#[test]
fn a_later_trim_wins_on_the_side_it_writes() {
    let got = frame(
        "bbox [[0, 0],[200, 100]];\ntrim options() | left(10) | right(90);\ntrim options() | right(80);",
    );
    assert!(same(got, (10.0, 0.0, 70.0, 100.0)), "{got:?}");
}

#[test]
fn a_trim_that_leaves_nothing_is_refused() {
    let msg = err("draw circle([0, 0],20);\ntrim options() | left(100);");
    assert!(msg.contains("removes the whole figure"), "{msg}");
    let msg = err("bbox [[0, 0],[100, 100]];\ntrim options() | left(80) | right(20);");
    assert!(msg.contains("removes the whole figure"), "{msg}");
    let msg = err("bbox [[0, 0],[100, 100]];\ntrim options() | left(50) | right(50);");
    assert!(
        msg.contains("removes the whole figure"),
        "零宽的纸张也要拒绝：{msg}"
    );
}

#[test]
fn trim_wants_a_number_on_one_of_its_two_sides() {
    let msg = err("draw circle([0, 0],20);\ntrim options() | left('abc');");
    assert!(msg.contains("`left` must be a finite number"), "{msg}");
    let msg = err("draw circle([0, 0],20);\ntrim options();");
    assert!(msg.contains("`trim` requires `left` or `right`"), "{msg}");
    let msg = err("draw circle([0, 0],20);\ntrim options() | width(10);");
    assert!(
        msg.contains("`trim` accepts only `left` and `right`"),
        "{msg}"
    );
}

#[test]
fn trim_inside_a_group_is_refused() {
    let msg =
        err("draw circle([0, 0],20);\ndraw group() {\n  trim options() | left(0);\n}");
    assert!(msg.contains("`trim` is only allowed at top level"), "{msg}");
}

#[test]
fn a_frame_smaller_than_its_ink_leaves_the_ink_alone() {
    // The whole point of the pair: the drawing is untouched, the paper is not.
    let fig = ok("bbox [[0, 0],[120, 80]];\ndraw line([0, 0],[240, 80]);");
    let Some(Item::Line { pts, .. }) = fig.items.first() else {
        panic!("图里应该有一条线");
    };
    assert_eq!(pts.len(), 2);
    assert!(close(pts[1].x, 240.0), "线仍画到 240");
}
