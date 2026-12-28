use super::*;

const ROWS: &str = r#"
draw chart([0,0],[120,360],y_axis=options(categorical=true,grid=true))
    | bar(x=[3,0],y=["A","C"],fill="accent",legend="East")
    | bar(x=[2,-1],y=["B","C"],fill="warm",legend="West");"#;

#[test]
fn missing_series_keep_their_half_of_each_row() {
    let fig = compile(ROWS).unwrap();
    let v = bars(&fig, 120.);
    assert_eq!(v.len(), 3);
    corners(v[0], 30., 300., 120., 348.);
    corners(v[1], 30., 12., 90., 60.);
    corners(v[2], 30., 132., 0., 180.);
    for (name, y) in [("A", 300.), ("C", 180.), ("B", 60.)] {
        let grid = [P::new(0., y), P::new(120., y)];
        assert!(
            fig.items
                .iter()
                .any(|item| { matches!(item, Item::Line { pts, .. } if pts == &grid) })
        );
        assert!(text_positions(&fig, name).any(|p| p.x < 0. && (p.y - y).abs() < 6.));
    }
    let mut legend = Vec::new();
    for item in &fig.items {
        if let Item::Text {
            rotate, pos, text, ..
        } = item
        {
            close(*rotate, 0.);
            if pos.x > 120. {
                legend.push(text.as_str());
            }
        }
    }
    assert_eq!(legend, ["East", "West"]);
    let swapped = r#"draw chart([0,0],[120,360],y_axis=options(categorical=true))
        | bar(x=[2,-1],y=["B","C"])
        | bar(x=[3,0],y=["A","C"]);"#;
    let v = bars(&compile(swapped).unwrap(), 120.);
    corners(v[0], 30., 300., 90., 348.);
    corners(v[1], 30., 180., 0., 228.);
    corners(v[2], 30., 12., 120., 60.);
    let v = bars(
        &compile(
            &ROWS
                .replace("[3,0]", "[3]")
                .replace(r#"["A","C"]"#, r#"["A"]"#),
        )
        .unwrap(),
        120.,
    );
    corners(v[1], 30., 132., 90., 180.);
    corners(v[2], 30., 12., 0., 60.);
}

#[test]
fn panels_with_missing_categories_need_a_shared_order_to_align_rows() {
    let automatic = compile(
        r#"draw chart([0,0],[100,90],y_axis=options(categorical=true))
            | bar(x=[40,80],y=["A","C"]);
        draw chart([150,0],[250,90],y_axis=options(categorical=true))
            | bar(x=[60,20],y=["B","C"]);"#,
    )
    .unwrap();
    assert_eq!(text_positions(&automatic, "A").count(), 1);
    assert_eq!(text_positions(&automatic, "B").count(), 1);
    assert_eq!(text_positions(&automatic, "C").count(), 2);
    // A and B each lead their own chart. Both occupy its top row.
    let v = bars(&automatic, 250.);
    close(v[0].0.y, v[2].0.y);
    close(v[0].1.y, v[2].1.y);

    let shared = compile(
        r#"draw rect([-25,0],[250,90],fill="bg",stroke="none");
        ["A","B","C"] as @order;
        each [[0,[["A",40],["C",80]]],[150,[["B",60],["C",20]]]] as [@x,@rows] {
            each zip_strict(@order,[75,45,15]) as [@key,@y] {
                draw text([@x-6,@y],@key,anchor="east",size=11);
                each filter(@rows,r => first(@r)==@key) as @r {
                    draw rect([@x,@y-12],[@x+last(@r),@y+12],fill="accent");
                }
            }
        }"#,
    )
    .unwrap();
    for (key, y) in [("A", 75.), ("B", 45.), ("C", 15.)] {
        let labels = text_positions(&shared, key).collect::<Vec<_>>();
        assert_eq!(labels.len(), 2);
        close(labels[0].y, labels[1].y);
        assert!((labels[0].y - y).abs() < 6.);
    }
    let v = rects(&shared);
    assert_eq!(v.len(), 4);
    corners(v[0], 0., 63., 40., 87.);
    corners(v[1], 0., 3., 80., 27.);
    corners(v[2], 150., 33., 210., 57.);
    corners(v[3], 150., 3., 170., 27.);
}

#[test]
fn a_stack_accumulates_each_sign_from_the_same_horizontal_zero() {
    let src = r#"draw chart([10,15],[210,115],stacked=true,y_axis=options(categorical=true))
        | bar(x=[-1],y=[2000]) | bar(x=[2],y=[2000])
        | bar(x=[-3],y=["2000"]) | bar(x=[4],y=["2000"]);"#;
    let fig = compile(src).unwrap();
    let rects = bars(&fig, 210.);
    assert_eq!(rects.len(), 4);
    for (rect, (a, b)) in
        rects
            .into_iter()
            .zip([(90., 70.), (90., 130.), (70., 10.), (130., 210.)])
    {
        corners(rect, a, 25., b, 105.);
    }
    let zero = r#"draw chart([0,0],[150,32],y_axis=options(categorical=true))
        | bar(x=[0],y=["a long label"],legend="Count");"#;
    let fig = compile(zero).unwrap();
    assert!(bars(&fig, 150.).is_empty());
    assert!(texts(&fig).contains(&"a long label") && texts(&fig).contains(&"Count"));
    let fig = compile(&format!(
        "{zero}{}",
        zero.replace("[0,0],[150,32]", "[0,50],[150,82]")
            .replace("[0]", "[3]")
    ))
    .unwrap();
    corners(bars(&fig, 150.)[0], 0., 53.2, 150., 78.8);
}

#[test]
fn invalid_axes_series_and_data_keep_their_physical_names() {
    let base = r#"draw chart([0,0],[120,60],y_axis=options(categorical=true)) | bar(x=[1,2],y=["A","B"]);"#;
    for (from, to, part) in [
        ("y_axis", "x_axis=options(categorical=true),y_axis", "both"),
        ("y_axis", "x_axis=options(min=1),y_axis", "x_axis"),
        (
            "y_axis",
            "x_axis=options(logarithmic=true),y_axis",
            "x_axis",
        ),
        ("=true", "=true,autorotate=true", "autorotate"),
        ("=true", "=true,min=0", "min"),
        ("=true", "=true,max=2", "max"),
        ("=true", "=true,logarithmic=true", "logarithmic"),
        ("=true", "=true,ticks=options(step=2)", "ticks"),
        ("bar(", "line(", "line"),
        ("bar(", "scatter(", "scatter"),
        ("bar(", "histogram(upper=[2,3],", "histogram"),
        ("bar(", "bar(error=[1,0],", "error columns"),
        ("120,60", "300,25", "increase chart height"),
        ("[1,2]", "[1]", "x has 1, y has 2"),
        ("[1,2]", "[1,'bad']", "`x` at data row 2"),
        ("\"B\"", "\" \"", "`y` at data row 2"),
        ("\"A\",\"B\"", "1,\"1\"", "Duplicate category"),
    ] {
        let invalid = base.replace(from, to);
        let ds = compile(&invalid).unwrap_err();
        assert!(ds.iter().any(|d| d.msg.contains(part)), "{invalid} {ds:?}");
        if from == "=true" || from == "bar(" && !to.starts_with("bar(") {
            assert!(ds[0].msg.contains("y_axis"), "{invalid} {ds:?}");
        }
        if part == "x_axis" {
            assert!(ds[0].msg.contains("zero"), "{invalid} {ds:?}");
        }
    }
    for (row, column) in [
        ("['n','foo'],['kind','B']", "n"),
        ("['n',3],['kind',' ']", "kind"),
    ] {
        let src = format!(
            "draw chart([0,0],[300,180],y_axis=options(categorical=true))\n | bar(data=[[['n',8],['kind','A']],[{row}]],x='n',y='kind');"
        );
        let ds = compile(&src).unwrap_err();
        assert!(
            ds.iter()
                .any(|d| d.line == 2
                    && d.msg.contains(&format!("`{column}` at data row 2"))),
            "{ds:?}"
        );
    }
}

#[test]
fn table_labels_are_rows_and_values_control_width() {
    let src = "draw chart([0,0],[300,180],y_axis=options(categorical=true),
            x_axis=options(min=0,max=3000))
        | bar(data=@intervals,x=map(@intervals,r => @r:end-@r:start+1),y='gene');";
    let fig = compile_with(
        src,
        &data("intervals", &doc("topics/intervals/intervals.tsv")),
    )
    .unwrap();
    let v = bars(&fig, 300.);
    assert_eq!(v.len(), 6);
    corners(v[0], 0., 153., 106.2, 177.);
    corners(v[5], 0., 3., 40.5, 27.);
    let fig = compile(
        &ROWS
            .replace("360", "60")
            .replace("\"A\"", "\"很长的分类标签\""),
    )
    .unwrap();
    assert!(texts(&fig).contains(&"很长的分类标签"));
}

