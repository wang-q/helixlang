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

#[test]
fn a_nonfinite_radius_cannot_disappear_between_finite_extremes() {
    use helixlang_ir::{Disks, MarkerKind, Markers, Style};
    let disks = Disks {
        radius: 1.,
        radii: Some(vec![1., f32::NAN, 1.]),
        colors: None,
        style: Style::default(),
    };
    let markers = Markers::new(
        vec![P::new(0., 0.), P::new(1., 1.), P::new(2., 2.)],
        MarkerKind::Circles(Box::new(disks)),
        None,
    );
    assert!(!geometry_is_finite(&Item::Markers(Box::new(markers))));
}

#[test]
fn a_double_stroke_reuses_the_dash_and_fills_only_on_the_outer_pass() {
    use helixlang_ir::{Cap, Dash, FillRule, Join, Paint, Style};
    let red = Rgba::rgb(1., 0., 0.);
    let blue = Rgba::rgb(0., 0., 1.);
    let mut style = Style {
        fill: Some(Paint::Solid(red)),
        fillrule: FillRule::EvenOdd,
        stroke: Some(blue),
        double: Some(red),
        core: Some(3.),
        width: 2.,
        dash: Dash::of(&[5., 4.]),
        dashphase: 1.,
        cap: Cap::Round,
        join: Join::Bevel,
        ..Style::default()
    };
    let passes: Vec<_> = style.paint_passes().collect();
    assert_eq!(passes.len(), 2);
    assert!(matches!(passes[0].fill,Some(Paint::Solid(c)) if c==red));
    assert_eq!(passes[0].fillrule, FillRule::EvenOdd);
    assert!(passes[1].fill.is_none());
    for (pass, color, width) in [(passes[0], blue, 7.), (passes[1], red, 3.)] {
        let stroke = pass.stroke.unwrap();
        assert_eq!((stroke.color, stroke.width), (color, width));
        assert_eq!((stroke.cap, stroke.join), (style.cap, style.join));
        assert_eq!(
            (stroke.dash, stroke.dashphase),
            (style.dash, style.dashphase)
        );
    }
    style.stroke = None;
    assert_eq!(style.outer_width(), 7.);
    let only = style.paint_passes().collect::<Vec<_>>();
    assert_eq!(only.len(), 1);
    assert!(only[0].stroke.is_none() && only[0].fill.is_some());
}

#[test]
fn formula_placement_preserves_the_baseline_for_each_anchor() {
    use helixlang_ir::{Bounds, MathBox};
    let metrics = MathBox {
        width: 16.,
        ascent: 9.,
        descent: 3.,
    };
    let pos = P::new(32., 40.);
    for (anchor, x) in [
        (Anchor::West, 32.),
        (Anchor::Center, 24.),
        (Anchor::East, 16.),
    ] {
        let placed = metrics.place(pos, anchor);
        assert_eq!(placed.origin, P::new(x, 40.));
        assert_eq!(placed.center, P::new(x + 8., 43.));
        assert_eq!(
            placed.bounds,
            Bounds {
                min: P::new(x, 37.),
                max: P::new(x + 16., 49.)
            }
        );
    }
}

#[test]
fn a_contour_transform_includes_controls_and_preserves_subpaths() {
    use helixlang_ir::MathPath::{Close, CubicTo, LineTo, MoveTo, QuadTo};
    let commands = [
        MoveTo { x: 1., y: 2. },
        LineTo { x: 3., y: 4. },
        QuadTo {
            x1: 1.,
            y1: 2.,
            x: 3.,
            y: 4.,
        },
        Close,
        MoveTo { x: 2., y: 1. },
        CubicTo {
            x1: 1.,
            y1: 2.,
            x2: 3.,
            y2: 4.,
            x: 5.,
            y: 6.,
        },
    ];
    let mapped = commands.map(|cmd| cmd.map_points(|x, y| (3. + 2. * x, 7. - y)));
    assert_eq!(
        mapped,
        [
            MoveTo { x: 5., y: 5. },
            LineTo { x: 9., y: 3. },
            QuadTo {
                x1: 5.,
                y1: 5.,
                x: 9.,
                y: 3.
            },
            Close,
            MoveTo { x: 7., y: 6. },
            CubicTo {
                x1: 5.,
                y1: 5.,
                x2: 9.,
                y2: 3.,
                x: 13.,
                y: 1.
            },
        ]
    );
}
