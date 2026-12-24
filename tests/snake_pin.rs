//! The three pins on manual page 252 use `decoration={snake,pre length=4pt}`.
//! Apply this to a leader with `pinedge(options() | snake() | prelength(8.44))`.
//!
//! 波形取自 PGF 的 `snake` 装饰：period = 10pt、amplitude = 2.5pt 两个默认
//! （`pgflibrarydecorations.pathmorphing.code.tex:162-207`），`pre length=4pt`
//! 让起头那截保持直线（手册源码 `pgfmanual-en-tikz-shapes.tex:2347-2354`）。
//! 四个数都按 `PT = 60·2.54/72.27` 折成像素，与线宽、锯齿同一把尺子。

use helixlang::{Item, P, Style, compile};

const PT: f32 = 60.0 * 2.54 / 72.27;
const SEG: f32 = 10.0 * PT;
const AMP: f32 = 2.5 * PT;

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

fn lines(fig: &helixlang::Figure) -> Vec<(Vec<P>, Style)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, style, .. } => Some((pts.clone(), *style)),
            _ => None,
        })
        .collect()
}

/// 一个直引脚仍是两点，不写 `snake` 时旧画法一字不变。
#[test]
fn a_plain_pin_stays_a_straight_two_point_line() {
    let fig = ok(
        "draw circle([0, 0],20) | pindistance(40) | pin(['east',\"X\"]) | stroke('none');",
    );
    let ls = lines(&fig);
    assert_eq!(ls.len(), 1);
    assert_eq!(ls[0].0, vec![P::new(20.0, 0.0), P::new(60.0, 0.0)]);
}

/// `snake()` keeps both endpoints and starts with the straight length set by
/// `prelength` before the sinusoidal part.
#[test]
fn a_snake_pin_walks_a_sine_after_a_straight_lead() {
    let pre = 4.0 * PT;
    let fig = ok(&format!(
        "draw circle([0, 0],20) | pindistance(40) | pin(options() | position('east') | text(\"X\") | pinedge(options() | snake() | prelength({pre}))) | stroke('none');"
    ));
    let ls = lines(&fig);
    assert_eq!(ls.len(), 1, "只有一条引脚细线");
    let pts = &ls[0].0;
    assert!(pts.len() > 8, "波形是一串点，不是两点：{}", pts.len());

    // 两端钉在边框与字的位置上。
    assert_eq!(pts[0], P::new(20.0, 0.0));
    assert_eq!(pts[pts.len() - 1], P::new(60.0, 0.0));

    // 起头那截是直的：从 x=20 到 20+pre，y 一字不动。
    let lead = pts.iter().take_while(|p| p.x <= 20.0 + pre + 1e-3);
    for p in lead {
        assert!(p.y.abs() < 1e-4, "起头那截是直的：{p:?}");
    }
    assert!(
        pts.iter()
            .any(|p| (p.x - (20.0 + pre)) < 1e-3 && p.x > 20.0 + pre - 1e-3),
        "直线段的末端有一个点"
    );

    // 波形在法向（这里是 y）上起伏，峰值接近 2.5pt。
    let high = pts.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let low = pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    assert!(
        high > 0.9 * AMP && high <= AMP + 1e-3,
        "波峰 {high} 接近 {AMP}"
    );
    assert!(low < -0.9 * AMP, "波谷 {low} 接近 {}:", -AMP);

    // 相邻两个波峰相隔约一个 period（10pt）。
    let peaks: Vec<f32> = pts
        .windows(3)
        .filter(|w| w[1].y > w[0].y && w[1].y >= w[2].y && w[1].y > 0.9 * AMP)
        .map(|w| w[1].x)
        .collect();
    assert!(peaks.len() >= 2, "至少两个波峰：{peaks:?}");
    assert!(
        ((peaks[1] - peaks[0]) - SEG).abs() < SEG * 0.15,
        "波峰间距 {} 接近 {SEG}",
        peaks[1] - peaks[0]
    );
}

/// 不写 `prelength` 时整条引脚都起波，起头那一点仍在边框上。
#[test]
fn snake_without_a_lead_starts_the_wave_at_the_border() {
    let fig = ok(
        "draw circle([0, 0],20) | pindistance(40) | pin(options() | position('east') | text(\"X\") | pinedge(options() | snake())) | stroke('none');",
    );
    let pts = &lines(&fig)[0].0;
    assert_eq!(pts[0], P::new(20.0, 0.0));
    assert_eq!(pts[pts.len() - 1], P::new(60.0, 0.0));
    assert!(pts.iter().any(|p| p.y > 0.8 * AMP));
    assert!(pts.iter().any(|p| p.y < -0.8 * AMP));
}

