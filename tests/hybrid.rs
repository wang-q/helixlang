#![cfg(feature = "png")]
use helixlang::{Bounds, P, compile, pdf, png, svg};
#[test]
fn print_and_overlay() {
    let f = compile(
        "bbox (0,0) (360,240); rect (0,0) (360,240) fill=bg; text (20,40) \"Label\";",
    )
    .unwrap();
    let b = Bounds {
        min: P::new(10., 20.),
        max: P::new(30., 40.),
    };
    let layer = png::Layer::Raster {
        bounds: b,
        width: 1,
        height: 2,
        rgba: &[255, 0, 0, 255, 0, 0, 255, 128],
    };
    let r = png::rasterize(&f, b, 2, &[layer]).unwrap();
    let out = svg::to_print_svg(&f, &[(1, &r)]).unwrap();
    assert!(out.contains("width=\"60mm\" height=\"40mm\""));
    assert!(out.find("<rect").unwrap() < out.find("<image").unwrap());
    assert!(out.find("<image").unwrap() < out.find("<text").unwrap());
    assert!(out.contains("data:image/png;base64,"));
    assert!(svg::to_svg(&f).contains("width=\"360\""));
    let bytes = pdf::to_pdf_with_rasters(&f, &[(1, &r)]).unwrap();
    let s = String::from_utf8_lossy(&bytes);
    for key in [
        "/SMask",
        "/Subtype /Image",
        "/ToUnicode",
        "/MediaBox [0 0 170.07",
    ] {
        assert!(s.contains(key), "{key}");
    }
    assert!(pdf::to_pdf_with_rasters(&f, &[(9, &r)]).is_err());
    assert!(svg::to_print_svg(&f, &[(9, &r)]).is_err());
    assert_eq!(
        pdf::to_pdf(&f).unwrap(),
        pdf::to_pdf_with_rasters(&f, &[]).unwrap()
    );
}
