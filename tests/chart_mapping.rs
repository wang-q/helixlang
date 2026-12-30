//! Long-format chart rows with a keyed group style table.

use helixlang::{Item, P, Seg, Style, Vars, compile_with, palette, svg, table};

fn vars(rows: &str, styles: &str) -> Vars {
    Vars::from([
        ("rows".into(), table::read(rows).unwrap().rows),
        ("styles".into(), table::read(styles).unwrap().rows),
    ])
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.01
}

const ROWS: &str = "x\tg\ty\n3\tB\t7\n1\tA\t2\n1\tB\t5\n3\tA\t4\n";
const STYLES: &str =
    "key\tink\tmark\tlegend\nA\taccent\tCircle\tA\nB\twarm\tDiamond\tB\n";
const PICK_XY: &str =
    "(g => sort_by(filter(@rows, r => @r:g == @g), r => [@r:x, @r:y])) as @pick;";
const PICK_X: &str =
    "(g => sort_by(filter(@rows, r => @r:g == @g), r => @r:x)) as @pick;";

// Exercise the published programs, including their panel coordinates.
fn programs() -> (&'static str, &'static str) {
    let section = include_str!("../docs/maintenance/data-graphics.md")
        .split_once("### 按键取样式与显式系列")
        .unwrap()
        .1;
    let mut blocks = section
        .split("```hxs\n")
        .skip(1)
        .map(|s| s.split_once("\n```").unwrap().0);
    (blocks.next().unwrap(), blocks.next().unwrap())
}

fn mapped(pick: &str) -> String {
    assert!(programs().1.contains(PICK_XY));
    programs().1.replace(PICK_XY, pick)
}

fn topic() -> &'static str {
    include_str!("../docs/topics/groups.md")
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0
}

fn labels(fig: &helixlang::Figure) -> Vec<&str> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } if matches!(text.as_str(), "A" | "B" | "C") => {
                Some(text.as_str())
            }
            _ => None,
        })
        .collect()
}

#[test]
fn keyed_style_table_matches_explicit_series() {
    let data = vars(ROWS, STYLES);
    let expected = svg::to_svg(&compile_with(programs().0, &data).unwrap());
    let source = mapped(PICK_XY);
    let fig = compile_with(&source, &data).unwrap_or_else(|d| panic!("{source}: {d:?}"));
    assert_eq!(svg::to_svg(&fig), expected);
    assert_eq!(labels(&fig), ["A", "B"]);
    let reversed = "x\tg\ty\n3\tA\t4\n1\tB\t5\n1\tA\t2\n3\tB\t7\n";
    assert_eq!(
        svg::to_svg(&compile_with(&source, &vars(reversed, STYLES)).unwrap()),
        expected
    );
    let warm = palette::get("warm").unwrap();
    let styles: Vec<Style> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, style, .. }
                if pts.len() == 2
                    && style.stroke == Some(warm)
                    && (pts[0].y - pts[1].y).abs() > 1. =>
            {
                Some(style.clone())
            }
            _ => None,
        })
        .collect();
    assert_eq!(styles.len(), 2, "B line in both panels");
    assert_eq!(styles[0].width, styles[1].width);
}

#[test]
fn absent_groups_are_handled_before_series_construction() {
    let only_b = "x\tg\ty\n3\tB\t7\n1\tB\t5\n";
    let data = vars(only_b, STYLES);
    let fig = compile_with(&mapped(PICK_XY), &data).unwrap();
    assert_eq!(labels(&fig), ["B"]);
    let naive = r#"(g => sort_by(filter(@rows, r => @r:g == @g), r => [@r:x, @r:y])) as @pick;
draw chart([0,0],[200,100])
    | line(data=@pick("A"), x="x", y="y", stroke="accent")
    | line(data=@pick("B"), x="x", y="y", stroke="warm");"#;
    let errs = compile_with(naive, &data).unwrap_err();
    assert!(errs[0].msg.contains("Chart data is empty"), "{errs:?}");

    let only_a = "x\tg\ty\n1\tA\t2\n3\tA\t4\n";
    let fig = compile_with(&mapped(PICK_XY), &vars(only_a, STYLES)).unwrap();
    assert_eq!(labels(&fig), ["A"]);
}

