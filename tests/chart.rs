use helixlang::{Item, P, Var, Vars, compile_with, pdf, svg, table};

fn rows(s: &str) -> Vars {
    Vars::from([("t".into(), table::read(s).unwrap().rows)])
}
const PLOT: &str = "draw chart([10,20],[210,120], x_axis=options(ticks=options(step=1, minor=1), grid=true), y_axis=options(ticks=options(step=2, decimals=1, suffix=\"%\"))) | line(data=@t, x='a', y='b', stroke='accent', legend=\"Series\");";
#[test]
fn maps_in_row_order_and_reacts_to_new_data() {
    let fig = compile_with(PLOT, &rows("a\tb\n-1\t-2\n0\t2\n3\t0")).unwrap();
    assert!(fig.items.iter().any(|i|matches!(i,Item::Line{pts,..} if pts==&[P::new(10.,20.),P::new(60.,120.),P::new(210.,70.)])));
    let out = svg::to_svg(&fig);
    for label in ["-2.0%", "0.0%", "Series"] {
        assert!(out.contains(label));
    }
    assert_ne!(
        out,
        svg::to_svg(&compile_with(PLOT, &rows("a\tb\n-1\t-2\n1\t2\n3\t0")).unwrap())
    );
    assert!(pdf::to_pdf(&fig).unwrap().starts_with(b"%PDF"));
}
#[test]
fn one_sample_and_symmetric_errors() {
    let fig = compile_with(
        "draw chart([0,0],[100,80]) | scatter(data=@t, x='a', y='b', error='d', mark='Diamond');",
        &rows("a\tb\td\n7\t0\t2"),
    )
    .unwrap();
    assert!(fig.items.iter().any(|i| matches!(i, Item::Path { .. })));
    assert!(fig.items.iter().any(
        |i| matches!(i,Item::Line{pts,..} if pts==&[P::new(50.,0.),P::new(50.,80.)])
    ));
}
#[test]
fn invalid_inputs_have_locations() {
    for (vars, msg) in [
        (rows("a\tb\n1\toops"), "b"),
        (rows("a\tc\n1\t2"), "b"),
        (Vars::from([("t".into(), Var::Records(vec![]))]), "empty"),
    ] {
        let e = compile_with(PLOT, &vars).unwrap_err();
        assert!(e.iter().any(|d| d.col > 1 && d.msg.contains(msg)), "{e:?}");
    }
    for y in [vec![1.], vec![0., f32::NAN]] {
        let vars = Vars::from([
            ("a".into(), Var::Nums(vec![1., 2.])),
            ("b".into(), Var::Nums(y)),
        ]);
        assert!(
            compile_with(&PLOT.replace("data=@t, x='a', y='b'", "x=@a, y=@b"), &vars)
                .is_err()
        );
    }
    for bad in [
        "step=0",
        "step=0.00001",
        "minor=-1",
        "about=0",
        "step=1, about=3",
    ] {
        assert!(
            compile_with(
                &PLOT.replace("step=1, minor=1", bad),
                &rows("a\tb\n0\t1\n2\t0")
            )
            .is_err()
        );
    }
}

#[test]
fn zero_aligned_ticks_skip_crowded_labels_but_keep_minor_ticks() {
    let src = r#"draw chart([0,0],[60,100], x_axis=options(ticks=options(step=1, minor=1, prefix="Very long label ")), y_axis=options(ticks=options(step=1000, format='sci', decimals=1)))
 | line(x=@a, y=@b);"#;
    let data = Vars::from([
        ("a".into(), Var::Nums(vec![-1., 2.])),
        ("b".into(), Var::Nums(vec![0., 2000.])),
    ]);
    let fig = compile_with(src, &data).unwrap();
    assert_eq!(
        fig.items
            .iter()
            .filter(|i| matches!(i,Item::Text{text,..} if text.starts_with("Very long")))
            .count(),
        1
    );
    assert!(
        fig.items
            .iter()
            .any(|i| matches!(i,Item::Text{text,..} if text=="1.0e3"))
    );
    assert!(fig.items.iter().any(
        |i| matches!(i,Item::Line{pts,..} if pts==&[P::new(10.,0.),P::new(10.,-2.5)])
    ));
}

