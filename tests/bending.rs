//! Tips on a curved end: `flex`, `flex_full` and `bend`.
//!
//! TikZ's three answers to "the line is not straight" (`docs/HELIXLANG.md`
//! §2.3「箭头样式」, `pgfmanual-en-tikz-arrows.tex:995-1312`). A `flex` tip is
//! still a rigid shape: it turns off the tangent until its own back sits on the
//! curve. A `bend` tip keeps its axis and the drawing itself is laid on the
//! curve. The numbers below come from a quarter arc, where the curve under the
//! tip is a circle and the answer can be written down.

use helixlang::{Item, TipMode, compile};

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

fn diags(src: &str) -> Vec<helixlang::Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d,
    }
}

fn mode(src: &str) -> TipMode {
    let figure = compile(src).unwrap_or_else(|d| {
        panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        )
    });
    match &figure.items[0] {
        Item::Line { style, .. } | Item::Arc { style, .. } => style.heads.end[0].mode,
        other => panic!("expected a path, got {other:?}"),
    }
}

/// The points of the last path in the document — a head is written after the
/// stroke it ends.
fn last_points(svg: &str) -> Vec<(f32, f32)> {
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
        .map(|s| {
            // The writer flips y; these are read back into the figure's frame.
            s.parse::<f32>().unwrap()
        })
        .collect();
    nums.chunks(2).map(|p| (p[0], -p[1])).collect()
}

/// A quarter arc from below to the east point, so the end tangent is straight
/// up: radius `r`, centre at the origin, tip end at `(r, 0)`.
fn quarter(r: f32, tip: &str) -> String {
    format!(
        "draw arc([0, 0], r={r}, angle=[-90,0], stroke='text', width=2, arrow=tip('Stealth', scale=3{tip}));"
    )
}

/// The angle of a head's own axis, measured from straight up, in degrees. A
/// `Stealth` is written tip first and its back notch third.
fn axis(points: &[(f32, f32)]) -> f32 {
    let (tip, notch) = (points[0], points[2]);
    let (dx, dy) = (tip.0 - notch.0, tip.1 - notch.1);
    // Straight up is zero, and the figure's own sense is counter-clockwise, so
    // a head leaning east reads as a negative angle.
    (-dx).atan2(dy).to_degrees()
}

/// The head the quarter arc ends with, sized by the compiler. The tests below
/// ask what a tip of whatever size the table gives would lean and how far its
/// corners reach, so they read the size rather than write it down.
fn head(r: f32, tip: &str) -> helixlang::Tip {
    let figure = compile(&quarter(r, tip)).unwrap();
    match &figure.items[0] {
        Item::Arc { style, .. } => style.heads.end[0],
        other => panic!("expected an arc, got {other:?}"),
    }
}

#[test]
fn flex_turns_the_head_by_half_the_turn_under_it() {
    // The path turns 1/120 of a radian per unit of arc; the `tip("Stealth", scale=3)`
    // is a table-sized head, and its visual end is `length − inset` back. The
    // chord from there to the tip is half that turn off the tangent.
    let r = 120.0;
    let t = head(r, "");
    let want = -((t.length - t.inset) / (2.0 * r)).to_degrees();
    let plain = axis(&last_points(&svg_of(&quarter(r, ""))));
    let flexed = axis(&last_points(&svg_of(&quarter(r, ", mode='flex'"))));
    assert!(
        (flexed - want).abs() < 0.1,
        "the head should lean {want}°, it leans {flexed}°"
    );
    assert!(
        plain.abs() < 0.05,
        "without a mode it stands on the tangent"
    );
}

#[test]
fn flex_zero_is_the_tangent_again() {
    let plain = svg_of(&quarter(120.0, ""));
    let zero = svg_of(&quarter(120.0, ", mode='flex', factor=0"));
    assert_eq!(
        plain, zero,
        "flex=0 points along the tangent, like no mode at all"
    );
}

#[test]
fn a_factor_turns_the_head_part_of_the_way() {
    let half = axis(&last_points(&svg_of(&quarter(
        120.0,
        ", mode='flex', factor=0.5",
    ))));
    let full = axis(&last_points(&svg_of(&quarter(120.0, ", mode='flex'"))));
    assert!(
        (half - full * 0.5).abs() < 0.05,
        "flex=.5 should be half of {full}°, it is {half}°"
    );
}

#[test]
fn a_factor_outside_zero_to_one_extrapolates() {
    let beyond = axis(&last_points(&svg_of(&quarter(
        120.0,
        ", mode='flex', factor=1.5",
    ))));
    let full = axis(&last_points(&svg_of(&quarter(120.0, ", mode='flex'"))));
    assert!(
        (beyond - full * 1.5).abs() < 0.1,
        "flex=1.5 should extrapolate to {expected}°, it leans {beyond}°",
        expected = full * 1.5
    );
}

#[test]
fn flex_prime_measures_to_the_back_of_the_tip() {
    // `flex'` puts the tip's backmost point on the curve instead of the visual
    // end, so it turns further: the whole `length` rather than `length − inset`.
    let r = 120.0;
    let t = head(r, "");
    let want = -(t.length / (2.0 * r)).to_degrees();
    let leaned = axis(&last_points(&svg_of(&quarter(r, ", mode='flex_full'"))));
    assert!(
        (leaned - want).abs() < 0.1,
        "flex' should lean {want}°, it leans {leaned}°"
    );
}

