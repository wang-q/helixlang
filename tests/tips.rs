//! Arrow tips: which shape, which size, and where the line stops.
//!
//! The spec is TikZ's own text (`docs/HELIXLANG.md` §2.3「箭头样式」), so most of these
//! read a document, look at the one style it wrote, and check the numbers the
//! spec asked for. The last few look at the SVG, because the one thing a style
//! cannot say is where the *line* ends: an open tip stops the path short, and
//! that is a geometric decision made while writing.

use helixlang::{Arrow, Style, TipFill, TipKind, TipMode, compile};

fn style(src: &str) -> Style {
    style_at(1.0, src)
}

/// The same, on a line of a given width: a cap wears the line's width, so its
/// own size changes with it.
fn style_at(width: f32, src: &str) -> Style {
    let doc = format!("draw line([0, 0],[100, 0], stroke='text', width={width}) {src};");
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

/// Every path in the SVG whose `d` the tips produced. A stroke is a two-point
/// path — `M x y L x y` — and a tip is at least three: a barb's two back
/// corners and its point. `Bar` and `Bracket` are a stroke laid across the
/// point and are two as well, so no test here asks for one of those this way.
fn heads(svg: &str) -> Vec<String> {
    svg.lines()
        .filter(|l| l.starts_with("<path") && points(l).len() >= 3)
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
    let s = style("| with(arrow='end')");
    assert_eq!(s.arrow, Arrow::End);
    assert_eq!(s.heads.nend, 0, "no tip was named");
    // 6 + 2w long, and as wide as the old head: `2 · length · 0.42`.
    let tip = helixlang::Tip::head(1.0);
    assert!((tip.length - 8.0).abs() < 1e-4, "{}", tip.length);
    assert!((tip.width - 6.72).abs() < 1e-4, "{}", tip.width);
    assert_eq!(tip.kind, TipKind::Triangle);
    assert!(!tip.is_open(), "a filled head is drawn as one outline");
    // It hides the line everywhere it is wider than it, which is everywhere
    // but its own point: there the outline is nought wide, so the line stops
    // where the head is one line width across — `line · length / head width`
    // behind the point (`ir::Tip::shorten`).
    let want = 1.0 * 8.0 / 6.72;
    assert!(
        (tip.shorten(1.0) - want).abs() < 1e-4,
        "the line should stop {want} inside the head, it stops {}",
        tip.shorten(1.0)
    );
}

#[test]
fn the_default_head_is_not_the_triangle_the_library_names() {
    // `arrow="end"` uses length `6 + 2w`, width factor 0.84 and tip angle
    // `2·atan(0.42)`. The library's `Triangle` uses `angle=60:2.7pt 3.6`.
    // Keep both proportions as documented in `docs/DESIGN.md`.
    let plain = helixlang::Tip::head(1.0);
    let named = style("| with(arrow=\"-Triangle\")").heads.end[0];
    let apex = |t: &helixlang::Tip| 2.0 * (0.5 * t.width / t.length).atan().to_degrees();
    assert!((apex(&plain) - 45.56).abs() < 0.05, "end: {}", apex(&plain));
    assert!(
        (apex(&named) - 60.0).abs() < 0.05,
        "Triangle: {}",
        apex(&named)
    );
    assert!((plain.length - 8.0).abs() < 1e-4 && (plain.width - 6.72).abs() < 1e-4);
    assert!((named.length - 8.05).abs() < 0.01 && (named.width - 9.29).abs() < 0.01);
    assert_eq!(plain.kind, named.kind, "one outline, two proportions");
    // 默认那支的宽跟着长走（`width_of`），`Triangle` 的宽由 `angle` 那一次走定下。
    assert!(plain.width_of > 0.0 && named.width_of == 0.0);
}

#[test]
fn a_quoted_spec_says_which_ends_and_which_shape() {
    let s = style("| with(arrow=\"-Stealth\")");
    assert_eq!(s.arrow, Arrow::End);
    assert_eq!(s.heads.nend, 1);
    assert_eq!(s.heads.end[0].kind, TipKind::Stealth);

    let s = style("| with(arrow=\"Stealth[]-\")");
    assert_eq!(s.arrow, Arrow::Start);
    assert_eq!(s.heads.nstart, 1);

    let s = style("| with(arrow=\"Stealth[]-Stealth[]\")");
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
        assert_eq!(
            style(&format!("| with(arrow='{word}')")).arrow,
            want,
            "{word}"
        );
    }
}

