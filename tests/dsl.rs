//! Parser, styles and the IR contract, all without a GPU.

use helixlang::ir::Join;
use helixlang::{Anchor, Item, P, compile};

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

/// The diagnostics themselves, for the tests that assert on the line a mistake
/// is reported on rather than on its wording.
fn diags(src: &str) -> Vec<helixlang::Diag> {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags,
    }
}

/// 路径里的作用域与 `current point is local`：同一张图是一列写下来的点。
///
/// 手册 148 页那两张（`pgfmanual-en-tikz-coordinates.tex:1037-1057`）：黑线是
/// `(0,0) -- ++(1,0) -- ++(0,1) -- ++(-1,0)` 的台阶，红线由 `{ … }` 罩住中间那一步。默认
/// 作用域不影响当前点，红线是同一个台阶平移两格；写 `current point is local` 之后，第三步
/// 退回括号前的点，红线成了回到起点的三角形。这里两条路径都只是一列点，跳到哪儿把它写出来
/// 就是同一张图。
#[test]
fn a_scope_inside_a_path_is_the_point_it_ends_at() {
    let kept = ok("draw line([120, 0],[180, 0],[180, 60],[120, 60], stroke='text');");
    let Item::Line { pts, .. } = &kept.items[0] else {
        panic!("应该是折线");
    };
    assert_eq!(
        pts.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>(),
        vec![(120.0, 0.0), (180.0, 0.0), (180.0, 60.0), (120.0, 60.0)]
    );

    let reverted = ok(
        "draw line([120, 0],advance([60, 0]),advance([0, 60]),[120, 0], stroke='text');",
    );
    let Item::Line { pts, .. } = &reverted.items[0] else {
        panic!("应该是折线");
    };
    assert_eq!(
        pts.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>(),
        vec![(120.0, 0.0), (180.0, 0.0), (180.0, 60.0), (120.0, 0.0)]
    );
}

#[test]
fn a_named_point_can_be_used_before_it_is_written() {
    let fig = ok("draw line('a',[10, 0], stroke='text');\ndraw point([0, 0],'a');");
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(pts[0], P::new(0.0, 0.0));
    assert_eq!(fig.names["a"].at(), P::new(0.0, 0.0));
}

#[test]
fn a_point_may_name_one_written_below_it() {
    let fig = ok("draw point('b','a');\ndraw point([4, 5],'b');");
    assert_eq!(fig.names["a"].at(), P::new(4.0, 5.0));
    assert_eq!(fig.names["b"].at(), P::new(4.0, 5.0));
}

#[test]
fn a_chain_of_points_may_run_backwards() {
    let fig = ok("draw point('b','a');\ndraw point('c','b');\ndraw point([7, 8],'c');");
    assert_eq!(fig.names["a"].at(), P::new(7.0, 8.0));
    assert_eq!(fig.names["b"].at(), P::new(7.0, 8.0));
    assert_eq!(fig.names["c"].at(), P::new(7.0, 8.0));
}

#[test]
fn a_long_forward_point_chain_resolves_to_its_last_point() {
    let count = 1024;
    let mut source = (0..count)
        .map(|i| format!("draw point('p{:05}','p{:05}');", i + 1, i))
        .collect::<Vec<_>>();
    source.push(format!("draw point([7, 8],'p{count:05}');"));
    let fig = ok(&source.join("\n"));

    for name in ["p00000", "p00512", "p01024"] {
        assert_eq!(fig.names[name].at(), P::new(7.0, 8.0));
    }
}

#[test]
fn reverse_point_collection_uses_group_styles_and_later_paths() {
    let fig = ok("options(at=[100,40], rotate=90, scale=2) as @shifted;
 draw group(style=@shifted) {
 draw point('p1','p0');
 draw point(on_path('edge',0.5),'p1');
 draw line([0,0],[20,0], name='edge');
 }");
    assert_eq!(fig.names["p0"].at(), P::new(100.0, 60.0));
    assert_eq!(fig.names["p1"].at(), P::new(100.0, 60.0));
}

#[test]
fn a_group_may_take_its_origin_from_a_chain_written_below_it() {
    let fig = ok(
        "draw group(at='o') { draw rect([0,0],[10,10], stroke='text'); }
 draw point('p','o');
draw point([100, 50],'p');",
    );
    let Item::Rect { min, .. } = &fig.items[0] else {
        panic!("组里的矩形应该是第一个图元");
    };
    assert_eq!(*min, P::new(100.0, 50.0));
}

#[test]
fn a_cycle_of_points_is_reported_instead_of_looping() {
    let message = err("draw point('b','a');\ndraw point('a','b');");
    assert!(message.contains("No point named"), "{message}");
}

#[test]
fn statement_keys_beat_the_referenced_style() {
    let fig = ok(
        "options(stroke='accent', width=4) as @b;\ndraw line([0,0],[10,0], style=@b, width=2);",
    );
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.width, 2.0);
    assert!(style.stroke.is_some(), "样式里的 stroke 应该留住");
}

#[test]
fn a_style_chain_resolves_outside_in() {
    let fig = ok("options(stroke='warm', width=3) as @base;
options(style=@base, width=5) as @thick;
 draw line([0,0],[10,0], style=@thick);");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.width, 5.0);
    assert_eq!(style.stroke, Some(helixlang::palette::get("warm").unwrap()));
}

#[test]
fn group_rotation_turns_a_horizontal_line_vertical() {
    let fig = ok(
        "draw group(at=[0,0], rotate=90) { draw line([0,0],[10,0], stroke='text'); }",
    );
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert!((pts[1].x - 0.0).abs() < 1e-3, "转 90 度后 x 应该回到 0");
    assert!((pts[1].y - 10.0).abs() < 1e-3, "转 90 度后 y 应该是 10");
}

#[test]
fn group_scale_leaves_the_stroke_and_the_type_alone() {
    let fig = ok(
        "draw group(scale=2) { draw line([0,0],[10,0], stroke='text', width=1); draw text([0,0],\"x\", size=10); }",
    );
    let Item::Line { pts, style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(pts[1].x, 20.0, "坐标跟着缩");
    assert_eq!(style.width, 1.0, "线宽是墨，不跟着缩");
    let Item::Text { size, .. } = &fig.items[1] else {
        panic!("第二个图元应该是字");
    };
    assert_eq!(*size, 10.0, "字号是排出来的，不跟着缩");
}

#[test]
fn unknown_key_names_the_nearest_one() {
    let message = err("draw line([0,0],[1,1], widht=2);");
    assert!(message.contains("widht"), "报错里要有那个键：{message}");
    assert!(message.contains("width"), "要给出建议：{message}");
}

#[test]
fn an_unknown_statement_is_rejected() {
    let message = err("lin [0,0] [1,1];");
    assert!(message.contains("line"), "要建议 `line`：{message}");
}

/// The hyphen in `cut="bold-italic"` belongs to the string. HelixExpr still
/// parses subtraction and negative coordinates outside strings.
#[test]
fn a_hyphen_in_a_quoted_font_cut_is_literal() {
    ok(r#"draw rect([0, 0], text="x", cut='bold-italic');"#);
    ok("draw point([2, -3],'p');\ndraw line('p',offset('p',[1, 1]), stroke='text');");
    // An unknown cut still points to the argument.
    let message = err(r#"draw rect([0, 0], text="x", cut='bold-italicx');"#);
    assert!(message.contains("`cut`"), "{message}");
}

/// `join` accepts the three TikZ join names. Check the spelling diagnostic
/// and keep the join independent of `cap`.
#[test]
fn join_takes_one_of_three_words() {
    let fig = ok("draw line([0,0],[20,30],[40,0], stroke='text', join='bevel');");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.join, Join::Bevel);
    let fig = ok("draw line([0,0],[20,30],[40,0], stroke='text');");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.join, Join::Miter, "不写就是尖的");
    let message = err("draw line([0,0],[20,30],[40,0], stroke='text', join='roundd');");
    assert!(message.contains("`join`"), "{message}");
}

#[test]
fn cap_takes_three_words() {
    use helixlang::ir::Cap;
    let fig = ok("draw line([0,0],[10,0], stroke='text', cap='rect');");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.cap, Cap::Rect, "TikZ 的第三个 cap 叫 rect");
    let message = err("draw line([0,0],[10,0], stroke='text', cap='square');");
    assert!(message.contains("`cap`"), "{message}");
}

#[test]
fn double_takes_a_colour_and_none_turns_it_off() {
    let fig = ok("draw line([0,0],[10,0], stroke='text', double='bg');");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.double.map(|c| c.hex()), Some("#04060a".to_string()));
    let fig = ok("draw line([0,0],[10,0], stroke='text', double='none');");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert!(style.double.is_none(), "`none` 就是单线");
}

#[test]
fn core_is_the_width_of_the_stroke_inside_a_doubled_one() {
    let fig = ok("draw line([0,0],[10,0], stroke='text', double=['bg',6]);");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.core, Some(6.0));
    for src in [
        "double=['none',6]",
        "double=['bg',-1]",
        "double=['bg','wide']",
    ] {
        let message = err(&format!("draw line([0,0],[10,0], {src});"));
        assert!(message.contains("`double`"), "{message}");
    }
}

#[test]
fn dash_and_double_keep_their_array_arguments() {
    let fig = ok(
        "draw line([0,0],[60,0], stroke='text', dash=[[3,2,4,1],-2], double=[[1,0,0,0.5],4]);",
    );
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("missing line")
    };
    assert_eq!(style.dash.as_ref().unwrap().parts(), &[3., 2., 4., 1.]);
    assert_eq!(style.dashphase, -2.);
    assert_eq!(style.core, Some(4.));
    assert_eq!(
        style.double,
        Some(helixlang::Rgba::with_alpha(1., 0., 0., 0.5))
    );

    let fig = ok("options(stroke='text', dash=['dashed',2], double=['bg',3], join=['miter',4]) as @pen;
        draw line([0,0],[60,0], style=@pen, dash=[3,2], double=[1,0,0,1], join='miter');");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("missing line")
    };
    assert_eq!(style.dash.as_ref().unwrap().parts(), &[3., 2.]);
    assert_eq!(style.dashphase, 0.);
    assert_eq!(style.core, None);
    assert_eq!(style.miterlimit, 10.);
    for bad in [
        "dash=4,2",
        "dash=['solid',1]",
        "dash=[[2,2],'off']",
        "dash=[[],2]",
        "double=[[1,0,0,1],-1]",
        "join=['bevel',2]",
        "join=['miter',0.9999999999]",
        "join=['miter',2,3]",
    ] {
        let src = format!("draw line([0,0],[20,0], {bad});");
        assert!(helixlang::compile(&src).is_err(), "{src}");
    }
}

/// Named dashes can take a phase without changing their lengths.
#[test]
fn a_named_dash_accepts_a_phase() {
    let fig = ok("draw line([0,0],[60,0], dash=['dashed',-1.5]);");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("missing line")
    };
    assert!(style.dash.is_some());
    assert_eq!(style.dashphase, -1.5);
}

#[test]
fn switching_to_a_solid_line_clears_an_inherited_dash_phase() {
    let fig = ok("draw line([0,0],[100,0], dash=[[20,10],5]) | with(dash='solid');");
    let style = fig.items[0].style().unwrap();
    assert!(style.dash.is_none());
    assert_eq!(style.dashphase, 0.);
}

/// `centers` gives the distance between strokes. Subtract the width for the core.
#[test]
fn centres_counts_between_the_two_lines() {
    let fig =
        ok("draw line([0,0],[10,0], stroke='text', width=2, double='bg', centers=6);");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.core, Some(4.0), "6 减线宽 2");
    // 不写时芯等于线宽，中心隔两个线宽。
    let fig = ok("draw line([0,0],[10,0], stroke='text', width=2, double='bg');");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.core, None);
    // 中心距不比线宽大就没有芯：报错，并说出减剩多少。
    let message =
        err("draw line([0,0],[10,0], stroke='text', width=4, double='bg', centers=3);");
    assert!(message.contains("must exceed the line width"), "{message}");
    let message =
        err("draw line([0,0],[10,0], stroke='text', width=4, double='bg', centers=4);");
    assert!(
        message.contains("must exceed the line width"),
        "等于线宽时芯厚为零：{message}"
    );
    // 两个说法同时出现是矛盾，不是后写的赢。
    let message = err(
        "draw line([0,0],[10,0], stroke='text', width=2, double=['bg',6], centers=6);",
    );
    assert!(message.contains("write only one"), "{message}");
    let message = err("draw line([0,0],[10,0], stroke='text', width=2, centers=6);");
    assert!(message.contains("requires `double`"), "{message}");
}

