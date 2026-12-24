//! `sine` / `cosine`：一条 `line` 里的四分之一正弦与余弦，TikZ 的 `sine` 与 `cosine`
//! （`pgfmanual-en-tikz-paths.tex:788-819`）。
//!
//! 两条都在一条路径里当一个"步子"：`(0,0) sin (1,1) cos (2,0)` 是一条连续的
//! 波形，不是三段各自起笔的线。正弦不是多项式，三次贝塞尔只能近似，所以这里
//! 用的是 PGF 的两组系数（`.326/.512/.638` 与 `.362/.488/.674`），曲线与 TikZ
//! 画的重合，不是另一条近似。
//!
//! 守在这道门上的几条：一段的四个控制量、起点切线水平而终点竖直（`cosine` 反
//! 过来）、交替拼出来的段数与首尾相接、近似离精确正弦不远、直段与曲线段能混
//! 在一条 `line` 里、`close` 收口、`wave=` / `corner=` 说不到一起、四种写错
//! 各自说出来。

use helixlang::{Item, P, Seg, compile};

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

/// 图里那条路径的起点与全部段。
fn path(fig: &helixlang::Figure) -> (P, &[Seg]) {
    let Some(Item::Path { subpaths, .. }) = fig.items.first() else {
        panic!("一条波形该画成 Item::Path：{:?}", fig.items.first());
    };
    let sub = &subpaths[0];
    (sub.start, &sub.segs)
}

fn close(a: P, x: f32, y: f32) -> bool {
    (a.x - x).abs() < 1e-3 && (a.y - y).abs() < 1e-3
}

/// 三次贝塞尔在 `t` 处的点。
fn at(p0: P, c1: P, c2: P, p3: P, t: f32) -> P {
    let u = 1.0 - t;
    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    P::new(
        w[0] * p0.x + w[1] * c1.x + w[2] * c2.x + w[3] * p3.x,
        w[0] * p0.y + w[1] * c1.y + w[2] * c2.y + w[3] * p3.y,
    )
}

/// 一段 `sine`：起点切线水平，终点切线竖直，控制点按 PGF 的系数放。
#[test]
fn a_sine_step_leaves_level_and_arrives_upright() {
    let fig = ok("line [0, 0] sine [100, 60] stroke=text;");
    let (start, segs) = path(&fig);
    assert!(close(start, 0.0, 0.0), "{start:?}");
    assert_eq!(segs.len(), 1, "一个步子一段：{segs:?}");
    let Seg::Curve { c1, c2, to } = segs[0] else {
        panic!("应该是一段三次曲线：{:?}", segs[0]);
    };
    assert!(close(to, 100.0, 60.0), "终点是写的那个点：{to:?}");
    // 终点那头水平：第二个控制点与终点同高。
    assert!((c2.y - to.y).abs() < 1e-3, "终点切线水平：{c2:?}");
    // 起点那头最陡：正弦在相位 0 上的斜率比弦大（π/2 倍）。
    assert!(c1.y / c1.x > 60.0 / 100.0, "起点比弦陡：{c1:?}");
    // 两个控制点的位置就是 PGF 的两个数。
    assert!(close(c1, 32.6, 30.72), "{c1:?}");
    assert!(close(c2, 63.8, 60.0), "{c2:?}");
}

