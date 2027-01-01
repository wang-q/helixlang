//! Arrow tips: which shape, which size, and where the line stops.
//!
//! Most tests inspect resolved dimensions in the IR. The SVG also shows
//! where the stroke ends after a cut and where each outline is placed.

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
        helixlang::Item::Line { style, .. } => style.clone(),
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
fn arrow_end_keeps_the_implicit_head_distinct_from_a_named_triangle() {
    let simple = style("| with(arrow='end')");
    assert_eq!(simple.arrow, Arrow::End);
    assert_eq!(simple.heads.nend, 0);
    let explicit = style("| with(arrow=tip('Triangle'))");
    assert_eq!(explicit.arrow, Arrow::End);
    assert_eq!(explicit.heads.nend, 1);
    let named = explicit.heads.end[0];
    assert_eq!(named.kind, TipKind::Triangle);
    let apex = 2.0 * (0.5 * named.width / named.length).atan().to_degrees();
    assert!((apex - 60.).abs() < 0.05);
}

#[test]
fn tip_at_selects_the_ends_for_a_shape() {
    let s = style("| with(arrow=tip('Stealth'))");
    assert_eq!(s.arrow, Arrow::End);
    assert_eq!(s.heads.nend, 1);
    assert_eq!(s.heads.end[0].kind, TipKind::Stealth);

    let s = style("| with(arrow=tip('Stealth', at='start'))");
    assert_eq!(s.arrow, Arrow::Start);
    assert_eq!(s.heads.nstart, 1);

    let s = style("| with(arrow=tip('Stealth', at='both'))");
    assert_eq!(s.arrow, Arrow::Both);
    assert_eq!(s.heads.nstart, 1);
    assert_eq!(s.heads.nend, 1);
}

#[test]
fn the_four_default_arrow_placements() {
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
    let s = style("| with(arrow=tip('to'))");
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

    let svg = svg_of("| with(arrow=tip('to'))");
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
    let s = style("| with(arrow=tip('Stealth', length=20))");
    assert!((s.heads.end[0].length - 20.0).abs() < 1e-4);
    assert!((s.heads.end[0].width - 15.0).abs() < 1e-4);

    // A written `width=` in the same list is the one that stays.
    let s = style("| with(arrow=tip('Stealth', length=20, width=5))");
    assert!((s.heads.end[0].width - 5.0).abs() < 1e-4);

    // `width'` is a multiple of the length, so it moves with it.
    let s = style("| with(arrow=tip('Stealth', width_ratio=0.5, length=10))");
    assert!((s.heads.end[0].width - 5.0).abs() < 1e-4);

    // A barb's width is a dimension plus line widths, and takes no part in it.
    let s = style("| with(arrow=tip('to', length=20))");
    assert!((s.heads.end[0].length - 20.0).abs() < 1e-4);
    assert!(
        (s.heads.end[0].width - 7.1237).abs() < 1e-3,
        "{}",
        s.heads.end[0].width
    );

    // `angle` sets both, from one dimension: the walk goes half the angle off
    // the axis, so the length is that cosine and the width twice that sine.
    let s = style("| with(arrow=tip('Stealth', angle=60, side=10))");
    assert!((s.heads.end[0].length - 8.660_254).abs() < 1e-3);
    assert!((s.heads.end[0].width - 10.0).abs() < 1e-3);
    // `angle'` keeps the length and turns the width.
    let s = style("| with(arrow=tip('Stealth', length=10, angle=90))");
    assert!((s.heads.end[0].width - 20.0).abs() < 1e-3);
}

#[test]
fn named_tips_keep_their_kind_when_the_length_changes() {
    for (name, kind) in [
        ("Latex", TipKind::Latex),
        ("Triangle", TipKind::Triangle),
        ("Bar", TipKind::Bar),
        ("Bracket", TipKind::Bracket),
        ("Hooks", TipKind::Hook),
    ] {
        let plain = style(&format!("| with(arrow=tip('{name}'))"));
        let long = style(&format!("| with(arrow=tip('{name}', length=20))"));
        assert_eq!(plain.heads.end[0].kind, kind);
        assert_eq!(long.heads.end[0].kind, kind);
    }
}

