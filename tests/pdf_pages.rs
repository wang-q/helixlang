use helixlang::{compile, pdf::*};

#[test]
fn shared_fonts_and_tags() {
    let a = compile("draw text([0,0],\"Alpha\");").unwrap();
    let b = compile("draw text([0,0],\"Beta\");").unwrap();
    let mut pages = [PdfPage::new(&a), PdfPage::new(&b), PdfPage::new(&a)];
    pages[0].alt = Some("First");
    pages[2].alt = Some("Last");
    let bytes = to_pdf_document(&pages, Default::default()).unwrap();
    let s = String::from_utf8_lossy(&bytes);
    assert_eq!(s.matches("/ToUnicode").count(), 1);
    assert!(s.contains("/S /Document"));
    assert!(!s.contains("/StructParents 1"));
    assert_eq!(s.matches("/MCID 0").count(), 2);
    for tag in ["/StructParents 2", "/Alt (Last)", "/Alt (First)"] {
        assert!(s.contains(tag));
    }
    pages[2].alt = Some(" ");
    assert!(to_pdf_document(&pages, Default::default()).is_err());
}

#[cfg(feature = "png")]
#[test]
fn image_on_second_page() {
    let f = compile(
        "page options() | bbox([[0,0],[120,60]]); draw text([10,30],\"Report\");",
    )
    .unwrap();
    let r =
        helixlang::png::Raster::from_rgba(f.bounds, 1, 1, &[200, 0, 0, 255]).unwrap();
    let mut pages = [PdfPage::new(&f), PdfPage::new(&f)];
    pages[0].alt = Some("Cover");
    pages[1].alt = Some("Heatmap");
    let images = [(0, &r)];
    pages[1].images = &images;
    let bytes = to_pdf_document(
        &pages,
        PdfMetadata {
            title: Some("Data"),
            ..Default::default()
        },
    )
    .unwrap();
    let s = String::from_utf8_lossy(&bytes);
    assert_eq!(s.matches("/Subtype /Image").count(), 1);
    assert!(s.contains("/Title (Data)"));
    let bad = [(2, &r)];
    pages[1].images = &bad;
    assert!(to_pdf_document(&pages, Default::default()).is_err());
}

#[test]
fn separate_font_sets() {
    let a = compile(r#"draw text([0,0],"Alpha");"#).unwrap();
    let mut b = compile(r#"draw text([0,0],"Beta");"#).unwrap();
    b.font = helixlang::Font::builtin_serif().clone().into();
    let bytes = to_pdf_pages(&[&a, &b, &a]).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&bytes)
            .matches("/ToUnicode")
            .count(),
        2
    );
}
