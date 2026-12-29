//! Check the readings in the statistical figures independently of their SVGs.
use helixlang::{Figure, Font, Item, P, Vars, WorkOptions, bounds_of};

fn example(page: &str, slug: &str, vars: &Vars) -> Figure {
    let doc = std::fs::read_to_string(format!(
        "{}/docs/charts/{page}.md",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let before = doc
        .split_once(&format!("<!-- fig {slug} -->"))
        .expect("missing figure")
        .0;
    let src = before
        .rsplit_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let fig = WorkOptions {
        limit: 1_000_000,
        profile: None,
    }
    .execute(src, vars, Font::builtin())
    .unwrap_or_else(|ds| panic!("{slug}: {ds:?}"))
    .figure;
    let (w, h) = fig.size();
    let b = bounds_of(&fig.items[1..], &fig.font).unwrap();
    assert!(
        b.min.x >= 0. && b.min.y >= 0. && b.max.x <= w && b.max.y <= h,
        "{slug}: clipped {b:?} in {w} x {h}"
    );
    fig
}

fn chart(page: &str, slug: &str) -> Figure {
    example(page, slug, &Vars::new())
}

fn circles(fig: &Figure) -> Vec<(P, f32)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Circle { center, r, .. } => Some((*center, *r)),
            _ => None,
        })
        .collect()
}

fn paths(fig: &Figure, n: usize) -> Vec<&[P]> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, .. } if pts.len() == n => Some(pts.as_slice()),
            _ => None,
        })
        .collect()
}

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.002, "{a} vs {b}");
}

#[test]
fn histogram_and_qq_plot_share_the_seeded_sample() {
    let fig = chart("quantiles", "qq-sample");
    let marks = circles(&fig);
    assert_eq!(marks.len(), 1000);
    let observed = |y: f32| 2. + (y - 58.) * 16. / 250.;
    let mut counts = [0; 16];
    let mut previous = P::new(0., 0.);
    for (p, _) in &marks {
        assert!(p.x > previous.x && p.y >= previous.y);
        counts[(observed(p.y) - 2.).floor() as usize] += 1;
        previous = *p;
    }
    assert_eq!(
        counts,
        [0, 2, 5, 13, 55, 94, 162, 175, 178, 166, 82, 44, 20, 3, 0, 1]
    );
    near(observed(marks[999].0.y), 17.509644);
    near(marks[999].0.x, 400. + (16.581053 - 2.) * 250. / 16.);
    let bars = paths(&fig, 4);
    let nonempty = counts.iter().enumerate().filter(|&(_, &n)| n > 0);
    assert_eq!(bars.len(), nonempty.clone().count());
    for (bar, (i, &n)) in bars.iter().zip(nonempty) {
        near(bar[0].x, 58. + i as f32 * 250. / 16.);
        near(bar[2].y, 58. + n as f32 / 1000. * 250. / 0.22);
    }
    let curve = paths(&fig, 81)[0];
    near(curve[40].x, 183.);
    near(curve[40].y, 58. + 0.19947114 * 250. / 0.22);
}

#[test]
fn confidence_and_prediction_intervals_enclose_the_same_estimate() {
    let fig = chart("regression", "regression-bands");
    let bands = paths(&fig, 102);
    assert_eq!(bands.len(), 2);
    // R predict.lm at x=3.5, df=4. The upper edge runs left to right.
    for (band, (low, high)) in bands
        .iter()
        .zip([(2.375214, 8.624786), (4.318942, 6.681058)])
    {
        near(band[25].x, 240.);
        near(band[25].y, 60. + 13. * (high + 2.));
        near(band[76].y, 60. + 13. * (low + 2.));
    }
    assert_eq!(circles(&fig).len(), 6);
    let groups = chart("regression", "regression-groups");
    assert_eq!(paths(&groups, 102)[0], bands[1]);
    assert_eq!(paths(&groups, 51).len(), 2);
    assert_eq!(
        circles(&groups).iter().filter(|(p, _)| p.x <= 420.).count(),
        12
    );
}