#[test]
fn rotated_frame_scales_the_data_but_keeps_tick_length() {
    let src = "draw group(at=[100,50], rotate=90, scale=2) {draw chart([0,0],[20,10]) | line(data=@t, x='a', y='b');}";
    let fig = compile_with(src, &rows("a\tb\n0\t0\n1\t1")).unwrap();
    for end in [P::new(80., 90.), P::new(105., 50.)] {
        assert!(fig.items.iter().any(|i|matches!(i,Item::Line{pts,..} if pts[0]==P::new(100.,50.)&&(pts[1].x-end.x).abs()<0.001&&(pts[1].y-end.y).abs()<0.001)));
    }
}

#[test]
fn rejects_bad_ranges_errors_and_series_keys() {
    for bad in [
        "| with(x_axis=options(min=1, max=1))",
        "| with(y_axis=options(max=1))",
        "| scatter(data=@t, x='a', y='b', error='d')",
        "| scatter(data=@t, x='a', y='b', mark='Oops')",
        "| line(data=@t, x='a', y='b', arrow=tip('Stealth'))",
    ] {
        let src =
            format!("draw chart([0,0],[100,100]) {bad} | line(data=@t, x='a', y='b');");
        assert!(
            compile_with(&src, &rows("a\tb\td\n1\t2\t-1")).is_err(),
            "{src}"
        );
    }
}

#[test]
fn fractional_steps_have_clean_zero_and_endpoints() {
    let fig=compile_with("draw chart([0,0],[400,100], x_axis=options(ticks=options(about=5, suffix=\"s\"))) | line(data=@t, x='a', y='b');",&rows("a\tb\n-0.2\t0\n0.3\t1")).unwrap();
    let labels: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { text, .. } if text.ends_with('s') => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(labels, ["-0.2s", "-0.1s", "0.0s", "0.1s", "0.2s", "0.3s"]);
}

#[test]
fn logarithmic_axes_space_decades_and_label_original_values() {
    let src = "draw chart([0,0],[240,120], x_axis=options(logarithmic=true), y_axis=options(logarithmic=true)) | line(data=@t, x='a', y='b');";
    let fig = compile_with(src, &rows("a\tb\n1\t100\n10\t10\n100\t1")).unwrap();
    assert!(fig.items.iter().any(|i|matches!(i,Item::Line{pts,..} if pts==&[P::new(0.,120.),P::new(120.,60.),P::new(240.,0.)])));
    let svg = svg::to_svg(&fig);
    for v in [">1<", ">10<", ">100<"] {
        assert!(svg.contains(v));
    }
    assert!(compile_with(src, &rows("a\tb\n0.01\t0.5")).is_ok());
}

#[test]
fn filled_errors_form_a_closed_band() {
    let src = "draw chart([0,0],[100,100]) | line(data=@t, x='a', y='b', error='d', fill='border', stroke='accent');";
    let fig = compile_with(src, &rows("a\tb\td\n0\t2\t2\n1\t7\t3")).unwrap();
    assert!(fig.items.iter().any(|i|matches!(i,Item::Line{closed:true,pts,style} if style.fill.is_some() && pts==&[P::new(0.,40.),P::new(100.,100.),P::new(100.,40.),P::new(0.,0.)])));
    assert!(pdf::to_pdf(&fig).is_ok());
}

#[test]
fn reject_invalid_log_ranges_and_band_inputs() {
    for keys in [
        "| with(x_axis=options(logarithmic=true)) | line(data=@t, x='a', y='b')",
        "| with(y_axis=options(logarithmic=true)) | line(data=@t, x='a', y='b', error='d')",
        "| with(y_axis=options(logarithmic=true, min=0)) | line(data=@t, x='a', y='b')",
        "| line(data=@t, x='a', y='b', fill='warm')",
        "| line(data=@t, x='a', y='b', error='d', fill='warm')",
    ] {
        assert!(
            compile_with(
                &format!("draw chart([0,0],[100,100]) {keys};"),
                &rows("a\tb\td\n0\t1\t1")
            )
            .is_err(),
            "{keys}"
        );
    }
}

