use helixlang::{Var, Vars, compile_with, svg, table};

const DATA: &str = "x\ty\td\n1\t10\t1\n2\t20\t2\n2\t20\t2";
const PLOT: &str =
    "draw chart([0,0],[240,120]) | scatter(data=@t,x='x',y='y',error='d');";

fn columns(data: &str) -> Vars {
    Vars::from([(
        "t".into(),
        Var::Columns("t".into(), table::read_columns(data).unwrap()),
    )])
}

#[test]
fn scatter_matches_records() {
    let rows = Vars::from([("t".into(), table::read(DATA).unwrap().rows)]);
    for axis in [
        "",
        ",x_axis=options(logarithmic=true)",
        ",x_axis=options(min=0,max=3)",
    ] {
        let src = PLOT.replace("120])", &format!("120]{axis})"));
        let render = |vars| svg::to_svg(&compile_with(&src, vars).unwrap());
        assert_eq!(render(&columns(DATA)), render(&rows));
    }
}

#[test]
fn validates_columns_and_limits_lookup_to_this_call() {
    assert!(table::read_columns("a\tb\n1\tx").is_err());
    for (src, data, msg) in [
        (PLOT.to_string(), "x\ty\td\n1\t10\t-1", "nonnegative"),
        (PLOT.replace("'x'", "'z'"), DATA, "z"),
        (PLOT.replace("@t", "'../t.tsv'"), DATA, "../t.tsv"),
        (
            PLOT.replace("120])", "120],x_axis=options(logarithmic=true))"),
            "x\ty\td\n0\t10\t1",
            "positive",
        ),
    ] {
        let errors = compile_with(&src, &columns(data)).unwrap_err();
        assert!(errors.iter().any(|e| e.msg.contains(msg)), "{errors:?}");
    }
    assert!(compile_with(&PLOT.replace("@t", "'t'"), &Vars::new()).is_err());
}

#[test]
fn library_returns_chart_and_parameters_shadow_inputs() {
    let render = |arg: &str| {
        let main = format!("import('./lib.hxs') as @plot; draw @plot({arg});");
        let lib = format!(
            "t => {}",
            PLOT.trim_start_matches("draw ").trim_end_matches(';')
        );
        let mut vars = columns(DATA);
        vars.insert("rows".into(), table::read(DATA).unwrap().rows);
        let result = helixlang::compile_files(
            "main.hxs",
            &[("main.hxs".into(), main), ("lib.hxs".into(), lib)].into(),
            &vars,
            helixlang::Font::builtin(),
        )
        .unwrap();
        svg::to_svg(&result.execution().figure)
    };
    assert_eq!(render("@t"), render("@rows"));
    assert_ne!(render("@t"), render("filter(@rows,r => @r:x > 1)"));
}

#[test]
fn repeated_series_are_charged_before_emission() {
    let vars = columns(&format!("x\ty\td\n{}", "1\t2\t0\n".repeat(100_001)));
    let series = PLOT.split_once('|').unwrap().1.trim_end_matches(';');
    let src = format!(
        "draw chart([0,0],[240,120]){};",
        format!("|{series}").repeat(10)
    );
    let errors = compile_with(&src, &vars).unwrap_err();
    assert!(
        errors.iter().any(|e| e.msg.contains("1000000")),
        "{errors:?}"
    );
}

#[test]
fn batch_preserves_order_alpha_limits_and_sources() {
    use helixlang::{Font, Item, compile_files, pdf};
    let rows = Vars::from([("t".into(), table::read(DATA).unwrap().rows)]);
    for shape in ["Circle", "Diamond", "To"] {
        let src = PLOT.replace(
            "error='d'",
            &format!("mark='{shape}',stroke=alpha('accent',0.35),legend='Sample'"),
        );
        let original = compile_with(&src, &rows).unwrap();
        let mapped = compile_files(
            "main.hxs",
            &[("main.hxs".into(), src)].into(),
            &columns(DATA),
            Font::builtin(),
        )
        .unwrap();
        let fig = mapped.figure();
        let (index, batch) = fig
            .items
            .iter()
            .enumerate()
            .find_map(|(i, item)| match item {
                Item::Markers(batch) => Some((i, batch)),
                _ => None,
            })
            .unwrap();
        assert_eq!(batch.centers().len(), 3);
        assert_eq!(batch.centers()[1], batch.centers()[2]);
        assert_ne!(batch.centers()[0], batch.centers()[1]);
        assert_eq!(mapped.origins()[index].line, 1);
        svg::to_svg_with_source_map(fig, mapped.origins()).unwrap();
        assert_eq!(svg::to_svg(fig), svg::to_svg(&original));
        #[cfg(feature = "png")]
        assert_eq!(
            helixlang::png::to_png(fig, 1).unwrap(),
            helixlang::png::to_png(&original, 1).unwrap()
        );
        assert_eq!(pdf::to_pdf(fig).unwrap(), pdf::to_pdf(&original).unwrap());
    }
}