#[test]
fn local_fits_retain_the_window_and_sample_group() {
    let fig = chart("loess", "loess-span");
    let lines = paths(&fig, 49);
    assert_eq!(circles(&fig).len(), 13);
    // R loess(degree=1, surface="direct") at t=7.
    near(lines[0][28].y, 60. + 20. * 3.469535);
    near(lines[1][28].y, 60. + 20. * 5.155711);
    let by = chart("loess", "loess-groups");
    let pairs = paths(&by, 49);
    assert_eq!(pairs[0], lines[0]);
    assert!(pairs[1][28].y > pairs[0][28].y);
    assert_eq!(circles(&by).iter().filter(|(p, _)| p.x <= 422.).count(), 26);
}

#[test]
fn the_same_observation_has_the_largest_residual_and_cook_distance() {
    let fig = chart("diagnostics", "diagnostics-residual");
    let marks = circles(&fig);
    assert_eq!(marks.len(), 6);
    let p = marks[2].0;
    near(p.x, 70. + 36. * 4.771429);
    near(p.y, 160. - 50. * 1.771429);
    assert!(
        paths(&fig, 2)
            .iter()
            .any(|pts| *pts == [P::new(p.x, 160.), p])
    );
    let number = fig
        .items
        .iter()
        .find(|i| matches!(i,Item::Text{text,..} if text=="3"))
        .unwrap();
    assert!(
        bounds_of(std::slice::from_ref(number), &fig.font)
            .unwrap()
            .min
            .y
            > 61.
    );
    let fig = chart("diagnostics", "diagnostics-cook");
    let marks = circles(&fig);
    let (p, r) = marks[2];
    near(p.x, 70. + 600. * 0.1809524);
    near(p.y, 170. - 44. * 1.8785004);
    near(r * r / 576., 0.3898053);
    assert!(marks.iter().all(|(_, radius)| *radius <= r));
}

