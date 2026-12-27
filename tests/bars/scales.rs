use super::*;

#[test]
fn a_height_floor_is_explicit_and_does_not_change_the_input() {
    let real = topic("bar/sales", "actual-sales");
    let altered = topic("bar/sales", "minimum-sales");
    let raw = bars(&real, 500.);
    let shown = bars(&altered, 500.);
    assert_eq!(raw.len(), 4);
    assert_eq!(shown[1..], raw);
    corners(shown[0], 10., 0., 90., 50.);
    for (i, v) in [115., 120., 350., 150.].into_iter().enumerate() {
        close(raw[i].1.y, v);
    }
    assert!(texts(&altered).contains(&"0"));
    let tsv = doc("topics/bar/sales.tsv").replace("Strategy\t115", "Strategy\t1");
    let ordinary = redraw("bar/sales", "actual-sales", &tsv);
    let floor = redraw("bar/sales", "minimum-sales", &tsv);
    close(bars(&ordinary, 500.)[0].1.y, 1.);
    close(bars(&floor, 500.)[1].1.y, 50.);
    assert!(texts(&floor).contains(&"1"));
    for slug in ["actual-sales", "minimum-sales"] {
        reject(
            "bar/sales",
            slug,
            &tsv.replace("Sports\t0", "Sports\t-1"),
            "Sports",
        );
    }
}

#[test]
fn log_lengths_measure_ratios_above_the_labeled_positive_origin() {
    let fig = topic("bar/letters", "log-letters");
    let v = rects(&fig);
    assert_eq!(v.len(), 26);
    for (i, n) in [(4, 0.12702_f64), (25, 0.00074)] {
        close(v[i].1.y, (50. * (n / 1e-6).log10()) as f32);
    }
    for k in -6..0 {
        assert!(texts(&fig).contains(&format!("1e{k}").as_str()));
    }
    assert!(!texts(&fig).contains(&"0"));
    let tsv = "letter\tfrequency\nA\t0.000001\nB\t0.00001\nC\t0.0001\n";
    let sample = redraw("bar/letters", "log-letters", tsv);
    assert!(texts(&sample).contains(&"A"));
    let v = rects(&sample);
    assert_eq!(v.len(), 2);
    close(v[0].1.y, 50.);
    close(v[1].1.y, 100.);
    for bad in ["0", "-0.1", "0.0000002", "1.01"] {
        reject(
            "bar/letters",
            "log-letters",
            &tsv.replace("0.00001", bad),
            "B",
        );
    }
    let src = example("topics/bar", "log-letters");
    for key in ["lower", "start"] {
        let changed = src.replace(&format!("1e-6 as @{key}"), &format!("0 as @{key}"));
        let ds = compile_with(&changed, &data("letters", tsv)).unwrap_err();
        assert!(ds.iter().any(|d| d.msg.contains("log")), "{ds:?}");
    }
}

const BANDS: [(i32, i32); 3] = [(0, 6000), (100000, 105000), (4100000, 4130000)];

#[test]
fn clip_each_weekday_value_to_each_retained_band() {
    let fig = topic("bar/week", "broken-week");
    let v = rects(&fig);
    assert_eq!(v.len(), 49);
    let plain = topic("bar/week", "full-week");
    let raw = bars(&plain, 700.);
    assert_eq!(raw.len(), 28);
    let mut next = 0;
    let tsv = doc("topics/bar/week.tsv");
    for (i, line) in tsv.lines().skip(1).enumerate() {
        for (j, n) in line.split('\t').skip(1).enumerate() {
            let n = n.parse::<i32>().unwrap();
            let left = 100. * i as f32 + 10. + 20. * j as f32;
            corners(
                raw[7 * j + i],
                left,
                0.,
                left + 20.,
                600. * n as f32 / 4_130_000.,
            );
            let mut start = 0.;
            for (lo, hi) in BANDS {
                if n > lo {
                    let stop = start + 564. * (n.min(hi) - lo) as f32 / 41000.;
                    corners(v[next], left, start, left + 20., stop);
                    next += 1;
                }
                start += 564. * (hi - lo) as f32 / 41000. + 18.;
            }
        }
        if i == 0 {
            assert_eq!(next, 7);
        }
    }
    assert_eq!(next, 49);
    // One pair of short slashes per omission on the axis and per crossing.
    let slashes = fig
        .items
        .iter()
        .filter(|item| {
            matches!(item, Item::Line { pts, .. }
            if pts.len() == 2 && pts[0].x != pts[1].x && pts[0].y != pts[1].y)
        })
        .count();
    assert_eq!(slashes, 2 * (2 + 3 * 7));
    for v in ["6000", "100000", "105000", "4100000", "4130000"] {
        assert!(texts(&fig).contains(&v));
    }
}

#[test]
fn break_boundaries_are_valid_and_gap_endpoints_are_not_silently_moved() {
    let name = "broken-week";
    let tsv = doc("topics/bar/week.tsv");
    for (n, parts) in [
        (0, 0),
        (6000, 1),
        (100000, 1),
        (105000, 2),
        (4100000, 2),
        (4130000, 3),
    ] {
        let fig = redraw("bar/week", name, &tsv.replacen("1800", &n.to_string(), 1));
        assert_eq!(rects(&fig).len(), 48 + parts);
    }
    for n in [-1, 6001, 99999, 105001, 4099999, 4130001] {
        reject(
            "bar/week",
            name,
            &tsv.replacen("1800", &n.to_string(), 1),
            "Mon sports",
        );
    }
    let src = example("topics/bar", name);
    for (a, b) in [
        ("6000,100000", "100000,6000"),
        ("105000,4100000", "95000,4100000"),
        ("0.03 as @gap", "0.5 as @gap"),
        ("0.03 as @gap", "-0.01 as @gap"),
    ] {
        let invalid = src.replace(a, b);
        let ds = compile_with(&invalid, &data("week", &tsv)).unwrap_err();
        assert!(ds.iter().any(|d| d.msg.contains("break")), "{ds:?}");
    }
}