#[test]
fn scale_multiplies_the_sizes_and_not_the_pen() {
    let s = style("| with(arrow=tip('Stealth', scale=2))");
    let big = s.heads.end[0];
    let s = style("| with(arrow=tip('Stealth'))");
    let small = s.heads.end[0];
    assert!((big.length - 2.0 * small.length).abs() < 1e-4);
    assert!((big.width - 2.0 * small.width).abs() < 1e-4);
    assert!((big.inset - 2.0 * small.inset).abs() < 1e-4);

    let s = style("| with(arrow=tip('Stealth', scale=[2,1]))");
    let long = s.heads.end[0];
    assert!((long.length - 2.0 * small.length).abs() < 1e-4);
    assert!((long.width - small.width).abs() < 1e-4);
}

/// A doubled line has three widths; the outer factor decides which one the tip
/// is measured in (`pgfmanual-en-tikz-arrows.tex:336-356`).
#[test]
fn the_outer_factor_picks_which_of_a_doubled_lines_widths_counts() {
    // width 1, core 3: the stroke covers 5 across, and the pen is 1.
    let total = style("| with(double=['bg',3], arrow=tip('Latex', length=[0,3,0]))");
    assert!((total.heads.end[0].length - 15.0).abs() < 1e-3);
    let outer = style("| with(double=['bg',3], arrow=tip('Latex', length=[0,3,1]))");
    assert!((outer.heads.end[0].length - 3.0).abs() < 1e-3);
}

