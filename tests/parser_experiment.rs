#![cfg(feature = "parser-experiment")]

use std::path::Path;

use helixlang::{Vars, compile, compile_with_parser_experiment, svg};

#[test]
fn experimental_parser_matches_every_skill_template() {
    let templates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("skills")
        .join("helixlang")
        .join("templates");
    let mut paths: Vec<_> = std::fs::read_dir(&templates)
        .unwrap_or_else(|error| panic!("{}: {error}", templates.display()))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "hxs"))
        .collect();
    paths.sort();

    assert!(!paths.is_empty(), "no HelixLang skill templates were found");
    for path in paths {
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let (expanded, _) = helixlang::vars::substitute_lets(&source, &Vars::new())
            .unwrap_or_else(|errors| {
                panic!("{} failed during expansion: {errors:?}", path.display())
            });

        assert_eq!(
            helixlang::parse_next::parse_subset(&expanded),
            helixlang::parse::parse(&expanded),
            "{} differs at the AST level",
            path.display()
        );

        let current = compile(&source).unwrap_or_else(|errors| {
            panic!(
                "{} failed in the current parser: {errors:?}",
                path.display()
            )
        });
        let experimental = compile_with_parser_experiment(&source, &Vars::new())
            .unwrap_or_else(|errors| {
                panic!(
                    "{} failed in the experimental parser: {errors:?}",
                    path.display()
                )
            });
        assert_eq!(
            svg::to_svg(&experimental),
            svg::to_svg(&current),
            "{} differs between parser routes",
            path.display()
        );
    }
}

#[test]
fn experimental_parser_matches_every_figure_and_tutorial_source() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut paths = Vec::new();
    collect_hxs(&root.join("figures"), &mut paths);
    collect_hxs(&root.join("docs").join("tutorials"), &mut paths);
    paths.sort();

    let vars = coverage_vars();
    assert!(
        !paths.is_empty(),
        "no figure or tutorial sources were found"
    );
    for path in paths {
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let (expanded, _) = helixlang::vars::substitute_lets(&source, &vars)
            .unwrap_or_else(|errors| {
                panic!("{} failed during expansion: {errors:?}", path.display())
            });

        assert_eq!(
            helixlang::parse_next::parse_subset(&expanded),
            helixlang::parse::parse(&expanded),
            "{} differs at the AST level",
            path.display()
        );

        let current = helixlang::compile_with(&source, &vars).unwrap_or_else(|errors| {
            panic!(
                "{} failed in the current parser: {errors:?}",
                path.display()
            )
        });
        let experimental = compile_with_parser_experiment(&source, &vars)
            .unwrap_or_else(|errors| {
                panic!(
                    "{} failed in the experimental parser: {errors:?}",
                    path.display()
                )
            });
        assert_eq!(
            svg::to_svg(&experimental),
            svg::to_svg(&current),
            "{} differs between parser routes",
            path.display()
        );
    }
}

#[test]
fn experimental_parser_matches_public_variable_expansion_shapes() {
    let mut point_runs = Vars::new();
    point_runs.insert(
        "at".to_owned(),
        helixlang::Var::Points(vec![(10.0, 20.0), (30.0, 40.0)]),
    );
    point_runs.insert(
        "name".to_owned(),
        helixlang::Var::Words(vec!["first".to_owned(), "second".to_owned()]),
    );
    assert_parser_routes_match("point $at name=$name dot;", &point_runs);

    let mut rows = Vars::new();
    rows.insert(
        "rows".to_owned(),
        helixlang::Var::Records(vec![
            helixlang::record([
                ("x", helixlang::Var::Num(20.0)),
                ("y", helixlang::Var::Num(5.0)),
                ("label", helixlang::Var::Text("B".to_owned())),
            ]),
            helixlang::record([
                ("x", helixlang::Var::Num(10.0)),
                ("y", helixlang::Var::Num(15.0)),
                ("label", helixlang::Var::Text("A".to_owned())),
            ]),
        ]),
    );
    assert_parser_routes_match(
        "let ordered = sort($rows, x);\n\
         let curve = points($ordered, x, y);\n\
         let count = count($ordered);\n\
         let first = item($ordered, 0);\n\
         line $curve stroke=accent;\n\
         text (0, $count) $first:label size=12;",
        &rows,
    );

    let mut polyline = Vars::new();
    polyline.insert(
        "curve".to_owned(),
        helixlang::Var::Polyline(vec![(0.0, 0.0), (20.0, 30.0), (40.0, 0.0)]),
    );
    assert_parser_routes_match("line $curve stroke=accent;", &polyline);

    let mut labels = Vars::new();
    labels.insert(
        "caption".to_owned(),
        helixlang::Var::Text("数据标签".to_owned()),
    );
    assert_parser_routes_match("text (0, 0) $caption size=12;", &labels);
}

