#![cfg(feature = "png")]
use helixlang::{compile, png::to_png};
#[test]
fn scaled_clip() {
    let f = compile(
        "page options(bbox=[[10,10],[30,30]]);
draw rect([12,12],[20,20], name='c', stroke='none');
draw rect([14,10],[25,25], name='d', stroke='none');
draw group(clip='c') {draw group(clip='d') {
draw rect([10,10],[30,30], fill='#ff0000', stroke='none');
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
    let f = compile(include_str!("../../figures/tree.hxs")).unwrap();
    let p = tiny_skia::Pixmap::decode_png(&to_png(&f, 2).unwrap()).unwrap();
    assert_eq!((p.width(), p.height()), (489, 628));
    // Check the fraction bar and the first species label independently.
    assert!((44..50).any(|y| p.pixel(182, y).unwrap().alpha() > 0));
    assert!((150..170).any(|y| (244..400).any(|x| p.pixel(x, y).unwrap().alpha() > 0)));
}
#[test]
fn missing_glyph() {
    assert!(to_png(&compile("draw text([0,0],\"汉\");").unwrap(), 1).is_err());
}

#[test]
fn decorations() {
    let f=compile("draw circle([50,50],20, fill='accent', shadow=true); draw line([0,0],[120,0], zigzag=true); draw line([0,15],[120,15], dash=[20,10], dashexpand=true);").unwrap();
    assert!(to_png(&f, 2).is_ok());
}
#[test]
fn mapsto_has_a_continuous_shaft_through_the_vertical_bar() {
    for label in ["a", "a+b+c+d+e+f"] {
        let f = compile(&format!(
            r#"page options(bbox=[[0,0],[900,100]]);
               draw math([10,20],"\xmapsto{{{label}}}",size=100);"#
        ))
        .unwrap();
        let pixels = tiny_skia::Pixmap::decode_png(&to_png(&f, 1).unwrap()).unwrap();
        // The shaft is on the math axis, 0.25 em above the baseline.
        let ink = |x, y| pixels.pixel(x, y).unwrap().alpha();
        for y in 40..70 {
            assert_eq!(ink(12, y), 255, "{label} at the bar, row {y}");
        }
        let right = (10..900).rfind(|&x| ink(x, 55) > 0).unwrap();
        assert!(right >= 150);
        for x in 10..right - 2 {
            assert_eq!(ink(x, 55), 255, "{label} on the shaft, column {x}");
        }
    }
}
