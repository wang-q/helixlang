//! SVG path data uses the same compound path as a paths block.
use helixlang::{Item, P, Seg, Subpath, compile, pdf, svg};

fn paths(data: &str) -> Vec<Subpath> {
    let fig = compile(&format!(r#"draw svg("{data}");"#)).unwrap();
    let Item::Path { subpaths, .. } = &fig.items[0] else {
        panic!()
    };
    subpaths.clone()
}

#[test]
fn compact_numbers_repetition_and_close() {
    let p = paths("m1e1,2.5 2-.5 1 1h2 3V4z l1 0 M.5.5 H2v1");
    assert_eq!(p.len(), 3);
    assert!(p[0].closed);
    assert_eq!(p[0].segs[0], Seg::Line(P::new(12., -2.)));
    assert_eq!(p[0].segs[4], Seg::Line(P::new(18., -4.)));
    assert_eq!(p[1].start, p[0].start);
    assert_eq!(p[1].segs[0], Seg::Line(P::new(11., -2.5)));
    assert_eq!(p[2].segs[1], Seg::Line(P::new(2., -1.5)));
}

#[test]
fn smooth_curves_reflect_only_their_own_kind() {
    let p = paths("M0 0 q3 6 6 0 t6 0 S14 1 15 0 c1 1 2 2 3 0 s2 3 4 0 T25 0");
    let controls: Vec<_> = p[0]
        .segs
        .iter()
        .map(|s| match s {
            Seg::Curve { c1, c2, .. } => (*c1, *c2),
            _ => panic!(),
        })
        .collect();
    assert_eq!(controls[0], (P::new(2., -4.), P::new(4., -4.)));
    assert_eq!(controls[1], (P::new(8., 4.), P::new(10., 4.)));
    assert_eq!(controls[2].0, P::new(12., 0.));
    assert_eq!(controls[4].0, P::new(19., 2.));
    assert_eq!(controls[5].0, P::new(22., 0.));
}

#[test]
fn arcs_expand_radii_and_follow_flags() {
    for (flag, y) in [(1, 10.), (0, -10.)] {
        let p = paths(&format!("M0 0a-2 2 0 0{flag}20 0"));
        assert_eq!(p[0].segs.len(), 2);
        let Seg::Curve { to, .. } = p[0].segs[0] else {
            panic!()
        };
        assert!((to.y - y).abs() < 0.001);
        assert!((to.x - 10.).abs() < 0.001);
    }
    assert_eq!(paths("M0 0 A10 10 0 1 1 10 10")[0].segs.len(), 3);
    assert_eq!(
        paths("M0 0 A5 2 90 0 0 0 0 A0 2 90 0 0 3 4")[0].segs,
        [Seg::Line(P::new(3., -4.))]
    );
    let p = paths("M0 0 A10 5 90 0 1 0 20");
    let Seg::Curve { to, .. } = p[0].segs[0] else {
        panic!()
    };
    assert!((to.x - 5.).abs() < 0.001);
}

#[test]
fn bad_data_points_inside_the_string() {
    for d in [
        "",
        "L2 3",
        "M1 2",
        "M0,0 X1",
        "M0,,0",
        "M0 0 L1",
        "M0 0Z4",
        "M0 0L1 2,",
        "M0 0H1e999",
        "M0 0H1e-",
        "M0 0 A1 1 0 2 0 4 5",
        "M0 0 H树",
        "M3e38 0h3e38",
    ] {
        let err = compile(&format!(r#"draw svg("{d}");"#)).unwrap_err();
        assert!(err[0].msg.contains("SVG"), "{d}: {err:?}");
    }
    let err = compile("draw svg(\"M0 0\nL2 X\");").unwrap_err();
    assert_eq!((err[0].line, err[0].col), (2, 4));
}

#[test]
fn transformed_path_is_a_clip_region() {
    let fig = compile(
        r#"draw group(at=[10,20], scale=2) {
            draw svg("M1 2h10v4z", name='logo', fill='accent');
            draw group(clip='logo') {draw circle([0,0],10);}
        }"#,
    )
    .unwrap();
    let Item::Path { subpaths, .. } = &fig.items[0] else {
        panic!()
    };
    assert_eq!(subpaths[0].start, P::new(12., 16.));
    assert!(svg::to_svg(&fig).contains("clip-path="));
    assert!(pdf::to_pdf(&fig).is_ok());
}

#[test]
fn path_errors_use_source_columns_even_when_the_data_is_computed() {
    for source in [
        r#"draw svg("M0 0\nL2 X");"#,
        r"draw svg('M0\t0\r\nL2 X');",
        "draw svg(q(M0 0 L2 X));",
        "draw svg('M0 0 L2 X');",
    ] {
        let error = &compile(source).unwrap_err()[0];
        let col = source.find('X').unwrap() as u32 + 1;
        assert_eq!((error.line, error.col), (1, col), "{source}: {error}");
        assert!(error.msg.contains("SVG path"), "{error}");
    }
    for expression in [
        "@p",
        "str:upper(@p)",
        "q(M0 0 L2 X) | str:upper()",
        "'M0 0 L2 X' | str:upper()",
    ] {
        let source = format!(
            "'M0 0 L200 200 L2 X' as @p;\n  draw svg({expression});\ndraw text([1,2],'label');"
        );
        let errors = compile(&source).unwrap_err();
        assert_eq!(errors.len(), 1, "{source}: {errors:?}");
        assert_eq!(
            (errors[0].line, errors[0].col),
            (2, 12),
            "{source}: {errors:?}"
        );
        assert!(errors[0].msg.contains("SVG path"), "{errors:?}");
    }
    let source = "each ['M1 1 L2 2','M0 0 L200 200 L2 X'] as @p {\n  draw svg(@p);\n}";
    let errors = compile(source).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!((errors[0].line, errors[0].col), (2, 12), "{errors:?}");
    assert!(errors[0].msg.contains("`each` item 2"), "{errors:?}");

    let source = "(x => svg('M?')) as @f; draw svg('甲') | @f();";
    let error = &compile(source).unwrap_err()[0];
    assert!(error.msg.contains("SVG path"), "{error}");
    assert_eq!(error.col as usize, source.find("draw").unwrap() + 1);
    let direct = compile("draw svg(q(M0 0 L2 2));").unwrap();
    let bound = compile("'M0 0 L2 2' as @p; draw svg(@p);").unwrap();
    assert_eq!(svg::to_svg(&direct), svg::to_svg(&bound));
}

#[test]
fn project_icon_layers() {
    let page = include_str!("../docs/spec/paths.md");
    let (before, _) = page.split_once("<!-- fig svg-path -->").unwrap();
    let (_, block) = before.rsplit_once("```hxs").unwrap();
    let fig = compile(block.split_once("```").unwrap().0).unwrap();
    assert_eq!(fig.items.len(), 3);
    assert!(pdf::to_pdf(&fig).is_ok());
}

#[test]
fn compound_styles_and_diagnostics_follow_paths() {
    let fig = compile(
        r#"draw paths(fillrule='evenodd', fill='accent') {
        draw svg("M0 0 L20 0 20 20 Z M3 2 H5 V3 Z");
        draw circle([30,0],4);
    };"#,
    )
    .unwrap();
    let Item::Path { subpaths, .. } = &fig.items[0] else {
        panic!()
    };
    assert_eq!(subpaths.len(), 3);
    assert!(svg::to_svg(&fig).contains("fill-rule=\"evenodd\""));
    for key in ["| with(arrow='end')", "| with(zigzag=true)"] {
        let errors = compile(&format!(r#"draw svg("M0 0 L2 4") {key};"#)).unwrap_err();
        assert!(
            errors[0].msg.contains("`svg` does not support"),
            "{errors:?}"
        );
    }
}

#[test]
fn close_resets_control_and_relative_moveto_uses_start() {
    let p = paths("M1 1 Q2 5 6 9 Z m2 1 t6 3");
    assert_eq!(p[1].start, P::new(3., -2.));
    let Seg::Curve { c1, to, .. } = p[1].segs[0] else {
        panic!()
    };
    assert_eq!(c1, p[1].start);
    assert_eq!(to, P::new(9., -5.));
}

#[test]
fn an_axis_aligned_quarter_arc_stays_in_its_quadrant() {
    let fig =
        compile("draw svg('M0 56 A56 56 0 0 1 56 0 L0 0 Z',fill='warm',stroke='none');")
            .unwrap();
    assert_eq!(fig.bounds.min.x, 0.);
    assert_eq!(fig.bounds.max.x, 56.);
    assert_eq!(fig.bounds.size(), (56., 56.));
}