#[test]
fn log_ticks_keep_decimal_powers_and_reject_unrepresentable_bounds() {
    let src = "draw chart([0,0],[300,100], x_axis=options(logarithmic=true, ticks=options(step=1))) | line(data=@t, x='a', y='b');";
    let fig = compile_with(src, &rows("a\tb\n0.001\t1\n0.1\t2")).unwrap();
    assert!(svg::to_svg(&fig).contains(">0.001<"));
    assert!(compile_with(src, &rows("a\tb\n1e308\t1")).is_err());
    assert!(
        compile_with(
            &src.replace("step=1", "step=0.5"),
            &rows("a\tb\n1\t1\n10\t2")
        )
        .is_err()
    );
}

#[test]
fn bands_require_ordered_samples() {
    let src = "draw chart([0,0],[100,80]) | line(data=@t, x='a', y='b', error='e', fill='accent');";
    for last in [1, 2] {
        assert!(
            compile_with(src, &rows(&format!("a\tb\te\n2\t3\t1\n{last}\t4\t2")))
                .is_err()
        );
    }
}

#[test]
fn window_gaps_split_the_line_and_keep_one_legend() {
    let data = rows(include_str!("../docs/topics/windows/gaps.tsv"));
    let src = "draw chart([0,0],[340,100]) | line(data=@t, x='pos', y='gc', gap=1, legend=\"GC\");";
    let f = compile_with(src, &data).unwrap();
    let spans: Vec<_> = f
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, .. } if pts.len() == 4 => Some((pts[0].x, pts[3].x)),
            _ => None,
        })
        .collect();
    assert_eq!(spans, [(0., 30.), (310., 340.)]);
    // A gap changes connectivity, but contributes no zero-valued sample.
    let fixed = src.replace(
        "chart([0,0],[340,100])",
        "chart([0,0],[340,100],x_axis=options(min=0,max=34),y_axis=options(min=29,max=30))",
    );
    assert_eq!(
        svg::to_svg(&f),
        svg::to_svg(&compile_with(&fixed, &data).unwrap())
    );
    assert_eq!(svg::to_svg(&f).matches(">GC<").count(), 1);
    assert!(pdf::to_pdf(&f).is_ok());
    let continuous = compile_with(&src.replace(", gap=1", ""), &data).unwrap();
    assert!(
        continuous
            .items
            .iter()
            .any(|i| matches!(i,Item::Line{pts,..} if pts.len()==8))
    );
}

#[test]
fn gap_splits_bands_and_keeps_isolated_points() {
    let data = rows("a\tb\td\n0\t2\t1\n1\t3\t1\n4\t2\t1\n5\t3\t1");
    let src = "draw chart([0,0],[100,80]) | line(data=@t, x='a', y='b', error='d', stroke='warm', fill='accent', gap=1);";
    let f = compile_with(src, &data).unwrap();
    assert_eq!(
        f.items
            .iter()
            .filter(|i| matches!(i,Item::Line{closed:true,pts,..} if pts.len()==4))
            .count(),
        2
    );
    let isolated = rows("a\tb\td\n0\t2\t1\n1\t3\t1\n4\t2\t1");
    assert!(compile_with(src, &isolated).is_err());
    let f = compile_with(&src.replace(", fill='accent'", ""), &isolated).unwrap();
    assert!(f.items.iter().any(|i| matches!(i, Item::Path { .. })));
    for bad in ["gap=0", "gap=-1", "gap='bad'"] {
        assert!(compile_with(&src.replace("gap=1", bad), &data).is_err());
    }
}

#[test]
fn error_overflow_names_the_data_row() {
    let data = rows("a\tb\td\n0\t1\t1\n1\t1e308\t1e308");
    let errors = compile_with(
        "draw chart([0,0],[100,80]) | scatter(data=@t, x='a', y='b', error='d');",
        &data,
    )
    .unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.msg.contains("row 2") && e.msg.contains("error")),
        "{errors:?}"
    );
}

