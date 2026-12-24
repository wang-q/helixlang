use helixlang::{Item, P, compile, pdf, svg};

fn points(src: &str) -> (Vec<P>, bool) {
    let fig = compile(src).unwrap();
    let Item::Line { pts, closed, .. } = &fig.items[0] else {
        panic!()
    };
    (pts.clone(), *closed)
}

#[test]
fn repeat_spacing_and_alternating_amplitudes() {
    let (p, closed) = points(
        "draw line([0,0],[100,0]) | decorate(options() | zigzag() | amplitude([2,4,6]) | start(0.1) | stop(0.85) | step(30));",
    );
    assert!(!closed);
    assert_eq!(p.len(), 11);
    for (i, x, y) in [
        (0, 0., 0.),
        (1, 10., 0.),
        (2, 17.5, 2.),
        (4, 32.5, -4.),
        (6, 47.5, 6.),
        (8, 62.5, -2.),
        (9, 70., 0.),
        (10, 100., 0.),
    ] {
        assert!(
            (p[i].x - x).abs() < 0.001 && (p[i].y - y).abs() < 0.001,
            "{p:?}"
        );
    }
}

#[test]
fn a_fixed_step_and_an_exact_period_count_agree() {
    for kind in ["wave", "zigzag", "square", "coil"] {
        let pattern = format!(
            "draw line([0,0],[120,0]) | decorate(options() | {kind}() | amplitude(4) | step(20));"
        );
        let count = pattern.replace("step(20)", "segments(6)");
        assert_eq!(
            svg::to_svg(&compile(&pattern).unwrap()),
            svg::to_svg(&compile(&count).unwrap()),
            "{kind}"
        );
    }
}

#[test]
fn wave_uses_local_normals_and_keeps_the_original_name() {
    let fig = compile(
        "draw line([0,0],[40,0],[40,40]) | name('p') | decorate(options() | wave() | segments(2) | amplitude(5));  draw circle(on_path('p',0.625),2);",
    )
    .unwrap();
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!()
    };
    assert_eq!(pts[4], P::new(10., 5.));
    assert_eq!(pts[20], P::new(35., 10.));
    let Item::Circle { center, .. } = fig.items[1] else {
        panic!()
    };
    assert_eq!(center, P::new(40., 10.));
}

#[test]
fn closing_edge_participates_and_a_gap_opens_it() {
    for (opts, closed) in [("", true), ("| start(0.75) | rest('none')", false)] {
        let (p, actual) = points(&format!(
            "draw line([0,0],[40,0],[40,40],[0,40]) | close() | decorate(options() | zigzag() | segments(1) | amplitude(4) {opts});"
        ));
        assert_eq!(actual, closed);
        if !closed {
            assert_eq!(p[0], P::new(0., 40.));
            assert_eq!(p[1], P::new(4., 30.));
        }
    }
}

#[test]
fn arc_wave_follows_the_radius_and_supports_marks() {
    let fig=compile(r#"draw arc([0,0]) | r(50) | angle([0,180]) | decorate(options() | wave() | segments(2) | amplitude(5)) | mark("0.5:Circle");"#).unwrap();
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!()
    };
    assert!((pts[4].x.hypot(pts[4].y) - 45.).abs() < 0.001);
    assert!(fig.items.len() > 1);
}

