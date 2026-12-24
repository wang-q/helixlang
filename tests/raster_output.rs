#![cfg(feature = "png")]
use helixlang::{
    Bounds, P, compile, pdf,
    png::{self, Layer, Raster},
    svg,
};
#[test]
fn heatmap() {
    let f = compile("page options() | bbox([[0,0],[40,20]]); draw text([28,10],\"A\");")
        .unwrap();
    let data = [255, 0, 0, 255, 0, 0, 255, 255];
    let image = || Raster::from_rgba(f.bounds, 2, 1, &data).unwrap();
    let draw = |r: &Raster| {
        tiny_skia::Pixmap::decode_png(&png::render(&f, 1, &[Layer::Image(r)]).unwrap())
            .unwrap()
    };
    let a = draw(&image());
    assert_eq!(a.pixel(19, 10).unwrap().red(), 255);
    let smooth = image().interpolate(true);
    assert!((1..255).contains(&draw(&smooth).pixel(19, 10).unwrap().red()));
    let clip = Bounds {
        min: P::new(0., 0.),
        max: P::new(25., 20.),
    };
    let r = smooth.place(0., true, false, Some(clip)).unwrap();
    let b = draw(&r);
    assert!(b.pixel(8, 10).unwrap().blue() > 200);
    assert_eq!(b.pixel(26, 10).unwrap().alpha(), 0);
    let s = svg::to_print_svg_with_subsets(&f, &[(0, &r)]).unwrap();
    for t in ["@font-face", "<clipPath", "<image", "<text", "matrix("] {
        assert!(s.contains(t), "{t}");
    }
    assert!(
        svg::to_print_svg(&f, &[(0, &image())])
            .unwrap()
            .contains("pixelated")
    );
    let p = pdf::to_pdf_with_rasters(&f, &[(0, &r)]).unwrap();
    let t = String::from_utf8_lossy(&p);
    assert!(t.contains("/Interpolate true") && t.contains("/Width 2"));
    assert!(Raster::from_rgba(f.bounds, 2, 1, &[]).is_err());
    assert!(image().place(f32::NAN, false, false, None).is_err());
    let rotated = draw(&image().place(180., false, false, None).unwrap());
    assert_eq!(rotated.pixel(5, 10).unwrap().blue(), 255);
}