/// TikZ's first example pair: `->` is the barbed `to`, whose ink is drawn
/// around the line's end rather than in front of its own point.
#[test]
fn to_is_the_old_barb_drawn_around_the_line_s_end() {
    let s = style("| with(arrow=\"-to\")");
    let tip = s.heads.end[0];
    assert_eq!(tip.kind, TipKind::To);
    assert!(tip.is_open(), "a barb is two strokes, not a fill");
    assert!(tip.line > 0.0, "so it is stroked");
    assert!(
        tip.cap_round && tip.join_round,
        "the library's pen ends and joins round"
    );
    // The library's own numbers: `t = 0.28pt + 0.3w`, the back `3.75t` behind
    // the point, eight `t` across, and a pen of `0.8w`
    // (`basiclayer/pgfcorearrows.code.tex:1143-1169`).
    const PT: f32 = 60.0 * 2.54 / 72.27;
    let t = 0.28 * PT + 0.3;
    assert!((tip.length - 3.75 * t).abs() < 1e-3, "{}", tip.length);
    assert!((tip.width - 8.0 * t).abs() < 1e-3, "{}", tip.width);
    assert!((tip.line - 0.8).abs() < 1e-4);
    // Its point stands `0.75t` in front of the path's end, and the ink of the
    // round join half a pen beyond that: `0.21pt + 0.625w` in all.
    let reach = 0.21 * PT + 0.625;
    assert!(
        (tip.lead(1.0) - 0.5 * tip.line).abs() < 1e-4,
        "{}",
        tip.lead(1.0)
    );
    assert!(
        (tip.shorten(1.0) - reach).abs() < 1e-4,
        "the line should stop {} short of the end, it stops {}",
        reach,
        tip.shorten(1.0)
    );

    let svg = svg_of("| with(arrow=\"-to\")");
    let end = stroke_end(&svg);
    assert!(
        (end - (100.0 - tip.shorten(1.0))).abs() < 1e-2,
        "the line should stop at {}, a barb's reach in: {end}\n{svg}",
        100.0 - tip.shorten(1.0)
    );
}

#[test]
fn a_length_moves_the_width_with_it_unless_the_width_was_written() {
    // `Stealth`'s `width'` is .75 of its length, so a written length brings the
    // width along (`pgfmanual-en-tikz-arrows.tex:450-458`).
    let s = style("| with(arrow=\"-{Stealth[length=20]}\")");
    assert!((s.heads.end[0].length - 20.0).abs() < 1e-4);
    assert!((s.heads.end[0].width - 15.0).abs() < 1e-4);

    // A written `width=` in the same list is the one that stays.
    let s = style("| with(arrow=\"-{Stealth[length=20, width=5]}\")");
    assert!((s.heads.end[0].width - 5.0).abs() < 1e-4);

    // `width'` is a multiple of the length, so it moves with it.
    let s = style("| with(arrow=\"-{Stealth[width'=0 0.5, length=10]}\")");
    assert!((s.heads.end[0].width - 5.0).abs() < 1e-4);

    // A barb's width is a dimension plus line widths, and takes no part in it.
    let s = style("| with(arrow=\"-{to[length=20]}\")");
    assert!((s.heads.end[0].length - 20.0).abs() < 1e-4);
    assert!(
        (s.heads.end[0].width - 7.1237).abs() < 1e-3,
        "{}",
        s.heads.end[0].width
    );

    // `angle` sets both, from one dimension: the walk goes half the angle off
    // the axis, so the length is that cosine and the width twice that sine.
    let s = style("| with(arrow=\"-{Stealth[angle=60:10]}\")");
    assert!((s.heads.end[0].length - 8.660_254).abs() < 1e-3);
    assert!((s.heads.end[0].width - 10.0).abs() < 1e-3);
    // `angle'` keeps the length and turns the width.
    let s = style("| with(arrow=\"-{Stealth[length=10, angle'=90]}\")");
    assert!((s.heads.end[0].width - 20.0).abs() < 1e-3);
}

/// The three tips whose sizes were once fitted to the picture now come out of
/// the library's own declarations, dimension and all.
#[test]
fn three_tips_are_sized_as_the_library_declares_them() {
    // One TeX point, in the pixels of this paper.
    const PT: f32 = 60.0 * 2.54 / 72.27;

    // `Latex`: `length = +3pt 4.5 .8`, `width' = +0pt .75`
    // (`libraries/pgflibraryarrows.meta.code.tex:812-813`).
    let s = style("| with(arrow=\"-Latex\")");
    let t = s.heads.end[0];
    assert!((t.length - (3.0 * PT + 4.5)).abs() < 1e-3, "{}", t.length);
    assert!((t.width - 0.75 * t.length).abs() < 1e-3, "{}", t.width);

    // `Triangle` is `Stealth[inset=0, angle=60:2.7pt 3.6]` (`:1593`): the walk
    // is a hypotenuse, so the depth is its cosine of thirty degrees and the
    // span all of it.
    let s = style("| with(arrow=\"-Triangle\")");
    let t = s.heads.end[0];
    let d = 2.7 * PT + 3.6;
    assert!((t.length - 0.866_025_4 * d).abs() < 1e-3, "{}", t.length);
    assert!((t.width - d).abs() < 1e-3, "{}", t.width);
    assert_eq!(t.inset, 0.0, "`angle` cuts nothing in");
    // The walk sets the width itself, so a written `length=` leaves it.
    let s = style("| with(arrow=\"-{Triangle[length=20]}\")");
    assert!((s.heads.end[0].width - d).abs() < 1e-3);

    // `Bar` and `Bracket` are one `Tee Barb` at two lengths: `width = +3pt 4`
    // for both, and the bracket's `inset' = +0pt 1` puts its bar on the very
    // end of its arms (`:443`、`:1596-1597`).
    let s = style("| with(arrow=\"-Bar\")");
    assert!((s.heads.end[0].width - (3.0 * PT + 4.0)).abs() < 1e-3);
    let s = style("| with(arrow=\"-Bracket\")");
    let t = s.heads.end[0];
    assert!((t.length - (0.75 * PT + 1.0)).abs() < 1e-3, "{}", t.length);
    assert!((t.width - (3.0 * PT + 4.0)).abs() < 1e-3, "{}", t.width);
    assert!((t.inset - t.length).abs() < 1e-4, "the bar is at the tip");
    // A written length drags the inset with it, the way `inset'` says.
    let s = style("| with(arrow=\"-{Bracket[length=20]}\")");
    assert!((s.heads.end[0].inset - 20.0).abs() < 1e-3);
}

