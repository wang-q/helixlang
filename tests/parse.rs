use std::path::Path;

use helixlang::{Vars, compile, compile_with, svg};

#[test]
fn parses_every_skill_template() {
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
        helixlang::parse::parse_with(&source, &Vars::new(), helixlang::Font::builtin())
            .unwrap_or_else(|errors| {
                panic!("{} failed to parse: {errors:?}", path.display())
            });
        compile(&source).unwrap_or_else(|errors| {
            panic!("{} failed to compile: {errors:?}", path.display())
        });
    }
}

#[test]
fn parses_every_figure_and_tutorial_source() {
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
        helixlang::parse::parse_with(&source, &vars, helixlang::Font::builtin())
            .unwrap_or_else(|errors| {
                panic!("{} failed to parse: {errors:?}", path.display())
            });
        compile_with(&source, &vars).unwrap_or_else(|errors| {
            panic!("{} failed to compile: {errors:?}", path.display())
        });
    }
}

#[test]
fn tutorial_excerpts_parse_and_complete_examples_compile() {
    let mut paths = Vec::new();
    collect_hxs(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/tutorials"),
        &mut paths,
    );
    let mut complete = 0;
    for path in paths {
        // Excerpts can refer to bindings, styles and shapes from other sections.
        // Parsing needs the bindings. The complete drawing resolves the names.
        let source = std::fs::read_to_string(&path).unwrap();
        let vars: Vars = compile(&source)
            .unwrap()
            .bindings
            .into_iter()
            .map(|(name, value)| (name, helixlang::Var::Value(value)))
            .collect();
        let doc = path.with_extension("md");
        let text = std::fs::read_to_string(&doc).unwrap();
        for section in text.split("\n## ") {
            let title = section.lines().next().unwrap_or_default();
            for excerpt in fenced_examples(section, "hxs") {
                let result = if title.ends_with(". 完整文件") {
                    complete += 1;
                    compile(&excerpt).map(|_| ())
                } else {
                    helixlang::parse::parse_with(
                        &excerpt,
                        &vars,
                        helixlang::Font::builtin(),
                    )
                    .map(|_| ())
                };
                result.unwrap_or_else(|errors| {
                    panic!("{} ({title}):\n{excerpt}\n{errors:?}", doc.display())
                });
            }
        }
    }
    assert_eq!(complete, 5, "expected five standalone tutorial drawings");
}

#[test]
fn parses_typed_host_inputs() {
    let mut point_runs = Vars::new();
    point_runs.insert(
        "at".to_owned(),
        helixlang::Var::Points(vec![(10.0, 20.0), (30.0, 40.0)]),
    );
    point_runs.insert(
        "name".to_owned(),
        helixlang::Var::Words(vec!["first".to_owned(), "second".to_owned()]),
    );
    assert_parses_and_compiles(
        "each zip_strict(@at,@name) as [@p,@n] { point @p name=@n dot; }",
        &point_runs,
    );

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
    assert_parses_and_compiles(
        "sort_by(@rows, r => @r:x) as @ordered;\n\
         map(@ordered, r => [@r:x,@r:y]) as @curve;\n\
         len(@ordered) as @count;\n\
         item(@ordered, 0) as @first;\n\
         line @curve stroke=accent;\n\
         text [0, @count] @first:label size=12;",
        &rows,
    );

    let mut polyline = Vars::new();
    polyline.insert(
        "curve".to_owned(),
        helixlang::Var::Polyline(vec![(0.0, 0.0), (20.0, 30.0), (40.0, 0.0)]),
    );
    assert_parses_and_compiles("line @curve stroke=accent;", &polyline);

    let mut labels = Vars::new();
    labels.insert(
        "caption".to_owned(),
        helixlang::Var::Text("数据标签".to_owned()),
    );
    assert_parses_and_compiles("text [0, 0] @caption size=12;", &labels);
}

#[test]
fn parses_grammar_manual_examples() {
    let manual = include_str!("../docs/HELIXLANG.md");
    let examples = fenced_examples(manual, "hxs");
    assert_eq!(
        examples.len(),
        51,
        "the grammar manual's hxs block count changed"
    );
    let table =
        helixlang::table::read(include_str!("../docs/topics/chart.tsv")).unwrap();
    let chart = Vars::from([("chart".into(), table.rows)]);
    let empty = Vars::new();
    for source in &examples {
        let vars = if source.trim_start().starts_with("chart ") {
            &chart
        } else {
            &empty
        };
        assert_parses_and_compiles(source, vars);
    }
}

