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
    let kept = ok("line (120, 0) (180, 0) (180, 60) (120, 60) stroke=text;");
    let Item::Line { pts, .. } = &kept.items[0] else {
        panic!("应该是折线");
    };
    assert_eq!(
        pts.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>(),
        vec![(120.0, 0.0), (180.0, 0.0), (180.0, 60.0), (120.0, 60.0)]
    );

    let reverted = ok("line (120, 0) ++(60, 0) ++(0, 60) (120, 0) stroke=text;");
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
    let fig = ok("line (a) (10, 0) stroke=text;\npoint (0, 0) name=a;");
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(pts[0], P::new(0.0, 0.0));
    assert_eq!(fig.names["a"].at(), P::new(0.0, 0.0));
}

#[test]
fn a_point_may_name_one_written_below_it() {
    let fig = ok("point (b) name=a;\npoint (4, 5) name=b;");
    assert_eq!(fig.names["a"].at(), P::new(4.0, 5.0));
    assert_eq!(fig.names["b"].at(), P::new(4.0, 5.0));
}

#[test]
fn a_chain_of_points_may_run_backwards() {
    let fig = ok("point (b) name=a;\npoint (c) name=b;\npoint (7, 8) name=c;");
    assert_eq!(fig.names["a"].at(), P::new(7.0, 8.0));
    assert_eq!(fig.names["b"].at(), P::new(7.0, 8.0));
    assert_eq!(fig.names["c"].at(), P::new(7.0, 8.0));
}

#[test]
fn a_long_forward_point_chain_resolves_to_its_last_point() {
    let count = 1024;
    let mut source = (0..count)
        .map(|i| format!("point (p{:05}) name=p{:05};", i + 1, i))
        .collect::<Vec<_>>();
    source.push(format!("point (7, 8) name=p{count:05};"));
    let fig = ok(&source.join("\n"));

    for name in ["p00000", "p00512", "p01024"] {
        assert_eq!(fig.names[name].at(), P::new(7.0, 8.0));
    }
}

#[test]
fn reverse_point_collection_uses_group_styles_and_later_paths() {
    let fig = ok("style shifted=at=(100,40) rotate=90 scale=2;\n\
         group style=shifted {\n\
           point (p1) name=p0;\n\
           point (edge,0.5) name=p1;\n\
           line (0,0) (20,0) name=edge;\n\
         }");
    assert_eq!(fig.names["p0"].at(), P::new(100.0, 60.0));
    assert_eq!(fig.names["p1"].at(), P::new(100.0, 60.0));
}

#[test]
fn a_group_may_take_its_origin_from_a_chain_written_below_it() {
    let fig = ok("group at=(o) { rect (0,0) (10,10) stroke=text; }\n\
         point (p) name=o;\npoint (100, 50) name=p;");
    let Item::Rect { min, .. } = &fig.items[0] else {
        panic!("组里的矩形应该是第一个图元");
    };
    assert_eq!(*min, P::new(100.0, 50.0));
}

#[test]
fn a_cycle_of_points_is_reported_instead_of_looping() {
    let message = err("point (b) name=a;\npoint (a) name=b;");
    assert!(message.contains("No point named"), "{message}");
}

#[test]
fn statement_keys_beat_the_referenced_style() {
    let fig = ok("style b = stroke=accent width=4;\nline (0,0) (10,0) style=b width=2;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.width, 2.0);
    assert!(style.stroke.is_some(), "样式里的 stroke 应该留住");
}

#[test]
fn a_style_chain_resolves_outside_in() {
    let fig = ok(
        "style base = stroke=warm width=3;\nstyle thick = style=base width=5;\n\
         line (0,0) (10,0) style=thick;",
    );
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.width, 5.0);
    assert_eq!(style.stroke, Some(helixlang::palette::get("warm").unwrap()));
}

#[test]
fn group_rotation_turns_a_horizontal_line_vertical() {
    let fig = ok("group at=(0,0) rotate=90 { line (0,0) (10,0) stroke=text; }");
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert!((pts[1].x - 0.0).abs() < 1e-3, "转 90 度后 x 应该回到 0");
    assert!((pts[1].y - 10.0).abs() < 1e-3, "转 90 度后 y 应该是 10");
}

