//! Check figure adapters against the independent drawing writers.
use helixlang::{Drawing, Font, P, Place, compile, compile_with_source_map, pdf, svg};
use helixlang_render as render;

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

#[test]
fn page_order_frames_and_descriptions_survive_the_adapter() {
    let first = compile(r#"draw text([4,5],"A");"#).unwrap();
    let mut second = compile("draw circle([10,12],5);").unwrap();
    second.bounds = second.bounds.grow(17.);
    let views = [first.drawing(), second.drawing()];
    assert_eq!(
        pdf::to_pdf_pages(&[&first, &second]).unwrap(),
        render::pdf::to_pdf_pages(&views).unwrap()
    );
    let mut pages = [pdf::PdfPage::new(&first), pdf::PdfPage::new(&second)];
    assert!(std::ptr::eq(pages[1].figure, &second));
    pages[1].alt = Some("Circle");
    let mut direct = views.map(render::pdf::PdfPage::new);
    direct[1].alt = pages[1].alt;
    let metadata = pdf::PdfMetadata {
        title: Some("Pages"),
        ..Default::default()
    };
    assert_eq!(
        pdf::to_pdf_document(&pages, metadata).unwrap(),
        render::pdf::to_pdf_document(&direct, metadata).unwrap()
    );
    assert_eq!(
        pdf::to_pdf_pages(&[]).unwrap_err(),
        render::pdf::to_pdf_pages(&[]).unwrap_err()
    );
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