#[test]
fn explicit_zero_core_and_hidden_shafts_survive_style_resolution() {
    let fig = ok(r##"
        draw line([0,0],[100,0],double=['warm',0],width=3);
        draw line([0,10],[100,10],stroke="none",double="#ff1100",width=2,arrow="end");
    "##);
    assert_eq!(fig.items[0].style().unwrap().core, Some(0.));
    let Item::Line { pts, style, .. } = &fig.items[1] else {
        panic!("expected a line")
    };
    assert!(style.stroke.is_none());
    assert_eq!(style.arrow, helixlang::ir::Arrow::End);
    assert!(pts.last().unwrap().x < 100.);
}

#[test]
fn a_miter_join_sets_the_ceiling_on_a_spike() {
    let fig = ok("draw line([0,0],[10,0],[0,2], stroke='text', join=['miter',25]);");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.miterlimit, 25.0);
    // 只有 miter 会伸出尖来，别的接头没有可切的东西。
    let message =
        err("draw line([0,0],[10,0],[0,2], stroke='text', join=['round',25]);");
    assert!(message.contains("join"), "{message}");
    // SVG 的上限从 1 起，小于 1 的数在那边没有意思。
    let message =
        err("draw line([0,0],[10,0],[0,2], stroke='text', join=['miter',0.5]);");
    assert!(message.contains("join"), "{message}");
}

#[test]
fn fillrule_takes_two_words() {
    use helixlang::ir::FillRule;
    let fig = ok("draw line([0,0],[10,0],[0,5], fill='text', fillrule='evenodd');");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.fillrule, FillRule::EvenOdd);
    let message = err("draw line([0,0],[10,0],[0,5], fill='text', fillrule='odd');");
    assert!(message.contains("`fillrule`"), "{message}");
}

#[test]
fn dash_takes_a_pair() {
    let fig = ok("draw line([0,0],[10,0], stroke='text', dash=[4,2]);");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.dash.map(|d| d.parts().to_vec()), Some(vec![4.0, 2.0]));
}

#[test]
fn hex_colours_survive_the_round_trip() {
    let fig = ok("draw line([0,0],[10,0], stroke='#ff8000');");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.stroke.unwrap().hex(), "#ff8000");
}

#[test]
fn comments_do_not_eat_colours() {
    let fig = ok("// 注释\ndraw line([0,0],[10,0], stroke='#00ff00'); // 尾注释");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.stroke.unwrap().hex(), "#00ff00");
}

/// `alpha("gap",0.55)` applies opacity to a named palette color.
#[test]
fn a_named_ink_can_carry_its_opacity() {
    let fig = ok("draw line([0,0],[10,0], stroke=alpha('gap',0.55));");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    let ink = style.stroke.expect("线要有颜色");
    let gap = helixlang::palette::get("gap").expect("`gap` 是名字");
    assert_eq!(
        (ink.r, ink.g, ink.b),
        (gap.r, gap.g, gap.b),
        "`@` 只改不透明度，色相不动"
    );
    assert!((ink.a - 0.55).abs() < 1e-6, "不透明度要照写的来");
}

#[test]
fn an_opacity_outside_the_unit_interval_is_reported() {
    let message = err("draw line([0,0],[10,0], stroke=alpha('gap',1.2));");
    assert!(
        message.contains("opacity must be between 0 and 1"),
        "{message}"
    );
}

#[test]
fn text_is_anchored_on_its_baseline() {
    let fig = ok("draw text([100, 50],\"abc\", size=10, anchor='base_east');");
    assert!(
        fig.bounds.max.x <= 100.0 + 1e-3,
        "anchor=base_east 时右端不该越过 100"
    );
    assert!(fig.bounds.max.y > 50.0, "写字要往上长");
    assert!(fig.bounds.min.y < 50.0, "也要有一点下伸");
}

#[test]
fn a_formula_is_measured_by_the_engine() {
    let fig =
        ok("draw math([0, 0],\"F_{ST} = \\frac{Var(p)}{\\bar p \\bar q}\", size=20);");
    let Item::Math {
        metrics, anchor, ..
    } = &fig.items[0]
    else {
        panic!("第一个图元应该是公式");
    };
    assert_eq!(*anchor, Anchor::West);
    assert!(metrics.width > 20.0, "分式不可能比字号还窄");
    assert!(metrics.ascent > 10.0, "基线以上要有一截");
    assert!(metrics.descent > 0.0, "分母要到基线以下");
    assert!(fig.bounds.max.y > 10.0);
    assert!(fig.bounds.min.y < 0.0);
}

#[test]
fn the_box_does_not_accept_colour_or_size_commands() {
    let message = err("draw math([0, 0],\"\\color{red} x\");");
    assert!(message.contains("\\color"), "{message}");
    let message = err("draw math([0, 0],\"\\Huge x\");");
    assert!(message.contains("\\Huge"), "{message}");
    let message = err(r#"draw math([0, 0],"a \\\\ b");"#);
    assert!(message.contains("cannot contain line breaks"), "{message}");
}

#[test]
fn a_bad_formula_points_at_the_statement() {
    let message = err("draw math([0, 0],\"\\frac{1}\");");
    assert!(message.contains("Formula typesetting failed"), "{message}");
}

#[test]
fn a_open_line_has_no_fill() {
    let fig = ok("draw line([0,0],[10,0], stroke='text');");
    let Item::Line { style, closed, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert!(!closed);
    assert!(style.fill.is_none());
}

#[test]
fn bend_arcs_off_the_chord() {
    // 30°：两个控制点各在端点 0.3915 × 100 = 39.15 处、偏 30° 与 150°，所以
    // 抬到 39.15 × sin 30° ≈ 19.6，弧顶是它的四分之三 ≈ 14.7。
    let fig = ok("draw bend([0,0],[100,0], angle=30, stroke='text');");
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.y - 19.575).abs() < 0.01, "控制点抬到弦上方：{c1:?}");
    assert!((c2.y - 19.575).abs() < 0.01, "另一头一样高：{c2:?}");
    assert!(fig.bounds.max.y > 14.0, "弧顶约 14.7：{}", fig.bounds.max.y);
}

#[test]
fn a_bend_can_take_its_two_ends_one_at_a_time() {
    // `angle=45` expands to `angle=[45,135]`. TikZ's `bend left` sets the far
    // angle to 180° minus the first angle (`tikzlibrarytopaths.code.tex:36-39`).
    let same = ok("draw bend([0,0],[100,0], angle=45, stroke='text');");
    let split = ok("draw bend([0,0],[100,0], angle=[45,135], stroke='text');");
    let (Item::Curve { c1: a1, c2: a2, .. }, Item::Curve { c1: b1, c2: b2, .. }) =
        (&same.items[0], &split.items[0])
    else {
        panic!("两种写法都该变成一条三次曲线");
    };
    assert_eq!(
        (a1, a2),
        (b1, b2),
        "`angle=45` and `angle=[45,135]` should draw the same curve"
    );
}

#[test]
fn an_in_angle_on_the_far_side_makes_an_s() {
    // Moving the second control point below the chord produces an S curve.
    let arch = ok("draw bend([0,0],[100,0], angle=[45,135], stroke='text');");
    let s = ok("draw bend([0,0],[100,0], angle=[45,-135], stroke='text');");
    let (Item::Curve { c2: top, .. }, Item::Curve { c2: below, .. }) =
        (&arch.items[0], &s.items[0])
    else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!(top.y > 20.0, "弓形的控制点在弦上方：{top:?}");
    assert!(below.y < 0.0, "S 形的控制点在弦下方：{below:?}");
}

#[test]
fn looseness_scales_the_control_reach() {
    // PGF 的 `looseness` 只乘控制点离端点的距离（`pgfmanual-en-library-edges.tex:170`），
    // 不换方向：0.3915 × 100 × 2 = 78.3，抬起来是 78.3 × sin 45°。
    let fig =
        ok("draw bend([0,0],[100,0], angle=[45,135], looseness=2, stroke='text');");
    let Item::Curve { c1, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.x - 55.37).abs() < 0.05, "控制点在 45° 上：{c1:?}");
    assert!((c1.y - 55.37).abs() < 0.05, "控制点在 45° 上：{c1:?}");
}

/// The two factors adjust the arms independently (tikzlibrarytopaths.code.tex:62-64).
#[test]
fn each_end_can_be_loosened_on_its_own() {
    // base = 0.3915 × 100 = 39.15；out 乘 2 得 78.3，沿 45° 走。
    let fig =
        ok("draw bend([0,0],[100,0], angle=[45,135], looseness=[2,1], stroke='text');");
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.x - 55.37).abs() < 0.05, "起点那臂长了一倍：{c1:?}");
    assert!((c2.x - 72.32).abs() < 0.05, "终点那臂没动：{c2:?}");
    assert!((c2.y - 27.68).abs() < 0.05, "终点那臂没动：{c2:?}");

    let fig = ok(
        "draw bend([0,0],[100,0], angle=[45,135], looseness=[1,0.5], stroke='text');",
    );
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.x - 27.68).abs() < 0.05, "起点那臂没动：{c1:?}");
    assert!((c2.x - 86.16).abs() < 0.05, "终点那臂短了一半：{c2:?}");
}

/// A pair replaces both sides of a previous scalar.
#[test]
fn a_pair_replaces_shared_looseness() {
    let fig = ok(
        "draw bend([0,0],[100,0], angle=[45,135], looseness=2) | with(looseness=[2,1], stroke='text');",
    );
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.x - 55.37).abs() < 0.05, "起点仍是 2：{c1:?}");
    assert!((c2.x - 72.32).abs() < 0.05, "终点改回 1：{c2:?}");
}

/// `mindist` sets a lower bound after scaling the control distances.
#[test]
fn a_minimum_distance_lifts_both_reaches() {
    // base = 0.3915 × 10 = 3.915，乘 0.1 只有 0.39；下限 8 抬到 8。
    let fig = ok(
        "draw bend([0,0],[10,0], angle=[45,135], looseness=0.1, mindist=8, stroke='text');",
    );
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.x - 5.657).abs() < 0.05, "起点那臂抬到 8：{c1:?}");
    assert!((c2.x - 4.343).abs() < 0.05, "终点那臂也抬到 8：{c2:?}");
}

#[test]
fn a_bend_requires_numeric_angles_and_nonnegative_reach() {
    for bad in ["'a'", "[45]", "[45,60,90]", "[45,'bad']"] {
        let message = err(&format!("draw bend([0,0],[100,0], angle={bad});"));
        assert!(
            message.contains("`angle`") && message.contains("pair"),
            "{message}"
        );
    }
    let message = err("draw bend([0,0],[100,0], looseness=-1, stroke='text');");
    assert!(message.contains("cannot be negative"), "{message}");
    for bad in [
        "| with(looseness=[-1,1])",
        "| with(looseness=[1,-1])",
        "| with(mindist=-1)",
    ] {
        let message = err(&format!(
            "draw bend([0,0],[100,0]) {bad} | with(stroke='text');"
        ));
        assert!(message.contains("cannot be negative"), "{bad}：{message}");
    }
}

#[test]
fn a_real_key_in_the_wrong_statement_is_not_a_typo() {
    // `color` exists -- for text and math -- but a line takes `stroke`. Saying
    // "unknown key `color`, did you mean `color`?" was the hint pointing at the
    // word itself; the two cases have to be told apart.
    let diags = helixlang::compile("draw line([0, 0],[10, 10], color='accent');")
        .expect_err("color");
    let msg = &diags[0].msg;
    assert!(msg.contains("cannot be used on this statement"), "{msg}");
    assert!(!msg.contains("did you mean"), "{msg}");

    let diags = helixlang::compile("draw line([0, 0],[10, 10], strok='accent');")
        .expect_err("typo");
    let msg = &diags[0].msg;
    assert!(msg.contains("did you mean `stroke`"), "{msg}");
}

#[test]
fn every_accepted_key_is_a_real_key_not_a_typo() {
    // These keys are read by shapes (`node_in`, the shape-key loops, `grid`),
    // so they are real in the language. They drifted out of `KEY_NAMES`: on a
    // statement that does not take them they were reported as unknown keys,
    // some with a bogus neighbour (`shape`→`scale`, `align`→`valign`,
    // `face`→`name`). Every one must get the "real key, wrong
    // statement" message with no suggestion.
    for call in [
        "shape='diamond'",
        "borderrotate=30",
        "split='B'",
        "textwidth=10",
        "textheight=10",
        "textdepth=1",
        "align='left'",
        "cut='bold'",
        "face='serif'",
        "phase='corner'",
    ] {
        let src = format!("draw line([0,0],[10,10], {call});");
        let msg = err(&src);
        assert!(
            msg.contains("cannot be used on this statement"),
            "{src} → {msg}"
        );
        assert!(!msg.contains("Unknown key"), "{src} → {msg}");
        assert!(!msg.contains("did you mean"), "{src} → {msg}");
    }
}

