//! Opt-in sharing of one legend row among line and scatter series.

use helixlang::{
    Figure, Font, Item, P, Vars, compile, compile_files, compile_with,
    compile_with_source_map, svg, table,
};

fn labels(fig: &Figure) -> Vec<(&str, P)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Text { pos, text, .. } if pos.x > 210. => Some((text.as_str(), *pos)),
            _ => None,
        })
        .collect()
}

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.001, "{actual} != {expected}");
}

#[test]
fn unrelated_series_with_equal_text_keep_the_pre_link_svg_and_origins() {
    let source = include_str!("../docs/maintenance/data-graphics.md")
        .split_once("### 同名的独立系列")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin()).unwrap();
    assert_eq!(
        svg::to_svg(mapped.figure()),
        include_str!("golden/chart/legend.svg")
    );
    assert!(mapped.origins().iter().all(|o| o.line == 1));
    assert_eq!(labels(mapped.figure()).len(), 2);
}

#[test]
fn owner_orders_the_rows_and_series_order_controls_the_overlay() {
    let a = r#" | line(x=[1,3],y=[2,4],dash=[5,3],width=2,stroke=alpha("warm",0.5),legend_key=["group","A"])"#;
    let points = r#" | scatter(x=[1],y=[5],legend="B",legend_key=["group","B"])
 | scatter(x=[1,3],y=[2,4],stroke="accent",legend_key=["group","A"],
     legend="A")"#;
    for (layers, origins) in [
        (format!("{a}\n{points}"), [2, 3, 3, 3, 4, 4, 2, 4, 5]),
        (format!("{points}\n{a}"), [2, 2, 2, 3, 3, 3, 5, 4, 5]),
    ] {
        let source = format!("draw chart([0,0],[200,100])\n{layers};");
        let mapped =
            compile_with_source_map(&source, &Vars::new(), Font::builtin()).unwrap();
        let fig = mapped.figure();
        let plain = svg::to_svg(&compile(&source).unwrap());
        assert_eq!(svg::to_svg(fig), plain);
        assert!(!plain.contains("data-hxs"));
        let rows = labels(fig);
        assert_eq!(rows.iter().map(|r| r.0).collect::<Vec<_>>(), ["B", "A"]);
        for ((_, pos), y) in rows.iter().zip([86., 66.8]) {
            close(pos.x, 244.);
            close(pos.y, y);
        }
        let start = fig.items.len() - 9;
        let tail = &fig.items[start..];
        let traced = svg::to_svg_with_source_map(fig, mapped.origins()).unwrap();
        assert_eq!(
            mapped.origins()[start..]
                .iter()
                .map(|o| o.line)
                .collect::<Vec<_>>(),
            origins
        );
        assert!(mapped.origins()[..start].iter().all(|o| o.line == 1));
        let index = tail
            .iter()
            .position(|i| matches!(i, Item::Text { text, .. } if text == "A"))
            .unwrap();
        let (line, point) = if layers.starts_with(a) {
            (&tail[index - 2], &tail[index - 1])
        } else {
            (&tail[index - 1], &tail[index - 2])
        };
        let Item::Line { pts, style, .. } = line else {
            panic!("missing key line")
        };
        assert_eq!(style.dash.unwrap().parts(), [5., 3.]);
        close(style.stroke.unwrap().a, 0.5);
        assert_eq!(style.width, 2.);
        assert_eq!((pts[0].x, pts[1].x), (217., 237.));
        close(pts[0].y, 71.2);
        assert!(matches!(point, Item::Path { .. }));
        assert_eq!(traced.matches("stroke-dasharray=\"5 3\"").count(), 2);
    }
}

#[test]
fn key_components_and_chart_scope_are_independent_of_label_text() {
    let source = r#"
options(x=[1,2],y=[2,4],legend_key=["a:b","c"]) as @path;
draw chart([0,0],[200,100])
    | line(@path)
    | line(@path | with(legend_key=["a","b:c"],legend="A"))
    | scatter(x=[1],y=[2],legend="A")
    | scatter(x=[2],y=[4],style=options(legend_key=["a:b","c"]),legend="A")
    | scatter(x=[2],y=[4],legend_key=["a","b:c"]);
draw chart([0,150],[200,250])
    | scatter(x=[2],y=[4],legend_key=["a:b","c"],legend="A");"#;
    let fig = compile(source).unwrap();
    assert_eq!(
        labels(&fig).iter().map(|r| r.0).collect::<Vec<_>>(),
        ["A"; 4]
    );
    assert_eq!(
        fig.items
            .iter()
            .filter(|i| matches!(i, Item::Path { .. }))
            .count(),
        8
    );
    let lines: Vec<_> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Line { pts, .. } if pts[0].x > 210. => Some(pts[0].y),
            _ => None,
        })
        .collect();
    assert_eq!(lines.len(), 2);
    close(lines[0], 90.4);
    close(lines[1], 52.);
}

