//! `wave` turns a straight segment into a sinusoid, like PGF's `snake` decoration.
//!
//! The Petri net in tutorial 02 uses TikZ's `decoration=snake` for its replacement
//! arrow. Pass the amplitude and wavelength together in `wave=[4,20]`.
//!
//! Only a single open chord can carry a wave. Whole periods are eased at
//! both ends and the remainder stays straight. Heads point out of the chord.

use helixlang::{Arrow, Item, P, compile, geom, tips};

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

fn pts(fig: &helixlang::Figure) -> &[P] {
    let Some(Item::Line { pts, .. }) =
        fig.items.iter().find(|i| matches!(i, Item::Line { .. }))
    else {
        panic!("图里应该有一条 Item::Line");
    };
    pts
}

#[test]
fn a_wave_is_many_points_between_its_two_ends() {
    let fig = ok("draw line([0, 0],[140, 0], wave=[4,14]);\n");
    let pts = pts(&fig);
    assert!(pts.len() > 10 * 32, "十个波长，每个至少三十二个采样");
    assert_eq!(pts[0], P::new(0.0, 0.0), "起点就是写的那个点");
    assert_eq!(*pts.last().unwrap(), P::new(140.0, 0.0), "终点也是");
}

#[test]
fn the_crest_stays_inside_the_amplitude() {
    let fig = ok("draw line([0, 0],[100, 0], wave=[6,10]);\n");
    for p in pts(&fig) {
        assert!(p.y.abs() <= 6.0 + 1e-3, "起伏不超过振幅：{p:?}");
    }
    // At least one crest must reach close to the requested amplitude.
    let top = pts(&fig).iter().fold(0.0f32, |m, p| m.max(p.y.abs()));
    assert!(top > 5.0, "真的上下摆了：最高 {top}");
}

#[test]
fn a_slanted_chord_keeps_its_direction() {
    let fig = ok("draw line([0, 0],[100, 100], wave=[5,20]);\n");
    let pts = pts(&fig);
    assert_eq!(pts[0], P::new(0.0, 0.0));
    assert_eq!(*pts.last().unwrap(), P::new(100.0, 100.0));
    // Measure the normal distance from y = x.
    for p in pts {
        let off = (p.x - p.y).abs() / 2f32.sqrt();
        assert!(off <= 5.0 + 1e-2, "离弦 {off}，不该超过 5：{p:?}");
    }
}

#[test]
fn heads_point_outward_and_reach_the_ends_of_the_chord() {
    // Exact periods, a tail shorter or longer than the cut, and a slanted chord.
    for (x, y, arrow) in [
        (120.0_f32, 0.0, "end"),
        (168.0, 0.0, "start"),
        (169.0, 0.0, "both"),
        (170.0, 0.0, "both"),
        (-72.0, 96.0, "both"),
    ] {
        let src = format!(
            "draw line([0,0],[{x},{y}], wave=[4,12], width=1.4, arrow='{arrow}');"
        );
        let fig = ok(&src);
        let item = &fig.items[0];
        let style = item.style().unwrap();
        let path = geom::resolve(item).unwrap();
        let ends = geom::arrow_ends(&path).unwrap();
        let (start, end) = tips::shortening(&style.heads, style.arrow, style.width);
        let len = x.hypot(y);
        for (which, endpoint, cut, target, sign) in [
            (Arrow::Start, ends.start, start, P::new(0.0, 0.0), -1.0),
            (Arrow::End, ends.end, end, P::new(x, y), 1.0),
        ] {
            if style.arrow != Arrow::Both && style.arrow != which {
                continue;
            }
            let seat = tips::seats(&path, endpoint, which, cut, style)[0].1;
            let along = sign * (seat.dir.0 * x + seat.dir.1 * y) / len;
            assert!(along > 0.999, "{src} {which:?} points along {:?}", seat.dir);
            assert!(
                (seat.at.x - target.x).hypot(seat.at.y - target.y) < 1e-3,
                "{src} {which:?} tip at {:?}, expected {target:?}",
                seat.at
            );
        }
        for pair in pts(&fig).windows(2) {
            let advance = (pair[1].x - pair[0].x) * x + (pair[1].y - pair[0].y) * y;
            assert!(advance >= 0.0, "{src} folds back at {pair:?}");
        }
    }
}

#[test]
fn the_replacement_arrow_meets_the_shaft_at_the_middle_of_its_base() {
    let width = 1.4;
    let tip = helixlang::Tip::head(width);
    for (x, amp, period) in [(168.0, 2.4, 12), (170.0, 2.4, 12), (168.0, 6.0, 24)] {
        let fig = ok(&format!(
            "draw line([0,0],[{x},0], wave=[{amp},{period}], width={width}, arrow='end');"
        ));
        let base = x - tip.length;
        let pair = pts(&fig)
            .windows(2)
            .find(|p| p[0].x <= base && base <= p[1].x)
            .unwrap();
        let t = (base - pair[0].x) / (pair[1].x - pair[0].x);
        let y = pair[0].y + t * (pair[1].y - pair[0].y);
        assert!(y.abs() < 1e-4, "shaft crosses the base at y={y}");
        for p in pts(&fig).iter().rev().take_while(|p| x - p.x < tip.length) {
            let half_width = (x - p.x) * tip.width / (2.0 * tip.length);
            assert!(p.y.abs() + width / 2.0 <= half_width + 1e-4, "{p:?}");
        }
    }
}