#[test]
fn group_keys_are_validated_and_inserting_a_key_keeps_existing_styles() {
    let with_c = "x\tg\ty\n3\tB\t7\n1\tA\t2\n1\tB\t5\n3\tA\t4\n2\tC\t9\n";
    let errs = compile_with(&mapped(PICK_XY), &vars(with_c, STYLES)).unwrap_err();
    assert_eq!((errs[0].line, errs[0].col), (5, 19), "{errs:?}");
    assert!(
        errs[0].msg.contains("Table has no row") && errs[0].msg.contains("C"),
        "{errs:?}"
    );
    assert!(errs[0].msg.contains("available: A, B"), "{errs:?}");

    let styles_c_first = "key\tink\tmark\tlegend\nC\ttext\tSquare\tC\nA\taccent\tCircle\tA\nB\twarm\tDiamond\tB\n";
    let base =
        svg::to_svg(&compile_with(&mapped(PICK_XY), &vars(ROWS, STYLES)).unwrap());
    let inserted = svg::to_svg(
        &compile_with(&mapped(PICK_XY), &vars(ROWS, styles_c_first)).unwrap(),
    );
    assert_eq!(inserted, base);

    let styles_with_c = "key\tink\tmark\tlegend\nC\t#00ff00\tSquare\tC\nA\taccent\tCircle\tA\nB\twarm\tDiamond\tB\n";
    let fig = compile_with(&mapped(PICK_XY), &vars(with_c, styles_with_c)).unwrap();
    assert_eq!(labels(&fig), ["C", "A", "B"]);
    let green = helixlang::Rgba::rgb(0., 1., 0.);
    let symbols: Vec<_> = fig
        .items
        .iter()
        .filter(|item| {
            item.style()
                .is_some_and(|s| s.fill == Some(helixlang::Paint::Solid(green)))
        })
        .collect();
    assert_eq!(symbols.len(), 2, "one sample and one legend symbol");
    for (item, x) in symbols.into_iter().zip([100., 226.]) {
        let Item::Path { subpaths, .. } = item else {
            panic!("expected a square")
        };
        let [square] = subpaths.as_slice() else {
            panic!("expected one subpath")
        };
        let y = square.start.y;
        assert!(square.closed && y > 120.);
        assert_eq!(square.start.x, x - 4.);
        assert_eq!(
            square.segs,
            [
                Seg::Line(P::new(x + 4., y)),
                Seg::Line(P::new(x + 4., y + 8.)),
                Seg::Line(P::new(x - 4., y + 8.)),
            ]
        );
    }
    let accent = palette::get("accent").unwrap();
    let warm = palette::get("warm").unwrap();
    let a_line = fig
        .items
        .iter()
        .find_map(|item| match item {
            Item::Line { pts, style, .. }
                if pts.len() == 2
                    && style.stroke == Some(accent)
                    && (pts[0].y - pts[1].y).abs() > 1. =>
            {
                Some(pts.clone())
            }
            _ => None,
        })
        .expect("A line");
    assert!(
        a_line.iter().all(|p| (120. ..160.).contains(&p.y)),
        "{a_line:?}"
    );
    let warm_lines: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line { pts, style, .. }
                if pts.len() == 2
                    && style.stroke == Some(warm)
                    && (pts[0].y - pts[1].y).abs() > 1. =>
            {
                Some(pts.clone())
            }
            _ => None,
        })
        .collect();
    assert_eq!(warm_lines.len(), 2);
    assert!(
        warm_lines[0].iter().all(|p| p.y > 160.)
            && warm_lines[1].iter().all(|p| p.y <= 100.),
        "{warm_lines:?}"
    );
}

