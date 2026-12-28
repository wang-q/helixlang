//! Stable facets, shared scales and a separate key for a set of panels.
use helixlang::{
    Figure, Font, Item, P, Vars, WorkOptions, compile, compile_with, execute,
    expr::Value, svg, table,
};

const LIB: &str = "import('plot.hxs') as @plot;";
fn check(body: &str) {
    let result =
        execute(&format!("{LIB}{body}")).unwrap_or_else(|e| panic!("{body}: {e:?}"));
    assert_eq!(result.result, Some(Value::Bool(true)), "{body}");
}

fn count(fig: &Figure, label: &str) -> usize {
    fig.items
        .iter()
        .filter(|i| matches!(i,Item::Text {text,..} if text==label))
        .count()
}

#[test]
fn wrap_uses_the_lowest_existing_cell_in_each_column() {
    check(
        r#"@plot:facet:grid([10,20],[330,230],5,3,[10,10]) as @cells;
    map(@cells,c=>[@c:a,@c:b,@c:row,@c:col,@c:left,@c:bottom])==[
    [[10,130],[110,230],0,0,true,false],
    [[120,130],[220,230],0,1,false,false],
    [[230,130],[330,230],0,2,false,true],
    [[10,20],[110,120],1,0,true,true],
    [[120,20],[220,120],1,1,false,true]]"#,
    );
    check(
        r#"@plot:facet:grid([200,120],[0,0],1,3,[50,50]) as [@c];
    @c:a==[0,0] and @c:b==[200,120] and @c:bottom and @c:left"#,
    );
}

#[test]
fn facet_keys_do_not_merge_text_and_numbers_or_sort_by_coordinates() {
    check(
        r#"@plot:data:rows(["g","x"],[[2,8],["2",7],[1,6],[2,1],[2,1]]) as @rows;
    @plot:facet:wrap(@rows,"g",[10,20],[220,140],2,[10,20]) as @cells;
    map(@cells,c=>[@c:key,map(@c:rows,r=>@r:x)])==[[2,[8,1,1]],["2",[7]],[1,[6]]]"#,
    );
}

#[test]
fn shared_ranges_do_not_change_the_selected_observations() {
    let src = format!(
        r#"{LIB}
    options(min=1,max=4,title="Position",grid=true,ticks=[1,2,3,4]) as @x;
    options(min=1,max=10,title="Response",ticks=[1,5,10]) as @y;
    each @plot:facet:wrap(@shared,"panel",[0,0],[300,260],1,[0,40]) as @c {{
        draw @plot:facet:shared(@c,@x,@y) | line(data=@c:rows,x="x",y="y",error="err",stroke="accent");
    }}"#
    );
    let data = table::read(include_str!("../docs/charts/shared.tsv")).unwrap();
    let fig = compile_with(&src, &Vars::from([("shared".into(), data.rows)])).unwrap();
    assert_eq!(count(&fig, "Position"), 1);
    assert_eq!(count(&fig, "Response"), 2);
    let curves: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Line { pts, .. } if pts.len() == 3 => Some(pts),
            _ => None,
        })
        .collect();
    assert_eq!(curves.len(), 2);
    assert_eq!(curves[0][1].x, curves[1][0].x);
    assert_eq!(curves[0][0].x, 0.);
    assert_eq!(curves[1][2].x, 300.);
    assert!(curves[0][0].y > 150. && curves[1][2].y < 110.);
    // The inner axis still draws its grid.
    assert!(fig.items.iter().any(
        |i| matches!(i,Item::Line{pts,..} if pts==&[P::new(100.,150.),P::new(100.,260.)])
    ));
}