#[test]
fn both_readmes_have_standalone_drawings() {
    for doc in [
        include_str!("../README.md"),
        include_str!("../README.zh-CN.md"),
    ] {
        let examples = fenced_examples(doc, "hxs");
        assert_eq!(examples.len(), 2);
        for example in examples {
            assert_parses_and_compiles(&example, &Vars::new());
        }
    }
}

#[test]
fn migration_guide_examples_run_in_the_documented_host() {
    use helixlang::expr::{self, Value::*};

    let integration = include_str!("../docs/design/23-hxs-expressions.md");
    let guide = include_str!("../docs/design/24-hxs-migration.md");
    let coordinates = include_str!("../docs/design/27-array-coordinates.md");
    let coverage =
        helixlang::table::read(include_str!("../figures/coverage.tsv")).unwrap();
    let inputs = Vars::from([("coverage".into(), coverage.rows)]);
    for (document, count) in [(integration, 2), (guide, 6), (coordinates, 2)] {
        let drawings = fenced_examples(document, "hxs");
        assert_eq!(drawings.len(), count);
        for source in drawings {
            assert_parses_and_compiles(&source, &inputs);
        }
    }

    let mut results = Vec::new();
    for document in [integration, guide] {
        for source in fenced_examples(document, "helixexpr") {
            let program = expr::parse(&source).unwrap().bind(&[]).unwrap();
            let value = program.eval(&[]).unwrap().unwrap();
            assert_eq!(program.optimized().eval(&[]), Ok(Some(value.clone())));
            assert_eq!(
                helixlang::execute(&source).unwrap().result,
                Some(value.clone())
            );
            results.push(value);
        }
    }
    assert_eq!(
        results,
        [
            List([Int(12), Int(6)].into()),
            Int(11),
            Text("Depth: 1.250".into())
        ]
    );
}

#[test]
fn documented_point_expressions_match_the_bound_paths() {
    use helixlang::{Item, P, execute, expr::Value};
    let doc = include_str!("../docs/design/26-expression-extensions.md");
    let [points, lines]: [String; 2] = fenced_examples(doc, "hxs").try_into().unwrap();
    let run = execute(&points).unwrap();
    assert_eq!(run.result, Some(Value::Int(3)));
    assert_eq!(run.figure.items.len(), 4);
    for (i, item) in run.figure.items[1..].iter().enumerate() {
        assert!(matches!(item, Item::Circle {center, ..}
            if center.x == 10. * i as f32 && center.y == (i * i) as f32));
    }
    let figure = compile(&lines).unwrap();
    assert_eq!(figure.items.len(), 2);
    for item in &figure.items {
        assert!(matches!(item, Item::Line { pts, .. }
            if pts[..] == [P::new(0., 0.), P::new(10., 20.)]));
    }
}

#[test]
fn documented_programs_return_their_values_alongside_the_drawing() {
    use helixlang::{
        Item, execute,
        expr::{self, Value::*},
    };
    let doc = include_str!("../docs/design/25-programs.md");
    let [plain]: [String; 1] = fenced_examples(doc, "helixexpr").try_into().unwrap();
    let expected = expr::parse(&plain)
        .unwrap()
        .bind(&[])
        .unwrap()
        .eval_bindings(&[])
        .unwrap();
    assert_eq!(expected.result, Some(Int(60)));
    let run = execute(&plain).unwrap();
    assert_eq!(run.result, expected.result);
    assert!(!run.has_drawing());

    let drawings = fenced_examples(doc, "hxs");
    assert_eq!(drawings.len(), 2);
    let circles = execute(&drawings[0]).unwrap();
    assert_eq!(circles.result, expected.result);
    assert_eq!(circles.bindings(), &expected.bindings);
    assert_eq!(circles.figure.items.len(), 3);
    for (item, radius) in circles.figure.items.iter().zip([10., 20., 30.]) {
        assert!(matches!(item, Item::Circle {r,..} if *r == radius));
    }
    let saved = execute(&drawings[1]).unwrap();
    assert_eq!(saved.result, Some(List([Int(11), Int(30)].into())));
    assert_eq!(saved.figure.items.len(), 2);
    for (item, x) in saved.figure.items.iter().zip([10., 30.]) {
        assert!(matches!(item, Item::Circle {center,..} if center.x == x));
    }
}

