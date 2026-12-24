//! Draw points and a polyline from typed arrays and records.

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

const FIGURE: &str = " draw rect([0, 0],[360, 160]) | fill('bg');
draw line([40, 40],[40, 140]) | stroke('border') | width(1);
draw line([40, 40],[340, 40]) | stroke('border') | width(1);
draw line(@curve) | stroke('accent') | width(2) | cap('round');
draw text([40, 24],\"0\") | anchor('base') | size(11) | color('text_dim');
draw text([340, 24],\"3.0\") | anchor('base') | size(11) | color('text_dim');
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

/// Pair point and name columns without losing a row.
#[test]
fn points_in_an_explicit_loop_have_distinct_names() {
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
    let figure = compile_with(
        "each zip_strict(@p,@w) as [@at,@name] { draw point(@at,@name) | dot(); }",
        &vars,
    )
    .expect("三个点应该画得出来");
    assert_eq!(figure.items.len(), 3);
    assert!(figure.names.contains_key("t3"));
}

/// An array cannot fill a radius slot.
#[test]
fn a_polyline_cannot_stand_where_a_number_belongs() {
    let diags =
        compile_with("draw circle([10, 10],@curve);", &vars()).expect_err("要报错");
    let message = diags
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(message.contains("number"), "{message}");
}

/// 一个点的线画不出弧度：一条 `line` 至少两个坐标，报错落在图上那一条。
#[test]
fn a_polyline_of_one_point_is_still_a_broken_line() {
    let mut vars = Vars::new();
    vars.insert("lonely".to_string(), Var::Polyline(vec![(1.0, 2.0)]));
    let diags =
        compile_with("draw line(@lonely) | stroke('text');", &vars).expect_err("要报错");
    assert!(
        diags[0]
            .msg
            .contains("`line` requires at least two coordinates"),
        "{}",
        diags[0]
    );
}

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

#[test]
fn two_columns_become_one_stroke() {
    let figure = compile_with(
        "map(@t, r => [@r:pos,@r:depth]) as @curve;\ndraw line(@curve) | stroke('accent');",
        &table(),
    )
    .expect("应该画得出来");
    assert_eq!(one_line(&figure), [P::new(0.0, 30.0), P::new(10.0, 10.0)]);
}

#[test]
fn a_sorted_table_draws_a_sorted_line() {
    let figure = compile_with(
        "sort_by(@t, r => @r:depth) as @s;
map(@s, r => [@r:pos,@r:depth]) as @curve;
 draw line(@curve) | stroke('accent');",
        &table(),
    )
    .expect("应该画得出来");
    assert_eq!(one_line(&figure), [P::new(10.0, 10.0), P::new(0.0, 30.0)]);
}

#[test]
fn missing_fields_return_null_and_cannot_form_a_point() {
    let message =
        complained("map(@t, r => [@r:pos,@r:depht]) as @curve; draw line(@curve);");
    assert!(message.contains("null"), "{message}");
    assert!(message.contains("Point 1"), "{message}");
}

#[test]
fn a_column_of_words_is_not_a_coordinate() {
    let message = complained("draw line(map(@t, r => [@r:pos,@r:name]));");
    assert!(message.contains("string"), "{message}");
    assert!(message.contains("Point 1"), "{message}");
}

#[test]
fn array_arithmetic_uses_public_type_rules() {
    let message =
        complained("map(@t, r => [@r:pos,@r:depth]) + 1 as @curve; draw line(@curve);");
    assert!(message.contains("Type"), "{message}");
}

/// 表没交进来时说的是"没定值"，不是"写法不对"：前者去补 `--data`，后者去改括号。
#[test]
fn a_call_on_a_missing_table_says_the_name_is_unbound() {
    let diags = compile_with(
        "map(@coverage, r => [@r:pos,@r:depth]) as @curve;\ndraw line(@curve) | stroke('accent');",
        &Vars::new(),
    )
    .expect_err("要报错");
    let message = diags
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(message.contains("@coverage"), "{message}");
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