#[test]
fn scale_multiplies_the_sizes_and_not_the_pen() {
    let s = style("| with(arrow=\"-{Stealth[scale=2]}\")");
    let big = s.heads.end[0];
    let s = style("| with(arrow=\"-{Stealth}\")");
    let small = s.heads.end[0];
    assert!((big.length - 2.0 * small.length).abs() < 1e-4);
    assert!((big.width - 2.0 * small.width).abs() < 1e-4);
    assert!((big.inset - 2.0 * small.inset).abs() < 1e-4);

    let s = style("| with(arrow=\"-{Stealth[scale length=2]}\")");
    let long = s.heads.end[0];
    assert!((long.length - 2.0 * small.length).abs() < 1e-4);
    assert!((long.width - small.width).abs() < 1e-4);
}

/// A doubled line has three widths; the outer factor decides which one the tip
/// is measured in (`pgfmanual-en-tikz-arrows.tex:336-356`).
#[test]
fn the_outer_factor_picks_which_of_a_doubled_lines_widths_counts() {
    // width 1, core 3: the stroke covers 5 across, and the pen is 1.
    let total = style("| with(double=['bg',3], arrow=\"-{Latex[length=0 3 0]}\")");
    assert!((total.heads.end[0].length - 15.0).abs() < 1e-3);
    let outer = style("| with(double=['bg',3], arrow=\"-{Latex[length=0 3 1]}\")");
    assert!((outer.heads.end[0].length - 3.0).abs() < 1e-3);
}

#[test]
fn an_open_tip_stops_the_line_inside_its_own_ink() {
    let s = style("| with(arrow=\"-{Stealth[open, length=20]}\")");
    let tip = s.heads.end[0];
    assert_eq!(tip.fill, TipFill::Open);
    // `length=20` moves the width too: a `Stealth`'s `width'` is three quarters
    // of its length, so the notch is at .325 and the span 15.
    assert!((tip.width - 15.0).abs() < 1e-3, "{}", tip.width);
    assert!((tip.inset - 6.5).abs() < 1e-3, "{}", tip.inset);
    // Behind the notch by the miter its reentrant corner leaves there, less a
    // quarter of the pen's width (`pgflibraryarrows.meta.code.tex:975`).
    assert!(
        (tip.shorten(1.0) - 13.0884).abs() < 1e-3,
        "{}",
        tip.shorten(1.0)
    );

    let svg = svg_of("| with(arrow=\"-{Stealth[open, length=20]}\")");
    // The line stops inside the head, past its notch; the tip itself still
    // reaches the end.
    let stop = stroke_end(&svg);
    assert!(
        (stop - 86.91).abs() < 1e-2,
        "line ends at {stop}, want 86.91"
    );
    assert_eq!(points(&heads(&svg)[0])[0].0, 100.0, "the tip is at the end");
    assert!(
        svg.contains("fill=\"none\""),
        "an open tip is not filled:\n{svg}"
    );
}

/// A tip whose back is a flat edge has no notch to hide behind: the line stops
/// a quarter width inside that edge, where its stroke covers it.
#[test]
fn a_flat_backed_triangle_keeps_a_quarter_width_of_the_line() {
    let s = style("| with(arrow=\"-{Triangle[open, length=20, width'=0 1]}\")");
    let tip = s.heads.end[0];
    assert_eq!(tip.inset, 0.0);
    assert!(
        (tip.shorten(1.0) - 19.75).abs() < 1e-3,
        "{}",
        tip.shorten(1.0)
    );
}

