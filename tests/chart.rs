use helixlang::{Item, P, Var, Vars, compile_with, pdf, svg, table};

fn rows(s: &str) -> Vars {
    Vars::from([("t".into(), table::read(s).unwrap().rows)])
}
const PLOT: &str = "chart (10,20) (210,120) x-axis={ticks={step=1 minor=1} grid} y-axis={ticks={step=2 decimals=1 suffix=\"%\"}} line={data=t x=a y=b stroke=accent legend=\"Series\"};";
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
        "chart (0,0) (100,80) scatter={data=t x=a y=b error=d mark=Diamond};",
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
        assert!(compile_with(&PLOT.replace("data=t ", ""), &vars).is_err());
    }
    for bad in [
        "step=0",
        "step=0.00001",
        "minor=-1",
        "about=0",
        "step=1 about=3",
    ] {
        assert!(
            compile_with(
                &PLOT.replace("step=1 minor=1", bad),
                &rows("a\tb\n0\t1\n2\t0")
            )
            .is_err()
        );
    }
}

#[test]
fn zero_aligned_ticks_skip_crowded_labels_but_keep_minor_ticks() {
    let src = r#"chart (0,0) (60,100)
 x-axis={ticks={step=1 minor=1 prefix="Very long label "}}
 y-axis={ticks={step=1000 format=sci decimals=1}}
 line={x=a y=b};"#;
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
    let src = "group at=(100,50) rotate=90 scale=2 {chart (0,0) (20,10) line={data=t x=a y=b};}";
    let fig = compile_with(src, &rows("a\tb\n0\t0\n1\t1")).unwrap();
    for end in [P::new(80., 90.), P::new(105., 50.)] {
        assert!(fig.items.iter().any(|i|matches!(i,Item::Line{pts,..} if pts[0]==P::new(100.,50.)&&(pts[1].x-end.x).abs()<0.001&&(pts[1].y-end.y).abs()<0.001)));
    }
}

#[test]
fn rejects_bad_ranges_errors_and_series_keys() {
    for bad in [
        "x-axis={min=1 max=1}",
        "y-axis={max=1}",
        "scatter={data=t x=a y=b error=d}",
        "scatter={data=t x=a y=b mark=Oops}",
        "line={data=t x=a y=b arrow=Stealth}",
    ] {
        let src = format!("chart (0,0) (100,100) {bad} line={{data=t x=a y=b}};");
        assert!(
            compile_with(&src, &rows("a\tb\td\n1\t2\t-1")).is_err(),
            "{src}"
        );
    }
}

#[test]
fn fractional_steps_have_clean_zero_and_endpoints() {
    let fig=compile_with("chart (0,0) (400,100) x-axis={ticks={about=5 suffix=\"s\"}} line={data=t x=a y=b};",&rows("a\tb\n-0.2\t0\n0.3\t1")).unwrap();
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
    let src = "chart (0,0) (240,120) x-axis={logarithmic} y-axis={logarithmic} line={data=t x=a y=b};";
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
    let src =
        "chart (0,0) (100,100) line={data=t x=a y=b error=d fill=border stroke=accent};";
    let fig = compile_with(src, &rows("a\tb\td\n0\t2\t2\n1\t7\t3")).unwrap();
    assert!(fig.items.iter().any(|i|matches!(i,Item::Line{closed:true,pts,style} if style.fill.is_some() && pts==&[P::new(0.,40.),P::new(100.,100.),P::new(100.,40.),P::new(0.,0.)])));
    assert!(pdf::to_pdf(&fig).is_ok());
}

#[test]
fn reject_invalid_log_ranges_and_band_inputs() {
    for keys in [
        "x-axis={logarithmic} line={data=t x=a y=b}",
        "y-axis={logarithmic} line={data=t x=a y=b error=d}",
        "y-axis={logarithmic min=0} line={data=t x=a y=b}",
        "line={data=t x=a y=b fill=warm}",
        "line={data=t x=a y=b error=d fill=warm}",
    ] {
        assert!(
            compile_with(
                &format!("chart (0,0) (100,100) {keys};"),
                &rows("a\tb\td\n0\t1\t1")
            )
            .is_err(),
            "{keys}"
        );
    }
}

#[test]
fn log_ticks_keep_decimal_powers_and_reject_unrepresentable_bounds() {
    let src = "chart (0,0) (300,100) x-axis={logarithmic ticks={step=1}} line={data=t x=a y=b};";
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
    let src = "chart (0,0) (100,80) line={data=t x=a y=b error=e fill=accent};";
    for last in [1, 2] {
        assert!(
            compile_with(src, &rows(&format!("a\tb\te\n2\t3\t1\n{last}\t4\t2")))
                .is_err()
        );
    }
}

