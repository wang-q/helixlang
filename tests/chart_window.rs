//! Viewport selection changes the projection, never the sample or the series.
use helixlang::{
    Figure, Font, Item, P, Vars, compile, compile_with_source_map, execute, pdf, svg,
};

const WINDOW: &str = "draw chart([0,0],[200,120],x_axis=options(min=1,max=3),
    y_axis=options(min=0,max=100,window=[0,60],ticks=options(step=20),grid=true))
    | line(x=[1,2,3],y=[1,100,4],stroke='accent',width=2,legend='Signal')
    | line(x=[1,3],y=[35,35],stroke='warm',legend='Mean');";

fn viewport(fig: &Figure) -> (&Item, &[Item]) {
    let mut clips = fig.items.iter().filter_map(|i| match i {
        Item::Clip { region, items } => Some((region.as_ref(), items.as_slice())),
        _ => None,
    });
    let clip = clips.next().expect("expected a data clip");
    assert!(clips.next().is_none());
    assert!(clip.1.iter().all(|i| !matches!(i, Item::Text { .. })));
    clip
}

fn has_text(fig: &Figure, name: &str) -> bool {
    fig.items
        .iter()
        .any(|i| matches!(i,Item::Text{text,..} if text==name))
}

fn close(a: P, b: P) {
    assert!(
        (a.x - b.x).abs() < 0.001 && (a.y - b.y).abs() < 0.001,
        "{a:?} != {b:?}"
    );
}

fn path(item: &Item) -> &[P] {
    match item {
        Item::Line { pts, .. } => pts,
        _ => panic!("expected a line"),
    }
}