#[test]
#[cfg(feature = "png")]
fn transformed_batches_keep_series_and_group_order() {
    use helixlang::{png, terminal};
    let rows = Vars::from([("t".into(), table::read(DATA).unwrap().rows)]);
    let body = PLOT.replace(
        "error='d');",
        "mark='Triangle') | scatter(data=@t,x='x',y='y',stroke='warm');",
    );
    for transform in ["scale=1", "rotate=37", "scale=-2", "opacity=0.5"] {
        let src = format!("draw group({transform}) {{ {body} }}");
        let a = compile_with(&src, &rows).unwrap();
        let b = compile_with(&src, &columns(DATA)).unwrap();
        assert_eq!(svg::to_svg(&a), svg::to_svg(&b));
        assert_eq!(png::to_png(&a, 1).unwrap(), png::to_png(&b, 1).unwrap());
        let expected = terminal::render(&a, &Default::default());
        if transform == "scale=1" {
            assert!(expected.is_ok());
        }
        assert_eq!(expected, terminal::render(&b, &Default::default()));
    }
}

#[test]
#[cfg(feature = "png")]
#[ignore = "renders up to a million points in release mode"]
fn numeric_grid_keeps_every_center_and_png_dimensions() {
    use std::fmt::Write;
    for n in [10_000, 100_000, 1_000_000] {
        let mut data = String::from("x\ty\n");
        for i in 0..n {
            writeln!(data, "{}\t{}", i % 1000, i / 1000).unwrap();
        }
        let plot = "draw chart([0,0],[1000,1000],
            x_axis=options(min=0,max=999),y_axis=options(min=0,max=999))
            | scatter(data=@t,x='x',y='y');";
        let fig = compile_with(plot, &columns(&data)).unwrap();
        let centers: Vec<_> = fig
            .items
            .iter()
            .filter_map(|it| match it {
                helixlang::Item::Markers(m) => Some(m.centers()),
                _ => None,
            })
            .collect();
        assert_eq!(centers.len(), 1);
        assert_eq!(centers[0].len(), n);
        for (i, p) in centers[0].iter().enumerate() {
            assert!((p.x - 1000. * (i % 1000) as f32 / 999.).abs() < 0.001);
            assert!((p.y - 1000. * (i / 1000) as f32 / 999.).abs() < 0.001);
        }
        let png = helixlang::png::to_png(&fig, 1).unwrap();
        let (w, h) = fig.size();
        assert_eq!(png[16..20], (w.ceil() as u32).to_be_bytes());
        assert_eq!(png[20..24], (h.ceil() as u32).to_be_bytes());
    }
}

#[test]
#[ignore = "checks four linked series with one million numeric points"]
fn linked_numeric_grid_keeps_the_batches_and_traces_each_sample() {
    use helixlang::{Font, Item, P, compile_with_source_map};
    use std::fmt::Write;
    let mut data = String::from("x\ty\n");
    for i in 0..250_000 {
        writeln!(data, "{}\t{}", i % 500, i / 500).unwrap();
    }
    let source = r#"draw chart([0,0],[500,500])
        | scatter(data=@t,x="x",y="y",legend_key=["g","A"])
        | scatter(data=@t,x="x",y="y",legend_key=["g","A"])
        | scatter(data=@t,x="x",y="y",legend_key=["g","A"])
        | scatter(data=@t,x="x",y="y",legend_key=["g","A"],legend="A");"#;
    let mapped =
        compile_with_source_map(source, &columns(&data), Font::builtin()).unwrap();
    let items = &mapped.figure().items;
    let start = items.len() - 9;
    for (i, item) in items[start..start + 4].iter().enumerate() {
        let Item::Markers(batch) = item else {
            panic!("expected a scatter batch")
        };
        assert_eq!(batch.centers().len(), 250_000);
        assert_eq!(batch.centers()[0], P::new(0., 0.));
        assert_eq!(batch.centers()[249_999], P::new(500., 500.));
        let sample = start + 4 + i;
        assert!(matches!(items[sample], Item::Path { .. }));
        assert_eq!(mapped.origins()[sample], mapped.origins()[start + i]);
        assert_eq!(mapped.origins()[sample].line, i as u32 + 2);
    }
    assert!(matches!(&items[start + 8], Item::Text { text, .. } if text == "A"));
}

