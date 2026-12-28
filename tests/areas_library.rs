//! The library operates on aligned values, independently of chart dimensions.
use helixlang::{Font, Vars, compile, compile_files, execute, svg};

fn program(body: &str) -> String {
    format!("import('plot.hxs') as @plot;\n{body}")
}

#[test]
fn fixed_order_keeps_the_same_edge_for_both_neighbors() {
    let input = "[options(x=[0,2,5],y=[2,1,0]),options(x=[0,2,5],y=[3,0,2]),options(x=[0,2,5],y=[5,3,1])]";
    for (name, expected) in [
        (
            "stack_area",
            "[[[0,2,5],[0,0,0],[2,1,0]],[[0,2,5],[2,1,0],[5,1,2]],[[0,2,5],[5,1,2],[10,4,3]]]",
        ),
        (
            "normalize_area",
            "[[[0,2,5],[0,0,0],[0.2,0.25,0]],[[0,2,5],[0.2,0.25,0],[0.5,0.25,2/3]],[[0,2,5],[0.5,0.25,2/3],[1,1,1]]]",
        ),
    ] {
        let src = program(&format!(
            "map(@plot:position:{name}({input}),b=>[@b:x,@b:low,@b:high])=={expected}"
        ));
        assert_eq!(
            execute(&src).unwrap().result,
            execute("true").unwrap().result,
            "{name}"
        );
    }
    let zero =
        program("first(@plot:position:stack_area([options(x=[1,2],y=[0,0])])):high");
    assert_eq!(
        execute(&zero).unwrap().result,
        execute("[0,0]").unwrap().result
    );
    let proportions = program(
        "first(@plot:position:normalize_area([options(x=[1,2],y=[0.7,1e-12])])):high",
    );
    assert_eq!(
        execute(&proportions).unwrap().result,
        execute("[1.0,1.0]").unwrap().result
    );
}

#[test]
fn missing_misaligned_or_invalid_values_never_become_zeroes() {
    for inputs in [
        "[]",
        "[null]",
        "[options(x=[],y=[])]",
        "[options(x=[1],y=[3])]",
        "[options(x=[1,2],y=[3])]",
        "[options(x=[1,2])]",
        "[options(y=[2,3])]",
        "[options(x=[1,1],y=[2,3])]",
        "[options(x=[2,1],y=[2,3])]",
        "[options(x=[1,2],y=[3,1]),options(x=[1,3],y=[1,2])]",
        "[options(x=[1,2],y=[3,1]),options(x=[1,2],y=[1,-2])]",
        "[options(x=[1,2],y=[1,null])]",
        "[options(x=[1,2],y=[1,1e308+1e308])]",
        "[options(x=[1,2],y=[1,1e308]),options(x=[1,2],y=[1,1e308])]",
        "[options(x=[1,'2'],y=[1,2])]",
    ] {
        for op in ["stack_area", "normalize_area"] {
            let files = [(
                "main.hxs".into(),
                program(&format!("@plot:position:{op}({inputs})")),
            )]
            .into();
            let ds = compile_files("main.hxs", &files, &Vars::new(), Font::builtin())
                .expect_err(inputs);
            assert!(
                ds.iter().any(|d| d.file == "std:position/areas.hxs"),
                "{op}: {inputs} {ds:?}"
            );
        }
    }
    assert!(
        execute(&program(
            "@plot:position:normalize_area([options(x=[0,1],y=[0,1])])"
        ))
        .is_err()
    );
}

#[test]
fn a_relative_library_and_the_embedded_one_can_supply_the_same_chart() {
    let src=program("import('./areas.hxs') as @own;
        @plot:position:stack_area(@own) as [@a,@b];
        draw chart([0,0],[140,80]) | area(@a | with(fill='accent')) | area(@b | with(fill='warm'));");
    let files = [
        ("main.hxs".into(), src),
        (
            "areas.hxs".into(),
            "[options(x=[1,2],y=[2,3]),options(x=[1,2],y=[1,2])]".into(),
        ),
    ]
    .into();
    let out = compile_files("main.hxs", &files, &Vars::new(), Font::builtin()).unwrap();
    let direct = compile(
        "draw chart([0,0],[140,80])
        | area(x=[1,2],low=[0,0],high=[2,3],fill='accent')
        | area(x=[1,2],low=[2,3],high=[3,5],fill='warm');",
    )
    .unwrap();
    assert_eq!(svg::to_svg(out.figure()), svg::to_svg(&direct));
}

#[test]
fn normalized_layers_fit_the_budget_without_rebuilding_each_prefix() {
    let source = program(
        "range(0,1024) as @x;
map(range(0,16),g => options(x=@x,y=map(@x,i => 1+(@i+@g)%7))) as @series;
@plot:position:normalize_area(@series) as @bands;
map(@bands,b => [\"area\",@b | with(fill=\"accent\")]) as @items;
each range(0,1) as @j {
    draw concat(chart([0,200*@j],[640,200*@j+150]),[[\"items\",@items]]);
}",
    );
    let fig = compile(&source).unwrap();
    let bands: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            helixlang::Item::Line {
                pts, closed: true, ..
            } => Some(pts),
            _ => None,
        })
        .collect();
    assert_eq!(bands.len(), 16);
    for (layer, band) in bands.iter().enumerate() {
        assert_eq!(band.len(), 2048);
        for x in 0..1024 {
            let total: i32 = (0..16).map(|i| 1 + (x + i) % 7).sum();
            let sum: i32 = (0..=layer as i32).map(|i| 1 + (x + i) % 7).sum();
            assert!(
                (band[x as usize].y - 150. * sum as f32 / total as f32).abs() < 0.001
            );
        }
    }
}

#[test]
fn manual_example_shares_the_boundary_and_reports_the_layer() {
    let src = include_str!("../docs/INTEGRATIONS.md")
        .split_once("### 面积堆叠\n")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let figure = compile(src).unwrap();
    let direct = compile(
        "draw chart([0,0],[180,80])
        | area(x=[0,1,2],low=[0,0,0],high=[2,3,1],fill='accent')
        | area(x=[0,1,2],low=[2,3,1],high=[3,4,4],fill='warm');",
    )
    .unwrap();
    assert_eq!(svg::to_svg(&figure), svg::to_svg(&direct));
    let bad = src.replace("[1,1,3]", "[1,-1,3]");
    let errors = compile_files(
        "bands.hxs",
        &[("bands.hxs".to_string(), bad)].into(),
        &Vars::new(),
        Font::builtin(),
    )
    .unwrap_err();
    assert_eq!(errors[0].file, "std:position/areas.hxs");
    assert!(errors[0].diag.msg.contains("item 2"), "{errors:?}");
}