/// Every open tip the line runs into stops under its own ink, at its own place:
/// a flat back keeps a quarter width, `Latex`'s back edge is a pen forward of
/// its length, a kite's tail is pushed forward by the miter at its back
/// corners, a closed round end keeps half its rim, a hook a quarter of its arc.
#[test]
fn the_other_open_tips_stop_under_their_own_ink() {
    let s = style("| with(arrow=\"-{Latex[open]}\")");
    assert!(
        (s.heads.end[0].shorten(1.0) - 10.3264).abs() < 1e-3,
        "{}",
        s.heads.end[0].shorten(1.0)
    );

    let s = style("| with(arrow=\"-{Kite[open]}\")");
    assert!(
        (s.heads.end[0].shorten(1.0) - 12.2844).abs() < 1e-3,
        "{}",
        s.heads.end[0].shorten(1.0)
    );

    // The declaration writes `length = +0.75pt 1.25` and its setup takes half
    // a line width off that; the width is written as four lengths less a line
    // width and loses another one there, which leaves exactly four lengths
    // (`libraries/pgflibraryarrows.meta.code.tex:223-250`). The line stops a
    // quarter width inside the cusp (`:285-289`).
    let s = style("| with(arrow=\"-Hooks\")");
    let hook = s.heads.end[0];
    assert!((hook.length - 2.3316).abs() < 1e-3, "{}", hook.length);
    assert!(
        (hook.width - 4.0 * hook.length).abs() < 1e-3,
        "four lengths tall, {}",
        hook.width
    );
    assert!(
        (hook.shorten(1.0) - (hook.length + 0.25)).abs() < 1e-3,
        "{}",
        hook.shorten(1.0)
    );

    let s = style("| with(arrow=\"-{Circle[open, length=20]}\")");
    assert!((s.heads.end[0].shorten(1.0) - 19.5).abs() < 1e-3);

    // The bar and the bracket are strokes across the point: the line stops a
    // quarter width behind the stroke, and the stroke reaches half a width
    // forward of it.
    for spec in ["-Bar", "-Bracket"] {
        let s = style(&format!("| with(arrow=\"{spec}\")"));
        assert!((s.heads.end[0].shorten(1.0) - 0.75).abs() < 1e-3, "{spec}");
    }
}

/// A circle is a disc a length across, and the length grows by a whole
/// diameter per line width: `length = +2.39365pt +3.191538`, `width' = +0pt 1`
/// (`libraries/pgflibraryarrows.meta.code.tex:1219-1220`). What is drawn here is
/// the ink's own rim — TikZ's ellipse is half a pen inside it, stroked back out
/// (`:1267-1269`) — so `length` is the diameter the eye sees.
#[test]
fn a_circle_is_a_disc_a_length_across() {
    let s = style("| with(arrow=\"-Circle\")");
    let tip = s.heads.end[0];
    assert!((tip.length - 8.2391).abs() < 1e-2, "{}", tip.length);
    assert!((tip.width - tip.length).abs() < 1e-3, "width' is one");
    // A written length carries the width with it, as a `Stealth`'s does.
    let long = style("| with(arrow=\"-{Circle[length=20]}\")");
    assert!((long.heads.end[0].width - 20.0).abs() < 1e-3);

    let svg = svg_of("| with(arrow=\"-Circle\")");
    let pts = points(&heads(&svg)[0]);
    let back = pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
    let front = pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
    let top = pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let bottom = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
    assert!(
        (front - 100.0).abs() < 1e-2 && (back - (100.0 - tip.length)).abs() < 1e-2,
        "the disc spans the length: {back}..{front}"
    );
    assert!(
        ((front - back) - (bottom - top)).abs() < 1e-2,
        "as tall as it is long: {top}..{bottom}"
    );
    assert!((bottom + top).abs() < 1e-2, "symmetric about the line");
    // The line stops under the disc and no further.
    let stop = stroke_end(&svg);
    assert!(
        stop > back && stop < front,
        "line ends at {stop}, outside the disc {back}..{front}"
    );
}

/// The hook is two arcs of one ellipse meeting in a cusp a length behind the
/// front, `width` tall — not a circle of diameter `length`
/// (`libraries/pgflibraryarrows.meta.code.tex:307-312`).
#[test]
fn a_hook_is_two_arcs_meeting_behind_the_line() {
    let s = style("| with(arrow=\"-Hooks\")");
    let (length, width) = (s.heads.end[0].length, s.heads.end[0].width);
    let svg = svg_of("| with(arrow=\"-Hooks\")");
    let pts = points(&heads(&svg)[0]);
    let back = pts.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
    let front = pts.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
    let top = pts.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let bottom = pts.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);

    assert!(
        (front - back - length).abs() < 0.02,
        "深是长：{back} {front}"
    );
    assert!(
        (bottom - top - width).abs() < 0.02,
        "高是宽：{top} {bottom}"
    );
    assert!((top + bottom).abs() < 0.02, "上下对称：{top} {bottom}");
    // The two arcs meet on the axis at the back, and bulge to a quarter width
    // either side of it at the front: the line runs in between the two.
    assert!(
        pts.iter()
            .any(|p| (p.0 - back).abs() < 0.02 && p.1.abs() < 0.02),
        "两只弧在背面相交"
    );
    assert!(
        !pts.iter()
            .any(|p| (p.0 - front).abs() < 0.02 && p.1.abs() < 0.02),
        "正面不在轴上，两只弧之间留着一道口"
    );
    assert!(
        pts.iter().any(
            |p| (p.0 - front).abs() < 0.02 && (p.1.abs() - width / 4.0).abs() < 0.02
        ),
        "正面鼓在四分之一宽处"
    );

    // A shallow arc never reaches the widest point of the ellipse, and its tip
    // end comes back with it, so its ink still lands on the end of the path
    // (`libraries/pgflibraryarrows.meta.code.tex:262-265`).
    let shallow = svg_of("| with(arrow=\"-{Hooks[arc=60]}\")");
    let shallow_front = points(&heads(&shallow)[0])
        .iter()
        .map(|p| p.0)
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        (shallow_front - front).abs() < 0.02,
        "浅弧的墨也落在端点上：{shallow_front} 对 {front}"
    );
}

