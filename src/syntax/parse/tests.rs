use super::*;

#[test]
fn numerical_iteration_limits_are_distinct_from_work_limits() {
    use crate::expr::{DetailedError, Error, Kind, LimitReason};
    // An actual convergence failure can vary with the math library.
    let src = "dist:beta_quantile(0.5,2,3)";
    let drawing = Drawing::new(src, &Vars::new(), Font::builtin(), None);
    let error = DetailedError {
        error: Error {
            kind: Kind::Limit,
            span: 0.."dist:beta_quantile".len(),
        },
        source_id: Some(drawing.source_id.clone()),
        frames: vec![],
        truncated: false,
        limit_reason: Some(LimitReason::Iterations),
    };
    let msg = drawing.expression_fault(0, error, None).msg;
    assert!(
        msg.contains("`dist:beta_quantile` (Limit): numerical iteration limit exceeded"),
        "{msg}"
    );
    assert!(!msg.contains("work budget"));
}

#[test]
fn source_index_maps_multibyte_text_to_character_columns() {
    let index = SourceIndex::new("a\n中 文x\n");
    for (byte, expected) in [
        (0, (1, 1)),
        (1, (1, 2)),
        (2, (2, 1)),
        (5, (2, 2)),
        (9, (2, 4)),
        (10, (2, 5)),
        (11, (3, 1)),
    ] {
        assert_eq!(index.position(byte), expected, "byte {byte}");
    }
}

#[test]
fn parses_line_and_rect_statements() {
    for source in [
        "draw line([0, 0],[40, 30], stroke='accent', width=2);",
        "draw rect([-4.5, 2],[80, 60], fill='paper');",
        "draw circle([100, 50],30, fill='paper');",
        "draw ellipse([172, 45], size=[104, 58], fill='track', stroke='text_dim');",
        "draw spline([24, 16],[76, 74],[132, 22],[200, 66], width=5, stroke='text');",
        "draw spline([62, 104],[96, 70],[62, 36],[28, 70], close=true, width=5, stroke='text_dim');",
        "draw row([10, 50],[\"半径\",math(\"r\"),\"是 5\"], gap=8);",
        "draw rect([0, 0],[80, 40], text=\"A label\", size=12, fill=['paper','accent']);",
        "draw rect([0, 0],[80, 40], size=[30,20]) | label([60,\"north\"]);",
        "draw line([0, 0],polar(30,50),xy([20, 40],'origin'));",
        "draw circle([100, 100],20, name='a'); draw group(spacing=[90,30]) { draw circle(beside(anchor('a','center'),'below right'),5, name='b'); }",
        "draw line([16, 20],sine([96, 70]),cosine([176, 20]), stroke='accent');",
        "draw line('a',hv('b'),'c',vh('d'));",
        "draw line(turn(polar(0,60)), stroke='accent');",
        "draw rect(on_path('path',0.5),offset(anchor('frame','west'),[3, -4]), fill='paper');",
        "draw line([0,0],[10,0]);\ndraw rect([1, 2],[3, 4], close=true);",
        "draw line([-60, 0],[0, 0], stroke='warm', width=1, dash=[3,3]);",
        "draw group(at=[290, 70]) {\n  draw line([-60, 0],[0, 0], stroke='warm', width=1, dash=[3,3]);\n}",
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    }
}

#[test]
fn sized_and_fitted_shapes_accept_their_full_coordinate_lists() {
    let source = "draw rect([0, 0], size=[20, 10], name='seed', fill='paper');\ndraw point([30, 30],'a');\ndraw point([60, 40],'b');\ndraw rect(['a','b'], fit=true, pad=2, stroke='accent');\ndraw circle('seed', fit=true, stroke='warm');\ndraw ellipse(['a','b'], fit=true, stroke='text');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    let source = include_str!("../../../figures/coverage.hxs");
    let vars: crate::Vars = [(
        "coverage".to_owned(),
        crate::Var::Records(vec![
            crate::record([
                ("pos", crate::Var::Num(100.0)),
                ("depth", crate::Var::Num(60.0)),
            ]),
            crate::record([
                ("pos", crate::Var::Num(300.0)),
                ("depth", crate::Var::Num(140.0)),
            ]),
            crate::record([
                ("pos", crate::Var::Num(500.0)),
                ("depth", crate::Var::Num(90.0)),
            ]),
        ]),
    )]
    .into_iter()
    .collect();
    let _ = crate::compile_with(source, &vars).unwrap();
}

#[test]
fn parses_and_compiles_the_real_grammar_primer() {
    for source in [
        include_str!("../../../figures/primer.hxs"),
        include_str!("../../../figures/callout.hxs"),
        include_str!("../../../figures/tree.hxs"),
        include_str!("../../../docs/tutorials/02-a-petri-net.hxs"),
        include_str!("../../../docs/tutorials/03-euclids-elements.hxs"),
        include_str!("../../../docs/tutorials/03b-euclids-second.hxs"),
        include_str!("../../../docs/tutorials/04-diagrams-as-simple-graphs.hxs"),
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
        crate::compile(source).unwrap();
    }
    crate::compile(include_str!("../../../figures/bars.hxs")).unwrap();
    crate::compile(include_str!("../../../docs/tutorials/01-a-unit-circle.hxs"))
        .unwrap();
}

