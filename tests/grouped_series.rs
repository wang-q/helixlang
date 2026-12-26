//! Execute the large-data design examples against the original chart programs.
use helixlang::{Font, Vars, compile_files, compile_with, svg, table};

const OLD: &str = include_str!("../docs/design/19-layered-graphics.md");
const NEW: &str = include_str!("../docs/design/20-large-data-graphics.md");

fn block<'a>(doc: &'a str, heading: &str) -> &'a str {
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

fn run(
    body: &str,
    vars: &Vars,
) -> Result<helixlang::SourceMappedFigure, Vec<helixlang::FileDiag>> {
    let files = [
        ("main.hxs".into(), body.into()),
        (
            "lib/series.hxs".into(),
            block(OLD, "### 方案一 按组追加系列").into(),
        ),
        (
            "lib/prepared.hxs".into(),
            block(OLD, "### 方案二 先取组，再分别绘制整层").into(),
        ),
        (
            "lib/batch.hxs".into(),
            block(NEW, "### 一次组装系列").into(),
        ),
    ]
    .into();
    compile_files("main.hxs", &files, vars, Font::builtin())
}

fn inputs(n: usize, g: usize) -> Vars {
    let mut rows = String::from("t\tk\tz\n");
    let mut styles = String::from("key\tink\tmark\tlegend\n");
    for i in 0..n {
        rows.push_str(&format!("{i}\tK{}\t{}\n", i % g, i % 7));
    }
    for i in 0..g {
        styles.push_str(&format!("K{i}\taccent\tCircle\tItem{i}\n"));
    }
    Vars::from([
        ("rows".into(), table::read(&rows).unwrap().rows),
        ("styles".into(), table::read(&styles).unwrap().rows),
    ])
}

#[test]
fn both_orders_match_their_original_series_and_scale_to_128_groups() {
    for (heading, start, mode) in [
        ("### 入口一 乱序", "@series:present", "by_group"),
        ("保存下面的入口为 `alt.hxs`", "@prepared:split", "by_layer"),
    ] {
        let old = block(OLD, heading);
        let old = format!(
            "{}\n{}",
            old.lines().next().unwrap(),
            &old[old.find(start).unwrap()..]
        );
        let new = block(NEW, "### 两种覆盖次序").replace("by_group", mode);
        for (n, g) in [(3, 2), (8, 2), (64, 32), (256, 8), (1024, 32), (1024, 128)] {
            let vars = inputs(n, g);
            let mapped = run(&new, &vars).unwrap();
            let actual = svg::to_svg(mapped.figure());
            if n == 1024 {
                assert_eq!(mapped.figure().items.len(), n + 28 + 3 * g);
                assert_eq!(actual.matches(" C ").count(), 4 * (n + g));
                assert_eq!(actual.matches(">Item").count(), g);
                let lines: Vec<_> = mapped
                    .figure()
                    .items
                    .iter()
                    .filter_map(|item| match item {
                        helixlang::Item::Line { pts, .. } if pts.len() > 2 => Some(pts),
                        _ => None,
                    })
                    .collect();
                assert_eq!(lines.len(), g);
                for (k, pts) in lines.iter().enumerate() {
                    assert_eq!(pts.len(), n / g);
                    for (i, p) in pts.iter().enumerate() {
                        let row = i * g + k;
                        assert!(
                            (p.x - 200. * row as f32 / (n - 1) as f32).abs() < 0.001
                        );
                        assert!((p.y - 20. * (row % 7) as f32).abs() < 0.001);
                    }
                }
            } else {
                assert_eq!(actual, svg::to_svg(run(&old, &vars).unwrap().figure()));
            }
        }
    }
}

#[test]
fn panels_match_the_independent_topic() {
    let data = include_str!("../docs/topics/groups.tsv");
    let (header, rows) = data.split_once('\n').unwrap();
    let reversed = format!(
        "{header}\n{}",
        rows.lines().rev().collect::<Vec<_>>().join("\n")
    );
    let vars = |text| Vars::from([("groups".into(), table::read(text).unwrap().rows)]);
    let old = block(include_str!("../docs/topics/groups.md"), "### 长表与样式表");
    let body = block(NEW, "### 共用一次分组");
    let expected = compile_with(old, &vars(data)).unwrap();
    for text in [data, &reversed] {
        assert_eq!(
            svg::to_svg(run(body, &vars(text)).unwrap().figure()),
            svg::to_svg(&expected)
        );
    }
}

#[test]
fn unknown_groups_keep_the_library_diagnostic() {
    let mut vars = inputs(8, 2);
    vars.insert("styles".into(), inputs(1, 1).remove("styles").unwrap());
    let errors = run(block(NEW, "### 两种覆盖次序"), &vars).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.file == "lib/series.hxs" && e.diag.msg.contains("K1")),
        "{errors:?}"
    );
}

#[test]
fn style_order_ties_and_unused_styles() {
    let body = block(NEW, "### 两种覆盖次序");
    let mut vars = inputs(3, 2);
    let data = "t\tk\tz\n2\tK0\t4\n1\tK1\t3\n2\tK0\t2";
    let styles = "key\tink\tmark\tlegend\nunused\taccent\tCircle\tHidden\nK1\twarm\tDiamond\tSame\nK0\taccent\tCircle\tSame";
    vars.insert("rows".into(), table::read(data).unwrap().rows);
    vars.insert("styles".into(), table::read(styles).unwrap().rows);
    let actual = svg::to_svg(run(body, &vars).unwrap().figure());
    let expected=helixlang::compile("draw chart([0,0],[200,120]) | scatter(x=[1],y=[3],stroke='warm',width=2,mark='Diamond',legend='Same') | line(x=[2,2],y=[2,4],stroke='accent',width=2) | scatter(x=[2,2],y=[2,4],stroke='accent',width=2,mark='Circle',legend='Same');").unwrap();
    assert_eq!(actual, svg::to_svg(&expected));
    assert_eq!(actual.matches(">Same</text>").count(), 2);
    vars.insert(
        "styles".into(),
        table::read(&format!("{styles}\nunused\taccent\tCircle\tAgain"))
            .unwrap()
            .rows,
    );
    let errors = run(body, &vars).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.file == "lib/series.hxs" && e.diag.msg.contains("zip_strict")),
        "{errors:?}"
    );
}

#[test]
fn empty_input_preserves_empty_groups_and_rejects_empty_chart() {
    let body = block(NEW, "### 两种覆盖次序");
    let mut vars = inputs(1, 1);
    vars.insert("rows".into(), helixlang::Var::Records(vec![]));
    let count = format!(
        "{}count(@parts)",
        body.split_once("@batch:series").unwrap().0
    );
    assert_eq!(
        run(&count, &vars).unwrap().execution().result,
        Some(helixlang::expr::Value::Int(0))
    );
    let errors = run(body, &vars).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.file == "main.hxs" && e.diag.msg.contains("series")),
        "{errors:?}"
    );
}