const SAMPLES: &str = "x\ty\n0\t0\n10\t0\n30\t50\n100\t100\n99\t50";

#[test]
fn column_bins_share_array_edges_and_grid_orientation() {
    use helixlang::{execute_with, expr::Value};
    let vars = columns(SAMPLES);
    for expr in [
        "bin_counts(@t,'x',@a)==[1,1,3]",
        "bin_counts(@t,'x',@a,'y',@b)==[[1,1,0],[0,0,3]]",
        "bin_counts(@t,'y',@b,'x',@a)==[[1,0],[1,0],[0,3]]",
        "bin_counts('t','x',@a,'x',@a)==[[1,0,0],[0,1,0],[0,0,3]]",
        "bin_counts(@t,'x',[0,1,9,10,30,100])==[1,0,0,1,3]",
        "bin_counts(@t,'x',@a,'y',@b)==bin_counts([0,10,30,100,99],@a,[0,0,50,100,50],@b)",
        "map(['x','y'],col=>bin_counts(@t,@col,@b))==[[3,2],[2,3]]",
    ] {
        let src = format!("[0,10,30,100] as @a; [0,50,100] as @b; {expr}");
        let output =
            execute_with(&src, &vars).unwrap_or_else(|e| panic!("{expr}: {e:?}"));
        assert_eq!(output.result, Some(Value::Bool(true)), "{expr}");
    }
    let exact = "9007199254740992 as @b; bin_counts(@t,'x',[@b,@b+1,@b+2])==[1,0]";
    assert_eq!(
        execute_with(exact, &columns("x\n9007199254740992"))
            .unwrap()
            .result,
        Some(Value::Bool(true))
    );
}

#[test]
fn charts_can_bind_column_counts_in_an_import_and_reuse_the_same_table() {
    use helixlang::{Font, compile_files};
    let lib = "(t,e)=>bin_counts(@t,'x',@e,'y',@e)";
    let body = "import('plot.hxs') as @plot;
        [0,50,100] as @e;
        @count(@t,@e) as @grid;
        @plot:geom:tiles(@grid,@e,@e) as @cells;
        draw chart([0,0],[250,140])
        | tile(@cells | with(domain=[0,3],palette=['accent','warm']))
        | scatter(data=@t,x='x',y='y');";
    let files = [
        (
            "fig.hxs".into(),
            format!("import('./bins.hxs') as @count;{body}"),
        ),
        ("bins.hxs".into(), lib.into()),
    ]
    .into();
    let result =
        compile_files("fig.hxs", &files, &columns(SAMPLES), Font::builtin()).unwrap();
    let plain = body.replace(
        "@count(@t,@e)",
        "bin_counts(map(@t,r=>@r:x),@e,map(@t,r=>@r:y),@e)",
    );
    let rows = Vars::from([("t".into(), table::read(SAMPLES).unwrap().rows)]);
    assert_eq!(
        svg::to_svg(result.figure()),
        svg::to_svg(&compile_with(&plain, &rows).unwrap())
    );
}