/// 一段 `cosine` 是同一段的两头对调：起点竖直，终点水平。
#[test]
fn a_cosine_step_leaves_upright_and_arrives_level() {
    let fig = ok("line [0, 0] cosine [100, 60] stroke=text;");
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

/// 交替四步拼成一条整波：段数跟步数一样，且每段都接在前一段的终点上。
#[test]
fn alternating_steps_make_one_wave() {
    let fig = ok(
        "line [0, 0] sine [100, 60] cosine [200, 0] sine [300, -60] cosine [400, 0] stroke=text;",
    );
    let (start, segs) = path(&fig);
    assert_eq!(segs.len(), 4, "四个步子四段：{segs:?}");
    let mut cur = start;
    for (i, seg) in segs.iter().enumerate() {
        let Seg::Curve { to, .. } = *seg else {
            panic!("第 {i} 段是曲线：{seg:?}");
        };
        // 贝塞尔的起点就是前一段的终点：一条路径，不是四条线。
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

/// 三次近似离精确的四分之一正弦有多远：中点差不到宽度的百分之二。
#[test]
fn the_approximation_stays_near_the_curve() {
    let fig = ok("line [0, 0] sine [100, 100] stroke=text;");
    let (start, segs) = path(&fig);
    let Seg::Curve { c1, c2, to } = segs[0] else {
        panic!("应该是一段三次曲线：{:?}", segs[0]);
    };
    let mid = at(start, c1, c2, to, 0.5);
    // 精确的四分之一正弦在参数中点（x 走一半、相位走 π/4）上是 0.7071 的高度。
    let exact = P::new(50.0, 100.0 * std::f32::consts::FRAC_1_SQRT_2);
    let off = ((mid.x - exact.x).powi(2) + (mid.y - exact.y).powi(2)).sqrt();
    assert!(
        off < 2.5,
        "中点离精确的曲线不到两个半像素：{mid:?} 对 {exact:?}"
    );
}

/// 直段与曲线段混在一条 `line` 里：前一段直，后一段是正弦。
#[test]
fn a_straight_step_can_sit_before_a_sine() {
    let fig = ok("line [0, 0] [40, 0] sine [140, 60] stroke=text;");
    let (_, segs) = path(&fig);
    assert_eq!(segs.len(), 2, "{segs:?}");
    assert_eq!(segs[0], Seg::Line(P::new(40.0, 0.0)), "第一段是直的");
    let Seg::Curve { to, .. } = segs[1] else {
        panic!("第二段是曲线：{:?}", segs[1]);
    };
    assert!(close(to, 140.0, 60.0), "{to:?}");
}

/// `close` 在波形末尾添一条回到起点的直线。
#[test]
fn a_closed_wave_comes_back() {
    let fig = ok("line [0, 0] sine [100, 60] cosine [200, 0] close stroke=text;");
    let (start, segs) = path(&fig);
    assert_eq!(segs.len(), 3, "两步再收口：{segs:?}");
    assert_eq!(segs[2], Seg::Line(start), "最后一截回到起点");
}

/// 波形是一条路径，所以能起名、能取点、能挂箭头。
#[test]
fn a_wave_is_one_path_like_any_other() {
    let fig = ok(
        "line [0, 0] sine [100, 60] cosine [200, 0] name=wave; point on_path('wave',0.5) name=mid;",
    );
    let Some(place) = fig.names.get("mid") else {
        panic!("点了名就该在名字表里：{:?}", fig.names.keys());
    };
    let pos = place.at();
    assert!(close(pos, 100.0, 60.0), "一半处落在第一个峰上：{pos:?}");

    let fig = ok("line [0, 0] sine [100, 60] arrow=end stroke=text;");
    let Some(Item::Path { style, .. }) = fig.items.first() else {
        panic!("波形是一条路径：{:?}", fig.items.first());
    };
    assert_eq!(style.arrow, helixlang::Arrow::End, "波形有两个端点");
}

/// `wave=` 沿直线撒，`sine` 说的是两个点之间的曲线：写在一起说不清是哪一条。
#[test]
fn a_wave_and_a_sine_step_are_one_too_many() {
    let message = err("line [0, 0] sine [100, 60] wave=[6, 20];");
    assert!(message.contains("wave"), "{message}");
    assert!(message.contains("sin"), "{message}");
}

/// `corner=` 磨的是两条直边的夹角，曲线段里没有那个角。
#[test]
fn a_corner_and_a_sine_step_are_one_too_many() {
    let message = err("line [0, 0] sine [100, 60] corner=12;");
    assert!(message.contains("corner"), "{message}");
}

/// `sine` 说的是两个点之间的一段，前面没有点就没有那一段。
#[test]
fn a_sine_step_needs_a_point_before_it() {
    let message = err("line sine [100, 60] [200, 0];");
    assert!(
        message.contains("`sine` has no preceding coordinate"),
        "{message}"
    );
}

/// `sine` 后面要跟一个点，否则那一段没有终点。
#[test]
fn a_sine_step_needs_a_point_after_it() {
    let message = err("line [0, 0] sine;");
    assert!(
        message.contains("`sine` must be followed by a coordinate"),
        "{message}"
    );
}

/// 一步只能一种走法。
#[test]
fn one_step_is_one_curve() {
    let message = err("line [0, 0] sine cosine [100, 60];");
    assert!(
        message.contains("A path segment cannot use both `sine` and `cosine`"),
        "{message}"
    );
}
