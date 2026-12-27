//! Shared axis bindings and cross-panel annotations for data charts.

use helixlang::{
    Item, P, Rgba, Vars, compile, compile_with, execute, palette, svg, table,
};

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.02
}

fn point_close(a: P, b: P) -> bool {
    close(a.x, b.x) && close(a.y, b.y)
}

fn published(section: &str) -> &'static str {
    let text: &'static str = include_str!("../docs/maintenance/data-graphics.md");
    let tail = text.split_once(section).unwrap().1;
    let start = tail.find("```hxs\n").unwrap() + "```hxs\n".len();
    let rest = &tail[start..];
    let end = rest.find("\n```").unwrap();
    &rest[..end]
}

fn p2() -> &'static str {
    published("### P2 复核结果")
}

fn p3() -> &'static str {
    published("### P3 复核结果")
}

fn data_line(fig: &helixlang::Figure, color: Rgba, points: usize) -> Vec<P> {
    fig.items
        .iter()
        .find_map(|item| match item {
            Item::Line { pts, style, .. }
                if pts.len() == points && style.stroke == Some(color) =>
            {
                Some(pts.clone())
            }
            _ => None,
        })
        .expect("expected data line")
}

fn annotation(fig: &helixlang::Figure) -> Vec<P> {
    fig.items
        .iter()
        .find_map(|item| match item {
            Item::Line { pts, style, .. }
                if style.dash.is_some() && style.stroke == Some(palette::text()) =>
            {
                Some(pts.clone())
            }
            _ => None,
        })
        .expect("expected annotation line")
}

fn count_text(fig: &helixlang::Figure, wanted: &str) -> usize {
    fig.items
        .iter()
        .filter(|item| matches!(item, Item::Text { text, .. } if text == wanted))
        .count()
}

#[test]
fn range_helpers_match_chart_auto_axes() {
    let source = p2();
    let prefix = source.split_once("[1,2,3] as @a;").unwrap().0;
    let auto = format!(
        "{prefix}draw chart([0,0],[100,100]) | scatter(x=[1],y=[7],stroke=\"accent\");"
    );
    let shared = format!(
        "{prefix}draw chart([0,0],[100,100],style=options(x_axis=options(min=first(@range([1])),max=last(@range([1]))),y_axis=options(min=first(@range([7])),max=last(@range([7]))))) | scatter(x=[1],y=[7],stroke=\"accent\");"
    );
    assert_eq!(
        svg::to_svg(&compile(&shared).unwrap()),
        svg::to_svg(&compile(&auto).unwrap())
    );

    let log_prefix = prefix.replace("false as @log;", "true as @log;");
    let auto = format!(
        "{log_prefix}draw chart([0,0],[100,100],style=options(x_axis=options(logarithmic=true),y_axis=options(min=0,max=10))) | scatter(x=[100],y=[5],stroke=\"accent\");"
    );
    let shared = format!(
        "{log_prefix}draw chart([0,0],[100,100],style=options(x_axis=options(min=first(@range([100])),max=last(@range([100])),logarithmic=true),y_axis=options(min=0,max=10))) | scatter(x=[100],y=[5],stroke=\"accent\");"
    );
    assert_eq!(
        svg::to_svg(&compile(&shared).unwrap()),
        svg::to_svg(&compile(&auto).unwrap())
    );

    let auto = format!(
        "{prefix}draw chart([0,0],[100,100]) | line(x=[1,2,3],y=[2,5,8],error=[1,1,2],stroke=\"accent\");"
    );
    let shared = format!(
        "{prefix}@extent([2,5,8],[1,1,2]) as @yr;\ndraw chart([0,0],[100,100],style=options(x_axis=options(min=1,max=3),y_axis=options(min=first(@yr),max=last(@yr)))) | line(x=[1,2,3],y=[2,5,8],error=[1,1,2],stroke=\"accent\");"
    );
    assert_eq!(
        svg::to_svg(&compile(&shared).unwrap()),
        svg::to_svg(&compile(&auto).unwrap())
    );

    let p2_fig = compile(source).unwrap();
    let log_source = source.replace("false as @log;", "true as @log;");
    let log_fig = compile(&log_source).unwrap();
    let auto_log = log_source.replace(
        "options(x_axis=options(min=first(@xrange),max=last(@xrange),logarithmic=@log),",
        "options(x_axis=options(logarithmic=true),",
    );
    assert_ne!(auto_log, log_source);
    assert_eq!(
        svg::to_svg(&compile(&auto_log).unwrap()),
        svg::to_svg(&log_fig)
    );
    assert_eq!(p2_fig.items.len(), 72);
}

