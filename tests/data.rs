//! 曲线由数据来：`Var::Polyline` 是这门外语里唯一一条"一列点进一条线"的口子。
//!
//! 这一份没有 `.hxs` 样本，`hxs` 也不绑数据（§3.4 的例外）：基准文件里只能有字面量，
//! 而这条能力的存在意义正是不把采样点写进文件。所以验收落在这里——一张真的数据图，
//! 轴、刻度、折线、峰值的点，全从同一列数长出来。

use helixlang::{Item, P, Var, Vars, compile_with};

fn vars() -> Vars {
    // 四分之三周期的正弦，41 个采样点，单位是从 0 到 300 的像素。
    let points: Vec<(f32, f32)> = (0..=40)
        .map(|k| {
            let x = k as f32 * 7.5;
            let y = 40.0 + 30.0 * (k as f32 * 0.15).sin();
            (x, y)
        })
        .collect();
    let mut vars = Vars::new();
    vars.insert("curve".to_string(), Var::Polyline(points));
    vars
}

const FIGURE: &str = "\
rect (0, 0) (360, 160) fill=bg;
line (40, 40) (40, 140) stroke=border width=1;
line (40, 40) (340, 40) stroke=border width=1;
line $curve stroke=accent width=2 cap=round;
text (40, 24) \"0\" anchor=c size=11 color=text_dim;
text (340, 24) \"3.0\" anchor=c size=11 color=text_dim;
";

fn curve(figure: &helixlang::Figure) -> (&[P], bool) {
    let Some(Item::Line { pts, closed, .. }) = figure
        .items
        .iter()
        .find(|item| matches!(item, Item::Line { pts, .. } if pts.len() > 2))
    else {
        panic!("图里应该有一条折线：{:?}", figure.items.len());
    };
    (pts, *closed)
}

#[test]
fn a_polyline_fills_one_statement_with_a_whole_curve() {
    let figure = compile_with(FIGURE, &vars()).expect("这份图应该能编译");
    let (pts, closed) = curve(&figure);
    assert_eq!(pts.len(), 41, "四十一段，四十一个点");
    assert!(!closed);
    assert_eq!(pts[0], P::new(0.0, 40.0));
    // 第一个峰在 k=10：x=75，y=40+30·sin(1.5)。
    assert!((pts[10].x - 75.0).abs() < 1e-3);
    assert!((pts[10].y - (40.0 + 30.0 * 1.5_f32.sin())).abs() < 1e-3);
    // 它是一条图元，不是四十一条。
    let lines = figure
        .items
        .iter()
        .filter(|i| matches!(i, Item::Line { .. }))
        .count();
    assert_eq!(lines, 3, "两条轴 + 一条曲线");
}

/// 一列点还是老行为：一条语句复制成 N 条。两种变量不混。
#[test]
fn points_still_copy_the_statement() {
    let mut vars = Vars::new();
    vars.insert(
        "p".to_string(),
        Var::Points(vec![(10.0, 10.0), (20.0, 10.0), (30.0, 10.0)]),
    );
    vars.insert(
        "w".to_string(),
        Var::Words(vec!["t1".into(), "t2".into(), "t3".into()]),
    );
    // 复制出来的每条都要有自己的名字：一个名字只对应一个地方。
    let figure =
        compile_with("point $p name=$w dot;", &vars).expect("三个点应该画得出来");
    assert_eq!(figure.items.len(), 3);
    assert!(figure.names.contains_key("t3"));
}

/// 一条线不能当半径：`r=` 那个位置要一个数，而 `$curve` 展开是一串坐标。
#[test]
fn a_polyline_cannot_stand_where_a_number_belongs() {
    let diags = compile_with("circle (10, 10) r=$curve;", &vars()).expect_err("要报错");
    let message = diags
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(message.contains("是一条线"), "{message}");
    assert!(message.contains("`=` 右边要一个数"), "{message}");
}

/// 一个点的线画不出弧度：一条 `line` 至少两个坐标，报错落在图上那一条。
#[test]
fn a_polyline_of_one_point_is_still_a_broken_line() {
    let mut vars = Vars::new();
    vars.insert("lonely".to_string(), Var::Polyline(vec![(1.0, 2.0)]));
    let diags = compile_with("line $lonely stroke=text;", &vars).expect_err("要报错");
    assert!(diags[0].msg.contains("两个坐标"), "{}", diags[0]);
}
