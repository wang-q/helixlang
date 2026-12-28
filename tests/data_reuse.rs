use std::fs;

use helixlang::{Vars, compile_with, svg, table};

#[test]
fn one_figure_can_be_reused_with_two_data_sets() {
    let source = fs::read_to_string("figures/coverage.hxs")
        .expect("coverage figure should exist");
    let first = vars("pos\tdepth\n0\t80\n1.5\t180\n6\t120\n");
    let second = vars("pos\tdepth\n0\t120\n3\t260\n6\t100\n");

    let first_svg = svg::to_svg(
        &compile_with(&source, &first).expect("first data set should compile"),
    );
    let second_svg = svg::to_svg(
        &compile_with(&source, &second).expect("second data set should compile"),
    );

    assert_ne!(
        first_svg, second_svg,
        "changing the table must change the figure"
    );
    assert!(
        first_svg.contains("cx=\"210\" cy=\"-204\"") && first_svg.contains(">180.0<"),
        "first peak position should be present"
    );
    assert!(
        second_svg.contains("cx=\"340\" cy=\"-268\"") && second_svg.contains(">260.0<"),
        "second peak position should be present"
    );
}

#[test]
fn missing_data_fields_are_reported_at_the_field_reference() {
    let source = fs::read_to_string("figures/coverage.hxs")
        .expect("coverage figure should exist");
    let vars = vars("pos\theight\n0\t80\n1.5\t180\n6\t120\n");
    let errors =
        compile_with(&source, &vars).expect_err("missing depth must be rejected");
    assert!(
        errors.iter().any(|error| error.msg.contains("depth")),
        "{errors:?}"
    );
    assert!(errors.iter().all(|error| error.line > 0 && error.col > 0));
}

fn vars(text: &str) -> Vars {
    let table = table::read(text).expect("test table should parse");
    Vars::from([(String::from("coverage"), table.rows)])
}

#[test]
fn window_summaries_cover_the_same_records() {
    let mut total = 0;
    let groups = include_str!("../docs/topics/groups.tsv").lines().skip(1);
    let boxes = include_str!("../docs/topics/gc-distribution/boxes.tsv")
        .lines()
        .skip(1);
    assert_eq!(boxes.clone().count(), groups.clone().count());
    for (summary, counts) in boxes.zip(groups) {
        let fields: Vec<_> = summary.split('\t').collect();
        let group: Vec<_> = counts.split('\t').collect();
        assert_eq!(fields[0], group[0]);
        let stats: Vec<_> = fields[1..6]
            .iter()
            .map(|v| v.parse::<f64>().unwrap())
            .collect();
        assert!(stats.is_sorted());
        let n = fields[6].parse::<usize>().unwrap();
        assert_eq!(
            n,
            group[3].parse::<usize>().unwrap() + group[4].parse::<usize>().unwrap()
        );
        total += n;
    }
    let mut cumulative = 0;
    for (i, row) in include_str!("../docs/topics/gc-distribution/histogram.tsv")
        .lines()
        .skip(1)
        .enumerate()
    {
        let fields: Vec<_> = row
            .split('\t')
            .map(|v| v.parse::<usize>().unwrap())
            .collect();
        assert_eq!(fields[0], i * 5);
        cumulative += fields[1];
        assert_eq!(fields[2], cumulative);
    }
    assert_eq!(cumulative, total);
    assert_eq!(total, 6675);
}
