//! Scatter series markers built from anonymous groups of local circles and lines.

use helixlang::{
    Font, Item, P, Paint, Style, Var, Vars, compile, compile_with,
    compile_with_source_map, expr, palette, svg, table,
};

const SYMBOL: &str = r#"(c => group([circle([0,0],3,fill=@c),line([-2,0],[2,0],stroke="text")])) as @symbol;"#;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.01
}

fn circles(fig: &helixlang::Figure) -> Vec<(P, f32, Style)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Circle { center, r, style } => Some((*center, *r, style.clone())),
            _ => None,
        })
        .collect()
}

fn line_items(fig: &helixlang::Figure) -> Vec<(Vec<P>, Style)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, style, .. } => Some((pts.clone(), style.clone())),
            _ => None,
        })
        .collect()
}

fn errors(source: &str) -> Vec<helixlang::Diag> {
    compile(source).expect_err("source should fail")
}

fn error_text(source: &str) -> String {
    errors(source)
        .iter()
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn anonymous_group_marks_each_scatter_sample_and_legend() {
    let source = format!(
        r#"{SYMBOL}
@symbol("accent") as @dot;
options(x=[1,10,100],y=[2,4,6],mark=@dot,legend="A") as @series;
draw chart([10,20],[210,120],
    x_axis=options(min=1,max=100,logarithmic=true),
    y_axis=options(min=0,max=8))
    | scatter(@series);"#
    );
    let fig = compile(&source).unwrap_or_else(|d| panic!("{source}: {d:?}"));
    assert_eq!(
        fig.items.len(),
        27,
        "18 axis items + 4 markers + legend text"
    );
    let found = circles(&fig);
    let expected = [(10., 45.), (110., 70.), (210., 95.), (236., 110.4)];
    assert_eq!(found.len(), expected.len(), "sample and legend circles");
    for ((center, r, style), (x, y)) in found.iter().zip(expected) {
        assert!(
            close(center.x, x) && close(center.y, y),
            "{center:?} != ({x},{y})"
        );
        assert!(close(*r, 3.), "radius {r}");
        assert_eq!(
            style.fill,
            Some(Paint::Solid(palette::get("accent").unwrap()))
        );
        assert_eq!(style.stroke, None);
    }
    for (center, _, _) in &found[..3] {
        assert!(
            fig.items.iter().any(|item| matches!(
                item,
                Item::Line { pts, style, .. }
                    if pts == &[P::new(center.x - 2., center.y), P::new(center.x + 2., center.y)]
                        && style.stroke == Some(palette::text())
                        && style.width == 1.
            )),
            "short line at {center:?}"
        );
    }
    let legend = found[3].0;
    assert!(
        fig.items.iter().any(|item| matches!(
            item,
            Item::Line { pts, style, .. }
                if pts == &[P::new(legend.x - 2., legend.y), P::new(legend.x + 2., legend.y)]
                    && style.stroke == Some(palette::text())
        )),
        "legend line at {legend:?}"
    );
}

#[test]
fn ordinary_group_primitives_match_the_prepared_symbol() {
    let source = format!(
        r#"{SYMBOL}
@symbol("accent") as @dot;
each [[10,45],[110,70],[210,95]] as @p {{
    draw @dot | with(at=@p);
}}"#
    );
    let regular = compile(&source).unwrap_or_else(|d| panic!("{source}: {d:?}"));
    assert_eq!(regular.items.len(), 6);
    let chart_source = format!(
        r#"{SYMBOL}
@symbol("accent") as @dot;
draw chart([10,20],[210,120],
    x_axis=options(min=1,max=100,logarithmic=true),
    y_axis=options(min=0,max=8))
    | scatter(x=[1,10,100],y=[2,4,6],mark=@dot);"#
    );
    let chart =
        compile(&chart_source).unwrap_or_else(|d| panic!("{chart_source}: {d:?}"));
    let regular_circles = circles(&regular);
    let chart_circles = circles(&chart);
    assert_eq!(regular_circles.len(), 3);
    assert_eq!(chart_circles.len(), 3);
    for ((a, ar, ast), (b, br, bst)) in regular_circles.iter().zip(&chart_circles) {
        assert!(close(a.x, b.x) && close(a.y, b.y), "{a:?} != {b:?}");
        assert!(close(*ar, *br));
        assert_eq!(ast.fill, bst.fill);
        assert_eq!(ast.stroke, bst.stroke);
        assert_eq!(ast.width, bst.width);
    }
    let regular_lines = line_items(&regular);
    assert_eq!(regular_lines.len(), 3);
    for (i, (center, _, _)) in regular_circles.iter().enumerate() {
        let (pts, style) = &regular_lines[i];
        assert_eq!(pts[0].x, center.x - 2.);
        assert_eq!(pts[1].x, center.x + 2.);
        assert_eq!(style.stroke, Some(palette::text()));
        let found = line_items(&chart).into_iter().any(|(cp, cs)| {
            cp.len() == 2
                && close(cp[0].x, pts[0].x)
                && close(cp[0].y, pts[0].y)
                && close(cp[1].x, pts[1].x)
                && close(cp[1].y, pts[1].y)
                && cs.stroke == style.stroke
                && cs.width == style.width
        });
        assert!(found, "missing chart line at {pts:?}");
    }
}

#[test]
fn mark_spellings_and_reuse_match() {
    let head = format!(
        r#"{SYMBOL}
@symbol("accent") as @dot;
@symbol("warm") as @warm;
"#
    );
    let charts = [
        "options(x=[0,50],y=[0,50],mark=@dot,legend='A') as @series; draw chart([0,0],[100,100]) | scatter(@series);",
        "draw chart([0,0],[100,100]) | scatter(x=[0,50],y=[0,50],mark=@dot,legend='A');",
        "options(x=[0,50],y=[0,50],mark='Circle',legend='A') as @series; draw chart([0,0],[100,100]) | scatter(@series | with(mark=@dot));",
    ];
    let mut rendered = vec![];
    for tail in charts {
        let fig = compile(&format!("{head}{tail}")).unwrap();
        rendered.push(svg::to_svg(&fig));
    }
    assert_eq!(rendered[0], rendered[1]);
    assert_eq!(rendered[0], rendered[2]);

    let builtin = format!(
        "{head}draw chart([0,0],[100,100]) | scatter(x=[0,50],y=[0,50],mark='Circle',legend='A');"
    );
    let changed = format!(
        "{head}options(x=[0,50],y=[0,50],mark='Circle',legend='A') as @old; draw chart([0,0],[100,100]) | scatter(@old | with(mark=@dot));"
    );
    let changed_fig = compile(&changed).unwrap();
    assert_eq!(svg::to_svg(&compile(&builtin).unwrap()), svg::to_svg(&compile(&format!("{head}draw chart([0,0],[100,100]) | scatter(x=[0,50],y=[0,50],mark='Circle',legend='A');")).unwrap()));
    assert_ne!(
        svg::to_svg(&compile(&builtin).unwrap()),
        svg::to_svg(&changed_fig)
    );
    let reusable = format!(
        r#"{head}
options(x=[0,50],y=[0,50],mark="Circle",legend="A") as @options;
@options | with(mark=@dot) as @custom;
draw chart([0,0],[100,100]) | scatter(@options);"#
    );
    assert_eq!(
        svg::to_svg(&compile(&reusable).unwrap()),
        svg::to_svg(&compile(&builtin).unwrap()),
        "replacing a copy leaves the original options unchanged"
    );

    let reuse = format!(
        r#"{head}
options(x=[0],y=[0],mark=@dot,legend="A") as @series;
@series | with(mark=@warm) as @changed;
draw chart([0,0],[100,100]) | scatter(@series) | scatter(@changed);"#
    );
    let fig = compile(&reuse).unwrap();
    let warm = palette::get("warm").unwrap();
    let accent = palette::get("accent").unwrap();
    assert_eq!(
        circles(&fig)
            .iter()
            .filter(|(_, _, s)| s.fill == Some(Paint::Solid(accent)))
            .count(),
        2,
        "original options keep the accent group for the sample and legend"
    );
    assert_eq!(
        circles(&fig)
            .iter()
            .filter(|(_, _, s)| s.fill == Some(Paint::Solid(warm)))
            .count(),
        2,
        "replacement options use the warm group without mutating the original"
    );
}

#[test]
fn invalid_mark_values_are_rejected() {
    let chart = "draw chart([0,0],[100,100]) | scatter(x=[0],y=[0],mark=@dot);";
    for (bind, needle) in [
        ("(x => @x) as @symbol; @symbol as @dot;", "group"),
        ("circle([0,0],3,fill='accent') as @dot;", "group"),
        ("[circle([0,0],3), line([-1,0],[1,0])] as @dot;", "group"),
        ("group([]) as @dot;", "at least one"),
        ("group([group([circle([0,0],3)])]) as @dot;", "item 1"),
        (
            "group([circle([0,0],3), circle([1,0],2,name='second')]) as @dot;",
            "item 2",
        ),
    ] {
        let source = format!("{bind}{chart}");
        let text = error_text(&source);
        assert!(text.contains(needle), "{bind}: {text}");
    }
    let path = "(@tick as @dot);";
    let source = format!("mark('circle',at=0.5) as @tick; @tick as @dot; {chart}");
    assert!(error_text(&source).to_lowercase().contains("mark"));
    let _ = path;
}

#[test]
fn group_mark_is_rejected_by_other_series_and_paths() {
    let head = "group([circle([0,0],2,fill='accent')]) as @dot;";
    for source in [
        format!("{head} draw line([0,0],[10,0], mark=@dot);"),
        format!(
            "{head} draw chart([0,0],[100,100]) | line(x=[0,0.5,1],y=[0,1,0],mark=@dot);"
        ),
        format!(
            "{head} draw chart([0,0],[100,100]) | line(x=[0,1,2],y=[0,0,0],gap=0.1,mark=@dot);"
        ),
        format!(
            "{head} draw chart([0,0],[100,100],x_axis=options(categorical=true)) | bar(x=['A'],y=[1],fill='accent',mark=@dot);"
        ),
        format!(
            "{head} draw chart([0,0],[100,100]) | histogram(x=[0],upper=[1],y=[1],fill='accent',mark=@dot);"
        ),
    ] {
        let text = error_text(&source);
        assert!(
            text.contains("group")
                || text.contains("custom")
                || text.contains("scatter"),
            "{source}: {text}"
        );
    }
    let isolated = "draw chart([0,0],[100,100]) | line(x=[0,1,2],y=[0,0,0],gap=0.1,mark='Diamond');";
    assert!(compile(isolated).is_ok());
}

const DOT: &str = "group([circle([0,0],1,fill='accent')]) as @dot;";

fn marker_centers(source: &str) -> Vec<P> {
    let fig = compile(source).unwrap_or_else(|d| panic!("{source}: {d:?}"));
    circles(&fig)
        .into_iter()
        .map(|(center, _, _)| center)
        .collect()
}

#[test]
fn maps_linear_log_categorical_duplicate_and_reversed_rows() {
    let linear = format!(
        "{DOT} draw chart([0,0],[100,100], x_axis=options(min=0,max=4), y_axis=options(min=0,max=4)) | scatter(x=[0,1,2,3,4],y=[0,1,2,3,4],mark=@dot);"
    );
    let got = marker_centers(&linear);
    for (p, (x, y)) in
        got.iter()
            .zip([(0., 0.), (25., 25.), (50., 50.), (75., 75.), (100., 100.)])
    {
        assert!(close(p.x, x) && close(p.y, y), "{p:?} expected ({x},{y})");
    }
    let reversed = format!(
        "{DOT} draw chart([0,0],[100,100], x_axis=options(min=0,max=4), y_axis=options(min=0,max=4)) | scatter(x=[4,3,2,1,0],y=[4,3,2,1,0],mark=@dot);"
    );
    let got = marker_centers(&reversed);
    for (p, (x, y)) in
        got.iter()
            .zip([(100., 100.), (75., 75.), (50., 50.), (25., 25.), (0., 0.)])
    {
        assert!(close(p.x, x) && close(p.y, y), "{p:?} expected ({x},{y})");
    }
    let duplicate = format!(
        "{DOT} draw chart([0,0],[100,100], x_axis=options(min=0,max=4), y_axis=options(min=0,max=4)) | scatter(x=[2,2],y=[1,1],mark=@dot);"
    );
    let got = marker_centers(&duplicate);
    assert_eq!(got.len(), 2);
    assert!(close(got[0].x, 50.) && close(got[0].y, 25.));
    assert!(close(got[1].x, 50.) && close(got[1].y, 25.));

    let log = format!(
        "{DOT} draw chart([0,0],[200,100], x_axis=options(min=1,max=100,logarithmic=true), y_axis=options(min=1,max=100,logarithmic=true)) | scatter(x=[1,10,100],y=[1,10,100],mark=@dot);"
    );
    let got = marker_centers(&log);
    for (p, (x, y)) in got.iter().zip([(0., 0.), (100., 50.), (200., 100.)]) {
        assert!(close(p.x, x) && close(p.y, y), "{p:?} expected ({x},{y})");
    }
    let categorical = format!(
        "{DOT} draw chart([0,0],[100,100], x_axis=options(categorical=true), y_axis=options(min=0,max=2)) | scatter(x=['B','A','B'],y=[0,1,2],mark=@dot);"
    );
    let got = marker_centers(&categorical);
    for (p, (x, y)) in got.iter().zip([(25., 0.), (75., 50.), (25., 100.)]) {
        assert!(close(p.x, x) && close(p.y, y), "{p:?} expected ({x},{y})");
    }
}

#[test]
fn outer_rotation_and_scale_keep_marker_offsets() {
    let symbol = "group([circle([0,0],1,fill='accent'), line([1,0],[5,0],stroke='text')]) as @dot;";
    for (group, offsets) in [
        ("group(rotate=90)", [(0., 1.), (0., 5.)]),
        ("group(scale=2)", [(1., 0.), (5., 0.)]),
        ("group(scale=-2)", [(-1., 0.), (-5., 0.)]),
    ] {
        let source = format!(
            "{symbol} draw {group} {{ draw chart([10,20],[110,120], x_axis=options(min=0,max=2), y_axis=options(min=0,max=2)) | scatter(x=[1],y=[1],mark=@dot); }}"
        );
        let fig = compile(&source).unwrap_or_else(|d| panic!("{source}: {d:?}"));
        let centers = circles(&fig);
        assert_eq!(centers.len(), 1);
        let center = centers[0].0;
        let Item::Line { pts, .. } = fig.items.last().unwrap() else {
            panic!("last item should be the custom line");
        };
        assert_eq!(pts.len(), 2);
        for (p, (dx, dy)) in pts.iter().zip(offsets) {
            assert!(
                close(p.x, center.x + dx) && close(p.y, center.y + dy),
                "{group}: {p:?} relative to {center:?}, expected offset ({dx},{dy})"
            );
        }
        if group == "group(rotate=90)" {
            assert!(close(center.x, -70.) && close(center.y, 60.), "{center:?}");
        }
    }
}

#[test]
fn changing_radius_or_axis_range_keeps_the_other_parts() {
    let template = |radius: f32, xmax: f32| {
        format!(
            "group([circle([0,0],{radius},fill='accent'), line([1,0],[5,0],stroke='text',width=2)]) as @dot; draw chart([0,0],[100,100], x_axis=options(min=0,max={xmax}), y_axis=options(min=0,max=4)) | scatter(x=[1,2],y=[1,2],mark=@dot);"
        )
    };
    let small = compile(&template(2., 4.)).unwrap();
    let large = compile(&template(8., 4.)).unwrap();
    let small_circles = circles(&small);
    let large_circles = circles(&large);
    assert_eq!(small_circles.len(), 2);
    for (a, b) in small_circles.iter().zip(&large_circles) {
        assert!(close(a.0.x, b.0.x) && close(a.0.y, b.0.y), "centers moved");
        assert!(close(a.1, 2.) && close(b.1, 8.));
    }
    let n = small.items.len() - 4;
    assert_eq!(
        format!("{:?}", &small.items[..n]),
        format!("{:?}", &large.items[..n]),
        "axis, ticks, labels and line axes must not read the marker radius"
    );
    let wide = compile(&template(2., 8.)).unwrap();
    let narrow_circle = circles(&small)[0].clone();
    let wide_circle = circles(&wide)[0].clone();
    assert!(close(narrow_circle.1, wide_circle.1));
    for fig in [&small, &wide] {
        let Item::Line { pts, style, .. } = fig.items.last().unwrap() else {
            panic!("custom line");
        };
        assert!(
            close((pts[1].x - pts[0].x).abs(), 4.),
            "marker length changed"
        );
        assert_eq!(style.width, 2., "marker stroke width changed");
    }
    assert!(
        !close(narrow_circle.0.x, wide_circle.0.x),
        "sample x should move"
    );
}

#[test]
fn errors_draw_before_markers_and_log_errors_match_builtin() {
    let symbol = "group([circle([0,0],2,fill='accent'), line([-1,0],[1,0],stroke='text')]) as @dot;";
    let zero = format!(
        "{symbol} draw chart([0,0],[100,100], x_axis=options(min=0,max=1), y_axis=options(min=0,max=4)) | scatter(x=[0,1],y=[1,2],error=[0,0],mark=@dot);"
    );
    let plain = format!(
        "{symbol} draw chart([0,0],[100,100], x_axis=options(min=0,max=1), y_axis=options(min=0,max=4)) | scatter(x=[0,1],y=[1,2],mark=@dot);"
    );
    assert_eq!(
        svg::to_svg(&compile(&zero).unwrap()),
        svg::to_svg(&compile(&plain).unwrap())
    );
    let with_error = format!(
        "{symbol} draw chart([0,0],[100,100], x_axis=options(min=0,max=1), y_axis=options(min=0,max=4)) | scatter(x=[0,1],y=[1,2],error=[0,1],mark=@dot);"
    );
    let fig = compile(&with_error).unwrap();
    let plain_fig = compile(&plain).unwrap();
    assert_eq!(
        fig.items.len(),
        plain_fig.items.len() + 3,
        "one sample gains two caps and a stem"
    );
    // The first sample has no error lines; its circle and short line are adjacent.
    let first = circles(&fig)[0].0;
    let idx = fig
        .items
        .iter()
        .position(|item| matches!(item, Item::Circle { center, .. } if *center == first))
        .unwrap();
    assert!(
        matches!(&fig.items[idx + 1], Item::Line { pts, .. } if pts == &[P::new(first.x - 1., first.y), P::new(first.x + 1., first.y)])
    );
    let second = circles(&fig)[1].0;
    let idx = fig
        .items
        .iter()
        .position(
            |item| matches!(item, Item::Circle { center, .. } if *center == second),
        )
        .unwrap();
    assert!(
        matches!(&fig.items[idx - 3], Item::Line { .. }),
        "stem before caps and marker"
    );
    for source in [
        format!("{symbol} draw chart([0,0],[100,100], y_axis=options(logarithmic=true)) | scatter(x=[0],y=[1],error=[2],mark=@dot);"),
        "draw chart([0,0],[100,100], y_axis=options(logarithmic=true)) | scatter(x=[0],y=[1],error=[2],mark='Circle');".to_string(),
    ] {
        assert!(compile(&source).is_err(), "{source}");
    }
}

#[test]
fn default_pen_gradients_and_visible_content_are_checked() {
    let source = "group([circle([0,0],2), line([-1,0],[1,0])]) as @dot; draw chart([0,0],[100,100]) | scatter(x=[0],y=[0],mark=@dot);";
    let fig = compile(source).unwrap();
    let found = circles(&fig);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].2.stroke, Some(palette::text()));
    assert_eq!(found[0].2.fill, None);
    let Item::Line { style, .. } = fig.items.last().unwrap() else {
        panic!("marker line");
    };
    assert_eq!(style.stroke, Some(palette::text()));
    assert_eq!(style.fill, None);
    assert_eq!(style.width, 1.);
    let gradient = "group([circle([0,0],2,fill=['warm','accent'])]) as @dot; draw chart([0,0],[100,100]) | scatter(x=[0],y=[0],mark=@dot);";
    let text = error_text(gradient);
    assert!(
        text.contains("item 1") && text.contains("fill") && text.contains("gradient"),
        "{text}"
    );
}

