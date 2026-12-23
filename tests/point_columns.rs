//! Pair computed coordinates without losing their original row order.
use helixlang::{Item, P, Paint, Var, Vars, compile_with, palette, pdf, svg};

#[test]
fn pairs_two_computed_columns_into_one_path() {
    let src = "map(range(3), i => 10 - 2 * @i) as @x;
               map(range(3), i => @i * 5) as @y;
               zip_strict(@x, @y) as @path;
               line @path;";
    let fig = compile_with(src, &Vars::new()).unwrap();
    let [Item::Line { pts, .. }] = fig.items.as_slice() else {
        panic!("expected one line")
    };
    assert_eq!(pts, &[P::new(10., 0.), P::new(8., 5.), P::new(6., 10.)]);
}

#[test]
fn invalid_columns_are_rejected_at_the_pairing_or_drawing_site() {
    for (y, message) in [
        (Var::Nums(vec![1.]), "length"),
        (Var::Text("bad".into()), "arrays"),
        (Var::Nums(vec![0., f32::NAN]), "finite"),
    ] {
        let vars = Vars::from([("x".into(), Var::Nums(vec![1., 2.])), ("y".into(), y)]);
        let err =
            compile_with("\nzip_strict(@x,@y) as @p; line @p;", &vars).unwrap_err();
        assert_eq!(err[0].line, 2);
        assert!(err[0].msg.contains(message), "{err:?}");
    }
}

#[test]
fn coverage_peak_reports_depth_independently_of_canvas_height() {
    let data = include_str!("../figures/coverage.tsv");
    let vars = Vars::from([(
        "coverage".into(),
        helixlang::table::read(data).unwrap().rows,
    )]);
    let src = include_str!("../figures/coverage.hxs");
    for (height, y) in [(240, 248), (120, 154)] {
        let fig = compile_with(
            &src.replace("240 as @height;", &format!("{height} as @height;")),
            &vars,
        )
        .unwrap();
        let out = svg::to_svg(&fig);
        assert!(out.contains(">235.0</text>"));
        assert!(out.contains(&format!("cx=\"300\" cy=\"-{y}\"")));
        assert!(pdf::to_pdf(&fig).unwrap().starts_with(b"%PDF"));
    }
}

#[test]
fn coverage_keeps_every_sample_in_table_order_and_labels_the_peak() {
    let data = include_str!("../figures/coverage.tsv");
    let vars = Vars::from([(
        "coverage".into(),
        helixlang::table::read(data).unwrap().rows,
    )]);
    let figure = compile_with(include_str!("../figures/coverage.hxs"), &vars).unwrap();
    assert_eq!(figure.items.len(), 32);
    let [
        Item::Line {
            pts, closed: false, ..
        },
        Item::Point {
            pos: center,
            dot: true,
            ..
        },
        Item::Text { pos, text, .. },
    ] = &figure.items[22..25]
    else {
        panic!("expected a polyline, peak marker and label");
    };
    assert_eq!(pts.len(), 53);
    assert_eq!(pts[0], P::new(80., 80.8));
    assert_eq!(pts[52], P::new(600., 86.3));
    for (pt, row) in pts.iter().zip(data.lines().skip(2)) {
        let (kb, depth) = row.split_once('\t').unwrap();
        let x = 80. + kb.parse::<f64>().unwrap() * 520. / 6.;
        let y = 60. + depth.parse::<f64>().unwrap() * 240. / 300.;
        assert_eq!(*pt, P::new(x as f32, y as f32));
    }
    assert_eq!(*center, P::new(300., 248.));
    assert_eq!(*pos, P::new(300., 262.));
    assert_eq!(text, "235.0");
}

#[test]
fn coverage_selects_the_last_tie_and_rejects_an_empty_peak() {
    let src = include_str!("../figures/coverage.hxs");
    let data = "pos\tdepth\n4.5\t200\n1.5\t200\n6\t30\n";
    let mut vars = Vars::from([(
        "coverage".into(),
        helixlang::table::read(data).unwrap().rows,
    )]);
    let fig = compile_with(src, &vars).unwrap();
    assert_eq!(fig.number("px"), Some(210.));
    assert_eq!(fig.number("py"), Some(220.));
    vars.insert("coverage".into(), Var::Records(Vec::new()));
    let errors = compile_with(src, &vars).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.msg.contains("item") && e.msg.contains("Bounds")),
        "{errors:?}"
    );
}

#[test]
fn independently_supplied_bar_endpoints_and_colours_stay_together() {
    let src = "each zip_strict(@starts,@ends,@fills) as [@a,@b,@color] {
        rect @a @b fill=@color;
    }";
    let mut vars = Vars::from([
        ("starts".into(), Var::Points(vec![(40., 0.), (5., 0.)])),
        ("ends".into(), Var::Points(vec![(52., 12.), (17., 32.)])),
        (
            "fills".into(),
            Var::Words(vec!["warm".into(), "accent".into()]),
        ),
    ]);
    let fig = compile_with(src, &vars).unwrap();
    assert_eq!(fig.items.len(), 2);
    for (item, (left, height, ink)) in fig
        .items
        .iter()
        .zip([(40., 12., "warm"), (5., 32., "accent")])
    {
        let Item::Rect {
            min, max, style, ..
        } = item
        else {
            panic!("expected a bar")
        };
        assert_eq!(*min, P::new(left, 0.));
        assert_eq!(*max, P::new(left + 12., height));
        assert!(
            matches!(style.fill, Some(Paint::Solid(c)) if Some(c) == palette::get(ink))
        );
    }
    vars.insert("fills".into(), Var::Words(vec!["warm".into()]));
    let errors = compile_with(src, &vars).unwrap_err();
    assert!(errors[0].msg.contains("2, 2, 1"), "{errors:?}");
}

#[test]
fn moving_the_largest_sample_moves_its_outline_and_label() {
    let src = include_str!("../figures/bars.hxs").replace("42, 68", "98, 68");
    let fig = compile_with(&src, &Vars::new()).unwrap();
    let bars: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Rect {
                min, max, style, ..
            } if min.y == 60. => Some((*min, *max, style.stroke)),
            _ => None,
        })
        .collect();
    assert_eq!(bars.len(), 10);
    assert_eq!(
        bars[0],
        (P::new(99., 60.), P::new(127., 334.4), palette::get("warm"))
    );
    assert!(bars[1..].iter().all(|(_, _, c)| c.is_none()));
    assert!(fig.items.iter().any(|item| {
        matches!(item, Item::Text { pos, text, .. } if text == "98" && *pos == P::new(113., 342.4))
    }));
}