#[test]
fn a_typo_of_a_late_key_still_gets_its_neighbour() {
    // The keys added to the table must also work as suggestion targets.
    let msg = err("draw line([0, 0],[10, 10], textwidht=1);");
    assert!(msg.contains("did you mean `textwidth`?"), "{msg}");
    let msg = err("draw line([0, 0],[10, 10], shap=1);");
    assert!(msg.contains("did you mean `shape`"), "{msg}");
}

#[test]
fn a_rect_in_a_turned_group_keeps_all_four_corners() {
    // The two corners written are *opposite* ones, so their min/max is not the
    // turned shape: a 28×28 square at 30° came out 10.25×38.25 — a rectangle
    // nobody drew, in both the SVG and the renderer.
    let fig = ok(
        "draw group(at=[0,0], rotate=30) { draw rect([-14,-14],[14,14], stroke='text'); }",
    );
    let Item::Line { pts, closed, .. } = &fig.items[0] else {
        panic!("转过的 rect 应该是一条闭合折线");
    };
    assert_eq!(pts.len(), 4);
    assert!(*closed, "四个角要收口");
    let width = fig.bounds.max.x - fig.bounds.min.x;
    let height = fig.bounds.max.y - fig.bounds.min.y;
    assert!(
        (width - height).abs() < 1e-3,
        "方块转过还是方的：{width}×{height}"
    );
    // The mitered outer square has side 29 before rotation.
    let expected = 29.0 * (30f32.to_radians().cos() + 30f32.to_radians().sin());
    assert!(
        (width - expected).abs() < 0.05,
        "外接盒应该是 {expected}：{width}"
    );
}

/// A turned rectangle may name its corners: `Xf::unapply` puts a world point
/// back in the statement's own frame, which is what the two coordinate
/// operators have been doing since `docs/DESIGN.md`. The box keeps the size its
/// corners describe, whatever the group did to them.
#[test]
fn a_turned_rect_reads_its_named_corners_in_its_own_frame() {
    let fig = ok(
        "draw group(at=[100, 50], rotate=30) { draw rect('a','b', stroke='text'); }
 draw point([0,0],'a');
draw point([40,20],'b');",
    );
    // Without `corner` a turned box is still one closed stroke: four corners,
    // no fill distinction, no `Item::Rect` (its min/max would describe a
    // different, smaller shape).
    let Some(Item::Line { pts, closed, .. }) = fig
        .items
        .iter()
        .find(|i| matches!(i, Item::Line { closed: true, .. }))
    else {
        panic!("转过的 rect 是一条闭合折线");
    };
    assert!(closed, "闭合");
    assert_eq!(pts.len(), 4, "四个角");
    // The box turns with the group, so its middle is still the middle of the
    // two named points: a world point fed through the frame a second time would
    // land somewhere else.
    let mid = P::new((pts[0].x + pts[2].x) / 2.0, (pts[0].y + pts[2].y) / 2.0);
    assert!(
        (mid.x - 20.0).abs() < 1e-3 && (mid.y - 10.0).abs() < 1e-3,
        "中间是两点的中点 (20, 10)：{mid:?}"
    );
    // And it is still a rectangle: the two diagonals are the same length.
    let dist = |a: P, b: P| ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
    let (d1, d2) = (dist(pts[0], pts[2]), dist(pts[1], pts[3]));
    assert!((d1 - d2).abs() < 1e-2, "矩形两条对角线一样长：{d1} vs {d2}");
}

/// The annular sector is the one shape whose box must **not** contain its
/// centre: a ring on the right of the origin starts at `inner`, not at 0. The
/// border makes the box half a line width wider on every side.
#[test]
fn a_wedges_box_holds_the_ring_and_not_the_hole() {
    let fig = ok("draw wedge([0, 0], r=[20,40], angle=[0,90]);");
    let b = fig.bounds;
    let pad = 0.5;
    assert!(
        (b.min.x - (0.0 - pad)).abs() < 0.05,
        "左边是中心线：{}",
        b.min.x
    );
    assert!((b.max.x - (40.0 + pad)).abs() < 0.05, "{}", b.max.x);
    assert!((b.max.y - (40.0 + pad)).abs() < 0.05, "{}", b.max.y);
}

#[test]
fn a_wedge_needs_both_radii_in_order() {
    let msg = err("draw wedge([0, 0], r=[40,20], angle=[0,90]);");
    assert!(msg.contains("inner radius"), "{msg}");
    let msg = err("draw wedge([0, 0], r=20);");
    assert!(msg.contains("requires `angle=[start,end]`"), "{msg}");
}

#[test]
fn wedge_limits_apply_to_both_directions_of_a_computed_span() {
    for sign in [1.0, -1.0] {
        let source = |span: f64| {
            format!(
                "{} as @s; draw wedge([0,0], r=[5,10], angle=[30,30+@s]);",
                sign * span
            )
        };
        for span in [0.5, 359.5] {
            ok(&source(span));
        }
        for span in [0.25, 359.75] {
            let message = err(&source(span));
            assert!(message.contains("absolute span"), "{message}");
            assert!(
                message.contains("0.5°") && message.contains("359.5°"),
                "{message}"
            );
        }
    }
}

/// One arc cannot close a ring, and a degenerate path is silently dropped by
/// the browser — so a full turn is refused at compile time instead.
#[test]
fn a_wedge_that_closes_on_itself_is_refused() {
    let msg = err("draw wedge([0, 0], r=[20,40], angle=[0,360]);");
    assert!(msg.contains("Combine two pieces for a full turn"), "{msg}");
    let msg = err("draw wedge([0, 0], r=[20,40], angle=[90,90]);");
    assert!(msg.contains("Combine two pieces for a full turn"), "{msg}");
}

/// One `A` cannot draw a full turn, let alone more: an arc whose ends coincide
/// is dropped whole by the browser (SVG 1.1 F.6.2). Refused at compile time,
/// with one sentence per overflow — `0 → 450` has nothing to do with a circle.
#[test]
fn an_arc_may_not_turn_a_full_circle_or_more() {
    for (src, want) in [
        ("draw arc([0, 0], r=10, angle=[0,360]);", "a full turn"),
        ("draw arc([0, 0], r=10, angle=[0,-360]);", "a full turn"),
        (
            "draw arc([0, 0], r=10, angle=[0,450]);",
            "less than a full turn",
        ),
        (
            "draw arc([0, 0], r=10, angle=[0,-450]);",
            "less than a full turn",
        ),
        (
            "draw wedge([0, 0], r=[20,40], angle=[0,450]);",
            "less than a full turn",
        ),
    ] {
        let message = err(src);
        assert!(message.contains(want), "{src} → {message}");
    }
    // Within one turn either sign is fine, and they are different arcs.
    ok("draw arc([0, 0], r=10, angle=[0,-90]);");
    ok("draw arc([0, 0], r=10, angle=[350,10]);");
}

/// `to − from` keeps its sign, and the sign is the direction: `0 → −90` is a
/// quarter turn the other way (PGF's `\pgfpatharc`, `pgfcorepathconstruct.code.tex:276`),
/// and `350 → 10` is 340° the long way round, not 20° across zero.
#[test]
fn an_arc_keeps_the_sign_of_its_turn() {
    let fig = ok("draw arc([0, 0], r=10, angle=[350,10]);");
    let Item::Arc { from, to, .. } = fig.items[0] else {
        panic!("一个弧");
    };
    assert_eq!((from, to), (350.0, 10.0));

    let fig = ok("draw arc([0, 0], r=10, angle=[0,-90]);");
    let Item::Arc { from, to, .. } = fig.items[0] else {
        panic!("一个弧");
    };
    assert_eq!((from, to), (0.0, -90.0));

    let fig = ok("draw wedge([0, 0], r=[20,40], angle=[90,0]);");
    let Item::Wedge { from, to, .. } = fig.items[0] else {
        panic!("一块扇形");
    };
    assert_eq!((from, to), (90.0, 0.0));
}

/// A layer is a cut in the drawing order, not a property of each item: the file
/// reads back to front, and `layers()` hands the caller the same three slices
/// at three depths.
#[test]
fn a_layer_cuts_the_drawing_where_the_file_says() {
    let fig = ok(
        "layer 0;\ndraw line([0, 0],[10, 0]);\ndraw rect([0, 0],[10, 4]);\nlayer 1;\ndraw line([0, 2],[10, 2]);\nlayer 2;\ndraw circle([2, 2],1);",
    );
    assert_eq!(fig.splits, vec![2, 3]);
    let layers = fig.layers();
    assert_eq!(layers.len(), 3);
    assert!(matches!(layers[0][1], Item::Rect { .. }));
    assert!(matches!(layers[1][0], Item::Line { .. }));
    assert!(matches!(layers[2][0], Item::Circle { .. }));
}

/// A file that never says `layer` is one stack, which is what every figure
/// written before the word existed is.
#[test]
fn a_figure_without_a_layer_is_one_stack() {
    let fig = ok("draw line([0, 0],[1, 0]);\ndraw line([0, 1],[1, 1]);");
    assert!(fig.splits.is_empty());
    assert_eq!(fig.layers().len(), 1);
    assert_eq!(fig.layers()[0].len(), 2);
}

#[test]
fn an_unsplit_empty_layer_can_describe_a_blank_page() {
    let fig = ok("layer 0;\npage options(bbox=[[0, 0],[120, 80]]);");
    assert!(fig.items.is_empty());
    assert_eq!(fig.layers().len(), 1);
    assert!(fig.layers()[0].is_empty());
}

/// Numbers go up by one: a gap would leave a slice of the stack nobody named,
/// and the caller's list of depths would no longer line up with the file.
#[test]
fn a_layer_that_skips_a_number_is_refused() {
    let d = diags("draw line([0, 0],[1, 0]);\nlayer 2;\ndraw circle([0, 0],1);");
    assert!(d[0].msg.contains("must increase by one"), "{}", d[0]);
    assert_eq!(d[0].line, 2, "报在 `layer` 这一句上");
}

/// A group is one stack inside one layer; cutting it would mean a group has two
/// depths, which a transform cannot express.
#[test]
fn a_layer_inside_a_group_is_refused() {
    let d = diags("draw group(at=[0, 0]) {\nlayer 1;\ndraw line([0, 0],[1, 0]);\n};");
    assert!(d[0].msg.contains("only allowed at top level"), "{}", d[0]);
    assert_eq!(d[0].line, 2, "报在 `layer` 这一句上，不是在组那一句");
}

/// An empty layer would be a depth the caller passes and nothing is drawn at,
/// which is a mistake in the file rather than a picture.
#[test]
fn an_empty_layer_is_refused() {
    let d =
        diags("draw line([0, 0],[1, 0]);\nlayer 1;\nlayer 2;\ndraw circle([0, 0],1);");
    assert!(d[0].msg.contains("has no items"), "{}", d[0]);
    assert_eq!(d[0].line, 3, "报在空的那一层之后的那句 `layer` 上");
}

#[test]
fn an_empty_final_layer_is_refused() {
    for tail in ["", "\ndraw point([2, 2],'p');"] {
        let d = diags(&format!("draw line([0, 0],[1, 0]);\nlayer 1;{tail}"));
        assert!(d[0].msg.contains("has no items"), "{}", d[0]);
        assert_eq!(d[0].line, 2, "报在开启空层的语句上");
    }
}

/// A name that is nowhere defined is a mistake in the statement that asks for
/// the point, so the message points there and not at the top of the file.
#[test]
fn a_missing_point_name_is_reported_on_its_own_line() {
    let d = diags("draw line([0, 0],[1, 0]);\ndraw line('a',[1, 1], stroke='text');");
    assert_eq!(d[0].line, 2, "{}", d[0]);
    assert!(d[0].msg.contains("No point named `a`"), "{}", d[0]);
}

/// The column counts characters, one per character, however long the token it
/// lands on: a word, a number and a string each used to advance the column by
/// one more than their length, so every diagnostic after them was off by the
/// number of tokens before it.
#[test]
fn a_column_counts_characters() {
    for src in [
        "draw rect([0,0],[10,10]) | bogus(1);",
        "draw circle([0,0],555) | bogus(1);",
        "draw text([0,0],\"abc\") | bogus(1);",
        "draw text([0,0],\"中文\") | bogus(1);",
        "draw point([0,0],'a');\ndraw point([1,1],'b') | bogus(2);",
    ] {
        let before = src.split_once("bogus").unwrap().0;
        let line = before.lines().count() as u32;
        let col = before.lines().last().unwrap().chars().count() as u32 + 1;
        let d = diags(src);
        assert_eq!((d[0].line, d[0].col), (line, col), "{src} → {}", d[0]);
    }
}

