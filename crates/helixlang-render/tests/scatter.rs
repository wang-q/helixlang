//! Direct export of marker batches without an HXS compiler.
use helixlang_render::{
    ir::{
        Bounds, Disks, Drawing, Item, MarkerKind, MarkerRaster, Markers, P, Rgba,
        SourceOrigin, Style, font::Font,
    },
    pdf, svg,
};

fn series(scale: Option<u32>, radius: f32) -> Item {
    circles(
        scale,
        radius,
        vec![Rgba::rgb(1., 0., 0.), Rgba::rgb(0., 0., 1.)],
    )
}

fn circles(scale: Option<u32>, radius: f32, colors: Vec<Rgba>) -> Item {
    let count = colors.len();
    let disks = Disks {
        radius,
        radii: None,
        colors: Some(colors),
        style: Style::default(),
    };
    Item::Markers(Box::new(Markers::new(
        vec![P::new(4., 4.); count],
        MarkerKind::Circles(Box::new(disks)),
        scale.map(|scale| MarkerRaster {
            scale,
            line: 1,
            col: 1,
        }),
    )))
}

fn page(items: &[Item]) -> Drawing<'_> {
    Drawing {
        items,
        bounds: Bounds {
            min: P::new(0., 0.),
            max: P::new(8., 8.),
        },
        font: Font::builtin(),
    }
}

fn vector_error(items: &[Item], origins: &[SourceOrigin], message: &str) {
    let page = page(items);
    assert_eq!(
        svg::to_svg_with_options(page, Default::default()).unwrap_err(),
        message
    );
    assert_eq!(pdf::to_pdf(page).unwrap_err(), message);
    assert_eq!(
        svg::to_svg_with_source_map(page, origins).unwrap_err(),
        message
    );
}

#[test]
fn overlapping_markers_keep_both_colours_in_order() {
    let items = [series(None, 1.)];
    let svg = svg::to_svg(page(&items));
    assert_eq!(svg.matches("<circle ").count(), 2);
    assert!(svg.find("#ff0000").unwrap() < svg.find("#0000ff").unwrap());
    assert!(
        !String::from_utf8_lossy(&pdf::to_pdf(page(&items)).unwrap())
            .contains("/Subtype /Image")
    );
}

#[cfg(not(feature = "png"))]
#[test]
fn an_explicit_raster_request_cannot_fall_back_to_paths() {
    vector_error(
        &[series(Some(2), 1.)],
        &[SourceOrigin::leaf(1, None)],
        "Raster scatter requires the `png` feature",
    );
}

#[cfg(feature = "png")]
#[test]
fn source_maps_keep_raster_errors() {
    let origins = [SourceOrigin::leaf(1, None)];
    vector_error(
        &[series(Some(u32::MAX), 1.)],
        &origins,
        helixlang_geometry::scatter::TOO_LARGE,
    );
    vector_error(
        &[series(Some(0), 1.)],
        &origins,
        "Invalid scatter raster dimensions",
    );
}

#[cfg(feature = "png")]
#[test]
fn clipping_can_hide_a_whole_batch_without_vector_fallback() {
    let items = [Item::Clip {
        region: Box::new(Item::Rect {
            min: P::new(0., 0.),
            max: P::new(1., 1.),
            radius: 0.,
            style: Style {
                fill: Some(helixlang_render::ir::Paint::Solid(Rgba::rgb(0., 0., 0.))),
                ..Style::default()
            },
        }),
        items: vec![series(Some(u32::MAX), 1.)],
    }];
    let page = page(&items);
    let svg = svg::to_svg_with_options(page, Default::default()).unwrap();
    assert!(!svg.contains("<image ") && !svg.contains("<circle "));
    assert!(
        !String::from_utf8_lossy(&pdf::to_pdf(page).unwrap())
            .contains("/Subtype /Image")
    );
}

#[cfg(feature = "png")]
#[test]
fn nested_batches_share_one_pixel_limit() {
    // The second image by itself would be exactly 8192 x 8192 pixels.
    let items = [
        series(Some(1), 1.),
        Item::Opacity {
            opacity: 0.5,
            excluded: vec![],
            items: vec![series(Some(1), 4095.)],
        },
    ];
    let mut group = SourceOrigin::leaf(2, None);
    group.children.push(SourceOrigin::leaf(3, None));
    vector_error(
        &items,
        &[SourceOrigin::leaf(1, None), group],
        helixlang_geometry::scatter::TOO_LARGE,
    );
}

#[test]
fn an_empty_batch_does_not_expand_or_allocate_an_image() {
    let check = |scale| {
        let items = [circles(scale, 1., vec![])];
        assert_eq!(svg::to_svg(page(&items)), svg::to_svg(page(&[])));
        assert_eq!(
            pdf::to_pdf(page(&items)).unwrap(),
            pdf::to_pdf(page(&[])).unwrap()
        );
    };
    check(None);
    #[cfg(feature = "png")]
    check(Some(2));
}

#[cfg(feature = "png")]
#[test]
fn a_raster_does_not_hide_a_nonfinite_color_from_pdf() {
    let items = [circles(
        Some(1),
        1.,
        vec![Rgba::rgb(0., 0., 0.), Rgba::rgb(0., f32::NAN, 0.)],
    )];
    let error = pdf::to_pdf(page(&items)).expect_err("accepted NaN in second color");
    assert!(error.contains("non-finite"));
}