#[test]
fn experimental_parser_matches_grammar_manual_examples() {
    let manual = include_str!("../docs/HELIXLANG.md");
    let examples = fenced_examples(manual, "hxs");
    let mut expanded = 0;
    let mut parsed = 0;
    let mut compiled = 0;

    for (index, source) in examples.iter().enumerate() {
        let Ok((expanded_source, _)) =
            helixlang::vars::substitute_lets(source, &Vars::new())
        else {
            continue;
        };
        expanded += 1;

        let current_ast = helixlang::parse::parse(&expanded_source);
        let experimental_ast = helixlang::parse_next::parse_subset(&expanded_source);
        match (current_ast, experimental_ast) {
            (Ok(current), Ok(experimental)) => {
                assert_eq!(
                    experimental,
                    current,
                    "manual example {} differs at the AST level:\n{source}",
                    index + 1
                );
                parsed += 1;
            }
            (Err(_), Err(_)) => {}
            (current, experimental) => panic!(
                "manual example {} differs in parser acceptance:\n{source}\ncurrent={current:?}\nexperimental={experimental:?}",
                index + 1
            ),
        }

        let current = compile(source);
        let experimental = compile_with_parser_experiment(source, &Vars::new());
        match (current, experimental) {
            (Ok(current), Ok(experimental)) => {
                assert_eq!(
                    svg::to_svg(&experimental),
                    svg::to_svg(&current),
                    "manual example {} differs after compilation:\n{source}",
                    index + 1
                );
                compiled += 1;
            }
            (Err(_), Err(_)) => {}
            (current, experimental) => panic!(
                "manual example {} differs in compile acceptance:\n{source}\ncurrent={current:?}\nexperimental={experimental:?}",
                index + 1
            ),
        }
    }

    assert_eq!(
        examples.len(),
        27,
        "the grammar manual's hxs block count changed"
    );
    assert!(expanded >= 15, "only {expanded} manual examples expanded");
    assert!(parsed >= 10, "only {parsed} manual examples parsed");
    assert!(compiled >= 5, "only {compiled} manual examples compiled");
}

#[test]
fn experimental_parser_matches_documented_geometry_alternatives() {
    for step in ["", "sin ", "cos ", "-| ", "|- "] {
        let source = format!("line (0, 0) {step}(10, 10);");
        assert_parser_routes_match(&source, &Vars::new());
    }

    for first in ["", "sin ", "cos ", "-| ", "|- "] {
        for second in ["", "sin ", "cos ", "-| ", "|- "] {
            let source = format!(
                "line (0, 0) {first}(20, 10) {second}(40, 0) corner=(0,0) close stroke=accent;"
            );
            assert_parser_routes_match(&source, &Vars::new());
        }
    }
    assert_parser_routes_match(
        "line (0, 0) sin width=2 (20, 10) cos stroke=warm (40, 0);",
        &Vars::new(),
    );
    for source in [
        "line sin (0, 0) (10, 10);",
        "line (0, 0) sin cos (10, 10);",
        "line (0, 0) -|;",
        "line (0, 0);",
    ] {
        assert!(
            helixlang::parse::parse(source).is_err(),
            "legacy accepted invalid path steps: {source}"
        );
        assert!(
            helixlang::parse_next::parse_subset(source).is_err(),
            "Chumsky accepted invalid path steps: {source}"
        );
    }

    let shapes = "rect (0, 0) size=(20, 10) anchor=center name=box;\n\
                  rect fit (box) pad=2 name=wrapped;\n\
                  ellipse (40, 0) size=(20, 10) anchor=west name=oval;\n\
                  ellipse fit (box) (oval) pad=1 name=ellipses;\n\
                  circle (80, 0) r=10 name=round;\n\
                  circle (100, 0) through=round name=through;\n\
                  circle fit (box) (round) pad=1 name=circles;";
    assert_parser_routes_match(shapes, &Vars::new());

    for source in [
        "grid (0, 0) (100, 80) step=20;",
        "grid (0, 0) (100, 80) step=20,40 phase=corner;",
        "grid (0, 0) (100, 80) step=(20,40) phase=origin;",
        "grid (0, 0) (100, 80) step=(20,0);",
        "grid (0, 0) (100, 80) step=(0,20);",
    ] {
        assert_parser_routes_match(source, &Vars::new());
    }
}

