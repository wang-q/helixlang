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
        "line (0,0) (100,0) decorate={zigzag amplitude=(2,4,6) start=0.1 stop=0.85 segment-length=30};",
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
fn wave_uses_local_normals_and_keeps_the_original_name() {
    let fig = compile(
        "line (0,0) (40,0) (40,40) name=p decorate={wave segments=2 amplitude=5}; \
         circle (p,0.625) r=2;",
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
    for (opts, closed) in [("", true), ("start=0.75 rest=none", false)] {
        let (p, actual) = points(&format!(
            "line (0,0) (40,0) (40,40) (0,40) close decorate={{zigzag segments=1 amplitude=4 {opts}}};"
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
    let fig=compile(r#"arc center=(0,0) r=50 from=0 to=180 decorate={wave segments=2 amplitude=5} mark="0.5:Circle";"#).unwrap();
    let Item::Line { pts, .. } = &fig.items[0] else {
        panic!()
    };
    assert!((pts[4].x.hypot(pts[4].y) - 45.).abs() < 0.001);
    assert!(fig.items.len() > 1);
}

#[test]
fn reject_ambiguous_patterns_and_excessive_sampling() {
    for bad in [
        "wave",
        "wave amplitude=1 segments=0",
        "zigzag amplitude=1 segments=2.5",
        "wave amplitude=1 segments=999999999",
        "wave amplitude=1 segment-length=101",
        "wave amplitude=1 segments=2 segment-length=3",
        "wave amplitude=1 segments=1 stop=0.5 start=0.6",
        "wave segments=3 amplitude=(2,-1)",
        "wave segments=1 amplitude=2 rest=bad",
        "wave segments=1 amplitude=2 extra",
        "wave zigzag amplitude=2 segments=4",
        "square wave amplitude=2 segments=4",
        "square amplitude=1 segments=25001",
        "square=1 amplitude=2 segments=4",
    ] {
        let err =
            compile(&format!("line (0,0) (100,0) decorate={{{bad}}};")).unwrap_err();
        assert!(
            err.iter().any(|d| d.msg.contains("decorate")),
            "{bad}: {err:?}"
        );
    }
    for path in [
        "line (0,0) (0,0)",
        "line (0,0) (100,0) zigzag",
        "line (0,0) (100,0) wave=1,10",
    ] {
        assert!(
            compile(&format!("{path} decorate={{wave segments=1 amplitude=2}};"))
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
        "line (0,0) (100,0) decorate={zigzag amplitude=3 start=0.1 stop=0.7 segment-length=20 rest=none};",
    );
    assert_eq!(p.len(), 13);
    assert_eq!(p[12].x, 70.);
}

#[test]
fn square_switches_at_midpoint_and_returns_to_baseline() {
    let (pts, closed) =
        points("line (0,0) (40,0) decorate={square segments=1 amplitude=(3,5)};");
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
        "line (0,0) (0,100) decorate={square segment-length=40 amplitude=4 start=0.1 rest=none};",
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
        "line (0,0) (40,0) (40,40) (0,40) close decorate={square segments=4 amplitude=3};",
    );
    assert!(closed);
    assert_eq!(pts.len(), 16);
    assert_eq!(pts[0], P::new(0., 3.));
    assert_eq!(pts[15], P::new(0., -3.));
}

#[test]
fn clock_divider_exports_both_traces() {
    let fig = compile(
        r#"line (20,80) (340,80) decorate={square segments=8 amplitude=12} stroke=accent;
line (20,30) (340,30) decorate={square segments=4 amplitude=12} stroke=warm;"#,
    )
    .unwrap();
    assert_eq!(svg::to_svg(&fig).matches("<path ").count(), 2);
    assert!(pdf::to_pdf(&fig).unwrap().starts_with(b"%PDF"));
}
