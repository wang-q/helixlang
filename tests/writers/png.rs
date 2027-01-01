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
fn gradients_and_arrows() {
    use helixlang::{Paint, Rgba};
    let mut f = compile(
        "page options(bbox=[[0,0],[40,40]]);
draw rect([0,0],[40,20], stroke='none', fill='#ff0000');
draw line([3,30],[36,30], width=2, arrow='end', stroke='#ff0000');",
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
    let p = tiny_skia::Pixmap::decode_png(&to_png(&f, 1).unwrap()).unwrap();
    assert!(p.pixel(12, 26).unwrap().green() > p.pixel(35, 35).unwrap().green());
}

#[test]
fn patterns_and_masks() {
    use helixlang::{Fading, Paint, Rgba, Side, Tile};
    let mut f =
        compile("page options(bbox=[[0,0],[60,60]]); draw rect([0,0],[60,60], stroke='none', fill='accent');")
            .unwrap();
    for tile in [
        Tile::Dots,
        Tile::Stars,
        Tile::Bricks,
        Tile::LinesLightBlue,
        Tile::DotsLightSteelBlue,
    ] {
        f.items[0].style_mut().unwrap().fill = Some(Paint::Pattern {
            tile,
            color: Rgba::rgb(1., 0., 0.),
        });
        let p = tiny_skia::Pixmap::decode_png(&to_png(&f, 2).unwrap()).unwrap();
        assert!(p.pixels().iter().any(|a| *a != p.pixels()[0]));
    }
    for fade in [
        Fading::Circle { solid: 0.4 },
        Fading::Ring { solid: 0.4 },
        Fading::Side {
            side: Side::East,
            angle: 0.,
        },
    ] {
        let s = f.items[0].style_mut().unwrap();
        s.fill = Some(Paint::Solid(Rgba::rgb(1., 0., 0.)));
        s.fading = Some(fade);
        let p = tiny_skia::Pixmap::decode_png(&to_png(&f, 1).unwrap()).unwrap();
        assert!(p.pixel(59, 30).unwrap().alpha() < 20);
        assert!(p.pixel(9, 30).unwrap().alpha() > 80);
        assert_eq!(
            p.pixel(30, 30).unwrap().alpha() == 0,
            matches!(fade, Fading::Ring { .. })
        );
    }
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
