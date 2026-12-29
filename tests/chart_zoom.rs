//! Large off-screen coordinates must not reach the rasterizer or erase a crossing.
use helixlang::{Figure, Item, P, compile, pdf, svg};

const PLOT: &str = "draw chart([0,0],[240,120],
    x_axis=options(window=[0,10]),y_axis=options(window=[0,10]))";

fn figure(series: &str) -> Figure {
    compile(&format!(
        "page options(bbox=[[-30,-30],[270,150]]); {PLOT} | {series};"
    ))
    .unwrap_or_else(|e| panic!("{series}: {e:?}"))
}

fn data(fig: &Figure) -> &[Item] {
    fig.items
        .iter()
        .find_map(|it| match it {
            Item::Clip { items, .. } => Some(items.as_slice()),
            _ => None,
        })
        .unwrap_or_default()
}

fn points(item: &Item) -> &[P] {
    match item {
        Item::Line { pts, .. } => pts,
        _ => panic!("expected straight segments"),
    }
}

fn close(v: f32, want: f32) {
    assert!((v - want).abs() < 0.01, "{v} != {want}");
}

fn check_extent(f: &Figure) {
    let bounds = helixlang::bounds_of(data(f), &f.font).unwrap();
    for point in [bounds.min, bounds.max] {
        assert!(point.x.abs().max(point.y.abs()) < 4096., "{bounds:?}");
    }
}

#[test]
fn both_ends_can_be_far_outside_in_either_direction() {
    for n in [100_000, 10_000_000, 1_000_000_000] {
        for (u, v) in [(-n, n), (n, -n)] {
            let f = figure(&format!(
                "line(x=[{u},{v}],y=[{},{}],width=3,stroke='#fa2626')",
                u + 3,
                v + 3
            ));
            let pts = points(&data(&f)[0]);
            assert_eq!(pts.len(), 2);
            let [a, b] = [pts[0], pts[1]];
            assert_eq!(a.x < b.x, u < v);
            assert!(a.x.min(b.x) <= 0. && a.y.max(b.y) >= 120.);
            let slope = (b.y - a.y) / (b.x - a.x);
            close(a.y - a.x * slope, 36.);
            close(a.x + (120. - a.y) / slope, 168.);
            assert!(a.x.abs().max(b.x.abs()) < 4096.);
        }
    }
}

#[test]
fn zoomed_output_contains_the_expected_ink_and_no_extra_edges() {
    for series in [
        "line(x=[-1000000000,1000000000],y=[-999999997,1000000003],width=3,stroke='#fa2626')",
        "line(x=[-1000000000,1000000000],y=[5,5],width=3,stroke='#fa2626')",
        "histogram(x=[-1000000000],upper=[1000000000],y=[6],fill='#fa2626')",
        "area(x=[-1000000000,1000000000],low=[4,4],high=[6,6],fill='#fa2626')",
        "tile(x=[-1000000000],upper=[1000000000],low=[4],high=[6],fill='#fa2626')",
        "scatter(x=[2.5],y=[5],low=[-1000000000],high=[1000000000],r=2,stroke='#fa2626')",
        "line(x=[-1000000000,1000000000],y=[5,5],interpolate='step-mid',width=3,stroke='#fa2626')",
    ] {
        let f = figure(series);
        check_extent(&f);
        assert!(svg::to_html(&f, "zoom").contains("clip-path="));
        pdf::to_pdf(&f).unwrap();
        #[cfg(feature = "png")]
        {
            use helixlang::{png, terminal};
            let pix =
                tiny_skia::Pixmap::decode_png(&png::to_png(&f, 2).unwrap()).unwrap();
            let ink = |x, y| {
                let c = pix.pixel(x, y).unwrap();
                c.red() > c.green().saturating_add(80) && c.alpha() > 80
            };
            let j = if series.contains("999999997") {
                168
            } else {
                180
            };
            assert!(ink(180, j), "{series}");
            assert!(!(0..360).any(|y| ink(46, y) || ink(550, y)));
            assert!(!(0..600).any(|x| ink(x, 48) || ink(x, 314)));
            terminal::render(&f, &Default::default()).unwrap();
        }
    }
}

#[test]
fn a_collapsed_offscreen_bin_does_not_invalidate_a_visible_neighbor() {
    for series in [
        "histogram(x=[1,999999999],upper=[2,1000000000],y=[2,3])",
        "tile(x=[1,999999999],upper=[2,1000000000],low=[0,0],high=[2,3],fill='warm')",
    ] {
        for (win, left) in [("[0,10]", 40.), ("[999999990,1000000000]", 360.)] {
            let src = format!(
                "draw chart([0,0],[400,120],x_axis=options(min=0,max=1000000000,window={win}),y_axis=options(min=0,max=4)) | {series};"
            );
            let f = compile(&src).unwrap();
            assert_eq!(data(&f).len(), 1);
            let pts = points(&data(&f)[0]);
            close(pts[0].x, left);
            close(pts[2].x, left + 40.);
            assert!(compile(&src.replace("999999999", "1000000001")).is_err());
            assert!(compile(&src.replace("max=1000000000", "max=500")).is_err());
            assert!(
                compile(&src.replace(&format!(",window={win}"), "")).unwrap_err()[0]
                    .msg
                    .contains("row 2")
            );
        }
    }
}

