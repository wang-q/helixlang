//! The raster replaces only a series' vector paint, after positioning.
use helixlang::compile;

const CHART: &str = "draw chart([0,0],[100,100],x_axis=options(min=0,max=10),y_axis=options(min=0,max=10))";
const POINTS: &str = "scatter(x=[2,8],y=[2,8],r=4,fill='accent',stroke='none',raster=2)";

#[track_caller]
fn check_raster<T>(result: Result<T, Vec<helixlang::Diag>>) {
    if cfg!(feature = "png") {
        result.map(|_| ()).unwrap();
    } else {
        let errors = result.err().expect("accepted raster without PNG support");
        assert_eq!(errors.len(), 1);
        assert_eq!((errors[0].line, errors[0].col), (1, 145));
        assert!(errors[0].msg.contains("png") && errors[0].msg.contains("feature"));
    }
}

#[test]
fn single_source_entry_points_use_the_hosts_png_support() {
    use helixlang::{
        CompileOptions, Font, Library, Vars, WorkOptions, WorkProfile, compile_with,
        compile_with_font, compile_with_source_map, execute, execute_with,
        execute_with_font, execute_with_profile, execute_with_row, expr::Value,
    };

    let src = &format!("{CHART} | {POINTS};");
    let vars = &Vars::new();
    let font = Font::builtin();
    let library = Library::default();
    check_raster(compile(src));
    check_raster(compile_with(src, vars));
    check_raster(compile_with_font(src, vars, font));
    check_raster(compile_with_source_map(src, vars, font));
    check_raster(execute(src));
    check_raster(execute_with(src, vars));
    check_raster(execute_with_font(src, vars, font));
    check_raster(execute_with_profile(
        src,
        vars,
        font,
        &mut WorkProfile::default(),
    ));
    check_raster(execute_with_row(src, vars, &[], &[Value::Int(0)]));
    check_raster(library.compile(src, vars, font));
    check_raster(library.execute(src, vars, font));
    check_raster(library.compile_with_source_map(src, vars, font));
    check_raster(WorkOptions::default().execute(src, vars, font));
    check_raster(CompileOptions::default().execute(src, vars, font));
}

#[test]
fn project_entry_points_use_the_hosts_png_support() {
    use helixlang::{
        CompileOptions, Font, Vars, WorkOptions, WorkProfile, compile_files,
        compile_with_loader, compile_with_loader_and_profile,
    };

    let entry = "main.hxs";
    let src = &format!("{CHART} | {POINTS};");
    let vars = &Vars::new();
    let font = Font::builtin();
    let files = [(entry.to_owned(), src.clone())].into();
    let no_imports = |_: &str| unreachable!();
    for result in [
        compile_files(entry, &files, vars, font),
        compile_with_loader(entry, src, vars, font, no_imports, no_imports),
        compile_with_loader_and_profile(
            entry,
            src,
            vars,
            font,
            no_imports,
            no_imports,
            Some(&mut WorkProfile::default()),
        ),
        WorkOptions::default()
            .compile_with_loader(entry, src, vars, font, no_imports, no_imports),
        CompileOptions::default()
            .compile_with_loader(entry, src, vars, font, no_imports, no_imports),
    ] {
        check_raster(result.map_err(|errors| {
            errors
                .into_iter()
                .map(|err| {
                    assert_eq!(err.file, entry);
                    err.diag
                })
                .collect()
        }));
    }
}

#[cfg(not(feature = "png"))]
#[test]
fn requests_explain_the_required_feature() {
    let errors = compile(&format!("{CHART} | {POINTS};")).unwrap_err();
    assert!(
        errors[0].msg.contains("png") && errors[0].msg.contains("feature"),
        "{errors:?}"
    );
    assert!(compile(&format!("{CHART} | {};", POINTS.replace(",raster=2", ""))).is_ok());
}

#[cfg(feature = "png")]
mod enabled {
    use super::*;
    use helixlang::{
        Font, Item, Var, Vars, compile_with, compile_with_source_map, pdf, png, svg,
        table, terminal,
    };

    fn sample_count(items: &[Item]) -> usize {
        items
            .iter()
            .map(|item| match item {
                Item::Markers(batch) => batch.centers().len(),
                Item::Clip { items, .. } | Item::Opacity { items, .. } => {
                    sample_count(items)
                }
                _ => 0,
            })
            .sum()
    }