#[test]
fn custom_marks_render_in_every_writer() {
    let source = r#"
(c => group([circle([0,0],3,fill=@c),line([-2,0],[2,0],stroke="text")])) as @symbol;
@symbol("accent") as @dot;
draw chart([0,0],[160,80]) | scatter(x=[0,1,2],y=[0,1,0],mark=@dot,legend="A");
"#;
    let fig = compile(source).unwrap();
    let svg = svg::to_svg(&fig);
    assert!(svg.contains("#73d9ff"));
    assert!(helixlang::pdf::to_pdf(&fig).is_ok());
    #[cfg(feature = "png")]
    {
        assert!(helixlang::png::to_png(&fig, 1).is_ok());
        let text = helixlang::terminal::render(&fig, &Default::default()).unwrap();
        assert!(text.contains('A'));
    }
}

#[test]
fn source_maps_keep_plain_output_identical() {
    let source = r#"group([circle([0,0],1,fill="accent")]) as @dot;
draw chart([0,0],[100,100]) | scatter(x=[0,1],y=[0,1],mark=@dot,legend="A");"#;
    let plain = compile(source).unwrap();
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin()).unwrap();
    assert_eq!(svg::to_svg(&plain), svg::to_svg(mapped.figure()));
    assert_eq!(mapped.origins().len(), plain.items.len());
}