#[test]
fn bend_lays_the_whole_head_on_the_curve() {
    // Bent along the circle, both back corners sit on circles of their own:
    // `r - h` for the one at `+y`, `r + h` for the one at `-y`, where `h` is
    // half the tip's width.
    let r = 120.0;
    let h = head(r, ", mode='bend'").width / 2.0;
    let points = last_points(&svg_of(&quarter(r, ", mode='bend'")));
    let back: Vec<(f32, f32)> = points[1..points.len() - 1].to_vec();
    let far = back.iter().map(|p| p.0.hypot(p.1)).fold(0.0f32, f32::max);
    let near = back.iter().map(|p| p.0.hypot(p.1)).fold(f32::MAX, f32::min);
    assert!(
        (far - (r + h)).abs() < 0.2 && (near - (r - h)).abs() < 0.2,
        "corners should sit between {} and {}, they are {near} and {far}",
        r - h,
        r + h
    );
    // And the tip itself stays where the path ended.
    assert!(
        (points[0].0 - r).abs() < 0.05 && points[0].1.abs() < 0.05,
        "the tip is at the end of the path: {:?}",
        points[0]
    );
}

#[test]
fn one_tip_asking_for_the_curve_brings_the_others_along() {
    // TikZ reads a `quick` beside a `flex` as `flex` too: the two ways of
    // shortening a curve cannot be mixed on one end
    // (`pgfmanual-en-tikz-arrows.tex:1453-1460`).
    // The outermost tip comes first at either end.
    let s = mode(
        "draw line([0, 0],[100, 0], stroke='text', arrow=[tip('Stealth', mode='flex'), tip('Stealth')]);",
    );
    assert_eq!(
        s,
        TipMode::Flex(1.0),
        "the tip written first is the outer one"
    );
    let d = "draw line([0, 0],[100, 0], stroke='text', arrow=[tip('Stealth', mode='flex'), tip('Stealth', mode='quick')]);";
    let figure = compile(d).expect("读得进来");
    let Item::Line { style, .. } = &figure.items[0] else {
        panic!("expected a line");
    };
    assert_eq!(
        style.heads.end[1].mode,
        TipMode::Flex(1.0),
        "the quick one follows the flex"
    );

    // The other end is a side of its own.
    let both = "draw line([0, 0],[100, 0], stroke='text', arrow=[tip('Stealth', at='start'), tip('Stealth', mode='flex')]);";
    let figure = compile(both).expect("读得进来");
    let Item::Line { style, .. } = &figure.items[0] else {
        panic!("expected a line");
    };
    assert_eq!(style.heads.start[0].mode, TipMode::Quick);
}

#[test]
fn a_straight_line_is_the_same_picture_in_every_mode() {
    let same = svg_of(
        "draw line([0, 0],[100, 0], stroke='text', width=2, arrow=tip('Stealth', scale=3));",
    );
    for want in [
        ", mode='flex'",
        ", mode='flex', factor=0",
        ", mode='flex_full'",
        ", mode='bend'",
    ] {
        let src = format!(
            "draw line([0, 0],[100, 0], stroke='text', width=2, arrow=tip('Stealth', scale=3{want}));"
        );
        assert_eq!(
            svg_of(&src),
            same,
            "{want} on a straight line changes nothing"
        );
    }
}

#[test]
fn a_factor_that_is_not_a_number_says_so() {
    for src in ["flex", "flex_full"] {
        let doc = format!(
            "draw arc([0, 0], r=80, angle=[-90,0], stroke='text', arrow=tip('Stealth', mode='{src}', factor='x'));"
        );
        let d = diags(&doc);
        assert_eq!(d.len(), 1, "{src} → {d:?}");
        assert!(
            d[0].msg.contains("Expected a number"),
            "{src} → {}",
            d[0].msg
        );
    }
}

#[test]
fn the_manual_picture_of_a_flexed_open_head() {
    // `pgfmanual-en-tikz-arrows.tex:1163-1170`: a red line ending in a blue open
    // `Stealth[length=1cm]`. In pixels: 30 back, 8 across, 3/4 across the wall.
    let doc = "draw curve([-60, -30],[0, -30],[0, 0],[60, 0], stroke='text', width=2, arrow=tip('Stealth', length=30, width=12, fill='none', mode='flex'));";
    let svg = svg_of(doc);
    let points = last_points(&svg);
    // The tip still touches the end of the path; the stroke stops under the
    // head, at the visual end. The end is put back on the curve from the point
    // the stroke stopped at, through the circle that fits there, so a strongly
    // turning end lands a fraction of a pixel off — TikZ calls its own answer
    // "only something reasonably close" for the same reason.
    assert!(
        (points[0].0 - 60.0).abs() < 0.3 && points[0].1.abs() < 0.3,
        "the tip should touch the end of the path, it is at {:?}",
        points[0]
    );
    assert!(svg.contains("fill=\"none\""), "an open head is not filled");
}