#[test]
fn excursions_preserve_the_original_phase_and_leave_no_bridge() {
    let f = figure(
        "line(x=[-1000000000,1000000000,1000000000,-1000000000],y=[2,2,8,8],dash=[4,3])",
    );
    assert_eq!(data(&f).len(), 2);
    for (i, it) in data(&f).iter().enumerate() {
        let pts = points(it);
        for p in pts {
            close(p.y, if i == 0 { 24. } else { 96. });
        }
        let length = if i == 0 {
            24e9 + f64::from(pts[0].x)
        } else {
            72e9 + 72. - f64::from(pts[0].x)
        };
        close(it.style().unwrap().dashphase, (length % 7.) as f32);
    }
    let f = figure("line(x=[-1000000000,1000000000],y=[3,5],gap=2)");
    assert!(data(&f).iter().all(|p| !matches!(p, Item::Line { .. })));
    let f = figure(
        "line(x=[-1000000000,1000000000],y=[2000000000,3000000000],legend='Empty')",
    );
    assert!(data(&f).is_empty());
    assert!(svg::to_svg(&f).contains("Empty"));
}

#[test]
fn transformed_positions_and_original_neighbors_determine_the_crossing() {
    let f = compile(
        "draw group(at=[320,30],rotate=90) {
        draw chart([0,0],[240,120],x_axis=options(window=[0,10]),
            y_axis=options(logarithmic=true,window=[1,100]))
            | line(x=[-1000000000,1000000000],y=[0.1,1000]);
    }",
    )
    .unwrap();
    for p in points(&data(&f)[0]) {
        close(p.x, 260.);
    }
    let f = figure(
        "line(x=[-1000000000,3,1000000000],y=[-999999997,6,1000000003],interpolate='monotone')",
    );
    let Item::Path { subpaths, .. } = &data(&f)[0] else {
        panic!()
    };
    for seg in &subpaths[0].segs {
        let helixlang::Seg::Curve { c1, c2, to } = seg else {
            panic!()
        };
        for q in [c1, c2, to] {
            assert!(q.x.abs() < 4096.);
            close(q.y, q.x * 0.5 + 36.);
        }
    }
    let f = figure(
        "area(x=[-1000000000,3,1000000000],low=[4,4,4],high=[5,6,7],interpolate='monotone',fill='warm')",
    );
    check_extent(&f);
}

#[test]
fn far_bands_and_columns_keep_solid_fills_and_actual_end_caps() {
    let f = figure(
        "line(x=[-1000000000,1000000000],y=[5,5],error=[2,2],fill='accent',stroke='warm')",
    );
    assert_eq!(data(&f).len(), 2);
    assert!(data(&f)[0].style().unwrap().fill.is_some());
    let f = compile(
        "draw chart([0,0],[140,70],
        x_axis=options(window=[0,10]),y_axis=options(categorical=true))
        | bar(y=['A'],x=[1000000000],fill='accent')
        | bar(y=['B'],x=[-1000000000],fill='warm');",
    )
    .unwrap();
    for item in data(&f) {
        assert!(points(item).iter().all(|p| p.x.abs() < 4096.));
    }
    let f = figure("scatter(x=[5],y=[4],low=[2],high=[1000000000],r=1,stroke='accent')");
    assert_eq!(
        data(&f)
            .iter()
            .filter(|it| matches!(it, Item::Line { .. }))
            .count(),
        2
    );
    let f = figure("line(x=[-10000000,10000000],y=[-0.5,-0.5],width=20)");
    close(points(&data(&f)[0])[0].y, -6.);
}

#[test]
fn unreliable_projection_and_extent_dependent_paints_have_source_diagnostics() {
    for series in [
        "line(x=[-1e18,1e18],y=[-1e18,1e18])",
        "line(x=[-1e9,1e9],y=[2,2],width=1e6)",
        "line(x=[-1000000000,1000000000],y=[5,6],fading='north')",
        "area(x=[-1000000000,1000000000],y=[5,6],fill=['warm','accent'],shading='axis')",
    ] {
        let ds = compile(&format!("{PLOT}\n | {series};")).unwrap_err();
        assert!(
            ds.iter().any(|d| d.line == 3
                && d.msg.contains("window")
                && d.msg.contains("row")),
            "{ds:?}"
        );
    }
}

