use super::*;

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
        "line [0, 0] [40, 30] stroke=blue width=2;",
        "rect [-4.5, 2] [80, 60] fill=paper;",
        "circle [100, 50] r=30 fill=paper;",
        "ellipse [172, 45] size=[104, 58] fill=track stroke=text_dim;",
        "spline [24, 16] [76, 74] [132, 22] [200, 66] width=5 stroke=text;",
        "spline [62, 104] [96, 70] [62, 36] [28, 70] close width=5 stroke=text_dim;",
        "row [10, 50] gap=8 { \"半径\"; math \"r\"; \"是 5\"; }",
        "rect [0, 0] [80, 40] text=\"A label\" size=12 fill=['paper','accent'];",
        "rect [0, 0] [80, 40] size=[30,20] label=[60,\"north\"];",
        "line [0, 0] polar(30,50) xy([20, 40],'origin');",
        "circle [100, 100] r=20 name=a; spacing [90, 30]; circle beside(anchor('a','center'),'below right') r=5 name=b;",
        "line [16, 20] sine [96, 70] cosine [176, 20] stroke=accent;",
        "line 'a' hv 'b' 'c' vh 'd';",
        "line turn(polar(0,60)) stroke=accent;",
        "rect on_path('path',0.5) offset(anchor('frame','west'),[3, -4]) fill=paper;",
        "line [0,0] [10,0];\nrect [1, 2] [3, 4] close;",
        "line [-60, 0] [0, 0] stroke=warm width=1 dash=[3,3];",
        "group at=[290, 70] {\n  line [-60, 0] [0, 0] stroke=warm width=1 dash=[3,3];\n}",
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    }
}

