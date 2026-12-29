//! The direct TSV input must preserve the public record conversion.
use helixlang::{Font, Vars, compile_files, execute_with, expr::Value, svg, table};

#[test]
fn direct_values_preserve_sorted_fields_types_and_row_order() {
    for text in [
        "\u{feff}z\ta\tlabel\r\n1\t-0\t甲\r\n# skip\r\n2\t1e50\t乙\r\n",
        "b\ta\rcat\t\rdog\t\r",
        "time\tname\n\n9007199254740993\t  A  \n2.5\tB\n",
    ] {
        let rows = table::read(text).unwrap().rows;
        let expected = Value::from(&rows);
        assert_eq!(table::read_value(text).unwrap(), expected);
    }
}

#[test]
fn direct_errors_keep_the_original_table_location_and_message() {
    for text in [
        "",
        "x",
        "a\ta\n1\t2",
        "x\ty\n1",
        "x\n1\nNA",
        "x\ty\n甲\t1e999",
        "x\n1e-999",
        "# comment\n2bad\n0",
    ] {
        assert_eq!(
            table::read_value(text).unwrap_err(),
            table::read(text).unwrap_err()
        );
    }
}

#[test]
fn direct_rows_support_expressions_and_imported_charts() {
    let data = include_str!("../../docs/spec/chart.tsv");
    let input =
        Vars::from([("samples".into(), table::read_value(data).unwrap().into())]);
    let run = execute_with("count(@samples)", &input).unwrap();
    assert_eq!(run.result, Some(Value::Int(5)));
    let files = [
        ("main.hxs".into(), "import('./plot.hxs') as @plot; draw @plot(@samples);".into()),
        ("plot.hxs".into(), "rows => chart([0,0],[200,100]) | scatter(data=@rows,x='time',y='value',error='sd')".into()),
    ].into();
    let old = Vars::from([("samples".into(), table::read(data).unwrap().rows)]);
    let render = |vars| {
        svg::to_svg(
            compile_files("main.hxs", &files, vars, Font::builtin())
                .unwrap()
                .figure(),
        )
    };
    assert_eq!(render(&input), render(&old));
}

#[test]
fn large_chart_reports_work_exhaustion_at_the_series() {
    let data = "x\ty\n".to_owned() + &"1\t2\n".repeat(100_000);
    let input =
        Vars::from([("samples".into(), table::read_value(&data).unwrap().into())]);
    let errors = helixlang::WorkOptions {
        limit: 1_000_000,
        profile: None,
    }
    .execute(
        "draw chart([0,0],[200,100]) | scatter(data=@samples,x='x',y='y');",
        &input,
        Font::builtin(),
    )
    .unwrap_err();
    assert!(errors[0].msg.contains("work budget"), "{errors:?}");
    assert!(errors[0].msg.contains("scatter"));
}

#[test]
fn point_columns_are_selected_by_name_before_narrowing() {
    let text = "\u{feff}y\tlabel\tx\r\n2\t甲\t180000001\n# skip\n1\t乙\t180000002\n2\t甲\t180000001";
    let pts = table::read_points(text, "x", "y").unwrap();
    assert_eq!(pts, [(180000001., 2.), (180000002., 1.), (180000001., 2.)]);
    let e = table::read_points(text, "label", "y").unwrap_err();
    assert_eq!((e.line, e.col), (2, 3));
    assert!(e.msg.contains("label"));
    let e = table::read_points(text, "missing", "y").unwrap_err();
    assert_eq!(e.line, 1);
    assert!(e.msg.contains("missing"));
    let mixed = "x\ty\textra\n1\t2\tfoo\n3\t4\t5";
    assert_eq!(
        table::read_points(mixed, "x", "y").unwrap_err(),
        table::read(mixed).unwrap_err()
    );
}

#[cfg(feature = "png")]
#[test]
fn selected_points_render_like_the_original_rows() {
    use helixlang::{
        P, Rgba, compile,
        png::{Layer, render},
    };
    let text = include_str!("../../docs/spec/chart.tsv");
    let points = table::read_points(text, "time", "value").unwrap();
    let centers: Vec<_> = points
        .iter()
        .map(|&(x, y)| P::new(x as f32, y as f32))
        .collect();
    let fig = compile("page options(bbox=[[-2,0],[12,100]]);").unwrap();
    let draw = |centers| {
        render(
            &fig,
            1,
            &[Layer::Points {
                centers,
                radius: 1.,
                color: Rgba::rgb(1., 0., 0.),
                clip: None,
            }],
        )
        .unwrap()
    };
    assert_eq!(
        draw(&centers),
        draw(&[
            P::new(0., 14.),
            P::new(1., 25.),
            P::new(3., 58.),
            P::new(6., 70.),
            P::new(10., 85.)
        ])
    );
}