#[test]
fn style_keys_that_start_with_a_hash_are_literal_legend_text() {
    let source = r##"[[["key","#1"],["ink","#5b73ff"]],[["key","#5b73ff"],["ink","warm"]]] as @styles;
first(@styles) as @a;
last(@styles) as @b;
draw chart([0,0],[200,100])
    | line(x=[1,2],y=[2,4],stroke=@a:ink,legend_key=["run",@a:key])
    | scatter(x=[1],y=[2],stroke=@a:ink,legend_key=["run",@a:key],legend=@a:key)
    | scatter(x=[2],y=[4],stroke=@b:ink,legend=@b:key);"##;
    let fig = compile(source).unwrap();
    assert_eq!(
        labels(&fig).iter().map(|r| r.0).collect::<Vec<_>>(),
        ["#1", "#5b73ff"]
    );
    assert!(svg::to_svg(&fig).contains("stroke=\"#5b73ff\""));
    let invalid = source.replace("stroke=@a:ink", "stroke=@a:key");
    assert!(
        compile(&invalid).unwrap_err()[0]
            .msg
            .contains("Invalid color")
    );
}

#[test]
fn bounds_include_every_visible_contributor_about_the_same_origin() {
    let source = r#"group([circle([-15,6],4,stroke="warm",width=4),
    circle([-500,0],90,fill=alpha("warm",0),stroke="none")]) as @left;
group([circle([10,-4],5,fill="accent")]) as @right;
draw chart([0,0],[200,100])
    | scatter(x=[1],y=[1],mark=@left,legend_key=["g","A"])
    | line(x=[1,2],y=[1,2],width=6,legend_key=["g","A"],legend="A")
    | scatter(x=[2],y=[2],mark=@right,legend_key=["g","A"])
    | scatter(x=[2],y=[2],legend="B");"#;
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin()).unwrap();
    let fig = mapped.figure();
    let rows = labels(fig);
    assert_eq!(rows.len(), 2);
    // Left reaches -21, right reaches +15 and the top reaches +12.
    for (pos, y) in rows.iter().map(|r| r.1).zip([80.6, 56.]) {
        close(pos.x, 258.);
        close(pos.y, y);
    }
    let circles: Vec<_> = fig
        .items
        .iter()
        .zip(mapped.origins())
        .filter_map(|(i, o)| match i {
            Item::Circle { center, .. } => Some((*center, o.line)),
            _ => None,
        })
        .collect();
    assert_eq!(
        circles,
        [
            (P::new(-15., 6.), 5),
            (P::new(222., 91.), 5),
            (P::new(247., 81.), 7),
            (P::new(210., 96.), 7)
        ]
    );
    let stroke = [P::new(227., 85.), P::new(247., 85.)];
    assert!(fig.items.iter().any(|i| {
        matches!(i, Item::Line { pts, style, .. } if pts == &stroke && style.width == 6.)
    }));
}

#[test]
fn only_a_continuous_run_supplies_a_stroke() {
    let source = r#"draw chart([0,0],[200,100])
 | line(x=[1,3,6],y=[1,1,1],gap=1,mark="Diamond",dash=[4,2],legend_key=["k","a"])
 | scatter(x=[1],y=[2],legend="A",legend_key=["k","a"]);"#;
    for (gap, n) in [(1, 0), (2, 2)] {
        let fig = compile(&source.replace("gap=1", &format!("gap={gap}"))).unwrap();
        assert_eq!(labels(&fig).len(), 1);
        assert_eq!(svg::to_svg(&fig).matches("stroke-dasharray").count(), n);
        let key = &fig.items[fig.items.len() - 3..];
        assert_eq!(matches!(key[0], Item::Path { .. }), n == 0);
        assert!(matches!(key[1], Item::Path { .. }));
    }
}