#[test]
fn only_a_cell_intersecting_both_axes_needs_resolvable_edges() {
    for tile in [
        "tile(x=[1,5],upper=[3,5.00000001],low=[1,12],high=[3,15],fill='warm')",
        "tile(x=[1,-10],upper=[3,-5],low=[1,5],high=[3,5.00000001],fill='warm')",
    ] {
        assert_eq!(data(&figure(tile)).len(), 1);
    }
    let hist = "histogram(x=[1,5],upper=[3,5.00000001],y=[9,2])";
    let src = format!("{PLOT} | {hist};");
    let clipped = compile(&src.replace(
        "y_axis=options(window=[0,10])",
        "y_axis=options(window=[5,10])",
    ))
    .unwrap();
    assert_eq!(data(&clipped).len(), 1);
    assert!(compile(&src).unwrap_err()[0].msg.contains("row 2"));
}

#[test]
fn a_distant_neighbor_cannot_mask_a_collapsed_visible_interval() {
    for series in [
        "line(x=[-1e9,5,5.00000001],y=[2,4,3],interpolate='monotone')",
        "area(x=[-1e9,5,5.00000001],y=[2,4,3])",
    ] {
        let ds = compile(&format!("{PLOT} | {series};")).unwrap_err();
        assert!(ds[0].msg.contains("row 3"), "{ds:?}");
    }
    let far = figure("line(x=[-1e9,-999999999,5,9],y=[1,2,3,4],interpolate='monotone')");
    assert!(!data(&far).is_empty());
}

#[test]
fn a_translucent_solid_stroke_is_painted_once_across_window_excursions() {
    let f = figure(
        "line(x=[-1e9,1e9,1e9,-1e9],y=[5,5,5,5],stroke=alpha('warm',0.5),width=4)",
    );
    assert!(matches!(data(&f), [Item::Path { subpaths, .. }] if subpaths.len() == 2));
    #[cfg(feature = "png")]
    {
        let single =
            figure("line(x=[-1e9,1e9],y=[5,5],stroke=alpha('warm',0.5),width=4)");
        let pixel = |fig: &Figure| {
            tiny_skia::Pixmap::decode_png(&helixlang::png::to_png(fig, 2).unwrap())
                .unwrap()
                .pixel(250, 180)
                .unwrap()
        };
        assert_eq!(pixel(&f), pixel(&single));
    }
}

#[test]
fn different_dash_phases_share_the_alpha_of_the_original_stroke() {
    // 1_000_000_004 and 10 differ by a multiple of the dash period.
    let series = "line(x=[-1000000004,1000000004,1000000004,-1000000004],
        y=[5,5,5,5],dash=[4,3],stroke=alpha('warm',0.5),width=4)";
    let f = figure(series);
    #[cfg(feature = "png")]
    {
        let reference = figure(&series.replace("1000000004", "10"));
        let raster = |f: &Figure| {
            tiny_skia::Pixmap::decode_png(&helixlang::png::to_png(f, 2).unwrap())
                .unwrap()
        };
        let a = raster(&f);
        let b = raster(&reference);
        for x in 70..530 {
            assert_eq!(a.pixel(x, 180), b.pixel(x, 180), "x={x}");
        }
    }
    let [Item::Opacity { opacity, items, .. }] = data(&f) else {
        panic!("all pieces of one dashed stroke should be composited together");
    };
    assert_eq!((*opacity, items.len()), (0.5, 2));
    assert_ne!(
        items[0].style().unwrap().dashphase,
        items[1].style().unwrap().dashphase
    );
    let mapped = helixlang::compile_with_source_map(
        &format!("{PLOT} | {series};"),
        &helixlang::Vars::new(),
        helixlang::Font::builtin(),
    )
    .unwrap();
    svg::to_svg_with_source_map(mapped.figure(), mapped.origins()).unwrap();
    pdf::to_pdf(&f).unwrap();
}

#[test]
fn distant_fill_edges_can_enclose_the_window_or_miss_it_completely() {
    for mode in [
        "linear",
        "step-before",
        "step-mid",
        "step-after",
        "monotone",
    ] {
        let filled = format!(
            "area(x=[-1e9,3,6,1e9],low=[-1e8,-2,-2,-1e8],high=[1e8,12,12,1e8],
                interpolate='{mode}',fill=alpha('warm',0.5))"
        );
        let f = figure(&filled);
        check_extent(&f);
        let b = helixlang::bounds_of(data(&f), &f.font).unwrap();
        assert!(b.min.x < 0. && b.max.x > 240. && b.min.y < 0. && b.max.y > 120.);
        let above = filled.replace("[-1e8,-2,-2,-1e8]", "[11,11,11,11]");
        assert!(data(&figure(&above)).is_empty(), "{mode}");
    }
    let bad = format!(
        "{PLOT} | area(x=[1000000,1000001,1000002],low=[0,5,5],
            high=[1,5,8],interpolate='monotone');"
    );
    let ds = compile(&bad).unwrap_err();
    assert!(ds[0].msg.contains("cross"), "{ds:?}");
}