#[test]
fn shared_panels_keep_alignment_across_widths() {
    let source = p2();
    let fig = compile(source).unwrap();
    let accent = palette::get("accent").unwrap();
    let warm = palette::get("warm").unwrap();
    let top = data_line(&fig, accent, 3);
    let bottom = data_line(&fig, warm, 3);
    let expected_top = [
        (20., 160. + 1. / 9. * 100.),
        (120., 160. + 4. / 9. * 100.),
        (220., 160. + 7. / 9. * 100.),
    ];
    let expected_bottom = [
        (120., 20. + 3. / 9. * 100.),
        (220., 20. + 5. / 9. * 100.),
        (320., 20. + 6. / 9. * 100.),
    ];
    for (got, (x, y)) in top.iter().zip(expected_top) {
        assert!(point_close(*got, P::new(x, y)), "{got:?} != ({x},{y})");
    }
    for (got, (x, y)) in bottom.iter().zip(expected_bottom) {
        assert!(point_close(*got, P::new(x, y)), "{got:?} != ({x},{y})");
    }
    assert!(
        fig.items.iter().any(|item| matches!(
            item,
            Item::Line { pts, style, .. }
                if style.stroke == Some(accent)
                    && pts.iter().any(|p| close(p.x, 220.) && close(p.y, 260.))
        )),
        "top error endpoint reaches the shared y maximum"
    );
    assert_eq!(count_text(&fig, "1.5"), 2);
    assert_eq!(count_text(&fig, "2"), 2);
    assert_eq!(count_text(&fig, "10"), 2);

    let narrow_source = source.replace(
        "draw chart([20,20],[320,120],style=@axes)",
        "draw chart([20,20],[80,120],style=@axes)",
    );
    let narrow = compile(&narrow_source).unwrap();
    let bottom = data_line(&narrow, warm, 3);
    let expected = [
        (40., 20. + 3. / 9. * 100.),
        (60., 20. + 5. / 9. * 100.),
        (80., 20. + 6. / 9. * 100.),
    ];
    for (got, (x, y)) in bottom.iter().zip(expected) {
        assert!(point_close(*got, P::new(x, y)), "{got:?} != ({x},{y})");
    }
    assert_eq!(count_text(&narrow, "1.5"), 1);
    assert_eq!(count_text(&narrow, "1.0"), 2);

    let overflow = source.replace(
        "y_axis=options(min=first(@yrange),max=last(@yrange))",
        "y_axis=options(min=0,max=9)",
    );
    let errs = compile(&overflow).unwrap_err();
    assert!(
        errs[0]
            .msg
            .contains("Axis limits must increase and include all data and error bars"),
        "{errs:?}"
    );
}

#[test]
fn annotation_follows_samples_through_layout_changes() {
    let accent = palette::get("accent").unwrap();
    let warm = palette::get("warm").unwrap();

    let base = compile(p3()).unwrap();
    let top = data_line(&base, accent, 3);
    let bottom = data_line(&base, warm, 3);
    let line = annotation(&base);
    assert_eq!(line.len(), 2);
    assert!(point_close(line[0], top[1]), "{line:?} vs {top:?}");
    assert!(point_close(line[1], bottom[0]), "{line:?} vs {bottom:?}");
    assert!(point_close(line[0], P::new(120., 204.444)));
    assert!(point_close(line[1], P::new(120., 53.333)));

    let wide_source = p3().replace("320 as @right;", "470 as @right;");
    let wide = compile(&wide_source).unwrap();
    let top = data_line(&wide, accent, 3);
    let bottom = data_line(&wide, warm, 3);
    let line = annotation(&wide);
    assert!(point_close(line[0], P::new(170., 204.444)), "{line:?}");
    assert!(point_close(line[1], P::new(170., 53.333)), "{line:?}");
    assert!(point_close(line[0], top[1]), "{line:?} vs {top:?}");
    assert!(point_close(line[1], bottom[0]), "{line:?} vs {bottom:?}");

    let log_source = p3().replace("false as @log;", "true as @log;");
    let log = compile(&log_source).unwrap();
    let top = data_line(&log, accent, 3);
    let bottom = data_line(&log, warm, 3);
    let line = annotation(&log);
    assert!(point_close(line[0], P::new(110.31, 204.444)), "{line:?}");
    assert!(point_close(line[1], P::new(110.31, 53.333)), "{line:?}");
    assert!(point_close(line[0], top[1]), "{line:?} vs {top:?}");
    assert!(point_close(line[1], bottom[0]), "{line:?} vs {bottom:?}");

    let grouped_source = format!("draw group(at=[30,10], scale=1.5) {{\n{}\n}}", p3());
    let grouped = compile(&grouped_source).unwrap();
    let top = data_line(&grouped, accent, 3);
    let bottom = data_line(&grouped, warm, 3);
    let line = annotation(&grouped);
    assert!(point_close(line[0], P::new(210., 10. + 1.5 * 204.444)));
    assert!(point_close(line[1], P::new(210., 10. + 1.5 * 53.333)));
    assert!(point_close(line[0], top[1]), "{line:?} vs {top:?}");
    assert!(point_close(line[1], bottom[0]), "{line:?} vs {bottom:?}");
}