#[test]
fn band_fill_does_not_replace_the_center_stroke() {
    let data = rows("a\tb\td\n0\t2\t1\n1\t3\t1");
    let src = "draw chart([0,0],[100,90]) | line(data=@t, x='a', y='b', error='d', fill='accent');";
    for fill in ["accent", "none"] {
        let f = compile_with(&src.replace("accent", fill), &data).unwrap();
        assert!(f.items.iter().any(|i|matches!(i,Item::Line{pts,style,..} if style.stroke.is_some() && pts==&[P::new(0.,30.),P::new(100.,60.)])));
    }
    assert!(
        compile_with(
            &src.replace("fill='accent'", "fill='accent', stroke='none'"),
            &data
        )
        .is_err()
    );
}

#[test]
fn fractional_gaps_use_input_units_even_on_a_reversed_log_series() {
    let src = "draw chart([0,0],[200,100], x_axis=options(logarithmic=true)) | line(data=@t, x='a', y='b', gap=0.1);";
    let data = rows("a\tb\n0.8\t1\n0.7\t2\n0.6\t3\n0.2\t1\n0.1\t2");
    let f = compile_with(src, &data).unwrap();
    assert!(
        f.items.iter().any(
            |i| matches!(i,Item::Line{pts,..} if pts.len()==3 && pts[0].x>pts[2].x)
        )
    );
    assert!(compile_with(&src.replace("line(", "scatter("), &data).is_err());
}

#[test]
fn grouped_panels_share_plot_edges_with_different_label_widths() {
    let source = include_str!("../docs/topics/groups.md")
        .split("```hxs\n")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let data = Vars::from([(
        "groups".into(),
        table::read(include_str!("../docs/topics/groups/groups.tsv"))
            .unwrap()
            .rows,
    )]);
    let source = source
        .replacen("draw rect(", "62 as @left; 420 as @right;\ndraw rect(", 1)
        .replace("chart([62,", "chart([@left,")
        .replace("],[420,", "],[@right,");
    assert_eq!(source.matches("chart([@left,").count(), 2);
    assert_eq!(source.matches("],[@right,").count(), 2);
    let source = source.replace("step=100)))", "step=100, suffix=\" bp\")))");
    let fig = compile_with(&source, &data).unwrap();
    let series: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, .. } if pts.len() == 5 => Some(pts),
            _ => None,
        })
        .collect();
    assert_eq!(series.len(), 4);
    let start = 62. + 358. * (3750. - 3700.) / 600.;
    let step = 358. * 100. / 600.;
    for pts in series {
        for (i, p) in pts.iter().enumerate() {
            assert!((p.x - (start + step * i as f32)).abs() < 0.001);
        }
    }
    assert_eq!(fig.bounds.min.x, 0.);
    assert_eq!(fig.bounds.max.x, 542.);
    let out = svg::to_svg(&fig);
    for label in ["Signal -1", "Signal +1", "10%", "400 bp"] {
        assert_eq!(out.matches(&format!(">{label}</text>")).count(), 1);
    }
}

#[test]
fn category_centres() {
    let src = "draw chart([0,0],[300,100], x_axis=options(categorical=true, grid=true)) | line(data=@t, x='a', y='b');";
    let f = compile_with(src, &rows("a\tb\nZ\t1\nA\t2\nQ\t3\nZ\t4")).unwrap();
    for (name, x) in [("Z", 50.), ("A", 150.), ("Q", 250.)] {
        assert!(
            f.items
                .iter()
                .any(|i| matches!(i,Item::Text{text,pos,..} if text==name&&pos.x==x))
        );
    }
    assert!(f.items.iter().any(
        |i| matches!(i,Item::Line{pts,..} if pts.len()==4&&pts[0].x==50.&&pts[3].x==50.)
    ));
    assert!(
        compile_with(
            &src.replace("grid=true", "min=0"),
            &rows("a\tb\nZ\t1\nA\t2")
        )
        .is_err()
    );
    assert!(pdf::to_pdf(&f).is_ok());
    assert!(svg::to_svg(&f).contains(">Z<"));
    #[cfg(feature = "png")]
    assert!(helixlang::png::to_png(&f, 1).is_ok());
}