#[test]
fn experimental_parser_matches_key_precedence_and_annotation_options() {
    for key in [
        "angle",
        "out",
        "in",
        "looseness",
        "outloose",
        "inloose",
        "mindist",
    ] {
        assert_duplicate_keys_keep_first(
            &format!("bend (0,0) (100,0) {key}=1;"),
            &format!("{key}=9"),
        );
    }

    for (source, extra) in [
        ("parabola (0,0) (100,40) height=10", "height=30"),
        ("brace (0,0) (100,0) amp=10 aspect=0.3", "amp=20 aspect=0.7"),
        (
            "arc center=(0,0) r=30 from=0 to=90",
            "center=(10,10) r=40 from=20 to=160",
        ),
        (
            "wedge center=(0,0) inner=10 outer=30 from=0 to=90",
            "inner=15 outer=40 from=20 to=160",
        ),
        ("grid (0,0) (100,100) step=20", "step=40"),
        ("circle (0,0) r=20", "r=30"),
        ("point (0,0) name=a dot", "name=b"),
        (
            "bbox (0,0) (100,100); trim left=10 right=90",
            "left=20 right=80",
        ),
        (
            "point (20,0) name=a; point (40,0) name=b; circle (0,0) through=a",
            "through=b",
        ),
        (
            "circle (0,0) r=30 name=a; circle (30,0) r=30 name=b; meet (a) (b) take=above name=p",
            "take=below name=q",
        ),
        ("parabola (0,0) (100,40) apex=(50,60)", "apex=(40,80)"),
    ] {
        assert_duplicate_keys_keep_first(source, extra);
    }

    let edge = "edges (0,0) { (100,0) angle=20; }";
    let repeated_edge = "edges (0,0) { (100,0) angle=20 angle=40; }";
    assert_parser_routes_match(edge, &Vars::new());
    assert_parser_routes_match(repeated_edge, &Vars::new());
    assert_eq!(
        svg::to_svg(&compile(edge).unwrap()),
        svg::to_svg(&compile(repeated_edge).unwrap())
    );
    assert_eq!(
        svg::to_svg(&compile_with_parser_experiment(edge, &Vars::new()).unwrap()),
        svg::to_svg(
            &compile_with_parser_experiment(repeated_edge, &Vars::new()).unwrap()
        )
    );

    for source in [
        r#"text (0,0) 1 format=signed pad=3; text (0,20) -1 format=signed pad=3; text (0,40) 1 decimals=0 decimals=2; text (0,60) 1 fixed=1 fixed=2; text (0,80) 1 decimals=0 pad=2 pad=3 prefix="A" prefix="B"; text (0,100) 1 format=plain format=signed;"#,
        "style base = fill=paper stroke=warm width=2; rect (0,0) (30,20) style=base stroke=accent;",
        "rect (0,0) (30,20) fill=paper pattern=dots;",
        "rect (0,0) (30,20) pattern=dots fill=paper;",
    ] {
        assert_parser_routes_match(source, &Vars::new());
    }
    assert_duplicate_keys_keep_first("rect (0,0) (30,20) fill=paper", "fill=accent");

    let style_route = "style base = fill=paper stroke=warm width=2; rect (0,0) (30,20) style=base stroke=accent;";
    let explicit_route = "rect (0,0) (30,20) fill=paper stroke=accent width=2;";
    assert_parser_routes_match(style_route, &Vars::new());
    assert_parser_routes_match(explicit_route, &Vars::new());
    assert_eq!(
        svg::to_svg(&compile(style_route).unwrap()),
        svg::to_svg(&compile(explicit_route).unwrap())
    );
    assert_eq!(
        svg::to_svg(&compile_with_parser_experiment(style_route, &Vars::new()).unwrap()),
        svg::to_svg(
            &compile_with_parser_experiment(explicit_route, &Vars::new()).unwrap()
        )
    );

    let label_options = [
        "circle (0,0) r=30 label=[name=a color=warm anchor=north]east:\"A\";",
        "circle (0,0) r=30 label=[anchor=north name=a color=warm]east:\"A\";",
    ];
    for source in label_options {
        assert_parser_routes_match(source, &Vars::new());
    }
    assert_eq!(
        svg::to_svg(&compile(label_options[0]).unwrap()),
        svg::to_svg(&compile(label_options[1]).unwrap())
    );
    assert_eq!(
        svg::to_svg(
            &compile_with_parser_experiment(label_options[0], &Vars::new()).unwrap()
        ),
        svg::to_svg(
            &compile_with_parser_experiment(label_options[1], &Vars::new()).unwrap()
        )
    );
    let annotations = "circle (0,0) r=30 label=west:\"W\" label=east:\"E\" pin=north:\"N\" pin=south:\"S\";";
    assert_parser_routes_match(annotations, &Vars::new());
    let one_annotation = "circle (0,0) r=30 label=west:\"W\";";
    assert_ne!(
        svg::to_svg(&compile(one_annotation).unwrap()),
        svg::to_svg(&compile(annotations).unwrap())
    );
    assert_ne!(
        svg::to_svg(
            &compile_with_parser_experiment(one_annotation, &Vars::new()).unwrap()
        ),
        svg::to_svg(&compile_with_parser_experiment(annotations, &Vars::new()).unwrap())
    );

    let pin_first = "circle (0,0) r=30 pin=[pinedge={shorten=4 arrow=\"<-\"} pindistance=30]east:\"X\";";
    let pin_nested_duplicate = "circle (0,0) r=30 pin=[pinedge={shorten=4 shorten=20 arrow=\"<-\"} pindistance=30]east:\"X\";";
    let pin_outer_duplicate = "circle (0,0) r=30 pin=[pinedge={shorten=4} pinedge={shorten=20} pindistance=30]east:\"X\";";
    let pin_distance_duplicate = "circle (0,0) r=30 pin=[pinedge={shorten=4 arrow=\"<-\"} pindistance=30 pindistance=50]east:\"X\";";
    let pin_anchor_duplicate =
        "circle (0,0) r=30 pin=[anchor=north anchor=south]east:\"X\";";
    let pin_anchor_first = "circle (0,0) r=30 pin=[anchor=north]east:\"X\";";
    for source in [
        pin_first,
        pin_nested_duplicate,
        pin_outer_duplicate,
        pin_distance_duplicate,
        pin_anchor_duplicate,
        pin_anchor_first,
    ] {
        assert_parser_routes_match(source, &Vars::new());
    }
    for (base, repeated) in [
        (pin_first, pin_nested_duplicate),
        (
            "circle (0,0) r=30 pin=[pinedge={shorten=4} pindistance=30]east:\"X\";",
            pin_outer_duplicate,
        ),
        (pin_first, pin_distance_duplicate),
    ] {
        let expected = svg::to_svg(&compile(base).unwrap());
        assert_eq!(
            svg::to_svg(&compile(repeated).unwrap()),
            expected,
            "{repeated}"
        );
        assert_eq!(
            svg::to_svg(
                &compile_with_parser_experiment(repeated, &Vars::new()).unwrap()
            ),
            expected,
            "{repeated}"
        );
    }
    assert_eq!(
        svg::to_svg(&compile(pin_anchor_duplicate).unwrap()),
        svg::to_svg(&compile(pin_anchor_first).unwrap())
    );
    assert_eq!(
        svg::to_svg(
            &compile_with_parser_experiment(pin_anchor_duplicate, &Vars::new()).unwrap()
        ),
        svg::to_svg(
            &compile_with_parser_experiment(pin_anchor_first, &Vars::new()).unwrap()
        )
    );

    assert!(helixlang::parse::parse("circle (0,0) r=bad r=20;").is_err());
    assert!(
        compile_with_parser_experiment("circle (0,0) r=bad r=20;", &Vars::new())
            .is_err(),
        "a later valid key must not hide an invalid first value"
    );

    for source in [
        "bend (0,0) (100,0) angle=bad angle=20;",
        "parabola (0,0) (100,40) bendpos=bad bendpos=0.5;",
        "brace (0,0) (100,0) amp=bad amp=20;",
        "arc r=bad r=20 from=0 to=90;",
        "wedge center=(0,0) inner=bad inner=10 outer=30 from=0 to=90;",
        "grid (0,0) (100,100) step=bad step=20;",
        "circle (0,0) through=5 through=p;",
        "trim left=bad left=0;",
        "meet (a) (b) take=north take=above name=p;",
    ] {
        assert!(
            helixlang::parse::parse(source).is_err(),
            "legacy accepted invalid first key: {source}"
        );
        assert!(
            helixlang::parse_next::parse_subset(source).is_err(),
            "Chumsky accepted invalid first key: {source}"
        );
    }

    for source in [
        "circle (0,0) r=30 pin=[pinedge={shorten=bad shorten=4}]east:\"X\";",
        "circle (0,0) r=30 pin=[pinedge=bad pinedge={shorten=4}]east:\"X\";",
        "circle (0,0) r=30 label=[anchor=bad anchor=north]east:\"X\";",
    ] {
        assert!(
            compile(source).is_err(),
            "legacy accepted invalid first nested option: {source}"
        );
        assert!(
            compile_with_parser_experiment(source, &Vars::new()).is_err(),
            "Chumsky accepted invalid first nested option: {source}"
        );
    }
}

