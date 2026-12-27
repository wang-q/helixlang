use super::*;
use helixlang::{Seg, Subpath, svg};

fn curves(fig: &Figure) -> Vec<&Subpath> {
    fig.items
        .iter()
        .filter_map(|it| match it {
            Item::Path { subpaths, style } if style.width == 2.5 => {
                assert_eq!(subpaths.len(), 1);
                (!subpaths[0].closed).then_some(&subpaths[0])
            }
            _ => None,
        })
        .collect()
}

#[test]
fn linear_keeps_repeated_and_reversed_points() {
    let src = "draw chart([0,0],[120,80]) | line(x=[0,2,2,1],y=[0,1,1,2]);";
    let fig = compile(src).unwrap();
    let explicit = compile(&src.replace("]);", "],interpolate='linear');")).unwrap();
    assert_eq!(svg::to_svg(&fig), svg::to_svg(&explicit));
    assert_eq!(
        lines(&fig, 3)[0],
        &[
            P::new(0., 0.),
            P::new(120., 40.),
            P::new(120., 40.),
            P::new(60., 80.)
        ]
    );
}

#[test]
fn steps_preserve_observations_and_use_display_coordinates() {
    for (mode, xy) in [
        (
            "step-after",
            &[(0, 0), (120, 0), (120, 80), (180, 80), (180, 40)][..],
        ),
        (
            "step-before",
            &[(0, 0), (0, 80), (120, 80), (120, 40), (180, 40)][..],
        ),
        (
            "step-mid",
            &[
                (0, 0),
                (60, 0),
                (60, 80),
                (120, 80),
                (150, 80),
                (150, 40),
                (180, 40),
            ][..],
        ),
    ] {
        let src = format!(
            "draw chart([0,0],[180,80],x_axis=options(logarithmic=true)) | line(x=[1,100,1000],y=[0,2,1],style=options(interpolate='{mode}'));"
        );
        let fig = compile(&src).unwrap();
        let run = lines(&fig, 3)[0];
        assert_eq!(run.len(), xy.len());
        for (&p, &(x, y)) in run.iter().zip(xy) {
            point(p, x as f32, y as f32);
        }
    }
    let fig = compile(
        "draw chart([0,0],[120,80],x_axis=options(categorical=true))
            | line(x=['B','A'],y=[0,2],interpolate='step-mid');",
    )
    .unwrap();
    assert_eq!(
        lines(&fig, 3)[0],
        &[
            P::new(30., 0.),
            P::new(60., 0.),
            P::new(60., 80.),
            P::new(90., 80.)
        ]
    );
}

#[test]
fn gap_precedes_steps_and_only_measured_values_have_error_bars() {
    let fig = compile(
        "draw chart([0,0],[130,120],y_axis=options(min=0,max=6))
        | line(x=[0,1,10,11,13],y=[1,2,3,4,5],error=[1,1,1,1,1],
            gap=1,interpolate='step-mid',width=2.5,dash=[5,3],legend='Run');",
    )
    .unwrap();
    let runs = lines(&fig, 3);
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].len(), 4);
    point(runs[0][2], 5., 40.);
    point(runs[1][1], 105., 60.);
    let whiskers = fig
        .items
        .iter()
        .filter(|it| {
            matches!(it, Item::Line { pts, style, .. }
            if pts.len() == 2 && style.width == 2.5 && style.dash.is_none())
        })
        .count();
    assert_eq!(whiskers, 15);
    assert_eq!(labels(&fig).filter(|(s, _)| *s == "Run").count(), 1);
    assert!(fig.items.iter().any(|it| matches!(it, Item::Path { .. })));
}

#[test]
fn monotone_cubics_share_a_tangent_and_restart_at_gaps() {
    let fig = compile(
        "draw chart([0,0],[300,120],y_axis=options(min=0,max=4))
        | line(x=[0,1,2,6,7,8,10],y=[0,2,0,4,2,0,3],gap=1,
            width=2.5,dash=[5,2],interpolate='monotone');",
    )
    .unwrap();
    let paths = curves(&fig);
    assert_eq!(paths.len(), 2);
    let a = paths[0];
    assert_eq!(a.segs.len(), 2);
    point(a.start, 0., 0.);
    assert_eq!(
        a.segs[0],
        Seg::Curve {
            c1: P::new(10., 30.),
            c2: P::new(20., 60.),
            to: P::new(30., 60.)
        }
    );
    assert_eq!(
        a.segs[1],
        Seg::Curve {
            c1: P::new(40., 60.),
            c2: P::new(50., 30.),
            to: P::new(60., 0.)
        }
    );
    point(paths[1].start, 180., 120.);
    assert_eq!(
        paths[1].segs[0],
        Seg::Curve {
            c1: P::new(190., 100.),
            c2: P::new(200., 80.),
            to: P::new(210., 60.)
        }
    );
    let dashed = fig.items.iter().filter(|it| {
        matches!(it, Item::Path { subpaths, style }
            if !subpaths[0].closed && style.dash.is_some_and(|dash| dash.parts() == [5.,2.]))
    });
    assert_eq!(dashed.count(), paths.len());
}

