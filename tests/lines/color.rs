use super::*;
use helixlang::{Fading, Side, svg};

#[test]
fn a_line_fades_once_per_run_and_keeps_its_marks_whiskers_and_key_solid() {
    let src = "draw chart([0,0],[180,120])
        | line(x=[0,1,2,4,5,6,8],y=[1,2,3,1,2,1,3],error=[1,1,1,1,1,1,1],
            gap=1,width=3,interpolate='monotone',legend='Line',dash=[2,3],
            style=options(fading='north'));";
    let fig = compile(src).unwrap();
    let faded = fig
        .items
        .iter()
        .filter(|it| it.style().is_some_and(|s| s.fading.is_some()))
        .collect::<Vec<_>>();
    assert_eq!(faded.len(), 2);
    for it in faded {
        assert!(matches!(it, Item::Path{subpaths,..} if !subpaths[0].closed));
        assert!(matches!(
            it.style().unwrap().fading,
            Some(Fading::Side {
                side: Side::North,
                ..
            })
        ));
    }
    let svg = svg::to_svg(&fig);
    assert_eq!(svg.matches("<mask ").count(), 2);
    assert_eq!(svg.matches("stroke-dasharray").count(), 3);
    assert!(compile(&src.replace("'north'", "'sky'")).is_err());
    let wrong = "draw chart([0,0],[100,80]) | scatter(x=[0],y=[2],fading='north');";
    assert!(compile(wrong).unwrap_err()[0].msg.contains("fading"));
}

#[test]
fn sky_changes_follow_time_midpoints_without_joining_distant_records() {
    let source = example("weather");
    let fig = plot("weather", "weather");
    let steps = lines(&fig, 4);
    assert_eq!(steps.len(), 965);
    let mut last = None;
    let mut vv = 0;
    for (step, row) in steps.iter().zip(tsv("weather").lines().skip(1)) {
        let mut values = row.split('\t');
        let minute = values.next().unwrap().parse::<f32>().unwrap();
        let v = values.next().unwrap().parse::<f32>().unwrap();
        if values.next() == Some("VV") {
            vv += 1;
        }
        if let Some((p, m)) = last {
            assert_eq!(step[0], p);
            point(step[1], (m + minute) / 120., (v + 10.) * 5.);
        }
        last = Some((step[3], minute));
    }
    assert_eq!(vv, 28);
    point(steps[0][0], 0., 230.);
    point(steps.last().unwrap()[3], 743., 30.);
    let sample = "minute\tvalue\tsky\n0\t0\tBKN\n1\t20\tSCT\n61\t40\tBKN\n";
    let other = compile_with(&source, &data("weather", sample)).unwrap();
    let short = lines(&other, 4);
    point(short[1][0], 0.5 / 60., 100.);
    point(short[1][3], 31. / 60., 200.);
    assert!(
        compile_with(&source, &data("weather", &sample.replace("SCT", "Unknown")))
            .is_err()
    );
}

// #46c4ff to #ff9046. Endpoint colors are rounded once to eight bits.
fn ramp(c: helixlang::Rgba, t: f32) {
    for (actual, a, b) in [(c.r, 70., 255.), (c.g, 196., 144.), (c.b, 255., 70.)] {
        assert!(
            (actual * 255. - (a + (b - a) * t)).abs() <= 1.01,
            "{c:?}, t={t}"
        );
    }
}

#[test]
fn the_two_paints_of_a_daily_step_span_the_same_data_range_as_the_legend() {
    let fig = plot("temperature-gradient", "daily");
    let steps = fig
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Line { pts, style, .. } if pts.len() > 100 => Some((pts, style)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0].0, steps[1].0);
    assert_eq!(steps[0].0.len(), 3 * 366 - 2);
    assert!(steps[0].1.fading.is_none());
    assert!(matches!(
        steps[1].1.fading,
        Some(Fading::Side {
            side: Side::South,
            ..
        })
    ));
    let half = steps[0].1.width / 20.;
    ramp(steps[0].1.stroke.unwrap(), (43.6 - half - 40.) / 30.);
    ramp(steps[1].1.stroke.unwrap(), (67.1 + half - 40.) / 30.);
    let Some(helixlang::Paint::Shade { top, bottom, .. }) =
        fig.items.iter().find_map(|it| match it {
            Item::Rect { style, .. }
                if matches!(style.fill, Some(helixlang::Paint::Shade { .. })) =>
            {
                style.fill
            }
            _ => None,
        })
    else {
        panic!()
    };
    ramp(top, 1.);
    ramp(bottom, 0.);
}