    #[test]
    fn only_the_selected_series_changes_and_its_sources_survive() {
        let source = format!(
            "draw text([5,115],'Before');\n{CHART} | {POINTS}
            | line(x=[0,10],y=[10,0],stroke='warm')
            | scatter(x=[5],y=[5],r=5,fill='accent');\ndraw text([5,-40],'After');"
        );
        let plain = compile(&source.replace(",raster=2", "")).unwrap();
        let mapped =
            compile_with_source_map(&source, &Vars::new(), Font::builtin()).unwrap();
        let fig = mapped.figure();
        assert_eq!(fig.bounds, plain.bounds);
        assert_eq!(sample_count(&fig.items), 2);
        assert_eq!(
            png::to_png(fig, 2).unwrap(),
            png::to_png(&plain, 2).unwrap()
        );
        assert_eq!(
            terminal::render(fig, &Default::default()).unwrap(),
            terminal::render(&plain, &Default::default()).unwrap()
        );
        let plain_svg = svg::to_svg(&plain);
        assert!(!plain_svg.contains("<image"));
        assert_eq!(plain_svg.matches("<circle ").count(), 3);
        for text in [
            svg::to_svg(fig),
            svg::to_svg_with_source_map(fig, mapped.origins()).unwrap(),
            svg::to_html_with_subsets(fig, "Plot").unwrap(),
            svg::to_print_svg(fig, &[]).unwrap(),
        ] {
            assert_eq!(text.matches("<image ").count(), 1);
            assert_eq!(text.matches("<circle ").count(), 1);
            let (before, after) = text.split_once("<image ").unwrap();
            assert!(before.contains("Before") && after.contains("After"));
            assert!(
                after.contains("data:image/png;base64,") && after.contains("<circle ")
            );
            assert!(after.contains("image-rendering=\"auto\""));
        }
        let pdf = pdf::to_pdf(fig).unwrap();
        let content = String::from_utf8_lossy(&pdf);
        for needle in [
            "/Subtype /Image",
            "/SMask",
            "/ToUnicode",
            "/Interpolate true",
        ] {
            assert!(content.contains(needle), "{needle}");
        }
        assert!(
            !String::from_utf8_lossy(&pdf::to_pdf(&plain).unwrap())
                .contains("/Subtype /Image")
        );
    }

    #[test]
    fn mapped_arrays_records_and_columns_share_pixels_and_order() {
        let data = "x\ty\tt\ts\n2\t8\t0\t4\n2\t8\t1\t4\n8\t2\t0\t1\n3\t9\t0\t0";
        let records = Vars::from([("d".into(), table::read(data).unwrap().rows)]);
        let columns = Vars::from([(
            "d".into(),
            Var::Columns("d".into(), table::read_columns(data).unwrap()),
        )]);
        let series = "data=@d,x='x',y='y',tone='t',magnitude='s'";
        let style = "domain=[0,1],palette=[alpha('#ff0000',0.5),alpha('#0000ff',0.5)],max=4,r=5,stroke='none',raster=2";
        let src = format!("{CHART} | scatter({series},{style});");
        let inline = src.replace(
            series,
            "x=[2,2,8,3],y=[8,8,2,9],tone=[0,1,0,0],magnitude=[4,4,1,0]",
        );
        let f = compile(&inline).unwrap();
        let text = svg::to_svg(&f);
        assert!(!text.contains("<circle ") && text.contains("<image "));
        for vars in [&records, &columns] {
            let compiled = compile_with(&src, vars).unwrap();
            assert_eq!(sample_count(&compiled.items), 3);
            assert_eq!(svg::to_svg(&compiled), text);
        }
        let reversed =
            compile(&inline.replace("tone=[0,1,0,0]", "tone=[1,0,0,0]")).unwrap();
        assert_ne!(svg::to_svg(&reversed), text);
        let empty = compile(&inline.replace("4,4,1,0", "0,0,0,0")).unwrap();
        assert_eq!(sample_count(&empty.items), 0);
        assert!(!svg::to_svg(&empty).contains("<image "));
    }