// ---------------------------------------------------------------- 算术

use helixlang::{Var, Vars, compile_with};

/// The rectangle receives the numeric result of the binding.
#[test]
fn a_binding_supplies_the_number_the_statement_writes() {
    let fig = ok("(100 - 20) / 2 as @bar;\ndraw rect([0, 0],[@bar, 10], fill='gap');");
    let Item::Rect { max, .. } = &fig.items[0] else {
        panic!("应该是一个矩形");
    };
    assert_eq!(max.x, 40.0);
}

/// Each iteration calculates its own row from a zero-based index.
#[test]
fn a_loop_binds_one_vertical_position_per_row() {
    let fig = ok("each range(0,3) as @i { 100 - @i * 30 as @row;
 draw rect([0, @row],[10, @row + 1], fill='gap'); }");
    let tops: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { min, .. } => Some(min.y),
            _ => None,
        })
        .collect();
    assert_eq!(tops, vec![100.0, 70.0, 40.0]);
}

/// 份数可以是调用方给的一个数——这是「十二行」写进文件的方式。
#[test]
fn the_number_of_copies_can_come_from_the_caller() {
    let mut vars = Vars::new();
    vars.insert("rows".to_string(), Var::Num(4.0));
    vars.insert(
        "names".to_string(),
        Var::Texts(
            ["L01", "L02", "L03", "L04"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        ),
    );
    let fig = compile_with(
        "each zip_strict(range(0,@rows),@names) as [@i,@label] { draw text([0,400-@i*20],@label, size=12, anchor='west'); }",
        &vars,
    )
    .expect("应该编译得过");
    assert_eq!(fig.items.len(), 4);
}

#[test]
fn an_empty_run_removes_only_the_statement_that_uses_it() {
    let mut vars = Vars::new();
    vars.insert("radii".to_string(), Var::Nums(Vec::new()));
    let fig = compile_with(
        "each @radii as @r { draw circle([0, 0],@r); }\ndraw circle([20, 0],5);",
        &vars,
    )
    .expect("空序列只应省略引用它的语句");
    assert_eq!(fig.items.len(), 1);
    assert!(matches!(fig.items[0], Item::Circle { r: 5.0, .. }));
}

/// The caller supplies one array. Its length controls the layout.
#[test]
fn a_count_is_the_length_of_the_run_it_names() {
    let mut vars = Vars::new();
    vars.insert("tops".to_string(), Var::Nums(vec![100.0, 70.0, 40.0]));
    let fig = compile_with(
        "count(@tops) as @n; each @tops as @top { @n * 10 as @row; draw rect([0, @row],[10, @row+1], fill='gap'); }",
        &vars,
    )
    .expect("应该编译得过");
    assert_eq!(fig.items.len(), 3, "三行，与那一列一样长");
    // All three rectangles start at count(@tops) * 10.
    let tops: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { min, .. } => Some(min.y),
            _ => None,
        })
        .collect();
    assert_eq!(tops, [30.; 3]);
}

/// 一列可以按其中一项重排，再一条条取回来——标签"由左到右"就是这件事。
#[test]
fn a_run_sorts_by_a_field_and_reads_back_row_by_row() {
    let mut vars = Vars::new();
    let row = |at: f64, name: &str| {
        let mut record = helixlang::Record::new();
        record.insert("at".to_string(), Var::Num(at));
        record.insert("name".to_string(), Var::Text(name.to_string()));
        record
    };
    vars.insert(
        "rows".to_string(),
        Var::Records(vec![row(2.0, "c"), row(1.0, "a"), row(1.0, "b")]),
    );
    let fig = compile_with(
        "sort_by(@rows, r => @r:at) as @ordered;
 item(@ordered, 0) as @first;
 item(@ordered, 1) as @second;
 item(@ordered, 2) as @third;
 draw text([0, 0],@first:name);
 draw text([0, 10],@second:name);
 draw text([0, 20],@third:name);",
        &vars,
    )
    .expect("应该编译得过");
    let names: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    // 并列的两条保持调用方给的次序（`a` 在 `b` 前）：排序是稳定的。
    assert_eq!(names, vec!["a", "b", "c"]);
}

/// Counting can be composed with arithmetic.
#[test]
fn a_count_can_be_part_of_an_expression() {
    let mut vars = Vars::new();
    vars.insert("tops".to_string(), Var::Nums(vec![100.0, 70.0, 40.0]));
    let fig =
        compile_with("count(@tops) + 1 as @n; draw text([0, 0],@n);", &vars).unwrap();
    assert_eq!(fig.number("n"), Some(4.));
}

/// Each input element contributes one output rectangle.
#[test]
fn the_number_of_copies_can_be_a_run_itself() {
    let mut vars = Vars::new();
    vars.insert("tops".to_string(), Var::Nums(vec![100.0, 70.0, 40.0]));
    let fig = compile_with(
        "each @tops as @top { @top+5 as @row; draw rect([0,@row],[10,@row+1], fill='gap'); }",
        &vars,
    )
    .expect("应该编译得过");
    let bottoms: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { max, .. } => Some(max.y),
            _ => None,
        })
        .collect();
    assert_eq!(bottoms, vec![106.0, 76.0, 46.0]);
}

/// 一页自己算出来的数能读回来：图有多高、带从哪儿起，是版面的决定，
/// 伸手去掏它的人（命中测试）不该另抄一份。
#[test]
fn a_compiled_figure_hands_back_the_numbers_it_defined() {
    let mut vars = Vars::new();
    vars.insert("radius".to_string(), Var::Num(200.0));
    let fig = compile_with(
        "0.100 * @radius as @inner;
0.245 * @radius as @outer;
 map(range(0,4), i => (@i+1)*10) as @rows;
 draw circle([0, 0],@outer, fill='gap');",
        &vars,
    )
    .expect("应该编译得过");
    assert_eq!(fig.number("inner"), Some(20.0));
    assert_eq!(fig.number("outer"), Some(49.0));
    // 一摞数不是「一个数」，字也不是：问不到就得说没有。
    assert_eq!(fig.number("rows"), None, "a run is not a number");
    assert_eq!(fig.number("radius"), None, "the bag is not the page's");
    assert_eq!(fig.number("nothing"), None);
}

/// One-based indexing is explicit and the loop variable is local.
#[test]
fn one_based_row_numbers_use_an_explicit_offset() {
    let fig = ok(
        "each range(0,3) as @i { @i+1 as @n; draw rect([0,@n],[1,@n+100], fill='gap'); }",
    );
    let bottoms: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { max, .. } => Some(max.y),
            _ => None,
        })
        .collect();
    assert_eq!(bottoms, vec![101.0, 102.0, 103.0]);
    assert!(err("draw circle([@i,0],1);").contains("@i"));
    let fig = ok("1 as @i; draw circle([@i, 0],1);");
    let Item::Circle { center, .. } = &fig.items[0] else {
        panic!("应该是一个圆");
    };
    assert!((center.x - 1.0).abs() < 1e-4, "{center:?}");
}

/// `anchor="west"` puts the left edge of the line box at its vertical midpoint.
#[test]
fn a_compass_anchor_places_a_line_by_its_edge() {
    let fig = ok("draw text([0, 0],\"x\", size=10, anchor='west');");
    let Item::Text { pos, .. } = &fig.items[0] else {
        panic!("应该是一段文字");
    };
    let want = -(helixlang::font::ascent() - helixlang::font::descent()) * 0.5 * 10.0;
    assert!((pos.y - want).abs() < 1e-4, "{} vs {want}", pos.y);
}

/// 没写 `anchor` 就还是基线、贴左：老图一个像素都不动。
#[test]
fn text_still_lands_on_its_baseline_by_default() {
    let fig = ok("draw text([0, 0],\"x\", size=10);");
    let Item::Text { pos, .. } = &fig.items[0] else {
        panic!("应该是一段文字");
    };
    assert_eq!(pos.y, 0.0);
    assert!(
        err("draw text([0, 0],\"x\", anchor='middle');")
            .contains("Unknown text anchor `middle`")
    );
}

/// `rotate` turns the text about the center of its box and changes the extents.
#[test]
fn a_turned_run_turns_in_place() {
    let flat = ok("draw text([0, 0],\"abc\", size=10, face='mono', anchor='center');");
    let up = ok(
        "draw text([0, 0],\"abc\", size=10, face='mono', anchor='center', rotate=90);",
    );
    let centre = |fig: &helixlang::Figure| {
        P::new(
            (fig.bounds.min.x + fig.bounds.max.x) * 0.5,
            (fig.bounds.min.y + fig.bounds.max.y) * 0.5,
        )
    };
    let (a, b) = (centre(&flat), centre(&up));
    assert!(
        (a.x - b.x).abs() < 1e-3 && (a.y - b.y).abs() < 1e-3,
        "中点不动"
    );
    // 三个字母、字号 10：横着是 18 宽 12 高，竖起来正好换过来。
    let size = |fig: &helixlang::Figure| {
        (
            fig.bounds.max.x - fig.bounds.min.x,
            fig.bounds.max.y - fig.bounds.min.y,
        )
    };
    let (fw, fh) = size(&flat);
    let (uw, uh) = size(&up);
    assert!((uw - fh).abs() < 1e-3, "{uw} vs {fh}");
    assert!((uh - fw).abs() < 1e-3, "{uh} vs {fw}");
}

/// 转向（含组转过来的）写进 IR；不写就是零，老图一个像素都不动。
#[test]
fn the_turn_is_carried_into_the_ir_and_composes_with_a_group() {
    let fig = ok("draw text([0, 0],\"x\", rotate=30);\ndraw text([0, 20],\"x\");");
    let turns: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { rotate, .. } => Some(*rotate),
            _ => None,
        })
        .collect();
    assert_eq!(turns, vec![30.0, 0.0]);
    let grouped =
        ok("draw group(rotate=30) {\n  draw text([0, 0],\"x\", rotate=10);\n}");
    let Item::Text { rotate, .. } = &grouped.items[0] else {
        panic!("应该是一段文字");
    };
    assert!((rotate - 40.0).abs() < 1e-4, "{rotate}");
}

/// 文字没有透明度：这个键会被当成样式收下，然后丢掉——句子编得出来，画面
/// 不动，作者对着一条本该消失的行看。淡写在颜色上，不出现就交空串。
#[test]
fn a_run_has_no_opacity() {
    let message = err("draw text([0, 0],\"x\", opacity=0);");
    assert!(message.contains("opacity"), "{message}");
    // 颜色上的 alpha 还是可以的：那是同一件事说得出的那个写法。
    ok("draw text([0, 0],\"x\", color=alpha('text_dim',0.4));");
    // 从样式继承来的也一样：解析器看不见它，编译这一遍要拦下。
    let message =
        err("options(opacity=0.4) as @dim; draw text([0, 0],\"x\", style=@dim);");
    assert!(message.contains("opacity"), "{message}");
    // 公式也没有这个键：它同样会收下一个不读的样式。
    let message = err("draw math([0, 0],\"x\", opacity=0.5);");
    assert!(message.contains("opacity"), "{message}");
}

/// 只属于文字的键，写在别处要报错；`rotate` 是其中之一。
#[test]
fn a_turn_is_not_a_key_of_a_line() {
    let message = err("draw line([0,0],[10,0], rotate=30);");
    assert!(message.contains("rotate"), "{message}");
}

