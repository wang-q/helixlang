use helixlang::{compile, pdf, svg};
#[test]
fn isolated_vector_group() {
    let f=compile("bbox [0,0] [30,10]; group opacity=0.5 {rect [0,0] [20,10] fill=accent stroke=none; rect [10,0] [30,10] fill=accent stroke=none;}").unwrap();
    assert!(svg::to_svg(&f).contains("<g opacity=\"0.5\">"));
    let bytes = pdf::to_pdf(&f).unwrap();
    let s = String::from_utf8_lossy(&bytes);
    for tag in ["/Subtype /Form", "/Transparency", "/ca 0.5"] {
        assert!(s.contains(tag), "{tag}");
    }
    assert!(!s.contains("/Subtype /Image"));
    #[cfg(feature = "png")]
    {
        let img = tiny_skia::Pixmap::decode_png(&helixlang::png::to_png(&f, 1).unwrap())
            .unwrap();
        assert_eq!(img.pixel(5, 5), img.pixel(15, 5));
        assert!(matches!(img.pixel(15, 5).unwrap().alpha(), 127 | 128));
    }
    assert!(compile("group opacity=2 {circle [0,0] r=2;}").is_err());
}