#[test]
fn clipped_lines_keep_the_middle_observation_and_guides_remain_outside() {
    let source = format!(
        "[1,100,4] as @v;mean(@v) as @m;\n{}",
        WINDOW
            .replace("y=[1,100,4]", "y=@v")
            .replace("y=[35,35]", "y=[@m,@m]")
    );
    let mapped =
        compile_with_source_map(&source, &Vars::new(), Font::builtin()).unwrap();
    let fig = mapped.figure();
    let (outline, items) = viewport(fig);
    assert_eq!(
        path(outline),
        [
            P::new(0., 0.),
            P::new(200., 0.),
            P::new(200., 120.),
            P::new(0., 120.)
        ]
    );
    assert_eq!(items.len(), 2);
    let signal = path(&items[0]);
    assert_eq!(
        signal,
        [P::new(0., 2.), P::new(100., 200.), P::new(200., 8.)]
    );
    for (pair, x) in signal.windows(2).zip([59.596, 141.667]) {
        let [a, b] = [pair[0], pair[1]];
        let crossing = a.x + (120. - a.y) * (b.x - a.x) / (b.y - a.y);
        assert!((crossing - x).abs() < 0.001);
    }
    assert_eq!(path(&items[1]), [P::new(0., 70.), P::new(200., 70.)]);
    for name in ["Signal", "Mean", "0", "20", "40", "60"] {
        assert!(has_text(fig, name), "missing {name}");
    }
    assert!(!has_text(fig, "80") && !has_text(fig, "100"));
    assert!(fig.items.iter().any(
        |i| matches!(i,Item::Line{pts,..} if pts==&[P::new(0.,80.),P::new(200.,80.)])
    ));
    let origins = &mapped.origins()[fig
        .items
        .iter()
        .position(|i| matches!(i, Item::Clip { .. }))
        .unwrap()];
    assert_eq!(origins.line, 2);
    assert_eq!(
        origins.children.iter().map(|s| s.line).collect::<Vec<_>>(),
        [4, 5]
    );
    let traced = svg::to_svg_with_source_map(fig, mapped.origins()).unwrap();
    assert!(traced.contains("clip-path="));
    assert!(svg::to_html(fig, "window").contains("clip-path="));
    pdf::to_pdf(fig).unwrap();
    assert_eq!(svg::to_svg(fig), svg::to_svg(&compile(WINDOW).unwrap()));
    assert!(fig.bounds.max.y < 150.);
    #[cfg(feature = "png")]
    {
        let preview = helixlang::terminal::render(
            fig,
            &helixlang::terminal::Options {
                cols: 120,
                rows: 32,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            preview.contains("Signal") && preview.contains("Mean"),
            "{preview}"
        );
        let page =
            compile(&format!("page options(bbox=[[0,0],[300,160]]);{WINDOW}")).unwrap();
        let image =
            tiny_skia::Pixmap::decode_png(&helixlang::png::to_png(&page, 2).unwrap())
                .unwrap();
        for x in [118, 284] {
            assert!(image.pixel(x, 82).unwrap().alpha() > 0);
            assert_eq!(image.pixel(x, 78).unwrap().alpha(), 0);
        }
        assert!(image.pixels()[..600 * 78].iter().all(|p| p.alpha() == 0));
    }
}

#[test]
fn crossing_segments_survive_with_both_ends_outside_or_log_transformed() {
    let source="draw chart([0,0],[180,100],x_axis=options(window=[1,3]),y_axis=options(window=[1,100],logarithmic=true))
        | line(x=[0,4],y=[0.1,1000],legend='AB');";
    let fig = compile(source).unwrap();
    let (_, data) = viewport(&fig);
    assert_eq!(path(&data[0]), [P::new(-90., -50.), P::new(270., 150.)]);
    let broken = compile(&source.replace("legend=", "gap=2,legend=")).unwrap();
    let (_, data) = viewport(&broken);
    assert_eq!(data.len(), 2);
    assert!(data.iter().all(|p| matches!(p, Item::Path { .. })));
    assert!(has_text(&broken, "AB"));
    let padded = compile(&source.replace("[1,3]", "[-2,6]")).unwrap();
    assert_eq!(
        path(&viewport(&padded).1[0]),
        [P::new(45., -50.), P::new(135., 150.)]
    );
}

#[test]
fn categorical_labels_follow_visible_endpoints_and_stacking_uses_all_values() {
    let source = "draw chart([0,0],[120,200],stacked=true,x_axis=options(window=[1,4]),
        y_axis=options(categorical=['A','B']))
        | bar(x=[2,1],y=['A','B'],labels=['One','Two'])
        | bar(x=[3,2],y=['A','B'],labels=['Offscreen','Visible']);";
    let fig = compile(source).unwrap();
    let (_, items) = viewport(&fig);
    assert_eq!(items.len(), 4);
    assert_eq!(path(&items[2])[0], P::new(40., 110.));
    assert_eq!(path(&items[2])[2], P::new(160., 190.));
    assert!(has_text(&fig, "Visible") && has_text(&fig, "One") && has_text(&fig, "Two"));
    assert!(!has_text(&fig, "Offscreen"));
    #[cfg(feature = "png")]
    helixlang::terminal::render(&fig, &Default::default()).unwrap();
    assert!(compile(&source.replace("window=", "max=4,window=")).is_err());
}

