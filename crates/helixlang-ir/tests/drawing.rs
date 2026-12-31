//! Exercise the drawing contract without a compiler or a figure.
use helixlang_ir::{
    Anchor, Item, MathDraw, MathLayout, MathPart, MathStyle, P, Rgba, geometry_is_finite,
};

#[test]
fn projected_formula_parts_keep_the_character_and_the_font_slot() {
    use helixlang_ir::{
        MathPart::Glyph, MathPath, PathCmd, ProjectedMathPart, font::math::FontId,
    };

    let color = Rgba::rgb(0., 0., 0.);
    let layout = MathLayout {
        width: 2.,
        height: 0.75,
        depth: 0.25,
        baseline: 0.75,
        axis: 0.25,
        items: vec![
            MathDraw::Glyph {
                x: 0.25,
                y: 0.5,
                scale: 0.75,
                font: FontId::MathItalic,
                char_code: '𝑥' as u32,
                color,
            },
            MathDraw::Path {
                x: 0.5,
                y: 0.25,
                commands: vec![
                    MathPath::MoveTo { x: 0., y: 0. },
                    MathPath::QuadTo {
                        x1: 0.25,
                        y1: 0.5,
                        x: 0.5,
                        y: 0.75,
                    },
                    MathPath::Close,
                ],
                fill: true,
                color,
            },
        ],
    };
    let mut projected = layout.projected(16.);
    let Some(ProjectedMathPart::Glyph {
        at,
        size,
        font,
        ch,
        slot,
        ..
    }) = projected.next()
    else {
        panic!()
    };
    assert_eq!((font, ch, slot), (FontId::MathItalic, '𝑥', 'x'));
    assert_eq!((at, size), (P::new(4., 4.), 12.));
    let Some(ProjectedMathPart::Path { cmds, .. }) = projected.next() else {
        panic!()
    };
    let mut path = cmds.iter();
    assert!(matches!(path.next(), Some(PathCmd::Move(p)) if p == P::new(8., 8.)));
    assert!(
        matches!(path.next(), Some(PathCmd::Quad(c, p)) if c == P::new(12., 0.) && p == P::new(16., -4.))
    );
    assert!(matches!(path.next(), Some(PathCmd::Close)));

    let owned = layout.typeset(16.);
    let [Glyph { face, ch, .. }, MathPart::Path { cmds, .. }] = &owned.parts[..] else {
        panic!()
    };
    assert_eq!((face.as_str(), *ch), ("Math-Italic", 'x'));
    assert!(
        matches!(cmds[1], PathCmd::Quad(c, p) if c == P::new(12., 0.) && p == P::new(16., -4.))
    );
}

#[test]
fn ink_margins_do_not_change_the_formula_advance() {
    use helixlang_ir::font::math::FontId;
    let glyph = |ch, x| MathDraw::Glyph {
        x,
        y: 0.7,
        scale: 0.5,
        font: FontId::MainRegular,
        char_code: ch as u32,
        color: Rgba::rgb(0., 0., 0.),
    };
    let layout = MathLayout {
        width: 1.,
        height: 0.7,
        depth: 0.3,
        baseline: 0.7,
        axis: 0.25,
        items: vec![glyph('j', 0.), glyph('f', 0.85)],
    };
    let (left, right) = layout.horizontal_overhang();
    assert!((left - 0.0275).abs() < 1e-6);
    assert!((right - 0.036).abs() < 1e-6);
    assert_eq!(layout.metrics(20.).width, 20.);
    let italic = FontId::MathItalic;
    let bounds = italic.glyph_bounds('x' as u32).unwrap();
    assert_eq!(italic.glyph_bounds('𝑥' as u32), Some(bounds));
    assert_eq!(FontId::CjkRegular.glyph_bounds('汉' as u32), None);
}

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

    let Item::Opacity { items, .. } = &mut group else {
        unreachable!()
    };
    let Item::Math { parts, .. } = &mut items[0] else {
        unreachable!()
    };
    parts.items[0] = MathDraw::Path {
        x: 0.,
        y: 0.,
        commands: vec![helixlang_ir::MathPath::QuadTo {
            x1: f32::MAX as f64,
            y1: 0.,
            x: 1.,
            y: 1.,
        }],
        fill: false,
        color,
    };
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

#[test]
fn text_placement_uses_the_same_frame_for_the_line_and_its_glyphs() {
    use helixlang_ir::font::{Cut, Face, Font};
    let font = Font::builtin();
    for face in [Face::Ui, Face::Serif, Face::Mono] {
        for cut in [Cut::Plain, Cut::Bold, Cut::Italic, Cut::BoldItalic] {
            for (anchor, factor) in [
                (Anchor::West, 0.),
                (Anchor::Center, 0.5),
                (Anchor::East, 1.),
            ] {
                for (text, target) in [
                    ("A", Some(90.)),
                    ("A B", Some(18.)),
                    ("A B", Some(90.)),
                    ("A B", None),
                    ("字A", Some(42.)),
                ] {
                    let item = Item::Text {
                        pos: P::new(60., 9.),
                        anchor,
                        text: text.into(),
                        face,
                        cut,
                        rotate: 37.,
                        size: 16.,
                        color: Rgba::rgb(0., 0., 0.),
                        text_length: target,
                    };
                    let placed = item.text_placement(font).unwrap();
                    let natural = face.width(font, cut, text, 16.);
                    let width = if text == "A" {
                        natural
                    } else {
                        target.unwrap_or(natural)
                    };
                    let left = 60. - factor * width;
                    assert_eq!(placed.width, width);
                    assert_eq!(placed.origin, P::new(left, 9.));
                    assert_eq!(
                        placed.bounds.min,
                        P::new(left, 9. - face.descent(font) * 16.)
                    );
                    assert!((placed.center.x - left - width * 0.5).abs() < 1e-5);
                    assert_eq!(placed.center.y, 9. + face.half(font) * 16.);
                    let positions: Vec<_> = placed.positions().collect();
                    assert_eq!(positions.len(), text.chars().count());
                    assert_eq!(positions[0].1, placed.origin);
                    let &(ch, at) = positions.last().unwrap();
                    let end = at.x + face.width(font, cut, &ch.to_string(), 16.);
                    assert!((end - left - width).abs() < 1e-4);
                }
            }
        }
    }
}