/// A lead at least as long as the pin uses the whole segment, leaving no wave.
#[test]
fn a_snake_lead_longer_than_the_pin_keeps_the_line_straight() {
    let fig = ok(
        "draw circle([0, 0],20) | pindistance(40) | pin(options() | position('east') | text(\"X\") | pinedge(options() | snake() | prelength(60))) | stroke('none');",
    );
    let pts = &lines(&fig)[0].0;
    assert_eq!(pts.first(), Some(&P::new(20.0, 0.0)));
    assert_eq!(pts.last(), Some(&P::new(60.0, 0.0)));
    assert!(pts.iter().all(|p| (p.y - 0.0).abs() < 1e-4), "{pts:?}");
}

/// 蛇形和箭头、裁边能一起写：尖在靠形状那一头，裁边仍从那头量，
/// 波形的两端钉死在裁过的起点与字那一端。
#[test]
fn a_snake_pin_carries_an_arrow_and_shortens_its_near_end() {
    let fig = ok(
        "draw circle([0, 0],20) | pindistance(40) | pin(options() | position('east') | text(\"X\") | pinedge(options() | arrow(\"<-\") | shorten(6) | snake() | prelength(16))) | stroke('none');",
    );
    let (pts, style) = &lines(&fig)[0];
    assert_eq!(style.heads.nstart, 1, "起端一支尖");
    assert_eq!(style.heads.nend, 0);
    // `shorten(6)` moves the start from the border to 26. The open tip adds a gap.
    assert!(pts[0].x >= 26.0 - 1e-3 && pts[0].x < 60.0, "尖离开边框");
    assert_eq!(pts[pts.len() - 1], P::new(60.0, 0.0), "字那一头不动");
    let lead_end = 26.0 + 16.0;
    for p in pts.iter().filter(|p| p.x <= lead_end + 1e-3) {
        assert!(p.y.abs() < 1e-4, "尖与起头之间是直的：{p:?}");
    }
}

/// 手册第 252 页那张图：一个圆、三条波形引脚（上、右上、右）。
/// 每条各是一串点，方向沿各自的射线，波在各自的法向上。
#[test]
fn three_snake_pins_around_a_circle() {
    let fig = ok(
        "draw circle([0, 0],30) | pindistance(60) | pin(options() | position('north') | text(\"Z\") | pinedge(options() | snake() | prelength(8.44))) | pin(options() | position('north_east') | text(\"Y\") | pinedge(options() | snake() | prelength(8.44))) | pin(options() | position('east') | text(\"X\") | pinedge(options() | snake() | prelength(8.44))) | stroke('none');",
    );
    let ls = lines(&fig);
    assert_eq!(ls.len(), 3, "三条引脚细线");
    for (pts, _) in &ls {
        assert!(pts.len() > 8, "每条都是波形");
        assert!(pts[0].x.abs() > 0.0 || pts[0].y > 0.0);
    }
    // 东边那条沿 x 走，法向是 y；北边那条沿 y 走，法向是 x。
    let east = ls
        .iter()
        .find(|(pts, _)| pts[pts.len() - 1].y.abs() < 1e-3 && pts[pts.len() - 1].x > 0.0)
        .expect("东边那条");
    assert!(east.0.iter().any(|p| p.y > 0.8 * AMP));
    assert!(east.0.iter().any(|p| p.y < -0.8 * AMP));
    let north = ls
        .iter()
        .find(|(pts, _)| pts[pts.len() - 1].x.abs() < 1e-3 && pts[pts.len() - 1].y > 0.0)
        .expect("北边那条");
    assert!(north.0.iter().any(|p| p.x > 0.8 * AMP));
    assert!(north.0.iter().any(|p| p.x < -0.8 * AMP));
}

/// A lead length requires `snake()`, which takes no extra arguments.
#[test]
fn bad_snake_keys_are_reported() {
    let orphan = err(
        "draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(options() | prelength(8))) | stroke('none');",
    );
    assert!(
        orphan.contains("`prelength` sets the straight lead for `snake`"),
        "{orphan}"
    );

    let valued = err(
        "draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(options() | snake(2))) | stroke('none');",
    );
    assert!(valued.contains("Arity"), "{valued}");

    let negative = err(
        "draw circle([0, 0],20) | pin(options() | position('east') | text(\"X\") | pinedge(options() | snake() | prelength(-8))) | stroke('none');",
    );
    assert!(
        negative.contains("`prelength` cannot be negative"),
        "{negative}"
    );
}

/// `label` 没有那条线，`snake` 与 `pinedge` 一样只给 `pin`。
#[test]
fn snake_is_only_for_pins() {
    let msg = err(
        "draw circle([0, 0],20) | label(options() | position('east') | text(\"X\") | pinedge(options() | snake())) | stroke('none');",
    );
    assert!(msg.contains("`pinedge` is only for `pin`"), "{msg}");
}