#[test]
fn all_five_cubic_series_share_one_price_to_color_mapping() {
    let fig = plot("shared-gradient", "stocks");
    let paths = fig
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Path { subpaths, style } if !subpaths[0].closed => {
                Some((&subpaths[0], style))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(paths.len(), 10);
    for (pair, (lo, hi, n)) in paths.as_chunks::<2>().0.iter().zip([
        (15.81, 43.22, 123),
        (5.97, 135.91, 123),
        (53.01, 130.32, 123),
        (102.37, 707., 68),
        (7.07, 223.02, 123),
    ]) {
        let [(a, cold), (b, warm)] = pair;
        assert_eq!(a, b);
        assert_eq!(a.segs.len(), n - 1);
        assert!(cold.fading.is_none());
        assert!(matches!(
            warm.fading,
            Some(Fading::Side {
                side: Side::South,
                ..
            })
        ));
        assert_eq!(cold.width, 10.);
        assert_eq!(cold.width, warm.width);
        ramp(cold.stroke.unwrap(), lo / 770.);
        ramp(warm.stroke.unwrap(), (hi + 20.) / 770.);
    }
}

#[test]
fn median_clips_the_same_step_at_the_numeric_crossing() {
    let fig = plot("median", "daily");
    let run = lines(&fig, 100)[0];
    let gradient = plot("temperature-gradient", "daily");
    assert_eq!(run, lines(&gradient, 100)[0]);
    let (region, inside) = fig
        .items
        .iter()
        .find_map(|it| match it {
            Item::Clip { region, items } => Some((region.as_ref(), items)),
            _ => None,
        })
        .unwrap();
    let Item::Line {
        pts, closed: true, ..
    } = region
    else {
        panic!("{region:?}")
    };
    let (min, max) = (pts[0], pts[2]);
    assert!((min.y - 135.5).abs() < 0.001 && max.y >= 300.);
    assert!(
        inside
            .iter()
            .any(|it| matches!(it,Item::Line{pts,..} if pts==run))
    );
    assert!(labels(&fig).any(|(s, _)| s.contains("53.55")));
    let different = "day\tvalue\n0\t61\n1\t50\n4\t49\n6\t51\n7\t54\n";
    let other = compile_with(&example("median"), &data("daily", different)).unwrap();
    assert!(labels(&other).any(|(s, _)| s.contains("51.00")));
}

#[test]
fn one_envelope_masks_the_entire_step_independently_of_outlier_flags() {
    let fig = plot("envelope", "bounds");
    let run = lines(&fig, 100)[0];
    assert_eq!(run.len(), 208);
    point(run[0], 0., 60.14323 * 5.);
    point(run[1], 3., 60.14323 * 5.);
    point(run[2], 3., 38.229168 * 5.);
    let band = fig
        .items
        .iter()
        .find_map(|it| match it {
            Item::Path { subpaths, style } if style.fill.is_some() => Some(&subpaths[0]),
            _ => None,
        })
        .unwrap();
    let (region, items) = fig
        .items
        .iter()
        .find_map(|it| match it {
            Item::Clip { region, items } => Some((region.as_ref(), items)),
            _ => None,
        })
        .unwrap();
    let Item::Path { subpaths, .. } = region else {
        panic!()
    };
    assert_eq!(band.start, subpaths[0].start);
    assert_eq!(band.segs, subpaths[0].segs);
    assert!(subpaths[0].closed);
    assert!(
        items
            .iter()
            .any(|it| matches!(it,Item::Line{pts,..} if pts==run))
    );
    let rows = tsv("bounds");
    let mut upper = vec![];
    let mut lower = vec![];
    let mut count = 0;
    let mut flipped = String::from("minute\tvalue\tlow\thigh\tout\n");
    for (i, row) in rows.lines().skip(1).enumerate() {
        let (measures, flag) = row.rsplit_once('\t').unwrap();
        let v = measures
            .split('\t')
            .map(|s| s.parse::<f32>().unwrap())
            .collect::<Vec<_>>();
        let outside = v[1] < v[2] || v[1] > v[3];
        assert_eq!(flag == "true", outside);
        count += usize::from(outside);
        let x = 6. * v[0];
        point(run[3 * i], x, 5. * v[1]);
        upper.push((x, 5. * v[3]));
        lower.push((x, 5. * v[2]));
        flipped.push_str(&format!("{measures}\t{}\n", !outside));
    }
    assert_eq!(count, 6);
    upper.extend(lower.into_iter().rev());
    assert_eq!(band.segs.len(), upper.len() - 1);
    for (seg, edge) in band.segs.iter().zip(upper.windows(2)) {
        let &helixlang::Seg::Curve { c1, c2, to } = seg else {
            panic!()
        };
        let [(x, y), (u, v)] = [edge[0], edge[1]];
        point(c1, x + (u - x) / 3., y);
        point(c2, u - (u - x) / 3., v);
        point(to, u, v);
    }
    let source = example("envelope");
    let other = compile_with(&source, &data("bounds", &flipped)).unwrap();
    assert_eq!(svg::to_svg(&fig), svg::to_svg(&other));
    let omitted = format!(
        "{}\n{}\n",
        rows.lines().next().unwrap(),
        rows.lines()
            .skip(1)
            .enumerate()
            .filter(|(i, _)| *i != 1)
            .map(|(_, s)| s)
            .collect::<Vec<_>>()
            .join("\n")
    );
    let fewer = compile_with(&source, &data("bounds", &omitted)).unwrap();
    point(lines(&fewer, 100)[0][1], 6., 60.14323 * 5.);
    let bad = rows.replacen("\t27.1\t", "\t68\t", 1);
    assert!(compile_with(&source, &data("bounds", &bad)).is_err());
}

#[cfg(feature = "png")]
fn pixels(slug: &str, table: &str) -> impl Fn(f64, f64) -> [u8; 3] {
    let fig = plot(slug, table);
    let png = helixlang::png::to_png(&fig, 2).unwrap();
    let image = tiny_skia::Pixmap::decode_png(&png).unwrap();
    let bounds = fig.bounds;
    move |x, y| {
        let col = ((x - f64::from(bounds.min.x)) * 2.) as u32;
        let row = ((f64::from(bounds.max.y) - y) * 2.) as u32;
        let pixel = image.pixel(col, row).unwrap();
        [pixel.red(), pixel.green(), pixel.blue()]
    }
}

#[cfg(feature = "png")]
#[test]
fn faded_strokes_match_the_legend_at_the_same_height_in_png() {
    // Avoid end caps. At crossings a later antialiased edge can cover a sample.
    for (name, table, legend, expected) in [
        ("temperature-gradient", "daily", 767., 364),
        ("shared-gradient", "stocks", 766., 550),
    ] {
        let rgb = pixels(name, table);
        let mut count = 0;
        for row in tsv(table).lines().skip(1) {
            let (key, value) = row.rsplit_once('\t').unwrap();
            let value = value.parse::<f64>().unwrap();
            let (x, y) = if let Some((symbol, month)) = key.split_once('\t') {
                let month = month.parse::<u32>().unwrap();
                let first = if symbol == "GOOG" { 55 } else { 0 };
                if month == first || month == 122 {
                    continue;
                }
                (6. * f64::from(month), value / 2.)
            } else {
                let day = key.parse::<u32>().unwrap();
                if day == 0 || day == 365 {
                    continue;
                }
                (2. * f64::from(day), 10. * (value - 40.))
            };
            let (stroke, scale) = (rgb(x, y), rgb(legend, y));
            assert!(
                stroke
                    .into_iter()
                    .zip(scale)
                    .all(|(a, b)| a.abs_diff(b) <= 4),
                "{name} {row}: {stroke:?} vs {scale:?}"
            );
            count += 1;
        }
        assert_eq!(count, expected);
    }
}

#[cfg(feature = "png")]
#[test]
fn clipped_steps_take_the_correct_color_on_both_sides_in_png() {
    let median = pixels("median", "daily");
    let mut count = 0;
    for row in tsv("daily").lines().skip(2).take(364) {
        let (day, value) = row.split_once('\t').unwrap();
        let x = day.parse::<f64>().unwrap() * 2.;
        let y = (value.parse::<f64>().unwrap() - 40.) * 10.;
        // The dashed threshold and its antialiased edges cover the center.
        if (y - 135.5).abs() > 1.8 {
            let color = if y < 135.5 {
                [70, 196, 255]
            } else {
                [255, 144, 70]
            };
            assert_eq!(median(x, y), color, "{row}");
            count += 1;
        }
    }
    assert_eq!(count, 345);
    let band = pixels("envelope", "bounds");
    for row in tsv("bounds").lines().skip(2).take(68) {
        let mut values = row.split('\t');
        let x = values.next().unwrap().parse::<f64>().unwrap() * 6.;
        let y = values.next().unwrap().parse::<f64>().unwrap() * 5.;
        let outside = values.next_back().unwrap() == "true";
        let color = if outside {
            [255, 184, 97]
        } else {
            [115, 217, 255]
        };
        assert_eq!(band(x, y), color, "{row}");
    }
}