#[test]
fn drawing_the_annotation_first_does_not_change_axes_or_ticks() {
    let source = p3();
    let line_stmt = "draw line([@px(2),@top_y(5)],[@px(2),@bottom_y(4)],stroke=\"text\",dash=\"dotted\");";
    assert!(source.contains(line_stmt));
    let moved = source.replacen(line_stmt, "", 1).replacen(
        "draw chart([@left,@t0],[@right,@t1],style=@axes)",
        &format!("{line_stmt}\ndraw chart([@left,@t0],[@right,@t1],style=@axes)"),
        1,
    );
    let base = compile(source).unwrap();
    let moved = compile(&moved).unwrap();
    let accent = palette::get("accent").unwrap();
    let warm = palette::get("warm").unwrap();
    assert_eq!(data_line(&base, accent, 3), data_line(&moved, accent, 3));
    assert_eq!(data_line(&base, warm, 3), data_line(&moved, warm, 3));
    assert_eq!(annotation(&base), annotation(&moved));
    let texts = |fig: &helixlang::Figure| {
        let mut out: Vec<(String, P)> = fig
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Text { text, pos, .. } => Some((text.clone(), *pos)),
                _ => None,
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.x.total_cmp(&b.1.x)));
        out
    };
    let a = texts(&base);
    let b = texts(&moved);
    assert_eq!(a.len(), b.len());
    for ((ta, pa), (tb, pb)) in a.iter().zip(&b) {
        assert_eq!(ta, tb);
        assert!(point_close(*pa, *pb), "{pa:?} != {pb:?}");
    }
}

#[test]
fn row_by_key_prototype_has_missing_and_duplicate_limits() {
    let rows = r#"[[["key","A"],["series","neg"],["x",2]],[["key","B"],["series","pos"],["x",3]],[["key","A"],["series","pos"],["x",4]]]"#;
    let data = format!("{rows} as @rows;\n");
    let value = |expr: &str| execute(&format!("{data}{expr}")).unwrap().result;
    assert_eq!(
        value("row_by_key(@rows,\"B\"):x"),
        execute("3").unwrap().result
    );
    assert_eq!(
        value("row_by_key(@rows,\"A\"):x"),
        execute("2").unwrap().result
    );
    assert_eq!(
        value("row_by_key(@rows,\"A\"):series"),
        execute("\"neg\"").unwrap().result
    );
    let err = execute(&format!("{data}row_by_key(@rows,\"Z\")")).unwrap_err();
    assert!(err[0].msg.contains("Table has no row"), "{err:?}");
    let kept = format!(
        "{data}@rows | filter(r => @r:key != \"B\") as @kept;\nrow_by_key(@kept,\"B\")"
    );
    let err = execute(&kept).unwrap_err();
    assert!(err[0].msg.contains("Table has no row"), "{err:?}");
    assert!(err[0].msg.contains("B"), "{err:?}");
}

const SHARED: &str = include_str!("../docs/topics/shared.tsv");

fn topic(rows: &str) -> Result<helixlang::Figure, Vec<helixlang::Diag>> {
    let page: &'static str = include_str!("../docs/topics/shared.md");
    let start = page.find("```hxs\n").unwrap() + "```hxs\n".len();
    let rest = &page[start..];
    let code = &rest[..rest.find("\n```").unwrap()];
    let data = table::read(rows).unwrap();
    let vars = Vars::from([("shared".into(), data.rows)]);
    compile_with(code, &vars)
}

