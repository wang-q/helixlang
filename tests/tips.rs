//! Arrow tips: which shape, which size, and where the line stops.
//!
//! The spec is TikZ's own text (`docs/HELIXLANG.md` §3.1「箭头样式」), so most of these
//! read a document, look at the one style it wrote, and check the numbers the
//! spec asked for. The last few look at the SVG, because the one thing a style
//! cannot say is where the *line* ends: an open tip stops the path short, and
//! that is a geometric decision made while writing.

use helixlang::{Arrow, Style, TipFill, TipKind, compile};

fn style(src: &str) -> Style {
    let doc = format!("line (0, 0) (100, 0) stroke=text width=1 {src};");
    let figure = match compile(&doc) {
        Ok(f) => f,
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    match &figure.items[0] {
        helixlang::Item::Line { style, .. } => *style,
        other => panic!("expected a line, got {other:?}"),
    }
}

fn diags(src: &str) -> Vec<helixlang::Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d,
    }
}

fn svg_of(body: &str) -> String {
    let doc = format!("line (0, 0) (100, 0) stroke=text width=1 {body};");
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

/// Every path in the SVG whose `d` the tips produced: the heads come after the
/// stroke, and the stroke is the line's own `d`.
fn heads(svg: &str) -> Vec<String> {
    svg.lines()
        .filter(|l| l.starts_with("<path") && !l.contains("stroke-miterlimit"))
        .map(|l| l.to_string())
        .collect()
}

/// The numbers in one path's `d`, as the writer spells them: `x y` per point.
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

/// Where the stroke (the first path) ends, in the writer's coordinates.
fn stroke_end(svg: &str) -> f32 {
    let line = svg
        .lines()
        .find(|l| l.starts_with("<path"))
        .expect("a stroke");
    let pts = points(line);
    pts.last().expect("two points").0
}

#[test]
fn the_default_head_is_the_triangle_this_language_always_drew() {
    let s = style("arrow=end");
    assert_eq!(s.arrow, Arrow::End);
    assert_eq!(s.heads.nend, 0, "no tip was named");
    // 6 + 2w long, and as wide as the old head: `2 · length · 0.42`.
    let tip = helixlang::Tip::head(1.0);
    assert!((tip.length - 8.0).abs() < 1e-4, "{}", tip.length);
    assert!((tip.width - 6.72).abs() < 1e-4, "{}", tip.width);
    assert_eq!(tip.kind, TipKind::Triangle);
    assert!(!tip.is_open(), "a filled head covers the line's end");
    assert_eq!(tip.shorten(), 0.0, "so the line is not shortened");
}

#[test]
fn a_quoted_spec_says_which_ends_and_which_shape() {
    let s = style("arrow=\"-Stealth\"");
    assert_eq!(s.arrow, Arrow::End);
    assert_eq!(s.heads.nend, 1);
    assert_eq!(s.heads.end[0].kind, TipKind::Stealth);

    let s = style("arrow=\"Stealth[]-\"");
    assert_eq!(s.arrow, Arrow::Start);
    assert_eq!(s.heads.nstart, 1);

    let s = style("arrow=\"Stealth[]-Stealth[]\"");
    assert_eq!(s.arrow, Arrow::Both);
    assert_eq!(s.heads.nstart, 1);
    assert_eq!(s.heads.nend, 1);
}

#[test]
fn the_four_old_words_still_work() {
    for (word, want) in [
        ("start", Arrow::Start),
        ("end", Arrow::End),
        ("both", Arrow::Both),
        ("none", Arrow::No),
    ] {
        assert_eq!(style(&format!("arrow={word}")).arrow, want, "{word}");
    }
}

/// TikZ's first example pair: `->` is the barbed `to`, and the start of a
/// specification is listed the other way round.
#[test]
fn to_is_the_barbed_head_and_it_stops_the_line_at_its_own_back() {
    let s = style("arrow=\"-to\"");
    let tip = s.heads.end[0];
    assert_eq!(tip.kind, TipKind::To);
    assert!(tip.is_open(), "a barb is two strokes, not a fill");
    assert!(tip.line > 0.0, "so it is stroked");
    assert!((tip.shorten() - tip.length).abs() < 1e-4);

    let svg = svg_of("arrow=\"-to\"");
    // 4 + 4.5·w … the width here is 1, so the line gives up 8.5 of its 100.
    let end = stroke_end(&svg);
    assert!(
        (end - (100.0 - tip.length)).abs() < 1e-3,
        "the line should stop at the back of the barb, at {}: {end}\n{svg}",
        100.0 - tip.length
    );
}

#[test]
fn a_length_replaces_the_default_size_and_a_width_can_follow_the_length() {
    let s = style("arrow=\"-{Stealth[length=20]}\"");
    assert!((s.heads.end[0].length - 20.0).abs() < 1e-4);
    // width' is a multiple of the length, so it moves with it.
    let s = style("arrow=\"-{Stealth[width'=0 0.5, length=10]}\"");
    assert!((s.heads.end[0].width - 5.0).abs() < 1e-4);

    // `angle` sets both, from one dimension: length cos A, width 2 sin(A/2).
    let s = style("arrow=\"-{Stealth[angle=60:10]}\"");
    assert!((s.heads.end[0].length - 5.0).abs() < 1e-3);
    assert!((s.heads.end[0].width - 10.0).abs() < 1e-3);
    // `angle'` keeps the length and turns the width.
    let s = style("arrow=\"-{Stealth[length=10, angle'=90]}\"");
    assert!((s.heads.end[0].width - 20.0).abs() < 1e-3);
}

#[test]
fn scale_multiplies_the_sizes_and_not_the_pen() {
    let s = style("arrow=\"-{Stealth[scale=2]}\"");
    let big = s.heads.end[0];
    let s = style("arrow=\"-{Stealth}\"");
    let small = s.heads.end[0];
    assert!((big.length - 2.0 * small.length).abs() < 1e-4);
    assert!((big.width - 2.0 * small.width).abs() < 1e-4);
    assert!((big.inset - 2.0 * small.inset).abs() < 1e-4);

    let s = style("arrow=\"-{Stealth[scale length=2]}\"");
    let long = s.heads.end[0];
    assert!((long.length - 2.0 * small.length).abs() < 1e-4);
    assert!((long.width - small.width).abs() < 1e-4);
}

/// A doubled line has three widths; the outer factor decides which one the tip
/// is measured in (`pgfmanual-en-tikz-arrows.tex:336-356`).
#[test]
fn the_outer_factor_picks_which_of_a_doubled_lines_widths_counts() {
    // width 1, core 3: the stroke covers 5 across, and the pen is 1.
    let total = style("double=bg core=3 arrow=\"-{Latex[length=0 3 0]}\"");
    assert!((total.heads.end[0].length - 15.0).abs() < 1e-3);
    let outer = style("double=bg core=3 arrow=\"-{Latex[length=0 3 1]}\"");
    assert!((outer.heads.end[0].length - 3.0).abs() < 1e-3);
}

#[test]
fn an_open_tip_stops_the_line_at_its_inset() {
    let s = style("arrow=\"-{Stealth[open, length=20]}\"");
    let tip = s.heads.end[0];
    assert_eq!(tip.fill, TipFill::Open);
    assert!((tip.inset - 6.5).abs() < 1e-3, "{}", tip.inset);
    assert!((tip.shorten() - 13.5).abs() < 1e-3, "{}", tip.shorten());

    let svg = svg_of("arrow=\"-{Stealth[open, length=20]}\"");
    // The line stops at length − inset; the tip itself still reaches the end.
    let stop = stroke_end(&svg);
    assert!((stop - 86.5).abs() < 1e-3, "line ends at {stop}, want 86.5");
    assert_eq!(points(&heads(&svg)[0])[0].0, 100.0, "the tip is at the end");
    assert!(
        svg.contains("fill=\"none\""),
        "an open tip is not filled:\n{svg}"
    );
}

#[test]
fn a_colour_inside_the_brackets_paints_the_tip_and_nothing_else() {
    let s = style("arrow=\"-{Stealth[#ff0000]}\"");
    let tip = s.heads.end[0];
    assert_eq!(tip.ink, Some(helixlang::Rgba::rgb(1.0, 0.0, 0.0)));
    let svg = svg_of("arrow=\"-{Stealth[#ff0000]}\"");
    assert!(svg.contains("fill=\"#ff0000\""), "{svg}");
    assert_eq!(heads(&svg).len(), 1, "one stroke and one head:\n{svg}");
}

#[test]
fn a_spec_may_stack_tips_and_the_first_one_sits_at_the_end() {
    let s = style("arrow=\"->>\"");
    assert_eq!(s.heads.nend, 2);
    let (outer, inner) = (s.heads.end[0], s.heads.end[1]);
    let svg = svg_of("arrow=\"->>\"");
    let heads = heads(&svg);
    assert_eq!(heads.len(), 2, "{svg}");
    // The second barb starts one length plus one padding behind the first.
    let back = 100.0 - outer.length - outer.sep;
    let x = points(&heads[1])[1].0; // a barb's first point is its back corner
    assert!(
        (x - back).abs() < 1e-2,
        "the inner barb should start at {back}, it starts at {x}:\n{}",
        heads[1]
    );

    // A written end specification is listed from the path outwards: the last
    // tip written is the one at the very end.
    let s = style("arrow=\"-{Stealth[] Latex[]}\"");
    assert_eq!(s.heads.end[0].kind, TipKind::Latex);
    assert_eq!(s.heads.end[1].kind, TipKind::Stealth);
    let _ = inner;
}

#[test]
fn reversed_turns_the_shape_round_but_leaves_it_at_the_same_end() {
    let s = style("arrow=\"-{Stealth[reversed]}\"");
    assert!(s.heads.end[0].reversed);
    let svg = svg_of("arrow=\"-{Stealth[reversed]}\"");
    let head = &heads(&svg)[0];
    // A reversed Stealth points back along the line: its tip is the *leftmost*
    // point of the shape, not the rightmost one.
    assert!(head.contains("M 100 "), "{head}");

    // Twice is no reversal at all.
    let s = style("arrow=\"-{Stealth[reversed, reversed]}\"");
    assert!(!s.heads.end[0].reversed);
}

#[test]
fn harpoon_keeps_half_and_swap_changes_which_half() {
    let full = svg_of("arrow=\"-Stealth\"");
    let left = svg_of("arrow=\"-{Stealth[left]}\"");
    let right = svg_of("arrow=\"-{Stealth[right]}\"");
    let count = |svg: &str| heads(svg)[0].matches('L').count();
    assert_eq!(count(&full), 3, "the full outline is four points");
    assert_eq!(count(&left), 2, "a harpoon is a sliver: half a head");
    assert_ne!(heads(&left)[0], heads(&right)[0], "swap mirrors it");
    // A filled shape closes along the axis. `Triangle` has no midpoint on its
    // back in the full form, so a half of it has to add one: closing back to
    // the apex would leave two points and no area at all.
    let tri = svg_of("arrow=\"-{Triangle[harpoon]}\"");
    assert_eq!(
        points(&heads(&tri)[0]).len(),
        3,
        "half a triangle keeps the middle of its back edge"
    );
}

#[test]
fn a_spec_that_cannot_be_drawn_says_so() {
    for (src, want) in [
        ("arrow=\"-Stelth\"", "不认识"),
        ("arrow=\"-{Stealth[bend]}\"", "bend"),
        (
            "arrow=\"-{Stealth[] Stealth[] Stealth[] Stealth[] Stealth[]}\"",
            "最多",
        ),
        ("arrow=\"-{Stealth[length=5}\"", "收尾"),
    ] {
        let d = diags(&format!("line (0, 0) (100, 0) stroke=text {src};"));
        assert_eq!(d.len(), 1, "{src} → {d:?}");
        assert!(
            d[0].msg.contains(want),
            "{src} → want {want:?}, got {}",
            d[0].msg
        );
    }
}
