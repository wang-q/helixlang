//! The public grouping library must work without any of the design prototypes.
use helixlang::{Font, Vars, compile_files, compile_with, execute, svg, table};

const LIB: &str = include_str!("../library/groups.hxs");
const DATA: &str = include_str!("../docs/topics/shared.tsv");

fn example() -> &'static str {
    include_str!("../docs/INTEGRATIONS.md")
        .split_once("### 分组库\n")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0
}

fn project(
    src: &str,
) -> Result<helixlang::SourceMappedFigure, Vec<helixlang::FileDiag>> {
    let files = [
        ("main.hxs".into(), src.into()),
        ("lib/groups.hxs".into(), LIB.into()),
    ]
    .into();
    let vars = Vars::from([("shared".into(), table::read(DATA).unwrap().rows)]);
    compile_files("main.hxs", &files, &vars, Font::builtin())
}

fn call(expr: &str) -> String {
    format!("import('lib/groups.hxs') as @groups;\n{expr}")
}

#[test]
fn split_checks_all_styles_and_keeps_the_input_order() {
    for (expr, want) in [
        ("map(@groups,([name,f])=>@name)", r#"["split"]"#),
        ("@groups:split([],[], 'k')", "[]"),
        ("@groups:split(null,[], 'k')", "null"),
        ("@groups:split([],null, 'k')", "null"),
        ("@groups:split([],[[['key','A']]], 'k')", "[]"),
        (
            r#"[[["k","B"],["v",3]],[["k","A"],["v",1]],[["k","B"],["v",2]],[["k","B"],["v",3]]] as @rows;
        [[["key","A"],["label","a"]],[["key","C"]],[["key","B"],["label","b"]]] as @styles;
        map(@groups:split(@rows,@styles,"k"),p => [@p:style:label,map(@p:rows,r=>@r:v)])"#,
            r#"[["a",[1]],["b",[3,2,3]]]"#,
        ),
    ] {
        let result = project(&call(expr)).unwrap();
        assert_eq!(result.execution().result, execute(want).unwrap().result);
        assert!(!result.execution().bindings().contains_key("indexed"));
    }
}

#[test]
fn invalid_keys_report_the_library_and_caller() {
    for (args, reason) in [
        ("[],[[['key','A']],[['key','A']]]", "zip_strict"),
        ("[],[[['key','A']],[['key',1]]]", "group_by"),
        ("[],[[['ink','A']]]", "group_by"),
        ("[[['k','A']],[['k',1]]],[[['key','A']]]", "group_by"),
        ("[[['other','A']]],[]", "group_by"),
        (
            "[[['k','B']],[['k','C']]],[[['key','A']],[['key','Z']]]",
            "no row `B`",
        ),
        ("[[['k','B']]],[[['key','A']]]", "no row `B`"),
    ] {
        let errors = project(&call(&format!("@groups:split({args},'k')"))).unwrap_err();
        let e = &errors[0];
        assert_eq!(e.file, "lib/groups.hxs");
        assert!(
            e.diag.msg.contains(reason) && e.diag.msg.contains("main.hxs:2:"),
            "{errors:?}"
        );
    }
}

#[test]
fn shared_table_matches_two_explicit_series() {
    let mapped = project(example()).unwrap();
    let expected = compile_with(
        r#"draw chart([0,0],[300,120])
        | line(x=[2,3,4],y=[4,6,7],error=[1,2,1],stroke="warm",legend="bottom")
        | line(x=[1,2,3],y=[2,5,8],error=[1,1,2],stroke="accent",legend="top");"#,
        &Vars::new(),
    )
    .unwrap();
    assert_eq!(svg::to_svg(mapped.figure()), svg::to_svg(&expected));
    assert!(
        mapped
            .origins()
            .iter()
            .all(|o| o.line == example().lines().count() as u32)
    );
}

#[test]
fn drawing_errors_stay_in_the_entry() {
    let src = example();
    for (program, line, message) in [
        (src.replace("warm", "unknown-color"), 9, "No color named"),
        (
            src.replace(
                r#""line",options("#,
                r#""scatter",options(mark="unknown-mark","#,
            ),
            9,
            "Unknown mark shape",
        ),
        (src.replace(r#"y="y""#, r#"y="junk""#), 11, "column `junk`"),
        (
            src.replace(r#"error="err""#, "error=[-1,1,1]"),
            11,
            "nonnegative error",
        ),
        (
            src.replace("[300,120])", "[300,120],y_axis=options(logarithmic=true))")
                .replace(r#"error="err""#, "error=[4,1,1]"),
            11,
            "positive limits",
        ),
    ] {
        let errors = project(&program).unwrap_err();
        let first = &errors[0];
        assert_eq!(first.file, "main.hxs");
        assert_eq!(first.diag.line, line);
        assert!(first.diag.msg.contains(message), "{errors:?}");
    }
}

#[cfg(feature = "cli")]
#[test]
fn standalone_example_needs_only_the_declared_files() {
    use std::{fs, process::Command};
    let dir = std::env::temp_dir().join(format!("hxs-groups-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("main.hxs"), example()).unwrap();
    fs::write(dir.join("shared.tsv"), DATA).unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_hxs"))
            .current_dir(&dir)
            .args(["main.hxs", "--data", "shared.tsv"])
            .output()
            .unwrap()
    };
    let missing = run();
    let diag = String::from_utf8(missing.stderr).unwrap();
    assert!(
        !missing.status.success()
            && diag.contains("main.hxs:1:8")
            && diag.contains("lib/groups.hxs"),
        "{diag}"
    );
    fs::create_dir(dir.join("lib")).unwrap();
    fs::write(dir.join("lib/groups.hxs"), LIB).unwrap();
    let output = run();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        fs::read_to_string(dir.join("main.svg")).unwrap(),
        svg::to_svg(project(example()).unwrap().figure())
    );
    fs::remove_dir_all(dir).unwrap();
}

fn grid(rows: usize) -> Result<helixlang::SourceMappedFigure, Vec<helixlang::FileDiag>> {
    use std::fmt::Write;
    let entry = include_str!("../docs/INTEGRATIONS.md")
        .split_once("### 分组绘制数值表\n")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let files = [
        ("main.hxs".into(), entry.into()),
        ("lib/groups.hxs".into(), LIB.into()),
    ]
    .into();
    let mut vars = Vars::new();
    for (offset, name) in ["left", "middle", "right"].iter().copied().enumerate() {
        let mut data = String::from("x\ty\n");
        for i in (offset..rows).step_by(3) {
            writeln!(data, "{}\t{}", i % 1000, i / 1000).unwrap();
        }
        vars.insert(
            name.into(),
            helixlang::Var::Columns(name.into(), table::read_columns(&data).unwrap()),
        );
    }
    compile_files("main.hxs", &files, &vars, Font::builtin())
}

#[test]
fn grouped_tables_follow_style_then_table_order() {
    let expected = helixlang::compile("draw chart([0,0],[1000,1000],x_axis=options(min=0,max=999),y_axis=options(min=0,max=999))
        | scatter(x=[1,4],y=[0,0],stroke='warm')
        | scatter(x=[0,3],y=[0,0],stroke='accent')
        | scatter(x=[2,5],y=[0,0],stroke='accent');").unwrap();
    assert_eq!(
        svg::to_svg(grid(6).unwrap().figure()),
        svg::to_svg(&expected)
    );
}

#[test]
#[ignore = "checks a million numeric points across three tables"]
fn grouped_grid_checks_every_center_and_the_combined_limit() {
    let fig = grid(1_000_000).unwrap();
    let batches: Vec<_> = fig
        .figure()
        .items
        .iter()
        .filter_map(|it| match it {
            helixlang::Item::Markers(m) => Some(m.centers()),
            _ => None,
        })
        .collect();
    assert_eq!(batches.len(), 3);
    for (points, offset) in batches.iter().zip([1, 0, 2]) {
        let indices = (offset..1_000_000).step_by(3);
        assert_eq!(points.len(), indices.len());
        for (p, i) in points.iter().zip(indices) {
            assert!((p.x - 1000. * (i % 1000) as f32 / 999.).abs() < 0.001);
            assert!((p.y - 1000. * (i / 1000) as f32 / 999.).abs() < 0.001);
        }
    }
    let errors = grid(1_000_001).unwrap_err();
    assert!(
        errors[0]
            .diag
            .msg
            .contains("exceed 1000000 rows per figure"),
        "{errors:?}"
    );
}
