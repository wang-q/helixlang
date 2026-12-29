//! Filling a path with a dash pattern: TikZ's `dash expand off`
//! (`docs/HELIXLANG.md` §2.3，`DESIGN.md`「虚线的空档可以伸缩」).
//!
//! The dashes keep the length they were written with and the gaps take up the
//! slack, so no dash is cut short by the end of the path. The numbers are the
//! ones PGF computes (`tikz.code.tex:154-186`), and the four lines of the
//! manual's example (`pgfmanual-en-tikz-actions.tex:370-378`) come out with the
//! same four patterns the printed page has.

use helixlang::{Item, compile};

fn diags(src: &str) -> Vec<helixlang::Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(d) => d,
    }
}

fn svg(src: &str) -> String {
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

/// The pattern and the phase a one-line figure came out with.
fn pattern(src: &str) -> (Vec<f32>, f32) {
    let fig = match compile(src) {
        Ok(f) => f,
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    for item in &fig.items {
        if let Item::Line { style, .. } = item {
            let dash = style.dash.expect("这条线应该有图案");
            return (dash.parts().to_vec(), style.dashphase);
        }
    }
    panic!("应该画出一条线：{:?}", fig.items);
}

fn close(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 5e-3)
}

/// 200 长、图案 `20 10`：七个空档分 220，每个 11.43，图案从第 20 处起。
#[test]
fn the_gap_takes_up_the_slack() {
    let (parts, phase) =
        pattern("draw line([0, 0],[200, 0], dash=[20,10], dashexpand=true);");
    assert!(
        close(&parts, &[20.0, 11.428_571]),
        "空档 220/7 − 20：{parts:?}"
    );
    assert!((phase - 20.0).abs() < 1e-4, "图案从一段画之后起：{phase}");
}

/// 190 长：220 除以 7 正好是 30，空档一个数也不用动，只是起点挪了一段画。
#[test]
fn a_length_that_already_fits_leaves_the_gap_alone() {
    let (parts, phase) =
        pattern("draw line([0, 0],[190, 0], dash=[20,10], dashexpand=true);");
    assert!(close(&parts, &[20.0, 10.0]), "空档仍是 10：{parts:?}");
    assert!((phase - 20.0).abs() < 1e-4, "起点仍挪一段：{phase}");
}

/// 不写这个键时图案原样重复，末段被路径的尽头切短。
#[test]
fn without_the_key_the_pattern_is_left_as_written() {
    let (parts, phase) = pattern("draw line([0, 0],[200, 0], dash=[20,10]);");
    assert!(close(&parts, &[20.0, 10.0]), "图案原样：{parts:?}");
    assert_eq!(phase, 0.0, "相位也不动");
}

/// 图案量的是路径自己的长，尖还没把它吃掉：同一条线戴不戴尖，空档一样宽。
#[test]
fn the_length_is_the_paths_own_not_what_the_tips_leave() {
    let bare = pattern("draw line([0, 0],[200, 0], dash=[20,10], dashexpand=true);");
    let tipped = pattern(
        "draw line([0, 0],[200, 0], dash=[20,10], dashexpand=true, arrow=tip('Stealth'));",
    );
    assert!(
        close(&bare.0, &tipped.0),
        "空档同一个数：{bare:?} / {tipped:?}"
    );
    assert!((bare.1 - tipped.1).abs() < 1e-4, "相位也同一个");
}

/// 圆量的是周长：2π·50 ≈ 314.16，空档 (334.16/11) − 20 ≈ 10.38。
#[test]
fn a_closed_shape_is_measured_all_the_way_round() {
    let src = "draw circle([100, 100],50, dash=[20,10], dashexpand=true);";
    let fig = match compile(src) {
        Ok(f) => f,
        Err(d) => panic!(
            "{}",
            d.iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    for item in &fig.items {
        if let Item::Circle { style, .. } = item {
            let parts = style.dash.expect("圆应该有图案").parts().to_vec();
            assert!(close(&parts, &[20.0, 10.379_6]), "周长算进去：{parts:?}");
            assert!((style.dashphase - 20.0).abs() < 1e-4, "起点挪一段画");
            return;
        }
    }
    panic!("应该画出一个圆：{:?}", fig.items);
}

/// 手册第 176 页那四条线：26 / 24 / 22 / 20pt，图案 `on 4pt off 2pt`。
///
/// PDF 里写下的虚数组依次是 `[3.985 1.993]`、`[3.985 2.989]`、`[3.985 2.491]`、
/// `[3.985 1.993]`，相位都是 3.985（1pt = 0.99628 大点）；这里换成逻辑像素
/// （1pt = 2.11，见 `docs/HELIXLANG.md` §2.1），线是 54.83 / 50.61 / 46.39 / 42.18，
/// 图案是 8.44 与 4.22。
#[test]
fn the_four_lines_of_the_manual() {
    let out = svg(
        "draw line([0, 0],[54.82779, 0], dash=[8.43504,4.21752], dashexpand=true, stroke='text');
 draw line([0, 10],[50.61024, 10], dash=[8.43504,4.21752], dashexpand=true, stroke='text');
 draw line([0, 20],[46.39270, 20], dash=[8.43504,4.21752], dashexpand=true, stroke='text');
 draw line([0, 30],[42.17520, 30], dash=[8.43504,4.21752], dashexpand=true, stroke='text');",
    );
    let want = [
        "stroke-dasharray=\"8.44 4.22\" stroke-dashoffset=\"8.44\"",
        "stroke-dasharray=\"8.44 6.33\" stroke-dashoffset=\"8.44\"",
        "stroke-dasharray=\"8.44 5.27\" stroke-dashoffset=\"8.44\"",
        "stroke-dasharray=\"8.44 4.22\" stroke-dashoffset=\"8.44\"",
    ];
    for (i, w) in want.iter().enumerate() {
        assert!(out.contains(w), "第 {} 条应是 {w}：\n{out}", i + 1);
    }
}

/// 多段的图案不收：这个键要把图案重写成一段画一段空。
#[test]
fn a_pattern_of_three_parts_is_refused() {
    let d = diags("draw line([0, 0],[100, 0], dash=[20, 10, 4, 10], dashexpand=true);");
    assert!(
        d[0].msg.contains("one drawn and one blank segment"),
        "说的是图案的段数：{}",
        d[0].msg
    );
}

/// 没有图案就没有空档可分。
#[test]
fn the_key_without_a_pattern_is_refused() {
    let d = diags("draw line([0, 0],[100, 0], dashexpand=true);");
    assert!(
        d[0].msg.contains("requires `dash`"),
        "说的是缺 dash=：{}",
        d[0].msg
    );
}

/// A flag requires a boolean.
#[test]
fn a_value_on_the_flag_is_refused() {
    let d = diags("draw line([0, 0],[100, 0], dash=[20,10], dashexpand='on');");
    assert!(
        d[0].msg.contains("`dashexpand` requires a boolean"),
        "{}",
        d[0]
    );
}
