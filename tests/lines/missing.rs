use super::*;

#[test]
fn zeroes_are_observations_on_the_lower_axis() {
    let fig = compile(&example("all-zero")).unwrap();
    let run = lines(&fig, 3)[0];
    assert_eq!(run.len(), 7);
    for (i, &p) in run.iter().enumerate() {
        point(p, 35. + 70. * i as f32, 0.);
    }
    assert!(labels(&fig).any(|(s, _)| s == "06-10"));
    assert!(labels(&fig).any(|(s, _)| s == "06-16"));
    assert!(labels(&fig).any(|(s, _)| s.parse::<f32>() == Ok(1.)));
}

fn bridges(fig: &Figure) -> Vec<&[P]> {
    fig.items
        .iter()
        .filter_map(|it| match it {
            Item::Line { pts, style, .. } if style.dash.is_some() && pts.len() == 2 => {
                Some(pts.as_slice())
            }
            _ => None,
        })
        .collect()
}

#[test]
fn only_neighbors_across_a_missing_quarter_get_a_bridge() {
    let fig = plot("missing-quarters", "quotes");
    let runs = lines(&fig, 3);
    let links = bridges(&fig);
    assert_eq!(
        runs.iter().map(|run| run.len()).collect::<Vec<_>>(),
        [175, 194, 194, 195, 190, 21]
    );
    assert_eq!(links.len(), 5);
    for (link, pair) in links.iter().zip(runs.windows(2)) {
        assert_eq!(*link, &[*pair[0].last().unwrap(), pair[1][0]]);
    }
    let source = example("missing-quarters");
    let missing = "day\tmonth\tclose\n0\t1\t9\n1\t2\t5\n";
    let blank = compile_with(&source, &data("quotes", missing)).unwrap();
    assert!(bridges(&blank).is_empty());
    assert!(labels(&blank).any(|(s, _)| s == "No observations"));
    let sparse = format!("{missing}2\t4\t0\n3\t3\t3\n4\t1\t4\n5\t6\t7\n6\t2\t6\n");
    let two = compile_with(&source, &data("quotes", &sparse)).unwrap();
    let links = bridges(&two);
    assert_eq!(links.len(), 1);
    point(links[0][0], 0.8, 0.);
    point(links[0][1], 2., 2.8);
    assert_eq!(
        two.items
            .iter()
            .filter(|it| matches!(it, Item::Path { .. }))
            .count(),
        2
    );
}

#[test]
fn the_hidden_year_has_no_label_and_only_one_dashed_connection() {
    let source = example("missing-year");
    let fig = compile(&source).unwrap();
    let links = bridges(&fig);
    assert_eq!(links.len(), 1);
    point(links[0][0], 210., 180.);
    point(links[0][1], 350., 165.);
    let counts = [
        "6500", "4000", "9500", "6000", "5500", "7000", "2900", "8500",
    ];
    assert!(!labels(&fig).any(|(s, p)| p.x >= 0. && s == "8000"));
    assert_eq!(
        labels(&fig)
            .filter(|(s, p)| p.x >= 0. && counts.contains(s))
            .count(),
        9
    );
    for year in [1996, 2014] {
        let changed = source.replace("!=2004", &format!("!={year}"));
        let fig = compile(&changed).unwrap();
        assert!(bridges(&fig).is_empty());
    }
}

#[test]
fn year_color_cuts_the_whole_curve_and_preserves_its_tangents() {
    let fig = compile(&example("missing-year")).unwrap();
    let paths = fig
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Path { subpaths, style } if style.width == 3. => Some(&subpaths[0]),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(paths.len(), 2);
    assert_eq!((paths[0].segs.len(), paths[1].segs.len()), (3, 4));
    let clips = fig
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Clip { region, items } => Some((region.as_ref(), items)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(clips.len(), 5);
    for ((region, items), x) in clips.into_iter().zip([70., 140., 420., 490., 560.]) {
        let Item::Line { pts, .. } = region else {
            panic!()
        };
        assert_eq!(pts[0].x, x);
        assert!(pts[2].x >= x + 70. && pts[2].x <= x + 72.);
        let expected = paths[usize::from(x >= 420.)];
        assert!(
            items.iter().any(
                |it| matches!(it,Item::Path{subpaths,..} if &subpaths[0]==expected)
            )
        );
    }
    let shadows = fig
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Path { subpaths, style } if style.width > 3. => {
                Some(subpaths[0].start)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(shadows.len(), 2);
    point(shadows[0], 10., 185.);
    point(shadows[1], 360., 155.);
}