#[test]
fn experimental_parser_diagnostics_map_back_through_caller_variables() {
    let mut vars = Vars::new();
    vars.insert(
        "at".to_owned(),
        helixlang::Var::Points(vec![(1.0, 2.0), (123.456, 2.0)]),
    );
    vars.insert(
        "caption".to_owned(),
        helixlang::Var::Text("a much longer caption".to_owned()),
    );

    let source = "point $at name=;";
    let expected_col = source.find(';').unwrap() as u32 + 1;
    let errors = compile_with_parser_experiment(source, &vars).unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors
            .iter()
            .all(|error| { (error.line, error.col) == (1, expected_col) }),
        "{errors:?}"
    );
    let legacy_errors = helixlang::compile_with(source, &vars).unwrap_err();
    assert_eq!(
        legacy_errors
            .iter()
            .map(|error| (error.line, error.col))
            .collect::<Vec<_>>(),
        vec![(1, expected_col); 2]
    );

    let source = "text (0,0) \"中文\";\npoint $at name=;";
    let expected_col = source.lines().nth(1).unwrap().find(';').unwrap() as u32 + 1;
    let errors = compile_with_parser_experiment(source, &vars).unwrap_err();
    assert!(
        errors
            .iter()
            .all(|error| { (error.line, error.col) == (2, expected_col) }),
        "{errors:?}"
    );

    let source = "text (0,0) $caption size=;";
    let expected_col = source.find(';').unwrap() as u32 + 1;
    let errors = compile_with_parser_experiment(source, &vars).unwrap_err();
    assert_eq!(
        (errors[0].line, errors[0].col),
        (1, expected_col),
        "{errors:?}"
    );
    let legacy_errors = helixlang::compile_with(source, &vars).unwrap_err();
    assert_eq!(
        (legacy_errors[0].line, legacy_errors[0].col),
        (1, expected_col)
    );

    for source in [
        "point ($(1 + 2), 0) name=;",
        "point ($(123456 + 2), 0) name=;",
    ] {
        let expected_col = source.find(';').unwrap() as u32 + 1;
        let errors = compile_with_parser_experiment(source, &Vars::new()).unwrap_err();
        assert_eq!(
            (errors[0].line, errors[0].col),
            (1, expected_col),
            "{errors:?}"
        );
        let legacy_errors = helixlang::compile_with(source, &Vars::new()).unwrap_err();
        assert_eq!(
            (legacy_errors[0].line, legacy_errors[0].col),
            (1, expected_col)
        );
    }

    for source in [
        "rect (0,0) (10,10) fill=pick(1, accent, gap) opacity=;",
        "rect (0,0) (10,10) fill=mix(bg, accent, 0.5) opacity=;",
    ] {
        let expected_col = source.find(';').unwrap() as u32 + 1;
        let errors = compile_with_parser_experiment(source, &Vars::new()).unwrap_err();
        assert_eq!(
            (errors[0].line, errors[0].col),
            (1, expected_col),
            "{errors:?}"
        );
        let legacy_errors = helixlang::compile_with(source, &Vars::new()).unwrap_err();
        assert_eq!(
            (legacy_errors[0].line, legacy_errors[0].col),
            (1, expected_col)
        );
    }

    let rows = Vars::from([(
        "rows".to_owned(),
        helixlang::Var::Records(vec![
            helixlang::record([("label", helixlang::Var::Text("A".to_owned()))]),
            helixlang::record([(
                "label",
                helixlang::Var::Text("a much longer label".to_owned()),
            )]),
        ]),
    )]);
    let source = "text (0,0) $rows:label size=;";
    let expected_col = source.find(';').unwrap() as u32 + 1;
    let errors = compile_with_parser_experiment(source, &rows).unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors
            .iter()
            .all(|error| { (error.line, error.col) == (1, expected_col) }),
        "{errors:?}"
    );

    let indexed_rows = Vars::from([(
        "captions".to_owned(),
        helixlang::Var::Records(vec![helixlang::record([
            ("key", helixlang::Var::Word("target".to_owned())),
            (
                "label",
                helixlang::Var::Text("a caption selected by key".to_owned()),
            ),
        ])]),
    )]);
    let source = "text (0,0) $captions[target]:label size=;";
    let expected_col = source.find(';').unwrap() as u32 + 1;
    let errors = compile_with_parser_experiment(source, &indexed_rows).unwrap_err();
    assert_eq!(
        (errors[0].line, errors[0].col),
        (1, expected_col),
        "{errors:?}"
    );
}