#[test]
fn group_scale_leaves_the_stroke_and_the_type_alone() {
    let fig = ok(
        "group scale=2 { line (0,0) (10,0) stroke=text width=1; text (0,0) \"x\" size=10; }",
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
    let message = err("line (0,0) (1,1) widht=2;");
    assert!(message.contains("widht"), "报错里要有那个键：{message}");
    assert!(message.contains("width"), "要给出建议：{message}");
}

#[test]
fn an_unknown_statement_is_rejected() {
    let message = err("lin (0,0) (1,1);");
    assert!(message.contains("line"), "要建议 `line`：{message}");
}

/// A hyphen between two letters belongs to the word it sits in, which is what
/// lets `cut=bold-italic` name one of four cuts. TikZ never faces the question —
/// a pgfkeys value runs from `=` to the next comma, hyphen and all — and cetz
/// inherits Typst's identifiers, which may hold one. Between two letters is
/// where the join stops: in front of a digit a hyphen still opens a number, and
/// the figure language's arithmetic lives in `$( … )`, read before this lexer.
#[test]
fn a_hyphen_between_letters_belongs_to_its_word() {
    ok(r#"rect (0, 0) text="x" cut=bold-italic;"#);
    ok("point (2, -3) name=p;\nline (p) (p + (1, 1)) stroke=text;");
    // 并成一个词以后仍是四个词之一：拼错的地方照旧点名。
    let message = err(r#"rect (0, 0) text="x" cut=bold-italicx;"#);
    assert!(message.contains("`cut=`"), "{message}");
}

/// 折角的三个词与 TikZ 的 `line join` 同名。拼错的话报给写它的人，图画在默认的
/// miter 上，不与 `cap=` 混为一谈。
#[test]
fn join_takes_one_of_three_words() {
    let fig = ok("line (0,0) (20,30) (40,0) stroke=text join=bevel;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.join, Join::Bevel);
    let fig = ok("line (0,0) (20,30) (40,0) stroke=text;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.join, Join::Miter, "不写就是尖的");
    let message = err("line (0,0) (20,30) (40,0) stroke=text join=roundd;");
    assert!(message.contains("`join=`"), "{message}");
}

#[test]
fn cap_takes_three_words() {
    use helixlang::ir::Cap;
    let fig = ok("line (0,0) (10,0) stroke=text cap=rect;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.cap, Cap::Rect, "TikZ 的第三个 cap 叫 rect");
    let message = err("line (0,0) (10,0) stroke=text cap=square;");
    assert!(message.contains("`cap=`"), "{message}");
}

#[test]
fn double_takes_a_colour_and_none_turns_it_off() {
    let fig = ok("line (0,0) (10,0) stroke=text double=bg;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.double.map(|c| c.hex()), Some("#04060a".to_string()));
    let fig = ok("line (0,0) (10,0) stroke=text double=none;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert!(style.double.is_none(), "`none` 就是单线");
}

#[test]
fn core_is_the_width_of_the_stroke_inside_a_doubled_one() {
    let fig = ok("line (0,0) (10,0) stroke=text double=bg core=6;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.core, Some(6.0));
    // 没有芯的时候写它是空话：改了宽度也不会有东西变细。
    let message = err("line (0,0) (10,0) stroke=text core=6;");
    assert!(message.contains("`core=`"), "{message}");
    let message = err("line (0,0) (10,0) stroke=text double=bg core=-1;");
    assert!(message.contains("`core=`"), "{message}");
}

/// `centers=` 是两条线中心之间的距离：减掉线宽才是芯的厚度。
#[test]
fn centres_counts_between_the_two_lines() {
    let fig = ok("line (0,0) (10,0) stroke=text width=2 double=bg centers=6;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.core, Some(4.0), "6 减线宽 2");
    // 不写时芯等于线宽，中心隔两个线宽。
    let fig = ok("line (0,0) (10,0) stroke=text width=2 double=bg;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.core, None);
    // 中心距不比线宽大就没有芯：报错，并说出减剩多少。
    let message = err("line (0,0) (10,0) stroke=text width=4 double=bg centers=3;");
    assert!(message.contains("must exceed the line width"), "{message}");
    let message = err("line (0,0) (10,0) stroke=text width=4 double=bg centers=4;");
    assert!(
        message.contains("must exceed the line width"),
        "等于线宽时芯厚为零：{message}"
    );
    // 两个说法同时出现是矛盾，不是后写的赢。
    let message =
        err("line (0,0) (10,0) stroke=text width=2 double=bg core=6 centers=6;");
    assert!(message.contains("write only one"), "{message}");
    let message = err("line (0,0) (10,0) stroke=text width=2 centers=6;");
    assert!(message.contains("requires `double=`"), "{message}");
}

#[test]
fn miterlimit_moves_the_ceiling_on_a_spike() {
    let fig = ok("line (0,0) (10,0) (0,2) stroke=text miterlimit=25;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.miterlimit, 25.0);
    // 只有 miter 会伸出尖来，别的接头没有可切的东西。
    let message = err("line (0,0) (10,0) (0,2) stroke=text join=round miterlimit=25;");
    assert!(message.contains("`miterlimit=`"), "{message}");
    // SVG 的上限从 1 起，小于 1 的数在那边没有意思。
    let message = err("line (0,0) (10,0) (0,2) stroke=text miterlimit=0.5;");
    assert!(message.contains("`miterlimit=`"), "{message}");
}

#[test]
fn fillrule_takes_two_words() {
    use helixlang::ir::FillRule;
    let fig = ok("line (0,0) (10,0) (0,5) fill=text fillrule=evenodd;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.fillrule, FillRule::EvenOdd);
    let message = err("line (0,0) (10,0) (0,5) fill=text fillrule=odd;");
    assert!(message.contains("`fillrule=`"), "{message}");
}

#[test]
fn dash_takes_a_pair() {
    let fig = ok("line (0,0) (10,0) stroke=text dash=4,2;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.dash.map(|d| d.parts().to_vec()), Some(vec![4.0, 2.0]));
}

#[test]
fn hex_colours_survive_the_round_trip() {
    let fig = ok("line (0,0) (10,0) stroke=#ff8000;");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.stroke.unwrap().hex(), "#ff8000");
}

#[test]
fn comments_do_not_eat_colours() {
    let fig = ok("// 注释\nline (0,0) (10,0) stroke=#00ff00; // 尾注释");
    let Item::Line { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    assert_eq!(style.stroke.unwrap().hex(), "#00ff00");
}

/// A named ink can say "the same colour, fainter". The language does no
/// arithmetic on colours, so an opacity rides along as part of the literal
/// (`gap@0.55`); without it a figure that draws the same ink at two weights has
/// to ask the caller to mix both and hand them over as `#rrggbbaa`.
#[test]
fn a_named_ink_can_carry_its_opacity() {
    let fig = ok("line (0,0) (10,0) stroke=gap@0.55;");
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
fn an_opacity_that_is_not_a_number_is_reported() {
    let message = err("line (0,0) (10,0) stroke=gap@1.2.3;");
    assert!(
        message.contains("must be an opacity between 0 and 1"),
        "{message}"
    );
}

#[test]
fn text_is_anchored_on_its_baseline() {
    let fig = ok("text (100, 50) \"abc\" size=10 anchor=base_east;");
    assert!(
        fig.bounds.max.x <= 100.0 + 1e-3,
        "anchor=base_east 时右端不该越过 100"
    );
    assert!(fig.bounds.max.y > 50.0, "写字要往上长");
    assert!(fig.bounds.min.y < 50.0, "也要有一点下伸");
}

#[test]
fn a_formula_is_measured_by_the_engine() {
    let fig = ok("math (0, 0) \"F_{ST} = \\frac{Var(p)}{\\bar p \\bar q}\" size=20;");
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
    let message = err("math (0, 0) \"\\color{red} x\";");
    assert!(message.contains("\\color"), "{message}");
    let message = err("math (0, 0) \"\\Huge x\";");
    assert!(message.contains("\\Huge"), "{message}");
    let message = err("math (0, 0) \"a \\\\ b\";");
    assert!(message.contains("cannot contain line breaks"), "{message}");
}

#[test]
fn a_bad_formula_points_at_the_statement() {
    let message = err("math (0, 0) \"\\frac{1}\";");
    assert!(message.contains("Formula typesetting failed"), "{message}");
}

#[test]
fn a_open_line_has_no_fill() {
    let fig = ok("line (0,0) (10,0) stroke=text;");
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
    let fig = ok("bend (0,0) (100,0) angle=30 stroke=text;");
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.y - 19.575).abs() < 0.01, "控制点抬到弦上方：{c1:?}");
    assert!((c2.y - 19.575).abs() < 0.01, "另一头一样高：{c2:?}");
    assert!(fig.bounds.max.y > 14.0, "弧顶约 14.7：{}", fig.bounds.max.y);
}

#[test]
fn a_bend_can_take_its_two_ends_one_at_a_time() {
    // `angle=45` 就是 `out=45 in=135`：`bend left` 把远端的角写成 `180 − out`
    // （`tikzlibrarytopaths.code.tex:36-39`），两种写法该落成同一条曲线。
    let same = ok("bend (0,0) (100,0) angle=45 stroke=text;");
    let split = ok("bend (0,0) (100,0) out=45 in=135 stroke=text;");
    let (Item::Curve { c1: a1, c2: a2, .. }, Item::Curve { c1: b1, c2: b2, .. }) =
        (&same.items[0], &split.items[0])
    else {
        panic!("两种写法都该变成一条三次曲线");
    };
    assert_eq!(
        (a1, a2),
        (b1, b2),
        "`angle=45` 与 `out=45 in=135` 是同一条曲线"
    );
}

#[test]
fn an_in_angle_on_the_far_side_makes_an_s() {
    // `in` 是终点控制点所在的那一侧；取 −135° 就不再是对称的弓形，控制点落到弦
    // 的下方，曲线先上、后下、再上来。
    let arch = ok("bend (0,0) (100,0) out=45 in=135 stroke=text;");
    let s = ok("bend (0,0) (100,0) out=45 in=-135 stroke=text;");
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
    let fig = ok("bend (0,0) (100,0) out=45 in=135 looseness=2 stroke=text;");
    let Item::Curve { c1, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.x - 55.37).abs() < 0.05, "控制点在 45° 上：{c1:?}");
    assert!((c1.y - 55.37).abs() < 0.05, "控制点在 45° 上：{c1:?}");
}

/// 两端各乘各的松紧：`outloose=` 只动起点那臂，`inloose=` 只动终点那臂，都落在
/// `looseness=` 之上（`tikzlibrarytopaths.code.tex:62-64`）。
#[test]
fn each_end_can_be_loosened_on_its_own() {
    // base = 0.3915 × 100 = 39.15；out 乘 2 得 78.3，沿 45° 走。
    let fig = ok("bend (0,0) (100,0) out=45 in=135 outloose=2 stroke=text;");
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.x - 55.37).abs() < 0.05, "起点那臂长了一倍：{c1:?}");
    assert!((c2.x - 72.32).abs() < 0.05, "终点那臂没动：{c2:?}");
    assert!((c2.y - 27.68).abs() < 0.05, "终点那臂没动：{c2:?}");

    let fig = ok("bend (0,0) (100,0) out=45 in=135 inloose=0.5 stroke=text;");
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.x - 27.68).abs() < 0.05, "起点那臂没动：{c1:?}");
    assert!((c2.x - 86.16).abs() < 0.05, "终点那臂短了一半：{c2:?}");
}

/// `looseness=` 是两端的共同值，单独的键写在它上面。
#[test]
fn a_shared_looseness_is_the_floor_the_two_ends_start_from() {
    let fig = ok("bend (0,0) (100,0) out=45 in=135 looseness=2 inloose=1 stroke=text;");
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.x - 55.37).abs() < 0.05, "起点仍是 2：{c1:?}");
    assert!((c2.x - 72.32).abs() < 0.05, "终点改回 1：{c2:?}");
}

/// `mindist=` 是下限，在乘完之后生效：弦很短、松紧很小时，控制点仍离那么远。
#[test]
fn a_minimum_distance_lifts_both_reaches() {
    // base = 0.3915 × 10 = 3.915，乘 0.1 只有 0.39；下限 8 抬到 8。
    let fig = ok("bend (0,0) (10,0) out=45 in=135 looseness=0.1 mindist=8 stroke=text;");
    let Item::Curve { c1, c2, .. } = &fig.items[0] else {
        panic!("bend 应该变成一条三次曲线");
    };
    assert!((c1.x - 5.657).abs() < 0.05, "起点那臂抬到 8：{c1:?}");
    assert!((c2.x - 4.343).abs() < 0.05, "终点那臂也抬到 8：{c2:?}");
}

#[test]
fn a_bend_takes_angle_or_out_and_in_but_not_both() {
    let message = err("bend (0,0) (100,0) angle=45 out=45 stroke=text;");
    assert!(
        message.contains("accepts either `angle=` or `out=` / `in=`"),
        "{message}"
    );
    let message = err("bend (0,0) (100,0) out=a stroke=text;");
    assert!(message.contains("`out=` must be a number"), "{message}");
    let message = err("bend (0,0) (100,0) looseness=-1 stroke=text;");
    assert!(message.contains("cannot be negative"), "{message}");
    for bad in ["outloose=-1", "inloose=-1", "mindist=-1"] {
        let message = err(&format!("bend (0,0) (100,0) {bad} stroke=text;"));
        assert!(message.contains("cannot be negative"), "{bad}：{message}");
    }
}

#[test]
fn a_real_key_in_the_wrong_statement_is_not_a_typo() {
    // `color` exists -- for text and math -- but a line takes `stroke`. Saying
    // "unknown key `color`, did you mean `color`?" was the hint pointing at the
    // word itself; the two cases have to be told apart.
    let diags =
        helixlang::compile("line (0, 0) (10, 10) color=accent;").expect_err("color");
    let msg = &diags[0].msg;
    assert!(msg.contains("cannot be used on this statement"), "{msg}");
    assert!(!msg.contains("did you mean"), "{msg}");

    let diags =
        helixlang::compile("line (0, 0) (10, 10) strok=accent;").expect_err("typo");
    let msg = &diags[0].msg;
    assert!(msg.contains("did you mean `stroke`"), "{msg}");
}

#[test]
fn every_accepted_key_is_a_real_key_not_a_typo() {
    // These keys are read by shapes (`node_in`, the shape-key loops, `grid`),
    // so they are real in the language. They drifted out of `KEY_NAMES`: on a
    // statement that does not take them they were reported as unknown keys,
    // some with a bogus neighbour (`shape`→`scale`, `align`→`valign`,
    // `cut`→`out`, `face`→`name`). Every one must get the "real key, wrong
    // statement" message with no suggestion.
    for key in [
        "shape",
        "borderrotate",
        "split",
        "textwidth",
        "textheight",
        "textdepth",
        "align",
        "cut",
        "face",
        "lower",
        "lowermath",
        "lowerfont",
        "lowercut",
        "lowerface",
        "lowercolor",
        "phase",
    ] {
        let src = format!("line (0, 0) (10, 10) {key}=1;");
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
    let msg = err("line (0, 0) (10, 10) textwidht=1;");
    assert!(msg.contains("did you mean `textwidth`?"), "{msg}");
    let msg = err("line (0, 0) (10, 10) shap=1;");
    assert!(msg.contains("did you mean `shape`"), "{msg}");
}

#[test]
fn a_rect_in_a_turned_group_keeps_all_four_corners() {
    // The two corners written are *opposite* ones, so their min/max is not the
    // turned shape: a 28×28 square at 30° came out 10.25×38.25 — a rectangle
    // nobody drew, in both the SVG and the renderer.
    let fig = ok("group at=(0,0) rotate=30 { rect (-14,-14) (14,14) stroke=text; }");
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
    // 28·(cos30° + sin30°) ≈ 38.25, plus half the 1 px stroke on each side.
    let expected = 28.0 * (30f32.to_radians().cos() + 30f32.to_radians().sin()) + 1.0;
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
        "group at=(100, 50) rotate=30 { rect (a) (b) stroke=text; }\n\
                  point (0,0) name=a;\npoint (40,20) name=b;",
    );
    // Without `corner=` a turned box is still one closed stroke: four corners,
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
    let fig = ok("wedge center=(0, 0) inner=20 outer=40 from=0 to=90;");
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
    let msg = err("wedge center=(0, 0) inner=40 outer=20 from=0 to=90;");
    assert!(msg.contains("inner="), "{msg}");
    let msg = err("wedge center=(0, 0) inner=0 outer=20 from=0;");
    assert!(
        msg.contains("requires `center=`, `inner=`, `outer=`, `from=`, and `to=`"),
        "{msg}"
    );
}

/// One arc cannot close a ring, and a degenerate path is silently dropped by
/// the browser — so a full turn is refused at compile time instead.
#[test]
fn a_wedge_that_closes_on_itself_is_refused() {
    let msg = err("wedge center=(0, 0) inner=20 outer=40 from=0 to=360;");
    assert!(msg.contains("Combine two pieces for a full turn"), "{msg}");
    let msg = err("wedge center=(0, 0) inner=20 outer=40 from=90 to=90;");
    assert!(msg.contains("Combine two pieces for a full turn"), "{msg}");
}

/// One `A` cannot draw a full turn, let alone more: an arc whose ends coincide
/// is dropped whole by the browser (SVG 1.1 F.6.2). Refused at compile time,
/// with one sentence per overflow — `0 → 450` has nothing to do with a circle.
#[test]
fn an_arc_may_not_turn_a_full_circle_or_more() {
    for (src, want) in [
        ("arc center=(0, 0) r=10 from=0 to=360;", "a full turn"),
        ("arc center=(0, 0) r=10 from=0 to=-360;", "a full turn"),
        (
            "arc center=(0, 0) r=10 from=0 to=450;",
            "less than a full turn",
        ),
        (
            "arc center=(0, 0) r=10 from=0 to=-450;",
            "less than a full turn",
        ),
        (
            "wedge center=(0, 0) inner=20 outer=40 from=0 to=450;",
            "less than a full turn",
        ),
    ] {
        let message = err(src);
        assert!(message.contains(want), "{src} → {message}");
    }
    // Within one turn either sign is fine, and they are different arcs.
    ok("arc center=(0, 0) r=10 from=0 to=-90;");
    ok("arc center=(0, 0) r=10 from=350 to=10;");
}

/// `to − from` keeps its sign, and the sign is the direction: `0 → −90` is a
/// quarter turn the other way (PGF's `\pgfpatharc`, `pgfcorepathconstruct.code.tex:276`),
/// and `350 → 10` is 340° the long way round, not 20° across zero.
#[test]
fn an_arc_keeps_the_sign_of_its_turn() {
    let fig = ok("arc center=(0, 0) r=10 from=350 to=10;");
    let Item::Arc { from, to, .. } = fig.items[0] else {
        panic!("一个弧");
    };
    assert_eq!((from, to), (350.0, 10.0));

    let fig = ok("arc center=(0, 0) r=10 from=0 to=-90;");
    let Item::Arc { from, to, .. } = fig.items[0] else {
        panic!("一个弧");
    };
    assert_eq!((from, to), (0.0, -90.0));

    let fig = ok("wedge center=(0, 0) inner=20 outer=40 from=90 to=0;");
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
        "layer 0;\nline (0, 0) (10, 0);\nrect (0, 0) (10, 4);\nlayer 1;\nline (0, 2) (10, 2);\nlayer 2;\ncircle (2, 2) r=1;",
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
    let fig = ok("line (0, 0) (1, 0);\nline (0, 1) (1, 1);");
    assert!(fig.splits.is_empty());
    assert_eq!(fig.layers().len(), 1);
    assert_eq!(fig.layers()[0].len(), 2);
}

#[test]
fn an_unsplit_empty_layer_can_describe_a_blank_page() {
    let fig = ok("layer 0;\nbbox (0, 0) (120, 80);");
    assert!(fig.items.is_empty());
    assert_eq!(fig.layers().len(), 1);
    assert!(fig.layers()[0].is_empty());
}

/// Numbers go up by one: a gap would leave a slice of the stack nobody named,
/// and the caller's list of depths would no longer line up with the file.
#[test]
fn a_layer_that_skips_a_number_is_refused() {
    let d = diags("line (0, 0) (1, 0);\nlayer 2;\ncircle (0, 0) r=1;");
    assert!(d[0].msg.contains("must increase by one"), "{}", d[0]);
    assert_eq!(d[0].line, 2, "报在 `layer` 这一句上");
}

/// A group is one stack inside one layer; cutting it would mean a group has two
/// depths, which a transform cannot express.
#[test]
fn a_layer_inside_a_group_is_refused() {
    let d = diags("group at=(0, 0) {\nlayer 1;\nline (0, 0) (1, 0);\n};");
    assert!(d[0].msg.contains("only allowed at top level"), "{}", d[0]);
    assert_eq!(d[0].line, 2, "报在 `layer` 这一句上，不是在组那一句");
}

/// An empty layer would be a depth the caller passes and nothing is drawn at,
/// which is a mistake in the file rather than a picture.
#[test]
fn an_empty_layer_is_refused() {
    let d = diags("line (0, 0) (1, 0);\nlayer 1;\nlayer 2;\ncircle (0, 0) r=1;");
    assert!(d[0].msg.contains("has no items"), "{}", d[0]);
    assert_eq!(d[0].line, 3, "报在空的那一层之后的那句 `layer` 上");
}

#[test]
fn an_empty_final_layer_is_refused() {
    for tail in ["", "\npoint (2, 2) name=p;"] {
        let d = diags(&format!("line (0, 0) (1, 0);\nlayer 1;{tail}"));
        assert!(d[0].msg.contains("has no items"), "{}", d[0]);
        assert_eq!(d[0].line, 2, "报在开启空层的语句上");
    }
}

/// A name that is nowhere defined is a mistake in the statement that asks for
/// the point, so the message points there and not at the top of the file.
#[test]
fn a_missing_point_name_is_reported_on_its_own_line() {
    let d = diags("line (0, 0) (1, 0);\nline (a) (1, 1) stroke=text;");
    assert_eq!(d[0].line, 2, "{}", d[0]);
    assert!(d[0].msg.contains("No point named `a`"), "{}", d[0]);
}

/// The column counts characters, one per character, however long the token it
/// lands on: a word, a number and a string each used to advance the column by
/// one more than their length, so every diagnostic after them was off by the
/// number of tokens before it.
#[test]
fn a_column_counts_characters() {
    for (src, line, col) in [
        ("rect bogus=1 (0, 0) (10, 10);", 1, 6),
        ("circle (0, 0) r=5 bogus=1;", 1, 19),
        ("rect (0, 0) (10, 10) bogus=1;", 1, 22),
        ("text (0, 0) \"abc\" bogus=1;", 1, 19),
        ("rect (0, 0) (10, 10) #zzz=1;", 1, 23),
        // The same on a later line: the column restarts at the newline.
        ("point (0, 0) name=a;\npoint (1, 1) name=b bogus=2;", 2, 21),
    ] {
        let d = diags(src);
        assert_eq!((d[0].line, d[0].col), (line, col), "{src} → {}", d[0]);
    }
}

// ---------------------------------------------------------------- 算术

use helixlang::{Var, Vars, compile_with};

/// A `let` and a `$()` fold before parsing, so the parser only ever reads a
/// number — which is what keeps the IR, the diagnostics and the font subset
/// exactly where they were.
#[test]
fn a_let_folds_into_the_number_the_statement_writes() {
    let fig = ok("let bar = (100 - 20) / 2;\nrect (0, 0) ($( $bar ), 10) fill=gap;");
    let Item::Rect { max, .. } = &fig.items[0] else {
        panic!("应该是一个矩形");
    };
    assert_eq!(max.x, 40.0);
}

/// 一行一份：`let … for n` 是一串数，语句按它复制，`$i` 是这一份的号。
#[test]
fn a_run_of_rows_is_one_let_and_one_statement() {
    let fig = ok("let row = 100 - ( $i - 1 ) * 30 for 3;\n\
         rect (0, $row) (10, $( $row + 1 )) fill=gap;");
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
        "let row = 400 - ( $i - 1 ) * 20 for $rows;\ntext (0, $row) $names size=12 anchor=west;",
        &vars,
    )
    .expect("应该编译得过");
    assert_eq!(fig.items.len(), 4);
}

#[test]
fn an_empty_run_removes_only_the_statement_that_uses_it() {
    let mut vars = Vars::new();
    vars.insert("radii".to_string(), Var::Nums(Vec::new()));
    let fig = compile_with("circle (0, 0) r=$radii;\ncircle (20, 0) r=5;", &vars)
        .expect("空序列只应省略引用它的语句");
    assert_eq!(fig.items.len(), 1);
    assert!(matches!(fig.items[0], Item::Circle { r: 5.0, .. }));
}

/// 一列有几项，是这一列自己的事：`count( $列 )`。
///
/// 调用方交了一列，就不该再交一次它的长度——两处说的同一个数，迟早有一处忘改，
/// 而图的错误是"画到数据外面去"。
#[test]
fn a_count_is_the_length_of_the_run_it_names() {
    let mut vars = Vars::new();
    vars.insert("tops".to_string(), Var::Nums(vec![100.0, 70.0, 40.0]));
    let fig = compile_with(
        "let n = count( $tops );\nlet row = $( $n * 10 ) for $n;\nrect (0, $row) (10, $( $row + 1 )) fill=gap;",
        &vars,
    )
    .expect("应该编译得过");
    assert_eq!(fig.items.len(), 3, "三行，与那一列一样长");
    // 第一个矩形画在 `$n * 10` 上——`count` 是 3，不是 30。
    let tops: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { min, .. } => Some(min.y),
            _ => None,
        })
        .collect();
    assert_eq!(tops.len(), 3);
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
        "let ordered = sort( $rows, at );\n\
         let first = item( $ordered, 0 );\n\
         let second = item( $ordered, 1 );\n\
         let third = item( $ordered, 2 );\n\
         text (0, 0) $first:name;\n\
         text (0, 10) $second:name;\n\
         text (0, 20) $third:name;",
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

/// `count` 只认整条右端是一列的名字；算式不收，也不会悄悄吞掉别的写法。
#[test]
fn a_count_of_an_expression_is_refused() {
    let mut vars = Vars::new();
    vars.insert("tops".to_string(), Var::Nums(vec![100.0, 70.0, 40.0]));
    let diags = compile_with("let n = count( $tops ) + 1;\ntext (0, 0) $n;", &vars)
        .expect_err("`+ 1` 不是一列的长度");
    assert!(
        diags.iter().any(|d| d.to_string().contains("count")),
        "诊断要点名 `count`：{diags:?}"
    );
}

/// 份数也可以直接写成一摞值：一列有几个，就复制几份。
///
/// 文件里已经有这一列时，再让调用方另交一个「几项」是同一个数说两遍；`for` 收一摞
/// 值就是在说「一列一列地来」，和语句那边的规则是一样的。
#[test]
fn the_number_of_copies_can_be_a_run_itself() {
    let mut vars = Vars::new();
    vars.insert("tops".to_string(), Var::Nums(vec![100.0, 70.0, 40.0]));
    let fig = compile_with(
        "let row = $( $tops + 5 ) for $tops;\nrect (0, $row) (10, $( $row + 1 )) fill=gap;",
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
        "let inner = $( 0.100 * $radius );\nlet outer = $( 0.245 * $radius );\n\
         let rows = $( $i * 10 ) for 4;\n\
         circle (0, 0) r=$outer fill=gap;",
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

/// `$i` 在一份里就是这一份的号，从头数起是 1。
#[test]
fn the_copy_number_starts_at_one() {
    let fig = ok("let n = $i for 3;\nrect (0, $n) (1, $( $n + 100 )) fill=gap;");
    let bottoms: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { max, .. } => Some(max.y),
            _ => None,
        })
        .collect();
    assert_eq!(bottoms, vec![101.0, 102.0, 103.0]);
    let fig = ok("let n = $i;\ncircle ($n, 0) r=1;");
    let Item::Circle { center, .. } = &fig.items[0] else {
        panic!("应该是一个圆");
    };
    assert!((center.x - 1.0).abs() < 1e-4, "{center:?}");
}

/// `anchor=west` 指的是一行盒子西边的中点：纵向挪到行心，横向仍贴左。
#[test]
fn a_compass_anchor_places_a_line_by_its_edge() {
    let fig = ok("text (0, 0) \"x\" size=10 anchor=west;");
    let Item::Text { pos, .. } = &fig.items[0] else {
        panic!("应该是一段文字");
    };
    let want = -(helixlang::font::ascent() - helixlang::font::descent()) * 0.5 * 10.0;
    assert!((pos.y - want).abs() < 1e-4, "{} vs {want}", pos.y);
}

/// 没写 `anchor` 就还是基线、贴左：老图一个像素都不动。
#[test]
fn text_still_lands_on_its_baseline_by_default() {
    let fig = ok("text (0, 0) \"x\" size=10;");
    let Item::Text { pos, .. } = &fig.items[0] else {
        panic!("应该是一段文字");
    };
    assert_eq!(pos.y, 0.0);
    assert!(err("text (0, 0) \"x\" anchor=middle;").contains("`anchor=middle`"));
}

/// `rotate=` 把一段字在原地转过来：中轴是它自己那个盒子的中心，宽高跟着换。
#[test]
fn a_turned_run_turns_in_place() {
    let flat = ok("text (0, 0) \"abc\" size=10 mono anchor=center;");
    let up = ok("text (0, 0) \"abc\" size=10 mono anchor=center rotate=90;");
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
    let fig = ok("text (0, 0) \"x\" rotate=30;\ntext (0, 20) \"x\";");
    let turns: Vec<f32> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { rotate, .. } => Some(*rotate),
            _ => None,
        })
        .collect();
    assert_eq!(turns, vec![30.0, 0.0]);
    let grouped = ok("group rotate=30 {\n  text (0, 0) \"x\" rotate=10;\n}");
    let Item::Text { rotate, .. } = &grouped.items[0] else {
        panic!("应该是一段文字");
    };
    assert!((rotate - 40.0).abs() < 1e-4, "{rotate}");
}

/// 文字没有透明度：这个键会被当成样式收下，然后丢掉——句子编得出来，画面
/// 不动，作者对着一条本该消失的行看。淡写在颜色上，不出现就交空串。
#[test]
fn a_run_has_no_opacity() {
    let message = err("text (0, 0) \"x\" opacity=0;");
    assert!(message.contains("opacity"), "{message}");
    // 颜色上的 alpha 还是可以的：那是同一件事说得出的那个写法。
    ok("text (0, 0) \"x\" color=text_dim@0.4;");
    // 从样式继承来的也一样：解析器看不见它，编译这一遍要拦下。
    let message = err("style dim = opacity=0.4; text (0, 0) \"x\" style=dim;");
    assert!(message.contains("opacity"), "{message}");
    // 公式也没有这个键：它同样会收下一个不读的样式。
    let message = err("math (0, 0) \"x\" opacity=0.5;");
    assert!(message.contains("opacity"), "{message}");
}

/// 只属于文字的键，写在别处要报错；`rotate` 是其中之一。
#[test]
fn a_turn_is_not_a_key_of_a_line() {
    let message = err("line (0,0) (10,0) rotate=30;");
    assert!(message.contains("rotate"), "{message}");
}

/// 文字槽也收数：几位小数、补几位、前面加什么，都由这一句说，调用方不必先把它拼成字。
#[test]
fn a_text_slot_prints_a_number_the_way_the_statement_says() {
    let fig = ok("text (0, 0) 0.083333 decimals=2;\n\
         text (0, 10) 1 decimals=0 pad=2 prefix=\"L\";\n\
         text (0, 20) 0.4 decimals=2 prefix=\"+\";\n\
         text (0, 30) 12;");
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
    let fig = ok("text (0, 0) 0.05 format=p;\n\
         text (0, 10) 0.00002 format=p;\n\
         text (0, 20) 0.003361 format=sci;\n\
         text (0, 30) 0.00000112 format=sci;\n\
         text (0, 40) -0.003361 format=sci;\n\
         text (0, 50) -0.00000112 format=sci;\n\
         text (0, 60) 1234567 format=si;\n\
         text (0, 70) 1500 format=si;\n\
         text (0, 80) 1500000000000 format=bases;\n\
         text (0, 90) 2000000000 format=bases;\n\
         text (0, 100) -1234567 format=si;\n\
         text (0, 110) -1500000000000 format=bases;\n\
         text (0, 120) 1e30 format=bases;\n\
         text (0, 130) 6 format=plain;\n\
         text (0, 140) 32.5 format=plain;\n\
         text (0, 150) 0 format=plain;");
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

/// 印法自己定小数位，所以 `decimals=` 是冲突而不是覆盖；不认识的印法要点名。
#[test]
fn a_format_is_chosen_not_guessed() {
    let clash = err("text (0, 0) 0.05 format=p decimals=2;");
    assert!(clash.contains("decimals"), "{clash}");
    let unknown = err("text (0, 0) 0.05 format=percent;");
    assert!(unknown.contains("No format named"), "{unknown}");
}

/// 一张表按概率加权相加出来的分数：四位够（`1/16` 是 `0.0625`），整整一格
/// 不该带 `.0`。两位会把它印成 `0.06`，`decimals=` 会把 `-1` 印成 `-1.0`——
/// 前一个是精度，后一个是小数位，两种都不是这个数的写法。
#[test]
fn a_sum_keeps_its_four_places_and_drops_a_whole_one() {
    let fig = ok("text (0, 0) 0.0625 format=num;\n\
         text (0, 10) -1 format=num;\n\
         text (0, 20) 0 format=num;\n\
         text (0, 30) 0.5 format=num;\n\
         text (0, 40) -0.1875 format=num;\n\
         text (0, 50) -0.000001 format=num;");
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
    let fig = ok("text (0, 0) 0.25 format=signed;\n\
         text (0, 10) -0.18 format=signed;\n\
         text (0, 20) 0 format=signed;\n\
         text (0, 30) 0.6432 format=signed;");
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
    let fig = ok("text (0, 0) 1 format=tally;\n\
         text (0, 10) -2 format=tally;\n\
         text (0, 20) 0 format=tally;\n\
         text (0, 30) 2.4 format=tally;\n\
         text (0, 40) 1267650600228229401496703205376.0 format=tally;\n\
         text (0, 50) -1267650600228229401496703205376.0 format=tally;");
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

/// 表盘读数与数量读数要的是两件事：一个说"就印两位"，一个说"最多两位"。
/// `decimals=2` 下 0.4 是 `0.4`，`fixed=2` 下 0.4 是 `0.40`——账本那一列的
/// 两位数要对齐，靠的是后者。
#[test]
fn a_dial_keeps_its_places_and_a_quantity_drops_them() {
    let fig = ok("text (0, 0) 0.4 decimals=2;\n\
         text (0, 10) 0.4 fixed=2;\n\
         text (0, 20) 1 fixed=2;\n\
         text (0, 30) 0.4567 fixed=2;\n\
         text (0, 40) 12 fixed=0;");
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
    let clash = err("text (0, 0) 0.05 fixed=2 decimals=2;");
    assert!(clash.contains("fixed"), "{clash}");
    let with_form = err("text (0, 0) 0.05 format=p fixed=2;");
    assert!(with_form.contains("fixed"), "{with_form}");
}

// Numeric formatting keeps the existing conversion rules, checking limits first.
#[test]
fn numeric_format_places_have_limits_and_truncate() {
    let fig = ok("text (0,0) 1.234 fixed=-2; text (0,20) 1.234 decimals=1.9;
        text (0,40) 1 pad=2.9 decimals=0; text (0,60) 1 pad=-2 decimals=0;
        text (0,80) 1.234 decimals=-1; text (0,100) 1.234 fixed=1.9;");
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
        ok(&format!("text (0,0) 1 {key}={limit};"));
        let message = err(&format!("text (0,0) 1 {key}={limit}.1;"));
        assert!(
            message.contains(key) && message.contains("allows at most"),
            "{message}"
        );
    }
}

/// 一条 p 值轴、一条期望次数轴、一条深度轴都按十进位等距：位置要 `log10` 才成比例。
#[test]
fn logarithms_and_exponents_are_part_of_the_arithmetic() {
    let fig = ok("text (0, 0) $( log10(1000) ) decimals=0;\n\
         text (0, 10) $( log10(0.001) ) decimals=0;\n\
         text (0, 20) $( ln(exp(2)) ) decimals=0;\n\
         text (0, 30) $( exp(0) ) decimals=0;");
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(printed, vec!["3", "-3", "2", "1"]);
    // 对数只对正数：0 与负数报错，不返回一个读不出来的数。
    assert!(err("text (0, 0) $( ln(0) );").contains("ln"));
    assert!(err("text (0, 0) $( log10(-1) );").contains("log10"));
    assert!(err("text (0, 0) $( exp(1000) );").contains("exp"));
}

/// 一串数里有的行还是空：`""` 照旧，`decimals`/`prefix` 不会漏给编译器。
#[test]
fn a_text_slot_takes_a_string_and_consumes_the_number_keys() {
    let fig = ok("text (0, 0) \"\" decimals=2 prefix=\"+\";");
    let Item::Text { text, .. } = &fig.items[0] else {
        panic!("应该是一段文字");
    };
    assert_eq!(text, "");
}

/// 既没字也没数：说清楚这一句该写成什么。
#[test]
fn a_text_slot_needs_something_to_print() {
    let msg = err("text (0, 0) size=10;");
    assert!(msg.contains("requires one string or number"), "{msg}");
    let both = err("text (0, 0) \"a\" 1 decimals=0;");
    assert!(
        both.contains("cannot contain both a string and a number"),
        "{both}"
    );
}

/// `let` 不留给解析器，但行号要留住：错在第 4 行就得说第 4 行。
#[test]
fn a_definition_keeps_the_lines_under_it_where_they_were() {
    let msg = err("let a = 1;\nlet b = 2;\nlet c = 3;\ncircle (0, 0) r=1 missing=1;");
    assert!(msg.starts_with("4:"), "{msg}");
}

/// 名字只在这一张图里，错了要说清楚错在哪个名字。
#[test]
fn a_definition_is_checked_when_it_is_written() {
    assert!(err("let a = $nope + 1;").contains("`nope`"));
    assert!(err("let a = 1;\nlet a = 2;").contains("already defined earlier"));
    assert!(err("let i = 1;").contains("is reserved"));
    assert!(err("let = 1;").contains("is not a name"));
    assert!(err("let a = 1 / 0;").contains("Division by zero"));
    assert!(err("let a = 1 for -1;").contains("number of copies"));
}

/// 算式里只能有一个数：一串值要靠 `$i` 一份一份拿，不能整个进算式。
#[test]
fn an_expression_takes_one_number_and_not_a_column() {
    let mut vars = Vars::new();
    vars.insert("run".to_string(), Var::Nums(vec![1.0, 2.0]));
    let msg = match compile_with("let a = $run * 2;", &vars) {
        Ok(_) => panic!("应该报错"),
        Err(diags) => diags.iter().map(|d| d.to_string()).collect::<String>(),
    };
    assert!(msg.contains("is a run"), "{msg}");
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

/// 值位置上可以取一：`pick( 条件, 这一个, 那一个 )`。
///
/// 这是"图需要挑一个名字"的唯一写法。条件是一条算式，所以 `>`、`&&` 都能写；
/// 两臂是名字，于是颜色不必先在调用方那里挑好再当一列交上来。
#[test]
fn a_value_can_be_chosen_between_two_names() {
    let fig = ok("rect (0, 0) (10, 10) fill=pick( 1 < 2, accent, gap );");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    assert_eq!(
        ink(style.fill),
        Some(helixlang::palette::get("accent").expect("a colour"))
    );

    let fig = ok("rect (0, 0) (10, 10) fill=pick( 2 < 1, accent, gap );");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    assert_eq!(
        ink(style.fill),
        Some(helixlang::palette::get("gap").expect("a colour"))
    );
}

/// 两臂里也能有 `$`，所以一条按行取色的语句不必先在调用方那里摊成两列。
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
        "rect (0, 0) (10, 10) fill=pick( $rows:n > 0.5, accent, gap );",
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

/// 一条 `pick` 里再嵌一条：两个判断就是一个四选一。
#[test]
fn a_pick_can_be_an_arm_of_a_pick() {
    let fig = ok("rect (0, 0) (10, 10) fill=pick( 1, pick( 0, warm, match ), miss );");
    let Item::Rect { style, .. } = &fig.items[0] else {
        panic!("第一个图元应该是矩形");
    };
    assert_eq!(
        ink(style.fill),
        Some(helixlang::palette::get("match").expect("a colour"))
    );
}

/// `pick` 是个名字，不是算式里的函数：参数少一个就报错，报在它自己身上。
#[test]
fn a_pick_says_how_many_things_it_needs() {
    let message = err("rect (0, 0) (10, 10) fill=pick( 1, accent );");
    assert!(message.contains("takes three things"), "{message}");
    // 字符串里那个词还是字：`"pick( … )"` 不会被当成取一。
    let fig = ok("text (0, 0) \"pick( 1, accent )\" size=12 color=text;");
    let Item::Text { text, .. } = &fig.items[0] else {
        panic!("第一个图元应该是字");
    };
    assert_eq!(text, "pick( 1, accent )");
}

/// `pick` 取出的那个名字不带两边的空白——`… )@0.45` 紧跟着写的透明度还算数。
///
/// 名字后面写 `@` 是"这个名字淡一点"，而解析器只在数字紧跟词尾时把 `@` 粘上去；
/// 取一的某一臂一旦把 `)` 前的空格一起交出来，`accent @0.45` 就成了两个记号，
/// 报的是"不认识字符 @"。两臂都是名字，所以交出去之前先掐掉空白。
#[test]
fn a_picked_name_carries_no_blanks() {
    let figure = ok("rect (0, 0) (10, 10) fill=pick( 0, warm, accent )@0.45;");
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
    let fig = ok("rect (0, 0) (10, 10) fill=mix( bg, accent, 0.5 );");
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
    let fig = ok("circle (0, 0) r=10 fill=mix( #ffffff, #ff0000, 0.2 ) stroke=none;");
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
        let src = format!("rect (0, 0) (10, 10) fill=mix( bg, accent, {amount} );");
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
        "rect (0, 0) (10, 10) fill=mix( bg, accent, $rows:t );",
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
    let message = err("rect (0, 0) (10, 10) fill=mix( bg, acent, 0.5 );");
    assert!(message.contains("second color"), "{message}");
    assert!(message.contains("accent"), "{message}");
    let message = err("rect (0, 0) (10, 10) fill=mix( bg, accent );");
    assert!(message.contains("`mix` takes three"), "{message}");
}

/// 零号字就是不画：`net` 用 `width()` 量出名字比条宽，把字号乘成 0。
#[test]
fn a_zero_size_text_is_not_written() {
    let fig = ok(
        "let wide = 0;\ntext (0, 0) \"A1 860\" size=$( 15 * $wide );\nrect (0, 0) (10, 10) fill=accent;",
    );
    assert_eq!(fig.items.len(), 1, "零号字不留在 IR 里");
    let svg = helixlang::svg::to_svg(&fig);
    assert!(!svg.contains("<text"), "{svg}");
    assert!(svg.contains("<rect"), "别的照写：{svg}");

    let fig = ok("let wide = 1;\ntext (0, 0) \"A1 860\" size=$( 15 * $wide );");
    assert!(helixlang::svg::to_svg(&fig).contains("font-size=\"15\""));
}

// ---- 坐标代数 ----

/// 一条 `line` 从原点画到那个坐标，末端就是它的位置。传入的是括号里的内容。
fn ends_at(inside: &str) -> (f32, f32) {
    let fig = ok(&format!("line (0,0) ({inside}) stroke=text;"));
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

/// 手册那两个例子照抄：`|-` 取左边的 x、右边的 y，`-|` 取右边的 x、左边的 y。
#[test]
fn a_coordinate_borrows_one_axis_from_each_side() {
    near(ends_at("2, 1 |- 3, 4"), (2.0, 4.0));
    near(ends_at("3, 4 -| 2, 1"), (2.0, 4.0));
}

#[test]
fn a_coordinate_can_be_shifted_by_a_literal_pair() {
    near(ends_at("10, 20 + (0, 6)"), (10.0, 26.0));
    near(ends_at("10, 20 + (-4, -3)"), (6.0, 17.0));
}

/// `!t!` 走的是线段，`t` 在两端之外就落在延长线上。
#[test]
fn partway_walks_a_segment_and_its_extension() {
    near(ends_at("0, 0 ! 0.5 ! 10, 4"), (5.0, 2.0));
    near(ends_at("0, 0 ! -1 ! 10, 4"), (-10.0, -4.0));
    near(ends_at("0, 0 ! 2 ! 10, 4"), (20.0, 8.0));
}

/// 算子左结合：链就是括号，括号不是链。
#[test]
fn operators_run_left_to_right() {
    // 先到 (60, 0)，再取 y=40。
    near(ends_at("0, 0 -| 60, 70 |- 10, 40"), (60.0, 40.0));
    near(ends_at("0, 0 -| 10, 40 + (5, 5)"), (15.0, 5.0));
}

/// 算子在局部坐标里做，整条坐标再走 group 的变换：组转了，`-|` 的两条线也跟着转。
#[test]
fn operators_work_in_the_frame_of_the_group() {
    let fig = ok("group at=(100, 100) rotate=90 {\
                  point (0, 0) name=o; point (10, 0) name=p;\
                  line (0,0) (o -| p) stroke=text; }");
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!("第一个图元应该是线");
    };
    // 局部 (10, 0) 转 90° 是 (0, 10)，再平移到 (100, 110)。
    near((pts[1].x, pts[1].y), (100.0, 110.0));
}

#[test]
fn a_broken_coordinate_says_what_the_operator_wanted() {
    assert!(err("line (a -| 3) (1,1);").contains("Invalid syntax here"));
    assert!(err("line (0,0) (a ! 0.5 1,1);").contains("Invalid syntax here"));
    ok("line (0,0) (10, 20 + 6);");
    assert!(err("line (0,0) (10, 20 + );").contains("syntax"));
    assert!(err("line (0,0) (o | p);").contains("Invalid syntax here"));
}

/// `-|` and `|-` take one coordinate on the right, not a nested chain.
#[test]
fn an_orthogonal_operand_is_one_coordinate_not_a_nested_chain() {
    for source in [
        "line (0, 0) (a -| (b -| c));",
        "line (0, 0) (a |- (b |- c));",
    ] {
        assert!(err(source).contains("Invalid syntax here"), "{source}");
    }
}

/// `text` and `math` take a single place, not a step from a previous point;
/// the relative form is refused with the same diagnostic as other shapes.
#[test]
fn a_text_or_math_position_refuses_a_relative_step() {
    for source in ["text +(10, 10) \"hi\";", "math ++(10, 10) \"x\";"] {
        let message = err(source);
        assert!(
            message.contains("`++` and `+` measure from the previous point"),
            "{source}: {message}"
        );
    }
}

// ---- 形状锚点 ----

/// 一个盒子的九个方位：四边中点是边的中点，不是包住它的盒子的角。
#[test]
fn a_rect_has_nine_anchors() {
    let fig = ok("rect (0, 40) (100, 0) name=b;\n\
                  line (b.north) (b.south) stroke=text;\n\
                  line (b.west) (b.east) stroke=text;\n\
                  line (b.center) (b.north_east) stroke=text;");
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

/// 圆的方位落在圆上，不是外接方框的角；`(c)` 是圆心。
#[test]
fn a_circle_puts_its_anchors_on_the_rim() {
    let fig = ok("circle (10, 10) r=5 name=c;\nline (c.north) (c.east) stroke=text;");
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
        "group at=(0, 0) rotate=90 { rect (0, 0) (100, 40) name=b; }\n\
                  line (b.north) (b.center) stroke=text;",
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
        err("rect (0,0) (10,10) name=b; line (b, 0.5) (0,0);")
            .contains("has anchors but no endpoints or path parameter")
    );
    assert!(err("point (0,0) name=p; line (p.west) (0,0);").contains("is a point"));
    let message = err("rect (0,0) (10,10) name=b; line (b.middle) (0,0);");
    assert!(message.contains("available anchors are"), "{message}");
    assert!(message.contains("north"), "要给出方位表：{message}");
}

/// 一个名字只对应一个地方：重名在第二个上就报。
#[test]
fn a_name_belongs_to_one_place() {
    let message = err("point (0,0) name=b; rect (0, 0) (10, 10) name=b;");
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
    // `++` 走完就把那个点留在原地；`+` 不走，后面几步还从同一个点量。
    assert_eq!(
        line_points("line (0, 0) ++(10, 0) ++(0, 10) stroke=text;"),
        vec![P::new(0.0, 0.0), P::new(10.0, 0.0), P::new(10.0, 10.0)]
    );
    assert_eq!(
        line_points("line (0, 0) +(10, 0) +(0, 10) stroke=text;"),
        vec![P::new(0.0, 0.0), P::new(10.0, 0.0), P::new(0.0, 10.0)]
    );
    // 混着写：`+` 那一步不改变基准，所以第二个 `++` 仍然从 (10, 0) 量。
    assert_eq!(
        line_points("line (0, 0) ++(10, 0) +(0, 10) ++(10, 0) stroke=text;"),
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
    let pts = line_points("group rotate=90 { line (0, 0) ++(10, 0) stroke=text; }");
    near((pts[0].x, pts[0].y), (0.0, 0.0));
    near((pts[1].x, pts[1].y), (0.0, 10.0));
}

#[test]
fn a_step_from_a_shape_measures_from_its_centre() {
    // 形状名后面的一步从中心量，不是从线停下的边界点量（手册 `:441`）：
    // 盒子中心 (70, 80)、半高 20，往上一走 50 就落在 130，不是 150。
    let fig = ok("rect (40, 60) (100, 100) name=r;\nline (r) ++(0, 50) stroke=text;");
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
    let fig = ok("curve (10, 0) +(20, 0) +(0, 20) (30, 30) stroke=text;");
    let Item::Curve { p0, c1, c2, p3, .. } = &fig.items[0] else {
        panic!("第一个图元应该是曲线");
    };
    assert_eq!(*p0, P::new(10.0, 0.0));
    assert_eq!(*c1, P::new(30.0, 0.0));
    assert_eq!(*c2, P::new(30.0, 50.0));
    assert_eq!(*p3, P::new(30.0, 30.0));

    let fig = ok("curve (10, 0) (20, 0) (20, 10) +(10, 0) stroke=text;");
    let Item::Curve { p3, .. } = &fig.items[0] else {
        panic!("第一个图元应该是曲线");
    };
    assert_eq!(*p3, P::new(20.0, 0.0));
}

#[test]
fn a_step_needs_a_point_in_front_of_it() {
    let message = err("line ++(10, 0) (20, 0);");
    assert!(message.contains("previous point"), "{message}");

    let message = err("circle ++(10, 0) r=5;");
    assert!(
        message.contains("allowed only at coordinate positions"),
        "{message}"
    );

    let message = err("point (0, 0) name=p;\nline (0, 0) ++(p);");
    assert!(message.contains("pair of numbers"), "{message}");
}

/// `(turn -45: 60)`：转的是**刚走过那一截**的朝向，不是纸上的横轴。手册那张
/// 折线图（`pgfmanual-en-tikz-coordinates.tex:974`）：先右上 45°，再顺时针转 45°
/// 走成平，再顺时针转 30° 往下走。
#[test]
fn a_turn_measures_from_the_segment_behind_it() {
    let pts = line_points("line (0, 0) (100, 0) (turn -45: 60) stroke=text;");
    near((pts[1].x, pts[1].y), (100.0, 0.0));
    near((pts[2].x, pts[2].y), (100.0 + 42.4264, -42.4264));

    let pts =
        line_points("line (0, 0) (100, 100) (turn -45: 60) (turn -30: 60) stroke=text;");
    near((pts[2].x, pts[2].y), (160.0, 100.0));
    near((pts[3].x, pts[3].y), (160.0 + 51.9615, 100.0 - 30.0));
}

/// 一对数也在转过的框里量：`(turn 10, 10)` 是"顺着刚才的走向 10、朝左手 10"。
/// 竖着走时左手是纸上的 −x，所以这一步落在左上。
#[test]
fn a_turn_takes_a_pair_in_the_turned_frame() {
    let pts = line_points("line (0, 0) (100, 0) (turn 10, 10) stroke=text;");
    near((pts[2].x, pts[2].y), (110.0, 10.0));

    let pts = line_points("line (0, 0) (0, 100) (turn 10, 10) stroke=text;");
    near((pts[2].x, pts[2].y), (-10.0, 110.0));
}

/// 转过的组里，那一截与步子都跟着转：组的 `rotate=90` 转的是整幅图，`turn` 问的
/// 是这一截自己的朝向，两者不该叠两次。
#[test]
fn a_turn_turns_with_the_group_around_it() {
    let pts =
        line_points("group rotate=90 { line (0, 0) (10, 0) (turn 0: 20) stroke=text; }");
    near((pts[1].x, pts[1].y), (0.0, 10.0));
    near((pts[2].x, pts[2].y), (0.0, 30.0));
}

/// 它要两个点：一个给位置，一个给朝向。只有起点时说"前面要有两个点"；零点之间
/// 没有朝向；不在 `line` 的坐标或 `curve` 的控制点上则没有"刚走过的一截"。
#[test]
fn a_turn_needs_a_segment_behind_it() {
    let message = err("line (0, 0) (turn 0: 60);");
    assert!(message.contains("needs two preceding points"), "{message}");

    let message = err("line (0, 0) (0, 0) (turn 0: 60);");
    assert!(message.contains("same point"), "{message}");

    let message = err("circle (turn 0: 5) r=3;");
    assert!(
        message.contains("allowed only at coordinate positions"),
        "{message}"
    );

    // `curve` 的控制点收 `turn`（`tests/turn.rs`）：这一句错在它前面没有一笔，
    // 不在它写错了位置。
    let message = err("curve (0, 0) (10, 10) (20, 20) (turn 0: 5);");
    assert!(message.contains("previous statement"), "{message}");
}

/// 一个只装得进 `f64` 的数，坐标里没有它：`f32` 的顶点会是 `inf`，写出端照着印。
#[test]
fn a_number_too_large_for_the_drawing_is_reported() {
    let big = format!("{}.0", "9".repeat(40));
    let message = err(&format!("line (0, 0) ({big}, 0);"));
    assert!(message.contains("outside the drawable range"), "{message}");
}

/// 字号乘出的是宽度：零或负数不是"更小的字"，量不出可读的一行。
#[test]
fn a_font_size_has_to_be_positive() {
    let message = err("rect (0, 0) (10, 10) text=\"x\" font=-5;");
    assert!(message.contains("positive number"), "{message}");
}

// Padding counts digits, and repeated format keys keep their first value.
#[test]
fn signed_padding_and_repeated_format_keys_follow_the_contract() {
    let fig = ok(r#"text (0,0) 1 format=signed pad=3;
        text (0,20) -1 format=signed pad=3;
        text (0,40) 1 decimals=0 decimals=2;
        text (0,60) 1 fixed=1 fixed=2;
        text (0,80) 1 decimals=0 pad=2 pad=3 prefix="A" prefix="B";
        text (0,100) 1 format=plain format=signed;"#);
    let printed: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(printed, ["+001.000", "-001.000", "1", "1.0", "A01", "1"]);
}

// Source identifiers accept Unicode letters and hyphenated word segments.
#[test]
fn source_names_accept_unicode_and_hyphenated_segments() {
    ok("point (10,20) name=原点; circle (原点) r=4;
        point (30,20) name=left-node; circle (left-node) r=4;");
}

// Geometry keys parsed before compilation obey the same first-key rule.
#[test]
fn repeated_bend_keys_keep_the_first_value() {
    for key in [
        "angle",
        "out",
        "in",
        "looseness",
        "outloose",
        "inloose",
        "mindist",
    ] {
        let once = ok(&format!("bend (0,0) (100,0) {key}=1;"));
        let repeated = ok(&format!("bend (0,0) (100,0) {key}=1 {key}=9;"));
        assert_eq!(
            helixlang::svg::to_svg(&once),
            helixlang::svg::to_svg(&repeated),
            "{key}"
        );
    }
}

// Parse-time keys must agree with compiler-time first-key precedence.
#[test]
fn repeated_parse_time_keys_keep_the_first_value() {
    for (source, extra) in [
        ("parabola (0,0) (100,40) height=10", "height=30"),
        ("brace (0,0) (100,0) amp=10 aspect=0.3", "amp=20 aspect=0.7"),
        (
            "arc center=(0,0) r=30 from=0 to=90",
            "center=(10,10) r=40 from=20 to=160",
        ),
        (
            "wedge center=(0,0) inner=10 outer=30 from=0 to=90",
            "inner=15 outer=40 from=20 to=160",
        ),
        ("grid (0,0) (100,100) step=20", "step=40"),
        ("circle (0,0) r=20", "r=30"),
        ("point (0,0) name=a dot", "name=b"),
        (
            "bbox (0,0) (100,100); trim left=10 right=90",
            "left=20 right=80",
        ),
    ] {
        let first = ok(&format!("{source};"));
        let repeated = ok(&format!("{source} {extra};"));
        assert_eq!(first.names, repeated.names, "{source}");
        assert_eq!(
            helixlang::svg::to_svg(&first),
            helixlang::svg::to_svg(&repeated),
            "{source}"
        );
    }
}

// Named intersections, through circles and edge arms share the same rule.
#[test]
fn repeated_named_geometry_keys_keep_the_first_value() {
    for (source, extra) in [
        (
            "point (20,0) name=a; point (40,0) name=b; circle (0,0) through=a",
            "through=b",
        ),
        (
            "circle (0,0) r=30 name=a; circle (30,0) r=30 name=b; meet (a) (b) take=above name=p",
            "take=below name=q",
        ),
        ("parabola (0,0) (100,40) apex=(50,60)", "apex=(40,80)"),
    ] {
        let first = ok(&format!("{source};"));
        let repeated = ok(&format!("{source} {extra};"));
        assert_eq!(first.names, repeated.names, "{source}");
        assert_eq!(
            helixlang::svg::to_svg(&first),
            helixlang::svg::to_svg(&repeated),
            "{source}"
        );
    }
    let first = ok("edges (0,0) { (100,0) angle=20; }");
    let repeated = ok("edges (0,0) { (100,0) angle=20 angle=40; }");
    assert_eq!(
        helixlang::svg::to_svg(&first),
        helixlang::svg::to_svg(&repeated)
    );
    assert!(err("circle (0,0) r=bad r=20;").contains("r="));
}

// Unused syntax must fail instead of disappearing from the drawing.
#[test]
fn unused_strings_coordinates_and_circle_radii_are_errors() {
    for source in [
        "line (0,0) (20,20) \"ignored\";",
        "circle (0,0) r=20 \"ignored\";",
        "rect (0,0) (20,20) \"ignored\";",
        "point (0,0) name=a \"ignored\";",
        "arc (100,100) center=(0,0) r=20 from=0 to=90;",
        "wedge (100,100) center=(0,0) inner=0 outer=20 from=0 to=90;",
        "circle (0,0) r=bad text=\"x\";",
        "circle (0,0) r text=\"x\";",
    ] {
        err(source);
    }
}

#[test]
fn explicit_circle_radii_must_be_positive() {
    for radius in ["0", "-2"] {
        let message = err(&format!("circle (0,0) r={radius};"));
        assert!(
            message.contains("`circle` `r=` requires a positive number"),
            "{message}"
        );
    }
    let message = err("point (0,0) name=c; circle (0,0) through=c;");
    assert!(
        message.contains("`through=` must be at a positive distance from the center"),
        "{message}"
    );
}

#[test]
fn direct_decimal_literals_require_an_integer_part() {
    for src in ["point (-.5,0) name=p;", "circle (0,0) r=1 rotate=-.5;"] {
        assert!(err(src).contains("Invalid syntax here"));
    }
    assert!(err("point (.5,0) name=p;").contains("."));
    let fig =
        ok("point (-0.5,0) name=p; point ($( -.5 ),0) name=q; point (1.0,0) name=r;");
    assert_eq!(fig.names.get("p"), fig.names.get("q"));
}

#[test]
fn folded_coordinates_reject_overflow_hidden_by_comparison_or_min() {
    let huge = "300000000000000000000000000000000000000";
    for expression in [format!("{huge} * 2 > 0"), format!("min({huge} * 2, 1)")] {
        assert!(err(&format!("point ($( {expression} ),0) name=p;")).contains("finite"));
    }
}

#[test]
fn logical_operators_evaluate_both_sides() {
    for expression in ["0 && (1 / 0)", "1 || (1 / 0)"] {
        assert!(
            err(&format!("point ($( {expression} ),0) name=p;"))
                .contains("Division by zero")
        );
    }
}

#[test]
fn pick_checks_bindings_before_evaluating_only_the_selected_arm() {
    ok("rect (0,0) (10,10) fill=pick(1, accent, mix(bg,accent,$(1/0)));");
    ok("rect (0,0) (10,10) fill=pick(0, mix(bg,accent,$(1/0)), accent);");
    assert!(
        err("rect (0,0) (10,10) fill=pick(0, accent, mix(bg,accent,$(1/0)));")
            .contains("Division by zero")
    );
    for source in [
        "rect (0,0) (10,10) fill=pick(1, accent, $missing);",
        "rect (0,0) (10,10) fill=pick(0, $missing, accent);",
    ] {
        assert!(err(source).contains("missing"));
    }
}

#[test]
fn width_measures_interpolated_text_in_definitions_and_statements() {
    use helixlang::{Var, Vars};
    let vars: Vars = [
        ("label".into(), Var::Text("n={n:0}".into())),
        ("n".into(), Var::Num(12.0)),
    ]
    .into_iter()
    .collect();
    let figure = helixlang::compile_with(
        "let measured = width($label,10); point ($(width($label,10)),0) name=p; text (0,0) $label size=10;",
        &vars,
    ).unwrap();
    let expected = f64::from(helixlang::font::Font::builtin().width("n=12", 10.0));
    match figure.lets.get("measured") {
        Some(Var::Num(value)) => assert!((value - expected).abs() < 0.0001),
        other => panic!("没有测得字宽：{other:?}"),
    }
    match figure.names.get("p") {
        Some(helixlang::Place::Point(point)) => {
            assert!((f64::from(point.x) - expected).abs() < 0.0001)
        }
        other => panic!("没有测得坐标：{other:?}"),
    }
    let missing: Vars = [("label".into(), Var::Text("n={missing}".into()))]
        .into_iter()
        .collect();
    for source in [
        "let measured = width($label,10);",
        "point ($(width($label,10)),0) name=p;",
    ] {
        assert!(
            helixlang::compile_with(source, &missing)
                .unwrap_err()
                .iter()
                .any(|d| d.msg.contains("missing"))
        );
    }
}

#[test]
fn copy_index_fields_are_rejected_in_all_numeric_contexts() {
    for source in [
        "let values = $i:field for 2;",
        "let value = $i:field;",
        "point ($( $i:field ),0) name=p;",
        "point ($i:field,0) name=p;",
    ] {
        assert!(err(source).contains("not a record"), "{source}");
    }
    ok("let values = $i for 2; circle ($values,0) r=1;");
    ok("point ($( $i ),0) name=p;");
}

#[test]
fn variable_declarations_require_a_letter_or_underscore_first() {
    for name in ["1x", "١x", "²x"] {
        for source in [
            format!("let {name} = 1;"),
            format!("each ${name} in (1,2) {{ circle (0,0) r=1; }}"),
        ] {
            assert!(helixlang::compile(&source).is_err(), "{source}");
        }
    }
    for name in ["位置", "_x", "x١", "x²"] {
        ok(&format!("let {name} = 1; circle (${name},0) r=1;"));
        ok(&format!(
            "each ${name} in (1,2) {{ circle (${name},0) r=1; }}"
        ));
    }
}

#[test]
fn referenced_variable_names_follow_identifier_rules() {
    use helixlang::{Var, Vars};
    for name in ["1x", "١x", "²x"] {
        let vars: Vars = [
            (name.into(), Var::Num(2.0)),
            ("label".into(), Var::Text(format!("{{{name}}}"))),
        ]
        .into_iter()
        .collect();
        for source in [
            format!("circle (${name},0) r=1;"),
            format!("circle ($( ${name} ),0) r=1;"),
            format!("let value = ${name};"),
            "text (0,0) $label;".into(),
        ] {
            assert!(helixlang::compile_with(&source, &vars).is_err(), "{source}");
        }
        assert!(helixlang::compile_with("circle (0,0) r=1;", &vars).is_ok());
    }
}

#[test]
fn sort_rejects_fields_on_non_record_runs() {
    use helixlang::{Var, Vars};
    for value in [
        Var::Nums(vec![2.0, 1.0]),
        Var::Texts(vec!["b".into(), "a".into()]),
        Var::Words(vec!["b".into(), "a".into()]),
    ] {
        let vars: Vars = [("values".into(), value)].into_iter().collect();
        let diagnostics =
            helixlang::compile_with("let ordered = sort($values, field);", &vars)
                .unwrap_err();
        assert!(diagnostics.iter().any(|d| d.msg.contains("run of records")));
        assert!(helixlang::compile_with("let ordered = sort($values);", &vars).is_ok());
    }
}

#[test]
fn record_operations_validate_field_names_before_reading_rows() {
    use helixlang::{Record, Var, Vars};
    for field in ["bad.field", "bad-field", "1bad"] {
        let row: Record = [(field.into(), Var::Num(1.0)), ("y".into(), Var::Num(2.0))]
            .into_iter()
            .collect();
        for rows in [vec![row], vec![]] {
            let vars: Vars = [("rows".into(), Var::Records(rows))].into_iter().collect();
            for source in [
                format!("let ordered = sort($rows,{field});"),
                format!("let path = points($rows,{field},y);"),
            ] {
                let diagnostics = helixlang::compile_with(&source, &vars).unwrap_err();
                assert!(
                    diagnostics
                        .iter()
                        .any(|d| d.msg.contains("is not a field name")),
                    "{source}: {diagnostics:?}"
                );
            }
        }
        let keys: Record = [(field.into(), Var::Word("open".into()))]
            .into_iter()
            .collect();
        let text: Record = [
            ("key".into(), Var::Word("open".into())),
            ("text".into(), Var::Text("label".into())),
        ]
        .into_iter()
        .collect();
        let vars: Vars = [
            ("keys".into(), Var::Records(vec![keys])),
            ("table".into(), Var::Records(vec![text])),
        ]
        .into_iter()
        .collect();
        let diagnostics = helixlang::compile_with(
            &format!("text (0,0) $table[$keys:{field}]:text;"),
            &vars,
        )
        .unwrap_err();
        assert!(
            diagnostics
                .iter()
                .any(|d| d.msg.contains("is not a field name"))
        );
    }
    let row: Record = [
        ("位置".into(), Var::Num(1.0)),
        ("y_2".into(), Var::Num(2.0)),
    ]
    .into_iter()
    .collect();
    let vars: Vars = [("rows".into(), Var::Records(vec![row]))]
        .into_iter()
        .collect();
    assert!(
        helixlang::compile_with(
            "let ordered = sort($rows,位置); let path = points($rows,位置,y_2);",
            &vars
        )
        .is_ok()
    );
}

#[test]
fn sorting_preserves_input_order_for_signed_zero_ties() {
    use helixlang::{Record, Var, Vars};
    let rows: Vec<Record> = [(0.0, "first"), (-0.0, "second"), (0.0, "third")]
        .into_iter()
        .map(|(value, id)| {
            [
                ("value".into(), Var::Num(value)),
                ("id".into(), Var::Word(id.into())),
            ]
            .into_iter()
            .collect()
        })
        .collect();
    let vars: Vars = [
        ("rows".into(), Var::Records(rows)),
        ("numbers".into(), Var::Nums(vec![0.0, -0.0, 0.0])),
    ]
    .into_iter()
    .collect();
    let figure = helixlang::compile_with(
        "let ordered = sort($rows,value); let numbers_sorted = sort($numbers);",
        &vars,
    )
    .unwrap();
    match figure.lets.get("ordered") {
        Some(Var::Records(rows)) => {
            let ids: Vec<_> = rows
                .iter()
                .map(|row| row.get("id").unwrap().clone())
                .collect();
            assert_eq!(
                ids,
                [
                    Var::Word("first".into()),
                    Var::Word("second".into()),
                    Var::Word("third".into())
                ]
            );
        }
        other => panic!("没有排序结果：{other:?}"),
    }
    match figure.lets.get("numbers_sorted") {
        Some(Var::Nums(values)) => assert_eq!(
            values
                .iter()
                .map(|value| value.to_bits())
                .collect::<Vec<_>>(),
            [0.0f32.to_bits(), (-0.0f32).to_bits(), 0.0f32.to_bits()]
        ),
        other => panic!("没有排序结果：{other:?}"),
    }
}

#[test]
fn nonfinite_caller_values_are_not_silently_replaced_by_zero() {
    use helixlang::{Var, Vars};
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (source, bad) in [
            ("circle ($value,0) r=1;", Var::Num(value)),
            ("circle $value r=1;", Var::Point(value as f32, 0.0)),
            (
                "line $value;",
                Var::Polyline(vec![(0.0, 0.0), (value as f32, 1.0)]),
            ),
            ("circle ($value,0) r=1;", Var::Nums(vec![value as f32])),
            (
                "circle ($value:n,0) r=1;",
                Var::Record([("n".into(), Var::Num(value))].into_iter().collect()),
            ),
        ] {
            let vars: Vars = [("value".into(), bad)].into_iter().collect();
            let diagnostics = helixlang::compile_with(source, &vars).unwrap_err();
            assert!(
                diagnostics.iter().any(|d| d.msg.contains("finite")),
                "{source}: {diagnostics:?}"
            );
            assert!(helixlang::compile_with("circle (0,0) r=1;", &vars).is_ok());
        }
        for template in ["{value}", "{value:.2}", "{value:sci}"] {
            let vars: Vars = [
                ("value".into(), Var::Num(value)),
                ("label".into(), Var::Text(template.into())),
            ]
            .into_iter()
            .collect();
            assert!(helixlang::compile_with("text (0,0) $label;", &vars).is_err());
            assert!(helixlang::vars::interpolate(template, &vars).is_err());
        }
    }
}

#[test]
fn item_requires_a_run_and_an_exact_nonnegative_index() {
    use helixlang::{Var, Vars};
    let vars: Vars = [
        ("values".into(), Var::Nums(vec![10.0, 20.0, 30.0])),
        ("scalar".into(), Var::Num(5.0)),
    ]
    .into_iter()
    .collect();
    for index in ["-.1", ".5", "1.5", "-1", "3", "100000000000000000000"] {
        assert!(
            helixlang::compile_with(
                &format!("let picked = item($values,{index});"),
                &vars
            )
            .is_err(),
            "{index}"
        );
    }
    for index in ["0", "2"] {
        assert!(
            helixlang::compile_with(
                &format!("let picked = item($scalar,{index});"),
                &vars
            )
            .is_err()
        );
    }
    let figure =
        helixlang::compile_with("let picked = item($values,1+1);", &vars).unwrap();
    assert_eq!(figure.lets.get("picked"), Some(&Var::Num(30.0)));
    let figure =
        helixlang::compile_with("let picked = item($values, $i - 1);", &vars).unwrap();
    assert_eq!(figure.lets.get("picked"), Some(&Var::Num(10.0)));
    let vars: Vars = [("values".into(), Var::Nums(vec![7.0; 5002]))]
        .into_iter()
        .collect();
    let figure =
        helixlang::compile_with("let picked = item($values,5000);", &vars).unwrap();
    assert_eq!(figure.lets.get("picked"), Some(&Var::Num(7.0)));
}

#[test]
fn run_operations_reject_nonfinite_numeric_inputs_before_returning_results() {
    use helixlang::{Record, Var, Vars};
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let row: Record = [("x".into(), Var::Num(value)), ("y".into(), Var::Num(1.0))]
            .into_iter()
            .collect();
        let vars: Vars = [
            ("rows".into(), Var::Records(vec![row])),
            ("numbers".into(), Var::Nums(vec![value as f32])),
        ]
        .into_iter()
        .collect();
        for source in [
            "let ordered = sort($rows,x);",
            "let ordered = sort($numbers);",
            "let path = points($rows,x,y);",
        ] {
            let diagnostics = helixlang::compile_with(source, &vars).unwrap_err();
            assert!(
                diagnostics.iter().any(|d| d.msg.contains("finite")),
                "{source}: {diagnostics:?}"
            );
        }
        assert!(helixlang::compile_with("let ordered = sort($rows,y);", &vars).is_ok());
    }
    let row: Record = [
        ("x".into(), Var::Num(f64::MAX)),
        ("y".into(), Var::Num(1.0)),
    ]
    .into_iter()
    .collect();
    let vars: Vars = [("rows".into(), Var::Records(vec![row]))]
        .into_iter()
        .collect();
    assert!(helixlang::compile_with("let path = points($rows,x,y);", &vars).is_err());
    assert!(helixlang::compile_with("let ordered = sort($rows,x);", &vars).is_ok());
}

#[test]
fn keyed_lookup_distinguishes_wrong_key_types_and_preserves_first_match() {
    use helixlang::{Record, Var, Vars};
    {
        let key = Var::Num(1.0);
        let row: Record = [
            ("key".into(), key),
            ("text".into(), Var::Text("label".into())),
        ]
        .into_iter()
        .collect();
        let vars: Vars = [("rows".into(), Var::Records(vec![row]))]
            .into_iter()
            .collect();
        let diagnostics =
            helixlang::compile_with("text (0,0) $rows[open]:text;", &vars).unwrap_err();
        assert!(
            diagnostics
                .iter()
                .any(|d| d.msg.contains("Row 1 has a `key`")
                    && d.msg.contains("not a word")),
            "{diagnostics:?}"
        );
    }
    let rows: Vec<Record> = ["first", "second"]
        .into_iter()
        .map(|text| {
            [
                (
                    "key".into(),
                    if text == "first" {
                        Var::Text("open".into())
                    } else {
                        Var::Word("open".into())
                    },
                ),
                ("text".into(), Var::Text(text.into())),
            ]
            .into_iter()
            .collect()
        })
        .collect();
    let vars: Vars = [("rows".into(), Var::Records(rows))].into_iter().collect();
    let result =
        helixlang::vars::substitute("text (0,0) $rows[open]:text;", &vars).unwrap();
    assert_eq!(result, "text (0,0) \"first\";");
}

#[test]
fn record_sort_uses_full_f64_precision_and_unicode_string_order() {
    use helixlang::{Record, Var, Vars};
    let rows: Vec<Record> = [(1.0 + f64::EPSILON, "upper", "A"), (1.0, "lower", "a")]
        .into_iter()
        .map(|(value, id, label)| {
            [
                ("value".into(), Var::Num(value)),
                ("id".into(), Var::Word(id.into())),
                ("label".into(), Var::Text(label.into())),
            ]
            .into_iter()
            .collect()
        })
        .collect();
    let mut vars: Vars = [("rows".into(), Var::Records(rows))].into_iter().collect();
    vars.insert(
        "strings".into(),
        Var::Texts(vec![
            "é".into(),
            "中".into(),
            "a".into(),
            "e\u{301}".into(),
            "A".into(),
        ]),
    );
    let figure = helixlang::compile_with(
        "let numeric = sort($rows,value); let lexical = sort($strings);",
        &vars,
    )
    .unwrap();
    match figure.lets.get("numeric") {
        Some(Var::Records(rows)) => assert_eq!(
            rows.iter().map(|row| row["id"].clone()).collect::<Vec<_>>(),
            [Var::Word("lower".into()), Var::Word("upper".into())]
        ),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        figure.lets.get("lexical"),
        Some(&Var::Texts(
            vec!["A", "a", "e\u{301}", "é", "中"]
                .into_iter()
                .map(str::to_string)
                .collect()
        ))
    );
}

#[test]
fn rounded_negative_zero_is_written_as_the_zero_coordinate() {
    let figure = helixlang::compile("circle ($( round(-0.2) ),0) r=1;").unwrap();
    let output = helixlang::svg::to_svg(&figure);
    assert!(output.contains("cx=\"0\""), "{output}");
    assert!(!output.contains("cx=\"-0\""), "{output}");
}

#[test]
fn a_run_definition_cannot_hide_one_iteration_overflow_inside_min() {
    let source =
        "let values = min(100000000000000000000000000000000000000 * $i * $i, 1) for 3;";
    let diagnostics = helixlang::compile(source).expect_err("某次迭代溢出必须拒绝整列");
    assert!(
        diagnostics.iter().any(|diag| diag.msg.contains("finite")),
        "{diagnostics:?}"
    );
}