#[test]
fn compiles_a_figure_with_a_binding_and_nested_groups() {
    let source = "40 as @right; // bound before parsing\ndraw rect([2, 3],[20 + 20, 60], fill='paper', name='frame') | label([60,\"Box\"]);\ndraw group(at=[10, 20], rotate=15) {\n  draw line([0, 0],[@right, 30], stroke='accent', width=2);\n  draw group(scale=0.5) { draw line([0, 0],polar(30,50),xy([100, 100],anchor('frame','west'))); }\n}";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn reports_expected_syntax_at_the_source_location() {
    let errors = parse_subset("draw line([0, 0],[10, 10]);\nunknown;").unwrap_err();
    assert_eq!(errors[0].line, 2);
    assert!(
        errors[0].msg.contains("Unknown statement `unknown`"),
        "{}",
        errors[0].msg
    );
    assert!(
        errors[0].msg.contains("drawing directive"),
        "{}",
        errors[0].msg
    );
    assert!(!errors[0].msg.contains("Did you mean"), "{}", errors[0].msg);
}

#[test]
fn unknown_statement_suggests_the_nearest_name() {
    for (source, hint) in [
        ("lnie [0,0] [10,10];", "draw line(...);"),
        ("drow line([0,0],[10,10]);", "draw"),
        ("daw circle([0,0],2);", "draw"),
        ("pge options();", "page"),
    ] {
        let d = &parse_subset(source).unwrap_err()[0];
        assert!(d.msg.contains(&format!("Did you mean `{hint}`?")), "{d}");
    }
    assert_parse_error("trim @s;", "Call the function as `str:trim(...)`.");
    for source in ["let x = 1;", "pic mark {}", "gap 4;"] {
        let d = &parse_subset(source).unwrap_err()[0];
        assert!(d.msg.contains("Unknown statement"), "{d}");
        assert!(!d.msg.contains("Did you mean"), "{d}");
    }
}

#[test]
fn expression_syntax_is_checked_even_in_skipped_drawings() {
    for src in [
        "draw circle([$n,0],1);",
        "each [] as @x { draw circle([0,0],$(2*5)); }",
        "each [] as @x { draw group() { draw circle([$n,0],1); } }",
    ] {
        let d = &parse_subset(src).unwrap_err()[0];
        assert_eq!(d.col as usize, src.find('$').unwrap() + 1, "{d}");
        assert!(d.msg.contains("Syntax"), "{d}");
    }
}

#[test]
fn punctuation_between_a_key_and_fraction_does_not_create_a_second_key() {
    for source in [
        "draw line([0,0],[1,1], opacity=. 0.5);",
        "draw point([0,0],'m', r=. 0.5);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn recovery_diagnostics_are_not_reported_as_a_successful_parse() {
    for source in [
        "draw line([0, 0],[10, 0]); :\ndraw rect([0, 0],[10, 10]);",
        "draw line([0, 0],[10, 0]); unknown; draw rect([0, 0],[10, 10]);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn a_trailing_beside_separator_is_not_accepted_as_a_complete_statement() {
    for source in [
        "draw arc([0,0], r=60, angle=[0,30]):\ndraw arc(r=60, angle=[30,60]);",
        "draw circle([0,0],10):\ndraw circle([80,40],20);",
    ] {
        assert!(
            parse_subset(source).is_err(),
            "parser accepted: {source}: {:?}",
            parse_subset(source)
        );
    }
}

#[test]
fn diagnostics_map_back_through_each_expansion() {
    let source = "each [\"a\", \"longer Unicode 中文\"] as @x {\n  draw text([0,0],@x, size=true);\n}";
    let errors = crate::compile(source).unwrap_err();
    let original_line = source.lines().nth(1).unwrap();
    let expected_col = original_line.find("size").unwrap() as u32 + 1;
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().all(|error| {
        (error.line, error.col) == (2, expected_col) && error.msg.contains("number")
    }));

    let source =
        "each [\"a\nb\", \"longer 中文\"] as @x {\n  draw text([0,0],@x, size=true);\n}";
    let errors = crate::compile(source).unwrap_err();
    let original_line = source.lines().nth(2).unwrap();
    let expected_col = original_line.find("size").unwrap() as u32 + 1;
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().all(|error| {
        (error.line, error.col) == (3, expected_col) && error.msg.contains("number")
    }));

    let source = "each [\"a\", \"longer 中文\"] as @x {\n  draw text([0,0],@x);\n}\ndraw text([0,0],\"bad\", size=true);";
    let errors = crate::compile(source).unwrap_err();
    let original_line = source.lines().nth(3).unwrap();
    let expected_col = original_line.find("size").unwrap() as u32 + 1;
    assert_eq!((errors[0].line, errors[0].col), (4, expected_col));
}

#[test]
fn expression_diagnostics_use_the_new_parser() {
    for (source, marker) in [("2 +;", ';'), ("draw point([(2 +), 0],'p');", ')')] {
        let errors = crate::compile(source).unwrap_err();
        let expected_col = source.find(marker).unwrap() as u32 + 1;
        assert_eq!((errors[0].line, errors[0].col), (1, expected_col));
        assert!(errors[0].msg.contains("Syntax"), "{}", errors[0].msg);
    }
}

#[test]
fn recovers_at_statement_boundaries_and_reports_later_errors() {
    let source = "draw curve([0, 0],[10, 0],[10, 10]);\ndraw text([0, 0],\"a; b\");\ndraw rect([0, 0],[10, 10]);\ndraw point([5, 5]);\ndraw grid([0, 0],[20, 20],'bad');";
    let errors = parse_subset(source).unwrap_err();
    assert_eq!(
        errors.iter().map(|error| error.line).collect::<Vec<_>>(),
        vec![1, 4, 5]
    );
    assert!(errors.iter().all(|error| error.msg.is_ascii()));
}

#[test]
fn recovers_inside_group_without_losing_the_outer_scope() {
    let source = "draw group() {\ndraw curve([0, 0],[10, 0],[10, 10]);\ndraw rect([0, 0],[10, 10]);\ndraw point([5, 5]);\n}\ndraw rect([20, 20],[30, 30]);";
    let errors = parse_subset(source).unwrap_err();
    assert_eq!(
        errors.iter().map(|error| error.line).collect::<Vec<_>>(),
        vec![2, 4]
    );
}

#[test]
fn recovery_skips_whole_literals_comments_and_nested_expressions() {
    for tail in [
        "'a;b}'",
        r#""a;b}""#,
        r"q(a\);b})",
        "fmt('a;b}')",
        "{ 'a;b}' as @s; @s }",
        "// ; }\n 'a'",
    ] {
        for source in [
            format!("draw text([0,0],@bad, prefix={tail});\ndraw text([0,0],@last);"),
            format!("draw row([0,0],[@bad,{tail}]);\n draw text([0,0],@last);"),
            format!(
                "draw edges([0,0],[arm([@bad,0], name={tail})]);\n draw edges([0,0],[[@last,0]]);"
            ),
        ] {
            let errors = parse_subset(&source).unwrap_err();
            assert_eq!(errors.len(), 2, "{source}: {errors:?}");
            for (diag, name) in errors.iter().zip(["@bad", "@last"]) {
                let prefix = source.split_once(name).unwrap().0;
                let line = prefix.split('\n').count() as u32;
                let col = prefix.rsplit('\n').next().unwrap().len() as u32 + 1;
                assert_eq!((diag.line, diag.col), (line, col), "{source}: {diag}");
                assert!(diag.msg.contains(name), "{source}: {diag}");
            }
        }
    }
}

#[test]
fn a_failed_expression_is_not_an_empty_drawing_block() {
    for stmt in [
        "draw row([0,0],[@missing]);",
        "draw row([0,0],[math(@missing)]);",
        "draw edges([0,0],[[@missing,1]]);",
        "draw edges([0,0],[arm([0,1], width=@missing)]);",
        "draw paths() { draw line([0,0],[@missing,1]); }",
    ] {
        let source = format!("each [1] as @i {{\n  {stmt}\n}}");
        let errors = crate::compile(&source).unwrap_err();
        let col = stmt.find("@missing").unwrap() as u32 + 3;
        assert_eq!(errors.len(), 1, "{stmt}: {errors:?}");
        let error = &errors[0];
        assert_eq!((error.line, error.col), (2, col), "{stmt}: {error}");
        assert!(error.msg.contains("@missing"), "{stmt}: {error}");
        assert!(error.msg.contains("`each` item 1"), "{stmt}: {error}");
    }

    let errors =
        parse_subset("draw row([0,0],[@a,\n @b]);\ndraw point([0,0]);").unwrap_err();
    // The public evaluator reports its first failure per expression.
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors[0].msg.contains("@a"));
    assert_eq!(errors[1].line, 3);
}