#[test]
fn sized_and_fitted_shapes_accept_their_full_coordinate_lists() {
    let source = "rect [0, 0] size=[20, 10] name=seed fill=paper;\npoint [30, 30] name=a;\npoint [60, 40] name=b;\nrect fit 'a' 'b' pad=2 stroke=accent;\ncircle fit 'seed' stroke=warm;\nellipse fit 'a' 'b' stroke=text;";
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
    let source = "40 as @right; // bound before parsing\nrect [2, 3] [20 + 20, 60] fill=paper name=frame label=[60,\"Box\"];\ngroup at=[10, 20] rotate=15 {\n  line [0, 0] [@right, 30] stroke=accent width=2;\n  group scale=0.5 { line [0, 0] polar(30,50) xy([100, 100],anchor('frame','west')); }\n}";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn reports_expected_syntax_at_the_source_location() {
    let errors = parse_subset("line [0, 0] [10, 10];\nunknown;").unwrap_err();
    assert_eq!(errors[0].line, 2);
    assert!(
        errors[0].msg.contains("Unknown statement `unknown`"),
        "{}",
        errors[0].msg
    );
    assert!(errors[0].msg.contains("`line`"), "{}", errors[0].msg);
    assert!(!errors[0].msg.contains("Did you mean"), "{}", errors[0].msg);
}

#[test]
fn unknown_statement_suggests_the_nearest_name() {
    let errors = parse_subset("lnie [0, 0] [10, 10];").unwrap_err();
    assert!(
        errors[0].msg.contains("Did you mean `line`?"),
        "{}",
        errors[0].msg
    );
}

#[test]
fn punctuation_between_a_key_and_fraction_does_not_create_a_second_key() {
    for source in ["line [0, 0] [1, 1] opacity.0.5;", "point p. 0.5 name=m;"] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn recovery_diagnostics_are_not_reported_as_a_successful_parse() {
    for source in [
        "line [0, 0] [10, 0]; :\nrect [0, 0] [10, 10];",
        "line [0, 0] [10, 0]; unknown; rect [0, 0] [10, 10];",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn a_trailing_beside_separator_is_not_accepted_as_a_complete_statement() {
    for source in [
        "arc center=[0, 0] r=60 from=0 to=30:\narc r=60 from=30 to=60;",
        "circle [0, 0] r=10:\ncircle [80, 40] r=20;",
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
    let source =
        "each [\"a\", \"longer Unicode 中文\"] as @x {\n  text [0,0] @x size=;\n}";
    let errors = crate::compile(source).unwrap_err();
    let original_line = source.lines().nth(1).unwrap();
    let expected_col = original_line.find(';').unwrap() as u32 + 1;
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().all(|error| {
        (error.line, error.col) == (2, expected_col)
            && error.msg.starts_with("Invalid syntax here: expected")
    }));

    let source = "each [\"a\nb\", \"longer 中文\"] as @x {\n  text [0,0] @x size=;\n}";
    let errors = crate::compile(source).unwrap_err();
    let original_line = source.lines().nth(2).unwrap();
    let expected_col = original_line.find(';').unwrap() as u32 + 1;
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(errors.iter().all(|error| {
        (error.line, error.col) == (3, expected_col)
            && error.msg.starts_with("Invalid syntax here: expected")
    }));

    let source = "each [\"a\", \"longer 中文\"] as @x {\n  text [0,0] @x;\n}\ntext [0,0] \"bad\" size=;";
    let errors = crate::compile(source).unwrap_err();
    let original_line = source.lines().nth(3).unwrap();
    let expected_col = original_line.find(';').unwrap() as u32 + 1;
    assert_eq!((errors[0].line, errors[0].col), (4, expected_col));
}

#[test]
fn expression_diagnostics_use_the_new_parser() {
    for (source, marker) in [("2 +;", ';'), ("point [(2 +), 0] name=p;", ')')] {
        let errors = crate::compile(source).unwrap_err();
        let expected_col = source.find(marker).unwrap() as u32 + 1;
        assert_eq!((errors[0].line, errors[0].col), (1, expected_col));
        assert!(errors[0].msg.contains("Syntax"), "{}", errors[0].msg);
    }
}

#[test]
fn recovers_at_statement_boundaries_and_reports_later_errors() {
    let source = "curve [0, 0] [10, 0] [10, 10];\ntext [0, 0] \"a; b\";\nrect [0, 0] [10, 10];\npoint [5, 5];\ngrid [0, 0] [20, 20] step=bad;";
    let errors = parse_subset(source).unwrap_err();
    assert_eq!(
        errors.iter().map(|error| error.line).collect::<Vec<_>>(),
        vec![1, 4, 5]
    );
    assert!(errors.iter().all(|error| error.msg.is_ascii()));
}

#[test]
fn recovers_inside_group_without_losing_the_outer_scope() {
    let source = "group {\ncurve [0, 0] [10, 0] [10, 10];\nrect [0, 0] [10, 10];\npoint [5, 5];\n}\nrect [20, 20] [30, 30];";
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
            format!("text [0,0] @bad prefix={tail};\ntext [0,0] @last;"),
            format!("row [0,0] {{ @bad {tail};\n @last; }}"),
            format!("edges [0,0] {{ [@bad,0] name={tail};\n [@last,0]; }}"),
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
        "row [0,0] { @missing; }",
        "row [0,0] { math @missing }",
        "edges [0,0] { [@missing,1]; }",
        "edges [0,0] { [0,1] width=@missing; }",
        "paths { line [0,0] [@missing,1]; }",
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

    let errors = parse_subset("row [0,0] { @a;\n @b; }\npoint [0,0];").unwrap_err();
    assert_eq!(errors.len(), 3, "{errors:?}");
    assert!(errors[0].msg.contains("@a"));
    assert!(errors[1].msg.contains("@b"));
    assert_eq!(errors[2].line, 3);
}

#[test]
fn recovery_positions_match_across_nested_statement_blocks() {
    let cases = [
        (
            "rect [0, 0] [10, 10] unknown=;\npoint [5, 5] dot;\ngrid [0, 0] [20, 20] step=bad;",
            vec![(1, 30), (2, 1), (3, 1)],
        ),
        (
            "group {\ncurve [0, 0] [10, 0] [10, 10];\npoint [5, 5] dot;\n}\nrect [0, 0] [10, 10];",
            vec![(2, 1), (3, 1)],
        ),
        (
            "paths {\ncurve [0, 0] [10, 0] [10, 10];\nline [0, 0] [10, 10];\n};\npoint [5, 5] dot;",
            vec![(2, 1), (5, 1)],
        ),
        (
            "edges 'a' {\n'b' angle=;\n'c';\n}\npoint [5, 5] dot;",
            vec![(2, 11), (5, 1)],
        ),
        (
            "row [0, 0] {\n\"ok\";\n[1, 2];\n\"later\";\n}\npoint [5, 5] dot;",
            vec![(3, 1), (6, 1)],
        ),
        (
            "rect [0, 0] [10, 10] label={color=warm];\npoint [5, 5] dot;",
            vec![(1, 39)],
        ),
    ];
    for (source, expected) in cases {
        let new = parse_subset(source).unwrap_err();
        let positions = |errors: &[Diag]| {
            errors
                .iter()
                .map(|error| (error.line, error.col))
                .collect::<Vec<_>>()
        };
        assert_eq!(positions(&new), expected, "{source}");
    }
}

#[test]
fn structural_errors_point_to_the_boundary_or_unexpected_end() {
    let cases = [
        (
            "group {\nrect [0, 0] [10, 10]\n}\npoint [20, 20] dot;",
            (3, 1),
            false,
        ),
        (
            "group {\npoint [0, 0] dot;\npoint [10, 10] dot;",
            (3, 20),
            true,
        ),
        ("row [0, 0] {\n\"a\";\npoint [20, 20] dot;", (3, 20), true),
        (
            "edges [0, 0] {\n[10, 10];\npoint [20, 20] dot;",
            (3, 20),
            true,
        ),
        (
            "paths {\nline [0, 0] [10, 10]\n}\npoint [20, 20] dot;",
            (3, 1),
            false,
        ),
    ];
    for (source, expected_position, at_end) in cases {
        let errors = parse_subset(source).unwrap_err();
        assert_eq!(errors.len(), 1, "{source}");
        let error = &errors[0];
        assert_eq!((error.line, error.col), expected_position, "{source}");
        assert!(error.msg.is_ascii(), "{}", error.msg);
        assert_eq!(
            error.msg.starts_with("Unexpected end of input"),
            at_end,
            "{}",
            error.msg
        );
    }
}

#[test]
fn reports_invalid_path_step_sequences_without_panicking() {
    for source in [
        "line sine [0, 0] [10, 10];",
        "line [0, 0] sine cosine [10, 10];",
        "line [0, 0] hv;",
    ] {
        let parsed = parse_subset(source);
        assert!(parsed.is_err(), "{source}: {parsed:?}");
    }
}

#[test]
fn rejects_spline_keys_that_have_no_meaning() {
    for source in [
        "spline [0, 0] [10, 10] [20, 0] corner=2;",
        "spline [0, 0] [10, 10] [20, 0] wave=4;",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn path_steps_render_and_compile() {
    let source = "line [16, 20] sine [96, 70] cosine [176, 20] stroke=accent width=2;\nline [0, 0] hv [20, 10] [40, 20] vh [60, 30] stroke=text;";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn parses_recursive_groups_into_the_ast() {
    for source in [
        "group at=[20, 30] { rect [0, 0] [10, 20] fill=paper; }",
        "group rotate=30 { group scale=2 { line [0, 0] [10, 20]; } }",
        "group name=outer { line [0, 0] [10, 10] close; rect [2, 3] [4, 5]; }",
        "edges 'a' style=edge { 'b' arrow=end; 'c' angle=45 arrow=start; }",
        "edges 'a' { relative([1, 0]) arrow=end; advance([0, 2]) angle=45; }",
        "paths fill=alpha('text',0.3) { rect [0, 0] [20, 10]; line [0, 5] [20, 5]; circle [10, 5] r=3; ellipse [10, 5] size=[4, 2]; spline [0, 0] [5, 8] [10, 0]; };",
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    }
}

#[test]
fn compiles_paths_blocks() {
    let source = "rect [0, 0] [270, 100] fill=bg;\npaths fill=alpha('text',0.3) { rect [20, 20] [100, 80]; circle [100, 50] r=30; ellipse [180, 50] size=[30, 20]; spline [140, 20] [150, 80] [160, 20]; };\nrect [150, 20] [230, 80] fill=alpha('text',0.3);\ncircle [230, 50] r=30 fill=alpha('text',0.3);";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn compiles_expanded_edges() {
    let source = "rect [0, 0] [20, 20] name=a;\nrect [80, 0] [100, 20] name=b;\nrect [40, 60] [60, 80] name=c;\nedges anchor('a','east') stroke=accent { anchor('b','west') arrow=end; anchor('c','south') angle=45 arrow=start; }";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn compiles_relative_edges() {
    let source = "rect [0, 0] [20, 20] name=a;\nedges anchor('a','east') stroke=accent { relative([10, 0]) arrow=end; advance([0, 20]) angle=45 arrow=start; }";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn compiles_rows_with_text_and_math() {
    let source = "row [10, 50] gap=8 { \"半径\"; math \"r\"; \"是 5\"; }";
    let _ = crate::compile(source).unwrap();
}

#[test]
fn parses_and_compiles_text_and_math_statements() {
    let source = "text [10, 20] \"A label\" size=12 color=accent anchor=center;\nmath [30, 40] \"x^2\" size=14 color=warm;\ntext [10, 50] 0.083333 decimals=2;\ntext [10, 30] 1 decimals=0 pad=2 prefix=\"L\";\nmath [10, 10] 3.14159 decimals=2;\ntext [0, 0] 1267650600228229401496703205376.0 format=tally;\ntext [0, 10] {-1267650600228229401496703205376.0} format=tally;\ntext [0, 0] size=300 \"WWWWWWWWWW\";\nmath [0, 10] color=warm \"z\" size=12;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    let large_finite_size = "text [0, 0] size=3e38 \"WWWWWWWWWW\";";
    parse_subset(large_finite_size)
        .unwrap_or_else(|errors| panic!("{large_finite_size}: {errors:?}"));
}

#[test]
fn rejects_empty_or_non_text_row_pieces() {
    for source in [
        "row [0, 0] { }",
        "row [0, 0] { [1, 2]; }",
        "row [0, 0] { math; }",
        "row [0, 0] { \"unclosed; }",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn rejects_numbers_without_an_integer_part() {
    let source = "text [0, 0] .5;";
    assert!(parse_subset(source).is_err());
}

#[test]
fn rejects_numbers_outside_the_drawable_range() {
    for sign in ["", "-"] {
        let source = format!("text [0, 0] {sign}{} format=tally;", "9".repeat(50));
        assert!(parse_subset(&source).is_err(), "{source}");
    }
}

#[test]
fn accepts_oversized_but_finite_f32_text_size() {
    let source = "bbox [0, 0] [100, 100]; text [0, 0] size=3e38 \"WWWWWWWWWW\";";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
}

#[test]
fn parses_value_colors_and_number_lists() {
    for source in [
        "rect [0, 0] [80, 40] fill=#ff0000 stroke=#00aabbcc;",
        "rect [0, 0] [80, 40] fill=['#ff0000','#0000ff'];",
        "line [0, 0] [10, 10] corner=[1, 2, 3];",
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    }
    for source in [
        "rect [0, 0] [80, 40] fill=#12345;",
        "rect [0, 0] [80, 40] fill=#1234567;",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_nested_key_groups_and_mark_options() {
    for source in [
        "line [0, 0] [30, 20] label={color=warm pin={fill=paper}};",
        "line [0, 0] [30, 20] label={position='north' text=\"A\" color=warm};",
        "circle [0, 0] r=20 label={position='east' text=\"X\" #ff0000} stroke=none;",
    ] {
        parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    }
    let source = "rect [0, 0] [80, 40] label={position='north' text=\"A\" color=warm};";
    let _ = crate::compile(source).unwrap();
    let source = "line [0, 0] [30, 20] label={color=warm pin={fill=paper};";
    assert!(parse_subset(source).is_err());
    for source in [
        "circle [0, 0] r=20 label={angle}:\"x\";",
        "circle [0, 0] r=20 label={equivalent}:\"x\";",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn text_and_math_reject_opacity_keys() {
    for source in [
        "math [0, 0] \"x\" opacity=0.5;",
        "text [0, 0] \"x\" opacity=0;",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_styles_and_layers() {
    let source = "style outline = stroke=warm width=2;\nrect [0, 0] [40, 40] style=outline fill=paper;\nlayer 1;\nrect [40, 0] [80, 40] style=outline fill=paper;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in ["layer -1;", "layer 1.5;"] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_grid_and_point_statements() {
    let source = "grid [0, 0] [120, 90] step=30 stroke=border;\npoint [60, 60] name=a dot fill=warm;\npoint [90, 30] name=b;\nline 'a' 'b' stroke=accent;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "grid [0, 0] [120, 90] stroke=border;",
        "grid [0, 0] [120, 90] [30, 30] step=30;",
        "grid [0, 0] [120, 90] step=warm;",
        "point [10, 10] dot;",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_cubic_curves() {
    let source = "curve [16, 24] [16, 130] [104, 130] [104, 24] stroke=accent width=2;\ncurve [0, 0] [20, 30] [40, 30] [60, 0] [80, -30] [100, -30] [120, 0] stroke=warm;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "curve [0, 0] [10, 0] [10, 10];",
        "curve [0, 0] [10, 0] [10, 10] [20, 0] [20, 10];",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_bends() {
    let source = "bend [20, 45] [220, 45] angle=45 stroke=text width=2;\nbend [20, 45] [220, 45] out=45 in=-135 stroke=accent width=2;\nbend [16, 32] [90, 32] angle=45 outloose=2.2 inloose=0.2 stroke=accent width=2;\nbend [130, 32] [224, 32] angle=45 looseness=0.12 mindist=22 stroke=warm width=2;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "bend [0, 0] [10, 0] angle=30 out=45;",
        "bend [0, 0] [10, 0] looseness=-1;",
        "bend [0, 0] angle=30;",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_parabolas_and_braces() {
    let source = "parabola [16, 20] [76, 56] stroke=text width=2;\nparabola [96, 20] [156, 20] height=42 stroke=accent;\nparabola [176, 20] [236, 56] apex=[200, 70] stroke=warm;\nbrace [20, 32] [110, 32] amp=18 stroke=accent;\nbrace [130, 32] [220, 32] amp=18 aspect=0.35 mirror stroke=warm;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "parabola [0, 0] [10, 0] apex=[5, 5] height=2;",
        "parabola [0, 0] [10, 0] bendpos=1.5;",
        "brace [0, 0] [10, 0] amp=0;",
        "brace [0, 0] [10, 0] aspect=2;",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_arcs_and_wedges() {
    let source = "arc center=[72, 45] r=34 from=0 to=90 width=5 stroke=accent;\narc center=[176, 45] r=34 from=0 to=-90 width=5 stroke=hot;\nwedge center=[120, 60] inner=18 outer=30 from=200 to=290 fill=hot opacity=0.85;\nwedge center=[120, 60] inner=34 outer=38 from=0 to=270 stroke=text_dim width=1;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "arc r=0 from=0 to=90;",
        "arc r=10 from=0;",
        "wedge center=[0, 0] inner=-1 outer=3 from=0 to=90;",
        "wedge center=[0, 0] inner=3 outer=3 from=0 to=90;",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_picture_frame_statements() {
    let source = "bbox [0, 0] [80, 60];\nrect [0, 0] [80, 60] name=window fill=paper;\nclip 'window';\nrect [-10, -10] [90, 70] fill=accent;\ntrim left=0 right=80;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in ["bbox [0, 0];", "clip [0, 0];", "trim;", "trim middle=20;"] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn parses_intersections_and_trees() {
    let source = "circle [0, 0] r=20 name=a;\ncircle [20, 0] r=20 name=b;\nmeet 'a' 'b' take=above name=c;\ntree [120, 40] \"(A:1,B:1);\" depth=80 color=accent;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "meet (a) (b) take=above;",
        "meet (a) (b) take=north name=c;",
        "meet (a) (b) name;",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn aside_coordinates_use_spacing_and_group_scope() {
    let source = "circle [100, 100] r=20 name=a;\nspacing [90, 30];\ncircle beside(anchor('a','center'),'below right') r=5 name=b;\ngroup { spacing 40; circle beside(anchor('a','center'),'above') r=5 name=c; }\ncircle beside(anchor('a','center'),'below') r=5 name=d;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
}

#[test]
fn parses_shift_turn_interpolation_and_projection_coordinates() {
    let source = "point [0, 0] name=a;\npoint [100, 0] name=b;\npoint [50, 40] name=c;\nline lerp('a','b',0.5) toward('a','b',60) toward('a','b',60,90) stroke=accent;\nline foot('c','b','a') 'c' stroke=warm;\nline [0, 0] [20, 0] turn(polar(45,20)) turn([1, 1]) stroke=text;\npoint offset([0, 0],[10, 0]) name=s;\npoint offset([0, 0],[10,0]) name=x;\npoint offset([0, 0],[0,10]) name=y;";
    parse_subset(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let _ = crate::compile(source).unwrap();
    for source in [
        "point polar(30,-2) name=p;",
        "point offset([0, 0],(1, 0), xshift=2) name=p;",
        "point [[scale=2] 0, 0] name=p;",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}

#[test]
fn rejects_invalid_aside_distances() {
    for source in [
        "circle beside('a','below',[10, 20]) r=2;",
        "circle beside('a','below',-10) r=2;",
        "circle beside('a','above below') r=2;",
        "circle [0, 0] r-20 text=\"x\";",
    ] {
        assert!(parse_subset(source).is_err(), "{source}");
    }
}