#[test]
fn bars_and_bins() {
    let data = rows("a\tb\tc\nA\t-2\t1\nB\t2\t-1");
    let src = "draw chart([0,0],[200,100], x_axis=options(categorical=true)) | bar(data=@t, x='a', y='b', fill='warm') | bar(data=@t, x='a', y='c', fill='accent');";
    let f = compile_with(src, &data).unwrap();
    let bars: Vec<_> = f
        .items
        .iter()
        .filter_map(|i| {
            if let Item::Line {
                pts, closed: true, ..
            } = i
            {
                Some(pts)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(bars.len(), 4);
    assert_eq!(bars[0][0], P::new(10., 50.));
    assert_eq!(bars[0][2], P::new(50., 0.));
    assert_eq!(bars[2][0], P::new(50., 50.));
    assert!(compile_with(&src.replace("categorical=true", ""), &data).is_err());
    let hist = "draw chart([0,0],[300,100]) | histogram(data=@t, x='a', upper='c', y='b', fill='accent');";
    let f = compile_with(hist, &rows("a\tb\tc\n0\t1\t1\n1\t2\t3")).unwrap();
    assert!(f.items.iter().any(
        |i| matches!(i,Item::Line{pts,closed:true,..} if pts[0].x==100.&&pts[2].x==300.)
    ));
    assert!(compile_with(hist, &rows("a\tb\tc\n0\t1\t2\n1\t2\t3")).is_err());
    assert!(pdf::to_pdf(&f).is_ok());
    #[cfg(feature = "png")]
    assert!(helixlang::png::to_png(&f, 1).is_ok());
}

#[test]
fn crowded_categories_are_reported() {
    let bad = compile_with(
        "draw chart([0,0],[30,100], x_axis=options(categorical=true)) | scatter(data=@t, x='a', y='b');",
        &rows("a\tb\nLongLabelA\t1\nLongLabelB\t3"),
    );
    assert!(bad.is_err());
}

#[test]
fn signed_stacks_and_vertical_labels() {
    let src = "draw chart([0,0],[100,100], stacked=true, x_axis=options(categorical=true, autorotate=true)) | bar(data=@t, x='a', y='b', fill='warm') | bar(data=@t, x='a', y='c', fill='accent');";
    let data = rows("a\tb\tc\nVeryLongNameA\t2\t3\nVeryLongNameB\t-3\t-2");
    let f = compile_with(src, &data).unwrap();
    let bars: Vec<_> = f
        .items
        .iter()
        .filter_map(|i| {
            if let Item::Line {
                pts, closed: true, ..
            } = i
            {
                Some(pts)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(bars[2][0], P::new(5., 70.));
    assert_eq!(bars[2][2], P::new(45., 100.));
    assert_eq!(bars[3][2].y, 0.);
    assert!(
        f.items
            .iter()
            .any(|i| matches!(i,Item::Text{rotate,..} if rotate.abs()==90.))
    );
    assert!(compile_with(&src.replace("bar(", "scatter("), &data).is_err());
}

#[test]
fn expressions_and_named_inputs_produce_the_same_chart() {
    use helixlang::expr::Value::{self, Float, Int, List};

    let vars = rows("a\tb\n-1\t-2\n0\t2\n3\t0");
    let expected = svg::to_svg(&compile_with(PLOT, &vars).unwrap());
    let body = |src: &str| PLOT.replace("data=@t, x='a', y='b'", src);
    let columns = Vars::from([
        (
            "xs".into(),
            Var::Value(List([Int(-1), Int(0), Int(3)].into())),
        ),
        (
            "ys".into(),
            Var::Value(List([Float(-2.), Int(2), Int(0)].into())),
        ),
        ("rows".into(), Var::Value(Value::from(&vars["t"]))),
    ]);
    for source in [
        body("x=@'xs', y=@'ys'"),
        body("x=@xs, y=@ys"),
        body("data=@'rows', x='a', y='b'"),
        body("data=@rows, x='a', y='b'"),
        body("x=[-1,0,3], y=[-2,2,0]"),
        body("x=map(@rows,r => @r:a), y=map(@rows,r => @r:b)"),
        body("data=map(@rows,r => @r), x='a', y='b'"),
        format!(
            "@rows as @original; [] as @rows; {}",
            body("data=@original, x='a', y='b'")
        ),
        format!("[-2,2,0] as @s; {} [99] as @s;", body("x=@xs, y=@s")),
    ] {
        let f = compile_with(&source, &columns)
            .unwrap_or_else(|d| panic!("{source}: {d:?}"));
        assert_eq!(svg::to_svg(&f), expected, "{source}");
        assert!(pdf::to_pdf(&f).is_ok());
    }
}

#[test]
fn series_can_sample_without_an_external_table_and_keep_double_precision() {
    let source = "range(0,3) as @i;
        draw chart([0,0],[200,100]) | line(x=map(@i,n => @n+16777216), y=map(@i,n => pow(@n,2)));";
    let figure = helixlang::compile(source).unwrap();
    assert!(figure.items.iter().any(|it| matches!(it,Item::Line {pts,..}
        if pts==&[P::new(0.,0.),P::new(100.,25.),P::new(200.,100.)])));
}

#[test]
fn subtracting_an_integer_origin_before_chart_conversion_preserves_unit_steps() {
    let figure = helixlang::compile(
        "[9007199254740992,9007199254740993,9007199254740994] as @times;
         first(@times) as @start;
         draw chart([0,0],[200,100]) | line(x=map(@times,t => @t - @start), y=[0,1,0]);",
    )
    .unwrap();
    let expected =
        helixlang::compile("draw chart([0,0],[200,100]) | line(x=[0,1,2], y=[0,1,0]);")
            .unwrap();
    assert_eq!(svg::to_svg(&figure), svg::to_svg(&expected));
}

#[test]
fn categorical_labels_error_bands_and_bins_accept_arrays() {
    let categories = helixlang::compile(
        r#"draw chart([0,0],[300,100], x_axis=options(categorical=true))
        | bar(x=["001",9007199254740993], y=[1,2], fill='warm');"#,
    )
    .unwrap();
    for name in ["001", "9007199254740993"] {
        assert!(
            categories
                .items
                .iter()
                .any(|it| matches!(it, Item::Text {text,..} if text==name))
        );
    }
    for (source, literal, input) in [
        (
            "draw chart([0,0],[300,100], x_axis=options(categorical=true)) | bar(data=@t, x='a', y='b', fill='warm');",
            r#"x=["S1","S2"], y=[2,3]"#,
            "a\tb\nS1\t2\nS2\t3",
        ),
        (
            "draw chart([0,0],[300,100]) | line(data=@t, x='a', y='b', error='c', fill='warm');",
            "x=[1,2], y=[2,3], error=[0.1,0.2]",
            "a\tb\tc\n1\t2\t0.1\n2\t3\t0.2",
        ),
        (
            "draw chart([0,0],[300,100]) | histogram(data=@t, x='a', y='b', upper='c', fill='warm');",
            "x=[0,2], y=[2,3], upper=[2,4]",
            "a\tb\tc\n0\t2\t2\n2\t3\t4",
        ),
    ] {
        let expected = compile_with(source, &rows(input)).unwrap();
        let start = source.find("data=@t").unwrap();
        let end = source.find(", fill=").unwrap();
        let s = format!("{}{}{}", &source[..start], literal, &source[end..]);
        let actual = helixlang::compile(&s).unwrap_or_else(|e| panic!("{s}: {e:?}"));
        assert_eq!(svg::to_svg(&actual), svg::to_svg(&expected));
    }
}

#[test]
fn series_reject_malformed_rows_and_columns_without_truncation() {
    for (keys, want) in [
        ("x=[0,1], y=[2]", "equal length"),
        ("x=[], y=[]", "empty"),
        ("x=[0,1], y=[1,true]", "row 2"),
        ("x=[0,1], y=[1,null]", "row 2"),
        ("x=[0,1], y=[1,1/0]", "row 2"),
        ("x=[0,1], y=[1,2], error=[1,-1]", "row 2"),
        ("data=[1], x='a', y='b'", "row 1"),
        ("data=[[['a',1],['b',2],42]], x='a', y='b'", "row 1"),
        ("data=[[['a',1],['b',2]]], x='a', y=[2,3]", "equal length"),
    ] {
        let s = format!("draw chart([0,0],[300,100])\n  | line({keys});");
        let d = helixlang::compile(&s).unwrap_err();
        assert!(
            d.iter().any(|e| e.line == 2 && e.msg.contains(want)),
            "{s}: {d:?}"
        );
    }
}

#[test]
fn chart_sources_require_values_and_observe_lexical_shadowing() {
    let mut vars = rows("a\tb\n-1\t-2\n0\t2\n3\t0");
    vars.insert("xs".into(), Var::Nums(vec![-1., 0., 3.]));
    vars.insert("ys".into(), Var::Nums(vec![-2., 2., 0.]));
    let draw = |args: &str| format!("draw chart([10,20],[210,120]) | line({args});");
    for args in [
        "data='t', x='a', y='b'",
        "data=q(t), x='a', y='b'",
        "x='xs', y='ys'",
        "x='xs', y=@ys",
    ] {
        let src = draw(args);
        let d = compile_with(&src, &vars).expect_err(&src);
        assert!(
            d[0].msg.contains("array") && d[0].msg.contains('@'),
            "{d:?}"
        );
    }
    let direct = draw("data=@t, x='a', y='b'");
    let expected = svg::to_svg(&compile_with(&direct, &vars).unwrap());
    for args in [
        "data=@t, x='a', y='b'",
        "data=@'t', x='a', y='b'",
        "x=@'xs', y=@'ys'",
    ] {
        let src = format!("[] as @t; [] as @xs; [] as @ys; {}", draw(args));
        let d = compile_with(&src, &vars).unwrap_err();
        assert!(d[0].msg.contains("empty"), "{src}: {d:?}");
    }
    for args in ["data=@copy, x=@field, y='b'", "x=@x, y=@y"] {
        let src = format!(
            "@t as @copy; 'a' as @field; [@xs,@ys] as [@x,@y]; [] as @t; [] as @xs; [] as @ys; {}",
            draw(args)
        );
        let actual =
            compile_with(&src, &vars).unwrap_or_else(|e| panic!("{src}: {e:?}"));
        assert_eq!(svg::to_svg(&actual), expected, "{src}");
    }
}

#[test]
fn chart_column_names_are_text_even_if_they_look_like_colors() {
    let src = r##"[ [["#value",1],["score",10]], [["#value",2],["score",12]] ] as @t;
        draw chart([0,0],[80,40]) | line(data=@t, x="#value", y="score");"##;
    let actual = helixlang::compile(src).unwrap();
    let expected =
        helixlang::compile("draw chart([0,0],[80,40]) | line(x=[1,2], y=[10,12]);")
            .unwrap();
    assert_eq!(svg::to_svg(&actual), svg::to_svg(&expected));
}

#[test]
fn data_limits_and_tick_steps_use_the_range_of_the_samples() {
    let draw = |axis: &str| {
        helixlang::compile(&format!(
            "draw chart([0,0],[400,120],x_axis=options({axis})) | line(x=[1e50,1e51],y=[1,2]);"
        ))
    };
    for mode in ["", "logarithmic=true,"] {
        let auto = draw(mode.trim_end_matches(',')).unwrap();
        let fixed = draw(&format!("{mode}min=1e50,max=1e51")).unwrap();
        assert_eq!(svg::to_svg(&auto), svg::to_svg(&fixed));
    }
    draw("ticks=options(step=1e50,format='sci')").unwrap();
    for bad in [
        "min=1e51,max=1e50",
        "min=1/0",
        "logarithmic=true,min=-1",
        "ticks=options(step=1/0)",
    ] {
        assert!(draw(bad).is_err(), "{bad}");
    }
    for bad in [
        "draw circle([1e50,0],1);",
        "draw grid([0,0],[10,10],step=1e50);",
        "draw rect([0,0],style=options(min=1e50));",
    ] {
        assert!(helixlang::compile(bad).is_err(), "{bad}");
    }
}
