//! A run that travels leftwards is turned round, so the words read left to
//! right (`docs/HELIXLANG.md` §2.4「路径上的字」, `DESIGN.md`「顺着路径写的字
//! 默认读得正」).
//!
//! PGF does this to the direction before it builds the node's frame: a
//! negative `x` on the tangent negates both components
//! (`pgfcoretransformations.code.tex:481-487`). `upsidedown` is TikZ's
//! `allow upside down` — the path's own way round is kept. The normal `above=`
//! and `below=` use is the frame's, so it turns with the direction.

use helixlang::{Diag, Item, P, compile};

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

/// The first run in the figure: where its baseline sits and at what angle.
fn text(fig: &helixlang::Figure) -> (P, f32) {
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

/// A stroke that runs to the left reads left to right: the direction is turned
/// round, so a horizontal run keeps a flat 0°.
#[test]
fn a_leftward_run_is_turned_round() {
    let fig = compile_ok(
        "draw line([100, 0],[0, 0]) | name('l');\ndraw text(on_path('l',0.5),\"x\") | sloped();",
    );
    let (_, rotate) = text(&fig);
    assert!(close(rotate, 0.0, 0.01), "{rotate}");
}

/// Down and to the left is the third quadrant; turned round it is the first,
/// 45° rather than −135°.
#[test]
fn the_third_quadrant_becomes_the_first() {
    let fig = compile_ok(
        "draw line([100, 100],[0, 0]) | name('l');\ndraw text(on_path('l',0.5),\"x\") | sloped();",
    );
    let (_, rotate) = text(&fig);
    assert!(close(rotate, 45.0, 0.01), "{rotate}");
}

/// `upsidedown` keeps the path's own way: the same run reads along the travel.
#[test]
fn upsidedown_keeps_the_paths_way() {
    let fig = compile_ok(
        "draw line([100, 100],[0, 0]) | name('l');\ndraw text(on_path('l',0.5),\"x\") | sloped() | upsidedown();",
    );
    let (_, rotate) = text(&fig);
    assert!(close(rotate, -135.0, 0.01), "{rotate}");
}

/// A vertical run has no `x` to negate, so it stays bottom to top — PGF's test
/// is `< 0pt`, not "facing back".
#[test]
fn a_vertical_run_is_not_turned() {
    let fig = compile_ok(
        "draw line([0, 0],[0, 100]) | name('l');\ndraw text(on_path('l',0.5),\"x\") | sloped();",
    );
    let (_, rotate) = text(&fig);
    assert!(close(rotate, 90.0, 0.01), "{rotate}");
}

/// The normal is the frame's, so `below` still means the page's lower side of a
/// run that climbs to the left: (100, 0) → (0, 0) puts `below=10` under the
/// stroke, where it would have been above it before the turn.
#[test]
fn above_and_below_turn_with_the_direction() {
    let down = compile_ok(
        "draw line([100, 0],[0, 0]) | name('l');\ndraw text(on_path('l',0.5),\"x\") | sloped() | below(10);",
    );
    let (pos, _) = text(&down);
    assert!(close(pos.y, -10.0, 0.01), "{pos:?}");

    let up = compile_ok(
        "draw line([100, 0],[0, 0]) | name('l');\ndraw text(on_path('l',0.5),\"x\") | sloped() | above(10);",
    );
    let (pos, _) = text(&up);
    assert!(close(pos.y, 10.0, 0.01), "{pos:?}");
}

/// With `upsidedown` the frame is the travel's own, so the two sides swap.
#[test]
fn upsidedown_swaps_the_two_sides() {
    let fig = compile_ok(
        "draw line([100, 0],[0, 0]) | name('l');\ndraw text(on_path('l',0.5),\"x\") | sloped() | upsidedown() | above(10);",
    );
    let (pos, _) = text(&fig);
    assert!(close(pos.y, -10.0, 0.01), "{pos:?}");
}

/// Every run on a curve is drawn right way up, until `upsidedown` says
/// otherwise: a `spline` that doubles back changes its mind about which way the
/// words should read.
#[test]
fn a_curve_is_readable_all_the_way_along() {
    for t in ["0.25", "0.75"] {
        let src = format!(
            "draw spline([0, 0],[100, 60],[0, 120]) | name('w');\ndraw text(on_path('w',{t}),\"x\") | sloped();"
        );
        let (_, rotate) = text(&compile_ok(&src));
        assert!(rotate.to_radians().cos() > 0.0, "t={t} rotate={rotate}");
    }
    let past = compile_ok(
        "draw spline([0, 0],[100, 60],[0, 120]) | name('w');\ndraw text(on_path('w',0.75),\"x\") | sloped() | upsidedown();",
    );
    let (_, rotate) = text(&past);
    assert!(rotate.to_radians().cos() < 0.0, "{rotate}");
}

/// `upsidedown` says what to do with an angle, so it needs one: a run with no
/// path under it has no angle either way.
#[test]
fn upsidedown_without_sloped_is_refused() {
    let d = diags("draw text([10, 20],\"x\") | upsidedown();");
    assert!(
        d[0].msg.contains("is only written with `sloped`"),
        "{}",
        d[0]
    );
}

/// The manual's pair (`pgfmanual-en-tikz-shapes.tex:2016-2021`): `$x$` above a
/// stroke that climbs right, `$y$` below one that climbs left. Both read left
/// to right — so the second is turned to −14°, down the page — and each sits on
/// its own side.
#[test]
fn the_manuals_two_labels() {
    let fig = compile_ok(
        "draw line([0, 0],[120, 30]) | name('a');
draw text(on_path('a',0.5),\"x\") | sloped() | above(6) | anchor('base');
 draw line([120, -30],[0, 0]) | name('b');
draw text(on_path('b',0.5),\"y\") | sloped() | below(6) | anchor('base');",
    );
    let runs: Vec<(P, f32)> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { pos, rotate, .. } => Some((*pos, *rotate)),
            _ => None,
        })
        .collect();
    assert_eq!(runs.len(), 2);
    assert!(close(runs[0].1, 14.036, 0.01), "{}", runs[0].1);
    assert!(close(runs[1].1, -14.036, 0.01), "{}", runs[1].1);
    // The second run's point is the middle of its line, (60, −15); `below`
    // sits it further down.
    assert!(runs[1].0.y < -15.0, "{:?}", runs[1].0);
    assert!(runs[0].0.y > 15.0, "{:?}", runs[0].0);
}

/// The SVG carries the turned angle, not the raw tangent: a stroke that climbs
/// leftwards is written at −45°, and a flat one at no angle at all.
#[test]
fn the_written_svg_holds_the_turned_angle() {
    let climbing = "draw line([100, 100],[0, 0]) | name('l');\ndraw text(on_path('l',0.5),\"x\") | sloped();";
    let svg = helixlang::svg::to_svg(&compile_ok(climbing));
    assert!(svg.contains("rotate(-45"), "{svg}");

    let flat = "draw line([100, 0],[0, 0]) | name('l');\ndraw text(on_path('l',0.5),\"x\") | sloped();";
    let svg = helixlang::svg::to_svg(&compile_ok(flat));
    assert!(!svg.contains("rotate("), "{svg}");
}
