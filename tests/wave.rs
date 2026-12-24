//! `wave` turns a straight segment into a sinusoid, like PGF's `snake` decoration.
//!
//! The Petri net in chapter 2 uses TikZ's `decoration=snake` for its replacement
//! arrow. Pass the amplitude and wavelength together in `wave([4,20])`.
//!
//! 守在这道门上的几条：波形用整段波长，剩下的弦画直线（装饰走完固定宽度就
//! 落到 `final`）；两端各用四分之一个波长的正弦收拢，箭头才顺着弦而不是顺着
//! 某个斜率为最大的零点；只有两点的开口线是"一段弦"，别的写法说出来而不是
//! 画个近似。

use helixlang::{Item, P, compile, geom};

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

/// 图里那条线。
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
    let fig = ok("draw line([0, 0],[140, 0]) | wave([4,14]);\n");
    let pts = pts(&fig);
    assert!(pts.len() > 10 * 32, "十个波长，每个至少三十二个采样");
    assert_eq!(pts[0], P::new(0.0, 0.0), "起点就是写的那个点");
    assert_eq!(*pts.last().unwrap(), P::new(140.0, 0.0), "终点也是");
}

#[test]
fn the_crest_stays_inside_the_amplitude() {
    let fig = ok("draw line([0, 0],[100, 0]) | wave([6,10]);\n");
    for p in pts(&fig) {
        assert!(p.y.abs() <= 6.0 + 1e-3, "起伏不超过振幅：{p:?}");
    }
    // 也不能只是贴着弦：中间总得离弦有一段路。
    let top = pts(&fig).iter().fold(0.0f32, |m, p| m.max(p.y.abs()));
    assert!(top > 5.0, "真的上下摆了：最高 {top}");
}

#[test]
fn a_slanted_chord_keeps_its_direction() {
    // 45° 的弦：波峰在法向上，两个端点还在写的点上。
    let fig = ok("draw line([0, 0],[100, 100]) | wave([5,20]);\n");
    let pts = pts(&fig);
    assert_eq!(pts[0], P::new(0.0, 0.0));
    assert_eq!(*pts.last().unwrap(), P::new(100.0, 100.0));
    // 弦是 y = x：每个采样点到这条直线的距离不超过振幅。
    for p in pts {
        let off = (p.x - p.y).abs() / 2f32.sqrt();
        assert!(off <= 5.0 + 1e-2, "离弦 {off}，不该超过 5：{p:?}");
    }
}

#[test]
fn the_head_points_along_the_chord() {
    // 两端收拢之后，最后一个采样点和终点之间只剩弦的方向：箭头因此水平。
    let fig = ok(
        "draw line([0, 0],[120, 0]) | wave([4,12]) | stroke('text') | arrow('end');\n",
    );
    let pts = pts(&fig);
    // 弦长整好是十个波长时没有直尾巴，最后一步是采样的最后一段：`sin²` 收拢
    // 让它只剩不到一度的斜率，箭头看起来仍旧顺着弦。
    let (a, b) = (pts[pts.len() - 2], pts[pts.len() - 1]);
    let tilt = (b.y - a.y).abs() / (b.x - a.x).abs();
    assert!(tilt < 0.05, "最后一步的斜率 {tilt}，箭头该顺着弦");
}

#[test]
fn a_short_line_has_no_whole_wave_to_draw() {
    // 弦比一个波长还短：没有完整的波长，剩下的整条弦画直线，不能越过终点再折返。
    let fig = ok("draw line([0, 0],[6, 0]) | wave([2,10]);\n");
    let pts = pts(&fig);
    assert_eq!(pts.len(), 2, "短于一个波长只有弦的两个端点");
    assert_eq!(pts[0], P::new(0.0, 0.0));
    assert_eq!(pts[1], P::new(6.0, 0.0));
}

#[test]
fn a_wave_with_no_height_is_refused() {
    let message = err("draw line([0, 0],[100, 0]) | wave([0,10]);\n");
    assert!(
        message.contains("requires two positive numbers"),
        "{message}"
    );
}

#[test]
fn a_wave_with_no_wavelength_is_refused() {
    let message = err("draw line([0, 0],[100, 0]) | wave([3,0]);\n");
    assert!(
        message.contains("requires two positive numbers"),
        "{message}"
    );
}

#[test]
fn a_polyline_is_refused_instead_of_approximated() {
    let message = err("draw line([0, 0],[50, 0],[100, 0]) | wave([3,10]);\n");
    assert!(
        message.contains("decorates a single straight segment"),
        "{message}"
    );
}

#[test]
fn a_closed_line_has_no_ends_to_wave_between() {
    let message =
        err("draw line([0, 0],[100, 0],[100, 100]) | close() | wave([3,10]);\n");
    assert!(message.contains("has no ends for `wave`"), "{message}");
}

#[test]
fn a_corner_and_a_wave_are_two_answers_to_one_question() {
    let message = err("draw line([0, 0],[100, 0]) | wave([3,10]) | corner(6);\n");
    assert!(
        message.contains("a wavy line bends everywhere"),
        "{message}"
    );
}

#[test]
fn a_bend_cannot_take_one_yet() {
    let message = err("draw bend([0, 0],[100, 0]) | angle(45) | wave([3,10]);\n");
    assert!(
        message.contains("Key `wave` cannot be used on this statement"),
        "曲线上的蛇形还没做，键要说出来：{message}"
    );
}

#[test]
fn a_wavelength_much_shorter_than_the_chord_is_refused() {
    let message = err("draw line([0, 0],[100, 0]) | wave([3,0.000001]);\n");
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