#[test]
fn experimental_parser_column_mapping_survives_neighboring_statements() {
    let vars = Vars::from([(
        "at".to_owned(),
        helixlang::Var::Points(vec![(1.0, 2.0), (123.456, 2.0)]),
    )]);

    for source in [
        "point $at name=p$i; point (0,0) name=;",
        "point (0,0) name=; point $at name=p$i;",
    ] {
        let expected_col = source.find("name=;").unwrap() as u32 + 6;
        let experimental = compile_with_parser_experiment(source, &vars).unwrap_err();
        assert_eq!(
            (experimental[0].line, experimental[0].col),
            (1, expected_col),
            "{source}: {experimental:?}"
        );
        let legacy = helixlang::compile_with(source, &vars).unwrap_err();
        assert_eq!(
            (legacy[0].line, legacy[0].col),
            (1, expected_col),
            "{source}: {legacy:?}"
        );
    }
}

#[test]
fn experimental_parser_multibyte_syntax_errors_use_character_columns() {
    let source = "text (0,0) \"中文\";\n: rect (0,0) (10,10);";
    let experimental = helixlang::parse_next::parse_subset(source).unwrap_err();
    let legacy = helixlang::parse::parse(source).unwrap_err();
    let expected = (2, 1);
    assert_eq!((experimental[0].line, experimental[0].col), expected);
    assert_eq!((legacy[0].line, legacy[0].col), expected);
}

