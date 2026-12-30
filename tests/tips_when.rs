//! When a path wears heads at all: TikZ's `tips` key, and the path with no
//! length (`docs/HELIXLANG.md` §2.3「箭头样式」，`DESIGN.md`「一点上的尖」).
//!
//! The rule is the third of the manual's four conditions
//! (`pgfmanual-en-tikz-arrows.tex:145`): `tips="never"` drops the heads
//! everywhere, `tips="proper"` drops them on a subpath whose points all sit on one
//! spot, and such a subpath, with the heads left on, points them upward
//! (`:188-193`).

use helixlang::{Style, Tips, compile};

fn diags(src: &str) -> Vec<helixlang::Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d,
    }
}

fn svg(src: &str) -> String {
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

/// The style of a plain line carrying `keys`.
fn style(keys: &str) -> Style {
    let doc = format!("draw line([0, 0],[100, 0]) {keys};");
    match compile(&doc) {
        Ok(f) => match &f.items[0] {
            helixlang::Item::Line { style, .. } => style.clone(),
            other => panic!("expected a line, got {other:?}"),
        },
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

/// The paths the tips produced: heads come after the stroke, and the stroke is
/// the only path carrying a miter limit.
/// The paths a tip drew: a stroke is two points, a tip at least three.
fn heads(svg: &str) -> Vec<Vec<(f32, f32)>> {
    svg.lines()
        .filter(|l| l.starts_with("<path"))
        .map(points)
        .filter(|p| p.len() >= 3)
        .collect()
}

fn points(line: &str) -> Vec<(f32, f32)> {
    let d = line
        .split("d=\"")
        .nth(1)
        .expect("a path has d")
        .split('"')
        .next()
        .unwrap();
    let nums: Vec<f32> = d
        .split(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("a number"))
        .collect();
    nums.chunks(2).map(|p| (p[0], p[1])).collect()
}

/// The stroke's own two ends, in the writer's coordinates.
fn stroke(svg: &str) -> Vec<(f32, f32)> {
    let line = svg
        .lines()
        .find(|l| l.starts_with("<path"))
        .expect("a stroke");
    points(line)
}

#[test]
fn a_path_with_no_length_puts_its_heads_on_the_spot_pointing_up() {
    // `\tikz [<->] \draw (0,0);` — both ends of a degenerate subpath are that
    // one point, so the two barbs land on top of each other.
    let svg = svg(
        "draw line([100, 100],[100, 100], arrow=tip('to', at='both'), stroke='text');",
    );
    let heads = heads(&svg);
    assert_eq!(heads.len(), 2, "one barb for each end:\n{svg}");
    // A barb hangs by the ink in front of its point, so the point sits half a
    // pen inside the spot and the two barbs' ink meets there (`ir::Tip::lead`:
    // the round join of the `to` head is half its `0.8` pen).
    let lead = 0.4;
    for head in &heads {
        // A barb's outline is back corner, two controls, the point, two more
        // controls, the other back corner.
        let apex = head[3];
        assert!((apex.0 - 100.0).abs() < 1e-3, "apex x: {apex:?}\n{svg}");
        assert!(
            (apex.1 - (-100.0 + lead)).abs() < 1e-2,
            "apex y: {apex:?}\n{svg}"
        );
        // SVG's y runs down, so a barb below the apex on screen has the larger
        // y, and that is an arrow pointing up.
        assert!(
            head[0].1 > apex.1 && head[6].1 > apex.1,
            "the barbs should sit below the apex on screen: {head:?}\n{svg}"
        );
    }
}

#[test]
fn proper_leaves_them_off_a_path_with_no_length() {
    let svg = svg(
        "draw line([100, 100],[100, 100], arrow=tip('to', at='both'), tips='proper', stroke='text');",
    );
    assert!(
        heads(&svg).is_empty(),
        "`proper` suppresses the tips of a degenerate path:\n{svg}"
    );
    // The subpath is still there; it just has nothing to draw.
    assert_eq!(stroke(&svg).len(), 2);
}

#[test]
fn proper_keeps_them_on_a_path_with_a_length() {
    let svg = svg(
        "draw line([20, 100],[120, 100], arrow=tip('to'), tips='proper', stroke='text');",
    );
    assert_eq!(heads(&svg).len(), 1, "{svg}");
}

#[test]
fn never_draws_the_line_and_leaves_the_heads_off() {
    let svg = svg(
        "draw line([20, 100],[120, 100], arrow=tip('to'), tips='never', stroke='text');",
    );
    assert!(heads(&svg).is_empty(), "{svg}");
    let ends = stroke(&svg);
    assert_eq!(ends.len(), 2, "{svg}");
    // Nothing was cut off the line: with no tip there is nothing to stop at.
    assert!((ends[0].0 - 20.0).abs() < 1e-3, "{ends:?}");
    assert!((ends[1].0 - 120.0).abs() < 1e-3, "{ends:?}");
}

#[test]
fn the_four_values_are_read_and_tips_defaults_to_true() {
    assert_eq!(style("| with(tips=true)").tips, Tips::Always);
    assert_eq!(style("| with(tips=true)").tips, Tips::Always);
    assert_eq!(style("| with(tips='proper')").tips, Tips::Proper);
    assert_eq!(style("| with(tips='never')").tips, Tips::Never);
    assert_eq!(style("| with(tips=false)").tips, Tips::Never);
}

#[test]
fn a_value_that_is_not_one_of_the_four_is_named() {
    for word in ["on", "on draw", "on proper draw"] {
        let src = format!("draw line([0,0],[100,0], tips='{word}');");
        let d = diags(&src);
        assert_eq!(d.len(), 1, "{src}: {d:?}");
        assert!(
            d[0].msg.contains(&format!("Unknown `tips='{word}'`")),
            "{src}: {d:?}"
        );
    }
}

/// The manual's fifth example, written as two statements: the first subpath
/// wears no heads, and the second is one spot with both of them.
#[test]
fn a_line_then_a_spot_reads_as_two_subpaths() {
    let svg = svg(
        "draw line([40, 100],[140, 100], stroke='text'); draw line([180, 100],[180, 100], arrow=tip('to', at='both'), stroke='text');",
    );
    let heads = heads(&svg);
    assert_eq!(heads.len(), 2, "the line wears none, the spot both:\n{svg}");
    for head in &heads {
        // A barb's point is the third command of its outline, after the back
        // corner and two controls.
        assert!((head[3].0 - 180.0).abs() < 1e-3, "{head:?}");
        assert!((head[3].1 - (-100.0 + 0.4)).abs() < 1e-2, "{head:?}");
    }
}