#[test]
fn fixed_categories_leave_empty_slots_in_both_orientations() {
    for horizontal in [true, false] {
        let (axis, x, y) = if horizontal {
            ("y_axis", "[40,80]", r#"["A","C"]"#)
        } else {
            ("x_axis", r#"["A","C"]"#, "[40,80]")
        };
        let src = format!(
            r#"draw chart([0,0],[120,120],{axis}=options(categorical=["A","B","C"]))
            | bar(x={x},y={y},fill="accent");"#
        );
        let fig = compile(&src).unwrap();
        assert_eq!(count(&fig, "B"), 1);
        let bars: Vec<_> = fig
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Line {
                    pts, closed: true, ..
                } => Some(pts),
                _ => None,
            })
            .collect();
        assert_eq!(bars.len(), 2);
        let centers = bars
            .iter()
            .map(|pts| {
                if horizontal {
                    (pts[0].y + pts[2].y) / 2.
                } else {
                    (pts[0].x + pts[2].x) / 2.
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(centers, if horizontal { [100., 20.] } else { [20., 100.] });
        let hidden =
            compile(&src.replace("categorical=", "inner=true,categorical=")).unwrap();
        for k in ["A", "B", "C"] {
            assert_eq!(count(&hidden, k), 0);
        }
        for (order, why) in [
            ("[]", "categor"),
            (r#"["A","A"]"#, "Duplicate"),
            (r#"["A",1,"1"]"#, "Duplicate"),
            (r#"["A"," "]"#, "categor"),
            (
                r#"["A"]"#,
                "row 2 (expected a category in the `categorical` list)",
            ),
        ] {
            let bad = src.replace(r#"["A","B","C"]"#, order);
            let errors = compile(&bad).unwrap_err();
            assert!(errors[0].msg.contains(why), "{bad}: {errors:?}");
        }
    }
    compile(
        r#"draw chart([0,0],[90,80],x_axis=options(categorical=[1,2,3]),stacked=true)
        | bar(x=["2"],y=[4]) | bar(x=[2],y=[5]);"#,
    )
    .unwrap();
    let hidden = r#"draw chart([0,0],[15,30],
        x_axis=options(inner=true,categorical=["A long label","Another label"]))
        | bar(x=["A long label"],y=[1]);"#;
    compile(hidden).unwrap();
    assert!(compile(&hidden.replace("inner=true", "inner=false")).is_err());
}

const KEY: &str = r#"import("plot.hxs") as @plot;
(k=>[["key",@k],["legend",@k],["sample",group([line([-8,0],[8,0]),circle([0,0],3)])]]) as @entry;
map(["B","A","C","D"],@entry) as @styles;
draw @plot:scale:legend(["A","C","B","C"],@styles,options(size=12)) | with(at=[20,120]);"#;

#[test]
fn shared_legend_uses_only_displayed_keys_in_style_order() {
    let fig = compile(KEY).unwrap();
    let other =
        compile(&KEY.replace(r#"["A","C","B","C"]"#, r#"["B","C","A","C"]"#)).unwrap();
    assert_eq!(svg::to_svg(&fig), svg::to_svg(&other));
    let mut labels = vec![];
    let mut centers = vec![];
    for i in &fig.items {
        match i {
            Item::Text { text, .. } => labels.push(text.as_str()),
            Item::Circle { center, .. } => centers.push(*center),
            _ => {}
        }
    }
    assert_eq!(labels, ["B", "A", "C"]);
    assert_eq!(
        centers,
        [P::new(20., 120.), P::new(20., 96.), P::new(20., 72.)]
    );
    let same =
        compile(&KEY.replace(r#"["legend",@k]"#, r#"["legend","same"]"#)).unwrap();
    assert_eq!(count(&same, "same"), 3);
    for (from, to) in [
        ("D", "A"),
        ("D", "B"),
        ("sample", "other"),
        ("legend\",@k", "legend\",null"),
        ("size=12", "size=0"),
        ("A\",\"C\",\"B", "E\",\"C\",\"B"),
    ] {
        let src = KEY.replace(from, to);
        assert_ne!(KEY, src);
        assert!(compile(&src).is_err(), "{src}");
    }
    for (src, part) in [
        (KEY.replace("size=12", "size=0"), "legend label size"),
        (
            KEY.replace("\"legend\",@k", "\"legend\",null"),
            "legend text",
        ),
        (
            KEY.replace("[\"A\",\"C\",\"B\",\"C\"]", "[]"),
            "visible legend key",
        ),
    ] {
        let errors = compile(&src).unwrap_err();
        assert!(errors[0].msg.contains(part), "{errors:?}");
    }
}

#[test]
fn invalid_layouts_and_incomplete_shared_scales_fail() {
    for body in [
        "@plot:facet:grid([0,0],[100,100],0,1,[0,0])",
        "@plot:facet:grid([0,0],[100,100],1,0,[0,0])",
        "@plot:facet:grid([0,0],[100,100],3,1.5,[0,0])",
        "@plot:facet:grid([0,0],[100,100],3,1,[0,50])",
        "@plot:facet:grid([0,0],[100,100],4,2,[101,0])",
        "@plot:facet:grid([0,0],[100,100],2,2,[-1,0])",
        "@plot:facet:grid([0,0],[1/0,100],2,2,[1,1])",
        "@plot:facet:wrap([],'panel',[0,0],[20,20],2,[1,1])",
        "@plot:facet:wrap([[]],'panel',[0,0],[20,20],2,[1,1])",
        "@plot:facet:wrap([[['panel',' ']]],'panel',[0,0],[20,20],2,[1,1])",
        "@plot:facet:shared(@c,options(),@a)",
        "@plot:facet:shared(@c,@a,options(categorical=true))",
        "@plot:scale:legend([],[],options(size=10))",
    ] {
        let src = format!(
            "{LIB} @plot:facet:grid([0,0],[100,100],1,1,[0,0]) as [@c];options(min=0,max=2) as @a;{body}"
        );
        let err = execute(&src).unwrap_err();
        let file = if body.starts_with("@plot:scale:legend") {
            "std:scale/aesthetics.hxs"
        } else {
            "std:facet/panels.hxs"
        };
        assert!(err[0].msg.contains(file), "{src}: {err:?}");
    }
}

#[test]
fn many_panels_partition_the_table_once_under_the_wasm_limit() {
    let program = include_str!("../docs/maintenance/plot-composition.md")
        .split_once("### 增加行数和面板数\n")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let out = WorkOptions {
        limit: 1_000_000,
        profile: None,
    }
    .execute(program, &Vars::new(), Font::builtin())
    .unwrap();
    assert_eq!(out.result, Some(Value::Int(32)));
    assert_eq!(
        out.figure
            .items
            .iter()
            .filter(|i| matches!(i,Item::Line{pts,..} if pts.len()==256))
            .count(),
        32
    );
}

#[test]
fn the_manual_keeps_missing_categories_and_the_union_of_visible_keys() {
    let doc = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/docs/spec/chart.md"
    ))
    .unwrap();
    let src = doc
        .split_once("<!-- fig panel-keys -->")
        .unwrap()
        .0
        .rsplit_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let fig = compile(src).unwrap();
    let dots = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Circle { center, style, .. } => Some((center.x, style.fill)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        dots.iter().map(|d| d.0).collect::<Vec<_>>(),
        [120., 280., 200., 280., 365., 365., 365.]
    );
    for (i, j) in [(0, 5), (1, 6), (2, 4), (3, 6)] {
        assert_eq!(dots[i].1, dots[j].1);
    }
    for k in ["A", "B", "C"] {
        assert_eq!(count(&fig, k), 2);
    }
    assert_eq!(count(&fig, "D"), 0);
}

#[test]
fn independent_scales_keep_labels_and_differ_from_shared_extrema() {
    let src = format!(
        r#"{LIB}
        @plot:data:rows(["bin","x","y"],[["Top",0,0],["Top",1,1],["Bottom",1,1],["Bottom",4,10]]) as @rows;
        @plot:facet:wrap(@rows,"bin",[0,0],[400,250],1,[0,50]) as @cells;
        @plot:scale:axis(map(@rows,r=>@r:x),false) | with(title="Time") as @x;
        @plot:scale:axis(map(@rows,r=>@r:y),false) | with(title="Signal") as @y;
        each @cells as @c {{
            draw @plot:facet:shared(@c,@x,@y) | scatter(data=@c:rows,x="x",y="y",r=3,fill="accent");
        }}"#
    );
    let points = |s: &str| {
        let fig = compile(s).unwrap();
        assert_eq!(count(&fig, "Signal"), 2);
        assert_eq!(count(&fig, "Time"), 1);
        fig.items
            .into_iter()
            .filter_map(|i| match i {
                Item::Circle { center, .. } => Some(center),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let independent = src.replace(
        "@plot:facet:shared(@c,@x,@y)",
        r#"chart(@c:a,@c:b,x_axis=@x | with(inner=not @c:bottom),
            y_axis=options(title="Signal"))"#,
    );
    assert_eq!(
        points(&src),
        [
            P::new(0., 150.),
            P::new(100., 160.),
            P::new(100., 10.),
            P::new(400., 100.)
        ]
    );
    assert_eq!(
        points(&independent),
        [
            P::new(0., 150.),
            P::new(100., 250.),
            P::new(100., 0.),
            P::new(400., 100.)
        ]
    );
}

#[test]
fn shared_keys_leave_space_for_the_ink_in_each_row_and_across_the_column() {
    let large = KEY.replace(
        "circle([0,0],3)",
        "circle([0,0],18,stroke='none',fill='warm')",
    );
    let shifted = large.replace("circle([0,0],18", "circle([7,2],18");
    for (source, gap, x) in [
        (KEY, 24., 36.),
        (large.as_str(), 42., 44.),
        (shifted.as_str(), 42., 51.),
    ] {
        let fig = compile(source).unwrap();
        let mut labels = Vec::new();
        let mut centers = Vec::new();
        for item in fig.items {
            match item {
                Item::Text { pos, .. } => labels.push(pos.x),
                Item::Circle { center, .. } => centers.push(center.y),
                _ => {}
            }
        }
        assert_eq!(labels, [x; 3]);
        for row in centers.windows(2) {
            assert!((row[0] - row[1] - gap).abs() < 0.001, "{centers:?}");
        }
    }
}
