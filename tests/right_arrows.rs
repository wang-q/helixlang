//! The two heads drawn from the arrow library: `Classical TikZ Rightarrow` and
//! `Computer Modern Rightarrow`.
//!
//! Neither is an outline like `Stealth` or a barb like `to`: both are one open
//! path stroked with a pen of their own, so their ink is half a pen wider than
//! the curve on every side (`pgflibraryarrows.meta.code.tex:529-610`、
//! `:663-750`). Three things follow, and these tests pin them: the length the
//! library prints counts the pen at both ends, the width is a multiple of that
//! length, and the line stops a fraction of a pen behind the drawn point.
//!
//! The numbers are the library's: `1.05pt + 1.925w` and `1.9237` of it for the
//! older head, `1.6pt + 2.2w` and `2.096774` for the newer one, with a pen of
//! `0.8w` and `w`. A point is `60·2.54/72.27` pixels here.

use helixlang::{Arrow, Item, Style, Tip, TipKind, compile};

fn style_at(width: f32, body: &str) -> Style {
    let doc =
        format!("draw line([0, 0],[100, 0], stroke='text', width={width}) {body};");
    let figure = compile(&doc).unwrap_or_else(|d| {
        panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        )
    });
    match &figure.items[0] {
        Item::Line { style, .. } => style.clone(),
        other => panic!("expected a line, got {other:?}"),
    }
}

