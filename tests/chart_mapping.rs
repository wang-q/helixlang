//! Long-format chart rows with a keyed group style table.

use helixlang::{Item, Style, Vars, compile_with, palette, svg, table};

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

fn mapped(pick: &str) -> String {
    format!(
        r#"{pick}
(g => row_by_key(@styles, @g)) as @style;
map(unique(map(@rows, r => @r:g)), g => row_by_key(@styles, @g)) as @known;
map(@styles, r => @r:key) as @order;
reduce(filter(@order, g => count(@pick(@g)) > 0), chart([0,0],[200,100]), (c,k) =>
    @c
    | line(data=@pick(@k), x="x", y="y",
        stroke=@style(@k):ink, legend=@style(@k):legend)
    | scatter(data=@pick(@k), x="x", y="y",
        stroke=@style(@k):ink, mark=@style(@k):mark)) as @top;
each if(count(filter(@order, g => count(@pick(@g)) > 0)) > 0, [0], []) as @i {{
    draw @top;
}}
filter(["B"], g => count(@pick(@g)) > 0) as @lower;
reduce(@lower, chart([0,120],[200,220]), (c,k) =>
    @c
    | line(data=@pick(@k), x="x", y="y", stroke=@style(@k):ink)
    | scatter(data=@pick(@k), x="x", y="y",
        stroke=@style(@k):ink, mark=@style(@k):mark)) as @bottom;
each if(count(@lower) > 0, [0], []) as @i {{
    draw @bottom;
}}"#,
        pick = pick
    )
}

fn explicit(pick: &str) -> String {
    format!(
        r#"{pick}
draw chart([0,0],[200,100])
    | line(data=@pick("A"), x="x", y="y", stroke="accent", legend="A")
    | scatter(data=@pick("A"), x="x", y="y", stroke="accent", mark="Circle")
    | line(data=@pick("B"), x="x", y="y", stroke="warm", legend="B")
    | scatter(data=@pick("B"), x="x", y="y", stroke="warm", mark="Diamond");
draw chart([0,120],[200,220])
    | line(data=@pick("B"), x="x", y="y", stroke="warm")
    | scatter(data=@pick("B"), x="x", y="y", stroke="warm", mark="Diamond");"#,
        pick = pick
    )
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
    let expected = svg::to_svg(&compile_with(&explicit(PICK_XY), &data).unwrap());
    let source = mapped(PICK_XY);
    let fig = compile_with(&source, &data).unwrap_or_else(|d| panic!("{source}: {d:?}"));
    assert_eq!(svg::to_svg(&fig), expected);
    assert_eq!(labels(&fig), ["A", "B"]);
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
                Some(*style)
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
    assert_eq!(errs[0].line, 3, "{errs:?}");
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
    assert!(a_line.iter().all(|p| p.y < 40.), "{a_line:?}");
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
        warm_lines.iter().all(|pts| pts.iter().all(|p| p.y > 40.)),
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