#[test]
fn a_colour_inside_the_brackets_paints_the_tip_and_nothing_else() {
    let s = style("| with(arrow=\"-{Stealth[#ff0000]}\")");
    let tip = s.heads.end[0];
    assert_eq!(tip.ink, Some(helixlang::Rgba::rgb(1.0, 0.0, 0.0)));
    let svg = svg_of("| with(arrow=\"-{Stealth[#ff0000]}\")");
    assert!(svg.contains("fill=\"#ff0000\""), "{svg}");
    assert_eq!(heads(&svg).len(), 1, "one stroke and one head:\n{svg}");
}
/// `fill=pgffillcolor` is the one colour that is not in the palette: it asks the
/// path what its own fill is (`pgmanual-en-tikz-arrows.tex:846-855`).
#[test]
fn pgffillcolor_asks_the_path_what_its_fill_is() {
    let s = style("| with(arrow=\"-{Stealth[fill=pgffillcolor]}\")");
    assert_eq!(s.heads.end[0].fill, TipFill::Path);

    let svg = svg_of("| with(fill='#ff8080', arrow=\"-{Stealth[fill=pgffillcolor]}\")");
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
    let svg = svg_of("| with(arrow=\"-{Stealth[fill=pgffillcolor]}\")");
    let ink = helixlang::palette::text().hex();
    let head = &heads(&svg)[0];
    assert!(head.contains(&format!("fill=\"{ink}\"")), "{svg}");
}

/// One colour per tip is not something a gradient can answer, so the pair is
/// refused at compile time rather than resolved by a guess.
#[test]
fn a_gradient_has_no_single_colour_to_give_a_tip() {
    let d = diags(
        "draw line([0, 0],[100, 0], fill=['#ff0000','#0000ff'], arrow=\"-{Stealth[fill=pgffillcolor]}\");",
    );
    let msg = d
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(msg.contains("pgffillcolor"), "{msg}");
    assert!(msg.contains("requires a solid path `fill`"), "{msg}");
}

#[test]
fn a_spec_may_stack_tips_and_the_first_one_sits_at_the_end() {
    let s = style("| with(arrow=\"->>\")");
    assert_eq!(s.heads.nend, 2);
    let (outer, inner) = (s.heads.end[0], s.heads.end[1]);
    let svg = svg_of("| with(arrow=\"->>\")");
    let heads = heads(&svg);
    assert_eq!(heads.len(), 2, "{svg}");
    // The second barb sits one padded footprint behind the first, and hangs by
    // its own ink front too: a tip costs the length it covers and the half pen
    // it reaches forward with (`tips::footprint`).
    let back = 100.0 - (outer.lead(1.0) + outer.length + outer.sep) - inner.lead(1.0);
    let x = points(&heads[1])[0].0; // a barb starts at its back corner
    assert!(
        (x - (back - inner.length)).abs() < 1e-2,
        "the inner barb's back should be at {}, it is at {x}:\n{}",
        back - inner.length,
        heads[1]
    );
    // The line reaches the outermost tip, so the barb behind it is threaded:
    // TikZ's "the line always ended at the last of the arrow tips"
    // (`pgfmanual-en-tikz-arrows.tex:1391`).
    let stop = stroke_end(&svg);
    assert!(
        (stop - (100.0 - outer.shorten(1.0))).abs() < 1e-2,
        "the line should reach the outer barb's own ink, at {}: {stop}",
        100.0 - outer.shorten(1.0)
    );

    // A written end specification is listed from the path outwards: the last
    // tip written is the one at the very end.
    let s = style("| with(arrow=\"-{Stealth[] Latex[]}\")");
    assert_eq!(s.heads.end[0].kind, TipKind::Latex);
    assert_eq!(s.heads.end[1].kind, TipKind::Stealth);
    let _ = inner;
}