#[test]
fn second_item_fields_or_ink_coordinate_fail_before_any_sample() {
    let one = "group([circle([0,0],2,fill='accent'), circle([1,0],2,name='second')]) as @dot; draw chart([0,0],[100,100]) | scatter(x=[0],y=[0],mark=@dot);";
    let two = "group([circle([0,0],2,fill='accent'), circle([1,0],2,name='second')]) as @dot; draw chart([0,0],[100,100]) | scatter(x=[0,1],y=[0,1],mark=@dot);";
    let a = errors(one);
    let b = errors(two);
    assert!(
        a[0].msg.contains("item 2") && a[0].msg.contains("name"),
        "{a:?}"
    );
    assert_eq!(
        (a[0].line, &a[0].msg),
        (b[0].line, &b[0].msg),
        "sample count must not change a prepared symbol diagnostic"
    );
    let ink = "group([circle([0,0],2,fill='accent'), circle(anchor('ink','center'),2,fill='warm')]) as @dot; draw chart([0,0],[100,100]) | scatter(x=[0],y=[0],mark=@dot);";
    let text = error_text(ink);
    assert!(text.contains("item 2") && text.contains("at"), "{text}");
    let empty = "group([circle([0,0],3,fill='none',stroke='none')]) as @dot; draw chart([0,0],[100,100]) | scatter(x=[0],y=[0],mark=@dot);";
    assert!(error_text(empty).contains("visible"));
}