#[test]
fn intervals_areas_tiles_and_step_points_use_the_same_clip() {
    let src="draw chart([0,0],[200,100],x_axis=options(window=[1,3]),y_axis=options(window=[2,4]))
        | tile(x=[0],upper=[4],low=[1],high=[5],fill='border')
        | area(x=[0,2,4],low=[1,1,1],high=[4,5,4],fill='warm')
        | line(x=[0,2,4],y=[1,3,5],interpolate='step-after')
        | scatter(x=[2],y=[3],low=[1],high=[5],r=2,legend='point');";
    let fig = compile(src).unwrap();
    let (_, items) = viewport(&fig);
    assert_eq!(path(&items[0])[0], P::new(-100., -50.));
    assert_eq!(path(&items[0])[2], P::new(300., 150.));
    assert!(path(&items[1]).contains(&P::new(100., 150.)));
    assert_eq!(
        path(&items[2]),
        [
            P::new(-100., -50.),
            P::new(100., -50.),
            P::new(100., 50.),
            P::new(300., 50.),
            P::new(300., 150.)
        ]
    );
    assert_eq!(path(&items[3]), [P::new(100., -50.), P::new(100., 150.)]);
    let smooth = compile(&src.replace("step-after", "monotone")).unwrap();
    assert!(matches!(viewport(&smooth).1[2], Item::Path { .. }));
    let stacked = "draw chart([0,0],[300,100],stacked=true,y_axis=options(window=[2,4]))
        | histogram(x=[0],upper=[2],y=[3]) | histogram(x=[0],upper=[2],y=[3]);";
    let fig = compile(stacked).unwrap();
    assert_eq!(path(&viewport(&fig).1[1])[2], P::new(300., 200.));
}

#[test]
fn the_window_moves_with_the_chart_and_does_not_clip_an_outer_annotation() {
    let src = format!(
        "draw group(at=[320,30],rotate=90,scale=2){{ {WINDOW} draw text([0,190],'outside'); }}"
    );
    let fig = compile(&src).unwrap();
    let (outline, items) = viewport(&fig);
    close(path(outline)[0], P::new(320., 30.));
    close(path(outline)[2], P::new(80., 430.));
    close(path(&items[0])[1], P::new(-80., 230.));
    assert!(has_text(&fig, "outside"));
    let no_data = compile("draw chart([0,0],[200,120],axes_only=true,x_axis=options(min=1,max=4,window=[1,3]),y_axis=options(min=0,max=100,window=[0,60],ticks=[0,30,60]));").unwrap();
    assert!(has_text(&no_data, "60") && !has_text(&no_data, "4"));
    assert!(!no_data.items.iter().any(|i| matches!(i, Item::Clip { .. })));
    let unzoomed = compile(&WINDOW.replace(",window=[0,60]", "")).unwrap();
    assert!(
        !unzoomed
            .items
            .iter()
            .any(|i| matches!(i, Item::Clip { .. }))
    );
}

#[test]
fn windowed_column_markers_keep_every_input_and_linked_keys_stay_outside() {
    use helixlang::{Var, table};
    let data = "x\ty\n1\t-2\n2\t1\n3\t4\n";
    let vars = Vars::from([(
        "t".into(),
        Var::Columns("t".into(), table::read_columns(data).unwrap()),
    )]);
    let src = r#"draw group(at=[10,20],opacity=0.8) {
        draw chart([0,0],[100,80],x_axis=options(window=[1.5,2.5]),y_axis=options(window=[0,2]))
            | line(x=[1,3],y=[-2,4],legend_key=["kind","a"])
            | scatter(data=@t,x="x",y="y",legend_key=["kind","a"],legend="Both");
    }"#;
    let mapped = compile_with_source_map(src, &vars, Font::builtin()).unwrap();
    let fig = mapped.figure();
    let [Item::Opacity { items, .. }] = fig.items.as_slice() else {
        panic!("expected a single group")
    };
    let idx = items
        .iter()
        .position(|i| matches!(i, Item::Clip { .. }))
        .unwrap();
    let Item::Clip { items: data, .. } = &items[idx] else {
        unreachable!()
    };
    let [Item::Line { .. }, Item::Markers(markers)] = data.as_slice() else {
        panic!("expected a line and batched points")
    };
    assert_eq!(
        markers.centers(),
        &[P::new(-40., -60.), P::new(60., 60.), P::new(160., 180.)]
    );
    assert_eq!(
        items
            .iter()
            .filter(|i| matches!(i, Item::Text {text,..} if text=="Both"))
            .count(),
        1
    );
    let sources = &mapped.origins()[0].children[idx];
    assert_eq!(sources.line, 2);
    assert_eq!(
        sources.children.iter().map(|o| o.line).collect::<Vec<_>>(),
        [3, 4]
    );
    svg::to_svg_with_source_map(fig, mapped.origins()).unwrap();
}

