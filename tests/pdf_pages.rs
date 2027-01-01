//! Compare the PDF adapters with borrowed pages in the same order.
use helixlang::{Font, Vars, compile, compile_with_font, pdf::*};
use helixlang_render::pdf as writer;

#[test]
fn page_order_frames_fonts_and_descriptions_survive_the_adapter() {
    let a =
        compile(r#"page options(bbox=[[0,0],[120,60]]); draw text([10,20],"First");"#)
            .unwrap();
    let b = compile_with_font(
        r#"page options(bbox=[[0,0],[60,120]]); draw text([10,20],"Second");"#,
        &Vars::new(),
        Font::builtin_serif(),
    )
    .unwrap();
    let views = [a.drawing(), b.drawing(), a.drawing()];
    assert_eq!(
        to_pdf_pages(&[&a, &b, &a]).unwrap(),
        writer::to_pdf_pages(&views).unwrap()
    );
    assert_eq!(
        to_pdf_pages(&[]).unwrap_err(),
        writer::to_pdf_pages(&[]).unwrap_err()
    );

    let mut pages = [PdfPage::new(&a), PdfPage::new(&b), PdfPage::new(&a)];
    assert!(std::ptr::eq(pages[1].figure, &b));
    pages[0].alt = Some("Cover");
    pages[2].alt = Some("Recap");
    let mut direct = views.map(writer::PdfPage::new);
    direct[0].alt = pages[0].alt;
    direct[2].alt = pages[2].alt;
    let info = PdfMetadata {
        title: Some("Pages"),
        ..Default::default()
    };
    assert_eq!(
        to_pdf_document(&pages, info).unwrap(),
        writer::to_pdf_document(&direct, info).unwrap()
    );
    pages[2].alt = Some(" ");
    direct[2].alt = pages[2].alt;
    assert_eq!(
        to_pdf_document(&pages, info).unwrap_err(),
        writer::to_pdf_document(&direct, info).unwrap_err()
    );
}

#[cfg(feature = "png")]
#[test]
fn image_on_second_page() {
    let f =
        compile("page options(bbox=[[0,0],[120,60]]); draw text([10,30],\"Report\");")
            .unwrap();
    let r =
        helixlang::png::Raster::from_rgba(f.bounds, 1, 1, &[200, 0, 0, 255]).unwrap();
    let mut pages = [PdfPage::new(&f), PdfPage::new(&f)];
    pages[0].alt = Some("Cover");
    pages[1].alt = Some("Heatmap");
    let images = [(0, &r)];
    pages[1].images = &images;
    let mut direct = [
        writer::PdfPage::new(f.drawing()),
        writer::PdfPage::new(f.drawing()),
    ];
    direct[0].alt = pages[0].alt;
    direct[1].alt = pages[1].alt;
    direct[1].images = &images;
    let info = PdfMetadata {
        title: Some("Data"),
        ..Default::default()
    };
    assert_eq!(
        to_pdf_document(&pages, info).unwrap(),
        writer::to_pdf_document(&direct, info).unwrap()
    );
    let bad = [(2, &r)];
    pages[1].images = &bad;
    direct[1].images = &bad;
    assert_eq!(
        to_pdf_document(&pages, info).unwrap_err(),
        writer::to_pdf_document(&direct, info).unwrap_err()
    );
}