#[test]
fn experimental_parser_recovery_matches_legacy_after_malformed_blocks() {
    for source in [
        "group { rect (0,0) (1,1); point (1,1); } } rect (2,2) (3,3);",
        "paths { line (0,0) (1,1); } } rect (2,2) (3,3);",
        "edges (0,0) { (1,1); } } rect (2,2) (3,3);",
    ] {
        let legacy = helixlang::parse::parse(source);
        let experimental = helixlang::parse_next::parse_subset(source);
        assert_eq!(legacy.is_ok(), experimental.is_ok(), "{source}");
        if let (Err(legacy), Err(experimental)) = (legacy, experimental) {
            assert_eq!(
                (legacy[0].line, legacy[0].col),
                (experimental[0].line, experimental[0].col),
                "{source}: {legacy:?} vs {experimental:?}"
            );
        }
    }
}

fn assert_duplicate_keys_keep_first(source: &str, extra: &str) {
    let terminated = format!("{};", source.trim_end().trim_end_matches(';'));
    let repeated = format!("{} {extra};", source.trim_end().trim_end_matches(';'));
    assert_parser_routes_match(&terminated, &Vars::new());
    assert_parser_routes_match(&repeated, &Vars::new());

    let old_first = compile(&terminated).expect("first-key source should compile");
    let old_repeated =
        compile(&repeated).expect("repeated first-key source should compile");
    assert_eq!(
        svg::to_svg(&old_first),
        svg::to_svg(&old_repeated),
        "{repeated}"
    );

    let new_first = compile_with_parser_experiment(&terminated, &Vars::new())
        .expect("first-key source should compile with Chumsky");
    let new_repeated = compile_with_parser_experiment(&repeated, &Vars::new())
        .expect("repeated first-key source should compile with Chumsky");
    assert_eq!(
        svg::to_svg(&new_first),
        svg::to_svg(&new_repeated),
        "{repeated}"
    );
}