#[test]
fn the_frame_projects_all_legal_values_into_the_selected_window() {
    let src = "import('plot.hxs') as @plot;
        @plot:scale:frame([220,140],[20,40],options(min=0,max=4,window=[1,3]),
        options(min=0.1,max=1000,logarithmic=true,window=[1,100])) as @f;";
    let result =
        execute(&format!("{src}[@f:at(0,0.1),@f:at(2,10),@f:at(4,1000)]")).unwrap();
    let expected = execute("[[-80.0,-10.0],[120.0,90.0],[320.0,190.0]]").unwrap();
    assert_eq!(result.result, expected.result);
    let chart = compile(&format!(
        "{src}draw @f:chart | line(x=[0,2,4],y=[0.1,10,1000]);"
    ))
    .unwrap();
    assert_eq!(
        path(&viewport(&chart).1[0]),
        [P::new(-80., -10.), P::new(120., 90.), P::new(320., 190.)]
    );
    assert!(execute(&format!("{src}@f:at(5,10)")).is_err());
    for win in ["[2,2]", "[2]", "[2,1]", "[1,'x']", "[1,1/0]"] {
        assert!(
            execute(&format!("{}@f:x(2)", src.replace("[1,3]", win))).is_err(),
            "{win}"
        );
    }
}

#[test]
fn the_frame_rejects_collapsed_spans_and_nonfinite_window_projections() {
    for (x, corners, expr, part) in [
        (
            "min=0,max=1,window=[0,1e-320]",
            "[100,80]",
            "@f:x(1)",
            "projection",
        ),
        (
            "min=9007199254740992,max=9007199254740993",
            "[100,80]",
            "1",
            "limits",
        ),
        (
            "min=0,max=1,window=[9007199254740992,9007199254740993]",
            "[100,80]",
            "1",
            "window",
        ),
        ("min=0,max=1", "[9007199254740993,80]", "1", "corners"),
    ] {
        let left = if part == "corners" {
            "9007199254740992"
        } else {
            "0"
        };
        let src = format!(
            "import('plot.hxs') as @p;
            @p:scale:frame([{left},0],{corners},options({x}),options(min=0,max=1)) as @f;
            {expr}"
        );
        let err = execute(&src).unwrap_err();
        assert!(err[0].msg.contains(part), "{err:?}");
    }
}

#[test]
fn a_window_does_not_weaken_validation_of_limits_samples_or_ticks() {
    for win in [
        "[]",
        "[0]",
        "[1,2,3]",
        "[2,2]",
        "[4,1]",
        "[0,1/0]",
        "[0,null]",
        "[0,'1']",
        "'ab'",
        "[-1e308,1e308]",
        "[0,1e-100]",
    ] {
        let bad = WINDOW.replace("[0,60]", win);
        let errors = compile(&bad).unwrap_err();
        assert!(
            errors.iter().any(|e| e.msg.contains("window")),
            "{win}: {errors:?}"
        );
    }
    for (bad,reason) in [
        (WINDOW.replace("max=100","max=60"),"include all data"),
        (WINDOW.replace("min=0,max=100","min=1,max=100,logarithmic=true"),"window"),
        (WINDOW.replace("ticks=options(step=20)","ticks=[1,50,70]"),"tick"),
        (WINDOW.replace("1,100,4","1,null,4"),"row 2"),
        ("draw chart([0,0],[100,100],x_axis=options(categorical=true,window=[0,1])) | bar(x=['a'],y=[1]);".into(),"categorical"),
    ] {
        let errors=compile(&bad).unwrap_err();
        assert!(errors.iter().any(|e|e.msg.contains(reason)),"{bad}: {errors:?}");
    }
}