#[test]
fn invalid_host_group_records_are_rejected_without_panicking() {
    use helixlang::expr::Value::{Float, List, Text};
    let pair = |k: &str, v: expr::Value| List([Text(k.into()), v].into());
    let point = || List([Float(0.), Float(0.)].into());
    let children = |items: Vec<expr::Value>| List(items.into());
    let group = |items: Vec<expr::Value>| {
        List(
            [
                pair("kind", Text("group".into())),
                pair("children", children(items)),
            ]
            .into(),
        )
    };
    let circle = |fields: Vec<expr::Value>| {
        let mut out = vec![pair("kind", Text("circle".into()))];
        out.extend(fields);
        List(out.into())
    };
    let chart = "draw chart([0,0],[100,100]) | scatter(x=[0],y=[0],mark=@dot);";
    let sources = [
        // Missing radius.
        group(vec![circle(vec![pair("at", point())])]),
        // Duplicate circle radius field.
        group(vec![circle(vec![
            pair("at", point()),
            pair("r", Float(2.)),
            pair("r", Float(3.)),
        ])]),
        // Wrong kind.
        circle(vec![pair("at", point()), pair("r", Float(2.))]),
        // Children not an array.
        List(
            [
                pair("kind", Text("group".into())),
                pair("children", Float(1.)),
            ]
            .into(),
        ),
        // Matter with a forged non-text key.
        group(vec![List([List([Float(1.), Float(2.)].into())].into())]),
    ];
    for (i, dot) in sources.into_iter().enumerate() {
        let vars = Vars::from([("dot".into(), Var::Value(dot))]);
        assert!(compile_with(chart, &vars).is_err(), "host record {i}");
    }
}

