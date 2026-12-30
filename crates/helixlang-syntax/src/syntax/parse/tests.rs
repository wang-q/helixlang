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
fn text_and_math_reject_opacity_keys() {
    for source in [
        "draw math([0, 0],\"x\", opacity=0.5);",
        "draw text([0, 0],\"x\", opacity=0);",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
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
    for &name in eval::FUNCTIONS
        .iter()
        .chain(super::coordinates::FUNCTIONS)
        .chain(super::graphic::FUNCTIONS)
    {
        assert!(names.insert(name), "ambiguous host function {name}");
    }
    names.clear();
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
