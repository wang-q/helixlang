use helixlang::{Font, bounds_of, compile, figure_of, ir::*, pdf, svg};

#[test]
fn label_bounds_match_the_composed_figure() {
    for source in [
        r#"draw text([0,0],"1,000,000 bp", size=14);"#,
        r#"draw text([0,0],"[Mean]{cut=bold} GC\nWindows", size=14);"#,
        r#"draw math([0,0],"x_i^2", rotate=90, size=14);"#,
    ] {
        let f = compile(source).unwrap();
        let b = bounds_of(&f.items, &f.font).unwrap();
        assert_eq!(b.min, f.bounds.min);
        assert_eq!(b.max, f.bounds.max);
        assert!(b.max.x > b.min.x && b.max.y > b.min.y);
    }
    let f =
        compile(r#"draw text([0,0],"[Mean]{cut=bold} GC\nWindows", size=14);"#).unwrap();
    let ys: Vec<_> = f
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { pos, .. } => Some(pos.y),
            _ => None,
        })
        .collect();
    assert_eq!(ys.len(), 3);
    assert_eq!(ys[0], ys[1]);
    assert!(ys[2] < ys[0]);
}

#[test]
fn empty_and_missing_labels_keep_existing_metrics() {
    let font = Font::builtin();
    assert!(bounds_of(&[], font).is_none());
    assert!(!font.measured('汉'));
    let f = compile(r#"draw text([0,0],"汉", size=14);"#).unwrap();
    assert_eq!(bounds_of(&f.items, font).unwrap().size().0, 14.);
    assert!(svg::to_svg_with_subsets(&f).is_err());
    let f = compile(r#"draw text([0,0],"a\n\nb");"#).unwrap();
    let short = compile(r#"draw text([0,0],"a\nb");"#).unwrap();
    assert!(f.size().1 > short.size().1);
}

#[test]
fn panel_clips_limit_data_but_leave_labels_outside() {
    let mut items = Vec::new();
    for x in [0., 110.] {
        items.push(Item::Clip {
            region: Box::new(Item::Rect {
                min: P::new(x, 0.),
                max: P::new(x + 100., 80.),
                radius: 0.,
                style: Style::default(),
            }),
            items: vec![Item::Line {
                pts: vec![P::new(-100., 40.), P::new(300., 40.)],
                closed: false,
                style: Style {
                    width: 8.,
                    stroke: Some(helixlang::palette::text()),
                    ..Style::default()
                },
            }],
        });
    }
    let b = bounds_of(&items, Font::builtin()).unwrap();
    assert_eq!(b.min, P::new(0., 0.));
    assert_eq!(b.max, P::new(210., 80.));
    let labels =
        compile(r#"draw text([20,-20],"Position"); draw text([220,40],"Legend");"#)
            .unwrap();
    items.extend(labels.items);
    let f = figure_of(items);
    assert!(f.bounds.max.x > 220. && f.bounds.min.y < -20.);
    let out = svg::to_svg(&f);
    assert_eq!(out.matches("clip-path=").count(), 2);
    assert!(out.rfind("</g>").unwrap() < out.find(">Position<").unwrap());
    let bytes = pdf::to_pdf(&f).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&bytes)
            .lines()
            .filter(|line| *line == "W")
            .count(),
        2
    );
}

#[test]
fn stroke_and_heads_expand_the_frame() {
    let f = compile("draw line([0,0],[100,0], width=6); draw line([0,0],[100,0], width=6, arrow='end');")
        .unwrap();
    let plain = bounds_of(&f.items[..1], &f.font).unwrap();
    let arrow = bounds_of(&f.items[1..], &f.font).unwrap();
    assert_eq!(plain.max.y, 3.);
    assert!(arrow.max.y > plain.max.y);
}

#[test]
fn rebuilding_resolved_items_preserves_rotated_text_and_arrow_extents() {
    let compiled = compile(
        "draw line([0,0],[18,7],width=3,arrow='both');
         draw text([15,12],'offset',anchor='west',rotate=37,size=12);",
    )
    .unwrap();
    let measured = bounds_of(&compiled.items, &compiled.font).unwrap();
    let rebuilt = helixlang::figure_of_with(compiled.items.clone(), &compiled.font);
    for actual in [measured, rebuilt.bounds] {
        assert_eq!(actual.min, compiled.bounds.min);
        assert_eq!(actual.max, compiled.bounds.max);
    }
    assert_eq!(svg::to_svg(&rebuilt), svg::to_svg(&compiled));
}
