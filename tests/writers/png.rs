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
fn dense_layers() {
    use helixlang::{
        P, Rgba,
        png::{Layer, render},
    };
    let f = compile("page options(bbox=[[0,0],[10,10]]);").unwrap();
    let grid = Layer::Raster {
        bounds: f.bounds,
        width: 1,
        height: 2,
        rgba: &[255, 0, 0, 255, 0, 0, 255, 255],
    };
    let dots = Layer::Points {
        centers: &[P::new(4.5, 4.5); 2],
        radius: 2.,
        color: Rgba::with_alpha(0., 1., 0., 0.5),
        clip: Some(f.bounds),
    };
    let p =
        tiny_skia::Pixmap::decode_png(&render(&f, 1, &[grid, dots]).unwrap()).unwrap();
    assert_eq!(p.pixel(0, 0).unwrap().red(), 255);
    assert_eq!(p.pixel(0, 9).unwrap().blue(), 255);
    assert!((188..196).contains(&p.pixel(4, 5).unwrap().green()));
    assert!(
        render(
            &f,
            1,
            &[Layer::Raster {
                bounds: f.bounds,
                width: 1,
                height: 1,
                rgba: &[]
            }]
        )
        .is_err()
    );
}

#[test]
fn clipped_points_match_individual_circles() {
    use helixlang::{
        Bounds, Item, P, Paint, Rgba, Style,
        png::{Layer, render},
    };
    let mut f = compile("page options(bbox=[[0,0],[20,20]]);").unwrap();
    let color = Rgba::with_alpha(0.2, 0.5, 0.9, 0.5);
    let centers = [P::new(4.25, 8.5), P::new(6.5, 8.75), P::new(15.75, 9.25)];
    let clip = Bounds {
        min: P::new(5., 5.),
        max: P::new(15., 15.),
    };
    for radius in [1.5, 3., 4.25] {
        let points = Layer::Points {
            centers: &centers,
            radius,
            color,
            clip: Some(clip),
        };
        let batch =
            tiny_skia::Pixmap::decode_png(&render(&f, 2, &[points]).unwrap()).unwrap();
        f.items = vec![Item::Clip {
            region: Box::new(Item::Rect {
                min: clip.min,
                max: clip.max,
                radius: 0.,
                style: Style::default(),
            }),
            items: centers
                .iter()
                .map(|&center| Item::Circle {
                    center,
                    r: radius,
                    style: Style {
                        fill: Some(Paint::Solid(color)),
                        ..Default::default()
                    },
                })
                .collect(),
        }];
        let single = tiny_skia::Pixmap::decode_png(&to_png(&f, 2).unwrap()).unwrap();
        assert_eq!(batch.pixel(8, 22).unwrap().alpha(), 0);
        assert!(
            batch
                .data()
                .iter()
                .zip(single.data())
                .filter(|(a, b)| a != b)
                .count()
                < 32
        );
    }
}

#[test]
fn isolated_opacity() {
    use helixlang::png::{Layer, render};
    let f=compile("page options(bbox=[[0,0],[30,10]]); draw rect([0,0],[20,10], fill='accent', stroke='none'); draw rect([10,0],[30,10], fill='accent', stroke='none');").unwrap();
    let export = |opacity| {
        render(
            &f,
            1,
            &[Layer::Group {
                opacity,
                layers: &[Layer::Items(&f.items)],
            }],
        )
    };
    let img = tiny_skia::Pixmap::decode_png(&export(0.5).unwrap()).unwrap();
    assert_eq!(img.pixel(5, 5), img.pixel(15, 5));
    assert!(matches!(img.pixel(15, 5).unwrap().alpha(), 127 | 128));
    assert!(export(f32::NAN).is_err());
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
