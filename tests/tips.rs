//! Arrow tips: which shape, which size, and where the line stops.
//!
//! The spec is TikZ's own text (`docs/HELIXLANG.md` §3.1「箭头样式」), so most of these
//! read a document, look at the one style it wrote, and check the numbers the
//! spec asked for. The last few look at the SVG, because the one thing a style
//! cannot say is where the *line* ends: an open tip stops the path short, and
//! that is a geometric decision made while writing.

use helixlang::{Arrow, Style, TipFill, TipKind, compile};

fn style(src: &str) -> Style {
    style_at(1.0, src)
}

/// The same, on a line of a given width: a cap wears the line's width, so its
/// own size changes with it.
fn style_at(width: f32, src: &str) -> Style {
    let doc = format!("line (0, 0) (100, 0) stroke=text width={width} {src};");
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
    svg_at(1.0, body)
}

fn svg_at(width: f32, body: &str) -> String {
    let doc = format!("line (0, 0) (100, 0) stroke=text width={width} {body};");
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

/// The span in x of one path, whatever its numbers mean.
fn span_of(line: &str) -> (f32, f32) {
    points(line)
        .iter()
        .map(|p| p.0)
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
            (lo.min(x), hi.max(x))
        })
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

/// Where the stroke begins.
fn stroke_start(svg: &str) -> f32 {
    let line = svg
        .lines()
        .find(|l| l.starts_with("<path"))
        .expect("a stroke");
    points(line).first().expect("two points").0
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
    assert_eq!(tip.shorten(1.0), 0.0, "so the line is not shortened");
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
    assert!((tip.shorten(1.0) - tip.length).abs() < 1e-4);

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
    assert!(
        (tip.shorten(1.0) - 13.5).abs() < 1e-3,
        "{}",
        tip.shorten(1.0)
    );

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

/// `fill=pgffillcolor` is the one colour that is not in the palette: it asks the
/// path what its own fill is (`pgmanual-en-tikz-arrows.tex:846-855`).
#[test]
fn pgffillcolor_asks_the_path_what_its_fill_is() {
    let s = style("arrow=\"-{Stealth[fill=pgffillcolor]}\"");
    assert_eq!(s.heads.end[0].fill, TipFill::Path);

    let svg = svg_of("fill=#ff8080 arrow=\"-{Stealth[fill=pgffillcolor]}\"");
    let head = &heads(&svg)[0];
    assert!(
        head.contains("fill=\"#ff8080\""),
        "want the path's fill:\n{svg}"
    );
}

/// A drawn line that is not filled has no fill colour of its own; TikZ leaves
/// the tip in the drawing colour then, which is what a tip with no `fill` gets
/// anyway.
#[test]
fn pgffillcolor_with_no_fill_of_its_own_takes_the_stroke() {
    let svg = svg_of("arrow=\"-{Stealth[fill=pgffillcolor]}\"");
    let ink = helixlang::palette::text().hex();
    let head = &heads(&svg)[0];
    assert!(head.contains(&format!("fill=\"{ink}\"")), "{svg}");
}

/// One colour per tip is not something a gradient can answer, so the pair is
/// refused at compile time rather than resolved by a guess.
#[test]
fn a_gradient_has_no_single_colour_to_give_a_tip() {
    let d = diags(
        "line (0, 0) (100, 0) fill=#ff0000..#0000ff arrow=\"-{Stealth[fill=pgffillcolor]}\";",
    );
    let msg = d
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(msg.contains("pgffillcolor"), "{msg}");
    assert!(msg.contains("平涂"), "{msg}");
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
    // The line reaches the outermost tip, so the barb behind it is threaded:
    // TikZ's "the line always ended at the last of the arrow tips"
    // (`pgfmanual-en-tikz-arrows.tex:1391`).
    let stop = stroke_end(&svg);
    assert!(
        (stop - (100.0 - outer.length)).abs() < 1e-2,
        "the line should reach the outer barb's back, at {}: {stop}",
        100.0 - outer.length
    );

    // A written end specification is listed from the path outwards: the last
    // tip written is the one at the very end.
    let s = style("arrow=\"-{Stealth[] Latex[]}\"");
    assert_eq!(s.heads.end[0].kind, TipKind::Latex);
    assert_eq!(s.heads.end[1].kind, TipKind::Stealth);
    let _ = inner;
}

/// `<` is the same barb as `>`: a tip's own frame points out of the path, so
/// the one that comes to a point at an end leaves a start pointing back
/// (`pgfmanual-en-tikz-arrows.tex:103-109`).
#[test]
fn the_less_than_sign_is_the_barb_seen_from_the_other_side() {
    let left = svg_of("arrow=\"<-\"");
    let right = svg_of("arrow=\"->\"");
    // A barb's point is at the end of the path it hangs on; its two arms reach
    // back from there. The start one therefore points left, at `0`.
    let span = |svg: &str| {
        points(&heads(svg)[0])
            .iter()
            .map(|p| p.0)
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
                (lo.min(x), hi.max(x))
            })
    };
    let (lo, hi) = span(&left);
    assert!(
        (lo - 0.0).abs() < 1e-3 && hi > 1.0,
        "a start barb: {lo}..{hi}"
    );
    let (lo, hi) = span(&right);
    assert!(
        (hi - 100.0).abs() < 1e-3 && lo < 99.0,
        "an end barb: {lo}..{hi}"
    );

    // In an end specification it is the barb turned round, so its point is at
    // the back of the tip rather than at the path's own end.
    let s = style("arrow=\"-<\"");
    assert!(s.heads.end[0].reversed);
    let s = style("arrow=\"<-\"");
    assert!(!s.heads.start[0].reversed);
    // Stacked, both sides read three barbs.
    let s = style("arrow=\"<<<->>>\"");
    assert_eq!((s.heads.nstart, s.heads.nend), (3, 3));
}

