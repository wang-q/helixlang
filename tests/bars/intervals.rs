use super::*;

#[test]
fn waterfall_uses_the_previous_end_and_starts_the_total_at_zero() {
    let source = example("charts/bar", "monthly-profit");
    let fig = compile(&source).unwrap();
    let v = rects(&fig);
    let ends: [i32; 13] = [
        0, 387264, 1159360, 1797435, 1586049, 1447914, 1180676, 1612082, 1975100,
        1750462, 1450595, 2057960, 3164946,
    ];
    assert_eq!(v.len(), 13);
    for (i, pair) in ends.windows(2).enumerate() {
        let x = 10. + 64. * i as f32;
        let y0 = pair[0].min(pair[1]) as f32 / 10000.;
        let y1 = pair[0].max(pair[1]) as f32 / 10000.;
        corners(v[i], x, y0, x + 44., y1);
        if i < 11 {
            let y = pair[1] as f32 / 10000.;
            assert!(fig.items.iter().any(|item| {
                matches!(item, Item::Line { pts, .. }
                    if pts.len() == 2 && pts[0].x == x + 44. && pts[1].x == x + 64.
                        && (pts[0].y - y).abs() < 0.001 && pts[0].y == pts[1].y)
            }));
        }
    }
    corners(v[12], 778., 0., 822., 316.4946);
    let sample = data(
        "waterfall",
        "month\tprofit\nJan\t-250000\nFeb\t250000\nMar\t0\n",
    );
    let fig = compile_with(after_table(&source, "waterfall"), &sample).unwrap();
    let v = rects(&fig);
    assert_eq!(v.len(), 2);
    corners(v[0], 10., -25., 54., 0.);
    corners(v[1], 74., -25., 118., 0.);
    assert!(texts(&fig).contains(&"Mar") && texts(&fig).contains(&"Total"));
    let paints = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect { style, .. } => style.fill,
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_ne!(paints[1], paints[2]);
}

#[test]
fn microsecond_intervals_share_a_task_without_losing_gaps_or_overlaps() {
    let source = example("charts/bar", "task-spans");
    let fig = compile(&source).unwrap();
    let v = rects(&fig);
    assert_eq!(v.len(), 2);
    corners(v[0], 12.3, 6., 67.8, 26.);
    corners(v[1], 112.3, 6., 267.8, 26.);
    close(v[1].0.x - v[0].1.x, 44.5);
    let drawing = after_table(&source, "tasks");
    let draw = |s: &str| {
        let tsv = format!(
            "task\tstart\tend\tstatus\nA\t50\t600\t0\nA\t{s}\t1\nB\t250\t250\t0\n"
        );
        compile_with(drawing, &data("tasks", &tsv))
    };
    for start in [500, 600] {
        let fig = draw(&format!("{start}\t1100")).unwrap();
        let v = rects(&fig);
        assert_eq!(v.len(), 2);
        assert!(texts(&fig).contains(&"B"));
        corners(v[0], 5., 38., 60., 58.);
        corners(v[1], start as f32 / 10., 38., 110., 58.);
    }
    for bad in ["301\t300", "-1\t100", "100\t3001"] {
        let ds = draw(bad).unwrap_err();
        assert!(ds.iter().any(|d| d.msg.contains("A #2")), "{ds:?}");
    }
}

#[test]
fn both_date_axes_use_the_same_mapping() {
    let fig = topic("bar/history", "eras");
    let v = rects(&fig);
    assert_eq!(v.len(), 51);
    assert_eq!(
        &texts(&fig)[..7],
        &[
            "Middle East",
            "South Asia",
            "East Asia",
            "Europe (and colonial offshoots)",
            "Sub-Saharan Africa",
            "pre-colonial Americas",
            "the Steppe",
        ]
    );
    let tsv = doc("charts/bar/history.tsv");
    let mut rows: Vec<_> = tsv
        .lines()
        .skip(1)
        .map(|line| {
            let fields = line.split('\t').collect::<Vec<_>>();
            (
                fields[0],
                fields[1].parse::<i32>().unwrap(),
                fields[2].parse::<i32>().unwrap(),
            )
        })
        .collect();
    rows.sort_by_key(|r| r.1);
    let x = |year: i32| 900. * (year + 3500) as f32 / 5518.;
    for (i, (name, start, end)) in rows.iter().enumerate() {
        let y = 1010. - 20. * i as f32;
        corners(v[i], x(*start), y - 7., x(*end), y + 7.);
        assert!(text_positions(&fig, name).any(|p| {
            (p.y - y).abs() < 6. && (p.x <= x(*start) - 4.99 || p.x >= x(*end) + 4.99)
        }));
    }
    let zeros = text_positions(&fig, "0").collect::<Vec<_>>();
    assert_eq!(zeros.len(), 2);
    for p in zeros {
        close(p.x, x(0));
    }
    let src = example("charts/bar", "eras")
        .replace("range(-3500,2001,step=500)", "range(-3000,2001,step=1000)");
    assert_ne!(src, example("charts/bar", "eras"));
    let sparser = compile_with(&src, &data("history", &tsv)).unwrap();
    assert_eq!(rects(&sparser), v);
    assert!(texts(&sparser).len() < texts(&fig).len());
    let test = |end| {
        format!(
            "civilization\tstart\tend\tregion\nShort\t-300\t{end}\tEast Asia\nNext\t-100\t500\tSouth Asia\n"
        )
    };
    let fig = redraw("bar/history", "eras", &test(-300));
    assert_eq!(rects(&fig).len(), 1);
    assert!(texts(&fig).contains(&"Short"));
    corners(rects(&fig)[0], x(-100), 3., x(500), 17.);
    reject("bar/history", "eras", &test(2019), "Short");
    reject("bar/history", "eras", &test(-301), "Short");
}