#[test]
fn line_extents_respect_minima_and_both_sides_of_the_baseline() {
    use helixlang_ir::layout::LineExtents;
    let mut row = LineExtents::default();
    row.include(-1_f32, 2.);
    assert_eq!((row.up, row.down), (0., 2.));
    row.include(4., -1.);
    assert_eq!((row.up, row.down), (4., 2.));
    let mut cell = LineExtents { up: 1., down: 0.25 };
    cell.include(1. + f64::EPSILON, 0.);
    assert_eq!((cell.up, cell.down), (1. + f64::EPSILON, 0.25));
}

#[test]
fn measured_frames_preserve_the_original_pivots() {
    use helixlang_ir::{
        MathBox,
        font::{Face, Font},
        layout::Measure,
    };
    let font = Font::builtin();
    let pos = P::new(16_777_216., 0.);
    let m = MathBox {
        width: 2.5,
        ascent: 9.5,
        descent: 2.25,
    };
    for anchor in [Anchor::West, Anchor::Center, Anchor::East] {
        let placed = m.place(pos, anchor);
        let frame = Measure::formula(m).bounds(pos, anchor);
        assert_eq!(frame, placed.bounds);
        assert_eq!(placed.center, helixlang_ir::math_center(m, pos, anchor));
        assert_eq!(placed.origin, P::new(frame.min.x, pos.y));
    }
    let placed = m.place(pos, Anchor::West);
    assert_eq!(placed.center.x, pos.x + 2.);
    assert_ne!(
        placed.center.x,
        (placed.bounds.min.x + placed.bounds.max.x) * 0.5
    );
    for size in [9.25, 14.75, 17.33] {
        let measure = Measure::text(2.5, Face::Ui, font, size);
        assert_eq!(measure.half, Face::Ui.half(font) * size);
    }
}

/// Check table geometry before any font, formula or drawing-specific scale.
#[test]
fn table_columns_use_individual_gaps_and_preserve_written_boundaries() {
    use helixlang_ir::layout::{
        LineExtents,
        table::{
            Column::{Cell, Rule},
            Table,
        },
    };
    let specs = [
        Rule { dashed: false },
        Cell {
            anchor: Anchor::West,
            before: Some(2.),
            after: Some(3.),
        },
        Rule { dashed: false },
        Rule { dashed: true },
        Cell {
            anchor: Anchor::Center,
            before: None,
            after: None,
        },
        Cell {
            anchor: Anchor::East,
            before: Some(1.),
            after: Some(0.),
        },
        Rule { dashed: false },
    ];
    let mut table = Table::new(&[10., 8., 6.], specs.into_iter(), 4., true, 2.);
    assert_eq!(table.width, 40.);
    assert_eq!(
        [
            table.cell_x(0, 4.),
            table.cell_x(1, 4.),
            table.cell_x(2, 4.)
        ],
        [2., 23., 36.]
    );
    table.row(1, LineExtents { up: 7., down: 3. }, 3., 0., 0.);
    assert_eq!(
        table
            .vertical
            .iter()
            .map(|r| (r.x, r.dashed))
            .collect::<Vec<_>>(),
        [(0., false), (15., false), (17., true)]
    );
    let inner = Table::new(&[10., 8., 6.], specs.into_iter(), 4., false, 2.);
    assert_eq!(inner.width, 38.);
    let empty = Table::new(&[], specs.into_iter(), 4., true, 2.);
    assert_eq!(empty.width, 0.);
}

#[test]
fn table_baselines_include_rules_and_signed_row_spacing() {
    use helixlang_ir::layout::{
        LineExtents,
        table::{Column, Table},
    };
    let mut table = Table::new(
        &[8.],
        [Column::Rule { dashed: true }].into_iter(),
        0.,
        false,
        2.,
    );
    table.rules([false, true].into_iter(), 1.);
    assert_eq!(table.horizontal, [(0.5, false), (2.5, true)]);
    let line = LineExtents { up: 7., down: 5. };
    assert_eq!(table.row(1, line, 3., 3., 1.), 10.);
    assert_eq!(table.row(1, line, 3., -2., 0.), 24.);
    assert_eq!(table.height, 27.);
    assert_eq!(
        table
            .vertical
            .iter()
            .map(|r| (r.y, r.height))
            .collect::<Vec<_>>(),
        [(3., 14.), (17., 12.)]
    );
}

#[test]
fn measuring_a_line_in_pieces_keeps_each_fonts_original_advance() {
    use helixlang_ir::{
        font::{Cut, Face, Font},
        layout::LineWidth,
    };
    let font = Font::builtin();
    let mut line = LineWidth::new(font, 12.);
    let mut total = 0.;
    for face in [Face::Ui, Face::Mono, Face::Serif] {
        for cut in [Cut::Plain, Cut::Bold] {
            let text = "i界 a-b ".repeat(100);
            for word in text.split_inclusive(' ') {
                line.text(face, cut, word);
            }
            total += face.width(font, cut, &text, 12.);
            assert_eq!(line.width(), total);
        }
        line.advance(12.75);
        total += 12.75;
        assert_eq!(line.width(), total);
    }
}
