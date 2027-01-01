#![cfg(feature = "png")]
use helixlang::{Bounds, P, compile, pdf, png::Raster, svg};
use helixlang_render as render;

#[test]
fn compiled_labels_stay_above_the_heatmap_in_print_exports() {
    let f = compile("page options(bbox=[[0,0],[40,20]]); draw text([28,10],\"A\");")
        .unwrap();
    let data = [255, 0, 0, 255, 0, 0, 255, 255];
    let smooth = Raster::from_rgba(f.bounds, 2, 1, &data)
        .unwrap()
        .interpolate(true);
    let clip = Bounds {
        min: P::new(0., 0.),
        max: P::new(25., 20.),
    };
    let r = smooth.place(0., true, false, Some(clip)).unwrap();
    let layers = [(0, &r)];
    let s = svg::to_print_svg_with_subsets(&f, &layers).unwrap();
    assert_eq!(
        s,
        render::svg::to_print_svg_with_subsets(f.drawing(), &layers).unwrap()
    );
    assert!(
        s.contains("@font-face") && s.contains("<clipPath") && s.contains("matrix(")
    );
    assert!(s.find("<image").unwrap() < s.find(">A</text>").unwrap());
    assert_eq!(
        pdf::to_pdf_with_rasters(&f, &layers).unwrap(),
        render::pdf::to_pdf_with_rasters(f.drawing(), &layers).unwrap()
    );
}
