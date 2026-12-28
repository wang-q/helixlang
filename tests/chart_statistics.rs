//! Check the statistical examples against independent counts and coordinates.
use helixlang::{Figure, Item, P, Vars, bounds_of, compile, compile_with, svg, table};

fn example(heading: &str) -> &'static str {
    block(include_str!("../docs/spec/chart.md"), heading)
}

fn block(doc: &'static str, heading: &str) -> &'static str {
    doc.split_once(heading)
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0
}

fn bars(fig: &Figure) -> Vec<(P, P)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Line {
                pts, closed: true, ..
            } => Some((pts[0], pts[2])),
            _ => None,
        })
        .collect()
}

fn dots(fig: &Figure) -> Vec<P> {
    marker_centers(&fig.items, &fig.font)
}

fn marker_centers(items: &[Item], font: &helixlang::Font) -> Vec<P> {
    items
        .iter()
        .filter(|i| matches!(i, Item::Path { .. }))
        .map(|i| {
            let b = bounds_of(std::slice::from_ref(i), font).unwrap();
            P::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5)
        })
        .collect()
}

fn check(p: P, x: f32, y: f32) {
    assert!(
        (p.x - x).abs() < 0.001 && (p.y - y).abs() < 0.001,
        "{p:?} vs ({x},{y})"
    );
}

#[test]
fn missing_window_leaves_the_same_gap_in_the_curve_and_the_strip() {
    let src = block(
        include_str!("../docs/topics/windows.md"),
        "## 折线与色条对齐",
    );
    let data =
        include_str!("../docs/topics/windows/windows.tsv").replace("44\t18\n", "");
    let vars = Vars::from([("windows".into(), table::read(&data).unwrap().rows)]);
    let fig = compile_with(src, &vars).unwrap();
    let runs: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line {
                pts, closed: false, ..
            } if pts.len() == 11 => Some(pts),
            _ => None,
        })
        .collect();
    assert_eq!(runs.len(), 2);
    let cells = bars(&fig);
    assert_eq!(cells.len(), 22);
    for (p, (a, b)) in runs.iter().flat_map(|r| r.iter()).zip(&cells) {
        assert!((p.x - (a.x + b.x) / 2.).abs() < 0.001);
    }
    let width = cells[0].1.x - cells[0].0.x;
    assert!((cells[11].0.x - cells[10].1.x - width).abs() < 0.001);
}

#[test]
fn one_table_keeps_zero_bins_and_cumulative_totals() {
    fn staircase(fig: &Figure) -> &[P] {
        fig.items
            .iter()
            .find_map(|item| match item {
                Item::Line { pts, .. } if pts.len() == 31 => Some(pts.as_slice()),
                _ => None,
            })
            .expect("15 pairs of endpoints and the origin")
    }

    let study = include_str!("../docs/topics/groups.md");
    let rows = table::read(include_str!("../docs/topics/groups/histogram.tsv"))
        .unwrap()
        .rows;
    let vars = Vars::from([("histogram".into(), rows)]);
    let fig = compile_with(block(study, "### 同一张箱表换三种画法"), &vars).unwrap();
    let shares = compile_with(block(study, "### 两幅图共用横轴"), &vars).unwrap();
    let counts = [
        0, 32, 345, 282, 679, 843, 735, 317, 272, 808, 1114, 722, 423, 90, 13,
    ];
    let bins = bars(&fig);
    let centers = dots(&fig);
    assert_eq!(bins.len(), 14);
    assert_eq!(centers.len(), 15);
    let steps = staircase(&fig);
    let percentages = staircase(&shares);
    check(steps[0], 0., -180.);
    check(percentages[0], 62., 56.);
    let mut visible = bins.iter();
    let mut sum = 0;
    for (i, count) in counts.into_iter().enumerate() {
        let right = (i + 1) as f32 * 30.;
        let height = count as f32 / 10.;
        check(centers[i], right - 15., height);
        if count > 0 {
            let (a, b) = visible.next().unwrap();
            check(*a, right - 30., 0.);
            check(*b, right, height);
        }
        for (vertex, n) in [(2 * i + 1, sum), (2 * i + 2, sum + count)] {
            check(steps[vertex], right, -180. + n as f32 * 0.015);
            check(
                percentages[vertex],
                right + 62.,
                56. + 94. * n as f32 / 6675.,
            );
        }
        sum += count;
    }
    assert_eq!(sum, 6675);
}

