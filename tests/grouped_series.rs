//! Execute the large-data design examples against the original chart programs.
use helixlang::{
    Font, Vars, WorkProfile, compile_with, compile_with_loader_and_profile, svg, table,
};

const LIBRARIES: &str = include_str!("../docs/INTEGRATIONS.md");
const GROUPS: &str = include_str!("../docs/topics/groups.md");
const SCALE: &str = include_str!("../docs/maintenance/large-data-graphics.md");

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

fn public_split(program: &str) -> String {
    format!(
        "import('lib/groups.hxs') as @by;\n{}",
        program.replace("@batch:split", "@by:split")
    )
}

fn run(
    body: &str,
    vars: &Vars,
) -> Result<helixlang::SourceMappedFigure, Vec<helixlang::FileDiag>> {
    run_profiled(body, vars, None)
}

fn run_profiled(
    body: &str,
    vars: &Vars,
    profile: Option<&mut WorkProfile>,
) -> Result<helixlang::SourceMappedFigure, Vec<helixlang::FileDiag>> {
    let files: std::collections::BTreeMap<String, String> = [
        (
            "lib/groups.hxs".into(),
            include_str!("../library/groups.hxs").into(),
        ),
        (
            "lib/marks.hxs".into(),
            include_str!("../library/marks.hxs").into(),
        ),
        (
            "lib/series.hxs".into(),
            block(SCALE, "### 方案一 按组追加系列").into(),
        ),
        (
            "lib/prepared.hxs".into(),
            block(SCALE, "### 方案二 先取组，再分别绘制整层").into(),
        ),
        (
            "lib/series_rows.hxs".into(),
            block(SCALE, "### 最后附上数据行").into(),
        ),
        (
            "lib/batch.hxs".into(),
            block(SCALE, "### 一次组装系列").into(),
        ),
    ]
    .into();
    compile_with_loader_and_profile(
        "main.hxs",
        body,
        vars,
        Font::builtin(),
        |id| Ok(id.into()),
        |id| Ok(files[id].clone()),
        profile,
    )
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
fn connections_pair_rows_while_colors_follow_signal_columns() {
    let source = block(GROUPS, "## 同一位置的两种信号");
    let rows = table::read(include_str!("../docs/topics/groups.tsv"))
        .unwrap()
        .rows;
    let actual = compile_with(source, &Vars::from([("groups".into(), rows)])).unwrap();
    let expected = helixlang::compile(r##"
        draw rect([-46,-34],[410,118], fill="bg");
        draw chart([0,0],[300,100],x_axis=options(min=3700,max=4300),
            y_axis=options(min=10,max=60,ticks=options(step=10,suffix="%")))
            | line(x=[3750,3750],y=[23.5918,54.7143],stroke="#808080")
            | line(x=[3850,3850],y=[27.4647,52.7922],stroke="#808080")
            | line(x=[3950,3950],y=[28.5939,54.5483],stroke="#808080")
            | line(x=[4050,4050],y=[20.839,46.924],stroke="#808080")
            | line(x=[4150,4150],y=[23.8185,52.5566],stroke="#808080")
            | scatter(x=[3750,3850,3950,4050,4150],y=[23.5918,27.4647,28.5939,20.839,23.8185],
                      stroke="accent",legend="Signal -1")
            | scatter(x=[3750,3850,3950,4050,4150],y=[54.7143,52.7922,54.5483,46.924,52.5566],
                      stroke="warm",mark="Diamond",legend="Signal +1");"##).unwrap();
    assert_eq!(svg::to_svg(&actual), svg::to_svg(&expected));
}

#[test]
fn a_singleton_can_lead_the_legend_in_either_layer_order() {
    let source = block(LIBRARIES, "#### 单点组排在图例第一行");
    let line = r#" | line(x=[1,3],y=[2,4],stroke="accent",dash=[5,3])"#;
    let chart = "draw chart([0,0],[200,120])";
    for (input, x, y) in [
        ("@rows", "[3,1]", "[4,2]"),
        ("reverse(@rows)", "[1,3]", "[2,4]"),
    ] {
        let source =
            source.replace("@rows | @by:split", &format!("{input} | @by:split"));
        let dots = format!(
            r#" | scatter(x=[1],y=[5],stroke="warm",legend="B")
                | scatter(x={x},y={y},stroke="accent",legend="A")"#
        );
        for (order, expected) in [
            ("@lines,@dots", format!("{chart}{line}{dots};")),
            ("@dots,@lines", format!("{chart}{dots}{line};")),
        ] {
            let program = source.replace("@lines,@dots", order);
            let actual = run(&program, &Vars::new()).unwrap();
            let fixed = helixlang::compile(&expected).unwrap();
            assert_eq!(svg::to_svg(actual.figure()), svg::to_svg(&fixed));
        }
    }
}

#[test]
fn linking_computed_items_keeps_the_singleton_first_and_the_unused_key_absent() {
    use helixlang::Item;

    let original = block(LIBRARIES, "#### 单点组排在图例第一行");
    let source = original.replace(
        "stroke=@p:style:ink",
        r#"stroke=@p:style:ink,legend_key=["signal",@p:style:key]"#,
    );
    for order in ["@lines,@dots", "@dots,@lines"] {
        for input in ["@rows", "reverse(@rows)"] {
            let program = source
                .replace("@lines,@dots", order)
                .replace("@rows | @by:split", &format!("{input} | @by:split"));
            let result = run(&program, &Vars::new()).unwrap();
            let items = &result.figure().items;
            let mut labels =
                items.iter().enumerate().filter_map(|(i, item)| match item {
                    Item::Text { text, pos, .. } if pos.x > 200. => {
                        Some((i, text.as_str()))
                    }
                    _ => None,
                });
            let (b, "B") = labels.next().unwrap() else {
                panic!("expected B first")
            };
            let (a, "A") = labels.next().unwrap() else {
                panic!("expected A second")
            };
            assert_eq!(labels.next(), None);
            assert!(matches!(items[b - 1], Item::Path { .. }));
            let (line, dot) = if order.starts_with("@lines") {
                (&items[a - 2], &items[a - 1])
            } else {
                (&items[a - 1], &items[a - 2])
            };
            assert!(matches!(dot, Item::Path { .. }));
            assert!(matches!(line, Item::Line { style, .. }
                if style.dash.unwrap().parts() == [5., 3.]));
            let draw = program
                .lines()
                .position(|s| s.starts_with("draw concat"))
                .unwrap()
                + 1;
            assert!(result.origins().iter().all(|o| o.line as usize == draw));
        }
    }
}

#[test]
fn routes_keep_order_and_identity_when_inks_match() {
    use helixlang::{Item, P};

    let src = block(LIBRARIES, "#### 两条同色路线与返回点");
    let actual = run(src, &Vars::new()).unwrap();
    let expected = helixlang::compile(
        r#"
        draw chart([0,0],[250,150])
            | line(x=[1,4,2],y=[2,5,6],stroke="text")
            | line(x=[1,3],y=[4,3],stroke="text")
            | scatter(x=[0,5],y=[1,4],stroke="warm");"#,
    )
    .unwrap();
    assert_eq!(svg::to_svg(actual.figure()), svg::to_svg(&expected));
    let original = helixlang::compile(block(
        include_str!("../docs/spec/chart.md"),
        "### 不同表共用位置尺度",
    ))
    .unwrap();
    let route = [P::new(50., 30.), P::new(200., 120.), P::new(100., 150.)];
    assert!(
        original
            .items
            .iter()
            .any(|i| matches!(i, Item::Line { pts, .. } if pts == &route))
    );
}

#[test]
fn pooled_and_group_means_are_independent_of_color() {
    let source = block(LIBRARIES, "#### 同一位置的总体和分组均值");
    let expected = r#"draw chart([0,0],[200,200],
        x_axis=options(min=0,max=2),y_axis=options(min=0,max=100))
        | scatter(x=[1],y=[35],stroke="text",mark="Diamond",legend="All")
        | scatter(x=[1],y=[50.5],stroke="accent",legend="A")
        | scatter(x=[1],y=[4],stroke="warm",legend="B");"#;
    for ink in ["warm", "accent"] {
        let actual = run(&source.replace("warm", ink), &Vars::new()).unwrap();
        let fixed = helixlang::compile(&expected.replace("warm", ink)).unwrap();
        assert_eq!(svg::to_svg(actual.figure()), svg::to_svg(&fixed));
    }
}

#[test]
fn panel_and_group_keys_keep_their_boundaries() {
    let source = block(LIBRARIES, "#### 两列文本不能直接用分隔符拼接");
    let actual = run(source, &Vars::new()).unwrap();
    let expected = run(r#"[["A-B","C",2.0],["A","B-C",8.0]]"#, &Vars::new()).unwrap();
    assert_eq!(actual.execution().result, expected.execution().result);
}

#[test]
fn split_pairs_a_thousand_groups_in_reverse_style_order() {
    let vars = inputs(1024, 1024);
    let src = r#"import("lib/groups.hxs") as @by;
        map(@by:split(@rows,reverse(@styles),"k"),
            p => [@p:style:key,first(@p:rows):k])"#;
    let output = run(src, &vars).unwrap();
    let expected = run("map(reverse(@styles),s => [@s:key,@s:key])", &vars).unwrap();
    assert_eq!(output.execution().result, expected.execution().result);
}

#[test]
fn grouped_and_layered_trials_differ_when_b_gets_a_line() {
    let grouped = block(SCALE, "### 入口一 乱序");
    let layered = block(SCALE, "#### 先画全部折线");
    let chart = "draw chart([0,0],[200,120])";
    let line_a = " | line(x=[1,3],y=[2,4],stroke='accent',width=2)";
    let dots_a =
        " | scatter(x=[1,3],y=[2,4],stroke='accent',width=2,mark='Circle',legend='A')";
    let line_b = " | line(x=[1,3],y=[2,5],stroke='warm',width=2)";
    let dots_b =
        " | scatter(x=[1,3],y=[2,5],stroke='warm',width=2,mark='Diamond',legend='B')";
    let singleton =
        " | scatter(x=[1],y=[5],stroke='warm',width=2,mark='Diamond',legend='B')";
    let three =
        helixlang::compile(&format!("{chart}{line_a}{dots_a}{singleton};")).unwrap();
    assert_eq!(three.items.len(), 34);
    for (source, middle) in [
        (grouped, format!("{dots_a}{line_b}")),
        (layered, format!("{line_b}{dots_a}")),
    ] {
        let original = run(source, &Vars::new()).unwrap();
        assert_eq!(svg::to_svg(original.figure()), svg::to_svg(&three));
        let variant = source.replace(
            r#"[["t",1],["k","B"],["z",5]]"#,
            r#"[["t",1],["k","B"],["z",2]],[["t",3],["k","B"],["z",5]]"#,
        );
        let actual = run(&variant, &Vars::new()).unwrap();
        let four =
            helixlang::compile(&format!("{chart}{line_a}{middle}{dots_b};")).unwrap();
        assert_eq!(actual.figure().items.len(), 36);
        assert_eq!(svg::to_svg(actual.figure()), svg::to_svg(&four));
    }
}

#[test]
fn both_orders_match_their_original_series_and_scale_to_128_groups() {
    for (heading, start, mode) in [
        ("### 入口一 乱序", "@series:present", "by_group"),
        ("#### 先画全部折线", "@prepared:split", "by_layer"),
    ] {
        let old = block(SCALE, heading);
        let old = format!(
            "{}\n{}",
            old.lines().next().unwrap(),
            &old[old.find(start).unwrap()..]
        );
        let new = block(SCALE, "### 两种覆盖次序").replace("by_group", mode);
        for (n, g) in [
            (3, 2),
            (8, 2),
            (64, 32),
            (256, 8),
            (1024, 2),
            (1024, 8),
            (1024, 32),
            (1024, 128),
            (2048, 32),
            (4096, 32),
            (8192, 32),
        ] {
            let vars = inputs(n, g);
            let single = block(SCALE, "### 单面板一次求值").replace("by_group", mode);
            let mut profile = WorkProfile::default();
            let mapped = run_profiled(&single, &vars, Some(&mut profile)).unwrap();
            check_charges(&profile);
            let actual = svg::to_svg(mapped.figure());
            if n >= 1024 {
                let mut charges = WorkProfile::default();
                let public =
                    run_profiled(&public_split(&single), &vars, Some(&mut charges))
                        .unwrap();
                assert_eq!(actual, svg::to_svg(public.figure()));
                assert!(charges.charged < profile.charged);
            }
            if n <= 4096 {
                let mut baseline = WorkProfile::default();
                let original = run_profiled(&new, &vars, Some(&mut baseline)).unwrap();
                assert_eq!(actual, svg::to_svg(original.figure()));
                if n >= 1024 {
                    assert!(profile.charged < baseline.charged);
                }
            }
            if n >= 1024 {
                if n == 1024 {
                    assert_eq!(mapped.figure().items.len(), n + 28 + 3 * g);
                }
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
    let old = block(GROUPS, "### 长表与样式表");
    let trial = block(SCALE, "### 入口二 两个面板共用长表");
    let body = block(SCALE, "### 共用一次分组");
    let revised = format!(
        "import('lib/series_rows.hxs') as @series_rows;\n{}",
        body.replace("@batch:series", "@series_rows")
    );
    let expected = compile_with(old, &vars(data)).unwrap();
    // The same bin uses percentages above and window counts below.
    let starts: Vec<_> = expected
        .items
        .iter()
        .filter_map(|item| match item {
            helixlang::Item::Line { pts, .. } if pts.len() == 5 => Some(pts[0]),
            _ => None,
        })
        .collect();
    assert_eq!(starts.len(), 4);
    assert_eq!(starts[0].x, starts[2].x);
    assert!((starts[0].y - (207. + 105. * (23.5918 - 10.) / 50.)).abs() < 0.001);
    assert!((starts[2].y - (46. + 92. * (659. - 400.) / 500.)).abs() < 0.001);
    for text in [data, &reversed] {
        for program in [trial, body, &revised, &public_split(&revised)] {
            assert_eq!(
                svg::to_svg(run(program, &vars(text)).unwrap().figure()),
                svg::to_svg(&expected)
            );
        }
    }
}

#[test]
fn unknown_groups_keep_the_library_diagnostic() {
    let mut vars = inputs(8, 2);
    vars.insert("styles".into(), inputs(1, 1).remove("styles").unwrap());
    let errors = run(block(SCALE, "### 两种覆盖次序"), &vars).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.file == "lib/series.hxs" && e.diag.msg.contains("K1")),
        "{errors:?}"
    );
}

#[test]
fn style_order_ties_and_unused_styles() {
    let body = block(SCALE, "### 单面板一次求值");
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
    let body = block(SCALE, "### 两种覆盖次序");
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

#[test]
fn style_examples_preserve_results_and_drawing_order() {
    let doc = include_str!("../docs/HXS-STYLE.md");
    let data = doc
        .split_once("```tsv\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let mut checked = 0;
    for section in doc.split("\n## H").skip(1) {
        let examples: Vec<_> = section
            .split("```hxs\n")
            .skip(1)
            .map(|s| s.split_once("\n```").unwrap().0)
            .collect();
        assert_eq!(examples.len(), 2);
        let render = |i: usize| {
            let mut vars = Vars::new();
            if section.starts_with("06") {
                let table = if i == 0 {
                    table::read(data).unwrap().rows
                } else {
                    helixlang::Var::Columns(
                        "samples".into(),
                        table::read_columns(data).unwrap(),
                    )
                };
                vars.insert("samples".into(), table);
            }
            let out = helixlang::execute_with(examples[i], &vars).unwrap();
            (out.result, svg::to_svg(&out.figure))
        };
        assert_eq!(render(0), render(1), "{}", section.lines().next().unwrap());
        if section.starts_with("08") {
            let sorted = examples[1]
                .replace("[0,2,1]", "[0,1,2]")
                .replace("[1,3,2]", "[1,2,3]");
            assert_ne!(
                render(0).1,
                svg::to_svg(&helixlang::compile(&sorted).unwrap())
            );
        }
        checked += 1;
    }
    assert_eq!(checked, 8);
}

#[test]
fn pre_split_series_keep_every_vertex() {
    let doc = include_str!("../docs/HXS-STYLE.md");
    let src = block(doc, "## H01");
    let batch = block(doc.split_once(src).unwrap().1, "\n```\n");
    let mut previous = None;
    for k in [2, 8, 32, 128, 256] {
        let build = |body: &str| {
            let mut profile = WorkProfile::default();
            let out = helixlang::execute_with_profile(
                &body.replace("range(0,2)", &format!("range(0,{k})")),
                &Vars::new(),
                Font::builtin(),
                &mut profile,
            )
            .unwrap();
            check_charges(&profile);
            (out.figure, profile)
        };
        let (fig, assembled) = build(batch);
        if let Some((count, cost)) = previous {
            assert_eq!(assembled.sites.len(), count);
            assert!(assembled.charged <= cost * k as u64);
        }
        previous = Some((assembled.sites.len(), assembled.charged.div_ceil(k as u64)));
        let lines: Vec<_> = fig
            .items
            .iter()
            .filter_map(|it| match it {
                helixlang::Item::Line { pts, .. } if pts.len() == 8 => Some(pts),
                _ => None,
            })
            .collect();
        assert_eq!(lines.len(), k);
        for (j, pts) in lines.iter().enumerate() {
            for (i, p) in pts.iter().enumerate() {
                assert!((p.x - 200. * i as f32 / 7.).abs() < 0.001);
                assert!((p.y - 120. * (i + j) as f32 / (k + 6) as f32).abs() < 0.001);
            }
        }
        if k <= 128 {
            let (original, appended) = build(src);
            assert_eq!(svg::to_svg(&fig), svg::to_svg(&original));
            if k >= 32 {
                assert!(assembled.charged < appended.charged);
            }
        }
    }
}

#[test]
fn shared_groups_keep_panel_order_and_uncertainties() {
    let data = include_str!("../docs/topics/shared.tsv");
    let vars = Vars::from([("shared".into(), table::read(data).unwrap().rows)]);
    let prefix = r#"import("lib/batch.hxs") as @batch;
    [[["key","top"]],[["key","absent"]],[["key","bottom"]]] as @styles;
    @batch:split(@shared,@styles,"panel") as @parts;
    "#;
    let original = block(
        include_str!("../docs/topics/shared.md"),
        "## 同一组范围画出两个面板",
    );
    let start = original.find("filter(@shared").unwrap();
    let end = original.find("((rows,panel,x)").unwrap();
    let body = format!(
        "{prefix}{}item(@parts,0):rows as @top; item(@parts,1):rows as @bottom;{}",
        &original[..start],
        &original[end..]
    );
    assert_eq!(
        svg::to_svg(run(&body, &vars).unwrap().figure()),
        svg::to_svg(&compile_with(original, &vars).unwrap())
    );
}

#[test]
fn skewed_groups_keep_singletons_and_the_long_path() {
    let mut vars = inputs(1, 32);
    let mut rows = String::from("t\tk\tz\n");
    for i in 0..1024 {
        rows.push_str(&format!(
            "{i}\tK{}\t{}\n",
            if i < 32 { i } else { 0 },
            i % 7
        ));
    }
    vars.insert("rows".into(), table::read(&rows).unwrap().rows);
    let out = run(block(SCALE, "### 两种覆盖次序"), &vars).unwrap();
    let svg = svg::to_svg(out.figure());
    assert_eq!(svg.matches(">Item").count(), 32);
    assert_eq!(svg.matches(" C ").count(), 4 * (1024 + 32));
    let paths: Vec<_> = out
        .figure()
        .items
        .iter()
        .filter_map(|it| match it {
            helixlang::Item::Line { pts, .. } if pts.len() > 2 => Some(pts.len()),
            _ => None,
        })
        .collect();
    assert_eq!(paths, [993]);
}

#[test]
fn panels_reuse_the_same_series() {
    let vars = inputs(1024, 8);
    let (setup, draw) = block(SCALE, "### 两种覆盖次序")
        .split_once("draw ")
        .unwrap();
    let (import, prepare) = setup.split_once('\n').unwrap();
    let mut repeated = format!("{import}\n");
    let mut body = setup.to_owned();
    for p in 0..4 {
        let y = 150 * p;
        let panel = format!(
            "draw {}\n",
            draw.replace("[0,0],[200,120]", &format!("[0,{y}],[200,{}]", y + 120))
        );
        body.push_str(&panel);
        repeated.push_str(prepare);
        repeated.push_str(&panel);
        if p == 2 {
            continue;
        }
        let mut shared = WorkProfile::default();
        let mut separate = WorkProfile::default();
        let out = run_profiled(&body, &vars, Some(&mut shared)).unwrap();
        let other = run_profiled(&repeated, &vars, Some(&mut separate)).unwrap();
        assert_eq!(svg::to_svg(out.figure()), svg::to_svg(other.figure()));
        for report in [&shared, &separate] {
            check_charges(report);
            assert_eq!(report.budgets, 1);
        }
        if p > 0 {
            assert!(shared.charged < separate.charged);
        }
        let lines: Vec<_> = out
            .figure()
            .items
            .iter()
            .filter_map(|it| match it {
                helixlang::Item::Line { pts, .. } if pts.len() == 128 => Some(pts),
                _ => None,
            })
            .collect();
        assert_eq!(lines.len(), 8 * (p + 1));
        for (j, line) in lines.iter().enumerate() {
            for (i, pt) in line.iter().enumerate() {
                let row = i * 8 + j % 8;
                assert!((pt.x - 200. * row as f32 / 1023.).abs() < 0.001);
                assert!(
                    (pt.y - 150. * (j / 8) as f32 - 20. * (row % 7) as f32).abs()
                        < 0.001
                );
            }
        }
    }
}

fn check_charges(report: &WorkProfile) {
    assert!(report.charged > 0);
    assert_eq!(
        report.unattributed + report.sites.values().map(|s| s.exclusive).sum::<u64>(),
        report.charged
    );
    assert!(report.sites.values().all(|s| s.inclusive >= s.exclusive));
}

#[test]
fn late_data_preserves_column_names_and_row_numbers() {
    for (row, value) in [(0, None), (1, Some(helixlang::Var::Text("bad".into())))] {
        let mut vars = inputs(2, 1);
        let helixlang::Var::Records(rows) = vars.get_mut("rows").unwrap() else {
            unreachable!()
        };
        rows[row].remove("z");
        if let Some(value) = value {
            rows[row].insert("z".into(), value);
        }
        let error = |heading| {
            let errors = run(block(SCALE, heading), &vars).unwrap_err();
            assert_eq!(errors[0].file, "main.hxs");
            errors[0].diag.msg.clone()
        };
        let msg = error("### 单面板一次求值");
        assert!(
            msg.contains(&format!("column `z` at data row {}", row + 1)),
            "{msg}"
        );
        assert_eq!(msg, error("### 两种覆盖次序"));
    }
}

#[test]
fn dominant_bases_keep_style_order_and_a_single_c_point() {
    let data = include_str!("../docs/topics/composition.tsv");
    let (header, rows) = data.split_once('\n').unwrap();
    let reversed = format!(
        "{header}\n{}",
        rows.lines().rev().collect::<Vec<_>>().join("\n")
    );
    let expected = helixlang::compile(r#"
        draw chart([0,0],[200,120])
            | line(x=[3,4,5],y=[28,28.5,27.54641244355243],stroke="warm",width=2)
            | scatter(x=[3,4,5],y=[28,28.5,27.54641244355243],stroke="warm",width=2,mark="Diamond",legend="T")
            | scatter(x=[1],y=[27.2],stroke="base_c",width=2,mark="Circle",legend="C")
            | line(x=[7,8,9],y=[26.7,26.55,27.05],stroke="accent",width=2)
            | scatter(x=[7,8,9],y=[26.7,26.55,27.05],stroke="accent",width=2,mark="Triangle",legend="A")
            | line(x=[2,6],y=[27.963981990995496,27.05],stroke="text",width=2)
            | scatter(x=[2,6],y=[27.963981990995496,27.05],stroke="text",width=2,mark="Circle",legend="G");
    "#).unwrap();
    let current = block(SCALE, "### 各位置占比最高的碱基");
    let original = current
        .replace("import(\"lib/series_rows.hxs\") as @series_rows;\n", "")
        .replace("@series_rows(", "@batch:series(");
    for input in [data, &reversed] {
        let vars =
            Vars::from([("composition".into(), table::read(input).unwrap().rows)]);
        for program in [current, &original, &public_split(current)] {
            let fig = run(program, &vars).unwrap();
            assert_eq!(svg::to_svg(fig.figure()), svg::to_svg(&expected));
        }
    }
}

#[test]
fn split_keeps_input_order_within_a_trajectory() {
    let mut vars = inputs(4, 2);
    let data = "t\tk\tz\n3\tK0\t4\n1\tK1\t3\n1\tK0\t2\n2\tK0\t5";
    vars.insert("rows".into(), table::read(data).unwrap().rows);
    let program = r#"
        import("lib/batch.hxs") as @batch;
        first(@batch:split(@rows,@styles,"k")) as @part;
        draw chart([0,0],[200,120]) | line(data=@part:rows,x="t",y="z");
    "#;
    let expected =
        helixlang::compile("draw chart([0,0],[200,120]) | line(x=[3,1,2],y=[4,2,5]);")
            .unwrap();
    assert_eq!(
        svg::to_svg(run(program, &vars).unwrap().figure()),
        svg::to_svg(&expected)
    );
}

#[test]
fn review_examples_distinguish_repeated_work_from_panel_inputs() {
    let doc = include_str!("../docs/maintenance/hxs-libraries.md");
    let evaluate = |source| {
        let mut profile = WorkProfile::default();
        let out = helixlang::execute_with_profile(
            source,
            &Vars::new(),
            Font::builtin(),
            &mut profile,
        )
        .unwrap();
        (out.result, profile.charged)
    };
    let repeated = block(doc, "### 重复排序");
    let shared = block(doc, "### 共用排序结果");
    let (before, cost) = evaluate(repeated);
    let (after, reduced) = evaluate(shared);
    assert_eq!(before, evaluate("[[1,2,3],[1,2,3]]").0);
    assert_eq!(before, after);
    assert!(reduced < cost);

    let controls = block(doc, "### 不能直接移出的计算");
    let expected = "[6,[[2],[3]],[[1,2,3],[3,2,1]],[[0],[0,1,2]]]";
    assert_eq!(evaluate(controls).0, evaluate(expected).0);
}
