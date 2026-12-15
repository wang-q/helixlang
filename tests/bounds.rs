//! 描边算进图的尺寸（`docs/DESIGN.md`「描边算进图的尺寸」）。
//!
//! 一条描边骑在路径上：路径是中心线，墨往两边各探出半个线宽。PGF 把描过的路径加进图的
//! 包围盒时也是加半个线宽（`pgfcorepathusage.code.tex:121-127`），而双线到那一步已经把
//! 外圈那道笔的宽度当作自己的线宽了（`tikz.code.tex:214-219`，`2 · 线宽 + 芯`）。
//!
//! 守的是五件事：七种带几何的图元都算、描边才加（填充与 `stroke=none` 不加）、双线按外圈
//! 那道算、纸的边缘因此容得下贴边的粗描边、组围出来的盒子与它同一条规矩。

use helixlang::compile;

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

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn an_unrepresentable_page_extent_is_rejected() {
    let source = "line (-300000000000000000000000000000000000000, 0) \
                 (300000000000000000000000000000000000000, 0);";
    let message = match compile(source) {
        Ok(_) => panic!("包围盒宽度溢出时应该报错"),
        Err(diags) => diags
            .iter()
            .map(|diag| diag.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    };
    assert!(
        message.contains("exceeds the finite numeric range"),
        "{message}"
    );
}

#[test]
fn a_written_bbox_does_not_hide_non_finite_ellipse_geometry() {
    let source = "bbox (0, 0) (100, 100);\n\
                 group scale=2 {\n\
                   ellipse (0, 0) size=(300000000000000000000000000000000000000, \
                                       300000000000000000000000000000000000000);\n\
                 }";
    let message = match compile(source) {
        Ok(_) => panic!("固定包围盒不能遮住无穷椭圆半轴"),
        Err(diags) => diags
            .iter()
            .map(|diag| diag.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    };
    assert!(
        message.contains("exceeds the finite numeric range"),
        "{message}"
    );
}

#[test]
fn a_partial_arc_does_not_take_its_centre_into_the_box() {
    let fig = ok("arc center=(0, 0) r=100 from=0 to=30;");
    let (width, height) = fig.bounds.size();
    assert!(
        close(width, 100.0 * (1.0 - 30f32.to_radians().cos()) + 1.0),
        "弧的宽只来自弧段：{width}"
    );
    assert!(
        close(height, 100.0 * 30f32.to_radians().sin() + 1.0),
        "弧的高只来自弧段：{height}"
    );
}

#[test]
fn a_written_bbox_does_not_hide_overflowing_double_strokes() {
    let source = "bbox (0, 0) (100, 100);\n\
                 line (10, 10) (90, 90) width=200000000000000000000000000000000000000 \
                 double=text core=200000000000000000000000000000000000000;";
    let message = match compile(source) {
        Ok(_) => panic!("双线的外宽溢出时应该报错"),
        Err(diags) => diags
            .iter()
            .map(|diag| diag.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    };
    assert!(
        message.contains("exceeds the finite numeric range"),
        "{message}"
    );
}

#[test]
fn a_written_bbox_does_not_hide_overflowing_arrow_tips() {
    let source = "bbox (0, 0) (100, 100);\n\
                 line (300000000000000000000000000000000000000, 0) \
                      (310000000000000000000000000000000000000, 0) \
                      arrow=\"{Stealth[length=300000000000000000000000000000000000000]}-\";";
    let message = match compile(source) {
        Ok(_) => panic!("箭头轮廓溢出时应该报错"),
        Err(diags) => diags
            .iter()
            .map(|diag| diag.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    };
    assert!(
        message.contains("exceeds the finite numeric range"),
        "{message}"
    );
}

#[test]
fn a_written_bbox_does_not_hide_overflowing_shadow_or_text_bounds() {
    for source in [
        "bbox (0, 0) (100, 100);\n\
         rect (0, 0) (10, 10) shadow shadowscale=200000000000000000000000000000000000000;",
        "bbox (0, 0) (100, 100);\n\
         text (0, 0) size=300000000000000000000000000000000000000 \"WWWWWWWWWW\";",
    ] {
        let message = match compile(source) {
            Ok(_) => panic!("派生绘制边界溢出时应该报错"),
            Err(diags) => diags
                .iter()
                .map(|diag| diag.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(
            message.contains("exceeds the finite numeric range"),
            "{message}"
        );
    }
}

#[test]
fn a_written_bbox_does_not_hide_non_finite_path_lengths_used_by_decorations() {
    for source in [
        "bbox (0, 0) (100, 100);\n\
         line (0, 0) (300000000000000000000000000000000000000, \
                      300000000000000000000000000000000000000) arrow=end;",
        "bbox (0, 0) (100, 100);\n\
         line (0, 0) (300000000000000000000000000000000000000, \
                      300000000000000000000000000000000000000) dash=(2, 2) dashexpand;",
    ] {
        let message = match compile(source) {
            Ok(_) => panic!("依赖路径弧长的计算溢出时应该报错"),
            Err(diags) => diags
                .iter()
                .map(|diag| diag.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(
            message.contains("exceeds the finite numeric range"),
            "{message}"
        );
    }
}

/// The four numbers of the figure's box, for a readable failure.
fn box_of(fig: &helixlang::Figure) -> (f32, f32, f32, f32) {
    (
        fig.bounds.min.x,
        fig.bounds.min.y,
        fig.bounds.max.x,
        fig.bounds.max.y,
    )
}

/// 七种图元各画一遍，线宽 8：每个框都是自己的几何往外 4。
#[test]
fn every_stroked_shape_grows_by_half_its_width() {
    for (name, src, want) in [
        (
            "line",
            "line (0, 0) (40, 0) (40, 40) width=8;",
            (-4.0, -4.0, 44.0, 44.0),
        ),
        (
            "curve",
            "curve (0, 0) (10, 40) (30, 40) (40, 0) width=8;",
            // 两条控制点在 40 的三次只升到 30。
            (-4.0, -4.0, 44.0, 34.0),
        ),
        (
            "arc",
            "arc center=(20, 20) r=20 from=0 to=180 width=8;",
            // 上半圆：y 从 20 到 40。
            (-4.0, 16.0, 44.0, 44.0),
        ),
        (
            "wedge",
            "wedge center=(20, 20) inner=0 outer=20 from=0 to=270 width=8;",
            (-4.0, -4.0, 44.0, 44.0),
        ),
        (
            "rect",
            "rect (0, 0) (40, 40) width=8;",
            (-4.0, -4.0, 44.0, 44.0),
        ),
        (
            "circle",
            "circle (20, 20) r=20 width=8;",
            (-4.0, -4.0, 44.0, 44.0),
        ),
        (
            "ellipse",
            "ellipse (20, 20) size=(40, 40) width=8;",
            (-4.0, -4.0, 44.0, 44.0),
        ),
    ] {
        let fig = ok(src);
        let (x0, y0, x1, y1) = box_of(&fig);
        assert!(
            close(x0, want.0)
                && close(y0, want.1)
                && close(x1, want.2)
                && close(y1, want.3),
            "`{name}` 的墨是 {:?}：{:?}",
            want,
            (x0, y0, x1, y1)
        );
    }
}

/// 半个线宽按写下的线宽走，不按默认那一个：`width=24` 的框，墨往外 12。
#[test]
fn the_half_comes_from_the_width_that_was_written() {
    let fig = ok("rect (0, 0) (120, 120) width=24;");
    assert_eq!(box_of(&fig), (-12.0, -12.0, 132.0, 132.0));
    let (w, h) = fig.bounds.size();
    assert!(
        (w - 144.0).abs() < 1e-3 && (h - 144.0).abs() < 1e-3,
        "{w}×{h}"
    );
}

/// 不落墨就不占地方：填充停在路径上，一个墨键都不写的形状连纸都不占。
#[test]
fn a_shape_without_a_stroke_keeps_its_own_size() {
    let filled = ok("rect (0, 0) (40, 20) stroke=none fill=accent;");
    assert_eq!(box_of(&filled), (0.0, 0.0, 40.0, 20.0));

    // 不描也不填：这条路径只被走过，没有被画过，PGF 也就没把它数进图的框
    //（`docs/DESIGN.md` 的「纸是墨」）。
    let hollow = ok("circle (20, 20) r=20 stroke=none;");
    assert_eq!(box_of(&hollow), (0.0, 0.0, 0.0, 0.0));
}

/// Bounds follow whether paint is present, not its alpha: transparent geometry
/// still sets the page frame.
#[test]
fn zero_alpha_paint_still_counts_toward_the_page_bounds() {
    for source in [
        "line (0, 0) (40, 0) width=8 opacity=0;",
        "line (0, 0) (40, 0) width=8 stroke=accent@0;",
    ] {
        let fig = ok(source);
        assert_eq!(box_of(&fig), (-4.0, -4.0, 44.0, 4.0), "{source}");
    }
    let filled = ok("rect (0, 0) (40, 20) stroke=none fill=accent@0;");
    assert_eq!(box_of(&filled), (0.0, 0.0, 40.0, 20.0));

    let text = ok("text (0, 0) \"transparent\" color=accent@0;");
    let (width, height) = text.bounds.size();
    assert!(
        width > 0.0 && height > 0.0,
        "透明文字仍占字盒：{width}×{height}"
    );
}

#[test]
fn zero_size_text_math_and_rows_do_not_grow_the_page() {
    for source in [
        "text (40, 50) \"x\" size=0;",
        "math (40, 50) \"x\" size=0;",
        "row (0, 0) size=0 gap=100 { \"a\"; \"b\"; }",
    ] {
        let figure = ok(source);
        assert_eq!(box_of(&figure), (0.0, 0.0, 0.0, 0.0), "{source}");
    }
}

/// 双线是同一路径画两遍，第一遍就宽成 `2 · 线宽 + 芯`；包围盒算的是这一遍。
#[test]
fn a_doubled_stroke_counts_its_outer_pass() {
    let fig = ok("line (0, 0) (40, 0) width=2 double=bg core=1;");
    // 外圈 2 · 2 + 1 = 5，墨往上往下各 2.5。
    assert_eq!(box_of(&fig), (-2.5, -2.5, 42.5, 2.5));

    // 不写芯时芯就是线宽：外圈 3 · 2 = 6。
    let thick = ok("line (0, 0) (40, 0) width=2 double=bg;");
    assert_eq!(box_of(&thick), (-3.0, -3.0, 43.0, 3.0));
}

/// 写出来的 `viewBox` 容得下贴边的描边：120 的框、24 的线，纸是 144，粗边不再被切掉。
#[test]
fn the_page_holds_a_border_that_sits_on_its_edge() {
    let fig = ok("rect (0, 0) (120, 120) width=24;");
    let svg = helixlang::svg::to_svg(&fig);
    assert!(
        svg.contains("viewBox=\"-12 -132 144 144\""),
        "{}",
        svg.lines().next().unwrap_or_default()
    );
}

/// 组的名字量的是墨，因此与上面同一条规矩：两个描边的框围出来的盒子各边再外半个线宽。
#[test]
fn a_group_box_is_the_ink_of_its_items() {
    let fig = ok("group name=panel {\n\
           rect (60, 180) (220, 236) stroke=text width=6;\n\
         }");
    let Some(helixlang::Place::Shape(panel)) = fig.names.get("panel") else {
        panic!("`panel` 该是一个形状：{:?}", fig.names);
    };
    let ne = panel.anchor("north_east").unwrap();
    let sw = panel.anchor("south_west").unwrap();
    assert!(
        close(ne.x, 223.0)
            && close(ne.y, 239.0)
            && close(sw.x, 57.0)
            && close(sw.y, 177.0),
        "盒子 {:?} … {:?}",
        sw,
        ne
    );
}