#[test]
fn parses_documented_geometry_alternatives() {
    for step in ["", "sine ", "cosine ", "hv ", "vh "] {
        let source = format!("line [0, 0] {step}[10, 10];");
        assert_parses_and_compiles(&source, &Vars::new());
    }

    for first in ["", "sine ", "cosine ", "hv ", "vh "] {
        for second in ["", "sine ", "cosine ", "hv ", "vh "] {
            let source = format!(
                "line [0, 0] {first}[20, 10] {second}[40, 0] corner=[0,0] close stroke=accent;"
            );
            assert_parses_and_compiles(&source, &Vars::new());
        }
    }
    assert_parses_and_compiles(
        "line [0, 0] sine width=2 [20, 10] cosine stroke=warm [40, 0];",
        &Vars::new(),
    );
    for source in [
        "line sine [0, 0] [10, 10];",
        "line [0, 0] sine cosine [10, 10];",
        "line [0, 0] hv;",
        "line [0, 0];",
    ] {
        assert!(
            helixlang::parse::parse_subset(source).is_err(),
            "parser accepted invalid path steps: {source}"
        );
    }

    let shapes = "rect [0, 0] size=[20, 10] anchor=center name=box;\n\
                  rect fit 'box' pad=2 name=wrapped;\n\
                  ellipse [40, 0] size=[20, 10] anchor=west name=oval;\n\
                  ellipse fit 'box' 'oval' pad=1 name=ellipses;\n\
                  circle [80, 0] r=10 name=round;\n\
                  circle [100, 0] through=round name=through;\n\
                  circle fit 'box' 'round' pad=1 name=circles;";
    assert_parses_and_compiles(shapes, &Vars::new());

    for source in [
        "grid [0, 0] [100, 80] step=20;",
        "grid [0, 0] [100, 80] step=[20,40] phase=corner;",
        "grid [0, 0] [100, 80] step=[20,40] phase=origin;",
        "grid [0, 0] [100, 80] step=[20,0];",
        "grid [0, 0] [100, 80] step=[0,20];",
    ] {
        assert_parses_and_compiles(source, &Vars::new());
    }
}

