//! Exercise the drawing contract without a compiler or a figure.
use helixlang_ir::{
    Anchor, Item, MathDraw, MathLayout, MathPart, MathStyle, P, Rgba, geometry_is_finite,
};

#[test]
fn a_group_owns_its_formula_and_rejects_nonfinite_geometry() {
    let color = Rgba::rgb(0., 0., 0.);
    let parts = MathLayout {
        width: 2.,
        height: 0.75,
        depth: 0.25,
        baseline: 0.75,
        axis: 0.25,
        items: vec![MathDraw::Line {
            x: 0.25,
            y: 0.5,
            width: 1.5,
            thickness: 0.125,
            dashed: true,
            color,
        }],
    };
    let size = 16.;
    let formula = Item::Math {
        pos: P::new(4., 8.),
        anchor: Anchor::West,
        rotate: 0.,
        latex: String::new(),
        size,
        color,
        style: MathStyle::Inline,
        metrics: parts.metrics(size),
        parts,
    };
    let mut group = Item::Opacity {
        opacity: 0.5,
        items: vec![formula],
        excluded: vec![],
    };
    assert!(geometry_is_finite(&group));
    let Item::Opacity { items, .. } = &mut group else {
        unreachable!()
    };
    let Item::Math { parts, .. } = &mut items[0] else {
        unreachable!()
    };
    let MathPart::Rule {
        at,
        width,
        thickness,
        dashed,
        ..
    } = parts.pixels(size).next().unwrap()
    else {
        unreachable!()
    };
    assert_eq!(at, P::new(4., 4.));
    assert_eq!((width, thickness, dashed), (24., 2., true));
    let MathDraw::Line { x, .. } = &mut parts.items[0] else {
        unreachable!()
    };
    *x = f64::NAN;
    assert!(!geometry_is_finite(&group));
}

#[test]
fn shared_markers_keep_order_and_per_point_channels() {
    use helixlang_ir::{Disks, MarkerKind, Markers, Paint, Style};
    let red = Rgba::rgb(1., 0., 0.);
    let blue = Rgba::rgb(0., 0., 1.);
    let disks = Disks {
        radius: 1.,
        radii: Some(vec![2., 4.]),
        colors: Some(vec![red, blue]),
        style: Style::default(),
    };
    let mut batch = Markers::new(
        vec![P::new(1., 2.); 2],
        MarkerKind::Circles(Box::new(disks)),
        None,
    );
    batch.translate(P::new(2., -3.));
    assert_eq!(batch.paths().len(), 2);
    for (item, (radius, color)) in batch.paths().zip([(2., red), (4., blue)]) {
        let Item::Circle { center, r, style } = item else {
            unreachable!()
        };
        assert_eq!((center, r), (P::new(3., -1.), radius));
        assert!(matches!(style.fill,Some(Paint::Solid(c)) if c==color));
    }
}

#[test]
#[should_panic(expected = "one radius per center")]
fn mismatched_channels_fail_at_construction() {
    use helixlang_ir::{Disks, MarkerKind, Markers, Style};
    let disks = Disks {
        radius: 1.,
        radii: Some(vec![2.]),
        colors: None,
        style: Style::default(),
    };
    Markers::new(
        vec![P::new(0., 0.); 2],
        MarkerKind::Circles(Box::new(disks)),
        None,
    );
}