fn svg_of(width: f32, body: &str) -> String {
    let doc =
        format!("draw line([0, 0],[100, 0], stroke='text', width={width}) {body};");
    match compile(&doc) {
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

fn tip(style: &Style) -> Tip {
    style.heads.at(Arrow::End)[0]
}

/// The paths of the file, in the order they were written.
fn paths(svg: &str) -> Vec<String> {
    svg.lines()
        .filter(|l| l.starts_with("<path"))
        .map(|l| l.to_string())
        .collect()
}

fn numbers(line: &str) -> Vec<f32> {
    let d = line
        .split("d=\"")
        .nth(1)
        .expect("a path has d")
        .split('"')
        .next()
        .unwrap();
    d.split(|c: char| !c.is_ascii_digit() && c != '-' && c != '.')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("a number"))
        .collect()
}

/// Where the stroke (the first path) ends.
fn stroke_end(svg: &str) -> f32 {
    let line = svg
        .lines()
        .find(|l| l.starts_with("<path"))
        .expect("a stroke");
    numbers(line)
        .chunks(2)
        .map(|p| p[0])
        .next_back()
        .expect("two points")
}

#[test]
fn the_older_head_is_sized_from_the_librarys_numbers() {
    let s = style_at(1.0, "| with(arrow=tip('Classical TikZ Rightarrow'))");
    let t = tip(&s);
    assert_eq!(t.kind, TipKind::ClassicalRight);
    // `line width = 0pt 0.8 1` — a pen of 0.8 of the path's width.
    assert!((t.line - 0.8).abs() < 1e-4, "pen {}", t.line);
    // `length = +1.05pt 1.925`, less the pen the drawing takes off.
    assert!((t.length - 3.3392).abs() < 1e-3, "length {}", t.length);
    // `width' = +0pt 1.9237`, of the painted length.
    assert!((t.width - 7.9626).abs() < 1e-2, "width {}", t.width);
}

#[test]
fn the_newer_head_is_sized_from_the_librarys_numbers() {
    let s = style_at(1.0, "| with(arrow=tip('Computer Modern Rightarrow'))");
    let t = tip(&s);
    assert_eq!(t.kind, TipKind::CmRight);
    assert!((t.line - 1.0).abs() < 1e-4, "pen {}", t.line);
    assert!((t.length - 4.5739).abs() < 1e-3, "length {}", t.length);
    assert!((t.width - 11.6876).abs() < 1e-2, "width {}", t.width);
}

#[test]
fn the_printed_length_counts_the_pen_at_both_ends() {
    // A point, 60 to the centimetre and 72.27 to the inch.
    let pt = 60.0 * 2.54 / 72.27;
    for (name, dim, lwf, pen) in [
        ("Classical TikZ Rightarrow", 1.05, 1.925, 0.8),
        ("Computer Modern Rightarrow", 1.6, 2.2, 1.0),
    ] {
        let s = style_at(4.0, &format!("| with(arrow=tip('{name}'))"));
        let t = tip(&s);
        let painted = dim * pt + lwf * 4.0;
        assert!(
            (t.line + t.length - painted).abs() < 1e-3,
            "{name}: pen + length {} vs printed {painted}",
            t.line + t.length
        );
        assert!((t.line - pen * 4.0).abs() < 1e-4, "{name}: pen {}", t.line);
    }
}

#[test]
fn a_later_length_moves_the_width_with_it() {
    // `5mm` is thirty pixels. `width'` is a late option in TikZ, so the width
    // follows the length unless the width is named itself
    // (`pgfmanual-en-tikz-arrows.tex:450-458`).
    let s = style_at(
        1.0,
        "| with(arrow=tip('Classical TikZ Rightarrow', length=30))",
    );
    let t = tip(&s);
    assert!((t.length - 29.2).abs() < 1e-3, "length {}", t.length);
    assert!((t.width - 57.711).abs() < 1e-2, "width {}", t.width);

    // Naming the pen as well leaves the width alone.
    let s = style_at(
        1.0,
        "| with(arrow=tip('Classical TikZ Rightarrow', length=30, width=20))",
    );
    let t = tip(&s);
    assert!((t.width - 20.0).abs() < 1e-3, "width {}", t.width);
}

#[test]
fn painted_length_includes_the_resolved_arrow_pen() {
    for name in ["To", "Classical TikZ Rightarrow"] {
        for (options, pen) in [("line_width=4", 4.), ("line_ratio=0.1", 3.)] {
            let s = style_at(
                2.,
                &format!(
                    "| with(arrow=tip('{name}', length=30, scale=[2,1], {options}))"
                ),
            );
            let t = tip(&s);
            assert_eq!(t.line, pen);
            assert_eq!(t.length + t.line, 60., "{name}: {options}");
        }
    }
}

#[test]
fn the_line_stops_a_fraction_of_a_pen_behind_the_drawn_point() {
    // `line end` is `.5` of a pen behind the point for the newer head and
    // `.6` for the older one; the join reaches half a pen in front of it
    // (`pgflibraryarrows.meta.code.tex:552-560`、`:692-700`).
    let wide = svg_of(6.0, "| with(arrow=tip('Computer Modern Rightarrow'))");
    assert!(
        (stroke_end(&wide) - 94.0).abs() < 1e-3,
        "{}",
        stroke_end(&wide)
    );

    let old = svg_of(6.0, "| with(arrow=tip('Classical TikZ Rightarrow'))");
    // lead 0.5·4.8 plus cut 0.6·4.8.
    assert!(
        (stroke_end(&old) - 94.72).abs() < 1e-3,
        "{}",
        stroke_end(&old)
    );
}

#[test]
fn a_miter_join_reaches_further_out_than_a_round_one() {
    // The two flanks are fixed cubics, so the miter at the point is given by
    // the last control point: `6.4 · length / inner` is its cotangent
    // (`pgflibraryarrows.meta.code.tex:540-551`).
    let s = style_at(
        6.0,
        "| with(arrow=tip('Classical TikZ Rightarrow', join='miter'))",
    );
    let t = tip(&s);
    // painted 13.764, pen 4.8, drawn part 8.964, inner 21.68.
    let miter = 0.5 * 4.8 * (1.0 + (6.4 * 8.964 / 21.68f32).powi(2)).sqrt();
    assert!((miter - 6.789).abs() < 1e-2, "miter {miter}");
    assert!((t.lead(6.0) - miter).abs() < 1e-2, "lead {}", t.lead(6.0));

    let round = style_at(6.0, "| with(arrow=tip('Classical TikZ Rightarrow'))");
    assert!((tip(&round).lead(6.0) - 2.4).abs() < 1e-3);
}

#[test]
fn the_point_of_the_shape_is_the_paths_end() {
    let svg = svg_of(6.0, "| with(arrow=tip('Computer Modern Rightarrow'))");
    let head = paths(&svg).pop().expect("a head");
    let n = numbers(&head);
    // The drawn point sits half a pen before the written end, and the curve
    // starts a whole drawn length behind it.
    assert!(
        (n[0] - (100.0 - 3.0 - 10.5739)).abs() < 1e-2,
        "back {}",
        n[0]
    );
    assert!((n[1].abs() - 14.3738).abs() < 1e-2, "half width {}", n[1]);
    let point = n
        .chunks(2)
        .max_by(|a, b| a[0].partial_cmp(&b[0]).expect("a number"))
        .expect("the point");
    assert!((point[0] - 97.0).abs() < 1e-3, "point {}", point[0]);
    assert!(point[1].abs() < 1e-3, "point y {}", point[1]);
}

#[test]
fn both_default_to_a_round_cap_and_a_round_join() {
    let svg = svg_of(6.0, "| with(arrow=tip('Computer Modern Rightarrow'))");
    let head = paths(&svg).pop().unwrap();
    assert!(head.contains(r#"stroke-linecap="round""#), "{head}");
    assert!(head.contains(r#"stroke-linejoin="round""#), "{head}");
    // Neither is filled: the pen draws them and nothing else.
    assert!(head.contains(r#"fill="none""#), "{head}");

    // `line cap=butt` takes the cap away and leaves the join round.
    let svg = svg_of(
        6.0,
        "| with(arrow=tip('Computer Modern Rightarrow', cap='butt'))",
    );
    let head = paths(&svg).pop().unwrap();
    assert!(!head.contains("stroke-linecap"), "{head}");
    assert!(head.contains(r#"stroke-linejoin="round""#), "{head}");

    // `sharp` takes both away, and the miter ceiling comes with it.
    let svg = svg_of(
        6.0,
        "| with(arrow=tip('Computer Modern Rightarrow', cap='butt', join='miter'))",
    );
    let head = paths(&svg).pop().unwrap();
    assert!(!head.contains("stroke-linecap"), "{head}");
    assert!(!head.contains("stroke-linejoin"), "{head}");
    assert!(head.contains("stroke-miterlimit"), "{head}");
}

#[test]
fn flex_leaves_them_on_the_tangent() {
    // The library records both visual ends of these two as their own tip end,
    // so a `flex` has no chord to turn (`pgflibraryarrows.meta.code.tex:561`、
    // `:698`); the manual says the example "does not really flex the arrow"
    // (`pgfmanual-en-tikz-arrows.tex:1270-1275`).
    for mode in ["", ", mode='flex'"] {
        let s = style_at(
            6.0,
            &format!("| with(arrow=tip('Computer Modern Rightarrow'{mode}))"),
        );
        assert_eq!(tip(&s).visual(), 0.0, "mode `{mode}`");
    }
}

#[test]
fn the_six_line_styling_examples_are_six_drawings() {
    let src = " draw line([0, 0],[60, 0], width=12, arrow=tip('Computer Modern Rightarrow', cap='butt'));
draw line([0, 40],[60, 40], width=12, arrow=tip('Computer Modern Rightarrow', cap='round'));
draw line([0, 80],[60, 80], width=12, arrow=tip('Computer Modern Rightarrow', join='miter'));
draw line([0, 120],[60, 120], width=12, arrow=tip('Computer Modern Rightarrow', join='round'));
draw line([0, 160],[60, 160], width=12, arrow=tip('Computer Modern Rightarrow', cap='round', join='round'));
draw line([0, 200],[60, 200], width=12, arrow=tip('Computer Modern Rightarrow', cap='butt', join='miter'));
";
    let figure = compile(src).unwrap_or_else(|d| {
        panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        )
    });
    let svg = helixlang::svg::to_svg(&figure);
    let all = paths(&svg);
    assert_eq!(all.len(), 12);
    // The six strokes all give up a pen: a millimetre wide each, `lead` plus
    // `cut` is one pen for a round join and more for a miter. A stroke is a
    // straight run of `L`s; a head is the one place a cubic is written.
    let strokes: Vec<&String> = all.iter().filter(|l| !l.contains(" C ")).collect();
    assert_eq!(strokes.len(), 6);
    let ends: Vec<f32> = strokes
        .iter()
        .map(|l| numbers(l).chunks(2).map(|p| p[0]).next_back().unwrap())
        .collect();
    assert!(
        (ends[1] - 48.0).abs() < 1e-3,
        "round join ends at {}",
        ends[1]
    );
    assert!(
        ends[2] < ends[1] - 5.0,
        "a miter reaches further: {}",
        ends[2]
    );
    assert!(ends[5] < ends[1] - 5.0, "sharp ends at {}", ends[5]);
}

#[test]
fn a_name_that_is_not_one_is_still_an_error() {
    for bad in [
        "Classical TikZ Rightarrows",
        "Computer Modern",
        "Rightarrow",
    ] {
        let doc = format!("draw line([0, 0],[10, 0], arrow=tip('{bad}'));");
        let err = match compile(&doc) {
            Ok(_) => panic!("`{bad}` should not be a name"),
            Err(d) => d
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(err.contains("Unknown"), "{err}");
    }
    // The library's own spelling, in either case.
    for good in ["computer modern rightarrow", "Classical TikZ Rightarrow"] {
        let doc = format!("draw line([0, 0],[10, 0], arrow=tip('{good}'));");
        assert!(compile(&doc).is_ok(), "`{good}` should be a name");
    }
}