#[test]
fn legend_uses_visible_bounds_and_matches_the_old_layout_only_for_builtins() {
    let custom = |left: f32, right: f32, fill: &str| {
        let cx = (left + right) / 2.;
        let r = (right - left) / 2.;
        format!("group([circle([{cx},0],{r},fill='{fill}')]) as @dot;")
    };
    let big = format!(
        "{} group([circle([10,0],5,fill='warm')]) as @right;",
        custom(-15., 5., "accent")
    );
    let source = format!(
        r#"{big}
draw chart([0,0],[100,100])
    | scatter(x=[0],y=[0],mark=@dot,legend="A")
    | scatter(x=[0],y=[0],mark=@right,legend="B");"#
    );
    let fig = compile(&source).unwrap();
    let found = circles(&fig);
    let sample = found
        .iter()
        .find(|(c, r, _)| close(c.x, 141.) && close(*r, 5.))
        .expect("right sample");
    let big_center = found
        .iter()
        .find(|(c, _, _)| close(c.x, 126.) && close(c.y, 87.))
        .unwrap_or_else(|| panic!("{found:?}"));
    assert!(
        close(sample.0.x, 141.) && close(sample.0.y, 64.4),
        "{:?}",
        sample.0
    );
    assert!(close(big_center.1, 10.));
    let texts: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, pos, .. } if text == "A" || text == "B" => {
                Some((text.clone(), *pos))
            }
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 2, "axis ticks do not use A or B");
    for (_, pos) in &texts {
        assert!(
            close(pos.x, 152.),
            "global left and right extents set label x: {pos:?}"
        );
    }
    let big_row = texts.iter().find(|(t, _)| t == "A").unwrap().1;
    let small_row = texts.iter().find(|(t, _)| t == "B").unwrap().1;
    assert!(big_row.y > small_row.y, "first row sits above second");

    // Swapping the order keeps the text column, and only row heights move.
    let swapped = format!(
        r#"{big}
draw chart([0,0],[100,100])
    | scatter(x=[0],y=[0],mark=@right,legend="B")
    | scatter(x=[0],y=[0],mark=@dot,legend="A");"#
    );
    let fig = compile(&swapped).unwrap();
    for (_, pos) in fig.items.iter().filter_map(|item| match item {
        Item::Text { text, pos, .. } if text == "A" || text == "B" => {
            Some((text.clone(), *pos))
        }
        _ => None,
    }) {
        assert!(close(pos.x, 152.));
    }

    // A custom mark without a legend does not move the column.
    let with_extra = format!(
        r#"{big}
draw chart([0,0],[100,100])
    | scatter(x=[0],y=[0],mark=@dot,legend="A")
    | scatter(x=[0],y=[0],mark=@right,legend="B")
    | scatter(x=[50],y=[50],mark=@dot);"#
    );
    let fig = compile(&with_extra).unwrap();
    for (_, pos) in fig.items.iter().filter_map(|item| match item {
        Item::Text { text, pos, .. } if text == "A" || text == "B" => {
            Some((text.clone(), *pos))
        }
        _ => None,
    }) {
        assert!(close(pos.x, 152.));
    }

    // Removing the only custom legend restores the built-in layout.
    let restored = format!(
        r#"{big}
draw chart([0,0],[100,100])
    | line(x=[0,1],y=[0,1],stroke="accent",legend="Line");"#
    );
    let fig = compile(&restored).unwrap();
    let pos = fig
        .items
        .iter()
        .find_map(|item| match item {
            Item::Text { text, pos, .. } if text == "Line" => Some(*pos),
            _ => None,
        })
        .unwrap();
    assert!(close(pos.x, 142.), "old layout label x {pos:?}");
}