/// `<` is the same barb as `>`: a tip's own frame points out of the path, so
/// the one that comes to a point at an end leaves a start pointing back
/// (`pgfmanual-en-tikz-arrows.tex:103-109`).
#[test]
fn the_less_than_sign_is_the_barb_seen_from_the_other_side() {
    let left = svg_of("| with(arrow=\"<-\")");
    let right = svg_of("| with(arrow=\"->\")");
    // A barb hangs its *ink* on the end of the path, so its point sits half its
    // pen inside and its two arms reach back from there. The start one
    // therefore points left, with its ink at `0` and its arms reaching into the
    // path.
    let span = |svg: &str| {
        points(&heads(svg)[0])
            .iter()
            .map(|p| p.0)
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
                (lo.min(x), hi.max(x))
            })
    };
    let s = style("| with(arrow=\"<-\")");
    let tip = s.heads.start[0];
    let (lead, arm) = (tip.lead(1.0), tip.length);
    let (lo, hi) = span(&left);
    assert!(
        (lo - lead).abs() < 1e-2 && (hi - (lead + arm)).abs() < 1e-2,
        "a start barb: its point at {lead}, its arms to {}, got {lo}..{hi}",
        lead + arm
    );
    let (lo, hi) = span(&right);
    assert!(
        (hi - (100.0 - lead)).abs() < 1e-2 && (lo - (100.0 - lead - arm)).abs() < 1e-2,
        "an end barb: its point at {}, its arms back to {}, got {lo}..{hi}",
        100.0 - lead,
        100.0 - lead - arm
    );

    // In an end specification it is the barb turned round, so its point is at
    // the back of the tip rather than at the path's own end.
    let s = style("| with(arrow=\"-<\")");
    assert!(s.heads.end[0].reversed);
    let s = style("| with(arrow=\"<-\")");
    assert!(!s.heads.start[0].reversed);
    // Stacked, both sides read three barbs.
    let s = style("| with(arrow=\"<<<->>>\")");
    assert_eq!((s.heads.nstart, s.heads.nend), (3, 3));
}

/// Case is part of a tip's name: `arrows.meta` gives `To` to the modern
/// `\rightarrow`, and the names it has but this language draws no shape for are
/// refused rather than answered with a neighbour
/// (`pgflibraryarrows.meta.code.tex:1589-1602`、`pgfmanual-en-tikz-arrows.tex:2065`).
#[test]
fn a_capital_letter_is_a_different_tip_and_a_missing_one_is_refused() {
    let s = style("| with(arrow=\"-To\")");
    assert_eq!(s.heads.end[0].kind, TipKind::CmRight);
    assert!(s.heads.end[0].line > 0.0, "it is drawn with a pen");

    // `Straight Barb` is the archetypal two-straight-line barb, which nothing
    // here draws; `to` is a barb of a different shape.
    let d = diags("draw line([0, 0],[100, 0], arrow=\"-Straight Barb\");");
    let msg = d
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(msg.contains("Straight Barb"), "{msg}");
}

/// `.` names the tip the line stops at; the tips outside it are drawn but the
/// line no longer reaches them (`pgfmanual-en-tikz-arrows.tex:1395-1412`).
#[test]
fn a_dot_stops_the_line_at_the_tip_it_names() {
    // No dot: the line reaches the outermost barb, so all three are threaded.
    let plain = svg_of("| with(arrow=\"<<<-\")");
    let s = style("| with(arrow=\"<<<-\")");
    assert_eq!(s.heads.nstart, 3);
    let outer = s.heads.start[0];
    let full = stroke_start(&plain);
    assert!(
        (full - outer.shorten(1.0)).abs() < 1e-2,
        "the line should start in the outer barb's own ink, at {}: {full}",
        outer.shorten(1.0)
    );

    // A dot after the first one written leaves the line at the second: shorter
    // by the third barb, the room between them, and the ink the outer one
    // reaches forward with.
    let dotted = svg_of("| with(arrow=\"<.<<-\")");
    let s = style("| with(arrow=\"<.<<-\")");
    assert_eq!(
        s.heads.nstart, 3,
        "the tips outside the dot are still drawn"
    );
    let mid = s.heads.start[1];
    let stop = stroke_start(&dotted);
    let want = outer.lead(1.0) + outer.length + outer.sep + mid.shorten(1.0);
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
    let s = style("| with(arrow=\"-{.>>>}\")");
    assert_eq!(s.heads.nend, 3);
    let svg = svg_of("| with(arrow=\"-{.>>>}\")");
    let stop = stroke_end(&svg);
    let last = s.heads.end[2];
    // Every tip here is threaded, so each costs its own length and the ink in
    // front of its point (`tips::shortening`).
    let t = |tip: helixlang::Tip| tip.lead(1.0) + tip.length + tip.sep;
    let want = t(s.heads.end[0]) + t(s.heads.end[1]) + t(last);
    assert!(
        (stop - (100.0 - want)).abs() < 1e-2,
        "the line should stop at {}, it stops at {stop}",
        100.0 - want
    );
    assert_eq!(heads(&svg).len(), 3, "all three tips are drawn:\n{svg}");
}