#[test]
fn shared_topic_annotation_matches_sample_centers() {
    let fig = topic(SHARED).unwrap();
    let accent = palette::get("accent").unwrap();
    let warm = palette::get("warm").unwrap();
    let top = data_line(&fig, accent, 3);
    let bottom = data_line(&fig, warm, 3);
    let line = annotation(&fig);
    assert!(point_close(line[0], top[1]), "{line:?} vs {top:?}");
    assert!(point_close(line[1], bottom[0]), "{line:?} vs {bottom:?}");
    assert!(point_close(line[0], P::new(120., 180. + 4. / 9. * 100.)));
    assert!(point_close(line[1], P::new(120., 20. + 3. / 9. * 100.)));
}

#[test]
fn constant_y_with_zero_errors_uses_linear_padding_even_on_log_x() {
    let rows = "panel\tx\ty\terr\ntop\t1\t5\t0\ntop\t2\t5\t0\nbottom\t2\t5\t0\nbottom\t3\t5\t0\n";
    let fig = topic(rows).unwrap();
    assert_eq!(annotation(&fig), [P::new(170., 230.), P::new(170., 70.)]);
    for source in [p2(), p3()] {
        let prefix = source.split_once("[1,2,3] as @a;").unwrap().0;
        let prefix = prefix.replace("false as @log;", "true as @log;");
        for y in [5, -20] {
            let series = format!(" | line(x=[1,2],y=[{y},{y}],error=[0,0]);");
            let auto = format!(
                "draw chart([0,0],[200,100],x_axis=options(logarithmic=true)){series}"
            );
            let shared = format!(
                "{prefix}@extent([{y},{y}],[0,0]) as @yr;
                draw chart([0,0],[200,100],x_axis=options(logarithmic=@log),y_axis=options(min=first(@yr),max=last(@yr))){series}"
            );
            assert_eq!(
                svg::to_svg(&compile(&shared).unwrap()),
                svg::to_svg(&compile(&auto).unwrap())
            );
        }
    }
}

#[test]
fn other_panels_do_not_change_ranges_or_annotation() {
    let extra = format!("{SHARED}\nother\t100\t100\t1\n");
    assert_eq!(
        svg::to_svg(&topic(SHARED).unwrap()),
        svg::to_svg(&topic(&extra).unwrap())
    );
}

#[test]
fn annotation_requires_one_target_in_each_panel() {
    for (panel, y) in [("top", 5), ("bottom", 4)] {
        let row = format!("{panel}\t2\t{y}\t1");
        let duplicate = format!("{panel}\t2\t7\t1");
        for (replacement, n) in [
            (String::new(), 0),
            (format!("{row}\n{duplicate}"), 2),
            (format!("{duplicate}\n{row}"), 2),
        ] {
            let errors = topic(&SHARED.replace(&row, &replacement)).unwrap_err();
            let msg = &errors[0].msg;
            assert!(
                msg.contains(&format!("{panel} x=2 matches={n}")),
                "{errors:?}"
            );
        }
    }
}

#[test]
fn explicit_shared_tick_step_places_both_panels_at_the_same_x() {
    let source =
        p2().replace("logarithmic=@log", "logarithmic=@log,ticks=options(step=1)");
    let fig = compile(&source).unwrap();
    for (i, label) in ["1", "2", "3", "4"].iter().enumerate() {
        let x = 20. + 100. * i as f32;
        let positions: Vec<_> = fig
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Text { text, pos, .. } if text == label && close(pos.x, x) => {
                    Some(pos.y)
                }
                _ => None,
            })
            .collect();
        assert_eq!(positions.len(), 2, "{label} at {x}");
        assert!(close(positions[0] - positions[1], 140.));
    }
    assert_eq!(count_text(&fig, "1.5"), 0);
}

fn trial(heading: &str) -> &'static str {
    include_str!("../docs/design/19-layered-graphics.md")
        .split_once(heading)
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0
}