#[test]
fn first_year_is_at_the_top_and_short_text_moves_outside() {
    let source = example("spec/chart", "year-bars");
    let fig = compile(&source).unwrap();
    let years = bars(&fig, 320.);
    assert_eq!(years.len(), 8);
    for (i, n) in [38, 52, 61, 145, 48, 38, 38, 38].into_iter().enumerate() {
        let y = 180. - i as f32 * 24.;
        corners(years[i], 0., y - 9.6, (2 * n) as f32, y + 9.6);
    }
    let fig = topic("bar/letters", "rank-letters");
    let v = bars(&fig, 560.);
    assert_eq!(v.len(), 26);
    corners(v[0], 0., 502., 2.96, 518.);
    corners(v[21], 0., 82., 508.08, 98.);
    let fig2 = topic("intervals/intervals", "gene-lengths");
    for (f, name, x) in [
        (&fig, "0.1%", 8.96),
        (&fig, "12.7%", 502.08),
        (&fig2, "1062 bp", 100.2),
        (&fig2, "405 bp", 46.5),
    ] {
        assert!(
            text_positions(f, name).any(|p| (p.x - x).abs() < 0.001),
            "{name} {x}"
        );
    }
    let tsv = "letter\tfrequency\nA\t0.052\nZ\t0.002\n";
    let changed = compile_with(
        &example("charts/bar", "rank-letters"),
        &data("letters", tsv),
    )
    .unwrap();
    let v = bars(&changed, 560.);
    corners(v[0], 0., 22., 8., 38.);
    corners(v[1], 0., 2., 208., 18.);
}

