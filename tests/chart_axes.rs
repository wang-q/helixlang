//! Numeric axes, overlay positions and titles use the same plot rectangle.
use helixlang::{Figure, Item, P, compile, execute, expr::Value, svg};

fn text(fig: &Figure, wanted: &str) -> (P, f32) {
    fig.items
        .iter()
        .find_map(|item| match item {
            Item::Text {
                text, pos, rotate, ..
            } if text == wanted => Some((*pos, *rotate)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing {wanted}"))
}

fn close(p: P, q: P) {
    assert!(
        (p.x - q.x).abs() < 0.002 && (p.y - q.y).abs() < 0.002,
        "{p:?} {q:?}"
    );
}

const AXES: &str = r##"chart([220,140],[20,40],
    x_axis=options(min=0.25,max=4,logarithmic=true,title="# ratios",grid=true,
        ticks=[0.25,0.5,[1,"Ref"],2,4]),
    y_axis=options(min=0,max=1,ticks=options(step=0.5),title="Survival"))"##;

#[test]
fn explicit_ticks_are_at_data_positions_with_or_without_samples() {
    let fig = compile(&format!("draw {AXES} | with(axes_only=true);")).unwrap();
    let chart = compile(&format!("draw {AXES} | line(x=[0.25,4],y=[0,1]);")).unwrap();
    let svg = svg::to_svg(&fig);
    assert!(svg.contains("# ratios"));
    for (name, x) in [
        ("0.25", 20.),
        ("0.5", 70.),
        ("Ref", 120.),
        ("2", 170.),
        ("4", 220.),
    ] {
        let (p, angle) = text(&fig, name);
        assert_eq!(angle, 0.);
        assert_eq!(p.x, x);
        assert_eq!(p, text(&chart, name).0);
        if x > 20. {
            assert!(fig.items.iter().any(|item| matches!(item,Item::Line{pts,..}
                if pts==&[P::new(x,40.),P::new(x,140.)])));
        }
    }
    let (p, angle) = text(&fig, "Survival");
    assert_eq!(angle, 90.);
    assert!(p.x < text(&fig, "0.0").0.x - 14.);
    let (p, angle) = text(&fig, "# ratios");
    assert_eq!(angle, 0.);
    assert_eq!(p.x, 120.);
    assert!(p.y < text(&fig, "Ref").0.y - 12.);
}

#[test]
fn titles_clear_rotated_categories_and_wide_numbers() {
    let src = r#"draw chart([0,0],[100,140],
        x_axis=options(categorical=true,autorotate=true,title="Region"),
        y_axis=options(title="Cost",ticks=options(prefix="USD ",step=1)))
        | bar(x=["Western","Northern","Southern"],y=[1,2,3]);"#;
    let fig = compile(src).unwrap();
    assert_eq!(text(&fig, "Northern").1, 90.);
    assert!(text(&fig, "Region").0.y < text(&fig, "Northern").0.y - 23.);
    let wide = compile(&src.replace("USD ", "Thousands of USD ")).unwrap();
    assert!(text(&wide, "Cost").0.x < text(&fig, "Cost").0.x - 35.);
    assert_eq!(text(&wide, "Region"), text(&fig, "Region"));
}

#[test]
fn axes_reject_missing_bounds_data_and_invalid_ticks() {
    for (tail, why) in [
        ("x_axis=options(min=0,max=1),y_axis=options(min=0))", "max"),
        (
            "x_axis=options(min=0,max=1),y_axis=options(categorical=true))",
            "categorical",
        ),
        (
            "x_axis=options(min=0,max=1),y_axis=options(min=0,max=1)) | line(x=[0,1],y=[0,1])",
            "series",
        ),
        (
            "x_axis=options(min=0,max=1),y_axis=options(min=0,max=1),stacked=true)",
            "stacked",
        ),
    ] {
        let src = format!("draw chart([0,0],[160,120],axes_only=true,{tail};");
        let errors = compile(&src).unwrap_err();
        assert!(
            errors.iter().any(|d| d.msg.contains(why)),
            "{src} {errors:?}"
        );
    }
    assert!(
        compile(&format!("draw {AXES};")).unwrap_err()[0]
            .msg
            .contains("series")
    );
    for list in [
        "[]",
        "[0,1]",
        "[1,5]",
        "[1,1]",
        "[1,1.00000000001]",
        "[1,0.5]",
        "[[1,3]]",
        "[null]",
        "[1/0]",
        "range(0,2049)",
    ] {
        let bad = AXES.replace(r#"[0.25,0.5,[1,"Ref"],2,4]"#, list);
        let errors =
            compile(&format!("draw {bad} | with(axes_only=true);")).unwrap_err();
        assert!(
            errors.iter().any(|d| d.msg.contains("tick") && d.line == 3),
            "{list} {errors:?}"
        );
    }
    for title in ["true", "false", "1", "[]", "' '", r#""a\nb""#] {
        let src = format!(
            "draw chart([0,0],[130,100],x_axis=options(title={title})) | scatter(x=[1],y=[2]);"
        );
        assert!(compile(&src).is_err(), "{title}");
    }
}

const SCALES: &str = "import('plot.hxs') as @plot;";

#[test]
fn computed_domains_match_native_axes_even_for_singletons_and_large_values() {
    for (xs, log) in [
        ("[5]", false),
        ("[0]", false),
        ("[-80]", false),
        ("[1,9]", true),
        ("[100]", true),
        ("[0.1,1,10]", true),
        ("[1e50,1e51]", false),
        ("[1e-51,2e-50]", true),
    ] {
        let render = |axis: &str| {
            let src = format!(
                "{SCALES}{xs} as @x; draw chart([0,0],[320,160],x_axis={axis}) | scatter(x=@x,y=map(@x,p=>5));"
            );
            svg::to_svg(&compile(&src).unwrap_or_else(|e| panic!("{src} {e:?}")))
        };
        assert_eq!(
            render(&format!("@plot:scale:axis(@x,{log})")),
            render(&format!("options(logarithmic={log})")),
            "{xs}"
        );
    }
}

#[test]
fn overlay_and_native_series_agree_after_outer_group_transform() {
    for (w, log) in [(120, false), (315, true)] {
        let src = format!(
            r#"{SCALES}
        @plot:scale:frame([{w},110],[10,20],options(min=1,max=100,logarithmic={log}),
                 options(min=-2,max=8)) as @f;
        draw group(at=[45,22],scale=2,rotate=90) {{
            draw @f:chart | line(x=[1,10,100],y=[-2,3,8],stroke="accent");
            draw circle(@f:at(10,3),2,fill="warm");
            draw circle([@f:x(1),@f:y(-2)],2,fill="warm");
        }}"#
        );
        let fig = compile(&src).unwrap_or_else(|e| panic!("{src}: {e:?}"));
        let data = fig
            .items
            .iter()
            .find_map(|i| match i {
                Item::Line { pts, .. } if pts.len() == 3 => Some(pts),
                _ => None,
            })
            .unwrap();
        let circles: Vec<_> = fig
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Circle { center, .. } => Some(*center),
                _ => None,
            })
            .collect();
        assert_eq!(circles.len(), 2);
        close(data[1], circles[0]);
        close(data[0], circles[1]);
        close(data[0], P::new(5., 42.));
        assert_eq!(
            text(
                &compile(&format!(
                    "draw group(rotate=90) {{ draw {AXES} | with(axes_only=true); }}"
                ))
                .unwrap(),
                "# ratios"
            )
            .1,
            90.
        );
    }
}