#[test]
fn invalid_keys_and_unusable_samples_are_diagnosed() {
    for value in [
        "'A'",
        "['x']",
        "['x',1]",
        "[1,'x']",
        "['g','a','b']",
        "false",
    ] {
        let source = format!(
            "draw chart([0,0],[100,60])\n | line(x=[1],y=[2],\n   legend_key={value});"
        );
        let d = &compile(&source).unwrap_err()[0];
        assert_eq!((d.line, d.col), (3, 4), "{d:?}");
        assert!(
            d.msg.contains("legend_key") && d.msg.contains("text"),
            "{d:?}"
        );
    }
    for (series, msg) in [
        ("bar(x=['a'],y=[1]", "legend_key"),
        ("histogram(x=[1],upper=[2],y=[3]", "legend_key"),
        (
            "line(x=[1],y=[2],mark=group([circle([0,0],2)])",
            "only on `scatter`",
        ),
        ("scatter(x=[1],y=[2],mark=group([])", "at least one"),
        (
            "scatter(x=[1],y=[2],mark=group([circle([0,0],2,fill=alpha('warm',0))])",
            "no visible",
        ),
    ] {
        let axes = if series.starts_with("bar") {
            ", x_axis=options(categorical=true)"
        } else {
            ""
        };
        let source = format!(
            "draw chart([0,0],[100,60]{axes})\n | {series},legend_key=['g','A'],legend='A');"
        );
        let d = &compile(&source).unwrap_err()[0];
        assert!(d.msg.contains(msg), "{d:?}");
    }
}

#[test]
fn one_label_is_required_even_when_the_text_matches() {
    let source = r#"draw chart([0,0],[200,100])
 | line(x=[1,2],y=[2,4],
   legend_key=["组","A"])
 | scatter(x=[1],y=[2],
   legend_key=["组","A"]);"#;
    let d = &compile(source).unwrap_err()[0];
    assert_eq!((d.line, d.col), (3, 4), "{d:?}");
    assert!(
        d.msg.contains("missing") && d.msg.contains('组') && d.msg.contains('A'),
        "{d:?}"
    );
    for second in ["A", "alias"] {
        let both = source
            .replacen("legend_key=", "legend='A',legend_key=", 1)
            .replace(
                "   legend_key=",
                &format!("   legend='{second}',legend_key="),
            );
        let d = &compile(&both).unwrap_err()[0];
        assert_eq!((d.line, d.col), (5, 4), "{d:?}");
        assert!(
            d.msg.contains("line 3") && d.msg.contains("legend"),
            "{d:?}"
        );
    }
}

#[test]
fn imported_options_retain_their_consumer_and_bad_keys_point_to_the_library() {
    let main = r#"import("./lib.hxs") as @series;
draw chart([0,0],[200,100])
 | line(@series("A"))
 | scatter(@series("A") | with(
     legend="A"));"#;
    let library = "key => options(x=[1,2],y=[1,2],\n    legend_key=['group',@key])";
    let run = |source: &str, lib: &str| {
        compile_files(
            "main.hxs",
            &[
                ("main.hxs".into(), source.into()),
                ("lib.hxs".into(), lib.into()),
            ]
            .into(),
            &Vars::new(),
            Font::builtin(),
        )
    };
    let mapped = run(main, library).unwrap();
    let origins = mapped.origins();
    assert_eq!(
        origins[origins.len() - 6..]
            .iter()
            .map(|o| o.line)
            .collect::<Vec<_>>(),
        [3, 4, 4, 3, 4, 5]
    );
    let invalid = run(main, &library.replace("@key", "1")).unwrap_err();
    assert_eq!(
        (
            invalid[0].file.as_str(),
            invalid[0].diag.line,
            invalid[0].diag.col
        ),
        ("lib.hxs", 2, 5)
    );
    assert!(
        invalid[0].diag.msg.contains("called at main.hxs:3"),
        "{invalid:?}"
    );
    let missing =
        run(&main.replacen("series(\"A\")", "series(\"B\")", 1), library).unwrap_err();
    assert_eq!(
        (missing[0].file.as_str(), missing[0].diag.line),
        ("main.hxs", 3)
    );
}

#[test]
fn source_context_survives_nested_placement() {
    let mut lib = helixlang::Library::default();
    lib.register_pic(
        "keys",
        r#"each [0,1] as @n {
  draw group(opacity=0.5) {
    draw chart([0,0],[200,100])
      | line(x=[1,2],y=[1,2],legend_key=["g","k"])
      | scatter(x=[@n],y=[3],legend_key=["g","k"],
          legend="Label");
  }
}"#,
    )
    .unwrap();
    let mapped = lib
        .compile_with_source_map(
            "each [0,1] as @x {\n  draw usepic('keys',at=[@x,0]);\n}",
            &Vars::new(),
            Font::builtin(),
        )
        .unwrap();
    assert_eq!(mapped.origins().len(), 4);
    for (i, origin) in mapped.origins().iter().enumerate() {
        let children = &origin.children;
        let tail = &children[children.len() - 5..];
        assert_eq!(
            tail.iter().map(|o| o.line).collect::<Vec<_>>(),
            [4, 5, 4, 5, 6]
        );
        for o in tail {
            assert_eq!(o.each_copy, Some(i % 2 + 1));
            let call = o.usepic.unwrap();
            assert_eq!((call.line, call.each_copy), (2, Some(i / 2 + 1)));
        }
    }
}

