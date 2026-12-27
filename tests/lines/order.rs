use super::*;

#[test]
fn changes_of_direction_belong_to_the_row_order() {
    let fig = compile(&example("order")).unwrap();
    let runs = lines(&fig, 3);
    assert_eq!(runs.len(), 3);
    for (run, offset, xy) in [
        (runs[0], 0., &[(0, 1), (2, 3), (1, 4), (3, 0)][..]),
        (runs[1], 300., &[(0, 1), (1, 4), (2, 3), (3, 0)][..]),
        (
            runs[2],
            600.,
            &[(0, 1), (1, 1), (1, 4), (2, 4), (2, 3), (3, 3), (3, 0)][..],
        ),
    ] {
        assert_eq!(run.len(), xy.len());
        for (&p, &(x, y)) in run.iter().zip(xy) {
            point(p, offset + 70. * x as f32, 38. * y as f32);
        }
    }
    assert_eq!(
        fig.items
            .iter()
            .filter(|it| matches!(it, Item::Circle { .. }))
            .count(),
        12
    );
}

#[test]
fn annual_label_and_open_mark_share_the_line_vertex() {
    let fig = compile(&example("annual-values")).unwrap();
    let runs = lines(&fig, 3);
    let dots = fig
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Circle { center, .. } => Some(*center),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].len(), 9);
    assert_eq!(dots, runs[0]);
    for (i, v) in [3., 4., 3.5, 5., 4.9, 6., 7., 9., 13.]
        .into_iter()
        .enumerate()
    {
        let x = 30. + 60. * i as f32;
        point(dots[i], x, 20. * v);
        assert!(labels(&fig).any(|(s, p)| s.parse::<f32>() == Ok(v)
            && (p.x - x).abs() < 0.001
            && (p.y + 0.4 * 12. - 20. * v - 14.).abs() < 0.001));
    }
}

#[test]
fn repeated_dates_stay_in_the_price_series() {
    let fig = plot("daily-close", "quotes");
    let runs = lines(&fig, 3);
    assert_eq!(runs.len(), 1);
    let line = runs[0];
    assert_eq!(line.len(), 1280);
    assert_eq!(line.windows(2).filter(|w| w[0].x == w[1].x).count(), 35);
    for (i, d, v) in [
        (0, 0., 93.24),
        (11, 16., 106.88),
        (12, 16., 107.34),
        (1279, 1835., 582.13),
    ] {
        point(line[i], 0.4 * d, 0.4 * v);
    }
}

#[test]
fn same_ink_is_not_a_series_identifier() {
    let fig = plot("districts", "jobs");
    let runs = lines(&fig, 3);
    assert_eq!(runs.len(), 45);
    let input = tsv("jobs");
    let mut rows = input.lines().skip(1);
    for run in runs {
        assert_eq!(run.len(), 166);
        for (month, &p) in run.iter().enumerate() {
            let row = rows.next().unwrap();
            let rate = row.rsplit_once('\t').unwrap().1.parse::<f32>().unwrap();
            point(p, month as f32 * 4., rate * 15.);
        }
    }
    assert!(rows.next().is_none());
    let source = example("districts");
    let rows = "area\tt\tpct\nB\t1\t3\nA\t0\t1\nB\t1\t4\nA\t1\t2\nA\t2\t4\nB\t2\t5\n";
    let small = compile_with(&source, &data("jobs", rows)).unwrap();
    let runs = lines(&small, 3);
    assert_eq!(runs.len(), 2);
    point(runs[0][0], 4., 45.);
    point(runs[0][1], 4., 60.);
    point(runs[1][0], 0., 15.);
    assert!(
        compile_with(&source, &data("jobs", &rows.replace("pct", "other"))).is_err()
    );
}