fn fenced_examples(markdown: &str, language: &str) -> Vec<String> {
    let opening = format!("```{language}");
    let mut examples = Vec::new();
    let mut lines = markdown.lines();
    while let Some(line) = lines.next() {
        if line.trim() != opening {
            continue;
        }
        let mut example = String::new();
        for line in lines.by_ref() {
            if line.trim() == "```" {
                break;
            }
            example.push_str(line);
            example.push('\n');
        }
        examples.push(example);
    }
    examples
}

fn assert_parser_routes_match(source: &str, vars: &Vars) {
    let (expanded, _) = helixlang::vars::substitute_lets(source, vars)
        .unwrap_or_else(|errors| panic!("source expansion failed: {errors:?}"));
    assert_eq!(
        helixlang::parse_next::parse_subset(&expanded),
        helixlang::parse::parse(&expanded),
        "expanded AST differs for:\n{expanded}"
    );

    let current = helixlang::compile_with(source, vars)
        .unwrap_or_else(|errors| panic!("current parser route failed: {errors:?}"));
    let experimental = compile_with_parser_experiment(source, vars)
        .unwrap_or_else(|errors| panic!("experimental parser route failed: {errors:?}"));
    assert_eq!(
        svg::to_svg(&experimental),
        svg::to_svg(&current),
        "compiled output differs for:\n{source}"
    );
}

fn collect_hxs(directory: &Path, output: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("{}: {error}", directory.display()))
    {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_hxs(&path, output);
        } else if path.extension().is_some_and(|extension| extension == "hxs") {
            output.push(path);
        }
    }
}

fn coverage_vars() -> Vars {
    [(
        "coverage".to_owned(),
        helixlang::Var::Records(vec![
            helixlang::record([
                ("pos", helixlang::Var::Num(100.0)),
                ("depth", helixlang::Var::Num(60.0)),
            ]),
            helixlang::record([
                ("pos", helixlang::Var::Num(300.0)),
                ("depth", helixlang::Var::Num(140.0)),
            ]),
            helixlang::record([
                ("pos", helixlang::Var::Num(500.0)),
                ("depth", helixlang::Var::Num(90.0)),
            ]),
        ]),
    )]
    .into_iter()
    .collect()
}