/// `.` names the tip the line stops at; the tips outside it are drawn but the
/// line no longer reaches them (`pgfmanual-en-tikz-arrows.tex:1395-1412`).
#[test]
fn a_dot_stops_the_line_at_the_tip_it_names() {
    // No dot: the line reaches the outermost barb, so all three are threaded.
    let plain = svg_of("arrow=\"<<<-\"");
    let s = style("arrow=\"<<<-\"");
    assert_eq!(s.heads.nstart, 3);
    let outer = s.heads.start[0];
    let full = stroke_start(&plain);
    assert!(
        (full - outer.length).abs() < 1e-2,
        "the line should start at the outer barb's back, at {}: {full}",
        outer.length
    );

    // A dot after the first one written leaves the line at the second: shorter
    // by the third barb and the room between them.
    let dotted = svg_of("arrow=\"<.<<-\"");
    let s = style("arrow=\"<.<<-\"");
    assert_eq!(
        s.heads.nstart, 3,
        "the tips outside the dot are still drawn"
    );
    let mid = s.heads.start[1];
    let stop = stroke_start(&dotted);
    let want = outer.length + outer.sep + mid.length;
    assert!(
        (stop - want).abs() < 1e-2,
        "the line should start at {}, it starts at {stop}",
        want
    );
    assert!(
        stop > full + 1.0,
        "a dot shortens the line: {stop} vs {full}"
    );
}

/// A dot at the inner end of an end specification leaves the line no tip to
/// reach, and it stops behind the whole stack.
#[test]
fn a_dot_in_front_of_every_tip_stops_the_line_behind_them_all() {
    let s = style("arrow=\"-{.>>>}\"");
    assert_eq!(s.heads.nend, 3);
    let svg = svg_of("arrow=\"-{.>>>}\"");
    let stop = stroke_end(&svg);
    let last = s.heads.end[2];
    let want = s.heads.end[0].length
        + s.heads.end[0].sep
        + s.heads.end[1].length
        + s.heads.end[1].sep
        + last.length
        + last.sep;
    assert!(
        (stop - (100.0 - want)).abs() < 1e-2,
        "the line should stop at {}, it stops at {stop}",
        100.0 - want
    );
    assert_eq!(heads(&svg).len(), 3, "all three tips are drawn:\n{svg}");
}

