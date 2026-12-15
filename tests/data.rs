//! 曲线由数据来：`Var::Polyline` 是这门外语里唯一一条"一列点进一条线"的口子。
//!
//! 它现在有 `.hxs` 样本了：`figures/coverage.hxs` 的 53 个点写在 `figures/coverage.tsv`
//! 里，`hxs --data` 把那张表读成一条 `Var::Records`（那条例外已取消，见 `docs/DESIGN.md`）。
//! 这一份留在库里，测的是库那一层：调用方直接交 `Vars`，以及 `points()` 把两列接成
//! 一条线时的四种错法。

use helixlang::{Item, P, Var, Vars, compile_with, record};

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
text (40, 24) \"0\" anchor=base size=11 color=text_dim;
text (340, 24) \"3.0\" anchor=base size=11 color=text_dim;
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
    assert!(message.contains("is a line"), "{message}");
    assert!(
        message.contains("the right side of `=` needs a number"),
        "{message}"
    );
}

/// 一个点的线画不出弧度：一条 `line` 至少两个坐标，报错落在图上那一条。
#[test]
fn a_polyline_of_one_point_is_still_a_broken_line() {
    let mut vars = Vars::new();
    vars.insert("lonely".to_string(), Var::Polyline(vec![(1.0, 2.0)]));
    let diags = compile_with("line $lonely stroke=text;", &vars).expect_err("要报错");
    assert!(
        diags[0]
            .msg
            .contains("`line` requires at least two coordinates"),
        "{}",
        diags[0]
    );
}

/// 一张表：两行，`depth` 故意是倒序的，好看出 `sort` 有没有被 `points` 跟住。
fn table() -> Vars {
    let mut vars = Vars::new();
    vars.insert(
        "t".to_string(),
        Var::Records(vec![
            record([
                ("pos", Var::Num(0.0)),
                ("depth", Var::Num(30.0)),
                ("name", Var::Text("L01".into())),
            ]),
            record([
                ("pos", Var::Num(10.0)),
                ("depth", Var::Num(10.0)),
                ("name", Var::Text("L02".into())),
            ]),
        ]),
    );
    vars
}

fn one_line(figure: &helixlang::Figure) -> &[P] {
    figure
        .items
        .iter()
        .find_map(|item| match item {
            Item::Line { pts, .. } => Some(pts.as_slice()),
            _ => None,
        })
        .expect("图里应该有一条折线")
}

fn complained(source: &str) -> String {
    let diags = compile_with(source, &table()).expect_err("应该报错");
    diags
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

/// `points()` 把两列接成一条线：一行一个点，行序就是点序。
#[test]
fn two_columns_become_one_stroke() {
    let figure = compile_with(
        "let curve = points( $t, pos, depth );\nline $curve stroke=accent;",
        &table(),
    )
    .expect("应该画得出来");
    assert_eq!(one_line(&figure), [P::new(0.0, 30.0), P::new(10.0, 10.0)]);
}

/// 排过序的那一列接出来，就是排过的线：`sort` 给的是同一列的另一次序，
/// `points` 照着它的行序走。
#[test]
fn a_sorted_table_draws_a_sorted_line() {
    let figure = compile_with(
        "let s = sort( $t, depth );\nlet curve = points( $s, pos, depth );\n\
         line $curve stroke=accent;",
        &table(),
    )
    .expect("应该画得出来");
    assert_eq!(one_line(&figure), [P::new(10.0, 10.0), P::new(0.0, 30.0)]);
}

/// 字段名拼错：说的是这张表有哪些字段，不是一个空点。
#[test]
fn a_misspelt_field_lists_the_ones_the_table_has() {
    let message =
        complained("let curve = points( $t, pos, depht );\nline $curve stroke=accent;");
    assert!(message.contains("has no `depht` entry"), "{message}");
    assert!(message.contains("depth"), "{message}");
}

/// 字画不成坐标：说清是哪一列，不悄悄当成 0。
#[test]
fn a_column_of_words_is_not_a_coordinate() {
    let message =
        complained("let curve = points( $t, pos, name );\nline $curve stroke=accent;");
    assert!(message.contains("is a run of text"), "{message}");
    assert!(message.contains("`name`"), "{message}");
}

/// 与 `count` / `sort` / `item` 同族：占满右端，不能加一。
#[test]
fn points_takes_the_whole_right_hand_side() {
    let message = complained(
        "let curve = points( $t, pos, depth ) + 1;\nline $curve stroke=accent;",
    );
    assert!(
        message.contains("must occupy the whole right-hand side"),
        "{message}"
    );
}

/// 表没交进来时说的是"没定值"，不是"写法不对"：前者去补 `--data`，后者去改括号。
#[test]
fn a_call_on_a_missing_table_says_the_name_is_unbound() {
    let diags = compile_with(
        "let curve = points( $coverage, pos, depth );\nline $curve stroke=accent;",
        &Vars::new(),
    )
    .expect_err("要报错");
    let message = diags
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        message.contains("No value was given for `$` variable `coverage`"),
        "{message}"
    );
    assert!(!message.contains("Invalid syntax"), "{message}");
}

/// 只带 `\r` 行尾的表（老 Mac、某些导出工具）也要按行读，不能整份当成一行。
#[test]
fn a_table_with_bare_carriage_return_endings_still_has_rows() {
    let table = helixlang::table::read("x\ty\r1\t2\r3\t4").expect("reads");
    assert_eq!(table.columns, ["x", "y"]);
    let Var::Records(rows) = &table.rows else {
        panic!("a table is a run of records");
    };
    assert_eq!(rows.len(), 2);
}