#[test]
fn unequal_widths_encode_count_by_area_and_leave_a_gap() {
    let src = example("### 用面积表示频数");
    let rects = bars(&compile(src).unwrap());
    assert_eq!(rects.len(), 3);
    for ((a, b), (left, right, height)) in
        rects
            .into_iter()
            .zip([(0., 40., 120.), (40., 120., 40.), (160., 240., 20.)])
    {
        check(a, left, 0.);
        check(b, right, height);
    }
    assert!(compile(&src.replace("[1,3,6]", "[1,5,6]")).is_err());
}

#[test]
fn means_use_original_units_on_the_log_axis() {
    let src = example("### 均值的计算顺序");
    let fig = compile(src).unwrap();
    for (name, value) in [("raw", 50.5), ("logged", 1.), ("geometric", 10.)] {
        assert_eq!(fig.number(name), Some(value));
    }
    let points = dots(&fig);
    assert_eq!(points.len(), 4);
    check(points[0], 100., 60. * 50.5_f32.log10());
    check(points[2], 100., 60.);
    let labels: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { text, pos, .. } if pos.x > 200. => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(labels, ["Arithmetic", "Geometric"]);
    let wrong = compile(&src.replace("y=[@geometric]", "y=[@logged]")).unwrap();
    check(dots(&wrong)[2], 100., 0.);
}

#[test]
fn filtering_observations_and_limiting_the_axis_have_distinct_effects() {
    let src = example("### 只画一部分观测时用哪些行求均值");
    let fig = compile(src).unwrap();
    let samples: Vec<_> = dots(&fig).into_iter().filter(|p| p.x <= 180.).collect();
    assert_eq!(samples.len(), 4);
    for (p, value) in samples.into_iter().zip([1., 4., 35., 2.5]) {
        check(p, 90., 6. * value);
    }
    for invalid in [
        src.replace("map(@shown,z => 1),y=@shown", "map(@raw,z => 1),y=@raw"),
        src.replace("60 as @top", "30 as @top"),
    ] {
        let errors = compile(&invalid).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| e.msg.contains("include all data and error bars")),
            "{errors:?}"
        );
    }
}

#[test]
fn asymmetric_limits_are_transformed_separately() {
    let fig = compile(example("### 单独保留上下界")).unwrap();
    let (lo, hi) = fig
        .items
        .iter()
        .find_map(|item| match item {
            Item::Line { pts, style, .. }
                if style.stroke == helixlang::palette::get("accent") =>
            {
                Some((pts[0], pts[1]))
            }
            _ => None,
        })
        .unwrap();
    check(lo, 100., 30.);
    check(hi, 100., 90.);
    check(dots(&fig)[0], 100., 60.);
}

#[test]
fn missing_category_reserves_a_slot_and_stacks_use_totals() {
    let src = example("### 缺少类别时的并排位置");
    let fig = compile(src).unwrap();
    let rects = bars(&fig);
    assert_eq!(rects.len(), 3);
    for ((a, b), left) in rects.into_iter().zip([10., 110., 150.]) {
        assert_eq!((a.x, b.x), (left, left + 40.));
    }
    let stacked = example("## 分类轴与柱形");
    let fixed =
        stacked.replace("stacked=true", "stacked=true,y_axis=options(min=-2,max=5)");
    assert_eq!(
        svg::to_svg(&compile(stacked).unwrap()),
        svg::to_svg(&compile(&fixed).unwrap())
    );
    assert!(
        compile(
            &stacked
                .replace("stacked=true", "stacked=true,y_axis=options(min=-1,max=3)")
        )
        .is_err()
    );
}