#[test]
fn eccentric_and_stroked_markers_move_their_own_row_and_column() {
    let source = r#"
group([circle([5,0],5,fill='none',stroke='accent',width=4)]) as @dot;
draw chart([0,0],[100,100])
    | scatter(x=[0],y=[0],mark=@dot,legend="A");
"#;
    let fig = compile(source).unwrap();
    let found = circles(&fig);
    let legend = found
        .iter()
        .find(|(center, _, _)| close(center.x, 131.) && close(center.y, 90.))
        .unwrap_or_else(|| panic!("{found:?}"));
    assert_eq!(legend.2.width, 4.);
    let label = fig
        .items
        .iter()
        .find_map(|item| match item {
            Item::Text { text, pos, .. } if text == "A" => Some(*pos),
            _ => None,
        })
        .unwrap();
    assert!(
        close(label.x, 144.),
        "stroke extends the right bound: {label:?}"
    );
}

fn grouped_source() -> (&'static str, Vars) {
    let doc = include_str!("../docs/topics/groups.md");
    let source = doc
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let rows = table::read(include_str!("../docs/topics/groups/groups.tsv"))
        .unwrap()
        .rows;
    let vars = Vars::from([("groups".into(), rows)]);
    (source, vars)
}

#[test]
fn grouped_panels_align_markers_with_lines_and_legend() {
    let (source, vars) = grouped_source();
    let fig = compile_with(source, &vars).unwrap_or_else(|d| panic!("{source}: {d:?}"));
    let found = circles(&fig);
    assert_eq!(found.len(), 22, "20 sample markers and 2 legend markers");
    let series: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, .. } if pts.len() == 5 => Some(pts.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(series.len(), 4, "four data polylines");
    let centers: Vec<P> = found.iter().map(|(center, _, _)| *center).collect();
    let mut expected = Vec::new();
    expected.extend(series[0].iter().copied());
    expected.push(P::new(446., 302.4));
    expected.extend(series[1].iter().copied());
    expected.push(P::new(446., 283.2));
    expected.extend(series[2].iter().copied());
    expected.extend(series[3].iter().copied());
    for (actual, want) in centers.iter().zip(&expected) {
        assert!(
            close(actual.x, want.x) && close(actual.y, want.y),
            "{actual:?} != {want:?}"
        );
    }
    let texts: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, pos, .. } if text.starts_with("Signal") => {
                Some((text.clone(), *pos))
            }
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 2);
    assert!(texts.iter().all(|(_, p)| close(p.x, 462.)));
}

#[test]
fn source_maps_cover_each_custom_mark_item_and_clip_children() {
    let symbol = "group([circle([0,0],1,fill='accent'), line([1,0],[5,0],stroke='text')]) as @dot;";
    let source = format!(
        r#"{symbol}
each [0,1] as @x {{
  draw chart([0,0],[100,100]) | scatter(x=[@x],y=[0],mark=@dot);
}}"#
    );
    let mapped =
        compile_with_source_map(&source, &Vars::new(), Font::builtin()).unwrap();
    let per_copy = mapped
        .origins()
        .iter()
        .filter(|o| o.line == 3 && o.each_copy == Some(1))
        .count();
    let second = mapped
        .origins()
        .iter()
        .filter(|o| o.line == 3 && o.each_copy == Some(2))
        .count();
    assert!(per_copy > 2 && per_copy == second, "{:?}", mapped.origins());
    assert_eq!(mapped.origins().len(), mapped.figure().items.len());
    let clipped = format!(
        r#"{symbol}
draw rect([0,0],[100,100],name="window",fill="none",stroke="none");
draw group(clip="window") {{
  draw chart([0,0],[100,100]) | scatter(x=[0],y=[0],mark=@dot);
}}"#
    );
    let mapped =
        compile_with_source_map(&clipped, &Vars::new(), Font::builtin()).unwrap();
    let item = mapped
        .figure()
        .items
        .iter()
        .find(|item| matches!(item, Item::Clip { .. }))
        .unwrap();
    let Item::Clip { items, .. } = item else {
        unreachable!()
    };
    let clip_origin = mapped.origins().iter().find(|o| o.line == 3).unwrap();
    assert_eq!(clip_origin.children.len(), items.len());
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins()).unwrap();
    assert!(traced.contains("data-hxs-line=\"4\""));
}

#[test]
fn invisible_paint_cannot_create_or_enlarge_a_symbol() {
    let chart = |items: &str| {
        format!(
            "draw chart([0,0],[200,100]) | scatter(x=[1,2],y=[1,2],legend='A',mark=group([{items}]));"
        )
    };
    let visible = "circle([0,0],3,fill='warm')";
    let reference = svg::to_svg(&compile(&chart(visible)).unwrap());
    for blank in [
        "circle([500,0],3,fill=alpha('warm',0))",
        "line([0,0],[500,0],stroke=alpha('warm',0))",
        "circle([500,0],3,width=0)",
        "line([0,0],[500,0],width=0)",
    ] {
        assert!(
            error_text(&chart(blank)).contains("no visible drawing"),
            "{blank}"
        );
        let fig = compile(&chart(&format!("{visible},{blank}"))).unwrap();
        assert_eq!(svg::to_svg(&fig), reference, "{blank}");
    }
    let mixed = chart("circle([0,0],3,fill='warm',stroke=alpha('accent',0),width=100)");
    assert_eq!(svg::to_svg(&compile(&mixed).unwrap()), reference);
}

