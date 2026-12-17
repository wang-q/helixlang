#![cfg(feature = "png")]
use helixlang::{compile, png::to_png};
#[test]
fn scaled_clip() {
    let f = compile(
        "bbox (10,10) (30,30);
rect (12,12) (20,20) name=c stroke=none;
rect (14,10) (25,25) name=d stroke=none;
group clip=c {group clip=d {
rect (10,10) (30,30) fill=#ff0000 stroke=none;
}}",
    )
    .unwrap();
    let p = tiny_skia::Pixmap::decode_png(&to_png(&f, 2).unwrap()).unwrap();
    assert_eq!((p.width(), p.height()), (40, 40));
    assert_eq!(p.pixel(10, 30).unwrap().red(), 255);
    assert_eq!(p.pixel(6, 30).unwrap().alpha(), 0);
    assert_eq!(p.pixel(22, 30).unwrap().alpha(), 0);
    assert_eq!(p.pixel(10, 10).unwrap().alpha(), 0);
    assert!(to_png(&f, 0).is_err());
    assert!(to_png(&f, u32::MAX).is_err());
}
#[test]
fn tree_and_math() {
    let f = compile(include_str!("../figures/tree.hxs")).unwrap();
    let p = tiny_skia::Pixmap::decode_png(&to_png(&f, 2).unwrap()).unwrap();
    assert_eq!((p.width(), p.height()), (489, 628));
    // Check the fraction bar and the first species label independently.
    assert!((44..50).any(|y| p.pixel(182, y).unwrap().alpha() > 0));
    assert!((150..170).any(|y| (244..400).any(|x| p.pixel(x, y).unwrap().alpha() > 0)));
}
#[test]
fn missing_glyph() {
    assert!(to_png(&compile("text (0,0) \"汉\";").unwrap(), 1).is_err());
}

#[test]
fn gradients_and_arrows() {
    use helixlang::{Paint, Rgba};
    let mut f = compile(
        "bbox (0,0) (40,40);
rect (0,0) (40,20) stroke=none fill=#ff0000;
line (3,30) (36,30) width=2 arrow=end stroke=#ff0000;",
    )
    .unwrap();
    let red = Rgba::rgb(1., 0., 0.);
    let blue = Rgba::rgb(0., 0., 1.);
    f.items[0].style_mut().unwrap().fill = Some(Paint::Shade {
        top: red,
        bottom: blue,
        angle: 0.,
    });
    let p = tiny_skia::Pixmap::decode_png(&to_png(&f, 1).unwrap()).unwrap();
    assert!(p.pixel(10, 21).unwrap().red() > 200);
    assert!(p.pixel(10, 38).unwrap().blue() > 200);
    assert!((25..36).any(|x| p.pixel(x, 8).unwrap().alpha() > 0));
    f.items[0].style_mut().unwrap().fill = Some(Paint::Radial {
        center: red,
        edge: blue,
    });
    let p = tiny_skia::Pixmap::decode_png(&to_png(&f, 1).unwrap()).unwrap();
    assert!(p.pixel(20, 30).unwrap().red() > 200);
    assert!(p.pixel(1, 30).unwrap().blue() > 200);
    f.items[0].style_mut().unwrap().fill = Some(Paint::Ball(red));
    assert!(to_png(&f, 1).is_err());
}