#[test]
fn recovery_positions_match_across_nested_statement_blocks() {
    for (source, expected) in [
        (
            "draw rect([0,0],[10,10]) | unknown();\ndraw point([5,5]);\ndraw grid([0,0],[20,20],'bad');",
            vec![(1, 28), (2, 1), (3, 6)],
        ),
        (
            "draw group() {\ndraw curve([0,0],[10,0],[10,10]);\ndraw point([5,5]);\n}\ndraw rect([0,0],[10,10]);",
            vec![(2, 6), (3, 1)],
        ),
        (
            "draw paths() {\ndraw curve([0,0],[10,0],[10,10]);\ndraw line([0,0],[10,10]);\n};\ndraw point([5,5]);",
            vec![(2, 6), (5, 1)],
        ),
        (
            "draw edges('a',[\narm('b',   angle=true),\n'c'\n]);\ndraw point([5,5]);",
            vec![(2, 12), (5, 1)],
        ),
        (
            "draw row([0,0],[\n'ok',\n@missing,\n'later'\n]);\ndraw point([5,5]);",
            vec![(3, 1), (6, 1)],
        ),
        (
            "draw rect([0,0],[10,10]) | label(options(color=true));\ndraw point([5,5]);",
            vec![(1, 42), (2, 1)],
        ),
    ] {
        let errors = parse_subset(source).unwrap_err();
        let positions = errors.iter().map(|e| (e.line, e.col)).collect::<Vec<_>>();
        assert_eq!(positions, expected, "{source}: {errors:?}");
    }
}