#[test]
fn parse_matches_key_precedence_and_annotation_options() {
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
            &format!("bend [0,0] [100,0] {key}=1;"),
            &format!("{key}=9"),
        );
    }

    for (source, extra) in [
        ("parabola [0,0] [100,40] height=10", "height=30"),
        ("brace [0,0] [100,0] amp=10 aspect=0.3", "amp=20 aspect=0.7"),
        (
            "arc center=[0,0] r=30 from=0 to=90",
            "center=[10,10] r=40 from=20 to=160",
        ),
        (
            "wedge center=[0,0] inner=10 outer=30 from=0 to=90",
            "inner=15 outer=40 from=20 to=160",
        ),
        ("grid [0,0] [100,100] step=20", "step=40"),
        ("circle [0,0] r=20", "r=30"),
        ("point [0,0] name=a dot", "name=b"),
        (
            "bbox [0,0] [100,100]; trim left=10 right=90",
            "left=20 right=80",
        ),
        (
            "point [20,0] name=a; point [40,0] name=b; circle [0,0] through=a",
            "through=b",
        ),
        (
            "circle [0,0] r=30 name=a; circle [30,0] r=30 name=b; meet 'a' 'b' take=above name=p",
            "take=below name=q",
        ),
        ("parabola [0,0] [100,40] apex=[50,60]", "apex=[40,80]"),
    ] {
        assert_duplicate_keys_keep_first(source, extra);
    }

    let edge = "edges [0,0] { [100,0] angle=20; }";
    let repeated_edge = "edges [0,0] { [100,0] angle=20 angle=40; }";
    assert_parses_and_compiles(edge, &Vars::new());
    assert_parses_and_compiles(repeated_edge, &Vars::new());
    assert_eq!(
        svg::to_svg(&compile(edge).unwrap()),
        svg::to_svg(&compile(repeated_edge).unwrap())
    );

    for source in [
        r#"text [0,0] 1 format=signed pad=3; text [0,20] {-1} format=signed pad=3; text [0,40] 1 decimals=0 decimals=2; text [0,60] 1 fixed=1 fixed=2; text [0,80] 1 decimals=0 pad=2 pad=3 prefix="A" prefix="B"; text [0,100] 1 format=plain format=signed;"#,
        "style base = fill=paper stroke=warm width=2; rect [0,0] [30,20] style=base stroke=accent;",
        "rect [0,0] [30,20] fill=paper pattern=dots;",
        "rect [0,0] [30,20] pattern=dots fill=paper;",
    ] {
        assert_parses_and_compiles(source, &Vars::new());
    }
    assert_duplicate_keys_keep_first("rect [0,0] [30,20] fill=paper", "fill=accent");

    let style_route = "style base = fill=paper stroke=warm width=2; rect [0,0] [30,20] style=base stroke=accent;";
    let explicit_route = "rect [0,0] [30,20] fill=paper stroke=accent width=2;";
    assert_parses_and_compiles(style_route, &Vars::new());
    assert_parses_and_compiles(explicit_route, &Vars::new());
    assert_eq!(
        svg::to_svg(&compile(style_route).unwrap()),
        svg::to_svg(&compile(explicit_route).unwrap())
    );

    let label_options = [
        "circle [0,0] r=30 label={position='east' text=\"A\" name=a color=warm anchor=north};",
        "circle [0,0] r=30 label={position='east' text=\"A\" anchor=north name=a color=warm};",
    ];
    for source in label_options {
        assert_parses_and_compiles(source, &Vars::new());
    }
    assert_eq!(
        svg::to_svg(&compile(label_options[0]).unwrap()),
        svg::to_svg(&compile(label_options[1]).unwrap())
    );
    let annotations = "circle [0,0] r=30 label=['west',\"W\"] label=['east',\"E\"] pin=['north',\"N\"] pin=['south',\"S\"];";
    assert_parses_and_compiles(annotations, &Vars::new());
    let one_annotation = "circle [0,0] r=30 label=['west',\"W\"];";
    assert_ne!(
        svg::to_svg(&compile(one_annotation).unwrap()),
        svg::to_svg(&compile(annotations).unwrap())
    );

    let pin_first = "circle [0,0] r=30 pin={position='east' text=\"X\" pinedge={shorten=4 arrow=\"<-\"} pindistance=30};";
    let pin_nested_duplicate = "circle [0,0] r=30 pin={position='east' text=\"X\" pinedge={shorten=4 shorten=20 arrow=\"<-\"} pindistance=30};";
    let pin_outer_duplicate = "circle [0,0] r=30 pin={position='east' text=\"X\" pinedge={shorten=4} pinedge={shorten=20} pindistance=30};";
    let pin_distance_duplicate = "circle [0,0] r=30 pin={position='east' text=\"X\" pinedge={shorten=4 arrow=\"<-\"} pindistance=30 pindistance=50};";
    let pin_anchor_duplicate =
        "circle [0,0] r=30 pin={position='east' text=\"X\" anchor=north anchor=south};";
    let pin_anchor_first =
        "circle [0,0] r=30 pin={position='east' text=\"X\" anchor=north};";
    for source in [
        pin_first,
        pin_nested_duplicate,
        pin_outer_duplicate,
        pin_distance_duplicate,
        pin_anchor_duplicate,
        pin_anchor_first,
    ] {
        assert_parses_and_compiles(source, &Vars::new());
    }
    for (base, repeated) in [
        (pin_first, pin_nested_duplicate),
        (
            "circle [0,0] r=30 pin={position='east' text=\"X\" pinedge={shorten=4} pindistance=30};",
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
    }
    assert_eq!(
        svg::to_svg(&compile(pin_anchor_duplicate).unwrap()),
        svg::to_svg(&compile(pin_anchor_first).unwrap())
    );

    assert!(helixlang::parse::parse_subset("circle [0,0] r=bad r=20;").is_err());
    assert!(
        compile("circle [0,0] r=bad r=20;").is_err(),
        "a later valid key must not hide an invalid first value"
    );

    for source in [
        "bend [0,0] [100,0] angle=bad angle=20;",
        "parabola [0,0] [100,40] bendpos=bad bendpos=0.5;",
        "brace [0,0] [100,0] amp=bad amp=20;",
        "arc r=bad r=20 from=0 to=90;",
        "wedge center=[0,0] inner=bad inner=10 outer=30 from=0 to=90;",
        "grid [0,0] [100,100] step=bad step=20;",
        "circle [0,0] through=5 through=p;",
        "trim left=bad left=0;",
        "meet 'a' 'b' take=north take=above name=p;",
    ] {
        assert!(
            helixlang::parse::parse_subset(source).is_err(),
            "parser accepted invalid first key: {source}"
        );
    }

    for source in [
        "circle [0,0] r=30 pin={position='east' text=\"X\" pinedge={shorten=bad shorten=4}};",
        "circle [0,0] r=30 pin={position='east' text=\"X\" pinedge=bad pinedge={shorten=4}};",
        "circle [0,0] r=30 label={position='east' text=\"X\" anchor=bad anchor=north};",
    ] {
        assert!(
            compile(source).is_err(),
            "a later valid nested option must not hide an invalid first value: {source}"
        );
    }
}

