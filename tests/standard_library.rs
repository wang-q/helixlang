//! Standard libraries belong to the compiler, even in a virtual project.
use helixlang::{
    Font, Library, Vars, WorkProfile, ast::Coord, compile, compile_files,
    compile_with_loader, compile_with_source_map, execute_with_profile,
    execute_with_row, expr::Value, parse, svg,
};

const MARK: &str = "// Header\nimport('marks.hxs') as @m;\ndraw @m:dot('accent',3);";

#[test]
fn every_library_source_is_importable_without_project_files() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "hxs") {
            let name = path.file_name().unwrap().to_str().unwrap();
            let source = format!("import('{name}') as @library; 1");
            helixlang::execute(&source)
                .unwrap_or_else(|errors| panic!("{name}: {errors:?}"));
        }
    }
}

#[test]
fn a_local_namesake_and_a_standard_library_have_separate_identities() {
    let mut resolved = Vec::new();
    let mut read = Vec::new();
    let output = compile_with_loader(
        "groups.hxs",
        r#"import("groups.hxs") as @by;
           import("marks.hxs") as @m;
           import("./marks.hxs") as @r;
           import("lib/../marks.hxs") as @same;
           import("lib/other.hxs") as @other;
           draw @m:dot("accent",@r);
           draw @other;
           [@same,count(@by:split([],[],"key"))]"#,
        &Vars::new(),
        Font::builtin(),
        |path| {
            resolved.push(path.to_owned());
            Ok(path.into())
        },
        |id| {
            read.push(id.to_owned());
            Ok(match id {
                "marks.hxs" => "3",
                "lib/other.hxs" => "import('./marks.hxs') as @r; import('marks.hxs') as @m; @m:dot('warm',@r)",
                "lib/marks.hxs" => "5",
                _ => panic!("Unexpected project read: {id}"),
            }.into())
        },
    ).unwrap();
    assert_eq!(
        resolved,
        ["marks.hxs", "marks.hxs", "lib/other.hxs", "lib/marks.hxs"]
    );
    assert_eq!(read, ["marks.hxs", "lib/other.hxs", "lib/marks.hxs"]);
    let expected = helixlang::execute(
        "draw group([circle([0,0],3,fill='accent')]); draw group([circle([0,0],5,fill='warm')]); [3,0]",
    ).unwrap();
    assert_eq!(output.execution().result, expected.result);
    assert_eq!(svg::to_svg(output.figure()), svg::to_svg(&expected.figure));
}

#[test]
fn neither_kind_of_import_falls_back_to_the_other() {
    for (path, reason) in [
        ("custom.hxs", "./custom.hxs"),
        ("Marks.hxs", "./Marks.hxs"),
        ("./marks.hxs", "Missing file marks.hxs"),
        ("lib/../marks.hxs", "Missing file marks.hxs"),
        ("../marks.hxs", "outside project"),
        ("std:marks.hxs", "relative .hxs"),
        ("marks", "relative .hxs"),
    ] {
        let files = [
            (
                "main.hxs".into(),
                format!("// Entry\nimport('{path}') as @unused; 1"),
            ),
            ("custom.hxs".into(), "42".into()),
        ]
        .into();
        let errors = compile_files("main.hxs", &files, &Vars::new(), Font::builtin())
            .unwrap_err();
        let d = &errors[0];
        assert_eq!((&*d.file, d.diag.line, d.diag.col), ("main.hxs", 2, 8));
        assert!(d.diag.msg.contains(reason), "{path}: {d}");
    }
    let errors = compile_with_loader(
        "main.hxs",
        "import('./alias.hxs') as @a; @a",
        &Vars::new(),
        Font::builtin(),
        |_| Ok("std:marks.hxs".into()),
        |_| panic!("Invalid identity reached the reader"),
    )
    .unwrap_err();
    assert!(errors[0].diag.msg.contains("relative .hxs"));
}

