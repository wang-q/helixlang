use super::*;

fn check_sample(tsv: &str, n: usize) {
    let fig = compile_with(&example("peak-sample"), &data("quotes", tsv)).unwrap();
    let observed = lines(&fig, 3)[0];
    let rows = tsv
        .lines()
        .skip(1)
        .map(|r| {
            let (day, rest) = r.split_once('\t').unwrap();
            (
                day.parse::<f32>().unwrap(),
                rest.rsplit('\t').next().unwrap().parse::<f32>().unwrap(),
            )
        })
        .collect::<Vec<_>>();
    let chunks = rows.chunks((rows.len() / 200).max(1));
    assert_eq!(chunks.len(), n);
    assert_eq!(observed.len(), n);
    for (&p, block) in observed.iter().zip(chunks) {
        let &(day, price) = block
            .iter()
            .reduce(|a, b| if a.1 >= b.1 { a } else { b })
            .unwrap();
        point(p, 0.4 * day, 0.4 * price);
    }
}

#[test]
fn consecutive_maxima_keep_the_first_tie_and_the_last_partial_block() {
    check_sample(&tsv("quotes"), 214);
    let fig = plot("peak-sample", "quotes");
    let run = lines(&fig, 3)[0];
    point(run[0], 1.2, 99.92 * 0.4);
    point(run[213], 1833. * 0.4, 583.98 * 0.4);
    for (n, want) in [
        (199, 199),
        (200, 200),
        (201, 201),
        (399, 399),
        (400, 200),
        (401, 201),
    ] {
        let mut tsv = String::from("day\tclose\n");
        for i in 0..n {
            tsv.push_str(&format!("{i}\t7\n"));
        }
        check_sample(&tsv, want);
    }
}

#[test]
fn price_ratios_use_each_groups_own_start_and_a_common_log_scale() {
    let source = example("normalized");
    let rows = tsv("indices");
    let fig = plot("normalized", "indices");
    let traces = lines(&fig, 3);
    assert_eq!(traces.len(), 5);
    let mut input = rows.lines().skip(1);
    for run in traces {
        assert_eq!(run.len(), 1260);
        let mut first = None;
        for &p in run {
            let mut fields = input.next().unwrap().split('\t');
            fields.next().unwrap();
            let day = fields.next().unwrap().parse::<f64>().unwrap();
            let price = fields.next().unwrap().parse::<f64>().unwrap();
            let base = first.get_or_insert(price);
            point(
                p,
                (day * 0.4) as f32,
                (100. + 100. * (price / *base).log2()) as f32,
            );
        }
    }
    let mut ys = labels(&fig)
        .filter(|(s, _)| {
            ["AAPL", "AMZN", "GOOG", "IBM", "MSFT"]
                .iter()
                .any(|symbol| s.starts_with(symbol))
        })
        .map(|(_, p)| p.y)
        .collect::<Vec<_>>();
    ys.sort_by(f32::total_cmp);
    assert_eq!(ys.len(), 5);
    assert!(ys.windows(2).all(|p| p[1] - p[0] >= 20.));
    let small = "symbol\tday\tclose\nMSFT\t2\t40\nAAPL\t0\t4\nMSFT\t0\t10\nAAPL\t1\t2\nMSFT\t1\t20\nAAPL\t2\t8\n";
    let small_fig = compile_with(&source, &data("indices", small)).unwrap();
    let runs = lines(&small_fig, 3);
    assert_eq!(runs.len(), 2);
    for run in &runs {
        point(run[0], 0., 100.);
    }
    for (y, z) in [(0., 200.), (200., 300.)] {
        assert!(runs.iter().any(|run| run[1].y == y && run[2].y == z));
    }
    let singleton = "symbol\tday\tclose\nAAPL\t3\t4\n";
    let one = compile_with(&source, &data("indices", singleton)).unwrap();
    let center = one
        .items
        .iter()
        .find_map(|it| match it {
            Item::Circle { center, .. } => Some(*center),
            _ => None,
        })
        .unwrap();
    point(center, 1.2, 100.);
    assert!(one.items.iter().any(|it| matches!(
        it, Item::Line { pts, style, .. } if style.dash.is_some() && pts[0] == center
    )));
}

#[test]
fn nonpositive_prices_are_rejected_before_taking_logarithms() {
    let source = example("normalized");
    for prices in [[0, 10, 2], [-3, 2, 1], [1, -1, 20], [2, 6, 0]] {
        let mut rows = "symbol\tday\tclose\n".to_owned();
        for (i, price) in prices.iter().enumerate() {
            rows.push_str(&format!("AAPL\t{i}\t{price}\n"));
        }
        let errors = compile_with(&source, &data("indices", &rows)).unwrap_err();
        let index = prices.iter().position(|v| *v <= 0).unwrap() + 1;
        assert!(
            errors.iter().any(|e| {
                e.msg.contains("positive_price")
                    && e.msg.contains(&format!("item {index}"))
            }),
            "{errors:?}"
        );
    }
}