#[test]
fn column_bins_check_names_shape_range_and_cumulative_cells() {
    use helixlang::execute_with;
    for (expr, msg) in [
        (
            "bin_counts('missing','x',[0,100])",
            "Unknown numeric table `missing`",
        ),
        (
            "bin_counts(@t,'x',[0,100],'err',[0,100])",
            "Missing numeric column `err`",
        ),
        ("bin_counts(@t,'x',[0,20])", "outside bin edges at row 3"),
        (
            "bin_counts(@t,'x',[0,100],'y',[1,100])",
            "outside bin edges at row 1",
        ),
        (
            "bin_counts(@t,'x',[0,100],'y',[0,99])",
            "outside bin edges at row 4",
        ),
        ("bin_counts(@t,'x',[0,0,20])", "increase at row 2"),
        (
            "bin_counts(@t,'x',[0,100],'y',[0,null,100])",
            "finite number at row 2",
        ),
        ("bin_counts(@t,'x',[0,100],[0,1],[0,100])", "column name"),
        ("bin_counts(@t,'x',[0,100],'y')", "numeric array"),
        ("bin_counts([1],'x',[0,100])", "table name"),
        ("bin_counts(@t,0,[0,100])", "column name"),
        ("bin_counts(@t,'x',[0,100],'y',[])", "two bin edges"),
        ("bin_counts(@t,'x',range(0,501),'y',range(0,501))", "100000"),
        (
            "bin_counts(@t,'x',range(0,301),'y',range(0,301)) as @c;bin_counts([],range(0,102),[],range(0,102))",
            "100000",
        ),
    ] {
        let errors = execute_with(expr, &columns(SAMPLES)).unwrap_err();
        assert!(errors[0].msg.contains(msg), "{expr}: {errors:?}");
    }
    let mut vars = columns(SAMPLES);
    let src = "bin_counts('t','x',[0,100])";
    if let Var::Columns(id, _) = vars.get_mut("t").unwrap() {
        *id = "b".into();
    }
    assert!(
        execute_with(src, &vars).unwrap_err()[0]
            .msg
            .contains("input key")
    );
    assert!(execute_with(src, &Vars::new()).is_err());
}

#[test]
fn the_movie_example_gives_the_same_tiles_directly_from_numeric_columns() {
    let src = include_str!("../docs/charts/heatmap.md")
        .split_once("## 两列电影评分的频数\n")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let tsv = include_str!("../docs/charts/heatmap/movies.tsv");
    let rows = Vars::from([("movies".into(), table::read(tsv).unwrap().rows)]);
    let cols = Vars::from([(
        "movies".into(),
        Var::Columns("movies".into(), table::read_columns(tsv).unwrap()),
    )]);
    let direct = src
        .replace("map(@movies,r=>@r:imdb) as @x;\n", "")
        .replace("map(@movies,r=>@r:critics) as @y;\n", "")
        .replace(
            "bin_counts(@x,@xe,@y,@ye)",
            "bin_counts(@movies,'imdb',@xe,'critics',@ye)",
        );
    assert_eq!(
        svg::to_svg(&compile_with(src, &rows).unwrap()),
        svg::to_svg(&compile_with(&direct, &cols).unwrap()),
    );
}

#[test]
#[ignore = "one million numeric rows; run in release mode"]
fn million_column_bins_use_bounded_expression_work_and_charge_every_dimension() {
    use helixlang::{Font, WorkOptions, execute_with};
    use std::fmt::Write;
    let mut data = String::from("x\ty\n");
    let mut counts = [[0usize; 10]; 10];
    let special = [
        (0, 0),
        (1000, 1000),
        (0, 1000),
        (1000, 0),
        (100, 200),
        (99, 199),
    ];
    for i in 0..1_000_000 {
        let (x, k) = (i % 1000, i / 1000);
        let (x, y) = special
            .get(i)
            .copied()
            .unwrap_or((x, (k * k / 1000 + 7 * x / 10) % 1000));
        counts[(y / 100).min(9)][(x / 100).min(9)] += 1;
        writeln!(&mut data, "{x}\t{y}").unwrap();
    }
    let vars = columns(&data);
    let drawing = include_str!("../docs/maintenance/large-data-graphics.md")
        .split_once("### 从数值列直接分箱\n")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let src = format!("{}\n@b", drawing.replace("@samples", "@t"));
    let expected = helixlang::execute(&format!("{counts:?}")).unwrap().result;
    for limit in [helixlang::DEFAULT_WORK_LIMIT, 1_000_000] {
        let out = WorkOptions {
            limit,
            profile: None,
        }
        .execute(&src, &vars, Font::builtin())
        .unwrap();
        assert_eq!(out.result, expected);
        assert!(out.figure.items.iter().any(
            |item| matches!(item,helixlang::Item::Text{text,..} if text=="N = 1000000")
        ));
    }
    let repeated = "map(range(0,5),i=>bin_counts(@t,'x',[0,1000],'y',[0,1000]))";
    execute_with(repeated, &vars).unwrap();
    let err = execute_with(&format!("{repeated} as @a;gaussian_kde([0],[0],1)"), &vars)
        .unwrap_err();
    assert!(err[0].msg.contains("10000000"), "{err:?}");
    data.push_str("1\t1\n");
    let err = execute_with(&src, &columns(&data)).unwrap_err();
    assert!(err[0].msg.contains("1000000 rows"), "{err:?}");
}