#[test]
fn diagnostics_map_back_through_caller_variables() {
    let mut vars = Vars::new();
    vars.insert(
        "at".to_owned(),
        helixlang::Var::Points(vec![(1.0, 2.0), (123.456, 2.0)]),
    );
    vars.insert(
        "caption".to_owned(),
        helixlang::Var::Text("a much longer caption".to_owned()),
    );

    let source = "each @at as @p { point @p name=; }";
    let expected_col = source.find(';').unwrap() as u32 + 1;
    let errors = compile_with(source, &vars).unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    assert!(
        errors
            .iter()
            .all(|error| { (error.line, error.col) == (1, expected_col) }),
        "{errors:?}"
    );

    let source = "text [0,0] \"中文\";\neach @at as @p { point @p name=; }";
    let expected_col = source.lines().nth(1).unwrap().find(';').unwrap() as u32 + 1;
    let errors = compile_with(source, &vars).unwrap_err();
    assert!(
        errors
            .iter()
            .all(|error| { (error.line, error.col) == (2, expected_col) }),
        "{errors:?}"
    );

    let source = "text [0,0] @caption size=;";
    let expected_col = source.find(';').unwrap() as u32 + 1;
    let errors = compile_with(source, &vars).unwrap_err();
    assert_eq!(
        (errors[0].line, errors[0].col),
        (1, expected_col),
        "{errors:?}"
    );

    for source in ["point [1 + 2, 0] name=;", "point [123456 + 2, 0] name=;"] {
        let expected_col = source.find(';').unwrap() as u32 + 1;
        let errors = compile(source).unwrap_err();
        assert_eq!(
            (errors[0].line, errors[0].col),
            (1, expected_col),
            "{errors:?}"
        );
    }

    for source in [
        "rect [0,0] [10,10] fill=if(1, 'accent', 'gap') opacity=;",
        "rect [0,0] [10,10] fill=mix('bg', 'accent', 0.5) opacity=;",
    ] {
        let expected_col = source.find(';').unwrap() as u32 + 1;
        let errors = compile(source).unwrap_err();
        assert_eq!(
            (errors[0].line, errors[0].col),
            (1, expected_col),
            "{errors:?}"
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
    let source = "each @rows as @row { text [0,0] @row:label size=; }";
    let expected_col = source.find(';').unwrap() as u32 + 1;
    let errors = compile_with(source, &rows).unwrap_err();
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
    let source = "text [0,0] row_by_key(@captions,'target'):label size=;";
    let expected_col = source.find(';').unwrap() as u32 + 1;
    let errors = compile_with(source, &indexed_rows).unwrap_err();
    assert_eq!(
        (errors[0].line, errors[0].col),
        (1, expected_col),
        "{errors:?}"
    );
}

#[test]
fn column_mapping_survives_neighboring_statements() {
    let vars = Vars::from([(
        "at".to_owned(),
        helixlang::Var::Points(vec![(1.0, 2.0), (123.456, 2.0)]),
    )]);

    for source in [
        "each zip_strict(@at,['a','b']) as [@p,@n] { point @p name=@n; } point [0,0] name=;",
        "point [0,0] name=; each zip_strict(@at,['a','b']) as [@p,@n] { point @p name=@n; }",
    ] {
        let expected_col = source.find("name=;").unwrap() as u32 + 6;
        let errors = compile_with(source, &vars).unwrap_err();
        assert_eq!(
            (errors[0].line, errors[0].col),
            (1, expected_col),
            "{source}: {errors:?}"
        );
    }
}

#[test]
fn multibyte_syntax_errors_use_character_columns() {
    let source = "text [0,0] \"中文\";\n: rect [0,0] [10,10];";
    let parsed = helixlang::parse::parse_subset(source).unwrap_err();
    assert_eq!((parsed[0].line, parsed[0].col), (2, 1));
}

#[test]
fn recovers_after_malformed_blocks() {
    for source in [
        "group { rect [0,0] [1,1]; point [1,1]; } } rect [2,2] [3,3];",
        "paths { line [0,0] [1,1]; } } rect [2,2] [3,3];",
        "edges [0,0] { [1,1]; } } rect [2,2] [3,3];",
    ] {
        let parsed = helixlang::parse::parse_subset(source).unwrap_err();
        assert!(!parsed.is_empty(), "{source}");
    }
}

fn assert_duplicate_keys_keep_first(source: &str, extra: &str) {
    let terminated = format!("{};", source.trim_end().trim_end_matches(';'));
    let repeated = format!("{} {extra};", source.trim_end().trim_end_matches(';'));
    assert_parses_and_compiles(&terminated, &Vars::new());
    assert_parses_and_compiles(&repeated, &Vars::new());

    let first = compile(&terminated).expect("first-key source should compile");
    let repeated = compile(&repeated).expect("repeated first-key source should compile");
    assert_eq!(
        svg::to_svg(&first),
        svg::to_svg(&repeated),
        "repeated key changed the output"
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

#[test]
fn reject_empty_statements_and_unterminated_commands() {
    for source in [
        ";",
        ";;\n",
        "line [0, 0] [10, 10];;",
        ";\nline [0, 0] [10, 10];\n;",
        "group { ; rect [0, 0] [10, 10]; }",
        "paths { rect [0, 0] [10, 10]; ; }",
        "spacing 20;; point [0, 0] name=a;",
        "group { circle [0,0] r=1; };;",
        "each [] as @i { ; }",
        "each [] as @i { layer 2 }",
        "row [0,0] { 'a';; 'b'; }",
        "edges [0,0] { ; [1,2]; }",
        "edges [0,0] { [1,2];; [2,3]; }",
        "layer 1",
        "spacing 20",
        "spacing [2,3] point [0,0] name=a;",
        "layer 1 circle [0,0] r=1;",
    ] {
        assert!(helixlang::parse::parse_subset(source).is_err(), "{source}");
        assert!(compile(source).is_err(), "{source}");
    }
}

#[test]
fn drawing_blocks_can_end_with_one_semicolon() {
    for source in [
        "group { circle [0,0] r=1; }",
        "paths { line [0,0] [1,1]; }",
        "row [0,0] { 'x'; math 'y' }",
        "edges [0,0] { [1,1]; }",
        "each [2] as @r { circle [0,0] r=@r; }",
        "pic test { circle [0,0] r=1; }",
    ] {
        let plain = format!("{source} 42");
        let terminated = format!("{source} // block\n ; 42");
        let run = helixlang::execute(&terminated).expect(source);
        assert_eq!(run.result, Some(helixlang::expr::Value::Int(42)));
        assert_eq!(
            svg::to_svg(&run.figure),
            svg::to_svg(&compile(&plain).unwrap())
        );
    }
}

fn assert_parses_and_compiles(source: &str, vars: &Vars) {
    helixlang::parse::parse_with(source, vars, helixlang::Font::builtin())
        .unwrap_or_else(|errors| {
            panic!("source failed to parse:\n{source}\n{errors:?}")
        });
    compile_with(source, vars).unwrap_or_else(|errors| {
        panic!("source failed to compile:\n{source}\n{errors:?}")
    });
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