#[test]
fn single_source_imports_keep_the_drawing_line_and_host_definitions() {
    let vars = Vars::new();
    let font = Font::builtin();
    let expected = compile("draw group([circle([0,0],3,fill='accent')]);").unwrap();
    assert_eq!(svg::to_svg(&compile(MARK).unwrap()), svg::to_svg(&expected));
    assert_eq!(parse::parse_subset(MARK).unwrap().len(), 1);
    let mapped = compile_with_source_map(MARK, &vars, font).unwrap();
    assert_eq!(mapped.origins()[0].line, 3);
    let mut library = Library::default();
    library
        .register_pic("dot", "draw circle([0,0],4);")
        .unwrap();
    library
        .register_coordinate("anchor", Coord::Abs(12., 3.))
        .unwrap();
    let body = format!("{MARK}\ndraw usepic('dot',at='anchor');");
    let mapped = library.compile_with_source_map(&body, &vars, font).unwrap();
    assert_eq!(mapped.origins()[1].usepic.unwrap().line, 4);
    assert!(
        matches!(mapped.figure().items[1], helixlang::Item::Circle {center,..} if center.x==12.)
    );
    assert!(library.register_pic("bad", MARK).is_err());
    let row = [Value::Text("3".into()), Value::Int(3)];
    let program = MARK.replace(",3)", ",@r)") + "\n@1";
    let out = execute_with_row(&program, &vars, &["r"], &row).unwrap();
    assert_eq!(out.result, Some(Value::Int(3)));
    assert_eq!(svg::to_svg(&out.figure), svg::to_svg(&expected));
    let err = execute_with_row(MARK, &vars, &["m"], &row).unwrap_err();
    assert!(err[0].msg.contains("Duplicate"), "{err:?}");
}

#[test]
fn profile_counts_only_reachable_files_and_initializes_each_once() {
    let mut profile = WorkProfile::default();
    for source in [
        MARK.to_owned(),
        format!("import('marks.hxs') as @also;\n{MARK}"),
    ] {
        execute_with_profile(&source, &Vars::new(), Font::builtin(), &mut profile)
            .unwrap();
        assert_eq!(profile.budgets, 1);
        assert!(profile.sites.keys().any(|(name, _, _)| &**name == "hxs"));
        assert!(
            profile
                .sites
                .keys()
                .all(|(name, _, _)| matches!(&**name, "hxs" | "std:marks.hxs"))
        );
        let mut init = profile
            .sites
            .iter()
            .filter(|((name, line, _), _)| &**name == "std:marks.hxs" && *line == 1);
        assert!(init.clone().next().is_some());
        assert!(init.all(|(_, site)| site.visits == 1));
    }
    let fail =
        "import('marks.hxs') as @m; each [1,2] as @x { str:len(fmt('%(:600000)',0)); }";
    let errors = helixlang::WorkOptions {
        limit: 1_000_000,
        profile: Some(&mut profile),
    }
    .execute(fail, &Vars::new(), Font::builtin())
    .unwrap_err();
    assert!(errors[0].msg.contains("Limit"), "{errors:?}");
    assert_eq!(profile.budgets, 1);
}

#[test]
fn single_source_diagnostics_distinguish_the_definition_and_the_caller() {
    let bad = MARK.replace("accent", "not-a-color");
    let err = &compile(&bad).unwrap_err()[0];
    assert_eq!((err.line, err.col), (2, 8));
    assert!(
        err.msg.starts_with("std:marks.hxs:1:")
            && err.msg.contains("called at hxs:3:12"),
        "{err}"
    );
    let err = &compile("import('custom.hxs') as @c; @c").unwrap_err()[0];
    assert!(err.msg.contains("./custom.hxs"), "{err}");
    let err = &compile("import('./marks.hxs') as @m; @m").unwrap_err()[0];
    assert!(err.msg.contains("file source"), "{err}");
}