    #[test]
    fn logarithmic_scales_keep_the_same_centers_and_axes() {
        let axes = "options(min=1,max=100,logarithmic=true)";
        let src = format!(
            "draw chart([0,0],[200,100],x_axis={axes},y_axis={axes})
            | scatter(x=[1,10,100],y=[100,10,1],mark='Diamond',raster=2);"
        );
        let f = compile(&src).unwrap();
        let plain = compile(&src.replace(",raster=2", "")).unwrap();
        let points = f
            .items
            .iter()
            .find_map(|item| match item {
                Item::Markers(batch) => Some(batch.centers()),
                _ => None,
            })
            .unwrap();
        assert_eq!(points.len(), 3);
        assert_eq!((points[1].x, points[1].y), (100., 50.));
        assert_eq!(f.bounds, plain.bounds);
        assert_eq!(png::to_png(&f, 2).unwrap(), png::to_png(&plain, 2).unwrap());
        assert_eq!(svg::to_svg(&f).matches("<image ").count(), 1);
    }

    #[test]
    fn a_legend_sample_remains_vector() {
        let series = POINTS.replace("raster=2", "raster=2,legend='Cloud'");
        let fig = compile(&format!("{CHART} | {series};")).unwrap();
        let text = svg::to_svg(&fig);
        assert!(text.contains("Cloud") && text.contains("<image "));
        assert_eq!(text.matches("<circle ").count(), 1);
    }

