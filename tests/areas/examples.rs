use super::*;

fn lines(fig: &Figure, n: usize) -> Vec<&[P]> {
    fig.items
        .iter()
        .filter_map(|it| match it {
            Item::Line {
                pts, closed: false, ..
            } if pts.len() == n => Some(pts.as_slice()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_annual_outline_matches_the_face_and_the_labels_stay_at_samples() {
    for (name, n) in [("annual-area", 9), ("annual-steps", 25)] {
        let fig = draw(name);
        let edge = lines(&fig, n)[0];
        let areas = polygons(&fig);
        let face = areas.iter().find(|(p, _)| p.len() == n * 2).unwrap().0;
        assert_eq!(&face[..n], edge);
        assert!(face[n..].iter().all(|p| p.y == 0.));
        if n == 25 {
            for (expected, x) in [("15468", 0.), ("17000", 320.), ("33233", 640.)] {
                assert!(fig.items.iter().any(
                    |i| matches!(i,Item::Text{text,pos,..} if text==expected && pos.x==x)
                ));
            }
            point(edge[13], 360., 136.);
            point(edge[14], 360., 248.448);
        }
    }
}

#[test]
fn missing_periods_only_join_the_last_and_first_observed_days() {
    let full = draw("daily-area");
    let faces = polygons(&full);
    let daily = faces.iter().find(|(p, _)| p.len() == 2560).unwrap().0;
    assert_eq!(
        daily[..1280]
            .windows(2)
            .filter(|p| p[0].x == p[1].x)
            .count(),
        35
    );
    point(daily[11], 6.4, 106.88 * 0.4);
    point(daily[12], 6.4, 107.34 * 0.4);
    let fig = draw("area-gaps");
    let faces = polygons(&fig);
    let spans: Vec<_> = faces
        .iter()
        .filter_map(|(p, _)| (p.len() > 4).then_some(p.len() / 2))
        .collect();
    assert_eq!(spans, [170, 172, 172, 173, 170]);
    let links: Vec<_> = faces
        .iter()
        .filter_map(|(p, _)| {
            (p.len() == 4 && p[0].y > 0. && p[1].y > 0. && p[2].y == 0. && p[3].y == 0.)
                .then_some(*p)
        })
        .collect();
    assert_eq!(links.len(), 5);
    point(links[4][1], 734., 582.13 * 0.4);
    let vars = records("quotes", "day\tmonth\tclose\n0\t1\t31\n1\t2\t41\n");
    let none = compile_with(&topic("area-gaps").0, &vars).unwrap();
    assert!(
        none.items
            .iter()
            .any(|i| matches!(i,Item::Text{text,..} if text=="No observations"))
    );
}

#[test]
fn a_temperature_mean_is_not_derived_from_the_midpoint() {
    let fig = draw("july-band");
    let band = polygons(&fig)
        .into_iter()
        .find(|(p, _)| p.len() == 62)
        .unwrap()
        .0;
    let mean = lines(&fig, 31)[0];
    point(band[0], 0., 277.);
    point(band[61], 0., 143.);
    point(mean[0], 0., 215.);
    for i in 0..31 {
        assert_eq!(mean[i].x, band[i].x);
        assert!(mean[i].y >= band[61 - i].y && mean[i].y <= band[i].y);
    }
}

#[test]
fn crossing_zero_does_not_stack_the_two_regions() {
    let fig = draw("signed-area");
    let faces: Vec<_> = polygons(&fig)
        .into_iter()
        .filter_map(|(p, _)| (p.len() == 40).then_some(p))
        .collect();
    assert_eq!(faces.len(), 2);
    for face in &faces {
        assert!(face[20..].iter().all(|p| p.y == 100.));
    }
    let south = faces[1];
    point(south[4], 136., 117.5);
    point(south[5], 170., 77.5);
}

#[test]
fn areas_on_zero_and_cumulative_totals_use_the_same_observations() {
    let chart = draw("overlay-stack");
    let faces: Vec<_> = polygons(&chart)
        .into_iter()
        .filter_map(|(p, _)| (p.len() == 14).then_some(p))
        .collect();
    assert_eq!(faces.len(), 8);
    let h = |layer: usize| faces[layer][3].y - faces[layer][10].y;
    for (i, y) in [5268., 1766., 628., 460.].into_iter().enumerate() {
        assert!((h(i) - y * 0.03).abs() < 0.001);
        assert!((h(i + 4) - h(i)).abs() < 0.001);
        if i > 0 {
            assert_eq!(faces[i + 4][10], faces[i + 3][3]);
        }
    }
    let shares = draw("annual-shares");
    let bands: Vec<_> = polygons(&shares)
        .into_iter()
        .filter_map(|(p, _)| (p.len() == 14).then_some(p))
        .collect();
    assert_eq!(bands.len(), 3);
    point(bands[0][0], 660. / 14., 300. * 502. / 771.);
    for p in &bands[2][..7] {
        assert_eq!(p.y, 300.);
    }
}

#[test]
fn only_the_selected_interior_month_is_interpolated() {
    let fig = draw("align-months");
    let faces: Vec<_> = polygons(&fig)
        .into_iter()
        .filter_map(|(p, _)| (p.len() == 6).then_some(p))
        .collect();
    assert_eq!(faces.len(), 2);
    point(faces[0][1], 160., 160.);
    point(faces[1][1], 160., 200.);
    let src = topic("align-months").0;
    reject(&src.replace("[1,2,4]", "[1,5,4]"), "item");
}

fn data_paths(fig: &Figure) -> Vec<&helixlang::Subpath> {
    fig.items
        .iter()
        .filter_map(|it| match it {
            Item::Path { subpaths, style }
                if style.fill.is_some() && subpaths[0].closed =>
            {
                Some(&subpaths[0])
            }
            _ => None,
        })
        .collect()
}

#[test]
fn all_industries_share_edges_before_and_after_the_two_transforms() {
    let stacked = draw("industry-stack");
    let paths = data_paths(&stacked);
    assert_eq!(paths.len(), 14);
    let centered = draw("industry-river");
    let shares = draw("industry-shares");
    let bands = |fig: &Figure| {
        polygons(fig)
            .into_iter()
            .filter_map(|(p, _)| (p.len() == 244).then_some(p.to_vec()))
            .collect::<Vec<_>>()
    };
    let center = bands(&centered);
    let fractions = bands(&shares);
    assert_eq!((center.len(), fractions.len()), (14, 14));
    let mut sums = [0.; 122];
    let mut index = 0;
    for line in include_str!("../../docs/topics/area/industry.tsv")
        .lines()
        .skip(1)
    {
        let mut fields = line.split('\t');
        let month: usize = fields.next().unwrap().parse().unwrap();
        let count: f32 = fields.nth(1).unwrap().parse().unwrap();
        let layer = index % 14;
        index += 1;
        sums[month] += count;
        let edge = paths[layer];
        assert_eq!(edge.segs.len(), 243);
        let top = if month == 0 {
            edge.start
        } else {
            let Seg::Curve { to, .. } = edge.segs[month - 1] else {
                panic!()
            };
            to
        };
        point(top, 6. * month as f32, sums[month] * 0.02);
        for set in [&center, &fractions] {
            if layer > 0 {
                assert_eq!(set[layer][243 - month], set[layer - 1][month]);
            }
        }
        let height = center[layer][month].y - center[layer][243 - month].y;
        assert!((height - count * 0.02).abs() < 0.001);
    }
    assert_eq!(index, 1708);
    for i in 0..122 {
        assert_eq!(fractions[13][i].y, 320.);
        assert_eq!(fractions[0][243 - i].y, 0.);
        assert!((center[13][i].y + center[0][243 - i].y - 15125. * 0.02).abs() < 0.001);
    }
}

#[test]
fn rank_labels_reverse_the_height_scale() {
    let fig = draw("rank-area");
    let band = data_paths(&fig)[0];
    assert_eq!(band.segs.len(), 23);
    point(band.start, 0., 0.);
    let Seg::Curve { to, .. } = band.segs[10] else {
        panic!()
    };
    point(to, 660., 199. * 1.3);
    for rank in [200, 150, 100, 30, 1] {
        let label = format!("#{rank}");
        let pos = fig
            .items
            .iter()
            .find_map(|i| match i {
                Item::Text { text, pos, .. } if *text == label => Some(*pos),
                _ => None,
            })
            .unwrap();
        point(pos, -9., (200 - rank) as f32 * 1.3 - 0.4 * 11.);
    }
}

#[test]
fn gradient_tracks_the_selected_stock_and_its_peak() {
    let fig = draw("price-gradient");
    let edge = lines(&fig, 68)[0];
    let (band, style) = polygons(&fig)
        .into_iter()
        .find(|(pts, _)| pts.len() == 136)
        .unwrap();
    assert_eq!(&band[..68], edge);
    assert!(band[68..].iter().all(|p| p.y == 0.));
    let Some(Paint::Shade {
        top,
        bottom,
        angle: 0.,
    }) = style.fill
    else {
        panic!()
    };
    assert!(top.g > top.r && top.g > top.b);
    assert_eq!((bottom.r, bottom.g, bottom.b), (1., 1., 1.));
    point(edge[38], 730. * 38. / 67., 286. * 707. / 750.);
    let stocks = include_str!("../../docs/topics/line/stocks.tsv");
    let mut rows = stocks.lines();
    let changed = std::iter::once(rows.next().unwrap())
        .chain(rows.rev().filter(|r| r.starts_with("GOOG\t")))
        .collect::<Vec<_>>()
        .join("\n");
    let only =
        compile_with(&topic("price-gradient").0, &records("stocks", &changed)).unwrap();
    assert_eq!(svg::to_svg(&fig), svg::to_svg(&only));
}

#[test]
fn smooth_band_keeps_the_observed_endpoints_in_both_directions() {
    let fig = draw("smooth-band");
    let path = data_paths(&fig)[0];
    assert_eq!(path.segs.len(), 149);
    let end = |i: usize| match path.segs[i] {
        Seg::Curve { to, .. } | Seg::Line(to) => to,
    };
    for (i, row) in include_str!("../../docs/topics/area/spline.tsv")
        .lines()
        .skip(1)
        .enumerate()
    {
        let mut vals = row.split('\t').map(|x| x.parse::<f32>().unwrap());
        let x = 700. * (vals.next().unwrap() - 1.) / 74.;
        let low = vals.next().unwrap();
        let high = vals.next().unwrap();
        point(
            if i == 0 { path.start } else { end(i - 1) },
            x,
            (high + 3.) * 32.,
        );
        point(end(148 - i), x, (low + 3.) * 32.);
    }
}