#[test]
fn scales_validate_before_mapping() {
    for bad in [
        "@plot:scale:axis([],false)",
        "@plot:scale:axis([1,null],false)",
        "@plot:scale:axis([0],true)",
        "@plot:scale:axis([1e308],true)",
        "@plot:scale:axis([-1e308,1e308],false)",
        "@plot:scale:frame([0,0],[1,0],@a,@a)",
        "@plot:scale:frame([0,0],[1,1],options(),@a)",
        "@plot:scale:frame([0,0],[1,1],options(min=1,max=1),@a)",
        "@plot:scale:frame([0,0],[1,1],options(min=0,max=1,logarithmic=true),@a)",
        "@plot:scale:frame([0,0],[1,1],options(min=0,max=1,categorical=true),@a)",
        "@f:x(-1)",
        "@f:y(11)",
        "@f:at(1,1/0)",
    ] {
        let src = format!(
            "{SCALES} options(min=0,max=10) as @a; @plot:scale:frame([0,0],[5,5],@a,@a) as @f; {bad}"
        );
        let e = execute(&src).unwrap_err();
        assert!(e[0].msg.contains("std:scale/axis.hxs"), "{bad} {e:?}");
    }
    let result = execute(&format!(
        "{SCALES}
        @plot:scale:frame([10,20],[210,120],options(min=1,max=100,logarithmic=true),
            options(min=-1,max=1,categorical=false)) as @f;
        @f:at(10,0)==[110,70]"
    ))
    .unwrap();
    assert_eq!(result.result, Some(Value::Bool(true)));
}