#[test]
fn means_come_from_each_symbols_actual_months_and_labels_do_not_move_points() {
    let fig = plot("annual-mean", "stocks");
    let runs = lines(&fig, 3);
    assert_eq!(
        runs.iter().map(|p| p.len()).collect::<Vec<_>>(),
        [11, 11, 11, 7, 11]
    );
    let mut sums = std::collections::BTreeMap::<(usize, i32), (f64, usize)>::new();
    for row in tsv("stocks").lines().skip(1) {
        let mut fields = row.split('\t');
        let symbol = fields.next().unwrap();
        let i = ["MSFT", "AMZN", "IBM", "GOOG", "AAPL"]
            .iter()
            .position(|s| *s == symbol)
            .unwrap();
        let year = fields.next().unwrap().parse::<i32>().unwrap() / 12;
        let v = fields.next().unwrap().parse::<f64>().unwrap();
        let (sum, n) = sums.entry((i, year)).or_default();
        *sum += v;
        *n += 1;
    }
    assert_eq!(sums[&(3, 4)].1, 5);
    assert_eq!(sums[&(3, 10)].1, 3);
    let mut columns = std::collections::BTreeMap::<i32, Vec<f32>>::new();
    let prices = labels(&fig)
        .filter(|(s, _)| s.contains('.') && s.parse::<f64>().is_ok())
        .collect::<Vec<_>>();
    assert_eq!(prices.len(), 51);
    for ((i, y), (sum, n)) in sums {
        let mean = sum / n as f64;
        let x = 82. * y as f32;
        let p = runs[i][if i == 3 { y as usize - 4 } else { y as usize }];
        point(p, x, 0.8 * mean as f32);
        let label = prices
            .iter()
            .find(|(s, p)| {
                (p.x - x - 12.).abs() < 0.001
                    && (s.parse::<f64>().unwrap() - mean).abs() <= 0.05001
            })
            .unwrap();
        columns.entry(y).or_default().push(label.1.y);
    }
    for positions in columns.values_mut() {
        positions.sort_by(f32::total_cmp);
        assert!(
            positions.windows(2).all(|w| w[1] - w[0] >= 19.9),
            "{positions:?}"
        );
    }
    let short =
        "symbol\tmonth\tprice\nMSFT\t0\t12\nGOOG\t1\t601\nMSFT\t5\t4\nGOOG\t6\t399\n";
    let other = compile_with(&example("annual-mean"), &data("stocks", short)).unwrap();
    assert!(labels(&other).any(|(s, _)| s == "8.0"));
    assert!(labels(&other).any(|(s, _)| s == "500.0"));
}

#[test]
fn slope_endpoints_keep_ties_while_labels_move_independently() {
    let fig = plot("slope", "receipts");
    let segments = lines(&fig, 2)
        .into_iter()
        .filter(|s| s[0].x == 0. && s[1].x == 380.)
        .collect::<Vec<_>>();
    assert_eq!(segments.len(), 15);
    let tied = segments
        .iter()
        .filter(|s| (s[0].y - 212.8).abs() < 0.001)
        .collect::<Vec<_>>();
    assert_eq!(tied.len(), 2);
    for end in [43.2, 35.8] {
        assert!(
            tied.iter()
                .any(|s| (s[1].y - (end - 20.) * 14.).abs() < 0.001)
        );
    }
    for left in [true, false] {
        let mut positions = labels(&fig)
            .filter(|(s, p)| s.contains(' ') && if left { p.x < 0. } else { p.x > 380. })
            .map(|(_, p)| p.y)
            .collect::<Vec<_>>();
        assert_eq!(positions.len(), 15);
        positions.sort_by(f32::total_cmp);
        assert!(positions.windows(2).all(|w| w[1] - w[0] >= 21. - 0.001));
    }
    let input = tsv("receipts");
    let rows = input
        .split_once('\n')
        .unwrap()
        .1
        .lines()
        .rev()
        .collect::<Vec<_>>()
        .join("\n");
    let swapped = format!("year\tcountry\treceipts\n{rows}\n");
    let other = compile_with(&example("slope"), &data("receipts", &swapped)).unwrap();
    let asc = lines(&other, 2);
    assert!(segments.iter().all(|s| asc.contains(s)));
    let bad = input.replacen("1970", "1979", 1);
    assert!(compile_with(&example("slope"), &data("receipts", &bad)).is_err());
}