#[test]
fn risk_table_and_censors_share_the_time_axis() {
    for slug in ["survival-band", "survival-risk"] {
        let fig = chart("survival", slug);
        let at = |yt: f32| {
            fig.items
                .iter()
                .filter_map(|item| match item {
                    Item::Text { text, pos, .. }
                        if (pos.y + 4.8 - yt).abs() < 0.01 && pos.x >= 80. =>
                    {
                        Some((pos.x, text.as_str()))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let xs = [80., 140., 200., 260., 320., 380., 440.];
        assert_eq!(
            at(45.),
            xs.into_iter()
                .zip(["10", "9", "7", "5", "4", "3", "2"])
                .collect::<Vec<_>>()
        );
        let lines = paths(&fig, 2);
        for x in xs {
            assert!(
                lines
                    .iter()
                    .any(|pts| pts[0].x == x && pts[1].x == x && pts[0].y == 105.)
            );
        }
        assert!(
            lines
                .iter()
                .any(|pts| *pts == [P::new(136., 260.), P::new(144., 270.)])
        );
        if slug == "survival-risk" {
            assert_eq!(
                at(24.),
                xs.into_iter()
                    .zip(["8", "8", "5", "4", "2", "1", "0"])
                    .collect::<Vec<_>>()
            );
            assert!(fig.items.iter().any(|i| matches!(
                i, Item::Line { pts, .. } if pts.len() > 5 && pts.last() == Some(&P::new(380., 105.))
            )));
        }
    }
}

fn from_table(slug: &str, file: &str) -> Figure {
    let data = std::fs::read_to_string(format!(
        "{}/docs/charts/{file}.tsv",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let name = file.rsplit('/').next().unwrap();
    let rows = helixlang::table::read(&data).unwrap().rows;
    example("panels", slug, &Vars::from([(name.to_owned(), rows)]))
}

#[test]
fn raw_and_log_scales_use_the_same_thousand_diamonds() {
    let fig = from_table("diamond-price", "heatmap/diamonds");
    let dots = circles(&fig);
    assert_eq!(dots.len(), 2000);
    let x = |v: f32| 530. + 330. * (v / 0.2).log10() / 20_f32.log10();
    let y = |v: f32| 75. + 275. * (v / 300.).log10() / (50000_f32 / 300.).log10();
    for (&(a, _), &(b, _)) in dots[..1000].iter().zip(&dots[1000..]) {
        near(b.x, x((a.x - 90.) * 4. / 330.));
        near(b.y, y((a.y - 75.) * 20000. / 275.));
    }
    near(dots[1000].0.x, x(1.35));
    near(dots[1000].0.y, y(5862.));
    // R lm(log10(price) ~ log10(carat)), transformed back at both observed limits.
    let fit = paths(&fig, 2)
        .into_iter()
        .find(|p| p[0].x > 530. && p[0].x < p[1].x && p[0].y < p[1].y)
        .unwrap();
    near(fit[0].x, x(0.23));
    near(fit[0].y, y(405.07242));
    near(fit[1].x, x(3.65));
    near(fit[1].y, y(40040.996));
}

#[test]
fn coxcomb_encodes_count_in_radius_with_equal_angles_and_matching_fill() {
    let fig = chart("panels", "diamond-clarity");
    let bars = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line {
                pts,
                style,
                closed: true,
            } if pts.len() == 4 => Some((pts[2].y - pts[0].y, style.fill)),
            _ => None,
        })
        .collect::<Vec<_>>();
    let wedges = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Wedge {
                inner,
                outer,
                from,
                to,
                style,
                ..
            } => {
                near(*inner, 0.);
                near(from - to, 45.);
                Some((*outer, style.fill, *from))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let swatches = fig.items[1..]
        .iter()
        .filter_map(|item| match item {
            Item::Rect { style, .. } => Some(style.fill),
            _ => None,
        })
        .collect::<Vec<_>>();
    let counts = [741, 9194, 13065, 12258, 8171, 5066, 3655, 1790];
    let grades = ["I1", "SI2", "SI1", "VS2", "VS1", "VVS2", "VVS1", "IF"];
    assert_eq!(counts.iter().sum::<i32>(), 53940);
    assert_eq!((bars.len(), wedges.len(), swatches.len()), (8, 8, 8));
    for (i, n) in counts.into_iter().enumerate() {
        near(bars[i].0, 266. * n as f32 / 14000.);
        near(wedges[i].0, n as f32 / 100.);
        near(wedges[i].2, 90. - 45. * i as f32);
        assert_eq!(bars[i].1, wedges[i].1);
        assert_eq!(swatches[i], bars[i].1);
        let label = format!("{}   {n}", grades[i]);
        assert!(fig.items.iter().any(|item| matches!(
            item, Item::Text { text, .. } if text == &label
        )));
    }
}

#[test]
fn anscombe_preserves_the_outlier_and_the_repeated_abscissas() {
    let fig = from_table("anscombe", "panels/anscombe");
    let dots = circles(&fig);
    assert_eq!(dots.len(), 44);
    let x = |a: f32| 62. + 339. * (a - 3.) / 17.;
    let y = |b: f32| 75. + 16. * (b - 2.);
    near(dots[9].0.y, y(4.82) + 256.);
    near(dots[24].0.x, x(13.));
    near(dots[24].0.y, y(12.74));
    assert_eq!(
        dots[33..]
            .iter()
            .filter(|(p, _)| (p.x - x(8.) - 384.).abs() < 0.001)
            .count(),
        10
    );
    let fits = paths(&fig, 2)
        .into_iter()
        .filter(|p| p[0].x < p[1].x && p[0].y < p[1].y)
        .collect::<Vec<_>>();
    assert_eq!(fits.len(), 4);
    for (i, (left, right)) in [
        (4.500364, 12.501818),
        (4.500909, 12.500909),
        (4.501636, 12.497273),
        (4.501455, 12.5),
    ]
    .into_iter()
    .enumerate()
    {
        let dy = if i < 2 { 256. } else { 0. };
        near(fits[i][0].y, y(left) + dy);
        near(fits[i][1].y, y(right) + dy);
    }
}

#[test]
fn barley_uses_one_key_for_six_sites_with_identical_variety_positions() {
    let fig = from_table("barley-sites", "line/barley");
    for name in ["1931", "1932", "Morris", "Trebi"] {
        let n = fig
            .items
            .iter()
            .filter(|item| matches!(item,Item::Text{text,..} if text==name))
            .count();
        assert_eq!(n, if name == "Trebi" { 2 } else { 1 }, "{name}");
    }
    // The final two circles are the year key. Morris is the third panel.
    let dots = circles(&fig);
    assert_eq!(dots.len(), 122);
    for (i, site) in dots[..120].as_chunks::<20>().0.iter().enumerate() {
        let mut delta = 0.;
        for (&(a, r1), &(b, r2)) in site[..10].iter().zip(&site[10..]) {
            near(a.y, b.y);
            assert_eq!((r1, r2), (dots[120].1, dots[121].1));
            if i == 2 {
                assert!(b.x > a.x);
            }
            delta += b.x - a.x;
        }
        assert_eq!(delta > 0., i == 2);
    }
}