#[test]
fn reject_ambiguous_patterns_and_excessive_sampling() {
    for bad in [
        "| wave()",
        "| wave() | amplitude(1) | segments(0)",
        "| zigzag() | amplitude(1) | segments(2.5)",
        "| wave() | amplitude(1) | segments(999999999)",
        "| wave() | amplitude(1) | step(101)",
        "| wave() | amplitude(1) | step(0)",
        "| wave() | amplitude(1) | step(-1)",
        "| wave() | amplitude(1) | step([4,2])",
        "| wave() | amplitude(1) | segments(2) | step(3)",
        "| wave() | amplitude(1) | segments(1) | stop(0.5) | start(0.6)",
        "| wave() | segments(3) | amplitude([2,-1])",
        "| wave() | segments(1) | amplitude(2) | rest('bad')",
        "| wave() | zigzag() | amplitude(2) | segments(4)",
        "| square() | wave() | amplitude(2) | segments(4)",
        "| coil() | square() | amplitude(2) | segments(2)",
        "| coil() | amplitude(1) | segments(16667)",
        "| square() | amplitude(1) | segments(25001)",
    ] {
        let err = compile(&format!(
            "draw line([0,0],[100,0]) | decorate(options() {bad});"
        ))
        .unwrap_err();
        assert!(
            err.iter().any(|d| d.msg.contains("decorate")),
            "{bad}: {err:?}"
        );
    }
    for (bad, reason) in [
        ("| wave() | extra()", "UnknownName"),
        (
            "| coil() | segments(1) | amplitude(3) | factor(2)",
            "UnknownName",
        ),
        ("| square(1)", "Arity"),
    ] {
        let src = format!("draw line([0,0],[100,0]) | decorate(options() {bad});");
        let err = compile(&src).unwrap_err();
        assert!(err[0].msg.contains(reason), "{bad}: {err:?}");
    }
    for path in [
        "draw line([0,0],[0,0])",
        "draw line([0,0],[100,0]) | zigzag()",
        "draw line([0,0],[100,0]) | wave([1,10])",
    ] {
        assert!(
            compile(&format!(
                "{path} | decorate(options() | wave() | segments(1) | amplitude(2));"
            ))
            .is_err()
        );
    }
}

#[test]
fn exon_skipping_renders_in_both_writers() {
    let fig = compile(include_str!("../figures/splicing.hxs")).unwrap();
    assert!(svg::to_svg(&fig).contains("Spliced RNA"));
    assert!(pdf::to_pdf(&fig).unwrap().starts_with(b"%PDF"));
}

#[test]
fn decimal_interval_fits_three_full_cycles() {
    let (p, _) = points(
        "draw line([0,0],[100,0]) | decorate(options() | zigzag() | amplitude(3) | start(0.1) | stop(0.7) | step(20) | rest('none'));",
    );
    assert_eq!(p.len(), 13);
    assert_eq!(p[12].x, 70.);
}

#[test]
fn square_switches_at_midpoint_and_returns_to_baseline() {
    let (pts, closed) = points(
        "draw line([0,0],[40,0]) | decorate(options() | square() | segments(1) | amplitude([3,5]));",
    );
    assert!(!closed);
    assert_eq!(
        pts,
        vec![
            P::new(0., 0.),
            P::new(0., 3.),
            P::new(20., 3.),
            P::new(20., -5.),
            P::new(40., -5.),
            P::new(40., 0.)
        ]
    );
}

#[test]
fn square_follows_the_left_normal_and_leaves_the_remainder() {
    let (pts, _) = points(
        "draw line([0,0],[0,100]) | decorate(options() | square() | step(40) | amplitude(4) | start(0.1) | rest('none'));",
    );
    assert_eq!(pts.len(), 10);
    for (p, (x, y)) in pts.iter().zip([
        (0., 10.),
        (-4., 10.),
        (-4., 30.),
        (4., 30.),
        (4., 50.),
        (-4., 50.),
        (-4., 70.),
        (4., 70.),
        (4., 90.),
        (0., 90.),
    ]) {
        assert!(
            (p.x - x).abs() < 0.001 && (p.y - y).abs() < 0.001,
            "{pts:?}"
        );
    }
}

#[test]
fn closed_square_wave_joins_the_last_plateau_to_the_first() {
    let (pts, closed) = points(
        "draw line([0,0],[40,0],[40,40],[0,40]) | close() | decorate(options() | square() | segments(4) | amplitude(3));",
    );
    assert!(closed);
    assert_eq!(pts.len(), 16);
    assert_eq!(pts[0], P::new(0., 3.));
    assert_eq!(pts[15], P::new(0., -3.));
}

#[test]
fn clock_divider_exports_both_traces() {
    let fig = compile(
        r#"draw line([20,80],[340,80]) | decorate(options() | square() | segments(8) | amplitude(12)) | stroke('accent');
draw line([20,30],[340,30]) | decorate(options() | square() | segments(4) | amplitude(12)) | stroke('warm');"#,
    )
    .unwrap();
    assert_eq!(svg::to_svg(&fig).matches("<path ").count(), 2);
    assert!(pdf::to_pdf(&fig).unwrap().starts_with(b"%PDF"));
}

