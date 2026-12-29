//! Compare the embedded marks with project overrides and inline shapes.
use helixlang::{Font, Vars, compile_files, compile_with, expr::Value, svg, table};

use helixlang_engine::test_support::bundled_source;
const IMPORT: &str = r#"import("plot.hxs") as @plot;"#;
fn example(index: usize) -> &'static str {
    include_str!("../docs/INTEGRATIONS.md")
        .split_once("### 点标记\n")
        .unwrap()
        .1
        .split("```hxs\n")
        .nth(index)
        .unwrap()
        .split_once("\n```")
        .unwrap()
        .0
        .strip_prefix(IMPORT)
        .unwrap()
        .strip_prefix('\n')
        .unwrap()
}

fn project(
    body: &str,
) -> Result<helixlang::SourceMappedFigure, Vec<helixlang::FileDiag>> {
    let files = [("main.hxs".into(), format!("{IMPORT}\n{body}"))].into();
    compile_files("main.hxs", &files, &Vars::new(), Font::builtin())
}

fn compare(body: &str, lib: &str, inline: &str, vars: &Vars) -> String {
    let files = [
        (
            "main.hxs".into(),
            format!(
                "import('./marks.hxs') as @marks;\n{IMPORT}\n{}",
                body.replace("@plot:geom:", "@marks:")
            ),
        ),
        ("marks.hxs".into(), lib.into()),
    ]
    .into();
    let mapped = compile_files("main.hxs", &files, vars, Font::builtin()).unwrap();
    let actual = svg::to_svg(mapped.figure());
    assert_eq!(actual, svg::to_svg(&compile_with(inline, vars).unwrap()));
    actual
}

fn inline_legend() -> &'static str {
    include_str!("../docs/spec/chart.md")
        .split_once("## 复合图例\n")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0
}

fn linked_example() -> String {
    inline_legend().replace(
        r#"group([circle([0,0],3,fill="accent")])"#,
        r#"@plot:geom:dot("accent",3)"#,
    )
}

#[test]
fn linked_legend_uses_the_imported_mark_once_per_point_and_row() {
    let body = linked_example();
    let mapped = project(&body).unwrap();
    let expected = helixlang::compile(inline_legend()).unwrap();
    assert_eq!(svg::to_svg(mapped.figure()), svg::to_svg(&expected));
    let origins = mapped.origins();
    assert_eq!(
        origins[origins.len() - 9..]
            .iter()
            .map(|o| o.line)
            .collect::<Vec<_>>(),
        [6, 7, 7, 7, 8, 8, 6, 8, 8]
    );
}

#[test]
fn private_helpers_stay_local() {
    let result = project("is_null(@plot:geom:disk)").unwrap();
    assert_eq!(result.execution().result, Some(Value::Bool(true)));
    assert!(result.execution().bindings().is_empty());
}

