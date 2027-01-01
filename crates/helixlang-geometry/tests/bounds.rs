//! Validation must visit hidden ink without expanding the visible box.
use helixdraw_ir::{Arrow, Item, P, Paint, Rgba, Style, Tips};
use helixlang_geometry::{
    Font,
    bounds::{checked_item_bounds, item_bounds, item_drawing_is_finite},
};

fn disk(x: f32) -> Item {
    Item::Circle {
        center: P::new(x, 0.),
        r: 4.,
        style: Style {
            fill: Some(Paint::Solid(Rgba::rgb(1., 0., 0.))),
            ..Style::default()
        },
    }
}

fn opacity(items: Vec<Item>) -> Item {
    Item::Opacity {
        opacity: 0.5,
        excluded: vec![1],
        items,
    }
}

#[test]
fn opacity_excludes_only_the_frame_contribution() {
    let font = Font::builtin();
    let group = opacity(vec![
        disk(1.),
        disk(100.),
        opacity(vec![disk(4.), disk(-40.)]),
    ]);
    let b = item_bounds(&group, font).unwrap();
    assert_eq!(b.min, P::new(-3., -4.));
    assert_eq!(b.max, P::new(8., 4.));
    assert_eq!(checked_item_bounds(&group, font), Ok(Some(b)));
    let hidden = opacity(vec![disk(1.), disk(f32::NAN)]);
    assert!(!item_drawing_is_finite(&hidden, font));
}

#[test]
fn clip_checks_hidden_ink_and_measures_unpainted_window() {
    let font = Font::builtin();
    let mut region = disk(3.);
    region.style_mut().unwrap().fill = None;
    let clip = |item| Item::Clip {
        region: Box::new(region.clone()),
        items: vec![item],
    };
    let normal = clip(disk(80.));
    assert_eq!(item_bounds(&normal, font), item_bounds(&disk(3.), font));
    assert_eq!(
        checked_item_bounds(&normal, font),
        Ok(item_bounds(&normal, font))
    );
    let mut huge = disk(0.);
    if let Item::Circle { r, .. } = &mut huge {
        *r = 3e38;
    }
    assert!(huge.geometry_is_finite());
    assert!(!item_drawing_is_finite(&clip(huge.clone()), font));
    assert!(!item_drawing_is_finite(
        &opacity(vec![disk(0.), huge]),
        font
    ));
}

#[test]
fn arrow_length_is_checked_even_without_visible_heads() {
    for closed in [false, true] {
        for tips in [Tips::Always, Tips::Never] {
            let item = Item::Line {
                pts: vec![P::new(0., 0.), P::new(3e38, 3e38)],
                closed,
                style: Style {
                    arrow: Arrow::End,
                    tips,
                    ..Style::default()
                },
            };
            assert!(!item_drawing_is_finite(&item, Font::builtin()));
        }
    }
}

#[test]
fn overflowing_union_inside_a_group_is_an_item_error() {
    let group = opacity(vec![disk(-2e38), disk(0.), disk(2e38)]);
    assert!(group.geometry_is_finite());
    assert!(!item_drawing_is_finite(&group, Font::builtin()));
}

#[test]
fn measured_and_painted_arrowheads_use_the_same_box() {
    use helixlang_geometry::{bounds, geom, tips};
    let font = Font::builtin();
    for arrow in [Arrow::No, Arrow::Start, Arrow::End, Arrow::Both] {
        for stroke in [None, Some(Rgba::rgb(0., 0., 0.))] {
            let item = Item::Curve {
                p0: P::new(0., 0.),
                c1: P::new(10., 70.),
                c2: P::new(25., 20.),
                p3: P::new(50., 12.),
                style: Style {
                    arrow,
                    stroke,
                    width: 3.,
                    ..Style::default()
                },
            };
            let path = geom::resolve(&item).unwrap();
            let heads: Vec<_> = tips::arrowheads(&path, item.style().unwrap()).collect();
            let expected = item_bounds(&item, font);
            assert_eq!(bounds::checked_item_bounds(&item, font), Ok(expected));
            assert_eq!(
                bounds::bounds_with_arrowheads(&item, font, &heads),
                expected
            );
        }
    }
}