#[test]
fn monotone_uses_local_log_positions_before_transforming_control_points() {
    let fig = compile(
        "draw group(at=[100,50],rotate=90,scale=2) {
        draw chart([0,0],[60,60],x_axis=options(logarithmic=true),y_axis=options(logarithmic=true))
            | line(x=[1,10,100],y=[1,100,1],width=2.5,interpolate='monotone');
    }",
    )
    .unwrap();
    let path = curves(&fig)[0];
    point(path.start, 100., 50.);
    let Seg::Curve { c1, c2, to } = path.segs[0] else {
        panic!()
    };
    point(c1, 40., 70.);
    point(c2, -20., 90.);
    point(to, -20., 110.);
}

#[test]
fn uneven_intervals_and_plateaus_cannot_overshoot() {
    let fig = compile(
        "draw chart([0,0],[600,100])
        | line(x=[0,0.01,1,2,5,6],y=[0,6,7,7,10,2],width=2.5,interpolate='monotone');",
    )
    .unwrap();
    let path = curves(&fig)[0];
    assert_eq!(path.segs.len(), 5);
    let mut p = path.start;
    for &seg in &path.segs {
        let Seg::Curve { c1, c2, to } = seg else {
            panic!()
        };
        let range = p.y.min(to.y)..=p.y.max(to.y);
        assert!(range.contains(&c1.y) && range.contains(&c2.y));
        assert!(p.x < c1.x && c1.x < c2.x && c2.x < to.x);
        for i in 1..20 {
            let t = i as f64 / 20.;
            let u = 1. - t;
            let y = u * u * u * p.y as f64
                + 3. * u * u * t * c1.y as f64
                + 3. * u * t * t * c2.y as f64
                + t * t * t * to.y as f64;
            assert!(range.contains(&(y as f32)));
        }
        p = to;
    }
}

