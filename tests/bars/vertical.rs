use super::*;

#[test]
fn berlin_keeps_its_half_of_each_month_when_london_is_absent() {
    let fig = topic("bar/rain", "rain-fixed-groups");
    let rects: Vec<_> = bars(&fig, 560.)
        .into_iter()
        .filter(|(a, _)| a.x >= 0.)
        .collect();
    assert_eq!(rects.len(), 24);
    for (month, rain) in [12.4, 23.2, 34.5, 99.7, 52.6, 35.5, 37.4, 42.4]
        .into_iter()
        .enumerate()
    {
        let center = 49. + 70. * month as f32;
        for (offset, baseline) in [(8, 208.), (16, 0.)] {
            corners(
                rects[offset + month],
                center - 14.,
                baseline,
                center + 14.,
                baseline + rain * 160. / 125.,
            );
        }
    }
    let april: Vec<_> = text_positions(&fig, "99.7").collect();
    assert_eq!(april.len(), 2);
    for pos in april {
        close(pos.x, 259.);
    }
}

#[test]
fn one_series_keeps_the_centers_when_the_value_column_changes() {
    let src = example("topics/groups", "window-count");
    let vars = data("groups", &doc("topics/groups/groups.tsv"));
    for (key, values) in [
        ("nneg", [659, 723, 655, 497, 628]),
        ("npos", [672, 688, 673, 605, 875]),
    ] {
        let fig = compile_with(&src.replace("nneg", key), &vars).unwrap();
        let rects = bars(&fig, 400.);
        assert_eq!(rects.len(), 5);
        for (i, n) in values.into_iter().enumerate() {
            let left = 8. + 80. * i as f32;
            corners(rects[i], left, 0., left + 64., n as f32 / 10.);
        }
    }
}

#[test]
fn inline_letters_match_the_tsv_before_and_after_rendering() {
    use helixlang::{execute, execute_with, svg};

    let source = example("charts/bar", "letter-frequency");
    let drawing = after_table(&source, "letters");
    // Compare unrounded values by name. The TSV reader sorts record keys.
    let values = "map(@letters,r => [@r:letter,@r:frequency])";
    let vars = data("letters", &doc("charts/bar/letters.tsv"));
    let inline = execute(&format!("{source}\n{values}")).unwrap();
    let external = execute_with(&format!("{drawing}\n{values}"), &vars).unwrap();
    assert_eq!(inline.result, external.result);
    assert_eq!(svg::to_svg(&inline.figure), svg::to_svg(&external.figure));
    let rects = bars(&inline.figure, 960.);
    assert_eq!(rects.len(), 26);
    for (i, r) in rects.iter().enumerate() {
        close((r.0.x + r.1.x) * 0.5, (i as f32 + 0.5) * 960. / 26.);
        close(r.0.y, 0.);
    }
    close(rects[4].1.y, 254.04);
    close(rects[25].1.y, 1.48);
}

#[test]
fn only_zero_height_is_omitted() {
    let bar = |xs: &str, ys: &str| {
        format!(
            "draw chart([0,0],[200,80],x_axis=options(categorical=true)) | bar(x={xs},y={ys},legend='One');"
        )
    };
    let empty = compile(&bar("['A']", "[0]")).unwrap();
    assert!(bars(&empty, 200.).is_empty());
    assert!(["A", "One"].iter().all(|s| texts(&empty).contains(s)));
    let one = compile(&bar("['A']", "[3]")).unwrap();
    corners(bars(&one, 200.)[0], 20., 0., 180., 80.);
    let mixed = bar("['A','B']", "[3,-1]");
    let fig = compile(&mixed).unwrap();
    corners(bars(&fig, 200.)[1], 110., 20., 190., 0.);
    for invalid in [
        bar("[]", "[]"),
        bar("[1,'1']", "[2,1]"),
        bar("['  ']", "[1]"),
        mixed.replace("x_axis=", "y_axis=options(min=0),x_axis="),
    ] {
        assert!(compile(&invalid).is_err(), "{invalid}");
    }
}

#[test]
fn two_cities_share_an_axis_but_only_stacks_share_a_slot() {
    let side = example("charts/bar", "monthly-pairs");
    let stack = example("charts/bar", "monthly-stack");
    assert_eq!(side.replace("stacked=false", "stacked=true"), stack);
    let tsv = doc("charts/bar/rain.tsv");
    let vars = data("rain", &tsv);
    let fig = compile_with(&side, &vars).unwrap();
    let pairs = bars(&fig, 560.);
    let stacked = bars(&compile_with(&stack, &vars).unwrap(), 560.);
    assert_eq!((pairs.len(), stacked.len()), (16, 16));
    for (i, (a, b)) in [
        (18.9, 12.4),
        (28.8, 23.2),
        (39.3, 34.5),
        (81.4, 99.7),
        (47., 52.6),
        (20.3, 35.5),
        (24., 37.4),
        (35.6, 42.4),
    ]
    .into_iter()
    .enumerate()
    {
        let l = 7. + i as f32 * 70.;
        corners(pairs[i], l, 0., l + 28., a);
        corners(pairs[i + 8], l + 28., 0., l + 56., b);
        corners(stacked[i], l, 0., l + 56., a);
        corners(stacked[i + 8], l, a, l + 56., a + b);
    }
    let mixed = side.replace(
        "draw concat(@c,[[\"items\",@items]]);",
        "draw concat(@c,[[\"items\",@items]]) | scatter(x=['Apr'],y=[115]);",
    );
    assert_ne!(side, mixed);
    assert_eq!(bars(&compile_with(&mixed, &vars).unwrap(), 560.), pairs);
    let changed =
        compile_with(&side, &data("rain", &tsv.replace("99.7", "55.5"))).unwrap();
    close(bars(&changed, 560.)[11].1.y, 55.5);
}