#[test]
fn explicit_tick_labels_are_kept_or_report_the_first_collision() {
    for (which, dimension) in [("x_axis", "width"), ("y_axis", "height")] {
        let src = format!(
            "draw chart([0,0],[20,10],{which}=options(\n    ticks=[[0,'Before'],[1,'After']])) | line(x=[0,1],y=[0,1]);"
        );
        let errors = compile(&src).expect_err("a requested tick label disappeared");
        assert!(
            errors.iter().any(|d| d.line == 2
                && d.msg.contains("tick 2")
                && d.msg.contains(dimension)),
            "{errors:?}"
        );
        compile(&src.replace("ticks=", "inner=true,ticks=")).unwrap();
        compile(&src.replace("20,10", "140,90")).unwrap();
        compile(&src.replace("[[0,'Before'],[1,'After']]", "options(step=1)")).unwrap();
    }
}

#[test]
fn automatic_log_limits_are_valid_before_they_are_reused() {
    let src = format!("{SCALES} @plot:scale:axis([2e-323,1e-315],true)");
    // The outward decade 10^-323 rounds below the supported explicit minimum.
    assert!(execute(&src).is_err());
}

#[test]
fn automatic_scientific_precision_distinguishes_the_major_ticks() {
    let labels = |range: &str, options: &str, width: usize| {
        let fig=compile(&format!("draw chart([0,0],[{width},100],axes_only=true,x_axis=options({range},ticks=options(format='sci',prefix='X',suffix='!',{options})),y_axis=options(min=0,max=1));")).unwrap();
        fig.items
            .into_iter()
            .filter_map(|i| match i {
                Item::Text { text, .. } if text.starts_with('X') => Some(text),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let a = "min=1000,max=1005";
    assert_eq!(
        labels(a, "step=1,minor=1", 600),
        (0..6).map(|i| format!("X1.00{i}e3!")).collect::<Vec<_>>()
    );
    assert_eq!(labels(a, "about=5", 600), labels(a, "step=1", 600));
    assert_eq!(labels(a, "step=1,decimals=1", 600), vec!["X1.0e3!"; 6]);
    assert_eq!(
        labels("min=-1002,max=-1000", "step=1", 600),
        ["X-1.002e3!", "X-1.001e3!", "X-1.000e3!"]
    );
    assert_eq!(
        labels("min=0.125,max=0.1252", "step=0.0001", 600),
        ["X1.250e-1!", "X1.251e-1!", "X1.252e-1!"]
    );
    assert_eq!(
        labels("min=999,max=1001", "step=1", 600),
        ["X9.990e2!", "X1.000e3!", "X1.001e3!"]
    );
    assert_eq!(
        labels("min=-1000,max=1000", "step=1000", 600),
        ["X-1.0e3!", "X0!", "X1.0e3!"]
    );
    assert_eq!(
        labels("min=10,max=1000,logarithmic=true", "step=1", 600),
        ["X10!", "X100!", "X1.0e3!"]
    );
    let narrow = labels(a, "step=1", 110);
    assert!((1..6).contains(&narrow.len()));
    assert!(narrow.iter().all(|s| s.starts_with("X1.00")));
}
