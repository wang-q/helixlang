use super::*;
use helixlang::{Paint, Seg, Style, bounds_of};

fn block_fills(fig: &Figure) -> Vec<Paint> {
    fig.items
        .iter()
        .filter_map(|i| match i {
            Item::Line {
                closed: true,
                style,
                ..
            } => style.fill,
            _ => None,
        })
        .collect()
}

#[test]
fn a_selected_letter_keeps_the_alphabet_and_original_geometry() {
    let normal = compile(&example("charts/bar", "letter-frequency")).unwrap();
    let expected = bars(&normal, 960.);
    let selected = topic("bar/letters", "selected-letter");
    assert_eq!(expected, bars(&selected, 960.));
    assert_ne!(block_fills(&normal), block_fills(&selected));
    let src = example("charts/bar", "selected-letter");
    for (name, i) in [("E", 4), ("Z", 25)] {
        let fig = compile_with(
            &src.replace("\"E\" as", &format!("\"{name}\" as")),
            &data("letters", &doc("charts/bar/letters.tsv")),
        )
        .unwrap();
        let overlay = rects(&fig);
        assert_eq!(overlay.len(), 1);
        let (a, b) = expected[i];
        corners(overlay[0], a.x, a.y, b.x, b.y);
        assert!(fig.items.iter().any(|item| {
            matches!(item, Item::Rect { style, .. }
                if style.stroke.is_some() && style.width == 1.)
        }));
    }
    reject(
        "bar/letters",
        "selected-letter",
        "letter\tfrequency\nA\t0.03\nB\t0.01\n",
        "E",
    );
}

#[test]
fn muting_a_series_retains_the_slot_and_deleting_it_reclaims_the_space() {
    let base = topic("bar/rain", "monthly-pairs");
    let focused = topic("bar/rain", "monthly-focus");
    assert_eq!(bars(&focused, 560.), bars(&base, 560.));
    assert_eq!(texts(&focused), texts(&base));
    let a = block_fills(&base);
    let b = block_fills(&focused);
    assert_eq!((a.len(), b.len()), (18, 18));
    for i in 0..18 {
        assert_eq!(a[i] != b[i], i < 9);
    }
    assert_eq!(b[0], b[8]);
    assert_eq!(b[9], b[17]);
    let only = topic("bar/rain", "monthly-only");
    let v = bars(&only, 560.);
    assert_eq!(v.len(), 8);
    assert!(!texts(&only).contains(&"London"));
    corners(v[3], 217., 0., 273., 99.7);
    let tsv = doc("charts/bar/rain.tsv").replace("London\tApr\t81.4\n", "");
    let fig = redraw("bar/rain", "monthly-focus", &tsv);
    assert_eq!(bars(&fig, 560.).len(), 15);
    // When the first series lacks April, it is first seen in the second.
    corners(bars(&fig, 560.)[10], 525., 0., 553., 99.7);
}

fn outlines(fig: &Figure) -> Vec<((P, P), Vec<P>, Style)> {
    fig.items
        .iter()
        .filter_map(|item| {
            let (curves, style) = match item {
                Item::Line {
                    style,
                    closed: true,
                    ..
                } => (vec![], style),
                Item::Path { subpaths, style } if style.fill.is_some() => (
                    subpaths
                        .iter()
                        .flat_map(|p| &p.segs)
                        .filter_map(|s| match s {
                            Seg::Curve { to, .. } => Some(*to),
                            _ => None,
                        })
                        .collect(),
                    style,
                ),
                _ => return None,
            };
            let mut bare = item.clone();
            match &mut bare {
                Item::Line { style, .. } | Item::Path { style, .. } => {
                    style.stroke = None
                }
                _ => unreachable!(),
            }
            let b = bounds_of(&[bare], &fig.font).unwrap();
            Some(((b.min, b.max), curves, style.clone()))
        })
        .collect()
}

#[test]
fn the_width_cap_is_centered_and_corner_distances_shrink_together() {
    let wide = compile(&example("spec/chart", "capped-bars")).unwrap();
    let v = rects(&wide);
    assert_eq!(v.len(), 2);
    corners(v[0], 100., 0., 300., 120.);
    corners(v[1], 496., 0., 624., 120.);
    let src = example("spec/paths", "corner-bars");
    let fig = compile(&src).unwrap();
    let shapes = outlines(&fig);
    assert_eq!(shapes.len(), 3);
    for (i, h) in [276., 218., 96.].into_iter().enumerate() {
        let l = 20. + 120. * i as f32;
        corners(shapes[i].0, l, 0., l + 80., h);
        assert_eq!(
            shapes[i].1,
            [
                P::new(l + 80., h - 20.),
                P::new(l + 50., 0.),
                P::new(l, 40.),
                P::new(l + 10., h)
            ]
        );
    }
    let fig = compile(&src.replace("2*@v", "1*@v")).unwrap();
    let small = outlines(&fig);
    close(small[2].1[0].y, 28.8);
    close(small[2].1[1].x, 311.2);
    close(small[2].1[2].y, 38.4);
    close(small[2].1[3].x, 269.6);
    assert_eq!(
        outlines(&compile(&src.replace("109", "0")).unwrap()).len(),
        2
    );
}