#[test]
fn an_open_tip_stops_the_line_inside_its_own_ink() {
    let s = style("| with(arrow=tip('Stealth', fill='none', length=20))");
    let tip = s.heads.end[0];
    assert_eq!(tip.fill, TipFill::Open);
    // `length=20` moves the width too: a `Stealth`'s `width'` is three quarters
    // of its length, so the notch is at .325 and the span 15.
    assert!((tip.width - 15.0).abs() < 1e-3, "{}", tip.width);
    assert!((tip.inset - 6.5).abs() < 1e-3, "{}", tip.inset);
    // Behind the notch by the miter its reentrant corner leaves there, less a
    // quarter of the pen's width (`pgflibraryarrows.meta.code.tex:975`).
    let svg = svg_of("| with(arrow=tip('Stealth', fill='none', length=20))");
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

#[test]
fn an_open_triangle_can_override_the_default_width_with_a_ratio() {
    let s =
        style("| with(arrow=tip('Triangle', fill='none', length=20, width_ratio=1))");
    let tip = s.heads.end[0];
    assert_eq!(tip.fill, TipFill::Open);
    assert_eq!((tip.length, tip.width, tip.inset), (20., 20., 0.));
}

/// A circle is a disc a length across, and the length grows by a whole
/// diameter per line width: `length = +2.39365pt +3.191538`, `width' = +0pt 1`
/// (`libraries/pgflibraryarrows.meta.code.tex:1219-1220`). What is drawn here is
/// the ink's own rim — TikZ's ellipse is half a pen inside it, stroked back out
/// (`:1267-1269`) — so `length` is the diameter the eye sees.
#[test]
fn a_circle_is_a_disc_a_length_across() {
    let s = style("| with(arrow=tip('Circle'))");
    let tip = s.heads.end[0];
    assert!((tip.length - 8.2391).abs() < 1e-2, "{}", tip.length);
    assert!((tip.width - tip.length).abs() < 1e-3, "width' is one");
    // A written length carries the width with it, as a `Stealth`'s does.
    let long = style("| with(arrow=tip('Circle', length=20))");
    assert!((long.heads.end[0].width - 20.0).abs() < 1e-3);

    let svg = svg_of("| with(arrow=tip('Circle'))");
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
    let s = style("| with(arrow=tip('Hooks'))");
    let (length, width) = (s.heads.end[0].length, s.heads.end[0].width);
    let svg = svg_of("| with(arrow=tip('Hooks'))");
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
    let shallow = svg_of("| with(arrow=tip('Hooks', arc=60))");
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
fn a_tip_stroke_paints_the_head_and_nothing_else() {
    let s = style("| with(arrow=tip('Stealth', stroke='#ff0000'))");
    let tip = s.heads.end[0];
    assert_eq!(tip.ink, Some(helixlang::Rgba::rgb(1.0, 0.0, 0.0)));
    let svg = svg_of("| with(arrow=tip('Stealth', stroke='#ff0000'))");
    assert!(svg.contains("fill=\"#ff0000\""), "{svg}");
    assert_eq!(heads(&svg).len(), 1, "one stroke and one head:\n{svg}");
}
/// `fill="path"` is the one colour that is not in the palette: it asks the
/// path what its own fill is (`pgmanual-en-tikz-arrows.tex:846-855`).
#[test]
fn a_tip_can_borrow_the_path_fill() {
    let s = style("| with(arrow=tip('Stealth', fill='path'))");
    assert_eq!(s.heads.end[0].fill, TipFill::Path);

    let svg = svg_of("| with(fill='#ff8080', arrow=tip('Stealth', fill='path'))");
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
fn a_tip_follows_the_stroke_if_the_path_has_no_fill() {
    let svg = svg_of("| with(arrow=tip('Stealth', fill='path'))");
    let ink = helixlang::palette::text().hex();
    let head = &heads(&svg)[0];
    assert!(head.contains(&format!("fill=\"{ink}\"")), "{svg}");
}

/// One colour per tip is not something a gradient can answer, so the pair is
/// refused at compile time rather than resolved by a guess.
#[test]
fn a_gradient_has_no_single_colour_to_give_a_tip() {
    let d = diags(
        "draw line([0, 0],[100, 0], fill=['#ff0000','#0000ff'], arrow=tip('Stealth', fill='path'));",
    );
    let msg = d
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(msg.contains("requires a solid path `fill`"), "{msg}");
    assert!(msg.contains("requires a solid path `fill`"), "{msg}");
}

#[test]
fn a_spec_may_stack_tips_and_the_first_one_sits_at_the_end() {
    let s = style("| with(arrow=[tip('to'), tip('to')])");
    assert_eq!(s.heads.nend, 2);
    let (outer, inner) = (s.heads.end[0], s.heads.end[1]);
    let svg = svg_of("| with(arrow=[tip('to'), tip('to')])");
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

    // The first element is at the outermost position.
    let s = style("| with(arrow=[tip('Latex'), tip('Stealth')])");
    assert_eq!(s.heads.end[0].kind, TipKind::Latex);
    assert_eq!(s.heads.end[1].kind, TipKind::Stealth);
    let _ = inner;
}

/// The same barb points out of the path at either end
/// (pgfmanual-en-tikz-arrows.tex:103-109).
#[test]
fn a_barb_points_outward_at_either_end() {
    let left = svg_of("| with(arrow=tip('to', at='start'))");
    let right = svg_of("| with(arrow=tip('to'))");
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
    let s = style("| with(arrow=tip('to', at='start'))");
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

    // Reversing a barb changes its direction without changing its end.
    let s = style("| with(arrow=tip('to', reversed=true))");
    assert!(s.heads.end[0].reversed);
    let s = style("| with(arrow=tip('to', at='start'))");
    assert!(!s.heads.start[0].reversed);
    // Stacked, both sides read three barbs.
    let s = style(
        "| with(arrow=[tip('to', at='both'), tip('to', at='both'), tip('to', at='both')])",
    );
    assert_eq!((s.heads.nstart, s.heads.nend), (3, 3));
}

/// Case is part of a tip's name: `arrows.meta` gives `To` to the modern
/// `\rightarrow`, and the names it has but this language draws no shape for are
/// refused rather than answered with a neighbour
/// (`pgflibraryarrows.meta.code.tex:1589-1602`、`pgfmanual-en-tikz-arrows.tex:2065`).
#[test]
fn a_capital_letter_is_a_different_tip_and_a_missing_one_is_refused() {
    let s = style("| with(arrow=tip('To'))");
    assert_eq!(s.heads.end[0].kind, TipKind::CmRight);
    assert!(s.heads.end[0].line > 0.0, "it is drawn with a pen");

    // `Straight Barb` is the archetypal two-straight-line barb, which nothing
    // here draws; `to` is a barb of a different shape.
    let d = diags("draw line([0, 0],[100, 0], arrow=tip('Straight Barb'));");
    let msg = d
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(msg.contains("Straight Barb"), "{msg}");
}

/// `stop` names the tip the line stops at; the tips outside it are drawn but the
/// line no longer reaches them (`pgfmanual-en-tikz-arrows.tex:1395-1412`).
#[test]
fn a_stop_selects_the_named_tip() {
    // The default stroke reaches the outermost barb.
    let plain = svg_of(
        "| with(arrow=[tip('to', at='start'), tip('to', at='start'), tip('to', at='start')])",
    );
    let s = style(
        "| with(arrow=[tip('to', at='start'), tip('to', at='start'), tip('to', at='start')])",
    );
    assert_eq!(s.heads.nstart, 3);
    let outer = s.heads.start[0];
    let full = stroke_start(&plain);
    assert!(
        (full - outer.shorten(1.0)).abs() < 1e-2,
        "the line should start in the outer barb's own ink, at {}: {full}",
        outer.shorten(1.0)
    );

    // Stopping at the middle one leaves the outermost one beyond the stroke.
    let shortened = svg_of(
        "| with(arrow=[tip('to', at='start'), tip('to', at='start', stop='tip'), tip('to', at='start')])",
    );
    let s = style(
        "| with(arrow=[tip('to', at='start'), tip('to', at='start', stop='tip'), tip('to', at='start')])",
    );
    assert_eq!(
        s.heads.nstart, 3,
        "the tips outside the stop are still drawn"
    );
    let mid = s.heads.start[1];
    let stop = stroke_start(&shortened);
    let want = outer.lead(1.0) + outer.length + outer.sep + mid.shorten(1.0);
    assert!(
        (stop - want).abs() < 1e-2,
        "the line should start at {}, it starts at {stop}",
        want
    );
    assert!(
        stop > full + 1.0,
        "a stop shortens the line: {stop} vs {full}"
    );
}

/// Stopping at the base of the innermost head leaves the whole stack visible.
#[test]
fn a_base_stop_leaves_the_line_behind_all_tips() {
    let s = style("| with(arrow=[tip('to'), tip('to'), tip('to', stop='base')])");
    assert_eq!(s.heads.nend, 3);
    let svg = svg_of("| with(arrow=[tip('to'), tip('to'), tip('to', stop='base')])");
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
/// selected tip: the picture keeps its shape, the `d` string does not.
#[test]
fn a_stop_between_filled_tips_moves_the_line_inside_one_of_them() {
    let s = style(
        "| with(arrow=[tip('Stealth'), tip('Stealth'), tip('Stealth', stop='tip')])",
    );
    let plain = svg_of("| with(arrow=[tip('Stealth'), tip('Stealth'), tip('Stealth')])");
    let shortened = svg_of(
        "| with(arrow=[tip('Stealth'), tip('Stealth'), tip('Stealth', stop='tip')])",
    );
    assert_ne!(plain, shortened, "the stop moves the end of the line");
    // The two outer heads cost their full length before the stroke
    // stops inside the innermost tip.
    let threaded = |t: helixlang::Tip| t.length + t.lead(1.0) + t.sep;
    let (outer, middle, named) = (s.heads.end[0], s.heads.end[1], s.heads.end[2]);
    let want = 100.0 - (threaded(outer) + threaded(middle) + named.shorten(1.0));
    let stop = stroke_end(&shortened);
    assert!(
        (stop - want).abs() < 1e-2,
        "the line should stop at {want}, it stops at {stop}"
    );
}

#[test]
fn a_spec_that_cannot_be_drawn_says_so() {
    for (src, want) in [
        ("| with(arrow=tip('Stelth'))", "Unknown"),
        // A cap's name has a space in it; TikZ splits it the same way.
        ("| with(arrow=tip('ButtCap'))", "Unknown"),
        (
            "| with(arrow=[tip('Stealth'), tip('Stealth'), tip('Stealth'), tip('Stealth'), tip('Stealth')])",
            "at most",
        ),
        ("| with(arrow=tip('Stealth', length=[5]))", "array"),
        (
            "| with(arrow=[tip('to',stop='tip'),tip('to',stop='tip')])",
            "only one",
        ),
        ("| with(arrow=tip('Stealth',stop='outer'))", "stop"),
        ("| with(arrow=tip('Stealth', cap='flat'))", "cap"),
        ("| with(arrow=tip('Stealth', join='bevel'))", "join"),
        ("| with(arrow=tip('Stealth', cap=''))", "cap"),
        ("| with(arrow=tip('Stealth', open=true))", "Unknown"),
        ("| with(arrow=tip('Stealth', round=false))", "Unknown"),
        ("| with(arrow=tip('Stealth', stroke=true))", "color"),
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
    let fixed = style("| with(arrow=tip('Stealth', line_width=2))")
        .heads
        .end[0];
    assert_eq!(fixed.line, 2.0);

    let following = style("| with(arrow=tip('Stealth', line_ratio=0.1))")
        .heads
        .end[0];
    assert!((following.line - following.length * 0.1).abs() < 1e-4);

    for args in [
        "line_ratio=0.1, line_width=2",
        "line_width=2, line_ratio=0.1",
    ] {
        let src = format!("tip('Stealth', {args})");
        let d = diags(&src);
        assert!(d[0].msg.contains("line_width"), "{src}: {d:?}");
    }

    let unscaled = style("| with(arrow=tip('Stealth', line_ratio=0.1))")
        .heads
        .end[0];
    let scaled = style("| with(arrow=tip('Stealth', line_ratio=0.1, scale=2))")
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
    let side = style("| with(arrow=[tip('Latex', mode='flex', factor=0.5), tip('Stealth', mode='quick')])")
        .heads
        .end;
    assert_eq!(side[0].mode, TipMode::Flex(0.5));
    assert!(matches!(side[1].mode, TipMode::Flex(value) if value == 1.0));

    let ends = style("| with(arrow=[tip('Stealth', at='start', mode='quick'), tip('Latex', mode='bend')])").heads;
    assert_eq!(ends.start[0].mode, TipMode::Quick);
    assert_eq!(ends.end[0].mode, TipMode::Bend);
}

#[test]
fn line_cap_and_join_options_take_their_documented_choices() {
    let round = style("| with(arrow=tip('Stealth', cap='round', join='round'))")
        .heads
        .end[0];
    assert!(round.cap_round && round.join_round);

    let square = style("| with(arrow=tip('Stealth', cap='butt', join='miter'))")
        .heads
        .end[0];
    assert!(!square.cap_round && !square.join_round);
}

#[test]
fn fill_stroke_uses_the_tip_ink() {
    let tip = style("| with(arrow=tip('Stealth', fill='none') | with(fill='stroke'))")
        .heads
        .end[0];
    assert_eq!(tip.fill, TipFill::Ink);

    let tip = style("| with(arrow=tip('Stealth', fill='none'))").heads.end[0];
    assert_eq!(tip.fill, TipFill::Open);
}

#[test]
fn reversed_turns_the_shape_round_but_leaves_it_at_the_same_end() {
    let s = style("| with(arrow=tip('Stealth', reversed=true))");
    assert!(s.heads.end[0].reversed);
    let svg = svg_of("| with(arrow=tip('Stealth', reversed=true))");
    let head = &heads(&svg)[0];
    // A reversed Stealth points back along the line: its tip is the *leftmost*
    // point of the shape, not the rightmost one.
    assert!(head.contains("M 100 "), "{head}");

    // The copy has its own explicit direction.
    let s = style("| with(arrow=tip('Stealth', reversed=true) | with(reversed=false))");
    assert!(!s.heads.end[0].reversed);
}

#[test]
fn harpoon_keeps_half_and_swap_changes_which_half() {
    let full = svg_of("| with(arrow=tip('Stealth'))");
    let left = svg_of("| with(arrow=tip('Stealth', harpoon=true))");
    let right = svg_of("| with(arrow=tip('Stealth', harpoon=true, swap=true))");
    let count = |svg: &str| heads(svg)[0].matches('L').count();
    assert_eq!(count(&full), 3, "the full outline is four points");
    assert_eq!(count(&left), 2, "a harpoon is a sliver: half a head");
    assert_ne!(heads(&left)[0], heads(&right)[0], "swap mirrors it");
    // A filled shape closes along the axis. `Triangle` has no midpoint on its
    // back in the full form, so a half of it has to add one: closing back to
    // the apex would leave two points and no area at all.
    let tri = svg_of("| with(arrow=tip('Triangle', harpoon=true))");
    assert_eq!(
        points(&heads(&tri)[0]).len(),
        3,
        "half a triangle keeps the middle of its back edge"
    );
}

#[test]
fn a_circular_harpoon_draws_both_quadrants_before_closing() {
    let svg = svg_of("| with(arrow=tip('Circle', length=8, harpoon=true))");
    let outline = &heads(&svg)[0];
    assert_eq!(outline.matches('C').count(), 2, "{outline}");
    assert!(outline.contains(" Z\""), "{outline}");
    let points = points(outline);
    assert_eq!(points[3], (96., -4.));
    assert_eq!(points[6], (92., 0.));
}

/// A cap is a tip whose thickness is the line's own width, and whose body is
/// half of it. TikZ declares five of them in `pgflibraryarrows.meta.code.tex`
/// (`1286`、`1335`、`1377`、`1423`、`1453`), all off the same `length = +0pt .5`.
#[test]
fn a_cap_is_as_thick_as_the_line_it_ends() {
    let s = style_at(10.0, "| with(arrow=tip('Butt Cap'))");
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
    let s = style_at(10.0, "| with(arrow=tip('Fast Round'))");
    let tip = s.heads.end[0];
    assert!((tip.length - 10.0).abs() < 1e-4, "{}", tip.length);
    assert!((tip.inset - 5.0).abs() < 1e-4, "{}", tip.inset);

    // The tail a plain cap wears is not part of its length, so a later
    // `length=` still means the body (TikZ's `length=.5ex` in the manual's
    // samples leaves the tail where it was).
    let s = style_at(10.0, "| with(arrow=tip('Round Cap', length=20))");
    assert!((s.heads.end[0].length - 20.0).abs() < 1e-4);
    let svg = svg_at(10.0, "| with(arrow=tip('Round Cap', length=20))");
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
    let svg = svg_at(10.0, "| with(cap='round', arrow=tip('Butt Cap'))");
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
    let round = svg_at(10.0, "| with(arrow=tip('Round Cap'))");
    let head = &heads(&round)[0];
    assert_eq!(head.matches('C').count(), 2, "two quarter curves: {head}");
    assert_eq!(
        head.matches('L').count(),
        2,
        "along the top, then back along the tail"
    );

    let wedge = svg_at(10.0, "| with(arrow=tip('Triangle Cap'))");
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
        "| with(arrow=[tip('Fast Round'), tip('Fast Round'), tip('Round Cap', stop='tip')])",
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
    // The line stops at the cap with an explicit stop, the innermost one
    // here: three line widths back, inside its tail.
    let stop = stroke_end(&svg);
    assert!(
        (stop - 70.0).abs() < 1e-3,
        "the ink ends at {stop}, want 70"
    );

    // A fast cap alone leaves its scoop open at the back.
    let fast = svg_at(10.0, "| with(arrow=tip('Fast Triangle'))");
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
    let found = diags("draw line([0, 0],[1, 1], arrow=tip('Stealth', stroke='#中文'));");
    let text = found
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("Invalid color"), "{text}");
}

/// The cut a path gives up to its tips is part of the crate's surface. A
/// renderer that draws the IR itself puts each tip back where the path *used
/// to* end, and the sum it needs is this one — a copy of it in another crate
/// drifts the day the parts are added differently.
#[test]
fn the_cut_a_path_owes_its_tips_reads_from_outside() {
    for body in [
        // The same tip on both ends.
        "| with(arrow=tip('to', at='both'))",
        // A stop on the start side makes the two cuts unequal.
        "| with(arrow=[tip('to', at='start'), tip('to', at='start', stop='tip'), tip('to', at='start'), tip('Stealth')])",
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