#[test]
fn wave_heads_leave_a_forward_stroke_even_when_little_of_the_chord_remains() {
    let fig = ok("draw line([0,0],[12,0], wave=[2,10], width=5, arrow='both');");
    let pts = pts(&fig);
    assert!(pts.windows(2).all(|w| w[1].x >= w[0].x), "{pts:?}");
    assert!(pts.iter().all(|p| p.y.abs() < 1e-4), "{pts:?}");

    let fig =
        ok("draw line([90,120],[75.6,139.2], wave=[4,20], width=10, arrow='both');");
    let path = geom::resolve(&fig.items[0]).unwrap();
    let end = geom::arrow_ends(&path).unwrap().end;
    let cut = helixlang::Tip::head(10.).shorten(10.);
    let tip = end.tip.shifted(end.dir.0 * cut, end.dir.1 * cut);
    assert!((tip.x - 75.6).hypot(tip.y - 139.2) < 1e-3, "{tip:?}");

    // With both heads covering the entire wave, the shaft is a single line.
    let plain = ok("draw line([90,120],[75.6,139.2], width=10, arrow='both');");
    assert_eq!(helixlang::svg::to_svg(&fig), helixlang::svg::to_svg(&plain));
}

#[test]
fn wave_heads_cannot_spend_the_extra_arc_length_on_a_tangent_cut() {
    // The drawn wave is long enough for both cuts, but the chord is not.
    let message = err("draw line([0,0],[12,0], wave=[4,12], width=6, arrow='both');");
    assert!(message.contains("chord"), "{message}");
    ok("draw line([0,0],[12,0], wave=[4,12], width=6, arrow='both', tips=false);");
}

#[test]
fn wave_heads_need_a_direction_even_below_one_period() {
    // The two cuts leave less than a microunit after rounding to f32.
    let message = err("draw line([0,0],[5,0], wave=[1,10], width=2.1, arrow='both');");
    assert!(message.contains("chord"), "{message}");
    ok("draw line([0,0],[5,0], wave=[1,10], width=2, arrow='both');");
}

#[test]
fn a_short_line_has_no_whole_wave_to_draw() {
    let fig = ok("draw line([0, 0],[6, 0], wave=[2,10]);\n");
    let pts = pts(&fig);
    assert_eq!(pts.len(), 2, "短于一个波长只有弦的两个端点");
    assert_eq!(pts[0], P::new(0.0, 0.0));
    assert_eq!(pts[1], P::new(6.0, 0.0));
}

#[test]
fn a_wave_with_no_height_is_refused() {
    let message = err("draw line([0, 0],[100, 0], wave=[0,10]);\n");
    assert!(
        message.contains("requires two positive numbers"),
        "{message}"
    );
}

#[test]
fn a_wave_with_no_wavelength_is_refused() {
    let message = err("draw line([0, 0],[100, 0], wave=[3,0]);\n");
    assert!(
        message.contains("requires two positive numbers"),
        "{message}"
    );
}

#[test]
fn a_polyline_is_refused_instead_of_approximated() {
    let message = err("draw line([0, 0],[50, 0],[100, 0], wave=[3,10]);\n");
    assert!(
        message.contains("decorates a single straight segment"),
        "{message}"
    );
}

#[test]
fn a_closed_line_has_no_ends_to_wave_between() {
    let message =
        err("draw line([0, 0],[100, 0],[100, 100], close=true, wave=[3,10]);\n");
    assert!(message.contains("has no ends for `wave`"), "{message}");
}

#[test]
fn a_corner_and_a_wave_are_two_answers_to_one_question() {
    let message = err("draw line([0, 0],[100, 0], wave=[3,10], corner=6);\n");
    assert!(
        message.contains("a wavy line bends everywhere"),
        "{message}"
    );
}

#[test]
fn a_bend_cannot_take_one_yet() {
    let message = err("draw bend([0, 0],[100, 0], angle=45, wave=[3,10]);\n");
    assert!(
        message.contains("Key `wave` cannot be used on this statement"),
        "曲线上的蛇形还没做，键要说出来：{message}"
    );
}

#[test]
fn a_wavelength_much_shorter_than_the_chord_is_refused() {
    let message = err("draw line([0, 0],[100, 0], wave=[3,0.000001]);\n");
    assert!(message.contains("wavelength is too fine"), "{message}");
}

#[test]
fn easing_samples_count_toward_the_hard_point_limit() {
    assert!(matches!(
        geom::wave(P::new(0.0, 0.0), P::new(3_124.0, 0.0), 1.0, 1.0),
        Err(geom::NoWave::TooFine)
    ));
}

#[test]
fn the_geometry_api_rejects_non_finite_wave_inputs_and_results() {
    for (a, b, amplitude, wavelength) in [
        (P::new(0.0, 0.0), P::new(10.0, 0.0), f32::NAN, 2.0),
        (P::new(0.0, 0.0), P::new(10.0, 0.0), 2.0, f32::INFINITY),
        (P::new(f32::INFINITY, 0.0), P::new(10.0, 0.0), 2.0, 2.0),
        (P::new(-f32::MAX, 0.0), P::new(f32::MAX, 0.0), 2.0, 2.0),
        (P::new(0.0, f32::MAX), P::new(10.0, f32::MAX), f32::MAX, 2.0),
    ] {
        assert!(matches!(
            geom::wave(a, b, amplitude, wavelength),
            Err(geom::NoWave::NonFinite)
        ));
    }
}
