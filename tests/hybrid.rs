#![cfg(feature = "png")]
use helixlang::{Bounds, P, compile, pdf, png, svg};
#[test]
fn print_and_overlay() {
    let f = compile(
        "page options() | bbox([[0,0],[360,240]]); draw rect([0,0],[360,240]) | fill('bg'); draw text([20,40],\"Label\");",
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
    assert_eq!(s.matches("/Filter /FlateDecode").count(), 2);
    for key in [
        "/SMask",
        "/Subtype /Image",
        "/ToUnicode",
        "/MediaBox [0 0 170.07",
    ] {
        assert!(s.contains(key), "{key}");
    }
    let layers = [(1, &r), (f.items.len(), &r)];
    let bytes = pdf::to_pdf_with_rasters(&f, &layers).unwrap();
    let doc = String::from_utf8_lossy(&bytes);
    let (_, after_first) = doc.split_once("/Im0 Do").unwrap();
    let (label, _) = after_first.split_once("/Im1 Do").unwrap();
    assert!(label.contains("\nBT\n") && label.contains("\nET\n"));
    assert!(pdf::to_pdf_with_rasters(&f, &[(9, &r)]).is_err());
    assert!(svg::to_print_svg(&f, &[(9, &r)]).is_err());
    assert_eq!(
        pdf::to_pdf(&f).unwrap(),
        pdf::to_pdf_with_rasters(&f, &[]).unwrap()
    );
}

#[test]
fn noisy_opaque_image_keeps_raw_rgb() {
    let f = compile("page options() | bbox([[0,0],[64,64]]);").unwrap();
    let mut seed = 42u32;
    let mut rgba = Vec::new();
    for _ in 0..4096 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        rgba.extend([seed as u8, (seed >> 8) as u8, (seed >> 16) as u8, 255]);
    }
    let layer = png::Layer::Raster {
        bounds: f.bounds,
        width: 64,
        height: 64,
        rgba: &rgba,
    };
    let r = png::rasterize(&f, f.bounds, 1, &[layer]).unwrap();
    let bytes = pdf::to_pdf_with_rasters(&f, &[(0, &r)]).unwrap();
    let doc = String::from_utf8_lossy(&bytes);
    assert!(!doc.contains("/FlateDecode"));
    assert!(!doc.contains("/SMask"));
    assert!(doc.contains("/Length 12288"));
}

#[test]
fn accessible_heatmap() {
    let f = compile("page options() | bbox([[0,0],[40,40]]); draw text([5,10],\"GC\");")
        .unwrap();
    let img = png::rasterize(
        &f,
        f.bounds,
        1,
        &[png::Layer::Raster {
            bounds: f.bounds,
            width: 1,
            height: 1,
            rgba: &[120, 80, 40, 255],
        }],
    )
    .unwrap();
    let meta = pdf::PdfMetadata {
        title: Some("Heatmap"),
        ..Default::default()
    };
    let export =
        |alt| pdf::to_pdf_with_rasters_and_metadata(&f, &[(0, &img)], meta, alt);
    let data = export(Some("GC fraction")).unwrap();
    let pdf = String::from_utf8_lossy(&data);
    for tag in [
        "/Alt (GC fraction)",
        "/Title (Heatmap)",
        "/Subtype /Image",
        "/ToUnicode",
    ] {
        assert!(pdf.contains(tag));
    }
    assert!(export(Some(" ")).is_err());
    assert!(
        !String::from_utf8_lossy(&export(None).unwrap()).contains("/StructTreeRoot")
    );
}