#[test]
fn monotone_requires_increasing_mapped_x_in_each_run_even_for_pairs() {
    for (xs, row) in [
        ("0,0", 2),
        ("1,0", 2),
        ("0,1,8,9,9", 5),
        ("0,1,1.000000001", 3),
    ] {
        let ys = xs
            .split(',')
            .enumerate()
            .map(|(i, _)| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let src = format!(
            "draw chart([0,0],[100,100])\n  | line(x=[{xs}],y=[{ys}],gap=2,\n        interpolate='monotone');"
        );
        let ds = compile(&src).unwrap_err();
        assert!(
            ds.iter().any(|d| d.line == 3
                && d.msg.contains("strictly increasing")
                && d.msg.contains(&format!("row {row}"))),
            "{ds:?}"
        );
    }
    let src = "draw chart([0,0],[100,100]) | line(x=[8,9,0,1],y=[1,2,3,4],gap=2);";
    let explicit = src.replace("gap=2", "gap=2,interpolate='monotone'");
    assert_eq!(
        svg::to_svg(&compile(src).unwrap()),
        svg::to_svg(&compile(&explicit).unwrap())
    );
}

#[test]
fn bound_line_options_report_the_applying_call_or_inline_override() {
    for (options, call, site, message) in [
        ("interpolate='monotone'", "line(@opts)", "line(", "row 2"),
        ("fading='unknown'", "line(@opts)", "line(", "fading"),
        (
            "interpolate='linear'",
            "line(@opts | with(interpolate='spline'))",
            "interpolate",
            "spline",
        ),
        (
            "fading='north'",
            "line(@opts | with(fading='unknown'))",
            "fading",
            "unknown",
        ),
    ] {
        let src = format!(
            "options(x=[0,0],y=[1,2],{options}) as @opts;\n\
             draw chart([0,0],[100,80])\n    | {call};"
        );
        let ds = compile(&src).unwrap_err();
        let col = src.lines().nth(2).unwrap().find(site).unwrap() as u32 + 1;
        assert!(
            ds.iter()
                .any(|d| { (d.line, d.col) == (3, col) && d.msg.contains(message) }),
            "{ds:?}"
        );
    }
}

#[test]
fn unsupported_modes_and_consumers_reject_the_option_at_its_source() {
    let xy = "x=[0,1],y=[1,2]";
    for (args, part) in [
        ("interpolate='spline'", "interpolate"),
        ("interpolate=7", "interpolate"),
        ("interpolat='linear'", "interpolat"),
        ("error=[1,1],fill='warm',interpolate='step-after'", "band"),
        (
            "error=[1,1],fill='warm',style=options(interpolate='monotone')",
            "band",
        ),
    ] {
        let src = format!("draw chart([0,0],[100,100])\n    | line({xy},{args});");
        let ds = compile(&src).unwrap_err();
        assert!(
            ds.iter().any(|d| d.line == 2 && d.msg.contains(part)),
            "{ds:?}"
        );
    }
    for series in ["scatter", "bar", "histogram"] {
        let upper = if series == "histogram" {
            ",upper=[1,2]"
        } else {
            ""
        };
        let src = format!(
            "draw chart([0,0],[100,100]) | {series}({xy}{upper},interpolate='linear');"
        );
        assert!(
            compile(&src)
                .unwrap_err()
                .iter()
                .any(|d| d.msg.contains("interpolate"))
        );
    }
    assert!(compile("draw line([0,0],[1,2],interpolate='linear');").is_err());
}

#[test]
fn the_two_cities_have_the_same_vertices_in_both_panels() {
    let source = example("city-temperatures");
    let fig = plot("city-temperatures", "temperature");
    let polylines = lines(&fig, 12);
    let paths = curves(&fig);
    assert_eq!(polylines.len(), 2);
    assert_eq!(paths.len(), 2);
    for i in 0..2 {
        let run = polylines[i];
        let path = paths[i];
        assert_eq!(run.len(), 12);
        assert_eq!(path.segs.len(), 11);
        point(path.start, 22., if i == 0 { 42. } else { 23.4 });
        let mut prev = path.start;
        for (seg, p) in path.segs.iter().zip(&run[1..]) {
            let &Seg::Curve { c1, c2, to } = seg else {
                panic!()
            };
            point(to, p.x, p.y - 250.);
            let range = prev.y.min(to.y)..=prev.y.max(to.y);
            assert!(range.contains(&c1.y) && range.contains(&c2.y));
            prev = to;
        }
        point(prev, 506., if i == 0 { 57.6 } else { 28.8 });
    }
    point(polylines[0][7], 330., 409.);
    point(polylines[1][6], 286., 352.);
    for city in ["Tokyo", "London"] {
        assert_eq!(labels(&fig).filter(|(s, _)| *s == city).count(), 2);
    }
    assert_eq!(
        fig.items
            .iter()
            .filter(|it| matches!(it, Item::Circle { .. }))
            .count(),
        52
    );
    let swapped = tsv("temperature")
        .replace("Tokyo", "other")
        .replace("London", "Tokyo")
        .replace("other", "London");
    let other = compile_with(&source, &data("temperature", &swapped)).unwrap();
    assert_eq!(lines(&other, 12)[0], polylines[1]);
    let same = source.replace("\"warm\"", "\"accent\"");
    let one_ink =
        compile_with(&same, &data("temperature", &tsv("temperature"))).unwrap();
    assert_eq!(curves(&one_ink), paths);
    let missing = "month\tcity\ttemp\nJan\tTokyo\t7\n";
    let one = compile_with(&source, &data("temperature", missing)).unwrap();
    assert_eq!(labels(&one).filter(|(s, _)| *s == "Tokyo").count(), 2);
    assert!(!labels(&one).any(|(s, _)| s == "London"));
}

#[test]
fn a_monthly_step_holds_the_previous_value_until_the_next_date() {
    let fig = compile(&example("monthly-step")).unwrap();
    let run = lines(&fig, 3)[0];
    assert_eq!(run.len(), 23);
    for (i, x, y) in [
        (0, 24., 102.),
        (1, 72., 102.),
        (2, 72., 182.),
        (21, 552., 176.),
        (22, 552., 112.),
    ] {
        point(run[i], x, y);
    }
}