fn panels(
    source: &str,
    rows: &str,
) -> Result<helixlang::SourceMappedFigure, Vec<helixlang::FileDiag>> {
    helixlang::compile_with_loader(
        "panels.hxs",
        source,
        &Vars::from([("shared".into(), table::read(rows).unwrap().rows)]),
        helixlang::Font::builtin(),
        |id| Ok(id.into()),
        |id| {
            assert_eq!(id, "lib/bounds.hxs");
            Ok(trial("### 按显示行取原值范围").into())
        },
    )
}

#[test]
fn imported_bounds_follow_the_selected_axes() {
    let source = trial("### 三种共享关系");
    let fixed = panels(source, SHARED).unwrap();
    assert_eq!(
        svg::to_svg(fixed.figure()),
        svg::to_svg(&topic(SHARED).unwrap())
    );
    let extra = format!("{SHARED}\nhidden\t1000\t-1000\t20\n");
    let (header, rows) = SHARED.split_once('\n').unwrap();
    let reversed = format!(
        "{header}\n{}",
        rows.lines().rev().collect::<Vec<_>>().join("\n")
    );
    for (choice, ranges, x, y) in [
        (
            "[@x,@y,@x,@y]",
            "[[1,4],[1,10],[1,4],[1,10]]",
            [120., 120.],
            53.33333,
        ),
        (
            "[@x,@t:y,@x,@b:y]",
            "[[1,4],[1,10],[1,4],[3,8]]",
            [120., 120.],
            40.,
        ),
        (
            "[@t:x,@t:y,@b:x,@b:y]",
            "[[1,3],[1,10],[2,4],[3,8]]",
            [170., 20.],
            40.,
        ),
    ] {
        let program = source.replace("[@x,@y,@x,@y]", choice);
        let mapped = panels(&program, SHARED).unwrap();
        let fig = mapped.figure();
        let expected = panels(&program.replace(choice, ranges), SHARED).unwrap();
        assert_eq!(svg::to_svg(fig), svg::to_svg(expected.figure()));
        let target = annotation(fig);
        assert!(point_close(target[0], P::new(x[0], 224.44444)));
        assert!(point_close(target[1], P::new(x[1], y)));
        assert!(point_close(
            target[0],
            data_line(fig, palette::get("accent").unwrap(), 3)[1]
        ));
        assert!(point_close(
            target[1],
            data_line(fig, palette::get("warm").unwrap(), 3)[0]
        ));
        for input in [&extra, &reversed] {
            assert_eq!(
                svg::to_svg(fig),
                svg::to_svg(panels(&program, input).unwrap().figure())
            );
        }
    }
}

