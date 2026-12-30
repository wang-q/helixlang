//! 描边算进图的尺寸（`docs/DESIGN.md`「描边算进图的尺寸」）。
//!
//! 一条描边骑在路径上：路径是中心线，墨往两边各探出半个线宽。PGF 把描过的路径加进图的
//! 包围盒时也是加半个线宽（`pgfcorepathusage.code.tex:121-127`），而双线到那一步已经把
//! 外圈那道笔的宽度当作自己的线宽了（`tikz.code.tex:214-219`，`2 · 线宽 + 芯`）。
//!
//! Check bounds for all seven geometric primitives, the outer stroke of a double
//! line, paper edges and group bounds. Only a visible stroke adds half its width.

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
    let source = "draw line([-3e38, 0],[3e38, 0]);";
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
    let source = "page options(bbox=[[0, 0],[100, 100]]);
 draw group(scale=2) {
 draw ellipse([0, 0], size=[3e38,  3e38]);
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
    let fig = ok("draw arc([0, 0], r=100, angle=[0,30]);");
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
    let source = "page options(bbox=[[0, 0],[100, 100]]);
 draw line([10, 10],[90, 90], width=2e38, double=['text',2e38]);";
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
    let source = "page options(bbox=[[0, 0],[100, 100]]);
 draw line([3e38, 0],[3.1e38, 0], arrow=tip('Stealth', at='start', length=3e38));";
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
        "page options(bbox=[[0, 0],[100, 100]]);
 draw rect([0, 0],[10, 10], shadow=2e38);",
        "page options(bbox=[[0, 0],[100, 100]]);
 draw text([0, 0],\"WWWWWWWWWW\", size=3e38);",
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
        "page options(bbox=[[0, 0],[100, 100]]);
 draw line([0, 0],[3e38,  3e38], arrow='end');",
        "page options(bbox=[[0, 0],[100, 100]]);
 draw line([0, 0],[3e38,  3e38], dash=[2, 2], dashexpand=true);",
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

#[test]
fn private_group_reports_dash_overflow_after_statement_errors() {
    let source = "page options(bbox=[[0,0],[100,100]]);
draw group(name='box',ports=[]) { draw line([0,0],[3e38,3e38],dash=[2,2],dashexpand=true); }
draw circle([0,0],4);";
    let errors = compile(source).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!((errors[0].line, errors[0].col), (3, 1));
    assert!(errors[0].msg.contains("arc length exceeds"));
    let invalid = source.replace("4);", "4, width='bogus');");
    let errors = compile(&invalid).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].msg.contains("width='bogus'"));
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
            "draw line([0, 0],[40, 0],[40, 40], width=8);",
            (-4.0, -4.0, 44.0, 44.0),
        ),
        (
            "curve",
            "draw curve([0, 0],[10, 40],[30, 40],[40, 0], width=8);",
            // 两条控制点在 40 的三次只升到 30。
            (-4.0, -4.0, 44.0, 34.0),
        ),
        (
            "arc",
            "draw arc([20, 20], r=20, angle=[0,180], width=8);",
            // 上半圆：y 从 20 到 40。
            (-4.0, 16.0, 44.0, 44.0),
        ),
        (
            "wedge",
            "draw wedge([20, 20], r=20, angle=[0,270], width=8);",
            (-4.0, -4.0, 44.0, 44.0),
        ),
        (
            "rect",
            "draw rect([0, 0],[40, 40], width=8);",
            (-4.0, -4.0, 44.0, 44.0),
        ),
        (
            "circle",
            "draw circle([20, 20],20, width=8);",
            (-4.0, -4.0, 44.0, 44.0),
        ),
        (
            "ellipse",
            "draw ellipse([20, 20], size=[40, 40], width=8);",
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

/// With `width=24` the ink extends twelve units beyond the frame.
#[test]
fn the_half_comes_from_the_width_that_was_written() {
    let fig = ok("draw rect([0, 0],[120, 120], width=24);");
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
    let filled = ok("draw rect([0, 0],[40, 20], stroke='none', fill='accent');");
    assert_eq!(box_of(&filled), (0.0, 0.0, 40.0, 20.0));

    // An unpainted circle contributes no ink to the automatic frame.
    // See `docs/DESIGN.md` for the comparison with PGF.
    let hollow = ok("draw circle([20, 20],20, stroke='none');");
    assert_eq!(box_of(&hollow), (0.0, 0.0, 0.0, 0.0));
}

/// Bounds follow whether paint is present, not its alpha: transparent geometry
/// still sets the page frame.
#[test]
fn zero_alpha_paint_still_counts_toward_the_page_bounds() {
    for source in [
        "draw line([0, 0],[40, 0], width=8, opacity=0);",
        "draw line([0, 0],[40, 0], width=8, stroke=alpha('accent',0));",
    ] {
        let fig = ok(source);
        assert_eq!(box_of(&fig), (-4.0, -4.0, 44.0, 4.0), "{source}");
    }
    let filled =
        ok("draw rect([0, 0],[40, 20], stroke='none', fill=alpha('accent',0));");
    assert_eq!(box_of(&filled), (0.0, 0.0, 40.0, 20.0));

    let text = ok("draw text([0, 0],\"transparent\", color=alpha('accent',0));");
    let (width, height) = text.bounds.size();
    assert!(
        width > 0.0 && height > 0.0,
        "透明文字仍占字盒：{width}×{height}"
    );
}

#[test]
fn zero_size_text_math_and_rows_do_not_grow_the_page() {
    for source in [
        "draw text([40, 50],\"x\", size=0);",
        "draw math([40, 50],\"x\", size=0);",
        "draw row([0, 0],[\"a\",\"b\"], size=0, gap=100);",
    ] {
        let figure = ok(source);
        assert_eq!(box_of(&figure), (0.0, 0.0, 0.0, 0.0), "{source}");
    }
}

/// 双线是同一路径画两遍，第一遍就宽成 `2 · 线宽 + 芯`；包围盒算的是这一遍。
#[test]
fn a_doubled_stroke_counts_its_outer_pass() {
    let fig = ok("draw line([0, 0],[40, 0], width=2, double=['bg',1]);");
    // 外圈 2 · 2 + 1 = 5，墨往上往下各 2.5。
    assert_eq!(box_of(&fig), (-2.5, -2.5, 42.5, 2.5));

    // 不写芯时芯就是线宽：外圈 3 · 2 = 6。
    let thick = ok("draw line([0, 0],[40, 0], width=2, double='bg');");
    assert_eq!(box_of(&thick), (-3.0, -3.0, 43.0, 3.0));
}

/// 写出来的 `viewBox` 容得下贴边的描边：120 的框、24 的线，纸是 144，粗边不再被切掉。
#[test]
fn the_page_holds_a_border_that_sits_on_its_edge() {
    let fig = ok("draw rect([0, 0],[120, 120], width=24);");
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
    let fig = ok("draw group(name='panel') {
 draw rect([60, 180],[220, 236], stroke='text', width=6);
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

#[test]
fn interior_extrema_determine_the_frame_even_between_uniform_samples() {
    for src in [
        "draw curve([0,0],[60,900],[120,0],[180,0],width=1);",
        "draw paths(width=1) {draw curve([0,0],[60,900],[120,0],[180,0]);}",
        "draw curve([180,0],[120,0],[60,900],[0,0]);",
    ] {
        let b = ok(src).bounds;
        assert!(close(b.max.y, 400.5), "{src} {b:?}");
    }
    let b = ok("draw curve([0,0],[-900,60],[0,120],[0,180]);").bounds;
    assert!(close(b.min.x, -400.5), "{b:?}");
    let b = ok("draw curve([0,0],[0,0],[0,0],[0,10]);").bounds;
    assert_eq!(b.size(), (1., 11.));
}

#[test]
fn arc_bounds_use_only_the_cardinal_points_on_the_sweep() {
    for range in ["[5,325]", "[325,5]", "[-355,-35]"] {
        let b = ok(&format!("draw arc([0,0],r=300,angle={range},width=2);")).bounds;
        assert!(
            close(b.min.x, -301.) && close(b.max.y, 301.) && close(b.min.y, -301.),
            "{b:?}"
        );
        assert!(b.max.x < 300., "{b:?}");
    }
    for range in ["[-7,24]", "[384,353]"] {
        let b = ok(&format!(
            "draw wedge([10,0],r=[100,300],angle={range},width=2,join='round');"
        ))
        .bounds;
        assert!(
            close(b.max.x, 311.) && close(b.min.x, 9. + 100. * 24f32.to_radians().cos()),
            "{b:?}"
        );
    }
}

#[test]
fn acute_joins_extend_to_the_tip_only_within_the_miter_limit() {
    let apex = 120. + 10. * 5f32.sqrt();
    for src in [
        "draw line([0,0],[60,120],[120,0],width=20,join='miter');",
        "draw line([60,120],[120,0],[0,0],width=20,close=true);",
        "draw line([120,0],[60,120],[60,120],[0,0],width=20);",
        "draw paths(width=20) { draw line([0,0],[60,120],[120,0]); }",
        "draw svg('M 0 0 L 60 -120 C 60 -120 90 -60 120 0',width=20);",
    ] {
        let b = ok(src).bounds;
        assert!(close(b.max.y, apex), "{src} {b:?}");
    }
    for join in ["'bevel'", "'round'", "['miter',2]"] {
        let b = ok(&format!(
            "draw line([0,0],[60,120],[120,0],width=20,join={join});"
        ))
        .bounds;
        assert!(close(b.max.y, 130.), "{b:?}");
    }
    let b=ok("draw line([0,0],[60,120],[120,0],width=20,fill='warm',stroke='none',close=true);").bounds;
    assert!(close(b.max.y, 120.));
}

#[test]
fn square_caps_follow_the_tangent_and_the_outer_pen() {
    let d = 10. * 2f32.sqrt();
    for src in [
        "draw line([0,0],[100,100],width=20,cap='rect');",
        "draw line([0,0],[100,100],width=8,double=['bg',4],cap='rect');",
        "draw curve([0,0],[0,0],[90,90],[100,100],width=20,cap='rect');",
        "draw paths(width=20,cap='rect') {draw line([0,0],[100,100]);}",
    ] {
        let b = ok(src).bounds;
        assert!(
            close(b.min.x, -d)
                && close(b.max.x, 100. + d)
                && close(b.min.y, -d)
                && close(b.max.y, 100. + d),
            "{src}: {b:?}"
        );
    }
    let b = ok("draw line([0,0],[100,0],width=20,cap='rect');").bounds;
    assert_eq!(b.size(), (120., 20.));
}

#[test]
fn italic_ink_can_extend_outside_the_advance_before_and_after_rotation() {
    let b = ok("draw text([0,0],'[j]{cut=italic}',size=60);").bounds;
    assert!(b.min.x < -6.6 && b.max.x > 14.5, "{b:?}");
    let f = ok("draw text([0,0],'[f]{cut=italic}',size=60);");
    assert!(f.bounds.max.x > 21.5, "{:?}", f.bounds);
    let b2 = ok("draw text([0,0],'[j]{cut=italic}',size=60,rotate=90);").bounds;
    assert!(close(b.size().0, b2.size().1), "{b:?} {b2:?}");
}

#[test]
fn square_caps_inside_dashes_can_exceed_a_closed_curves_normal_width() {
    for figure in [
        "circle([0,0],20",
        "ellipse([0,0],size=[40,32]",
        "rect([-20,-20],[20,20],corner=10",
    ] {
        let b = ok(&format!("draw {figure},width=20,cap='rect',dash=[1,1]);")).bounds;
        // A cap near the right edge projects both its half-width and length.
        assert!(b.max.x > 31., "{figure} {b:?}");
        let solid = ok(&format!("draw {figure},width=20,cap='rect');")).bounds;
        assert!(close(solid.max.x, 30.), "{figure} {solid:?}");
    }
}