/// 文字槽也收数：几位小数、补几位、前面加什么，都由这一句说，调用方不必先把它拼成字。
#[test]
fn a_text_slot_prints_a_number_the_way_the_statement_says() {
    let fig = ok("draw text([0, 0],0.083333, decimals=2);
 draw text([0, 10],1, decimals=0, pad=2, prefix=\"L\");
 draw text([0, 20],0.4, decimals=2, prefix=\"+\");
 draw text([0, 30],12);");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    // 不写 `decimals` 就是两位，和句子里 `{name}` 的默认一致。
    assert_eq!(printed, vec!["0.08", "L01", "+0.4", "12.0"]);
}

/// 五种印法是语言自己的格式化规则：同样的数印同样的字，画面才不会动。
#[test]
fn a_text_slot_prints_a_quantity_the_way_the_library_prints_it() {
    let fig = ok("draw text([0, 0],0.05, format='p');
 draw text([0, 10],0.00002, format='p');
 draw text([0, 20],0.003361, format='sci');
 draw text([0, 30],0.00000112, format='sci');
 draw text([0, 40],{-0.003361}, format='sci');
 draw text([0, 50],{-0.00000112}, format='sci');
 draw text([0, 60],1234567, format='si');
 draw text([0, 70],1500, format='si');
 draw text([0, 80],1500000000000, format='bases');
 draw text([0, 90],2000000000, format='bases');
 draw text([0, 100],{-1234567}, format='si');
 draw text([0, 110],{-1500000000000}, format='bases');
 draw text([0, 120],1e30, format='bases');
 draw text([0, 130],6, format='plain');
 draw text([0, 140],32.5, format='plain');
 draw text([0, 150],0, format='plain');");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    // 科学计数、SI 与碱基单位格式都保留负号；其它规则见各项样例。
    assert_eq!(
        printed,
        vec![
            "0.05",
            "2e-5",
            "0.00336",
            "1.1e-6",
            "-0.00336",
            "-1.1e-6",
            "1.2M",
            "2k",
            "1.5 Tb",
            "2 Gb",
            "-1.2M",
            "-1.5 Tb",
            "1000000000000000000 Tb",
            "6",
            "32.5",
            "0"
        ]
    );
}

/// A number format sets its own precision. Reject a conflicting `decimals`
/// and identify unknown formats.
#[test]
fn a_format_is_chosen_not_guessed() {
    let clash = err("draw text([0, 0],0.05, format='p', decimals=2);");
    assert!(clash.contains("decimals"), "{clash}");
    let unknown = err("draw text([0, 0],0.05, format='percent');");
    assert!(unknown.contains("No format named"), "{unknown}");
}

/// A weighted score needs four places for 1/16, while integer scores should
/// print without a trailing decimal point.
#[test]
fn a_sum_keeps_its_four_places_and_drops_a_whole_one() {
    let fig = ok("draw text([0, 0],0.0625, format='num');
 draw text([0, 10],{-1}, format='num');
 draw text([0, 20],0, format='num');
 draw text([0, 30],0.5, format='num');
 draw text([0, 40],{-0.1875}, format='num');
 draw text([0, 50],{-0.000001}, format='num');");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    // 最后一项落在四位以内就是 `-0`，读成 `0`——与 `p` 的边界同一个。
    assert_eq!(printed, vec!["0.0625", "-1", "0", "0.5", "-0.1875", "0"]);
}

/// 差额的写法：三位、符号常在。`0.25` 是 `+0.250`，`0` 是 `+0.000`——这个数
/// "往哪边差"是它的一半意思，所以正号不是装饰。
#[test]
fn a_diff_keeps_its_sign() {
    let fig = ok("draw text([0, 0],0.25, format='signed');
 draw text([0, 10],{-0.18}, format='signed');
 draw text([0, 20],0, format='signed');
 draw text([0, 30],0.6432, format='signed');");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(printed, vec!["+0.250", "-0.180", "+0.000", "+0.643"]);
}

/// 一个计数之差：整数、正号常在，零也带号。
///
/// 与 `signed` 分开是因为它们不是同一类数：份额要三位小数（`+0.250`），
/// 计数没有小数位可留，`signed` 会把 `+1` 印成 `+1.000`。
#[test]
fn a_tally_keeps_its_sign_and_no_places() {
    let fig = ok("draw text([0, 0],1, format='tally');
 draw text([0, 10],{-2}, format='tally');
 draw text([0, 20],0, format='tally');
 draw text([0, 30],2.4, format='tally');
 draw text([0, 40],1267650600228229401496703205376.0, format='tally');
 draw text([0, 50],{-1267650600228229401496703205376.0}, format='tally');");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        printed,
        vec![
            "+1",
            "-2",
            "+0",
            "+2",
            "+1267650600228229401496703205376",
            "-1267650600228229401496703205376"
        ]
    );
}

/// `decimals=2` prints 0.4 as `0.4`. `fixed=2` prints `0.40` for aligned columns.
#[test]
fn a_dial_keeps_its_places_and_a_quantity_drops_them() {
    let fig = ok("draw text([0, 0],0.4, decimals=2);
 draw text([0, 10],0.4, fixed=2);
 draw text([0, 20],1, fixed=2);
 draw text([0, 30],0.4567, fixed=2);
 draw text([0, 40],12, fixed=0);");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(printed, vec!["0.4", "0.40", "1.00", "0.46", "12"]);
}

/// 宽度与表盘也是同一件事的两个说法：都定小数位，一起写就说不清听谁的。
#[test]
fn a_width_is_a_dial_and_not_a_quantity() {
    let clash = err("draw text([0, 0],0.05, fixed=2, decimals=2);");
    assert!(clash.contains("fixed"), "{clash}");
    let with_form = err("draw text([0, 0],0.05, format='p', fixed=2);");
    assert!(with_form.contains("fixed"), "{with_form}");
}

// Numeric formatting keeps the existing conversion rules, checking limits first.
#[test]
fn numeric_format_places_have_limits_and_truncate() {
    let fig = ok("draw text([0,0],1.234, fixed=-2); draw text([0,20],1.234, decimals=1.9);
        draw text([0,40],1, pad=2.9, decimals=0); draw text([0,60],1, pad=-2, decimals=0);
        draw text([0,80],1.234, decimals=-1); draw text([0,100],1.234, fixed=1.9);");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(printed, vec!["1", "1.2", "01", "1", "1", "1.2"]);
    for (key, limit) in [("decimals", 20), ("fixed", 20), ("pad", 32)] {
        ok(&format!("draw text([0,0],1, {key}={limit});"));
        let message = err(&format!("draw text([0,0],1, {key}={limit}.1);"));
        assert!(
            message.contains(key) && message.contains("allows at most"),
            "{message}"
        );
    }
}

/// 一条 p 值轴、一条期望次数轴、一条深度轴都按十进位等距：位置要 `log10` 才成比例。
#[test]
fn logarithms_and_exponents_are_part_of_the_arithmetic() {
    let fig = ok("draw text([0, 0],log10(1000), decimals=0);
 draw text([0, 10],log10(0.001), decimals=0);
 draw text([0, 20],ln(exp(2)), decimals=0);
 draw text([0, 30],exp(0), decimals=0);");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(printed, vec!["3", "-3", "2", "1"]);
    // These values are representable in expressions and invalid in geometry.
    for call in ["ln(0)", "log10(-1)", "exp(1000)"] {
        assert!(err(&format!("draw point([{call},0],'p');")).contains("finite"));
    }
}

/// 一串数里有的行还是空：`""` 照旧，`decimals`/`prefix` 不会漏给编译器。
#[test]
fn a_text_slot_takes_a_string_and_consumes_the_number_keys() {
    let fig = ok("draw text([0, 0],\"\", decimals=2, prefix=\"+\");");
    let Item::Text { text, .. } = &fig.items[0] else {
        panic!("应该是一段文字");
    };
    assert_eq!(text, "");
}

/// 既没字也没数：说清楚这一句该写成什么。
#[test]
fn a_text_slot_needs_something_to_print() {
    let msg = err("draw text([0, 0], size=10);");
    assert!(msg.contains("Expected text, got list"), "{msg}");
    let both = err("draw text([0, 0],\"a\",1, decimals=0);");
    assert!(both.contains("Arity") && both.contains("text"), "{both}");
}

/// A binding occupies its original line in source diagnostics.
#[test]
fn a_definition_keeps_the_lines_under_it_where_they_were() {
    let msg = err("1 as @a;\n2 as @b;\n3 as @c;\ndraw circle([0, 0],1) | missing(1);");
    assert!(msg.starts_with("4:"), "{msg}");
}

/// 名字只在这一张图里，错了要说清楚错在哪个名字。
#[test]
fn a_definition_is_checked_when_it_is_written() {
    assert!(err("@nope + 1 as @a;").contains("nope"));
    assert_eq!(ok("1 as @a; @a + 1 as @a;").number("a"), Some(2.));
    assert_eq!(ok("1 as @i;").number("i"), Some(1.));
    assert!(compile("1 as ;").is_err());
    assert!(ok("1 / 0 as @a;").number("a").unwrap().is_infinite());
    assert!(compile("let a = 1 for -1;").is_err());
}

/// Array multiplication requires an explicit map.
#[test]
fn an_expression_takes_one_number_and_not_a_column() {
    let mut vars = Vars::new();
    vars.insert("run".to_string(), Var::Nums(vec![1.0, 2.0]));
    let msg = match compile_with("@run * 2 as @a;", &vars) {
        Ok(_) => panic!("应该报错"),
        Err(diags) => diags.iter().map(|d| d.to_string()).collect::<String>(),
    };
    assert!(msg.contains("Type"), "{msg}");
}

/// The flat colour a shape was filled with. A shade has two ends and no single
/// colour, so it answers `None`; these tests are about which ink a name picked,
/// not about shading.
fn ink(p: Option<helixlang::Paint>) -> Option<helixlang::Rgba> {
    match p {
        Some(helixlang::Paint::Solid(c)) => Some(c),
        _ => None,
    }
}

/// A conditional can select a palette name.
#[test]
fn a_value_can_be_chosen_between_two_names() {
    let fig = ok("draw rect([0, 0],[10, 10], fill=if(1 < 2, 'accent', 'gap'));");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    assert_eq!(
        ink(style.fill),
        Some(helixlang::palette::get("accent").expect("a colour"))
    );

    let fig = ok("draw rect([0, 0],[10, 10], fill=if(2 < 1, 'accent', 'gap'));");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    assert_eq!(
        ink(style.fill),
        Some(helixlang::palette::get("gap").expect("a colour"))
    );
}

/// The selected color depends on the current row.
#[test]
fn a_chosen_arm_is_spelled_like_any_other_name() {
    let mut vars = helixlang::Vars::new();
    vars.insert(
        "rows".to_string(),
        helixlang::Var::Records(vec![
            [("n".to_string(), helixlang::Var::Num(1.0))]
                .into_iter()
                .collect(),
            [("n".to_string(), helixlang::Var::Num(0.0))]
                .into_iter()
                .collect(),
        ]),
    );
    let figure = match helixlang::compile_with(
        "each @rows as @row { draw rect([0,0],[10,10], fill=if(@row:n > 0.5, 'accent', 'gap')); }",
        &vars,
    ) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    let fills: Vec<String> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { style, .. } => ink(style.fill).map(|c| format!("{c:?}")),
            _ => None,
        })
        .collect();
    assert_eq!(fills.len(), 2, "one rect per row");
    assert_ne!(fills[0], fills[1], "the two rows take two colours");
}

/// A conditional can be nested inside another one.
#[test]
fn a_conditional_can_be_a_branch_of_another() {
    let fig =
        ok("draw rect([0, 0],[10, 10], fill=if(1, if(0, 'warm', 'match'), 'miss'));");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    assert_eq!(
        ink(style.fill),
        Some(helixlang::palette::get("match").expect("a colour"))
    );
}

/// Arity is checked in calls. Quoted text remains literal.
#[test]
fn a_conditional_checks_the_arity() {
    let message =
        err("draw rect([0, 0],[10, 10], fill=if(1, 'accent', 'gap', 'extra'));");
    assert!(message.contains("Arity"), "{message}");
    // The former spelling is legal in a text literal.
    let fig = ok("draw text([0, 0],\"pick( 1, accent )\", size=12, color='text');");
    let Item::Text { text, .. } = &fig.items[0] else {
        panic!("第一个图元应该是字");
    };
    assert_eq!(text, "pick( 1, accent )");
}

/// The selected color carries its own opacity.
#[test]
fn a_conditional_can_select_a_translucent_color() {
    let figure =
        ok("draw rect([0, 0],[10, 10], fill=if(0, 'warm', alpha('accent',0.45)));");
    let Item::Rect { style, .. } = &figure.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    let fill = ink(style.fill).expect("a colour");
    assert!((fill.a - 0.45).abs() < 0.01, "{fill:?}");
}

/// 两个颜色按量调成一个：`mix( 甲, 乙, 量 )`。
///
/// sRGB 四通道线性插值，量夹在 0..1，出来是 `#rrggbbaa`。这是"一个颜色弱
/// 一点"的唯一写法。
#[test]
fn a_colour_can_be_mixed_from_two() {
    let fig = ok("draw rect([0, 0],[10, 10], fill=mix( 'bg', 'accent', 0.5 ));");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    let bg = helixlang::palette::get("bg").expect("a colour");
    let accent = helixlang::palette::get("accent").expect("a colour");
    // 混出来的颜色写成 `#rrggbbaa`，所以它回来时是八个位一通道的那个数——
    // 这是搬图唯一有损的一步，差不超过一档。
    let near = |got: f32, want: f32| (got - want).abs() <= 1.0 / 255.0;
    let half = ink(style.fill).expect("a colour");
    assert!(near(half.r, (bg.r + accent.r) / 2.0), "{}", half.r);
    assert!(near(half.g, (bg.g + accent.g) / 2.0), "{}", half.g);
    assert!(near(half.b, (bg.b + accent.b) / 2.0), "{}", half.b);
    assert_eq!(half.a, 1.0);
}

/// `red!20` 与白按二八混，是同一个数：xcolor 在 RGB 里给 `(1, 0.8, 0.8)`。
///
/// 这是 `docs/HELIXLANG.md` §2.3 那句"要混色就用 `mix`"的可执行版本：手册那两个
/// `\fill[color=red!20]` / `\fill[red!20]` 的例子（`pgfmanual-en-tikz-actions.tex:110`、
/// `:116`）这样写出来就是同一个圆、同一个色，所以账里算能画。
#[test]
fn a_mix_spells_xcolors_red_at_twenty() {
    let fig = ok(
        "draw circle([0, 0],10, fill=mix( '#ffffff', '#ff0000', 0.2 ), stroke='none');",
    );
    let Item::Circle { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是圆");
    };
    let ink = ink(style.fill).expect("a colour");
    assert_eq!(ink.hex(), "#ffcccc");
}

/// 量夹在 0..1：`mix(a, b, 2)` 就是 `b`，不是把两个通道推到界外。
#[test]
fn a_mix_amount_is_clamped() {
    let figure = |amount: &str| {
        let src =
            format!("draw rect([0, 0],[10, 10], fill=mix( 'bg', 'accent', {amount} ));");
        match compile(&src) {
            Ok(figure) => match &figure.items[0] {
                Item::Rect { style, .. } => style.fill,
                _ => panic!("第一个图元应该是矩形"),
            },
            Err(diags) => panic!("{diags:?}"),
        }
    };
    assert_eq!(figure("2"), figure("1"));
    assert_eq!(figure("-1"), figure("0"));
}

/// 两臂与量都照常过一遍替换：一条按行取色的语句不必先摊成三列。
#[test]
fn a_mix_takes_its_amount_from_the_bag() {
    let mut vars = helixlang::Vars::new();
    vars.insert(
        "rows".to_string(),
        helixlang::Var::Records(vec![
            [("t".to_string(), helixlang::Var::Num(0.0))]
                .into_iter()
                .collect(),
            [("t".to_string(), helixlang::Var::Num(1.0))]
                .into_iter()
                .collect(),
        ]),
    );
    let figure = match helixlang::compile_with(
        "each @rows as @row { draw rect([0,0],[10,10], fill=mix('bg', 'accent', @row:t)); }",
        &vars,
    ) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    let fills: Vec<helixlang::Rgba> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { style, .. } => ink(style.fill),
            _ => None,
        })
        .collect();
    assert_eq!(fills.len(), 2);
    // 两端就是两个本色，但都过了 `#rrggbbaa` 那一道（一档之内）。
    let near = |got: helixlang::Rgba, want: helixlang::Rgba| {
        (got.r - want.r).abs() <= 1.0 / 255.0
            && (got.g - want.g).abs() <= 1.0 / 255.0
            && (got.b - want.b).abs() <= 1.0 / 255.0
    };
    assert!(near(
        fills[0],
        helixlang::palette::get("bg").expect("a colour")
    ));
    assert!(near(
        fills[1],
        helixlang::palette::get("accent").expect("a colour")
    ));
}

/// 写错一个颜色名要说清楚是甲色还是乙色，缺参数也要说。
#[test]
fn a_mix_says_which_ink_it_cannot_read() {
    let message = err("draw rect([0, 0],[10, 10], fill=mix( 'bg', 'acent', 0.5 ));");
    assert!(message.contains("second color"), "{message}");
    assert!(message.contains("accent"), "{message}");
    let message = err("draw rect([0, 0],[10, 10], fill=mix( 'bg', 'accent' ));");
    assert!(
        message.contains("Arity") && message.contains("mix"),
        "{message}"
    );
}

/// 零号字就是不画：`net` 用 `width()` 量出名字比条宽，把字号乘成 0。
#[test]
fn a_zero_size_text_is_not_written() {
    let fig = ok(
        "0 as @wide;\ndraw text([0, 0],\"A1 860\", size=15 * @wide);\ndraw rect([0, 0],[10, 10], fill='accent');",
    );
    assert_eq!(fig.items.len(), 1, "零号字不留在 IR 里");
    let svg = helixlang::svg::to_svg(&fig);
    assert!(!svg.contains("<text"), "{svg}");
    assert!(svg.contains("<rect"), "别的照写：{svg}");

    let fig = ok("1 as @wide;\ndraw text([0, 0],\"A1 860\", size=15 * @wide);");
    assert!(helixlang::svg::to_svg(&fig).contains("font-size=\"15\""));
}

// ---- 坐标代数 ----

/// Draw from the origin to the supplied expression.
fn ends_at(inside: &str) -> (f32, f32) {
    let fig = ok(&format!("draw line([0,0],{inside}, stroke='text');"));
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    (pts[1].x, pts[1].y)
}

fn near(got: (f32, f32), want: (f32, f32)) {
    assert!(
        (got.0 - want.0).abs() < 1e-3 && (got.1 - want.1).abs() < 1e-3,
        "{got:?} != {want:?}"
    );
}

/// Reversing the arguments swaps the borrowed axes.
#[test]
fn a_coordinate_borrows_one_axis_from_each_side() {
    near(ends_at("xy([2,1],[3,4])"), (2.0, 4.0));
    near(ends_at("xy([3,4],[2,1])"), (3.0, 1.0));
}

#[test]
fn a_coordinate_can_be_shifted_by_a_literal_pair() {
    near(ends_at("offset([10,20],[0,6])"), (10.0, 26.0));
    near(ends_at("offset([10,20],[-4,-3])"), (6.0, 17.0));
}

/// Linear interpolation also extends past the two endpoints.
#[test]
fn partway_walks_a_segment_and_its_extension() {
    near(ends_at("lerp([0,0],[10,4],0.5)"), (5.0, 2.0));
    near(ends_at("lerp([0,0],[10,4],-1)"), (-10.0, -4.0));
    near(ends_at("lerp([0,0],[10,4],2)"), (20.0, 8.0));
}

/// Each call consumes the preceding result.
#[test]
fn coordinates_compose_inside_out() {
    near(ends_at("xy(xy([60,70],[0,0]),[10,40])"), (60.0, 40.0));
    near(ends_at("offset(xy([10,40],[0,0]),[5,5])"), (15.0, 5.0));
}

/// `xy` combines coordinates in the local frame before the group transform.
#[test]
fn operators_work_in_the_frame_of_the_group() {
    let fig = ok(
        "draw group(at=[100, 100], rotate=90) { draw point([0, 0],'o'); draw point([10, 0],'p'); draw line([0,0],xy('p','o'), stroke='text'); }",
    );
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    // 局部 (10, 0) 转 90° 是 (0, 10)，再平移到 (100, 110)。
    near((pts[1].x, pts[1].y), (100.0, 110.0));
}

#[test]
fn a_broken_coordinate_says_what_the_operator_wanted() {
    assert!(err("draw line(xy(3,'a'),[1,1]);").contains("Expected a point"));
    assert!(err("draw line([0,0],lerp([1,1],0.5));").contains("Arity"));
    ok("draw line([0,0],[10, 20 + 6]);");
    assert!(err("draw line([0,0],[10, 20 +]);").contains("syntax"));
    assert!(err("draw line([0,0],xy([1,2],|));").contains("Syntax"));
}

/// A nested coordinate can supply either axis.
#[test]
fn either_axis_can_come_from_another_call() {
    near(ends_at("xy(xy([3,4],[5,6]),[1,2])"), (3., 2.));
    near(ends_at("xy([1,2],xy([3,4],[5,6]))"), (1., 6.));
}

/// `text` and `math` take a single place, not a step from a previous point;
/// the relative form is refused with the same diagnostic as other shapes.
#[test]
fn a_text_or_math_position_refuses_a_relative_step() {
    for source in [
        "draw text(relative([10, 10]),\"hi\");",
        "draw math(advance([10, 10]),\"x\");",
    ] {
        let message = err(source);
        assert!(
            message.contains("A path step cannot be used as an absolute point"),
            "{source}: {message}"
        );
    }
}

// ---- 形状锚点 ----

/// 一个盒子的九个方位：四边中点是边的中点，不是包住它的盒子的角。
#[test]
fn a_rect_has_nine_anchors() {
    let fig = ok("draw rect([0, 40],[100, 0], name='b');
 draw line(anchor('b','north'),anchor('b','south'), stroke='text');
 draw line(anchor('b','west'),anchor('b','east'), stroke='text');
 draw line(anchor('b','center'),anchor('b','north_east'), stroke='text');");
    let lines: Vec<(P, P)> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, .. } => Some((pts[0], pts[1])),
            _ => None,
        })
        .collect();
    assert_eq!(lines[0], (P::new(50.0, 40.0), P::new(50.0, 0.0)));
    assert_eq!(lines[1], (P::new(0.0, 20.0), P::new(100.0, 20.0)));
    assert_eq!(lines[2], (P::new(50.0, 20.0), P::new(100.0, 40.0)));
}

/// Named circle anchors lie on its rim. The name alone gives its center here.
#[test]
fn a_circle_puts_its_anchors_on_the_rim() {
    let fig = ok(
        "draw circle([10, 10],5, name='c');\ndraw line(anchor('c','north'),anchor('c','east'), stroke='text');",
    );
    let Item::Line { pts, .. } = &fig.items[1] else {
        panic!("第二个图元应该是线");
    };
    assert_eq!(pts[0], P::new(10.0, 15.0));
    assert_eq!(pts[1], P::new(15.0, 10.0));
    assert_eq!(fig.names["c"].at(), P::new(10.0, 10.0), "裸名字是圆心");
}

/// 转过 90° 的组里，方位是形状**自己的**方位：它跟着盒子一起转。
#[test]
fn a_turned_shape_turns_its_anchors() {
    let fig = ok(
        "draw group(at=[0, 0], rotate=90) { draw rect([0, 0],[100, 40], name='b'); }
 draw line(anchor('b','north'),anchor('b','center'), stroke='text');",
    );
    let Item::Line { pts, .. } = &fig.items[1] else {
        panic!("第二个图元应该是线");
    };
    near((pts[0].x, pts[0].y), (-40.0, 50.0));
    near((pts[1].x, pts[1].y), (-20.0, 50.0));
}

#[test]
fn a_shape_has_anchors_but_no_length_to_walk() {
    assert!(
        err("draw rect([0,0],[10,10], name='b'); draw line(on_path('b',0.5),[0,0]);")
            .contains("has anchors but no endpoints or path parameter")
    );
    assert!(
        err("draw point([0,0],'p'); draw line(anchor('p','west'),[0,0]);")
            .contains("is a point")
    );
    let message = err(
        "draw rect([0,0],[10,10], name='b'); draw line(anchor('b','middle'),[0,0]);",
    );
    assert!(message.contains("available anchors are"), "{message}");
    assert!(message.contains("north"), "要给出方位表：{message}");
}

/// 一个名字只对应一个地方：重名在第二个上就报。
#[test]
fn a_name_belongs_to_one_place() {
    let message = err("draw point([0,0],'b'); draw rect([0, 0],[10, 10], name='b');");
    assert!(message.contains("is already taken"), "{message}");
    assert!(message.contains("on line 1"), "{message}");
}

fn line_points(src: &str) -> Vec<P> {
    let fig = ok(src);
    match &fig.items[0] {
        Item::Line { pts, .. } => pts.clone(),
        other => panic!("第一个图元应该是线，这里是 {other:?}"),
    }
}

#[test]
fn one_step_moves_the_point_the_next_one_measures_from() {
    // Only `advance` updates the reference point for later steps.
    assert_eq!(
        line_points(
            "draw line([0, 0],advance([10, 0]),advance([0, 10]), stroke='text');"
        ),
        vec![P::new(0.0, 0.0), P::new(10.0, 0.0), P::new(10.0, 10.0)]
    );
    assert_eq!(
        line_points(
            "draw line([0, 0],relative([10, 0]),relative([0, 10]), stroke='text');"
        ),
        vec![P::new(0.0, 0.0), P::new(10.0, 0.0), P::new(0.0, 10.0)]
    );
    // After `relative`, the next `advance` still starts at `[10,0]`.
    assert_eq!(
        line_points(
            "draw line([0, 0],advance([10, 0]),relative([0, 10]),advance([10, 0]), stroke='text');"
        ),
        vec![
            P::new(0.0, 0.0),
            P::new(10.0, 0.0),
            P::new(10.0, 10.0),
            P::new(20.0, 0.0)
        ]
    );
}

#[test]
fn a_step_turns_with_the_group_around_it() {
    // 转过的组里"向右 10"是组自己的横轴，不是纸上的横轴。
    let pts = line_points(
        "draw group(rotate=90) { draw line([0, 0],advance([10, 0]), stroke='text'); }",
    );
    near((pts[0].x, pts[0].y), (0.0, 0.0));
    near((pts[1].x, pts[1].y), (0.0, 10.0));
}

#[test]
fn a_step_from_a_shape_measures_from_its_centre() {
    // 形状名后面的一步从中心量，不是从线停下的边界点量（手册 `:441`）：
    // 盒子中心 (70, 80)、半高 20，往上一走 50 就落在 130，不是 150。
    let fig = ok(
        "draw rect([40, 60],[100, 100], name='r');\ndraw line('r',advance([0, 50]), stroke='text');",
    );
    let pts = fig
        .items
        .iter()
        .find_map(|i| match i {
            Item::Line { pts, .. } => Some(pts.clone()),
            _ => None,
        })
        .expect("应该有一条线");
    assert_eq!(pts.len(), 2, "{pts:?}");
    assert_eq!(pts[0], P::new(70.0, 100.0), "起点裁到上边");
    assert_eq!(pts[1], P::new(70.0, 130.0), "终点在中心上方 50");
}

#[test]
fn a_curve_measures_from_its_two_ends_not_from_the_last_point() {
    // 第一个控制点从起点量，第二个从终点量，终点从起点量（手册 §13 的三条规矩）。
    let fig = ok(
        "draw curve([10, 0],relative([20, 0]),relative([0, 20]),[30, 30], stroke='text');",
    );
    let Item::Curve { p0, c1, c2, p3, .. } = &fig.items[0] else {
        panic!("第一个图元应该是曲线");
    };
    assert_eq!(*p0, P::new(10.0, 0.0));
    assert_eq!(*c1, P::new(30.0, 0.0));
    assert_eq!(*c2, P::new(30.0, 50.0));
    assert_eq!(*p3, P::new(30.0, 30.0));

    let fig =
        ok("draw curve([10, 0],[20, 0],[20, 10],relative([10, 0]), stroke='text');");
    let Item::Curve { p3, .. } = &fig.items[0] else {
        panic!("第一个图元应该是曲线");
    };
    assert_eq!(*p3, P::new(20.0, 0.0));
}

#[test]
fn a_step_needs_a_point_in_front_of_it() {
    let message = err("draw line(advance([10, 0]),[20, 0]);");
    assert!(message.contains("previous point"), "{message}");

    let errors = compile("draw circle(advance([10, 0]),5);").unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    let message = &errors[0].msg;
    assert!(message.contains("absolute coordinate"), "{message}");

    let message = err("draw point([0, 0],'p');\ndraw line([0, 0],advance('p'));");
    assert!(message.contains("Expected a point [x,y]"), "{message}");
}

#[test]
fn path_endpoints_can_be_relative_steps() {
    for source in [
        "draw spline([0,0],advance([5,1]),relative([10,2]));",
        "draw parabola([0,0],advance([10,10]));",
        "draw brace([0,0],relative([10,10]));",
        "draw edges([0,0],[advance([10,10])]);",
    ] {
        ok(source);
    }
}

/// `turn(polar(-45,60))` turns clockwise from the incoming heading
/// (`pgfmanual-en-tikz-coordinates.tex:974`).
#[test]
fn a_turn_measures_from_the_segment_behind_it() {
    let pts =
        line_points("draw line([0, 0],[100, 0],turn(polar(-45,60)), stroke='text');");
    near((pts[1].x, pts[1].y), (100.0, 0.0));
    near((pts[2].x, pts[2].y), (100.0 + 42.4264, -42.4264));

    let pts = line_points(
        "draw line([0, 0],[100, 100],turn(polar(-45,60)),turn(polar(-30,60)), stroke='text');",
    );
    near((pts[2].x, pts[2].y), (160.0, 100.0));
    near((pts[3].x, pts[3].y), (160.0 + 51.9615, 100.0 - 30.0));
}

/// `turn([10,10])` moves forward 10 and left 10 in the incoming frame.
#[test]
fn a_turn_takes_a_pair_in_the_turned_frame() {
    let pts = line_points("draw line([0, 0],[100, 0],turn([10, 10]), stroke='text');");
    near((pts[2].x, pts[2].y), (110.0, 10.0));

    let pts = line_points("draw line([0, 0],[0, 100],turn([10, 10]), stroke='text');");
    near((pts[2].x, pts[2].y), (-10.0, 110.0));
}

/// The group's `rotate=90` applies to the previous tangent and the next step once.
#[test]
fn a_turn_turns_with_the_group_around_it() {
    let pts = line_points(
        "draw group(rotate=90) { draw line([0, 0],[10, 0],turn(polar(0,20)), stroke='text'); }",
    );
    near((pts[1].x, pts[1].y), (0.0, 10.0));
    near((pts[2].x, pts[2].y), (0.0, 30.0));
}

/// 它要两个点：一个给位置，一个给朝向。只有起点时说"前面要有两个点"；零点之间
/// 没有朝向；不在 `line` 的坐标或 `curve` 的控制点上则没有"刚走过的一截"。
#[test]
fn a_turn_needs_a_segment_behind_it() {
    let message = err("draw line([0, 0],turn(polar(0,60)));");
    assert!(message.contains("needs two preceding points"), "{message}");

    let message = err("draw line([0, 0],[0, 0],turn(polar(0,60)));");
    assert!(message.contains("same point"), "{message}");

    let message = err("draw circle(turn(polar(0,5)),3);");
    assert!(
        message.contains("allowed only at coordinate positions"),
        "{message}"
    );

    // A curve accepts `turn` (see tests/drawing_exports/turn.rs) but needs a preceding stroke.
    let message = err("draw curve([0, 0],[10, 10],[20, 20],turn(polar(0,5)));");
    assert!(message.contains("previous statement"), "{message}");
}

/// 一个只装得进 `f64` 的数，坐标里没有它：`f32` 的顶点会是 `inf`，写出端照着印。
#[test]
fn a_number_too_large_for_the_drawing_is_reported() {
    let big = format!("{}.0", "9".repeat(40));
    let message = err(&format!("draw line([0, 0],[{big}, 0]);"));
    assert!(message.contains("outside the drawable range"), "{message}");
}

/// 字号乘出的是宽度：零或负数不是"更小的字"，量不出可读的一行。
#[test]
fn a_font_size_has_to_be_positive() {
    let message = err("draw rect([0, 0],[10, 10], text=\"x\", font=-5);");
    assert!(message.contains("positive number"), "{message}");
}

// Padding counts digits, and repeated format keys keep their first value.
#[test]
fn signed_padding_and_repeated_format_keys_follow_the_contract() {
    let fig = ok(r#"draw text([0,0],1, format='signed', pad=3);
        draw text([0,20],{-1}, format='signed', pad=3);
        draw text([0,40],1, decimals=0) | with(decimals=2);
        draw text([0,60],1, fixed=1) | with(fixed=2);
        draw text([0,80],1, decimals=0, pad=2) | with(pad=3, prefix="A") | with(prefix="B");
        draw text([0,100],1, format='plain') | with(format='signed');"#);
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        printed,
        ["+001.000", "-001.000", "1.0", "1.00", "B001", "+1.000"]
    );
}

// Source identifiers accept Unicode letters and hyphenated word segments.
#[test]
fn source_names_accept_unicode_and_hyphenated_segments() {
    ok("draw point([10,20],'原点'); draw circle('原点',4);
        draw point([30,20],'left-node'); draw circle('left-node',4);");
}

// `with` replaces singleton fields without modifying the receiver.
#[test]
fn with_replaces_bend_options() {
    for key in ["angle", "looseness", "mindist"] {
        let once = ok(&format!("draw bend([0,0],[100,0], {key}=9);"));
        let repeated = ok(&format!(
            "bend([0,0],[100,0], {key}=1) as @base; draw @base | with({key}=9);"
        ));
        assert_eq!(
            helixlang::svg::to_svg(&once),
            helixlang::svg::to_svg(&repeated),
            "{key}"
        );
    }
}

// A bound value keeps the original fields after a modified copy is drawn.
#[test]
fn with_can_override_a_positional_argument() {
    for (base, set, direct) in [
        (
            "grid([0,0],[100,100],20)",
            "step=40",
            "grid([0,0],[100,100],40)",
        ),
        (
            "arc([0,0], r=30, angle=[0,90])",
            "at=[10,10]",
            "arc([10,10], r=30, angle=[0,90])",
        ),
        ("circle([0,0],20)", "r=30", "circle([0,0],30)"),
        (
            "point([0,0],'a', dot=true)",
            "name='b'",
            "point([0,0],'b', dot=true)",
        ),
    ] {
        let repeated = ok(&format!("{base} as @g; draw @g | with({set}); draw @g;"));
        let expected = ok(&format!("draw {direct}; draw {base};"));
        assert_eq!(expected.names, repeated.names, "{base}");
        assert_eq!(
            helixlang::svg::to_svg(&expected),
            helixlang::svg::to_svg(&repeated),
            "{base}"
        );
    }
}

#[test]
fn with_preserves_references_and_arm_values() {
    let shapes = "draw point([20,0],'a'); draw point([40,0],'b');";
    let deferred = ok(&format!(
        "{shapes} circle([0,0], through='a') as @p; draw @p | with(through='b'); draw @p;"
    ));
    let direct = ok(&format!(
        "{shapes} draw circle([0,0],40); draw circle([0,0],20);"
    ));
    assert_eq!(
        helixlang::svg::to_svg(&deferred),
        helixlang::svg::to_svg(&direct)
    );
    let direct = ok("draw edges([0,0],[arm([100,0], angle=40)]);");
    let repeated =
        ok("arm([100,0], angle=20) as @a; draw edges([0,0],[@a | with(angle=40)]);");
    assert_eq!(
        helixlang::svg::to_svg(&direct),
        helixlang::svg::to_svg(&repeated)
    );
    assert!(err("draw circle([0,0],'bad') | with(r=20);").contains("`r`"));
}

// Unused syntax must fail instead of disappearing from the drawing.
#[test]
fn unused_strings_coordinates_and_circle_radii_are_errors() {
    for source in [
        "draw line([0,0],[20,20],\"ignored\");",
        "draw circle([[0,0],\"ignored\"],20);",
        "draw rect([[0,0],[20,20],\"ignored\"]);",
        "draw point([0,0],\"ignored\",\"a\");",
        "draw arc([100,100],[0,0], r=20, angle=[0,90]);",
        "draw wedge([100,100],[0,0], r=20, angle=[0,90]);",
        "draw circle([0,0],'bad', text=\"x\");",
        "draw circle([0,0], r=true, text=\"x\");",
    ] {
        err(source);
    }
}

#[test]
fn explicit_circle_radii_must_be_positive() {
    for radius in ["0", "-2"] {
        let message = err(&format!("draw circle([0,0],{radius});"));
        assert!(
            message.contains("`circle` `r` requires a positive number"),
            "{message}"
        );
    }
    let message = err("draw point([0,0],'c'); draw circle([0,0], through='c');");
    assert!(
        message.contains("`through` must be at a positive distance from the center"),
        "{message}"
    );
}

#[test]
fn direct_decimal_literals_require_an_integer_part() {
    for src in [
        "draw point([-.5,0],'p');",
        "draw circle([0,0],1, rotate=-.5);",
    ] {
        assert!(err(src).contains("Syntax"));
    }
    assert!(err("draw point([.5,0],'p');").contains("."));
    let fig = ok(
        "draw point([-0.5,0],'p'); draw point([-1 / 2,0],'q'); draw point([1.0,0],'r');",
    );
    assert_eq!(fig.names.get("p"), fig.names.get("q"));
}

#[test]
fn coordinate_range_is_checked_after_evaluation() {
    assert!(err("draw point([3e38 * 2,0],'p');").contains("finite"));
    let figure = ok("draw point([min(3e38 * 2,1),0],'p');");
    assert!(matches!(figure.names["p"],helixlang::Place::Point(p) if p.x == 1.));
    assert!(err("draw point([3e38 * 2 > 0,0],'p');").contains("number"));
}

#[test]
fn logical_operators_short_circuit_after_binding() {
    ok("false and item([],0) as @a; true or item([],0) as @b;");
    for expression in ["true and item([],0)", "false or item([],0)"] {
        assert!(err(&format!("{expression} as @v;")).contains("Bounds"));
    }
    assert!(err("true or @missing as @v;").contains("missing"));
}

#[test]
fn a_condition_binds_both_branches_and_only_evaluates_the_selected_one() {
    ok("draw rect([0,0],[10,10], fill=if(1, 'accent', mix('bg','accent',1/0)));");
    ok("draw rect([0,0],[10,10], fill=if(0, mix('bg','accent',1/0), 'accent'));");
    assert!(
        err("draw rect([0,0],[10,10], fill=if(0, 'accent', mix('bg','accent',1/0)));")
            .contains("finite")
    );
    for source in [
        "draw rect([0,0],[10,10], fill=if(1, 'accent', @missing));",
        "draw rect([0,0],[10,10], fill=if(0, @missing, 'accent'));",
    ] {
        assert!(err(source).contains("missing"));
    }
}

#[test]
fn width_measures_formatted_text_and_keeps_input_text_literal() {
    let vars = Vars::from([
        ("label".into(), Var::Text("n={missing}".into())),
        ("n".into(), Var::Num(12.0)),
    ]);
    let figure = compile_with(
        "fmt('n=%(@n:.0)') as @s; width(@s,10) as @measured;
         draw point([width(@s,10),0],'p'); draw text([0,0],@s, size=10);
         width(@label,10) as @literal; draw text([0,10],@label);",
        &vars,
    )
    .unwrap();
    let font = helixlang::font::Font::builtin();
    let expected = font.width("n=12", 10.);
    assert_eq!(figure.number("measured"), Some(expected.into()));
    assert!(matches!(figure.names["p"],helixlang::Place::Point(p) if p.x == expected));
    assert_eq!(
        figure.number("literal"),
        Some(font.width("n={missing}", 10.).into())
    );
    assert!(matches!(&figure.items[1],Item::Text{text,..} if text == "n={missing}"));
    for source in [
        "width(fmt('n=%(@missing)'),10) as @measured;",
        "draw point([width(fmt('n=%(@missing)'),10),0],'p');",
    ] {
        assert!(err(source).contains("missing"));
    }
}

#[test]
fn iteration_indices_do_not_supply_record_fields() {
    for source in [
        "map(range(0,2), i => @i:field) as @values;",
        "1 as @i; @i:field as @value;",
        "1 as @i; draw point([@i:field,0],'p');",
        "each range(0,2) as @i { draw point([@i:field,0],'p'); }",
    ] {
        assert!(compile(source).is_err(), "{source}");
    }
    ok("each range(0,2) as @i { draw circle([@i,0],1); }");
    ok("0 as @i; draw point([@i,0],'p');");
}

#[test]
fn variable_declarations_require_a_letter_or_underscore_first() {
    for name in ["1x", "١x", "²x"] {
        for source in [
            format!("1 as @{name};"),
            format!("each [1,2] as @{name} {{ draw circle([0,0],1); }}"),
        ] {
            assert!(compile(&source).is_err(), "{source}");
        }
    }
    for name in ["位置", "_x", "x١", "x²"] {
        ok(&format!("1 as @{name}; draw circle([@{name},0],1);"));
        ok(&format!(
            "each [1,2] as @{name} {{ draw circle([@{name},0],1); }}"
        ));
    }
}

#[test]
fn referenced_variable_names_follow_identifier_rules() {
    for name in ["1x", "١x", "²x"] {
        let vars = Vars::from([
            (name.into(), Var::Num(2.0)),
            ("label".into(), Var::Text(format!("{{{name}}}"))),
        ]);
        for source in [
            format!("draw circle([@{name},0],1);"),
            format!("draw circle([(@{name}),0],1);"),
            format!("@{name} as @value;"),
        ] {
            assert!(compile_with(&source, &vars).is_err(), "{source}");
        }
        assert!(
            compile_with("draw circle([0,0],1); draw text([0,0],@label);", &vars)
                .is_ok()
        );
    }
}

#[test]
fn sort_rejects_fields_on_non_record_runs() {
    for value in [
        Var::Nums(vec![2.0, 1.0]),
        Var::Texts(vec!["b".into(), "a".into()]),
        Var::Words(vec!["b".into(), "a".into()]),
    ] {
        let vars = Vars::from([("values".into(), value)]);
        let diagnostics =
            compile_with("sort_by(@values,v => @v:field) as @ordered;", &vars)
                .unwrap_err();
        assert!(
            diagnostics.iter().any(|d| d.msg.contains("Type")),
            "{diagnostics:?}"
        );
        assert!(compile_with("sort(@values) as @ordered;", &vars).is_ok());
    }
}

#[test]
fn field_syntax_is_checked_even_when_the_table_is_empty() {
    for field in ["bad.field", "bad-field", "1bad"] {
        let row = helixlang::record([(field, Var::Num(1.)), ("y", Var::Num(2.))]);
        for rows in [vec![row], vec![]] {
            let vars = Vars::from([("rows".into(), Var::Records(rows))]);
            for source in [
                format!("sort_by(@rows,r => @r:{field}) as @ordered;"),
                format!("map(@rows,r => [@r:{field},@r:y]) as @path;"),
                format!("row_by_key(@rows,item(@rows,0):{field}) as @v;"),
            ] {
                assert!(compile_with(&source, &vars).is_err(), "{source}");
            }
        }
    }
    let row = helixlang::record([("位置", Var::Num(1.)), ("y_2", Var::Num(2.))]);
    let vars = Vars::from([("rows".into(), Var::Records(vec![row]))]);
    compile_with("sort_by(@rows,r => @r:位置) as @ordered; map(@ordered,r => [@r:位置,@r:y_2]) as @path; draw circle(item(@path,0),1);", &vars).unwrap();
}

#[test]
fn sorting_preserves_input_order_for_signed_zero_ties() {
    use helixlang::expr::Value;
    let rows = [(0.0, "first"), (-0.0, "second"), (0.0, "third")]
        .into_iter()
        .map(|(v, id)| {
            helixlang::record([("value", Var::Num(v)), ("id", Var::Word(id.into()))])
        })
        .collect();
    let vars = Vars::from([
        ("rows".into(), Var::Records(rows)),
        ("numbers".into(), Var::Nums(vec![0.0, -0.0, 0.0])),
    ]);
    let figure = compile_with(
        "sort_by(@rows,r => @r:value) | map(r => @r:id) as @ids; sort(@numbers) as @sorted;",
        &vars,
    ).unwrap();
    let ids = ["first", "second", "third"].map(|id| Value::Text(id.into()));
    assert_eq!(figure.bindings["ids"], Value::List(ids.into()));
    let Value::List(values) = &figure.bindings["sorted"] else {
        panic!()
    };
    assert_eq!(
        values
            .iter()
            .map(|v| v.as_f64().unwrap().to_bits())
            .collect::<Vec<_>>(),
        [0.0f64.to_bits(), (-0.0f64).to_bits(), 0.0f64.to_bits()]
    );
}

#[test]
fn nonfinite_caller_values_are_not_silently_replaced_by_zero() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (source, bad) in [
            ("draw circle([@value,0],1);", Var::Num(value)),
            ("draw circle(@value,1);", Var::Point(value as f32, 0.0)),
            (
                "draw line(@value);",
                Var::Polyline(vec![(0., 0.), (value as f32, 1.)]),
            ),
            (
                "draw circle([item(@value,0),0],1);",
                Var::Nums(vec![value as f32]),
            ),
            (
                "draw circle([@value:n,0],1);",
                Var::Record(helixlang::record([("n", Var::Num(value))])),
            ),
        ] {
            let vars = Vars::from([("value".into(), bad)]);
            let diagnostics = compile_with(source, &vars).unwrap_err();
            assert!(
                diagnostics.iter().any(|d| d.msg.contains("finite")),
                "{source}: {diagnostics:?}"
            );
            assert!(compile_with("draw circle([0,0],1);", &vars).is_ok());
        }
        for template in ["{value}", "{value:.2}", "{value:sci}"] {
            let vars = Vars::from([
                ("value".into(), Var::Num(value)),
                ("label".into(), Var::Text(template.into())),
            ]);
            assert!(compile_with("draw text([0,0],@label);", &vars).is_ok());
            assert!(helixlang::vars::interpolate(template, &vars).is_err());
        }
    }
}

#[test]
fn item_requires_an_array_and_an_exact_in_bounds_index() {
    let vars = Vars::from([
        ("values".into(), Var::Nums(vec![10.0, 20.0, 30.0])),
        ("scalar".into(), Var::Num(5.0)),
    ]);
    for index in ["-.1", ".5", "1.5", "-4", "3", "100000000000000000000"] {
        assert!(
            compile_with(&format!("item(@values,{index}) as @picked;"), &vars).is_err(),
            "{index}"
        );
    }
    for index in ["0", "2"] {
        assert!(
            compile_with(&format!("item(@scalar,{index}) as @picked;"), &vars).is_err()
        );
    }
    for (index, expected) in [("1+1", 30.), ("-1", 30.), ("0", 10.), ("-3", 10.)] {
        let figure =
            compile_with(&format!("item(@values,{index}) as @picked;"), &vars).unwrap();
        assert_eq!(figure.number("picked"), Some(expected));
    }
    let vars = Vars::from([("values".into(), Var::Nums(vec![7.; 5002]))]);
    let figure = compile_with("item(@values,5000) as @picked;", &vars).unwrap();
    assert_eq!(figure.number("picked"), Some(7.));
}

#[test]
fn nonfinite_array_values_are_rejected_at_the_drawing_boundary() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
        let row = helixlang::record([("x", Var::Num(value)), ("y", Var::Num(1.))]);
        let vars = Vars::from([
            ("rows".into(), Var::Records(vec![row])),
            ("numbers".into(), Var::Nums(vec![value as f32])),
        ]);
        for source in [
            "sort_by(@rows,r => @r:x) as @ordered; draw circle([item(@ordered,0):x,0],1);",
            "sort(@numbers) as @ordered; draw circle([item(@ordered,0),0],1);",
            "map(@rows,r => [@r:x,@r:y]) as @path; draw circle(item(@path,0),1);",
        ] {
            let diagnostics = compile_with(source, &vars).unwrap_err();
            assert!(
                diagnostics.iter().any(|d| d.msg.contains("finite")),
                "{source}: {diagnostics:?}"
            );
        }
        assert!(compile_with("sort_by(@rows,r => @r:y) as @ordered;", &vars).is_ok());
    }
}

