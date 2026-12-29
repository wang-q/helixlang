//! `sine` and `cosine` are the quarter-wave legs of a `line`. For example,
//! `draw line([0,0],sine([1,1]),cosine([2,0]));` joins two cubics continuously.
//! Use the PGF control points (`pgfmanual-en-tikz-paths.tex:788-819`).
//! The expression functions `sin` and `cos` still take radians.

use helixlang_engine::{Item, P, Seg, compile};

fn ok(src: &str) -> helixlang_engine::Figure {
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

/// The start and segments of the single path in the figure.
fn path(fig: &helixlang_engine::Figure) -> (P, &[Seg]) {
    let Some(Item::Path { subpaths, .. }) = fig.items.first() else {
        panic!("一条波形该画成 Item::Path：{:?}", fig.items.first());
    };
    let sub = &subpaths[0];
    (sub.start, &sub.segs)
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 1e-3 && (a.y - y).abs() < 1e-3
}

/// Evaluate a cubic Bézier at parameter `t`.
fn at(p0: P, c1: P, c2: P, p3: P, t: f32) -> P {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    P::new(
        w[0] * p0.x + w[1] * c1.x + w[2] * c2.x + w[3] * p3.x,
        w[0] * p0.y + w[1] * c1.y + w[2] * c2.y + w[3] * p3.y,
    )
}

/// The `sine` leg starts steeper than its chord and ends horizontally.
#[test]
fn a_sine_leg_starts_steep_and_ends_level() {
    let fig = ok("draw line([0, 0],sine([100, 60]), stroke='text');");
    let (start, segs) = path(&fig);
    assert!(close(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 1, "一个步子一段：{segs:?}");
    let Seg::Curve { c1, c2, to } = segs[0] else {
        panic!("应该是一段三次曲线：{:?}", segs[0]);
    };
    assert!(close(to, 100.0, 60.0), "终点是写的那个点：{to:?}");
    // The last control point has the same height as the endpoint.
    assert!((c2.y - to.y).abs() < 1e-3, "终点切线水平：{c2:?}");
    // At phase zero the exact sine slope is π/2 times the chord slope.
    assert!(c1.y / c1.x > 60.0 / 100.0, "起点比弦陡：{c1:?}");
    // PGF specifies both control points as fractions of the width and height.
    assert!(close(c1, 32.6, 30.72), "{c1:?}");
    assert!(close(c2, 63.8, 60.0), "{c2:?}");
}

/// The `cosine` leg starts horizontally and ends steeper than its chord.
#[test]
fn a_cosine_leg_starts_level_and_ends_steep() {
    let fig = ok("draw line([0, 0],cosine([100, 60]), stroke='text');");
    let (_, segs) = path(&fig);
    let Seg::Curve { c1, c2, to } = segs[0] else {
        panic!("应该是一段三次曲线：{:?}", segs[0]);
    };
    assert!(close(to, 100.0, 60.0), "{to:?}");
    assert!((c1.y - 0.0).abs() < 1e-3, "起点切线水平：{c1:?}");
    assert!((c2.y - to.y).abs() > 1e-3, "终点那头是斜的：{c2:?}");
    let (dx, dy) = (to.x - c2.x, to.y - c2.y);
    assert!(dy / dx > 60.0 / 100.0, "终点比弦陡：{c2:?}");
    assert!(close(c1, 36.2, 0.0), "{c1:?}");
    assert!(close(c2, 67.4, 29.28), "{c2:?}");
}

/// Four alternating legs form a single continuous wave.
#[test]
fn alternating_steps_make_one_wave() {
    let fig = ok(
        "draw line([0, 0],sine([100, 60]),cosine([200, 0]),sine([300, -60]),cosine([400, 0]), stroke='text');",
    );
    let (start, segs) = path(&fig);
    assert_eq!(segs.len(), 4, "四个步子四段：{segs:?}");
    let mut cur = start;
    for (i, seg) in segs.iter().enumerate() {
        let Seg::Curve { to, .. } = *seg else {
            panic!("第 {i} 段是曲线：{seg:?}");
        };
        // Each cubic starts at the endpoint of the previous one.
        assert!(
            close(
                cur,
                [0.0, 100.0, 200.0, 300.0][i],
                [0.0, 60.0, 0.0, -60.0][i]
            ),
            "{cur:?}"
        );
        cur = to;
    }
    assert!(close(cur, 400.0, 0.0), "最后落回轴线上：{cur:?}");
}

/// The midpoint of this cubic is within 2.5 pixels of the exact sine.
#[test]
fn the_approximation_stays_near_the_curve() {
    let fig = ok("draw line([0, 0],sine([100, 100]), stroke='text');");
    let (start, segs) = path(&fig);
    let Seg::Curve { c1, c2, to } = segs[0] else {
        panic!("应该是一段三次曲线：{:?}", segs[0]);
    };
    let mid = at(start, c1, c2, to, 0.5);
    // At half the width the phase is π/4 and the relative height is √2/2.
    let exact = P::new(50.0, 100.0 * std::f32::consts::FRAC_1_SQRT_2);
    let off = ((mid.x - exact.x).powi(2) + (mid.y - exact.y).powi(2)).sqrt();
    assert!(
        off < 2.5,
        "中点离精确的曲线不到两个半像素：{mid:?} 对 {exact:?}"
    );
}

/// A straight leg and a `sine` leg can share a `line`.
#[test]
fn a_straight_step_can_sit_before_a_sine() {
    let fig = ok("draw line([0, 0],[40, 0],sine([140, 60]), stroke='text');");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 2, "{segs:?}");
    assert_eq!(segs[0], Seg::Line(P::new(40.0, 0.0)), "第一段是直的");
    let Seg::Curve { to, .. } = segs[1] else {
        panic!("第二段是曲线：{:?}", segs[1]);
    };
    assert!(close(to, 140.0, 60.0), "{to:?}");
}

/// `close` adds a straight segment back to the start.
#[test]
fn a_closed_wave_comes_back() {
    let fig = ok(
        "draw line([0, 0],sine([100, 60]),cosine([200, 0]), close=true, stroke='text');",
    );
    let (start, segs) = path(&fig);
    assert_eq!(segs.len(), 3, "两步再收口：{segs:?}");
    assert_eq!(segs[2], Seg::Line(start), "最后一截回到起点");
}

/// A named wave supports `on_path` and arrowheads.
#[test]
fn a_wave_is_one_path_like_any_other() {
    let fig = ok(
        "draw line([0, 0],sine([100, 60]),cosine([200, 0]), name='wave'); draw point(on_path('wave',0.5),'mid');",
    );
    let Some(place) = fig.names.get("mid") else {
        panic!("点了名就该在名字表里：{:?}", fig.names.keys());
    };
    let pos = place.at();
    assert!(close(pos, 100.0, 60.0), "一半处落在第一个峰上：{pos:?}");

    let fig = ok("draw line([0, 0],sine([100, 60]), arrow='end', stroke='text');");
    let Some(Item::Path { style, .. }) = fig.items.first() else {
        panic!("波形是一条路径：{:?}", fig.items.first());
    };
    assert_eq!(style.arrow, helixlang_engine::Arrow::End, "波形有两个端点");
}

/// `wave` decorates a straight segment and cannot be applied to `sine`.
#[test]
fn a_wave_and_a_sine_step_are_one_too_many() {
    let message = err("draw line([0, 0],sine([100, 60]), wave=[6, 20]);");
    assert!(message.contains("wave"), "{message}");
    assert!(message.contains("sin"), "{message}");
}

/// `corner` needs two straight segments to round a corner.
#[test]
fn a_corner_and_a_sine_step_are_one_too_many() {
    let message = err("draw line([0, 0],sine([100, 60]), corner=12);");
    assert!(message.contains("corner"), "{message}");
}

/// A `sine` leg needs a starting point.
#[test]
fn a_sine_step_needs_a_point_before_it() {
    let message = err("draw line(sine([100, 60]),[200, 0]);");
    assert!(
        message.contains("`sine` has no preceding coordinate"),
        "{message}"
    );
}

/// A `sine` leg needs an endpoint.
#[test]
fn a_sine_step_needs_a_point_after_it() {
    let message = err("draw line([0,0],sine());");
    assert!(
        message.contains("Arity") && message.contains("sine"),
        "{message}"
    );
}

/// Each segment has a single leg type.
#[test]
fn one_step_is_one_curve() {
    let message = err("draw line([0,0],sine(cosine([100,60])));");
    assert!(
        message.contains("A path segment cannot use both `sine` and `cosine`"),
        "{message}"
    );
}
