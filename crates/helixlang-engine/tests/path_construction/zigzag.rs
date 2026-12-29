//! 沿一条路径走出一圈锯齿：TikZ 的 `decorate, decoration=zigzag`
//! （`docs/HELIXLANG.md` §2.2，`DESIGN.md`「锯齿」）。
//!
//! 锯齿不是一个叠在原路径上的第二种画：TikZ 把装饰后的路径**换掉**原路径交给渲染器，描边、
//! 填充与尖都落在齿上。所以这里的做法是把它变成一条折线，样式照旧。三个状态各走半段
//! （`pgflibrarydecorations.pathmorphing.code.tex:29-51`）：第一个把顶点放在四分之一段处、
//! 偏到路径左边，此后每半段换一边；剩不足半段时回到路径上，再直走到端点。段长与振幅是
//! PGF 给所有装饰的初值 10pt 与 2.5pt（`pgfmoduledecorations.code.tex:41-42`）。

use helixlang_engine::Item;
use helixlang_engine::compile;

/// 一段 10pt 与 2.5pt 在逻辑像素里的数。
const SEG: f32 = 10.0 * 2.54 / 72.27 * 60.0;
const AMP: f32 = 2.5 * 2.54 / 72.27 * 60.0;

fn ok(src: &str) -> helixlang_engine::Figure {
    match compile(src) {
        Ok(f) => f,
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

fn message(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// 图里唯一的折线：点与是否闭合。
fn polyline(src: &str) -> (Vec<(f32, f32)>, bool) {
    let fig = ok(src);
    for item in &fig.items {
        if let Item::Line { pts, closed, .. } = item {
            return (pts.iter().map(|p| (p.x, p.y)).collect(), *closed);
        }
    }
    panic!("应该画出一条折线：{:?}", fig.items);
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 2e-2
}

/// 一条 600 长、朝东的线：第一个齿在四分之一段处、偏上（行进方向的左边）。
#[test]
fn the_first_tooth_sits_a_quarter_segment_in() {
    let (pts, closed) =
        polyline("draw line([0, 0],[600, 0], zigzag=true, stroke='text');");
    assert!(!closed);
    assert!(close(pts[0].0, 0.0) && close(pts[0].1, 0.0), "起笔在路径上");
    assert!(close(pts[1].0, 0.25 * SEG), "{:?}", pts[1]);
    assert!(close(pts[1].1, AMP), "{:?}", pts[1]);
}

/// 齿距是一段，方向左右交替。
#[test]
fn every_tooth_is_one_segment_from_the_last() {
    let (pts, _) = polyline("draw line([0, 0],[600, 0], zigzag=true, stroke='text');");
    // 减去起笔、收口那两点与端点，剩下的才是齿。
    for i in 2..pts.len() - 2 {
        assert!(
            close(pts[i].0 - pts[i - 1].0, 0.5 * SEG),
            "第 {i} 个齿：{:?}",
            pts[i]
        );
        let side = if i % 2 == 1 { AMP } else { -AMP };
        assert!(close(pts[i].1, side), "第 {i} 个齿：{:?}", pts[i]);
    }
}

/// 600 长放得下 56 个齿，剩的那半段回到路径上，再走到端点。
#[test]
fn a_half_tooth_comes_back_to_the_path() {
    let (pts, _) = polyline("draw line([0, 0],[600, 0], zigzag=true, stroke='text');");
    assert_eq!(pts.len(), 1 + 56 + 2);
    let n = pts.len();
    assert!(close(pts[n - 2].0, 56.0 * 0.5 * SEG) && close(pts[n - 2].1, 0.0));
    assert!(close(pts[n - 1].0, 600.0) && close(pts[n - 1].1, 0.0));
}

/// 闭合的路径走满一圈，回来的那一段由 `closed` 收口。
#[test]
fn a_closed_path_is_walked_all_the_way_round() {
    let (pts, closed) =
        polyline("draw rect([0, 0],[180, 120], zigzag=true, stroke='text');");
    assert!(closed);
    assert!(
        close(pts[0].0, 0.0) && close(pts[0].1, 0.0),
        "从矩形的左下角起笔"
    );
    // 端点回到起点，收口由 `closed` 做：倒数第二点才是回到左边那条边上的那半齿。
    let n = pts.len();
    assert!(
        close(pts[n - 1].0, 0.0) && close(pts[n - 1].1, 0.0),
        "端点回到起点"
    );
    let last = pts[n - 2];
    assert!(
        close(last.0, 0.0) && last.1 > 1.0,
        "半齿落在左边那条边上：{last:?}"
    );
    let walked: f32 = pts
        .windows(2)
        .map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt())
        .sum();
    assert!(walked > 600.0, "撒了齿就比周长长：{walked}");
}

/// 圆上的齿沿半径往外，一里一外交替。
#[test]
fn a_circle_wears_its_teeth_on_the_radius() {
    let (pts, closed) =
        polyline("draw circle([60, 60],40, zigzag=true, stroke='text');");
    assert!(closed);
    // 起笔、回到路径上的那半齿与端点都不是齿。
    for (i, p) in pts.iter().enumerate().take(pts.len() - 2) {
        let r = ((p.0 - 60.0).powi(2) + (p.1 - 60.0).powi(2)).sqrt();
        // 逆时针走，左手边就是圆心那一侧。
        let want = if i % 2 == 1 { 40.0 - AMP } else { 40.0 + AMP };
        assert!(close(r, want) || i == 0, "第 {i} 点离圆心 {r}");
    }
}

/// Round joins grow the full amplitude by a half-width. The default
/// miters grow farther at teeth and at the turn around a corner.
#[test]
fn the_teeth_count_into_the_paper() {
    let miter = ok("draw rect([0, 0],[180, 120], zigzag=true, stroke='text');");
    assert!(close(miter.bounds.min.x, -AMP - 0.5 * 2f32.sqrt()));
    assert!(miter.bounds.max.x > 180.0 + AMP + 0.5 * 2f32.sqrt());
    assert!(miter.bounds.max.y > 120.0 + AMP + 0.5 * 2f32.sqrt());
    let fig =
        ok("draw rect([0, 0],[180, 120], zigzag=true, stroke='text',join='round');");
    assert!(close(fig.bounds.min.x, -AMP - 0.5), "{:?}", fig.bounds);
    assert!(
        close(fig.bounds.max.x, 180.0 + AMP + 0.5),
        "{:?}",
        fig.bounds
    );
    assert!(
        close(fig.bounds.max.y, 120.0 + AMP + 0.5),
        "{:?}",
        fig.bounds
    );
}

/// 零长的路径没有方向可撒齿，照原样留着，也不报错。
#[test]
fn a_path_with_no_length_keeps_its_points() {
    let (pts, _) = polyline("draw line([10, 10],[10, 10], zigzag=true, stroke='text');");
    assert_eq!(pts.len(), 2);
}

/// Reject extra arguments and flags on pathless drawings, including via a style.
#[test]
fn zigzag_is_a_flag_and_wants_a_path() {
    assert!(message("draw line([0, 0],[60, 0], zigzag=2);").contains("boolean"));
    assert!(
        message("draw text([0, 0],\"x\", zigzag=true);").contains("`text` has no path")
    );
    for src in [
        r#"draw math([0, 0],"x", zigzag=true);"#,
        r#"draw chem([0, 0],"H2O", zigzag=true);"#,
    ] {
        assert!(message(src).contains("A formula has no path"), "{src}");
    }
    assert!(
        message("draw row([0, 0],['x'], zigzag=true);").contains("`row` has no path")
    );
    assert!(
        message(
            "options(zigzag=true) as @zz;
draw row([0, 0],[\"x\",\"y\"], style=@zz);"
        )
        .contains("`row` has no path")
    );
}