/// A filled stack is hidden by its own ink, but the line still stops inside the
/// tip the dot names: the picture keeps its shape, the `d` string does not.
#[test]
fn a_dot_between_filled_tips_moves_the_line_inside_one_of_them() {
    let s = style("| with(arrow=\"-{Stealth[] . Stealth[] Stealth[]}\")");
    let plain = svg_of("| with(arrow=\"-{Stealth[] Stealth[] Stealth[]}\")");
    let dotted = svg_of("| with(arrow=\"-{Stealth[] . Stealth[] Stealth[]}\")");
    assert_ne!(plain, dotted, "the dot moves the end of the line");
    // The dot names the tip on the path's own side of it, which for an end is
    // the last one written — here the innermost. The two outside it are
    // threaded, so each costs its whole drawn length, and the line stops where
    // it hides in the one the dot names (`tips::shortening`).
    let threaded = |t: helixlang::Tip| t.length + t.lead(1.0) + t.sep;
    let (outer, middle, named) = (s.heads.end[0], s.heads.end[1], s.heads.end[2]);
    let want = 100.0 - (threaded(outer) + threaded(middle) + named.shorten(1.0));
    let stop = stroke_end(&dotted);
    assert!(
        (stop - want).abs() < 1e-2,
        "the line should stop at {want}, it stops at {stop}"
    );
}

#[test]
fn a_spec_that_cannot_be_drawn_says_so() {
    for (src, want) in [
        ("| with(arrow=\"-Stelth\")", "Unknown"),
        // A cap's name has a space in it; TikZ splits it the same way.
        ("| with(arrow=\"-ButtCap\")", "Unknown"),
        (
            "| with(arrow=\"-{Stealth[] Stealth[] Stealth[] Stealth[] Stealth[]}\")",
            "at most",
        ),
        ("| with(arrow=\"-{Stealth[length=5}\")", "no closing"),
        // Two dots would name two ends for one line.
        ("| with(arrow=\"-{>.>.}\")", "only one"),
        // A name and a dot run into each other: TikZ needs the brackets.
        ("| with(arrow=\"-Stealth.\")", "separate it"),
        ("| with(arrow=\"-{Stealth[line cap=flat]}\")", "line cap"),
        ("| with(arrow=\"-{Stealth[line join=bevel]}\")", "line join"),
        ("| with(arrow=\"-{Stealth[line cap]}\")", "line cap"),
        ("| with(arrow=\"-{Stealth[open=true]}\")", "is a bare flag"),
        (
            "| with(arrow=\"-{Stealth[round=false]}\")",
            "is a bare flag",
        ),
        ("| with(arrow=\"-{Stealth[color]}\")", "requires a color"),
    ] {
        let d = diags(&format!("draw line([0, 0],[100, 0], stroke='text') {src};"));
        assert_eq!(d.len(), 1, "{src} → {d:?}");
        assert!(
            d[0].msg.contains(want),
            "{src} → want {want:?}, got {}",
            d[0].msg
        );
    }
}

#[test]
fn the_arrow_pen_can_be_fixed_or_follow_its_length() {
    let fixed = style("| with(arrow=\"-{Stealth[line width=2]}\")")
        .heads
        .end[0];
    assert_eq!(fixed.line, 2.0);

    let following = style("| with(arrow=\"-{Stealth[line width'=0 0.1]}\")")
        .heads
        .end[0];
    assert!((following.line - following.length * 0.1).abs() < 1e-4);

    let later_fixed =
        style("| with(arrow=\"-{Stealth[line width'=0 0.1, line width=2]}\")")
            .heads
            .end[0];
    assert_eq!(later_fixed.line, 2.0);

    let later_following =
        style("| with(arrow=\"-{Stealth[line width=2, line width'=0 0.1]}\")")
            .heads
            .end[0];
    assert!((later_following.line - later_following.length * 0.1).abs() < 1e-4);

    let unscaled = style("| with(arrow=\"-{Stealth[line width'=0 0.1]}\")")
        .heads
        .end[0];
    let scaled = style("| with(arrow=\"-{Stealth[line width'=0 0.1, scale=2]}\")")
        .heads
        .end[0];
    assert!((scaled.length - unscaled.length * 2.0).abs() < 1e-4);
    assert_eq!(
        scaled.line, unscaled.line,
        "`scale=` leaves the arrow pen alone"
    );
}

#[test]
fn curved_modes_mix_within_one_end_but_stay_separate_between_ends() {
    let side = style("| with(arrow=\"-{Stealth[quick] Latex[flex=0.5]}\")")
        .heads
        .end;
    assert_eq!(side[0].mode, TipMode::Flex(0.5));
    assert!(matches!(side[1].mode, TipMode::Flex(value) if value == 1.0));

    let ends = style("| with(arrow=\"{Stealth[quick]}-{Latex[bend]}\")").heads;
    assert_eq!(ends.start[0].mode, TipMode::Quick);
    assert_eq!(ends.end[0].mode, TipMode::Bend);
}

#[test]
fn line_cap_and_join_options_take_their_documented_choices() {
    let round = style("| with(arrow=\"-{Stealth[line cap=round, line join=round]}\")")
        .heads
        .end[0];
    assert!(round.cap_round && round.join_round);

    let square = style("| with(arrow=\"-{Stealth[line cap=butt, line join=miter]}\")")
        .heads
        .end[0];
    assert!(!square.cap_round && !square.join_round);
}