#[test]
fn keyed_lookup_distinguishes_wrong_key_types_and_preserves_first_match() {
    let source = "draw text([0,0],row_by_key(@rows,'open'):text);";
    for row in [
        helixlang::record([("key", Var::Num(1.))]),
        helixlang::Record::new(),
    ] {
        let vars = Vars::from([("rows".into(), Var::Records(vec![row]))]);
        let diagnostics = compile_with(source, &vars).unwrap_err();
        assert!(
            diagnostics
                .iter()
                .any(|d| d.msg.contains("Row 1") && d.msg.contains("text")),
            "{diagnostics:?}"
        );
    }
    let rows = [
        ("first", Var::Text("open".into())),
        ("second", Var::Word("open".into())),
    ]
    .into_iter()
    .map(|(text, key)| {
        helixlang::record([("key", key), ("text", Var::Text(text.into()))])
    })
    .collect();
    let vars = Vars::from([("rows".into(), Var::Records(rows))]);
    let figure = compile_with(source, &vars).unwrap();
    assert!(matches!(&figure.items[0], Item::Text {text,..} if text=="first"));
}

#[test]
fn record_sort_uses_full_f64_precision_and_unicode_string_order() {
    use helixlang::expr::Value;
    let rows = [(1.0 + f64::EPSILON, "upper"), (1., "lower")]
        .into_iter()
        .map(|(v, id)| {
            helixlang::record([("value", Var::Num(v)), ("id", Var::Word(id.into()))])
        })
        .collect();
    let strings = ["é", "中", "a", "e\u{301}", "A"];
    let vars = Vars::from([
        ("rows".into(), Var::Records(rows)),
        (
            "strings".into(),
            Var::Texts(strings.map(String::from).into()),
        ),
    ]);
    let figure = compile_with(
        "sort_by(@rows,r => @r:value) | map(r => @r:id) as @numeric; sort(@strings) as @lexical;",
        &vars,
    ).unwrap();
    let texts =
        |xs: &[&str]| Value::List(xs.iter().map(|&s| Value::Text(s.into())).collect());
    assert_eq!(figure.bindings["numeric"], texts(&["lower", "upper"]));
    assert_eq!(
        figure.bindings["lexical"],
        texts(&["A", "a", "e\u{301}", "é", "中"])
    );
}

#[test]
fn rounded_negative_zero_is_written_as_the_zero_coordinate() {
    let figure = ok("draw circle([round(-0.2),0],1);");
    let output = helixlang::svg::to_svg(&figure);
    assert!(output.contains("cx=\"0\""), "{output}");
    assert!(!output.contains("cx=\"-0\""), "{output}");
}

#[test]
fn one_iteration_overflow_reports_the_failing_copy() {
    let source = "each [1,2,3] as @i { draw circle([@i * 2e38,0],1); }";
    let diagnostics = compile(source).unwrap_err();
    assert!(
        diagnostics.iter().any(|diag| diag.msg.contains("finite")),
        "{diagnostics:?}"
    );
}
