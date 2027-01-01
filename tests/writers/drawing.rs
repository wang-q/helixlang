//! Check figure adapters against the independent drawing writers.
use helixdraw_render as render;
use helixlang::{Drawing, Font, P, Place, compile, compile_with_source_map, pdf, svg};

#[test]
fn compiled_metadata_does_not_change_the_page() {
    let mapped = compile_with_source_map(
        r#"2 as @radius;
        draw circle([0,0],@radius);
        draw math([20,0],"x^2");"#,
        &Default::default(),
        Font::builtin(),
    )
    .unwrap();
    let figure = mapped.figure();
    let mut other = figure.clone();
    other
        .names
        .insert("origin".into(), Place::Point(P::new(0., 0.)));
    assert!(!other.bindings.is_empty());
    other.bindings.clear();
    other.splits = vec![1];
    let page: Drawing<'_> = other.drawing();
    let write: fn(&helixlang::Figure) -> String = svg::to_svg;
    assert_eq!(write(figure), render::svg::to_svg(page));
    assert_eq!(
        svg::to_html(figure, "Test"),
        render::svg::to_html(page, "Test")
    );
    assert_eq!(
        svg::to_svg_with_source_map(figure, mapped.origins()).unwrap(),
        render::svg::to_svg_with_source_map(page, mapped.origins()).unwrap()
    );
    assert!(render::svg::to_svg_with_source_map(page, &[]).is_err());
    assert_eq!(
        pdf::to_pdf(figure).unwrap(),
        render::pdf::to_pdf(page).unwrap()
    );
    #[cfg(feature = "png")]
    {
        assert_eq!(
            helixlang::png::to_png(figure, 2).unwrap(),
            render::png::to_png(page, 2).unwrap()
        );
        assert_eq!(
            render::terminal::render(page, &Default::default()).unwrap_err(),
            "Terminal cannot typeset formulas"
        );
    }
}

#[cfg(feature = "png")]
#[test]
fn raster_layers_and_terminal_use_the_supplied_frame() {
    use helixlang::{png, terminal};
    let mut fig = compile("draw circle([8,10],4);").unwrap();
    fig.bounds = fig.bounds.grow(10.);
    let view = fig.drawing();
    let image =
        png::rasterize(&fig, view.bounds, 2, &[png::Layer::Items(view.items)]).unwrap();
    let images = [(1, &image)];
    assert_eq!(
        svg::to_print_svg(&fig, &images).unwrap(),
        render::svg::to_print_svg(view, &images).unwrap()
    );
    let mut page = pdf::PdfPage::new(&fig);
    page.images = &images;
    assert_eq!(
        pdf::to_pdf_document(&[page], Default::default()).unwrap(),
        render::pdf::to_pdf_with_rasters(view, &images).unwrap()
    );
    let opt = terminal::Options::default();
    let preview = terminal::render(&fig, &opt).unwrap();
    assert!(!preview.trim().is_empty());
    assert_eq!(preview, render::terminal::render(view, &opt).unwrap());
}

#[test]
fn an_invalid_label_edit_is_reported_with_and_without_source_links() {
    let mapped = compile_with_source_map(
        r#"draw text([10,10],"A");"#,
        &Default::default(),
        Font::builtin(),
    )
    .unwrap();
    let mut fig = mapped.figure().clone();
    let helixlang::ir::Item::Text { text_length, .. } = &mut fig.items[0] else {
        panic!("expected a text label")
    };
    *text_length = Some(f32::NAN);
    assert!(svg::to_svg_with_options(&fig, Default::default()).is_err());
    assert!(svg::to_svg_with_source_map(&fig, mapped.origins()).is_err());
    #[cfg(feature = "png")]
    assert!(helixlang::terminal::render(&fig, &Default::default()).is_err());
}

#[test]
fn the_facade_can_build_a_marker_batch_without_a_compiler() {
    use helixlang::ir::{Disks, Item, MarkerKind, Markers, Rgba, Style};
    let disks = Disks {
        radius: 2.,
        radii: None,
        colors: Some(vec![Rgba::rgb(1., 0., 0.), Rgba::rgb(0., 0., 1.)]),
        style: Style::default(),
    };
    let batch = Markers::new(
        vec![P::new(1., 3.), P::new(7., 3.)],
        MarkerKind::Circles(Box::new(disks)),
        None,
    );
    let fig = helixlang::figure_of(vec![Item::Markers(Box::new(batch))]);
    assert_eq!(fig.bounds.size(), (10., 4.));
    assert_eq!(svg::to_svg(&fig).matches("<circle ").count(), 2);
    assert!(pdf::to_pdf(&fig).is_ok());
}