#[test]
fn a_bare_fill_uses_the_tip_ink() {
    let tip = style("| with(arrow=\"-{Stealth[open, fill]}\")").heads.end[0];
    assert_eq!(tip.fill, TipFill::Ink);

    let tip = style("| with(arrow=\"-{Stealth[fill=none]}\")").heads.end[0];
    assert_eq!(tip.fill, TipFill::Open);
}

#[test]
fn reversed_turns_the_shape_round_but_leaves_it_at_the_same_end() {
    let s = style("| with(arrow=\"-{Stealth[reversed]}\")");
    assert!(s.heads.end[0].reversed);
    let svg = svg_of("| with(arrow=\"-{Stealth[reversed]}\")");
    let head = &heads(&svg)[0];
    // A reversed Stealth points back along the line: its tip is the *leftmost*
    // point of the shape, not the rightmost one.
    assert!(head.contains("M 100 "), "{head}");

    // Twice is no reversal at all.
    let s = style("| with(arrow=\"-{Stealth[reversed, reversed]}\")");
    assert!(!s.heads.end[0].reversed);
}

#[test]
fn harpoon_keeps_half_and_swap_changes_which_half() {
    let full = svg_of("| with(arrow=\"-Stealth\")");
    let left = svg_of("| with(arrow=\"-{Stealth[left]}\")");
    let right = svg_of("| with(arrow=\"-{Stealth[right]}\")");
    let count = |svg: &str| heads(svg)[0].matches('L').count();
    assert_eq!(count(&full), 3, "the full outline is four points");
    assert_eq!(count(&left), 2, "a harpoon is a sliver: half a head");
    assert_ne!(heads(&left)[0], heads(&right)[0], "swap mirrors it");
    // A filled shape closes along the axis. `Triangle` has no midpoint on its
    // back in the full form, so a half of it has to add one: closing back to
    // the apex would leave two points and no area at all.
    let tri = svg_of("| with(arrow=\"-{Triangle[harpoon]}\")");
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
    let s = style_at(10.0, "| with(arrow=\"-Butt Cap\")");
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
    let s = style_at(10.0, "| with(arrow=\"-Fast Round\")");
    let tip = s.heads.end[0];
    assert!((tip.length - 10.0).abs() < 1e-4, "{}", tip.length);
    assert!((tip.inset - 5.0).abs() < 1e-4, "{}", tip.inset);

    // The tail a plain cap wears is not part of its length, so a later
    // `length=` still means the body (TikZ's `length=.5ex` in the manual's
    // samples leaves the tail where it was).
    let s = style_at(10.0, "| with(arrow=\"-{Round Cap[length=20]}\")");
    assert!((s.heads.end[0].length - 20.0).abs() < 1e-4);
    let svg = svg_at(10.0, "| with(arrow=\"-{Round Cap[length=20]}\")");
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
    let svg = svg_at(10.0, "| with(cap='round', arrow=\"-Butt Cap\")");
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
    let round = svg_at(10.0, "| with(arrow=\"-Round Cap\")");
    let head = &heads(&round)[0];
    assert_eq!(head.matches('C').count(), 2, "two quarter curves: {head}");
    assert_eq!(
        head.matches('L').count(),
        2,
        "along the top, then back along the tail"
    );

    let wedge = svg_at(10.0, "| with(arrow=\"-Triangle Cap\")");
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
    let svg = svg_at(
        10.0,
        "| with(arrow=\"-{Round Cap[] . Fast Round[] Fast Round[]}\")",
    );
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
    let fast = svg_at(10.0, "| with(arrow=\"-Fast Triangle\")");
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

/// What follows `#` is a colour name the author typed; six bytes of Chinese is
/// not six hex digits, and used to be sliced into three pairs of bytes.
#[test]
fn a_hex_colour_that_is_not_hex_is_reported() {
    let found = diags("draw line([0, 0],[1, 1], arrow=\"-{Stealth[#中文]}\");");
    let text = found
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("Unknown"), "{text}");
}

/// The cut a path gives up to its tips is part of the crate's surface. A
/// renderer that draws the IR itself puts each tip back where the path *used
/// to* end, and the sum it needs is this one — a copy of it in another crate
/// drifts the day the parts are added differently.
#[test]
fn the_cut_a_path_owes_its_tips_reads_from_outside() {
    for body in [
        // The same tip on both ends.
        "| with(arrow=\"<->\")",
        // A dot on the start side, so the two ends give up different amounts.
        "| with(arrow=\"<.<<-Stealth[]\")",
    ] {
        let s = style(body);
        let (start, end) = helixlang::tips::shortening(&s.heads, s.arrow, s.width);
        let svg = svg_of(body);
        assert!(
            (stroke_start(&svg) - start).abs() < 1e-2
                && (100.0 - stroke_end(&svg) - end).abs() < 1e-2,
            "{body}: the sum says {start} in and {end} back, the writer stops at {} \
             and {}",
            stroke_start(&svg),
            stroke_end(&svg)
        );
    }
}