#[test]
fn changing_one_library_updates_both_drawings() {
    let vars = Vars::new();
    for color in ["text", "warm", "text"] {
        let lib = bundled_source("geom/marks.hxs")
            .unwrap()
            .replace(r#"stroke="text""#, &format!(r#"stroke="{color}""#));
        let pair = format!(
            r#"draw circle([10,10],3,fill="accent");
draw circle([30,10],6,fill="warm");
draw line([28,10],[32,10],stroke="{color}");"#
        );
        compare(example(1), &lib, &pair, &vars);
        for (half, x, label) in [
            (2, 226., 242),
            (8, 226., 242),
            (14, 230.5, 251),
            (-2, 226., 242),
        ] {
            let body = example(2).replace(",3,2)", &format!(",3,{half})"));
            let inline = format!(
                r#"draw chart([0,0],[200,100])
 | scatter(x=[1,2],y=[3,5],mark=group([circle([0,0],3,fill="accent"),line([{},0],[{half},0],stroke="{color}")]),legend="A");"#,
                -half
            );
            let svg = compare(&body, &lib, &inline, &vars);
            for (cx, cy) in [(0., "-0"), (200., "-100"), (x, "-90.4")] {
                assert!(svg.contains(&format!(r#"<circle cx="{cx}" cy="{cy}" r="3""#)));
                assert!(svg.contains(&format!(
                    "M {} {cy} L {} {cy}",
                    cx - half as f64,
                    cx + half as f64
                )));
            }
            assert!(svg.contains(&format!(r#"<text x="{label}" y="-86""#)));
        }
    }
}

#[test]
fn grouped_panels_match_the_published_example_in_both_orders() {
    let bundled = include_str!("../docs/topics/groups.md")
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    assert!(bundled.contains(IMPORT));
    let body = bundled.replace(IMPORT, "");
    let tsv = include_str!("../docs/topics/groups/groups.tsv");
    let (header, rows) = tsv.split_once('\n').unwrap();
    let reversed = format!(
        "{header}\n{}",
        rows.lines().rev().collect::<Vec<_>>().join("\n")
    );
    for data in [tsv, &reversed] {
        let vars = Vars::from([("groups".into(), table::read(data).unwrap().rows)]);
        compare(
            &body,
            bundled_source("geom/marks.hxs").unwrap(),
            bundled,
            &vars,
        );
    }
}

#[test]
fn errors_keep_the_definition_or_the_consuming_statement() {
    project(&example(1).replace(",6,2)", ",6,0)")).unwrap();
    for (body, reason) in [
        (example(2).replace(",3,2)", ",3,0)"), "item 2"),
        (
            example(2).replace("accent", "not-a-color"),
            "No color named",
        ),
        (example(2).replace("mark=@mark", "mark=group([])"), "mark"),
        (
            example(2).replace("mark=@mark", "mark=@mark | with(at=[1,2])"),
            "mark",
        ),
        (
            "each range(0,4097) as @i { draw @plot:geom:dot('accent',3); }".into(),
            "4096",
        ),
    ] {
        let err = project(&body).unwrap_err();
        let file = if reason == "No color named" {
            "std:geom/marks.hxs"
        } else {
            "main.hxs"
        };
        assert_eq!(err[0].file, file);
        assert!(err[0].diag.msg.contains(reason), "{err:?}");
    }
    let err = project("draw @plot:geom:barred('accent',3,'bad');").unwrap_err();
    assert_eq!(err[0].file, "std:geom/marks.hxs");
    assert!(
        err[0].diag.msg.contains("called at main.hxs:2:23"),
        "{err:?}"
    );
}

#[cfg(feature = "cli")]
#[test]
fn standalone_project_matches_rust_and_reports_a_missing_library() {
    use std::{fs, process::Command};
    let dir = std::env::temp_dir().join(format!("hxs-marks-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_hxs"))
            .current_dir(&dir)
            .arg("main.hxs")
            .output()
            .unwrap()
    };
    let linked = linked_example();
    for body in [example(1), example(2), &linked] {
        fs::write(dir.join("main.hxs"), format!("{IMPORT}\n{body}")).unwrap();
        let output = run();
        assert!(output.status.success(), "{output:?}");
        let expected = project(body).unwrap();
        assert_eq!(
            fs::read_to_string(dir.join("main.svg")).unwrap(),
            svg::to_svg(expected.figure())
        );
    }
    let missing = linked.replace(r#",legend="A""#, "");
    let error = &project(&missing).unwrap_err()[0];
    assert_eq!(
        (error.file.as_str(), error.diag.line, error.diag.col),
        ("main.hxs", 6, 63)
    );
    fs::write(dir.join("main.hxs"), format!("{IMPORT}\n{missing}")).unwrap();
    let output = run();
    let diag = String::from_utf8(output.stderr).unwrap();
    assert!(
        !output.status.success()
            && diag.contains("main.hxs:6:63")
            && diag.contains(&error.diag.msg),
        "{diag}"
    );
    fs::write(dir.join("main.hxs"), "import('./marks.hxs') as @marks;").unwrap();
    let failure = run();
    assert!(!failure.status.success());
    let diag = String::from_utf8(failure.stderr).unwrap();
    assert!(
        diag.contains("main.hxs:1:8") && diag.contains("marks.hxs"),
        "{diag}"
    );
    fs::remove_dir_all(dir).unwrap();
}