fn spring(src: &str) -> helixlang::Subpath {
    let fig = compile(src).unwrap();
    let Item::Path { subpaths, .. } = &fig.items[0] else {
        panic!()
    };
    assert_eq!(subpaths.len(), 1);
    subpaths[0].clone()
}

#[test]
fn single_coil_is_one_arch_with_exact_peak() {
    let path = spring(
        "draw line([0,0],[40,0]) | decorate(options() | coil() | segments(1) | amplitude(6));",
    );
    assert_eq!(path.start, P::new(0., 0.));
    let [helixlang::Seg::Curve { c1, c2, to }] = path.segs[..] else {
        panic!()
    };
    assert_eq!(
        (c1, c2, to),
        (P::new(0., 8.), P::new(40., 8.), P::new(40., 0.))
    );
}

#[test]
fn coil_reverses_under_each_interior_join_and_keeps_leads() {
    use helixlang::Seg::*;
    let path = spring(
        "draw line([0,0],[100,0]) | decorate(options() | coil() | step(40) | start(0.1) | amplitude([6,3]));",
    );
    let [
        Line(a),
        Curve { to: b, .. },
        Curve { c1, c2, to: c },
        Curve { to: d, .. },
        Line(e),
    ] = path.segs[..]
    else {
        panic!("{path:?}")
    };
    for (p, x) in [(a, 10.), (b, 60.), (c, 40.), (d, 90.), (e, 100.)] {
        assert!((p.x - x).abs() < 0.001 && p.y.abs() < 0.001);
    }
    assert_eq!((c1.y, c2.y), (-4., -4.));
    assert!(!path.closed);
}

#[test]
fn coil_follows_an_arc_and_closes_without_a_straight_seam() {
    let arc = spring(
        "draw arc([0,0]) | r(50) | angle([0,180]) | decorate(options() | coil() | segments(4) | amplitude(6) | start(0.25) | stop(0.75) | rest('none'));",
    );
    assert_eq!(arc.segs.len(), 7);
    assert!((arc.start.x - 35.35534).abs() < 0.001);
    let ring = spring(
        "draw line([0,0],[40,0],[40,40],[0,40]) | close() | decorate(options() | coil() | segments(8) | amplitude(3));",
    );
    assert!(ring.closed);
    assert_eq!(ring.segs.len(), 16);
    assert!(
        matches!(ring.segs.last(), Some(helixlang::Seg::Curve{to,..}) if *to==ring.start)
    );
}

#[test]
fn stretched_spring_keeps_turn_count_in_both_outputs() {
    let fig = compile(
        "draw line([20,90],[180,90]) | decorate(options() | coil() | segments(8) | amplitude(12)) | stroke('accent');
draw line([20,30],[260,30]) | decorate(options() | coil() | segments(8) | amplitude(12)) | stroke('warm');",
    )
    .unwrap();
    assert_eq!(svg::to_svg(&fig).matches(" C ").count(), 30);
    assert!(pdf::to_pdf(&fig).is_ok());
}

#[test]
fn coils_reject_an_unsplittable_ring_and_nonfinite_handles() {
    for src in [
        "draw line([0,0],[40,0],[40,40]) | close() | decorate(options() | coil() | segments(1) | amplitude(3));",
        "draw line([0,0],[40,0]) | decorate(options() | coil() | segments(1) | amplitude(3e38));",
    ] {
        let errors = compile(src).unwrap_err();
        assert!(
            errors.iter().any(|error| error.msg.contains("coil")),
            "{errors:?}"
        );
    }
}

#[test]
fn spring_marks_and_arrows_do_not_change_the_named_axis() {
    let fig = compile(r#"draw line([0,0],[160,0]) | name('p') | decorate(options() | coil() | segments(6) | amplitude(8)) | arrow('end') | mark("0.5:Circle");
draw circle(on_path('p',0.5),2);"#).unwrap();
    assert!(fig.items.len() > 2);
    assert!(
        matches!(fig.items.last(),Some(Item::Circle{center,..}) if *center == P::new(80.,0.))
    );
    assert!(pdf::to_pdf(&fig).is_ok());
}