#[test]
fn ranking_a_window_selects_both_observations_and_keeps_ties() {
    for (slug, labels, counts) in [
        (
            "window-totals",
            ["4150", "3850", "3750"],
            [(628, 875), (723, 688), (659, 672)],
        ),
        (
            "window-peaks",
            ["4150", "3850", "3950"],
            [(628, 875), (723, 688), (655, 673)],
        ),
    ] {
        let fig = topic("groups/groups", slug);
        assert_eq!(&texts(&fig)[..3], &labels);
        let rects = bars(&fig, 300.);
        assert_eq!(rects.len(), 6);
        for (i, (a, b)) in counts.into_iter().enumerate() {
            if slug == "window-totals" {
                close(rects[i + 3].0.y, a as f32 / 10.);
                close(rects[i + 3].1.y, (a + b) as f32 / 10.);
            } else {
                close(rects[i].1.y, a as f32 / 10.);
                close(rects[i + 3].1.y, b as f32 / 10.);
            }
        }
        let src = example("topics/groups", slug);
        let tied = data(
            "groups",
            "kb\tnneg\tnpos\nC\t2\t3\nB\t2\t3\nA\t4\t2\nD\t0\t1\n",
        );
        assert_eq!(
            &texts(&compile_with(&src, &tied).unwrap())[..3],
            &["A", "C", "B"]
        );
    }
}

#[test]
fn population_orders_complete_states_before_selecting_the_top_six() {
    for (stacked, slug, w, n, expected) in [
        (
            true,
            "state-totals",
            1040.,
            52,
            ["CA", "TX", "FL", "NY", "IL", "PA"],
        ),
        (
            false,
            "state-peaks",
            675.,
            6,
            ["CA", "TX", "NY", "FL", "PA", "IL"],
        ),
    ] {
        let states = population(stacked);
        let fig = topic("bar/population", slug);
        let labels = texts(&fig);
        assert_eq!(&labels[..6], &expected);
        let rects = bars(&fig, w);
        assert_eq!(rects.len(), n * 9);
        for (i, (state, ages)) in states.iter().take(n).enumerate() {
            assert_eq!(labels[i], state);
            let mut total = 0;
            for (j, &v) in ages.iter().enumerate() {
                let bar = rects[j * n + i];
                if stacked {
                    let left = 2. + 20. * i as f32;
                    corners(
                        bar,
                        left,
                        total as f32 / 125000.,
                        left + 16.,
                        (total + v) as f32 / 125000.,
                    );
                } else {
                    let left = 11.25 + 112.5 * i as f32 + 10. * j as f32;
                    corners(bar, left, 0., left + 10., v as f32 / 20000.);
                }
                total += v;
            }
            if state == "CA" {
                assert_eq!(total, 38654206);
            }
        }
        let changed = doc("charts/bar/population.tsv")
            .replace("AL\t<10\t598478", "AL\t<10\t5900000");
        let src = example("charts/bar", slug);
        let fig = compile_with(&src, &data("population", &changed)).unwrap();
        assert_eq!(texts(&fig)[0], if stacked { "CA" } else { "AL" });
    }
}

#[test]
fn long_and_wide_tables_have_identical_bars_in_both_orientations() {
    use helixlang::{Font, compile_files, svg};
    let recipe = doc("INTEGRATIONS.md")
        .split_once("### 按样式表组装柱形系列")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0
        .to_owned();
    let wide = example("topics/groups", "window-pairs");
    let tsv = doc("topics/groups/groups.tsv");
    let reversed = std::iter::once(tsv.lines().next().unwrap())
        .chain(tsv.lines().rev().take(5))
        .collect::<Vec<_>>()
        .join("\n");
    for tsv in [&tsv, &reversed] {
        let vars = data("groups", tsv);
        for sideways in [false, true] {
            for stacked in [false, true] {
                let render = |src: &str| {
                    let mut src = src.to_string();
                    if sideways {
                        src = src
                            .replace(
                                "x_axis=options(categorical=true)",
                                "y_axis=options(categorical=true)",
                            )
                            .replace("y_axis=options(min=0", "x_axis=options(min=0")
                            .replace("x=\"kb\",y=", "y=\"kb\",x=");
                    }
                    if stacked {
                        src = src.replace(
                            "categorical=true)",
                            "categorical=true),stacked=true",
                        );
                    }
                    let direct = compile_with(&src, &vars).unwrap();
                    assert_eq!(bars(&direct, 400.).len(), 10);
                    let files = [("main.hxs".into(), src)].into();
                    let mapped =
                        compile_files("main.hxs", &files, &vars, Font::builtin())
                            .unwrap();
                    let svg = svg::to_svg(&direct);
                    assert_eq!(svg, svg::to_svg(mapped.figure()));
                    svg
                };
                assert_eq!(render(&wide), render(&recipe));
            }
        }
    }
}