#[test]
fn each_population_boundary_uses_the_original_count_and_rank() {
    let states = population(true);
    for (slug, share) in [("state-rows", false), ("state-shares", true)] {
        let fig = topic("bar/population", slug);
        let v = bars(&fig, 640.);
        assert_eq!(v.len(), 468);
        for (i, (name, ages)) in states.iter().enumerate() {
            let y = 1030. - 20. * i as f32;
            assert!(text_positions(&fig, name).any(|p| (p.y - y).abs() < 6.));
            let total = if share {
                ages.iter().sum::<u32>()
            } else {
                40_000_000
            };
            let project = |n| (640. * n as f64 / total as f64) as f32;
            let mut sum = 0;
            for (j, n) in ages.iter().enumerate() {
                corners(
                    v[52 * j + i],
                    project(sum),
                    y - 8.,
                    project(sum + n),
                    y + 8.,
                );
                sum += n;
            }
        }
        let changed =
            doc("charts/bar/population.tsv").replace("TX\t<10\t3983091", "TX\t<10\t0");
        let fig2 =
            compile_with(&example("charts/bar", slug), &data("population", &changed))
                .unwrap();
        assert_eq!(bars(&fig2, 640.).len(), 467);
    }
}

#[test]
fn missing_age_groups_are_never_filled_from_a_remainder() {
    let src = example("charts/bar", "state-shares");
    let tsv = doc("charts/bar/population.tsv");
    for bad in [
        tsv.replace("AL\t<10\t598478\n", ""),
        tsv.replace("AL\t<10\t598478", "AL\t10-19\t598478"),
        tsv.replace("AL\t<10\t598478", "AL\t<10\t-1"),
        tsv.lines()
            .map(|s| {
                if s.starts_with("AL\t") {
                    format!("{}\t0", s.rsplit_once('\t').unwrap().0)
                } else {
                    s.to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join("\n"),
    ] {
        let ds = compile_with(&src, &data("population", &bad)).unwrap_err();
        assert!(ds.iter().any(|d| d.msg.contains("AL")), "{ds:?}");
    }
    let no_oldest = tsv.replace("AL\t80+\t174781", "AL\t80+\t0");
    let fig = compile_with(&src, &data("population", &no_oldest)).unwrap();
    assert_eq!(bars(&fig, 640.).len(), 467);
}

#[test]
fn zero_divides_the_two_populations_and_proportions_use_the_source_values() {
    let fig = topic("bar/pyramid", "age-pyramid");
    let v = bars(&fig, 600.);
    assert_eq!(v.len(), 38);
    corners(v[18], 300., 2., 300. - 9_735_380. / 40_000., 18.);
    corners(v[37], 300., 2., 300. + 9_310_714. / 40_000., 18.);
    let fig = topic("composition", "base-rows");
    let v = bars(&fig, 400.);
    assert_eq!(v.len(), 36);
    for (j, (a, b)) in [(0., 19.55), (19.55, 46.65), (46.65, 72.8), (72.8, 100.)]
        .into_iter()
        .enumerate()
    {
        corners(v[j * 9], 4. * a, 162., 4. * b, 178.);
    }
}