#[test]
fn window_gaps_split_the_line_and_keep_one_legend() {
    let data = rows(include_str!("../docs/topics/gaps.tsv"));
    let src = "chart (0,0) (340,100) line={data=t x=pos y=gc gap=1 legend=\"GC\"};";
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
    assert_eq!(svg::to_svg(&f).matches(">GC<").count(), 1);
    assert!(pdf::to_pdf(&f).is_ok());
    let continuous = compile_with(&src.replace("gap=1", ""), &data).unwrap();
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
    let src = "chart (0,0) (100,80) line={data=t x=a y=b error=d stroke=warm fill=accent gap=1};";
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
    let f = compile_with(&src.replace("fill=accent", ""), &isolated).unwrap();
    assert!(f.items.iter().any(|i| matches!(i, Item::Path { .. })));
    for bad in ["gap=0", "gap=-1", "gap=bad"] {
        assert!(compile_with(&src.replace("gap=1", bad), &data).is_err());
    }
}

#[test]
fn error_overflow_names_the_data_row() {
    let data = rows("a\tb\td\n0\t1\t1\n1\t1e308\t1e308");
    let errors = compile_with(
        "chart (0,0) (100,80) scatter={data=t x=a y=b error=d};",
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
    let src = "chart (0,0) (100,90) line={data=t x=a y=b error=d fill=accent};";
    for fill in ["accent", "none"] {
        let f = compile_with(&src.replace("accent", fill), &data).unwrap();
        assert!(f.items.iter().any(|i|matches!(i,Item::Line{pts,style,..} if style.stroke.is_some() && pts==&[P::new(0.,30.),P::new(100.,60.)])));
    }
    assert!(
        compile_with(
            &src.replace("fill=accent", "fill=accent stroke=none"),
            &data
        )
        .is_err()
    );
}

#[test]
fn fractional_gaps_use_input_units_even_on_a_reversed_log_series() {
    let src =
        "chart (0,0) (200,100) x-axis={logarithmic} line={data=t x=a y=b gap=0.1};";
    let data = rows("a\tb\n0.8\t1\n0.7\t2\n0.6\t3\n0.2\t1\n0.1\t2");
    let f = compile_with(src, &data).unwrap();
    assert!(
        f.items.iter().any(
            |i| matches!(i,Item::Line{pts,..} if pts.len()==3 && pts[0].x>pts[2].x)
        )
    );
    assert!(compile_with(&src.replace("line=", "scatter="), &data).is_err());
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
        table::read(include_str!("../docs/topics/groups.tsv"))
            .unwrap()
            .rows,
    )]);
    let source = format!(
        "let left = 62; let right = 420;\n{}",
        source
            .replace("chart (62,", "chart ($left,")
            .replace(" (420,", " ($right,")
    );
    let source = source.replace("step=100}}", "step=100 suffix=\" bp\"}}");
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
    for pts in series {
        for (i, p) in pts.iter().enumerate() {
            assert!((p.x - (97.8 + 71.6 * i as f32)).abs() < 0.001);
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
    let src = "chart (0,0) (300,100) x-axis={categorical grid} line={data=t x=a y=b};";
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
        compile_with(&src.replace("grid", "min=0"), &rows("a\tb\nZ\t1\nA\t2")).is_err()
    );
    assert!(pdf::to_pdf(&f).is_ok());
    assert!(svg::to_svg(&f).contains(">Z<"));
    #[cfg(feature = "png")]
    assert!(helixlang::png::to_png(&f, 1).is_ok());
}

#[test]
fn bars_and_bins() {
    let data = rows("a\tb\tc\nA\t-2\t1\nB\t2\t-1");
    let src = "chart (0,0) (200,100) x-axis={categorical} bar={data=t x=a y=b fill=warm} bar={data=t x=a y=c fill=accent};";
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
    assert!(compile_with(&src.replace("categorical", ""), &data).is_err());
    let hist = "chart (0,0) (300,100) histogram={data=t x=a upper=c y=b fill=accent};";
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
        "chart (0,0) (30,100) x-axis={categorical} scatter={data=t x=a y=b};",
        &rows("a\tb\nLongLabelA\t1\nLongLabelB\t3"),
    );
    assert!(bad.is_err());
}

#[test]
fn signed_stacks_and_vertical_labels() {
    let src = "chart (0,0) (100,100) stacked x-axis={categorical autorotate} bar={data=t x=a y=b fill=warm} bar={data=t x=a y=c fill=accent};";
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
    assert!(compile_with(&src.replace("bar=", "scatter="), &data).is_err());
}