    #[test]
    fn export_recipe_keeps_a_vector_highlight_and_overrides_the_host_scale() {
        use helixlang::CompileOptions;
        use std::num::NonZeroU32;
        let source = include_str!("../docs/INTEGRATIONS.md")
            .split_once("### 散点图的混合导出")
            .unwrap()
            .1
            .split_once("```hxs\n")
            .unwrap()
            .1
            .split_once("\n```")
            .unwrap()
            .0;
        let svg = svg::to_svg(&compile(source).unwrap());
        assert_eq!(svg.matches("<image ").count(), 1);
        assert_eq!(svg.matches("<circle ").count(), 1);
        let (_, above) = svg.split_once("<image ").unwrap();
        assert!(above.contains("<circle ") && above.contains("<path "));
        let export = CompileOptions {
            raster_scatter: NonZeroU32::new(3),
            ..Default::default()
        }
        .execute(source, &Vars::new(), Font::builtin())
        .unwrap();
        let scales: Vec<_> = export
            .figure
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Markers(batch) => batch.raster_scale(),
                _ => None,
            })
            .collect();
        assert_eq!(scales, [2, 3]);
        let pdf = pdf::to_pdf(&export.figure).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&pdf)
                .matches("/Subtype /Image")
                .count(),
            4
        );
    }

    #[test]
    fn clipping_happens_before_allocation_and_after_group_placement() {
        let axes = "options(min=-1000000000,max=1000000000,window=[0,10])";
        let src=format!("draw group(at=[40,20],opacity=0.5,rotate=90){{
            draw chart([0,0],[100,100],x_axis={axes},y_axis={axes})
            | scatter(x=[-1000000000,2,8,1000000000],y=[2,2,8,8],mark='Diamond',raster=2);
        }}");
        let f = compile(&src).unwrap();
        let svg = svg::to_svg(&f);
        assert_eq!(sample_count(&f.items), 4);
        let (start, _) = svg.split_once("<image ").unwrap();
        assert!(start.contains("clip-path=") && start.contains("opacity=\"0.5\""));
        let pdf = pdf::to_pdf(&f).unwrap();
        assert!(String::from_utf8_lossy(&pdf).contains("/SMask"));
        let hidden = compile(
            &src.replace("2,8,1000000000", "-20,-10,1000000000")
                .replace("y=[2,2,8,8]", "y=[-5,-5,-5,-5]"),
        )
        .unwrap();
        assert_eq!(sample_count(&hidden.items), 4);
        assert!(!svg::to_svg(&hidden).contains("<image "));
        assert!(
            !String::from_utf8_lossy(&pdf::to_pdf(&hidden).unwrap())
                .contains("/Subtype /Image")
        );
    }

    #[test]
    fn clipped_outliers_do_not_reserve_a_full_window() {
        let axes = "options(min=-10000,max=10000,window=[0,10])";
        for style in ["r=1,fill='warm',stroke='none'", "mark='Triangle'"] {
            let source = format!(
                "draw chart([0,0],[300,300],x_axis={axes},y_axis={axes})
                | scatter(x=[-10000,5,10000],y=[-10000,5,10000],{style},raster=50);"
            );
            let f = compile(&source).unwrap();
            assert_eq!(sample_count(&f.items), 3);
            assert!(svg::to_svg(&f).contains("<image "));
            let edge = source.replace("x=[-10000,5,", "x=[-10000,-0.01,");
            assert!(svg::to_svg(&compile(&edge).unwrap()).contains("<image "));
            let outside = source.replace("x=[-10000,5,", "x=[-10000,-1,");
            assert!(!svg::to_svg(&compile(&outside).unwrap()).contains("<image "));
        }
    }

    #[test]
    fn measured_panel_images_are_placed_after_layout() {
        let panel = format!("draw group(){{{CHART} | {POINTS};}}");
        let src =
            format!("draw group(columns=2,gap=[12,20],at=[40,50]){{{panel}{panel}}}");
        let f = compile(&src).unwrap();
        let s = svg::to_svg(&f);
        let xs: Vec<f32> = s
            .split("<image ")
            .skip(1)
            .map(|r| {
                r.split_once(" x=\"")
                    .unwrap()
                    .1
                    .split('"')
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap()
            })
            .collect();
        assert_eq!(xs.len(), 2);
        assert!(xs[1] - xs[0] > 100., "{xs:?}");
        assert_eq!(
            f.bounds,
            compile(&src.replace(",raster=2", "")).unwrap().bounds
        );
    }

    #[test]
    fn unsupported_parameters_and_unrepresentable_images_have_diagnostics() {
        for value in ["0", "-1", "1.25", "true", "'auto'", "4294967296"] {
            let src = format!("{CHART} | scatter(x=[1],y=[2],raster={value});");
            let e = compile(&src).unwrap_err();
            assert!(
                e[0].msg.contains("raster") && e[0].msg.contains("positive integer"),
                "{value}: {e:?}"
            );
        }
        for (series, msg) in [
            ("line(x=[1,2],y=[2,3],raster=1)", "raster"),
            ("scatter(x=[1],y=[2],error=[1],raster=1)", "interval"),
            ("scatter(x=[1],y=[2],low=[1],high=[3],raster=1)", "interval"),
            (
                "scatter(x=[1],y=[2],mark=group([circle([0,0],1)]),raster=1)",
                "built-in",
            ),
            (
                "scatter(x=[1,9],y=[1,9],raster=4294967295)",
                "64 megapixels",
            ),
        ] {
            let e = compile(&format!("{CHART}\n | {series};")).unwrap_err();
            assert!(e[0].msg.contains(msg), "{series}: {e:?}");
            assert_eq!(e[0].line, 2, "{e:?}");
        }
        let e = compile(
            "draw chart([0,0],[100,100],x_axis=options(categorical=true))
            | scatter(x=['a','b'],y=[1,2],raster=2);",
        )
        .unwrap_err();
        assert!(e[0].msg.contains("numeric axes"), "{e:?}");
    }

    #[test]
    fn aggregate_image_budget_is_checked_before_painting() {
        let series = POINTS.replace("raster=2", "raster=100");
        let src = format!("{CHART} | {series} | {series};");
        let e = compile(&src).unwrap_err();
        assert!(e[0].msg.contains("64 megapixels"), "{e:?}");
    }

    #[test]
    #[ignore = "exports one million scatter points in release mode"]
    fn a_million_centers_produce_one_image_without_hidden_vector_copies() {
        use std::fmt::Write;
        let mut data = String::from("x\ty\n");
        for i in 0..1_000_000 {
            writeln!(data, "{}\t{}", i % 1000, i / 1000).unwrap();
        }
        let columns = Vars::from([(
            "d".into(),
            Var::Columns("d".into(), table::read_columns(&data).unwrap()),
        )]);
        let fig = compile_with(
            "draw chart([0,0],[1000,1000]) | scatter(data=@d,x='x',y='y',raster=2);",
            &columns,
        )
        .unwrap();
        assert_eq!(sample_count(&fig.items), 1_000_000);
        let svg = svg::to_svg(&fig);
        assert_eq!(svg.matches("<image ").count(), 1);
        assert!(svg.matches("<path ").count() < 100);
        assert!(!svg.contains("<circle "));
        let pdf = pdf::to_pdf(&fig).unwrap();
        assert!(String::from_utf8_lossy(&pdf).contains("/Subtype /Image"));
        // One 2018 by 2018 RGBA image fits even without compression.
        assert!(pdf.len() < 17_000_000 && svg.len() < 23_000_000);
    }
}