#[test]
fn complete_styles_and_incomplete_groups_keep_distinct_meanings() {
    let tsv = doc("charts/bar/rain.tsv");
    let side = example("charts/bar", "monthly-pairs");
    let vars = data("rain", &tsv);
    let same = compile_with(&side.replace("\"warm\"", "\"accent\""), &vars).unwrap();
    assert_eq!(
        bars(&same, 560.),
        bars(&topic("bar/rain", "monthly-pairs"), 560.)
    );
    assert!(texts(&same).ends_with(&["London", "Berlin"]));
    let swapped = compile_with(
        &side.replace(
            "@plot:data:split(@rain,@styles",
            "@plot:data:split(@rain,reverse(@styles)",
        ),
        &vars,
    )
    .unwrap();
    assert!(texts(&swapped).ends_with(&["Berlin", "London"]));
    corners(bars(&swapped, 560.)[3], 217., 0., 245., 99.7);
    let none = tsv
        .lines()
        .filter(|s| !s.starts_with("London"))
        .collect::<Vec<_>>()
        .join("\n");
    let fig = redraw("bar/rain", "monthly-pairs", &none);
    assert_eq!(
        bars(&fig, 560.),
        bars(&topic("bar/rain", "monthly-only"), 560.)
    );
    assert!(!texts(&fig).contains(&"London"));
    reject(
        "bar/rain",
        "monthly-pairs",
        &tsv.replace("London", "Cairo"),
        "Cairo",
    );
    reject(
        "bar/rain",
        "monthly-pairs",
        &tsv.replace("London\tApr", "London\tMar"),
        "Duplicate category",
    );
    let wrong = side.replace("y=\"rain\"", "y=\"missing\"");
    let ds = compile_with(&wrong, &vars).unwrap_err();
    assert!(ds.iter().any(|d| d.msg.contains("`missing` at data row 1")));
    let invalid = side.replace("\"warm\"", "\"not-an-ink\"");
    assert!(compile_with(&invalid, &vars).is_err());
}

#[test]
fn missing_population_cells_states_and_series_are_independent() {
    let tsv = doc("charts/bar/population.tsv");
    for (absent, count) in [("TX\t20-29\t", 467), ("TX\t", 459), ("\t20-29\t", 416)] {
        let partial = tsv
            .lines()
            .filter(|line| !line.contains(absent))
            .collect::<Vec<_>>()
            .join("\n");
        for (slug, w) in [("state-totals", 1040.), ("state-rows", 640.)] {
            if count == 416 {
                // The worked example explicitly pairs nine colors with nine groups.
                assert!(
                    compile_with(
                        &example("charts/bar", slug),
                        &data("population", &partial)
                    )
                    .is_err()
                );
                let src = example("charts/bar", slug).replace("\"#93d394\",", "");
                let fig = compile_with(&src, &data("population", &partial)).unwrap();
                assert_eq!(bars(&fig, w).len(), count);
                assert!(!texts(&fig).contains(&"20-29"));
            } else {
                let fig = redraw("bar/population", slug, &partial);
                assert_eq!(bars(&fig, w).len(), count);
                assert_eq!(texts(&fig).contains(&"TX"), count == 467);
            }
        }
    }
}

#[test]
fn category_labels_rotate_together_or_fail_without_dropping_rows() {
    let src = r#"draw chart([0,0],[240,100],x_axis=options(categorical=true)) | bar(x=["第一列读数","第二列读数","第三列读数"],y=[2,4,3]);"#;
    for (w, auto, angle) in [(240, false, 0.), (120, true, 90.)] {
        let mut source = src.replace("240", &w.to_string());
        if auto {
            source =
                source.replace("categorical=true", "categorical=true,autorotate=true");
        }
        let fig = compile(&source).unwrap();
        let rotations = fig
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Text { rotate, text, .. } if text.ends_with("读数") => {
                    Some(*rotate)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(rotations, [angle; 3]);
    }
    assert!(compile(&src.replace("240", "120")).is_err());
    assert!(
        compile(
            &src.replace("240", "42")
                .replace("categorical=true", "categorical=true,autorotate=true")
        )
        .is_err()
    );
}