#[test]
fn a_column_batch_keeps_its_storage_and_adds_one_key_marker() {
    let data = "x\ty\n1\t2\n3\t4";
    let source = r#"draw chart([0,0],[200,100])
        | line(x=[1,3],y=[2,4],legend_key=["run","t"],legend="Run")
        | scatter(data=@t,x="x",y="y",legend_key=["run","t"]);"#;
    let vars = Vars::from([(
        "t".into(),
        helixlang::Var::Columns("t".into(), table::read_columns(data).unwrap()),
    )]);
    let fig = compile_with(source, &vars).unwrap();
    let regular = compile_with(
        source,
        &Vars::from([("t".into(), table::read(data).unwrap().rows)]),
    )
    .unwrap();
    assert_eq!(svg::to_svg(&fig), svg::to_svg(&regular));
    assert!(
        matches!(fig.items.last().unwrap(), Item::Markers(batch) if batch.centers().len() == 2)
    );
    assert_eq!(
        fig.items
            .iter()
            .filter(|i| matches!(i, Item::Path { .. }))
            .count(),
        1
    );
}

fn composition() -> (&'static str, Vars) {
    let source = include_str!("../docs/topics/composition.md")
        .split_once("## 用线型和点形区分四列")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let data = table::read(include_str!("../docs/topics/composition.tsv")).unwrap();
    (source, Vars::from([("composition".into(), data.rows)]))
}

#[test]
fn the_composition_table_needs_both_line_and_point_encodings() {
    let (source, vars) = composition();
    let mapped = compile_with_source_map(source, &vars, Font::builtin()).unwrap();
    let fig = mapped.figure();
    let keys = ["A", "T", "G", "C"];
    let mut row = 0;
    for (i, it) in fig.items.iter().enumerate() {
        let Item::Text { text, .. } = it else {
            continue;
        };
        if !keys.contains(&text.as_str()) {
            continue;
        }
        assert_eq!(text, keys[row]);
        let ring = row % 2 == 0;
        let start = i - if ring { 2 } else { 3 };
        let Item::Line { pts, style, .. } = &fig.items[start] else {
            panic!("missing sample")
        };
        assert_eq!(style.dash.is_some(), row >= 2);
        close(pts[1].x - pts[0].x, 20.);
        let center = P::new(pts[0].x + 10., pts[0].y);
        if ring {
            assert!(
                matches!(&fig.items[i - 1], Item::Circle { center: c, .. } if *c == center)
            );
        } else {
            for it in &fig.items[i - 2..i] {
                let Item::Line { pts, .. } = it else {
                    panic!("missing cross")
                };
                close((pts[0].x + pts[1].x) * 0.5, center.x);
                close((pts[0].y + pts[1].y) * 0.5, center.y);
            }
        }
        let call = |i: usize| {
            source
                .lines()
                .nth(mapped.origins()[i].line as usize - 1)
                .unwrap()
        };
        assert!(call(start).contains("| line("));
        assert!((start + 1..=i).all(|j| call(j).contains("| scatter(")));
        row += 1;
    }
    assert_eq!(row, 4);
    assert_eq!(
        fig.items
            .iter()
            .filter(|i| matches!(i, Item::Line { pts, .. } if pts.len() == 9))
            .count(),
        4
    );
    assert_eq!(
        fig.items
            .iter()
            .filter(|i| matches!(i, Item::Circle { .. }))
            .count(),
        20
    );
    assert_eq!(
        svg::to_svg(fig),
        svg::to_svg(&compile_with(source, &vars).unwrap())
    );
    assert_eq!(
        svg::to_html(fig, "Bases")
            .matches("stroke-dasharray")
            .count(),
        4
    );
    assert!(helixlang::pdf::to_pdf(fig).unwrap().starts_with(b"%PDF-"));
    #[cfg(feature = "png")]
    {
        let raster =
            tiny_skia::Pixmap::decode_png(&helixlang::png::to_png(fig, 2).unwrap())
                .unwrap();
        assert_eq!((raster.width(), raster.height()), (1080, 552));
        let preview = helixlang::terminal::render(
            fig,
            &helixlang::terminal::Options {
                cols: 150,
                rows: 50,
                ..Default::default()
            },
        )
        .unwrap();
        let key_column: String = preview
            .lines()
            .flat_map(|line| line.chars().skip(130).filter(char::is_ascii_alphabetic))
            .collect();
        assert_eq!(key_column, "ATGC");
    }
}