/// A filled stack is covered by its own ink, so the dot changes nothing the
/// picture shows — the `d` string stays what it was.
#[test]
fn a_dot_between_filled_tips_moves_nothing() {
    let plain = svg_of("arrow=\"-{Stealth[] Stealth[] Stealth[]}\"");
    let dotted = svg_of("arrow=\"-{Stealth[] . Stealth[] Stealth[]}\"");
    assert_eq!(plain, dotted);
}

#[test]
fn a_spec_that_cannot_be_drawn_says_so() {
    for (src, want) in [
        ("arrow=\"-Stelth\"", "不认识"),
        // A cap's name has a space in it; TikZ splits it the same way.
        ("arrow=\"-ButtCap\"", "不认识"),
        (
            "arrow=\"-{Stealth[] Stealth[] Stealth[] Stealth[] Stealth[]}\"",
            "最多",
        ),
        ("arrow=\"-{Stealth[length=5}\"", "收尾"),
        // Two dots would name two ends for one line.
        ("arrow=\"-{>.>.}\"", "一个"),
        // A name and a dot run into each other: TikZ needs the brackets.
        ("arrow=\"-Stealth.\"", "隔开"),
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

/// A cap is a tip whose thickness is the line's own width, and whose body is
/// half of it. TikZ declares five of them in `pgflibraryarrows.meta.code.tex`
/// (`1286`、`1335`、`1377`、`1423`、`1453`), all off the same `length = +0pt .5`.
#[test]
fn a_cap_is_as_thick_as_the_line_it_ends() {
    let s = style_at(10.0, "arrow=\"-Butt Cap\"");
    let tip = s.heads.end[0];
    assert_eq!(tip.kind, TipKind::ButtCap);
    assert!(tip.is_cap());
    assert!(
        (tip.length - 5.0).abs() < 1e-4,
        "half the line: {}",
        tip.length
    );
    assert!(
        (tip.width - 10.0).abs() < 1e-4,
        "the line's width: {}",
        tip.width
    );
    assert_eq!(tip.sep, 0.0, "caps sit edge to edge");

    // A fast cap is that much again, because its inset is another half.
    let s = style_at(10.0, "arrow=\"-Fast Round\"");
    let tip = s.heads.end[0];
    assert!((tip.length - 10.0).abs() < 1e-4, "{}", tip.length);
    assert!((tip.inset - 5.0).abs() < 1e-4, "{}", tip.inset);

    // The tail a plain cap wears is not part of its length, so a later
    // `length=` still means the body (TikZ's `length=.5ex` in the manual's
    // samples leaves the tail where it was).
    let s = style_at(10.0, "arrow=\"-{Round Cap[length=20]}\"");
    assert!((s.heads.end[0].length - 20.0).abs() < 1e-4);
    let svg = svg_at(10.0, "arrow=\"-{Round Cap[length=20]}\"");
    let (lo, hi) = span_of(&heads(&svg)[0]);
    assert!(
        (hi - 100.0).abs() < 1e-3 && (lo - (100.0 - 20.0 - 7.5)).abs() < 1e-3,
        "a 20-long body and the 0.75 line widths of tail reach {lo}..{hi}"
    );
}

/// A stroke under a cap has to stop where the cap covers it: a cap is filled,
/// but the renderer's own round cap would still poke out of its flat face
/// (`pgflibraryarrows.meta.code.tex:1341`).
#[test]
fn the_stroke_stops_under_a_cap() {
    let svg = svg_at(10.0, "cap=round arrow=\"-Butt Cap\"");
    // One line width back, so the round ink reaches the cap's body and no
    // further.
    let stop = stroke_end(&svg);
    assert!(
        (stop - 90.0).abs() < 1e-3,
        "the ink ends at {stop}, want 90"
    );
    assert!(
        svg.contains("stroke-linecap=\"round\""),
        "the line's own cap is round:\n{svg}"
    );
    let (lo, hi) = span_of(&heads(&svg)[0]);
    assert!(
        (lo - 87.5).abs() < 1e-3 && (hi - 100.0).abs() < 1e-3,
        "the cap covers {lo}..{hi}: 1.25 line widths, the last of them over the ink"
    );
    // The body is a rectangle as thick as the line.
    let corners: Vec<f32> = points(&heads(&svg)[0]).iter().map(|p| p.1).collect();
    assert!(
        corners.iter().any(|y| (y + 5.0).abs() < 1e-3)
            && corners.iter().any(|y| (y - 5.0).abs() < 1e-3),
        "half a line width either side of the axis: {corners:?}"
    );
}

/// `Round Cap` is a half ellipse on the end of the tail, `Triangle Cap` a
/// wedge; the drawn body is what the manual's samples vary with `length=`
/// (`pgflibraryarrows.meta.code.tex:1300-1320`、`:1390-1420`).
#[test]
fn the_plain_caps_are_a_half_ellipse_and_a_wedge() {
    let round = svg_at(10.0, "arrow=\"-Round Cap\"");
    let head = &heads(&round)[0];
    assert_eq!(head.matches('C').count(), 2, "two quarter curves: {head}");
    assert_eq!(
        head.matches('L').count(),
        2,
        "along the top, then back along the tail"
    );

    let wedge = svg_at(10.0, "arrow=\"-Triangle Cap\"");
    let head = &heads(&wedge)[0];
    assert!(!head.contains('C'), "a wedge is straight edges: {head}");
    let apex = points(head)
        .iter()
        .filter(|p| (p.0 - 100.0).abs() < 1e-3)
        .count();
    assert_eq!(apex, 1, "one point at the path's end: {head}");
    // The triangle's base is one body behind its point, and the tail behind it.
    let (lo, hi) = span_of(head);
    assert!(
        (lo - 87.5).abs() < 1e-3 && (hi - 100.0).abs() < 1e-3,
        "{lo}..{hi}"
    );
}

/// The two fast caps are set forward by half a line width, which scoops their
/// back out; they are meant to be stacked behind a `Round Cap`
/// (`pgflibraryarrows.meta.code.tex:1466-1488`, and the manual's own sample
/// `-{Round Cap[]. Fast Round[] Fast Round[]}`, `pgfmanual-en-tikz-arrows.tex:2422`).
#[test]
fn caps_stack_edge_to_edge_so_the_end_reads_as_one() {
    let svg = svg_at(10.0, "arrow=\"-{Round Cap[] . Fast Round[] Fast Round[]}\"");
    let stack = heads(&svg);
    assert_eq!(stack.len(), 3, "{svg}");
    // From the outermost inwards: two bumps one line width each, then the
    // round cap, whose tail reaches furthest back. No gaps: `sep` is zero.
    let want = [(90.0, 100.0), (80.0, 90.0), (67.5, 80.0)];
    for (head, (lo, hi)) in stack.iter().zip(want) {
        let (got_lo, got_hi) = span_of(head);
        assert!(
            (got_lo - lo).abs() < 1e-3 && (got_hi - hi).abs() < 1e-3,
            "want {lo}..{hi}, got {got_lo}..{got_hi}: {head}"
        );
    }
    // The line stops at the cap the dot names, which is the innermost one
    // here: three line widths back, inside its tail.
    let stop = stroke_end(&svg);
    assert!(
        (stop - 70.0).abs() < 1e-3,
        "the ink ends at {stop}, want 70"
    );

    // A fast cap alone leaves its scoop open at the back.
    let fast = svg_at(10.0, "arrow=\"-Fast Triangle\"");
    let head = &heads(&fast)[0];
    assert_eq!(
        points(head).len(),
        6,
        "a notched back needs two more points: {head}"
    );
    let (lo, hi) = span_of(head);
    assert!(
        (lo - 90.0).abs() < 1e-3 && (hi - 100.0).abs() < 1e-3,
        "{lo}..{hi}"
    );
}