#[test]
fn structural_errors_point_to_the_missing_terminator_or_unexpected_end() {
    for header in ["draw group()", "draw paths()"] {
        let src =
            format!("{header} {{\ndraw line([0,0],[10,10])\n}}\ndraw circle([0,0],1);");
        let errors = parse_subset(&src).unwrap_err();
        assert_eq!(errors.len(), 1, "{src}: {errors:?}");
        let e = &errors[0];
        assert_eq!((e.line, e.col), (2, 25), "{src}: {e}");
        assert!(e.msg.contains("Expected `;`"), "{e}");

        let src =
            format!("{header} {{\ndraw line([0,0],[10,10]);\ndraw circle([0,0],1);");
        let errors = parse_subset(&src).unwrap_err();
        assert_eq!(errors.len(), 1, "{src}: {errors:?}");
        let e = &errors[0];
        assert_eq!(
            (e.line, e.col),
            (3, src.lines().last().unwrap().len() as u32 + 1),
            "{src}: {e}"
        );
        assert!(e.msg.starts_with("Unexpected end of input"), "{e}");
    }
}

#[test]
fn reports_invalid_path_step_sequences_without_panicking() {
    for source in [
        "draw line(sine([0, 0]),[10, 10]);",
        "draw line([0,0],sine(cosine([10,10])));",
        "draw line([0,0],hv());",
    ] {
        let parsed = parse_subset(source);
        assert!(parsed.is_err(), "{source}: {parsed:?}");
    }
}

