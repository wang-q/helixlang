use super::*;

fn data_bands(fig: &Figure, n: usize) -> Vec<(&[P], &Style)> {
    polygons(fig)
        .into_iter()
        .filter(|(p, _)| p.len() == 2 * n)
        .collect()
}

#[test]
fn monthly_order_changes_an_industrys_rank_but_not_its_ink() {
    let ordered = draw("industry-order");
    let fixed = draw("industry-stack");
    let pick = |f: &Figure| {
        f.items
            .iter()
            .filter_map(|i| match i {
                Item::Path { subpaths, style } if subpaths[0].closed => {
                    Some((subpaths[0].clone(), style.fill))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let ordered = pick(&ordered);
    let fixed = pick(&fixed);
    assert_eq!(ordered.len(), 14);
    for ((_, a), (_, b)) in ordered.iter().zip(&fixed) {
        assert_eq!(a, b);
    }
    // Finance lies below Transportation in January and above it in February.
    for (index, start, next) in [(7, 526., 1005.), (10, 762., 533.)] {
        let band = &ordered[index].0;
        point(band.start, 0., start * 0.02);
        let Seg::Curve { to, .. } = band.segs[0] else {
            panic!()
        };
        point(to, 6., next * 0.02);
    }
}

#[test]
fn format_order_uses_the_first_peak_and_retains_every_format() {
    let fig = draw("format-peaks");
    let bands = data_bands(&fig, 47);
    assert_eq!(bands.len(), 23);
    let mut tops = [0.; 47];
    let mut groups = std::collections::BTreeSet::new();
    let table = include_str!("../../docs/charts/area/formats.tsv");
    let rows: Vec<_> = table
        .lines()
        .skip(1)
        .map(|row| row.split('\t').collect::<Vec<_>>())
        .collect();
    let mut series = rows
        .as_chunks::<47>()
        .0
        .iter()
        .map(|rows| {
            let mut values = vec![];
            for row in rows {
                groups.insert(row[2]);
                values.push(row[3].parse::<f64>().unwrap());
            }
            let peak = values.iter().copied().fold(0., f64::max);
            (values.iter().position(|&n| n == peak).unwrap(), values)
        })
        .collect::<Vec<_>>();
    series.sort_by_key(|(i, _)| *i);
    for ((_, values), (pts, _)) in series.iter().rev().zip(bands) {
        for i in 0..47 {
            let x = i as f32 * 16.;
            point(pts[93 - i], x, tops[i] as f32 * 0.015);
            tops[i] += values[i];
            point(pts[i], x, tops[i] as f32 * 0.015);
        }
    }
    for name in groups {
        assert_eq!(
            fig.items
                .iter()
                .filter(|it| matches!(it,Item::Text{text,..} if text==name))
                .count(),
            1
        );
    }
}

#[test]
fn every_state_label_fits_its_own_band() {
    let fig = draw("census-labels");
    let bands = data_bands(&fig, 21);
    assert_eq!(bands.len(), 51);
    let table = include_str!("../../docs/charts/area/census.tsv");
    let mut n = 0;
    for (row, (pts, _)) in table.lines().skip(1).step_by(21).zip(&bands) {
        let name = row.split('\t').next().unwrap();
        for it in &fig.items {
            if let Item::Text { text, .. } = it
                && text == name
            {
                let bounds =
                    helixlang::bounds_of(std::slice::from_ref(it), &fig.font).unwrap();
                let left = bounds.min.x;
                let right = bounds.max.x;
                assert!(left >= pts[0].x && right <= pts[20].x);
                for i in 0..20 {
                    if pts[i].x < right && pts[i + 1].x > left {
                        assert!(pts[i].y.min(pts[i + 1].y) >= bounds.max.y, "{name}");
                        assert!(
                            pts[41 - i].y.max(pts[40 - i].y) <= bounds.min.y,
                            "{name}"
                        );
                    }
                }
                n += 1;
            }
        }
    }
    assert_eq!(n, 19);
}

#[test]
fn daily_differences_collapse_the_losing_side_and_keep_ties() {
    let fig = draw("city-difference");
    let bands = data_bands(&fig, 3 * 366 - 2);
    assert_eq!(bands.len(), 2);
    let mut wins = [0, 0, 0];
    for (i, line) in include_str!("../../docs/charts/area/cities.tsv")
        .lines()
        .skip(1)
        .enumerate()
    {
        let mut columns = line.split('\t').skip(1).map(|v| v.parse::<f32>().unwrap());
        let (ny, sf) = (columns.next().unwrap(), columns.next().unwrap());
        wins[if ny > sf {
            0
        } else if sf > ny {
            1
        } else {
            2
        }] += 1;
        for ((pts, _), v) in bands.iter().zip([ny, sf]) {
            point(pts[3 * i], 2. * i as f32, (v - 10.) * 4.);
            point(
                pts[pts.len() - 1 - 3 * i],
                2. * i as f32,
                (ny.min(sf) - 10.) * 4.,
            );
        }
    }
    assert_eq!(wins, [213, 151, 2]);
    // Each day spans two pixels. Keep the center clear of neighboring vertical strokes.
    let (line, width) = fig
        .items
        .iter()
        .find_map(|i| match i {
            Item::Line {
                pts,
                closed: false,
                style,
            } if pts.len() == 3 * 366 - 2 => Some((pts, style.width)),
            _ => None,
        })
        .unwrap();
    assert_eq!(&bands[1].0[..line.len()], line);
    assert!(width <= 1.);

    let (src, _) = topic("city-difference");
    let swapped = include_str!("../../docs/charts/area/cities.tsv").replacen(
        "day\tny\tsf",
        "day\tsf\tny",
        1,
    );
    let other = compile_with(&src, &records("cities", &swapped)).unwrap();
    let mirrored = data_bands(&other, 3 * 366 - 2);
    for i in 0..2 {
        assert_eq!(bands[i].0, mirrored[1 - i].0);
        assert_eq!(bands[i].1.fill, mirrored[i].1.fill);
    }
}

#[test]
fn the_daily_range_uses_both_colors_at_every_join() {
    let fig = draw("range-color");
    let faces: Vec<_> = polygons(&fig)
        .into_iter()
        .filter_map(|(pts, style)| match style.fill {
            Some(Paint::Shade {
                angle: 90.,
                top,
                bottom,
            }) if pts.len() == 4 => Some((pts, top, bottom)),
            _ => None,
        })
        .collect();
    assert_eq!(faces.len(), 731);
    for pair in faces.windows(2) {
        assert_eq!(pair[0].0[1], pair[1].0[0]);
        assert_eq!(pair[0].0[2], pair[1].0[3]);
        assert_eq!(pair[0].2, pair[1].1);
    }
    assert!(faces[11].1.g < faces[0].1.g);
    point(faces[0].0[0], 0., (59.5 - 35.) * 6.);
    point(faces[0].0[3], 0., (57. - 35.) * 6.);
}

#[test]
fn rerunning_the_examples_checks_group_keys_alignment_and_order() {
    let table = include_str!("../../docs/charts/area/industry.tsv");
    let first = table.lines().nth(1).unwrap();
    let missing = table.replacen(&format!("{first}\n"), "", 1);
    let duplicate = table.replacen(first, &format!("{first}\n{first}"), 1);
    let renamed = table.replacen("Wholesale and Retail Trade", "Unknown", 1);
    for slug in ["industry-stack", "industry-order"] {
        let src = topic(slug).0;
        for text in [&missing, &duplicate, &renamed] {
            assert!(
                compile_with(&src, &records("industry", text)).is_err(),
                "{slug}"
            );
        }
    }
    let (src, _) = topic("format-peaks");
    let smoothed = src.replace("fill=lookup", "interpolate='monotone',fill=lookup");
    let formats = include_str!("../../docs/charts/area/formats.tsv");
    let errors = compile_with(&smoothed, &records("formats", formats)).unwrap_err();
    assert!(
        errors.iter().any(|d| d.msg.contains("boundaries cross")),
        "{errors:?}"
    );
}

#[cfg(feature = "png")]
fn pixels(fig: &Figure) -> impl Fn(f32, f32) -> [u8; 3] {
    let png = helixlang::png::to_png(fig, 2).unwrap();
    let image = tiny_skia::Pixmap::decode_png(&png).unwrap();
    let bounds = fig.bounds;
    move |x, y| {
        let col = ((x - bounds.min.x) * 2.) as u32;
        let row = ((bounds.max.y - y) * 2.) as u32;
        let p = image.pixel(col, row).unwrap();
        [p.red(), p.green(), p.blue()]
    }
}

#[cfg(feature = "png")]
#[test]
fn the_daily_colors_survive_the_step_outline_and_narrow_gradients() {
    let city = draw("city-difference");
    let rgb = pixels(&city);
    let bands = data_bands(&city, 3 * 366 - 2);
    let mut centers = 0;
    for i in 1..365 {
        let [ny, sf] = [bands[0].0[3 * i], bands[1].0[3 * i]];
        if (ny.y - sf.y).abs() >= 6. {
            let ink = if ny.y > sf.y {
                [255, 150, 97]
            } else {
                [57, 203, 185]
            };
            assert_eq!(rgb(ny.x, ny.y.midpoint(sf.y)), ink, "day {i}");
            centers += 1;
        }
    }
    assert_eq!(centers, 328);

    let range = draw("range-color");
    let rgb = pixels(&range);
    let mut centers = 0;
    for (points, style) in polygons(&range) {
        let [a, b, c, d] = points else { continue };
        if !matches!(style.fill, Some(Paint::Shade { angle: 90., .. })) {
            continue;
        }
        for t in [0.25, 0.75] {
            let high = a.y + t * (b.y - a.y);
            let low = d.y + t * (c.y - d.y);
            // Leave the full half-pixel column inside both sloping edges.
            let slope = (b.y - a.y).abs().max((c.y - d.y).abs());
            if (high - low) * 0.5 - slope * 0.25 < 1. {
                continue;
            }
            let color = rgb(a.x + t, high.midpoint(low));
            let key = rgb(767., 2. * (high - low));
            assert!(
                color.into_iter().zip(key).all(|(c, k)| c.abs_diff(k) <= 2),
                "{a:?} {color:?} {key:?}"
            );
            centers += 1;
        }
    }
    assert_eq!(centers, 1458);
}
