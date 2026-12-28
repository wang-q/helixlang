use super::*;

#[test]
fn weighting_slots_and_weighting_marks_are_different_layouts() {
    let weights: [i64; 18] = [
        335504, 277339, 421611, 462057, 2228857, 702641, 215615, 3144050, 349344,
        275567, 1672438, 2366911, 1113851, 175887, 184933, 176564, 424269, 169578,
    ];
    let values = [
        50.2, 42., 39.2, 38., 35.6, 34.3, 33.2, 33., 32.7, 30.4, 27.8, 26.7, 21.3, 14.2,
        13.7, 10.2, 8.6, 5.5,
    ];
    let slots = rects(&topic("bar/gdp", "weighted-slots"));
    let marks = rects(&topic("bar/gdp", "weighted-bars"));
    assert_eq!((slots.len(), marks.len()), (18, 18));
    let mut sum = 0;
    for (i, w) in weights.iter().enumerate() {
        let left = 1080. * sum as f64 / 14_697_016.;
        sum += w;
        let right = 1080. * sum as f64 / 14_697_016.;
        let mid = 30. + 60. * i as f32;
        let half = 5. + 25. * (w - 169578) as f32 / (3144050. - 169578.);
        corners(slots[i], left as f32, 0., right as f32, 5. * values[i]);
        corners(marks[i], mid - half, 0., mid + half, 5. * values[i]);
        if i > 0 {
            close(slots[i - 1].1.x, slots[i].0.x);
            assert!(marks[i - 1].1.x <= marks[i].0.x);
        }
    }
    let sample = "code\tvalue\tgdp\nA\t10\t1\nB\t20\t2\nC\t30\t3\n";
    let slots = rects(&redraw("bar/gdp", "weighted-slots", sample));
    let marks = rects(&redraw("bar/gdp", "weighted-bars", sample));
    for (i, (a, b)) in [(0., 50.), (50., 150.), (150., 300.)]
        .into_iter()
        .enumerate()
    {
        corners(slots[i], a, 0., b, (i + 1) as f32 * 50.);
        close((marks[i].0.x + marks[i].1.x) / 2., 50. + i as f32 * 100.);
        close(marks[i].1.x - marks[i].0.x, 10. + 25. * i as f32);
    }
    let equal = redraw(
        "bar/gdp",
        "weighted-bars",
        "code\tvalue\tgdp\nA\t10\t1\nB\t20\t1\n",
    );
    for (a, b) in rects(&equal) {
        close(b.x - a.x, 35.);
    }
    for slug in ["weighted-slots", "weighted-bars"] {
        for bad in ["B\t20\t0", "B\t20\t-3", "B\t61\t2"] {
            reject("bar/gdp", slug, &sample.replace("B\t20\t2", bad), "B");
        }
    }
}

#[test]
fn each_cell_area_measures_its_fraction_of_all_four_markets() {
    let fig = topic("bar/markets", "market-area");
    let v = rects(&fig);
    assert_eq!(v.len(), 16);
    let counts = [
        3840, 1920, 960, 400, 1600, 1440, 960, 400, 640, 960, 640, 400, 320, 480, 640,
        400,
    ];
    let names = [
        "Auburn, AL",
        "Birmingham, AL",
        "Gainesville, FL",
        "Durham, NC",
    ];
    let mut left = 0.;
    let mut area = 0.;
    for (i, col) in counts.as_chunks::<4>().0.iter().enumerate() {
        let total = col.iter().sum::<i32>() as f32;
        let right = left + 800. * total / 16000.;
        let center = (left + right) / 2.;
        assert!(
            text_positions(&fig, names[i])
                .any(|p| p.y > 320. && (p.x - center).abs() < 0.001)
        );
        let mut bottom = 0.;
        for (j, &n) in col.iter().enumerate() {
            let top = bottom + 320. * n as f32 / total;
            let cell = v[i * 4 + j];
            corners(cell, left, bottom, right, top);
            let fraction = (cell.1.x - cell.0.x) * (cell.1.y - cell.0.y) / (800. * 320.);
            assert!((fraction - n as f32 / 16000.).abs() < 1e-6);
            area += fraction;
            bottom = top;
        }
        close(bottom, 320.);
        left = right;
    }
    close(left, 800.);
    close(area, 1.);
    let tsv = doc("charts/bar/markets.tsv");
    let fig = redraw("bar/markets", "market-area", &tsv.replace("3840", "0"));
    assert_eq!(rects(&fig).len(), 15);
    let empty = tsv
        .lines()
        .map(|s| {
            if s.starts_with("Auburn") {
                format!("{}\t0", s.rsplit_once('\t').unwrap().0)
            } else {
                s.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    for bad in [
        empty,
        tsv.replace("3840", "-1"),
        tsv.replacen("Almond lovers", "Berry buyers", 1),
    ] {
        reject("bar/markets", "market-area", &bad, "Auburn");
    }
}

#[test]
fn widening_the_window_preserves_its_shares_but_changes_its_area() {
    let fig = topic("groups/groups", "window-area");
    let slots = bars(&fig, 400.);
    let equal = bars(&topic("groups/groups", "window-shares"), 400.);
    assert_eq!((slots.len(), equal.len()), (10, 10));
    let mut left = 0.;
    for (i, (a, b)) in [(659, 672), (723, 688), (655, 673), (497, 605), (628, 875)]
        .into_iter()
        .enumerate()
    {
        let right = left + 400. * (a + b) as f32 / 6675.;
        let seam = 160. * a as f32 / (a + b) as f32;
        corners(slots[i], left, 0., right, seam);
        corners(slots[i + 5], left, seam, right, 160.);
        let label = (3750 + 100 * i).to_string();
        close(
            text_positions(&fig, &label).next().unwrap().x,
            (left + right) / 2.,
        );
        close(equal[i].1.y, seam);
        close(equal[i].1.x - equal[i].0.x, 64.);
        left = right;
    }
    close(left, 400.);
    let tsv = doc("topics/groups/groups.tsv").replace("659\t672", "0\t0");
    for slug in ["window-area", "window-shares"] {
        reject("groups/groups", slug, &tsv, "3750");
    }
}