#[test]
fn rejects_spline_keys_that_have_no_meaning() {
    for source in [
        "draw spline([0, 0],[10, 10],[20, 0], corner=2);",
        "draw spline([0, 0],[10, 10],[20, 0], wave=4);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn path_steps_render_and_compile() {
    let source = "draw line([16, 20],sine([96, 70]),cosine([176, 20]), stroke='accent', width=2);\ndraw line([0, 0],hv([20, 10]),[40, 20],vh([60, 30]), stroke='text');";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn parses_recursive_groups_into_the_ast() {
    for source in [
        "draw group(at=[20, 30]) { draw rect([0, 0],[10, 20], fill='paper'); }",
        "draw group(rotate=30) { draw group(scale=2) { draw line([0, 0],[10, 20]); } }",
        "draw group(name='outer') { draw line([0, 0],[10, 10], close=true); draw rect([2, 3],[4, 5]); }",
        "draw edges('a',[arm('b', arrow='end'),arm('c', angle=45, arrow='start')], style=options(stroke='warm'));",
        "draw edges('a',[arm(relative([1, 0]), arrow='end'),arm(advance([0, 2]), angle=45)]);",
        "draw paths(fill=alpha('text',0.3)) { draw rect([0, 0],[20, 10]); draw line([0, 5],[20, 5]); draw circle([10, 5],3); draw ellipse([10, 5], size=[4, 2]); draw spline([0, 0],[5, 8],[10, 0]); };",
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    }
}

#[test]
fn compiles_paths_blocks() {
    let source = "draw rect([0, 0],[270, 100], fill='bg');\ndraw paths(fill=alpha('text',0.3)) { draw rect([20, 20],[100, 80]); draw circle([100, 50],30); draw ellipse([180, 50], size=[30, 20]); draw spline([140, 20],[150, 80],[160, 20]); };\ndraw rect([150, 20],[230, 80], fill=alpha('text',0.3));\ndraw circle([230, 50],30, fill=alpha('text',0.3));";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn compiles_expanded_edges() {
    let source = "draw rect([0, 0],[20, 20], name='a');\ndraw rect([80, 0],[100, 20], name='b');\ndraw rect([40, 60],[60, 80], name='c');\ndraw edges(anchor('a','east'),[arm(anchor('b','west'), arrow='end'),arm(anchor('c','south'), angle=45, arrow='start')], stroke='accent');";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn compiles_relative_edges() {
    let source = "draw rect([0, 0],[20, 20], name='a');\ndraw edges(anchor('a','east'),[arm(relative([10, 0]), arrow='end'),arm(advance([0, 20]), angle=45, arrow='start')], stroke='accent');";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn compiles_rows_with_text_and_math() {
    let source = "draw row([10, 50],[\"半径\",math(\"r\"),\"是 5\"], gap=8);";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn parses_and_compiles_text_and_math_statements() {
    let source = "draw text([10, 20],\"A label\", size=12, color='accent', anchor='center');\ndraw math([30, 40],\"x^2\", size=14, color='warm');\ndraw text([10, 50],0.083333, decimals=2);\ndraw text([10, 30],1, decimals=0, pad=2, prefix=\"L\");\ndraw math([10, 10],3.14159, decimals=2);\ndraw text([0, 0],1267650600228229401496703205376.0, format='tally');\ndraw text([0, 10],{-1267650600228229401496703205376.0}, format='tally');\ndraw text([0, 0],\"WWWWWWWWWW\", size=300);\ndraw math([0, 10],\"z\", color='warm', size=12);";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    let large_finite_size = "draw text([0, 0],\"WWWWWWWWWW\", size=3e38);";
    parse_subset(large_finite_size)
        .unwrap_or_else(|errors| panic!("{large_finite_size}: {errors:?}"));
}

fn assert_parse_error(source: &str, expected: &str) {
    let errors = parse_subset(source).expect_err(source);
    assert!(errors[0].msg.contains(expected), "{source}: {errors:?}");
}

#[test]
fn rejects_empty_or_non_text_row_pieces() {
    assert_parse_error("draw row([0, 0],[]);", "`row` requires at least one");
    assert_parse_error("draw row([0, 0],[[1, 2]]);", "Row piece 1 requires text");
    assert_parse_error("draw row([0, 0],[math(3)]);", "Expected text, got int");
    assert_parse_error("draw row([0, 0],[\"unclosed]);", "at `\"` (Syntax)");
}

#[test]
fn rejects_numbers_without_an_integer_part() {
    assert_parse_error("draw text([0, 0],.5);", "at `.` (Syntax)");
}

#[test]
fn rejects_numbers_outside_the_drawable_range() {
    for sign in ["", "-"] {
        let source = format!(
            "draw text([0, 0],{sign}{}, format='tally');",
            "9".repeat(50)
        );
        assert_parse_error(&source, "(Overflow)");
    }
}

#[test]
fn accepts_oversized_but_finite_f32_text_size() {
    let source = "page options(bbox=[[0, 0],[100, 100]]); draw text([0, 0],\"WWWWWWWWWW\", size=3e38);";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
}

#[test]
fn parses_value_colors_and_number_lists() {
    for source in [
        "draw rect([0, 0],[80, 40], fill='#ff0000', stroke='#00aabbcc');",
        "draw rect([0, 0],[80, 40], fill=['#ff0000','#0000ff']);",
        "draw line([0, 0],[10, 10], corner=[1, 2, 3]);",
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    }
    for source in [
        "draw rect([0, 0],[80, 40], fill='#12345');",
        "draw rect([0, 0],[80, 40], fill='#1234567');",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_nested_key_groups_and_mark_options() {
    for source in [
        "draw line([0, 0],[30, 20]) | label(text('A', color='warm') | pin(text('B', fill='paper')));",
        "draw line([0, 0],[30, 20]) | label(['north',text('A', color='warm')]);",
        "draw circle([0, 0],20) | label(['east',text('X', color='#ff0000')]) | with(stroke='none');",
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    }
    let source =
        "draw rect([0, 0],[80, 40]) | label(['north',text('A', color='warm')]);";
    let _ = crate::compile(source).unwrap();
    let source = "draw line([0, 0],[30, 20]) | label(options()) | with(color='warm') | pin(options(fill='paper'));";
    assert!(crate::compile(source).is_err());
    for source in [
        "draw circle([0,0],20) | label(options(angle=true));",
        "draw circle([0,0],20) | label(options() | equivalent());",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn text_and_math_reject_opacity_keys() {
    for source in [
        "draw math([0, 0],\"x\", opacity=0.5);",
        "draw text([0, 0],\"x\", opacity=0);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_styles_and_layers() {
    let source = "options(stroke='warm', width=2) as @outline;\ndraw rect([0, 0],[40, 40], style=@outline, fill='paper');\nlayer 1;\ndraw rect([40, 0],[80, 40], style=@outline, fill='paper');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in ["layer -1;", "layer 1.5;"] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_grid_and_point_statements() {
    let source = "draw grid([0, 0],[120, 90],30, stroke='border');\ndraw point([60, 60],'a', dot=true, fill='warm');\ndraw point([90, 30],'b');\ndraw line('a','b', stroke='accent');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "draw grid([0, 0],[120, 90], stroke='border');",
        "draw grid([0,0],[120,90],[30,30]) | with(step=[10,20,30]);",
        "draw grid([0, 0],[120, 90],'warm');",
        "draw point([10, 10], dot=true);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_cubic_curves() {
    let source = "draw curve([16, 24],[16, 130],[104, 130],[104, 24], stroke='accent', width=2);\ndraw curve([0, 0],[20, 30],[40, 30],[60, 0],[80, -30],[100, -30],[120, 0], stroke='warm');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "draw curve([0, 0],[10, 0],[10, 10]);",
        "draw curve([0, 0],[10, 0],[10, 10],[20, 0],[20, 10]);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_bends() {
    let source = "draw bend([20, 45],[220, 45], angle=45, stroke='text', width=2);\ndraw bend([20, 45],[220, 45], angle=[45,-135], stroke='accent', width=2);\ndraw bend([16, 32],[90, 32], angle=45, looseness=[2.2,0.2], stroke='accent', width=2);\ndraw bend([130, 32],[224, 32], angle=45, looseness=0.12, mindist=22, stroke='warm', width=2);";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "draw bend([0, 0],[10, 0], angle=[30,45,60]);",
        "draw bend([0, 0],[10, 0], looseness=-1);",
        "draw bend([0, 0], angle=30);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_parabolas_and_braces() {
    let source = "draw parabola([16, 20],[76, 56], stroke='text', width=2);\ndraw parabola([96, 20],[156, 20], height=42, stroke='accent');\ndraw parabola([176, 20],[236, 56], apex=[200, 70], stroke='warm');\ndraw brace([20, 32],[110, 32], amplitude=18, stroke='accent');\ndraw brace([130, 32],[220, 32], amplitude=-18, aspect=0.35, stroke='warm');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "draw parabola([0, 0],[10, 0], apex=[5, 5], height=2);",
        "draw parabola([0, 0],[10, 0], aspect=1.5);",
        "draw brace([0, 0],[10, 0], amplitude=0);",
        "draw brace([0, 0],[10, 0], aspect=2);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_arcs_and_wedges() {
    let source = "draw arc([72, 45], r=34, angle=[0,90], width=5, stroke='accent');\ndraw arc([176, 45], r=34, angle=[0,-90], width=5, stroke='hot');\ndraw wedge([120, 60], r=[18,30], angle=[200,290], fill='hot', opacity=0.85);\ndraw wedge([120, 60], r=[34,38], angle=[0,270], stroke='text_dim', width=1);";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "draw arc(r=0, angle=[0,90]);",
        "draw arc(r=10, angle=0);",
        "draw wedge([0, 0], r=[-1,3], angle=[0,90]);",
        "draw wedge([0, 0], r=[3,3], angle=[0,90]);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_picture_frame_statements() {
    let source = "page options(bbox=[[0, 0],[80, 60]]);\ndraw rect([0, 0],[80, 60], name='window', fill='paper');\ndraw group([rect([-10, -10],[90, 70], fill='accent')], clip='window');\npage options(left=0, right=80);";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "page options(bbox=[0, 0]);",
        "clip [0, 0];",
        "page;",
        "page options() | middle(20);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_intersections_and_trees() {
    let source = "draw circle([0, 0],20, name='a');\ndraw circle([20, 0],20, name='b');\ndraw meet('a','b', take='above', name='c');\ndraw tree([120, 40],\"(A:1,B:1);\", depth=80, color='accent');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    assert_parse_error(
        "draw meet('a','b', take='above');",
        "`meet` requires a name",
    );
    assert_parse_error(
        "draw meet('a','b', take='north', name='c');",
        "`take` requires",
    );
    assert_parse_error(
        "draw meet('a','b', name=true);",
        "`name` requires nonempty text",
    );
}

#[test]
fn aside_coordinates_use_spacing_and_group_scope() {
    let source = "draw circle([100, 100],20, name='a');
        draw group(spacing=[90,30]) {
            draw circle(beside(anchor('a','center'),'below right'),5, name='b');
            draw group(spacing=40) {
                draw circle(beside(anchor('a','center'),'above'),5, name='c');
            }
            draw circle(beside(anchor('a','center'),'below'),5, name='d');
        }";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
}

#[test]
fn parses_shift_turn_interpolation_and_projection_coordinates() {
    let source = "draw point([0, 0],'a');\ndraw point([100, 0],'b');\ndraw point([50, 40],'c');\ndraw line(lerp('a','b',0.5),toward('a','b',60),toward('a','b',60,90), stroke='accent');\ndraw line(foot('c','b','a'),'c', stroke='warm');\ndraw line([0, 0],[20, 0],turn(polar(45,20)),turn([1, 1]), stroke='text');\ndraw point(offset([0, 0],[10, 0]),'s');\ndraw point(offset([0, 0],[10,0]),'x');\ndraw point(offset([0, 0],[0,10]),'y');";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    assert_parse_error(
        "draw point(polar(30,-2),'p');",
        "Polar radius cannot be negative",
    );
    assert_parse_error(
        "draw point(offset([0, 0],[1, 0], xshift=2),'p');",
        "at `xshift` (UnknownName)",
    );
    assert_parse_error("draw point([[scale=2] 0, 0],'p');", "at `scale` (Syntax)");
}

#[test]
fn rejects_invalid_aside_distances() {
    assert_parse_error(
        "draw circle(beside('a','below',[10, 20]),2);",
        "cannot take a pair",
    );
    assert_parse_error(
        "draw circle(beside('a','below',-10),2);",
        "distance cannot be negative",
    );
    assert_parse_error(
        "draw circle(beside('a','above below'),2);",
        "A corner needs",
    );
    assert_parse_error(
        "draw circle(beside('a','above left',[-20, 10]),2);",
        "distance cannot be negative",
    );
}

#[test]
fn every_constructor_and_option_has_a_distinct_name_in_its_namespace() {
    let mut names = std::collections::HashSet::new();
    for name in crate::ast::CONSTRUCTORS {
        assert!(names.insert(name), "{name}");
        assert!(
            eval::arity(name).is_some(),
            "unavailable constructor {name}"
        );
        assert!(super::graphic::named_arguments(name).is_some(), "{name}");
    }
    names.clear();
    for key in crate::KEY_NAMES {
        assert!(names.insert(key), "duplicate option {key}");
        if super::graphic::NAMED_OPTIONS.contains(&key) {
            let source = format!("each [] as @v {{ draw @v | with({key}=@x); }}");
            parse_subset(&source).unwrap_or_else(|d| panic!("{source}: {d:?}"));
        } else {
            assert!(eval::arity(key).is_some(), "missing operation {key}");
        }
    }
}

#[test]
fn every_documented_drawing_call_and_directive_compiles() {
    let manual = include_str!("../../../docs/HELIXLANG.md");
    for (header, names, draw) in [
        ("| 构造函数 |", crate::ast::CONSTRUCTORS.as_slice(), true),
        ("| 指令 |", crate::STATEMENTS.as_slice(), false),
    ] {
        let (_, table) = manual.split_once(header).expect(header);
        let mut missing: std::collections::HashSet<_> = names.iter().copied().collect();
        for row in table
            .lines()
            .skip(2)
            .take_while(|line| line.starts_with('|'))
        {
            let mut cells = row.split(" | ");
            let name = cells.next().unwrap().split('`').nth(1).unwrap();
            assert!(missing.remove(name), "unexpected or repeated row {name}");
            let code = cells.next().unwrap().trim_matches('`').replace(r"\|", "|");
            let setup = match name {
                "group" => "[circle([0,0],3)] as @items;",
                "meet" | "boolean" => {
                    "draw circle([20,20],10, name='a');
                                       draw circle([30,20],10, name='b');"
                }
                _ => "",
            };
            let source = if draw {
                assert!(code.starts_with(&format!("{name}(")), "{code}");
                format!("{setup} draw {code};")
            } else {
                assert!(code.starts_with(&format!("{name} ")), "{code}");
                format!("{setup} {code} draw circle([10,10],3);")
            };
            let mut library = crate::Library::default();
            if name == "usepic" {
                library
                    .register_pic("dot", "draw circle([0,0],3);")
                    .unwrap();
            }
            library
                .compile(&source, &Vars::new(), Font::builtin())
                .unwrap_or_else(|d| panic!("{source}: {d:?}"));
        }
        assert!(missing.is_empty(), "undocumented entries {missing:?}");
    }
}

#[test]
fn option_tables_match_the_drawing_tip_and_mark_keys() {
    use std::collections::BTreeSet;

    let manual = include_str!("../../../docs/HELIXLANG.md");
    for (header, keys) in [
        ("| 键 | 取值 | 默认 |", crate::KEY_NAMES.as_slice()),
        (
            "| `tip` 的命名参数 |",
            super::graphic::named_arguments("tip").unwrap(),
        ),
        (
            "| `mark` 的命名参数 |",
            super::graphic::named_arguments("mark").unwrap(),
        ),
    ] {
        let (_, table) = manual.split_once(header).expect(header);
        let listed: BTreeSet<_> = table
            .lines()
            .skip(2)
            .take_while(|line| line.starts_with('|'))
            .flat_map(|line| {
                line.split('|')
                    .nth(1)
                    .unwrap()
                    .split('`')
                    .skip(1)
                    .step_by(2)
            })
            .collect();
        assert_eq!(listed, keys.iter().copied().collect(), "{header}");
    }
}

fn check_index_signature(name: &str, signature: &str) {
    let (call, result) = signature.split_once(") → ").expect(signature);
    let (function, args) = call.split_once('(').expect(signature);
    assert_eq!(function, name, "{signature}");
    assert!(!result.trim().is_empty(), "{signature}");

    let arity = eval::arity(name).unwrap();
    let allowed = graphic::named_arguments(name);
    let mut positional = 0;
    let mut named = false;
    for arg in args.split_terminator(',').map(str::trim) {
        if arg == "选项…" {
            assert!(allowed.is_some(), "{signature}");
            named = true;
        } else if let Some((key, value)) = arg.split_once('=') {
            assert!(
                allowed.is_some_and(|keys| keys.contains(&key)),
                "{signature}"
            );
            assert!(!value.is_empty(), "{signature}");
            named = true;
        } else {
            assert!(!named && !arg.is_empty(), "{signature}");
            if arg.ends_with('…') {
                assert!(arity.contains(&positional), "{signature}");
                assert_eq!(*arity.end(), usize::MAX, "{signature}");
            }
            positional += 1;
        }
    }
    assert!(arity.contains(&positional), "{signature}");
}

#[test]
fn function_index_covers_the_host_and_runs_each_example() {
    use std::collections::BTreeSet;

    // The registry answers one name at a time. Probe every dispatcher's literals.
    let mut missing: BTreeSet<_> = [
        include_str!("eval.rs"),
        include_str!("coordinates.rs"),
        include_str!("graphic/mod.rs"),
    ]
    .into_iter()
    .flat_map(|src| src.split('"'))
    .filter(|name| eval::arity(name).is_some())
    .collect();

    let index = include_str!("../../../docs/FUNCTIONS.md");
    let (navigation, _) = index.split_once("\n## ").unwrap();
    let links: Vec<_> = navigation
        .split("](#")
        .skip(1)
        .map(|link| link.split_once(')').unwrap().0)
        .collect();
    let headings: Vec<_> = index
        .lines()
        .filter_map(|s| s.strip_prefix("## ").or_else(|| s.strip_prefix("### ")))
        .map(|s| s.replace(' ', "-"))
        .collect();
    assert_eq!(links, headings, "index links should follow the task order");
    // The plot library has grouped signatures, checked in tests/standard_library.rs.
    let (host, plot) = index.split_once("\n## 绘图标准库\n").unwrap();
    for section in host.split("\n### ").skip(1) {
        let (title, body) = section.split_once('\n').unwrap();
        assert!(body.contains("\n#### `"), "empty section {title}");
    }
    let count = missing.len();
    let mut library = crate::Library::default();
    library
        .register_pic("dot", "draw circle([0,0],3);")
        .unwrap();
    let intro = navigation
        .split_once("```hxs\n")
        .and_then(|(_, body)| body.split_once("\n```"))
        .expect("the function index starts with a drawing")
        .0;
    let source = crate::expr::embed::Source::new(intro);
    let words = tokens::lex(&source).unwrap();
    let used: BTreeSet<_> = words
        .windows(2)
        .filter(|p| p[1].word == "(" && missing.contains(p[0].word))
        .map(|p| p[0].word)
        .collect();
    assert!(
        navigation.contains(&format!("{} 个函数画", used.len())),
        "{used:?}"
    );
    let out = library
        .execute(intro, &Vars::new(), Font::builtin())
        .unwrap();
    assert!(!out.figure.items.is_empty());
    crate::pdf::to_pdf(&out.figure).expect("starter drawing uses the bundled fonts");
    #[cfg(feature = "png")]
    crate::png::to_png(&out.figure, 2).expect("starter drawing renders to PNG");

    for entry in host.split("\n#### `").skip(1) {
        let (name, body) = entry.split_once("`\n").expect(entry);
        assert!(
            missing.remove(name),
            "unexpected or repeated function {name}"
        );
        let (signatures, body) = body
            .trim_start()
            .strip_prefix("```text\n")
            .and_then(|body| body.split_once("\n```\n"))
            .unwrap_or_else(|| panic!("missing signature for {name}"));
        assert!(!signatures.is_empty(), "empty signature for {name}");
        for signature in signatures.lines() {
            check_index_signature(name, signature);
        }
        let (description, examples) = body
            .split_once("```hxs\n")
            .unwrap_or_else(|| panic!("missing example for {name}"));
        assert!(
            !description.trim().is_empty(),
            "missing description for {name}"
        );
        for example in examples.split("```hxs\n") {
            let (code, _) = example.split_once("\n```").expect(name);
            let source = crate::expr::embed::Source::new(code);
            let words = tokens::lex(&source).unwrap();
            assert!(
                words
                    .windows(2)
                    .any(|p| p[0].word == name && p[1].word == "("),
                "missing call to {name} in {code}"
            );
            let out = library
                .execute(code, &Vars::new(), Font::builtin())
                .unwrap_or_else(|d| panic!("{name}: {code}: {d:?}"));
            assert!(
                out.result.is_some() || !out.figure.items.is_empty(),
                "{code}"
            );
        }
    }
    assert!(missing.is_empty(), "undocumented functions {missing:?}");
    assert!(
        index.contains(&format!("{count} 个宿主函数名")),
        "expected {count} functions"
    );
    for example in plot.split("```hxs\n").skip(1) {
        let (code, _) = example.split_once("\n```").unwrap();
        let out = library
            .execute(code, &Vars::new(), Font::builtin())
            .unwrap();
        assert!(
            out.result.is_some() || !out.figure.items.is_empty(),
            "{code}"
        );
    }
}

#[test]
fn completion_hints_include_geometry_and_use_public_call_names() {
    for (typo, correct) in [
        ("amplitud", "amplitude"),
        ("segmnts", "segments"),
        ("jon", "join"),
    ] {
        let src = format!("draw brace([0,0],[4,5], {typo}=1);");
        let e = &parse_subset(&src).unwrap_err()[0];
        assert!(e.msg.contains(&format!("did you mean `{correct}`")), "{e}");
    }
}

#[test]
fn option_values_are_not_function_names_or_record_fields() {
    for name in ["mono", "hobby", "above", "below"] {
        assert!(eval::arity(name).is_none(), "{name}");
        let source = format!("{name}()");
        let e = &parse_subset(&source).unwrap_err()[0];
        assert_eq!(
            e.msg,
            format!("Unknown name or function at `{name}` (UnknownName)")
        );

        let record = format!("draw [['kind','circle'],['at',[0,0]],['{name}',true]];");
        let e = &parse_subset(&record).unwrap_err()[0];
        assert_eq!(e.msg, format!("Unknown drawing field `{name}`"));
    }
}

#[test]
fn invalid_content_points_to_the_named_argument() {
    let src = "draw circle([0,0], text='A', split=true);";
    let e = &parse_subset(src).unwrap_err()[0];
    assert_eq!(e.col as usize, src.find("split").unwrap() + 1);
    assert!(e.msg.contains("Invalid `split` content"), "{e}");
}