#[test]
fn clipping_keeps_the_crossing_segments_and_the_original_scale() {
    fn clipped(fig: &Figure) -> &[Item] {
        fig.items
            .iter()
            .find_map(|i| match i {
                Item::Clip { items, .. } => Some(items.as_slice()),
                _ => None,
            })
            .unwrap()
    }
    let source = example("### 保留穿过窗口边缘的部分折线");
    let fig = compile(source).unwrap();
    let points = clipped(&fig)
        .iter()
        .find_map(|i| match i {
            Item::Line { pts, .. } if pts.len() == 3 => Some(pts),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        points,
        &[P::new(0., 2.), P::new(100., 200.), P::new(200., 8.)]
    );
    for (pair, x) in points.windows(2).zip([59.596, 141.667]) {
        let [a, b] = [pair[0], pair[1]];
        let crossing = a.x + (120. - a.y) * (b.x - a.x) / (b.y - a.y);
        assert!((crossing - x).abs() < 0.001);
    }
    let short = source.replace("max=100", "max=60");
    assert!(
        compile(&short).unwrap_err()[0]
            .msg
            .contains("include all data")
    );
    let pair = source.replace("x=[1,2,3],y=[1,100,4]", "x=[1,3],y=[1,4]");
    let connected = compile(&pair).unwrap();
    let broken = compile(&pair.replace("y=[1,4]", "y=[1,4],gap=1")).unwrap();
    let endpoints = [P::new(0., 2.), P::new(200., 8.)];
    let joins = |i: &Item| matches!(i, Item::Line { pts, .. } if pts == &endpoints);
    assert!(clipped(&connected).iter().any(joins));
    assert!(!clipped(&broken).iter().any(joins));
    let marks = marker_centers(clipped(&broken), &broken.font);
    assert_eq!(marks.len(), 2);
    for (mark, expected) in marks.into_iter().zip(endpoints) {
        check(mark, expected.x, expected.y);
    }
    assert!(svg::to_svg(&fig).contains("clip-path="));
    assert!(helixlang::pdf::to_pdf(&fig).is_ok());
    #[cfg(feature = "png")]
    {
        let raster =
            tiny_skia::Pixmap::decode_png(&helixlang::png::to_png(&fig, 2).unwrap())
                .unwrap();
        // Just inside the clip at y=119, both strokes remain visible.
        for x in [118, 284] {
            assert!(raster.pixel(x, 162).unwrap().alpha() > 0);
        }
        assert_eq!(raster.pixel(200, 162).unwrap().alpha(), 0);
        assert!(raster.pixels()[..400 * 160].iter().all(|p| p.alpha() == 0));
        let error = helixlang::terminal::render(&fig, &Default::default()).unwrap_err();
        assert!(error.contains("clipped labels"), "{error}");
    }
}

#[test]
fn nonempty_histogram_bins_need_two_distinct_projected_edges() {
    let src = "draw chart([0,0],[400,120],x_axis=options(min=0,max=1000000000),y_axis=options(min=0,max=4))\n | histogram(x=[1,999999999],upper=[100,1000000000],y=[1,3],fill='warm');";
    for case in [
        src.to_owned(),
        src.replace("min=0,max=1", "logarithmic=true,min=1,max=1"),
        src.replace("x_axis=", "stacked=true,x_axis="),
    ] {
        let errors = compile(&case).unwrap_err();
        assert_eq!(errors[0].line, 2, "{errors:?}");
        assert!(
            errors[0]
                .msg
                .contains("Histogram edges coincide after projection at data row 2"),
            "{errors:?}"
        );
    }
    assert_eq!(
        bars(&compile(&src.replace("y=[1,3]", "y=[1,0]")).unwrap()).len(),
        1
    );
    let zoom = src
        .replace("min=0,max=1", "min=999999900,max=1")
        .replace("1,999999999", "999999900,999999999")
        .replace("100,1000000000", "999999999,1000000000");
    assert_eq!(
        bars(&compile(&zoom).unwrap())[1],
        (P::new(396., 0.), P::new(400., 90.))
    );
}