#[test]
fn scatter_group_children_share_the_drawing_array_budget() {
    use helixlang::parse::parse_subset;
    let src = "group(map(range(0,4096),i => circle([0,0],1))) as @g;
        options(mark=@g) as @s;
        each range(0,16) as @i {
            draw chart([0,0],[100,100]) | scatter(x=[1,2],y=[1,2],style=@s,legend='A');
        }";
    parse_subset(src).unwrap();
    for extra in [
        "draw group([circle([0,0],1)]);",
        "draw chart([0,0],[100,100]) | scatter(x=[1],y=[1],mark=@g);",
    ] {
        let err = parse_subset(&format!("{src}\n{extra}")).unwrap_err();
        assert!(err[0].msg.contains("65536"), "{err:?}");
    }
    parse_subset(&format!("{src}\ndraw chart([0,0],[100,100]) | scatter(x=[1],y=[1],style=@s,mark='Circle');")).unwrap();
}

#[test]
fn bound_mark_errors_use_the_consuming_series_location() {
    let src = "group([circle([0,0],3,name='X')]) as @dot;
options(x=[1],y=[2],mark=@dot) as @s;
draw chart([0,0],[100,100])
  | scatter(@s);";
    let d = &errors(src)[0];
    assert_eq!((d.line, d.col), (4, 5), "{d}");
    assert!(d.msg.contains("item 1") && d.msg.contains("name"));
}

#[test]
fn inherited_group_marks_on_paths_report_the_actual_type() {
    let d = error_text(
        "options(mark=group([circle([0,0],3)])) as @s;
        draw line([0,0],[10,0],style=@s);",
    );
    assert!(d.contains("group") && d.contains("scatter"), "{d}");
}

#[test]
fn grouped_symbols_follow_each_vertex_across_axis_changes() {
    let (source, vars) = grouped_source();
    let fixed = "min=3700, max=4300, grid=true";
    assert!(source.contains(fixed), "missing axis options to vary");
    for (axis, right, last_x, omit_first) in [
        (fixed, 420, 330.5, false),
        (fixed, 520, 405.5, false),
        ("grid=true", 420, 420., false),
        (
            "min=3700, max=4300, logarithmic=true, grid=true",
            420,
            335.42,
            false,
        ),
        (fixed, 420, 330.5, true),
    ] {
        let mut code = source
            .replace(fixed, axis)
            .replace("],[420,", &format!("],[{right},"));
        if omit_first {
            code = code.replace(
                "sort_by(@p:rows,",
                "sort_by(filter(@p:rows,r => if(@show,true,@r:x > 3750)),",
            );
        }
        let fig = compile_with(&code, &vars).unwrap();
        let lines = line_items(&fig);
        let series: Vec<_> = lines.iter().filter(|(pts, _)| pts.len() >= 4).collect();
        assert_eq!(series.len(), 4);
        let marks = circles(&fig);
        let bars: Vec<_> = lines
            .iter()
            .filter(|(p, _)| {
                p.len() == 2 && close(p[1].x - p[0].x, 4.) && close(p[0].y, p[1].y)
            })
            .collect();
        assert_eq!(marks.len(), if omit_first { 20 } else { 22 });
        assert_eq!(bars.len(), marks.len());
        let mut index = 0;
        for (i, (pts, _)) in series.iter().enumerate() {
            assert!(close(pts.last().unwrap().x, last_x));
            assert_eq!(pts.len(), if omit_first && i >= 2 { 4 } else { 5 });
            for (j, p) in pts.iter().enumerate() {
                if i >= 2 {
                    assert!(close(p.x, series[i - 2].0[j + usize::from(omit_first)].x));
                }
                let (center, r, _) = marks[index];
                let (bar, style) = bars[index];
                assert!(close(center.x, p.x) && close(center.y, p.y));
                assert!(close(r, 3.) && close(style.width, 1.));
                assert!(
                    close(bar[0].x, p.x - 2.)
                        && close(bar[1].x, p.x + 2.)
                        && close(bar[0].y, p.y)
                );
                index += 1;
            }
            if i < 2 {
                assert!(close(marks[index].0.x, right as f32 + 26.));
                index += 1;
            }
        }
        assert_eq!(index, marks.len());
    }
}

fn legend_example(heading: &str) -> &'static str {
    include_str!("../docs/maintenance/data-graphics.md")
        .split_once(heading)
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0
}