#[test]
fn changing_dash_radius_or_font_preserves_the_data_positions() {
    let (source, vars) = composition();
    let centers = |fig: &Figure| {
        fig.items
            .iter()
            .filter_map(|item| match item {
                Item::Circle { center, .. } if center.x <= 454. => Some(*center),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let original = centers(&compile_with(source, &vars).unwrap());
    assert_eq!(original.len(), 18);
    for (from, to, on, x, first_y, step) in [
        ("dash=[4,2]", "dash=[2,2]", 2., 497.4, 214.4, 19.2),
        ("3.5,fill", "14.5,fill", 4., 506.5, 205.75, 27.85),
        ("x_axis=", "size=16,x_axis=", 4., 497.4, 211.4, 25.2),
    ] {
        let fig = compile_with(&source.replace(from, to), &vars).unwrap();
        assert_eq!(centers(&fig), original);
        let mut rows = 0;
        let mut dashed = 0;
        for item in &fig.items {
            if let Item::Line { style, .. } = item
                && let Some(dash) = style.dash
            {
                assert_eq!(dash.parts(), [on, 2.]);
                dashed += 1;
            }
            if let Item::Text { pos, size, .. } = item
                && pos.x > 454.
            {
                close(pos.x, x);
                close(pos.y + size * 0.4, first_y - rows as f32 * step);
                rows += 1;
            }
        }
        assert_eq!((rows, dashed), (4, 4));
    }
}

#[test]
fn a_linked_sample_needs_visible_ink_of_its_own() {
    for layer in [
        "line(x=[1,2],y=[2,3],width=0",
        "line(x=[1,2],y=[2,3],stroke=alpha('accent',0)",
        "scatter(x=[1],y=[2],stroke=alpha('warm',0)",
        "scatter(x=[1],y=[2],mark='Bar',width=0",
    ] {
        let source = format!(
            "draw chart([0,0],[200,100])\n | {layer},legend_key=['g','a'])\n | scatter(x=[1],y=[3],legend_key=['g','a'],legend='A');"
        );
        let d = &compile(&source).unwrap_err()[0];
        assert!(d.line == 2 && d.msg.contains("visible"), "{d:?}");
    }
    // A custom scatter mark supplies its own fill, independent of error bars.
    let source = r#"draw chart([0,0],[200,100])
 | scatter(x=[1],y=[1],stroke=alpha('accent',0),
    mark=group([circle([0,0],14.5,fill='warm')]),legend_key=['g','a'])
 | line(x=[1,2],y=[1,2],legend='A',legend_key=['g','a']);"#;
    let fig = compile(source).unwrap();
    assert_eq!(labels(&fig)[0].1.x, 251.);
    assert!(fig.items.iter().any(
        |i| matches!(i, Item::Circle { center, .. } if *center == P::new(230.5, 82.5))
    ));
}

#[test]
fn ordinary_samples_measure_thick_lines_and_large_builtin_marks() {
    let src = "draw chart([0,0],[200,120],x_axis=options(min=0,max=4),y_axis=options(min=0,max=4))
        | line(x=[1,3],y=[1,1],stroke='accent',width=28,legend='A')
        | line(x=[1,3],y=[3,3],stroke='warm',width=28,legend='B');";
    let plain = compile(src).unwrap();
    let linked =
        compile(&src.replace("legend='A'", "legend='A',legend_key=['k','A']")).unwrap();
    assert_eq!(labels(&plain), labels(&linked));
    assert_eq!(svg::to_svg(&plain), svg::to_svg(&linked));
    let rows = labels(&plain);
    close(rows[0].1.y - rows[1].1.y, 34.);
    let marks = src
        .replace("line(", "scatter(")
        .replace("width=28", "width=40,mark='Bar'");
    let plain = compile(&marks).unwrap();
    let rows = labels(&plain);
    assert!(rows[0].1.x >= 200. + 16. + 36. + 6.);
    assert!(rows[0].1.y - rows[1].1.y >= 42.);
}