#[test]
fn rain_insets_leave_the_data_tops_intact_and_the_shadow_has_its_own_offset() {
    let fig = topic("bar/rain", "rain-outline");
    let shapes = outlines(&fig);
    assert_eq!(shapes.len(), 32);
    let mut fronts = vec![];
    let mut shadows = vec![];
    for (box_, curves, style) in shapes {
        let Some(Paint::Solid(color)) = style.fill else {
            panic!()
        };
        if color.a > 0.5 {
            close(color.a, 0.9);
            close(style.stroke.unwrap().a, 0.5);
            assert_eq!(style.dash.unwrap().parts(), &[4., 5.]);
            fronts.push((box_, curves));
        } else {
            shadows.push(box_);
        }
    }
    assert_eq!((fronts.len(), shadows.len()), (16, 16));
    for (i, ((a, b), curves)) in fronts.iter().enumerate() {
        corners(shadows[i], a.x + 5., a.y - 5., b.x + 5., b.y - 5.);
        close(b.x - a.x, 40.);
        assert!(b.y - a.y >= 20.);
        assert_eq!(curves.len(), if i % 2 == 1 { 2 } else { 0 });
        if i % 2 == 1 {
            close(a.y - fronts[i - 1].0.1.y, 5.);
            close(curves[0].y, b.y - 20.);
        }
    }
    corners(fronts[6].0, 260., 5., 300., 203.5);
    corners(fronts[7].0, 260., 208.5, 300., 452.75);
    let tsv = doc("charts/bar/rain.tsv").replace("12.4", "1");
    let small = outlines(&redraw("bar/rain", "rain-outline", &tsv));
    assert!(small.iter().any(|((a, b), _, _)| a.x == 20.
        && (a.y - 52.25).abs() < 0.001
        && b.y == 72.25));
}

#[test]
fn round_only_the_last_nonzero_segment_on_each_side() {
    let fig = topic("bar/balance", "rounded-balance");
    let v = outlines(&fig);
    let input = doc("charts/bar/balance.tsv");
    let mut cursor = 0;
    for (i, line) in input.lines().skip(1).enumerate() {
        let values = line
            .split('\t')
            .skip(1)
            .map(|v| v.parse::<i32>().unwrap())
            .collect::<Vec<_>>();
        let x = 90. * i as f32 + 9.;
        for (inner, outer) in [(values[1], values[0]), (values[2], values[3])] {
            let mut y = 0f32;
            for (n, round) in [(inner, outer == 0), (outer, true)] {
                if n == 0 {
                    continue;
                }
                let end = y + 4. * n as f32;
                let (bbox, curves, _) = &v[cursor];
                corners(*bbox, x, y.min(end), x + 72., y.max(end));
                assert_eq!(curves.len(), if round { 2 } else { 0 });
                for p in curves {
                    assert!((p.y - end).abs() <= 10.001);
                }
                y = end;
                cursor += 1;
            }
        }
    }
    assert_eq!(cursor, v.len());
    let baseline = [P::new(0., 0.), P::new(810., 0.)];
    assert!(fig.items.iter().any(|item| {
        matches!(item, Item::Line { pts, style, .. }
            if pts == &baseline && style.width == 2.)
    }));
    for s in ["-59%", "-13%", "21%", "7%", "1%", "Andre"] {
        assert!(texts(&fig).contains(&s), "{s}");
    }
    assert_eq!(texts(&fig).into_iter().filter(|t| *t == "0%").count(), 1);
    let plain = topic("bar/balance", "signed-stacks");
    let boxes = bars(&plain, 810.);
    assert_eq!(boxes.len(), cursor);
    corners(boxes[0], 9., 0., 81., -236.);
    let no_outer = input.replace("John\t-13\t-59\t21\t7", "John\t0\t-72\t28\t0");
    let changed = redraw("bar/balance", "rounded-balance", &no_outer);
    let v = outlines(&changed);
    corners(v[0].0, 9., -288., 81., 0.);
    corners(v[1].0, 9., 0., 81., 112.);
    assert_eq!((v[0].1.len(), v[1].1.len()), (2, 2));
    reject(
        "bar/balance",
        "rounded-balance",
        &input.replace("-59", "59"),
        "John",
    );
}