#[test]
fn manual_key_shares_the_series_pen_and_marks() {
    let source = legend_example("### 固定位置的线点同格");
    for (dash, radius, size) in [
        ([5, 3], 3, 12),
        ([2, 2], 3, 12),
        ([5, 3], 6, 12),
        ([5, 3], 3, 16),
    ] {
        let src = source
            .replace("[5,3] as", &format!("{dash:?} as"))
            .replace("3 as @radius", &format!("{radius} as @radius"))
            .replace("12 as @size", &format!("{size} as @size"));
        let src = if size == 16 {
            src.replace("\"A\"", "\"[A]{cut=bold}\"")
                .replace("\"B\"", "\"[B]{cut=bold}\"")
        } else {
            src
        };
        let mapped =
            compile_with_source_map(&src, &Vars::new(), Font::builtin()).unwrap();
        let fig = mapped.figure();
        let dashed: Vec<_> = line_items(fig)
            .into_iter()
            .filter(|(_, s)| s.dash.is_some())
            .collect();
        assert_eq!(dashed.len(), 2);
        for (_, style) in &dashed {
            assert_eq!(style.dash.unwrap().parts(), dash.map(|v| v as f32));
            assert_eq!(style.stroke, palette::get("accent"));
            assert_eq!(style.width, 2.);
        }
        assert_eq!(dashed[1].0, [P::new(216., 86.), P::new(248., 86.)]);
        let dots = circles(fig);
        assert_eq!(dots.len(), 5);
        assert!(dots.iter().all(|(_, r, _)| *r == radius as f32));
        assert_eq!(dots[3].0, P::new(232., 86.));
        assert_eq!(dots[4].0, P::new(232., 60.));
        assert_eq!(dots[3].2.fill, dots[0].2.fill);
        assert_eq!(dots[4].2.fill, dots[2].2.fill);
        let cut = if size == 16 {
            helixlang::Cut::Bold
        } else {
            helixlang::Cut::Plain
        };
        let labels: Vec<_> = fig
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Text {
                    text,
                    size,
                    pos,
                    cut,
                    ..
                } if text == "A" || text == "B" => {
                    Some((text.as_str(), *size, pos.x, *cut))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            labels,
            ["A", "B"].map(|name| (name, size as f32, 256., cut))
        );
        let origin = src
            .lines()
            .position(|l| l.starts_with("draw group"))
            .unwrap()
            + 1;
        assert!(
            mapped
                .origins()
                .iter()
                .rev()
                .take(5)
                .all(|o| o.line as usize == origin)
        );
    }
}

#[test]
fn manual_panel_keys_add_only_two_line_samples() {
    let (source, vars) = grouped_source();
    let mut original = compile_with(source, &vars).unwrap();
    let bare = source.replace("\"gc\",true", "\"gc\",false");
    let extra = legend_example("### 分组统计的手排对照");
    let mut manual = compile_with(&format!("{bare}\n{extra}"), &vars).unwrap();
    let keys = manual.items.split_off(manual.items.len() - 8);
    assert_eq!(
        svg::to_svg(&manual),
        svg::to_svg(&compile_with(&bare, &vars).unwrap())
    );
    for (i, chunk) in keys.as_chunks::<4>().0.iter().enumerate() {
        let y = [302.4, 283.2][i];
        let Item::Line { pts, style, .. } = &chunk[0] else {
            panic!("missing key line")
        };
        assert_eq!(pts, &[P::new(436., y), P::new(456., y)]);
        assert_eq!(style.stroke, palette::get(["accent", "warm"][i]));
        assert_eq!(style.width, 2.);
        assert!(style.dash.is_none());
        let end = original
            .items
            .iter()
            .position(
                |item| matches!(item, Item::Text { text, .. } if text.starts_with("Signal")),
            )
            .unwrap();
        manual.items.extend_from_slice(&chunk[1..]);
        // Move the original circle, crossbar and label after the data layers.
        original.items[end - 2..].rotate_left(3);
    }
    assert_eq!(svg::to_svg(&manual), svg::to_svg(&original));
}

#[test]
fn wide_key_moves_both_labels_but_keeps_data_centers() {
    for (r, x) in [(3., 243.), (14.5, 251.)] {
        let source = format!(
            r#"group([circle([0,0],{r},fill="warm",stroke="none")]) as @dot;
draw chart([0,0],[200,100])
    | line(x=[1,2],y=[3,5],stroke="accent",dash=[5,3],legend="A")
    | scatter(x=[1,2],y=[3,5],mark=@dot,legend="A");"#
        );
        let mapped =
            compile_with_source_map(&source, &Vars::new(), Font::builtin()).unwrap();
        let fig = mapped.figure();
        let dots = circles(fig);
        assert_eq!(dots[0].0, P::new(0., 0.));
        assert_eq!(dots[1].0, P::new(200., 100.));
        let labels: Vec<_> = fig
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Text { text, pos, .. } if text == "A" => Some(*pos),
                _ => None,
            })
            .collect();
        assert_eq!(labels.len(), 2);
        assert!(labels[0].y > labels[1].y);
        assert!(labels.iter().all(|p| close(p.x, x)));
        assert!(mapped.origins().iter().all(|o| o.line == 2));

        // A larger, unlabelled mark stays out of both legend rows.
        let extra = format!(
            "{} | scatter(x=[1.5],y=[4],mark=group([circle([0,0],30,fill='warm')]));",
            source.trim_end_matches(';')
        );
        let mut with_extra = compile(&extra).unwrap();
        assert!(matches!(
            with_extra.items.pop(),
            Some(Item::Circle { r: 30., .. })
        ));
        assert_eq!(svg::to_svg(&with_extra), svg::to_svg(fig));
    }
}

#[test]
fn invalid_custom_symbols_respect_series_validation_and_local_overrides() {
    let src = "options(mark=group([line([0,0],[0,0])])) as @s;
        draw chart([0,0],[100,100]) | scatter(x=[1],y=[1],style=@s);";
    assert!(error_text(src).contains("different endpoints"));
    compile(&src.replace("style=@s", "style=@s,mark='Circle'")).unwrap();
    let mismatched = src.replace("y=[1]", "y=[1,2]");
    let builtin = mismatched.replace("style=@s", "style=@s,mark='Circle'");
    assert_eq!(error_text(&mismatched), error_text(&builtin));
}
