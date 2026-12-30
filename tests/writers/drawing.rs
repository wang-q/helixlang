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

#[test]
fn hiding_a_double_stroke_leaves_only_the_arrowhead() {
    let fig = compile(
        r##"draw line([0,0],[100,0],stroke="none",double="#ff1100",width=2,arrow="end");"##,
    )
    .unwrap();
    let svg = svg::to_svg(&fig);
    assert!(!svg.contains("#ff1100"), "{svg}");
    assert_eq!(svg.matches("<path ").count(), 2);
    let bytes = pdf::to_pdf(&fig).unwrap();
    let pdf = String::from_utf8_lossy(&bytes);
    assert!(!pdf.contains(" RG\n"), "{pdf}");
    assert!(fig.bounds.min.x > 50.);
    #[cfg(feature = "png")]
    {
        let mut framed = fig.clone();
        framed.bounds = helixlang::Bounds {
            min: P::new(0., -20.),
            max: P::new(125., 20.),
        };
        let bytes = helixlang::png::to_png(&framed, 1).unwrap();
        let image = tiny_skia::Pixmap::decode_png(&bytes).unwrap();
        assert_eq!(image.pixel(20, 20).unwrap().alpha(), 0);
        assert!(image.pixel(95, 20).unwrap().alpha() > 0);
    }
}

#[test]
fn zero_core_width_never_requests_a_pdf_hairline() {
    let fig = compile("draw line([0,0],[100,0],double=['warm',0],width=3);").unwrap();
    let bytes = pdf::to_pdf(&fig).unwrap();
    let pdf = String::from_utf8_lossy(&bytes);
    assert!(pdf.contains("\n6 w\n") && !pdf.contains("\n0 w\n"), "{pdf}");
}

#[test]
fn point_bounds_and_colour_follow_the_visible_dot() {
    use helixlang::{Bounds, Item, Paint, Rgba, Style, bounds_of};

    let red = Rgba::rgb(1., 0., 0.);
    let blue = Rgba::rgb(0., 0., 1.);
    let pos = P::new(6., 9.);
    let bounds = Bounds::point(pos).grow(2.);
    for (dot, fill, stroke, color) in [
        (true, Some(red), Some(blue), Some(red)),
        (true, None, Some(blue), Some(blue)),
        (false, Some(red), None, None),
        (true, None, None, None),
    ] {
        let items = [Item::Point {
            pos,
            name: "p".to_string(),
            dot,
            style: Style {
                fill: fill.map(Paint::Solid),
                stroke,
                ..Style::default()
            },
        }];
        let view = Drawing {
            items: &items,
            bounds,
            font: Font::builtin(),
        };
        assert_eq!(bounds_of(&items, view.font), color.map(|_| bounds));
        let svg = render::svg::to_svg(view);
        if let Some(color) = color {
            assert!(
                svg.contains(&format!(r#"r="2" fill="{}""#, color.hex())),
                "{svg}"
            );
        } else {
            assert!(!svg.contains("<circle "));
        }
        let bytes = render::pdf::to_pdf(view).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&bytes).contains("\nf\n"),
            color.is_some()
        );
        #[cfg(feature = "png")]
        {
            let png = render::png::to_png(view, 1).unwrap();
            let pix = tiny_skia::Pixmap::decode_png(&png).unwrap();
            let pixel = pix.pixel(2, 2).unwrap();
            assert_eq!(pixel.red() > 0, color == Some(red));
            assert_eq!(pixel.blue() > 0, color == Some(blue));
        }
    }
}

#[test]
fn a_nonfinite_dot_colour_is_rejected_by_pdf() {
    let mut fig = compile(r#"draw point([2,2],"a",dot=true);"#).unwrap();
    let helixlang::Item::Point { style, .. } = &mut fig.items[0] else {
        unreachable!();
    };
    style.fill = Some(helixlang::Paint::Solid(helixlang::Rgba::rgb(
        0.,
        f32::NAN,
        0.,
    )));
    let error = pdf::to_pdf(&fig).expect_err("invalid dot colour");
    assert_eq!(error, "PDF writer: color is not finite");
}

#[test]
fn source_map_preserves_the_xml_diagnostic_for_invalid_text() {
    let mut fig = compile(r#"draw text([2,2],"a");"#).unwrap();
    let helixlang::Item::Text { text, .. } = &mut fig.items[0] else {
        unreachable!();
    };
    text.push('\u{1}');
    let origins = [helixlang_render::ir::SourceOrigin::leaf(1, None)];
    let error = svg::to_svg_with_source_map(&fig, &origins).unwrap_err();
    assert_eq!(error, "invalid XML character in SVG text");
    let error = svg::to_svg_with_options(&fig, Default::default()).unwrap_err();
    assert!(error.contains("U+0001"), "{error}");
}

#[test]
fn zero_width_skips_the_stroke_but_keeps_the_fill_and_clip_geometry() {
    let fig = compile(
        r#"draw circle([10,10],5,fill="warm",stroke="text",width=0);
           draw line([0,0],[500,500],width=0);"#,
    )
    .unwrap();
    assert_eq!(fig.bounds.min, P::new(5., 5.));
    assert_eq!(fig.bounds.max, P::new(15., 15.));
    let svg = svg::to_svg(&fig);
    assert!(!svg.contains("stroke-width="), "{svg}");
    let bytes = pdf::to_pdf(&fig).unwrap();
    let pdf = String::from_utf8_lossy(&bytes);
    assert!(!pdf.contains("\n0 w\n") && !pdf.contains("\nS\n"), "{pdf}");

    let clipped = compile(
        r#"draw rect([5,7],[15,18],name="window",width=0);
           draw group(clip="window") { draw circle([10,10],50,fill="warm"); }"#,
    )
    .unwrap();
    assert_eq!(clipped.bounds.min, P::new(5., 7.));
    assert_eq!(clipped.bounds.max, P::new(15., 18.));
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