#[test]
fn duplicate_group_x_order_follows_the_sort_key() {
    let first = "x\tg\ty\n1\tA\t2\n1\tA\t8\n3\tA\t4\n";
    let second = "x\tg\ty\n1\tA\t8\n1\tA\t2\n3\tA\t4\n";
    let a = compile_with(&mapped(PICK_XY), &vars(first, STYLES)).unwrap();
    let b = compile_with(&mapped(PICK_XY), &vars(second, STYLES)).unwrap();
    assert_eq!(svg::to_svg(&a), svg::to_svg(&b));
    let accent = palette::get("accent").unwrap();
    let pts = a
        .items
        .iter()
        .find_map(|item| match item {
            Item::Line { pts, style, .. }
                if pts.len() == 3 && style.stroke == Some(accent) =>
            {
                Some(pts.clone())
            }
            _ => None,
        })
        .expect("A line with two samples at x=1");
    assert!(close(pts[0].x, 0.) && close(pts[1].x, 0.), "{pts:?}");
    assert!(pts[0].y < pts[1].y, "{pts:?}");

    let a = compile_with(&mapped(PICK_X), &vars(first, STYLES)).unwrap();
    let b = compile_with(&mapped(PICK_X), &vars(second, STYLES)).unwrap();
    assert_ne!(svg::to_svg(&a), svg::to_svg(&b));
}

#[test]
fn duplicate_style_keys_fail_even_when_unused() {
    for key in ["A", "C"] {
        let styles = format!("{STYLES}C\ttext\tSquare\tC\n{key}\twarm\tDiamond\tX\n");
        let err = compile_with(programs().1, &vars(ROWS, &styles)).unwrap_err();
        assert!(err[0].msg.contains("4, 3"), "{err:?}");
    }
    let bad = topic().replace("[\"key\",\"pos\"]", "[\"key\",\"neg\"]");
    let data = table::read(include_str!("../docs/topics/groups/groups.tsv")).unwrap();
    let err =
        compile_with(&bad, &Vars::from([("groups".into(), data.rows)])).unwrap_err();
    assert!(
        err[0].msg.contains("std:data/rows.hxs")
            && err[0].msg.contains("zip_strict")
            && err[0].msg.contains("1, 2"),
        "{err:?}"
    );
}

#[test]
fn one_b_sample_uses_only_diamonds_in_both_panels_and_legend() {
    let data = vars("x\tg\ty\n1\tB\t5\n", STYLES);
    let expected = r#"draw chart([0,120],[200,220])
        | scatter(x=[1],y=[5],stroke="warm",mark="Diamond",legend="B");
        draw chart([0,0],[200,100])
        | scatter(x=[1],y=[5],stroke="warm",mark="Diamond");"#;
    let fig = compile_with(programs().1, &data).unwrap();
    let expected = svg::to_svg(&compile_with(expected, &data).unwrap());
    assert_eq!(svg::to_svg(&fig), expected);
}

#[test]
fn topic_breaks_ties_using_each_panels_own_value() {
    let draw = |rows: &str| {
        let table = table::read(rows).unwrap();
        compile_with(topic(), &Vars::from([("groups".into(), table.rows)])).unwrap()
    };
    let a = "3850\t27\t52\t723\t688";
    let b = "3850\t15\t55\t840\t550";
    let rows =
        |a, b| format!("kb\tneg\tpos\tnneg\tnpos\n3750\t22\t51\t600\t700\n{a}\n{b}\n");
    let fig = draw(&rows(a, b));
    let reversed = draw(&rows(b, a));
    let mut lines = 0;
    for item in &fig.items {
        if let Item::Line { pts, .. } = item
            && pts.len() == 3
            && close(pts[1].x, pts[2].x)
        {
            assert!(pts[1].y < pts[2].y, "{pts:?}");
            lines += 1;
        }
    }
    assert_eq!(lines, 4);
    assert_eq!(svg::to_svg(&fig), svg::to_svg(&reversed));
}