#[test]
fn imported_bounds_keep_the_annotation_on_both_samples() {
    let source = trial("### 三种共享关系");
    let changed = SHARED.replace("bottom\t4\t7\t1", "bottom\t4\t7\t5");
    let constant = "panel\tx\ty\terr\ntop\t1\t5\t0\ntop\t2\t5\t0\nbottom\t2\t5\t0\nbottom\t4\t5\t0\n";
    for (program, rows, x, upper, lower) in [
        (
            source.to_string(),
            changed.as_str(),
            120.,
            216.3636,
            47.2727,
        ),
        (
            source.replace("320 as @right", "470 as @right"),
            SHARED,
            170.,
            224.4444,
            53.3333,
        ),
        (
            source.replace("false as @log", "true as @log"),
            SHARED,
            110.309,
            224.4444,
            53.3333,
        ),
        (source.to_string(), constant, 120., 230., 70.),
    ] {
        let mapped = panels(&program, rows).unwrap();
        let fig = mapped.figure();
        let target = annotation(fig);
        for (i, ink, y) in [(0, "accent", upper), (1, "warm", lower)] {
            assert!(point_close(target[i], P::new(x, y)));
            let samples = data_line(
                fig,
                palette::get(ink).unwrap(),
                if rows == constant { 2 } else { 3 },
            );
            assert!(point_close(target[i], samples[1 - i]));
        }
        let caps = fig.items.iter().filter(|item| matches!(
            item, Item::Line { pts, style, .. } if pts.len() == 2 && style.width == 2.
                && close(pts[0].y, pts[1].y) && close(pts[1].x - pts[0].x, 6.)
        )).count();
        assert_eq!(caps, if rows == constant { 0 } else { 12 });
        let ticks = |baseline: f32| {
            fig.items
                .iter()
                .filter_map(|item| match item {
                    Item::Text { text, pos, .. } if close(pos.y, baseline) => {
                        Some((text.as_str(), pos.x))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let top = ticks(160.);
        assert!(top.len() >= 2);
        assert_eq!(top, ticks(0.));
    }
}

#[test]
fn imported_bounds_reject_invalid_limits_and_ambiguous_targets() {
    let source = trial("### 三种共享关系");
    for (program, rows, message) in [
        (
            source.replace("@linear(@y) as @yr", "[1,9] as @yr"),
            SHARED.to_string(),
            "include all data and error bars",
        ),
        (
            source.replace("y_axis=options(", "y_axis=options(logarithmic=true,"),
            SHARED.replace("top\t1\t2\t1", "top\t1\t2\t2"),
            "positive limits",
        ),
        (
            source.to_string(),
            SHARED.replace("top\t2\t5\t1", ""),
            "top x=2 matches=0",
        ),
        (
            source.to_string(),
            format!("{SHARED}\nbottom\t2\t9\t1"),
            "bottom x=2 matches=2",
        ),
    ] {
        let errors = panels(&program, &rows).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| e.file == "panels.hxs" && e.diag.msg.contains(message)),
            "{errors:?}"
        );
    }
}

#[test]
fn independent_tables_train_one_axis_pair_without_the_annotation() {
    let mut vars = Vars::new();
    let (header, rows) = SHARED.split_once('\n').unwrap();
    for panel in ["top", "bottom"] {
        let selected = rows
            .lines()
            .filter(|line| line.starts_with(panel))
            .collect::<Vec<_>>()
            .join("\n");
        vars.insert(
            panel.into(),
            table::read(&format!("{header}\n{selected}")).unwrap().rows,
        );
    }
    let source = trial("### 两张表画在同一个面板");
    let expected = source.replace(
        "chart([0,0],[300,90])",
        "chart([0,0],[300,90],x_axis=options(min=1,max=4),y_axis=options(min=1,max=10))",
    );
    let marked = compile_with(source, &vars).unwrap();
    assert_eq!(
        svg::to_svg(&marked),
        svg::to_svg(&compile_with(&expected, &vars).unwrap())
    );
    let mut unmarked = marked;
    assert!(matches!(unmarked.items.pop(), Some(Item::Line { .. })));
    let chart = source.split_once("draw line(").unwrap().0;
    let plain = compile_with(chart, &vars).unwrap();
    // Remove the outer ink bounds of the annotation as well as its item.
    unmarked.bounds = plain.bounds;
    assert_eq!(svg::to_svg(&unmarked), svg::to_svg(&plain));
    assert_eq!(
        data_line(&unmarked, palette::get("accent").unwrap(), 3)[0],
        P::new(0., 10.)
    );
    assert_eq!(
        data_line(&unmarked, palette::get("warm").unwrap(), 3)[2],
        P::new(300., 60.)
    );
}

#[test]
fn a_repeated_background_participates_in_both_panels_without_sharing_a_label() {
    let source = trial("### 在两个面板重复全表的背景点");
    let vars = Vars::from([("shared".into(), table::read(SHARED).unwrap().rows)]);
    let shared = compile_with(source, &vars).unwrap();
    let circles = |fig: &helixlang::Figure| {
        fig.items
            .iter()
            .filter_map(|it| match it {
                Item::Circle { center, .. } if center.x <= 300. => Some(*center),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let points = circles(&shared);
    assert_eq!(points.len(), 12);
    assert_eq!(count_text(&shared, "All"), 1);
    for (a, b) in points[..6].iter().zip(&points[6..]) {
        assert!(point_close(*a, P::new(b.x, b.y + 140.)));
    }
    let top = palette::get("accent").unwrap();
    let bottom = palette::get("warm").unwrap();
    assert_eq!(data_line(&shared, top, 3), points[..3]);
    assert_eq!(data_line(&shared, bottom, 3), points[9..]);
    let local = source
        .replace(
            "@background | with(legend",
            "@background | with(data=@top,legend",
        )
        .replace(
            "scatter(@background)",
            "scatter(@background | with(data=@bottom))",
        );
    let local = compile_with(&local, &vars).unwrap();
    assert_eq!(circles(&local).len(), 6);
    assert!(point_close(
        data_line(&local, top, 3)[2],
        P::new(300., 210.)
    ));
    assert!(point_close(
        data_line(&local, bottom, 3)[0],
        P::new(0., 18.)
    ));
}
