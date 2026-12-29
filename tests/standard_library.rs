//! The embedded plot library and its dependencies are separate from project files.
use helixlang::{
    Font, Library, Vars, WorkProfile, ast::Coord, compile, compile_files,
    compile_with_loader, compile_with_source_map, execute_with_profile,
    execute_with_row, expr::Value, parse, svg,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

const MARK: &str = "// Header\nimport('plot.hxs') as @m;\ndraw @m:geom:dot('accent',3);";

fn fields(record: &Value) -> impl Iterator<Item = (&str, &Value)> {
    let Value::List(entries) = record else {
        panic!("Expected a record")
    };
    entries.iter().map(|entry| {
        let Value::List(pair) = entry else {
            panic!("Expected a pair")
        };
        let [Value::Text(key), value] = &pair[..] else {
            panic!("Expected a named field")
        };
        (&**key, value)
    })
}

#[test]
fn plot_exports_every_operation_once_under_its_role() {
    let program = helixlang::execute("import('plot.hxs') as @p; @p").unwrap();
    assert!(program.bindings().is_empty());
    let mut exported = BTreeMap::new();
    let mut roles = Vec::new();
    for (role, group) in fields(program.result.as_ref().unwrap()) {
        roles.push(role);
        for (name, value) in fields(group) {
            let Value::Lambda(f) = value else {
                panic!("{role}:{name} is not a function")
            };
            assert_eq!(f.option_names().len(), 0, "{role}:{name}");
            let key = format!("{role}:{name}");
            assert!(
                exported.insert(key.clone(), f.arity()).is_none(),
                "Duplicate {key}"
            );
        }
    }
    assert_eq!(
        roles,
        [
            "data", "stat", "position", "geom", "scale", "coord", "layout", "facet",
            "theme"
        ]
    );
    assert_eq!(exported.len(), 90);

    // The same index ships with the standalone skill. All arguments here are positional.
    let mut documented = BTreeMap::new();
    let index = include_str!("../docs/FUNCTIONS.md");
    assert!(index.contains(&format!("绘图标准库的 {} 个函数", exported.len())));
    let (_, plot) = index.split_once("\n## 绘图标准库\n").unwrap();
    let mut groups = Vec::new();
    for line in plot.lines() {
        if let Some(title) = line.strip_prefix("### ") {
            groups.push(title.split_whitespace().last().unwrap());
        }
        if let Some(call) = line.strip_prefix("| `@plot:") {
            let (name, args) = call.split_once('(').unwrap();
            assert_eq!(name.split_once(':').unwrap().0, *groups.last().unwrap());
            let (args, _) = args.split_once(")`").unwrap();
            let arity = args.split_terminator(',').count();
            assert!(
                documented.insert(name.to_owned(), arity).is_none(),
                "Duplicate {name}"
            );
        }
    }
    assert_eq!(groups, roles);
    assert_eq!(documented, exported);
}

#[test]
fn the_bundled_sources_also_work_as_an_ordinary_relative_project() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    let source = r#"import("./plot.hxs") as @p;
        @p:stat as @stat;
        [1,2,2,3,4,25] | @stat:boxplot() as @box;
        draw @p:geom:box(10,6,@box:five,"warm");
        @box:outliers"#;
    let mapped = compile_with_loader(
        "main.hxs",
        source,
        &Vars::new(),
        Font::builtin(),
        |path| Ok(path.into()),
        |path| std::fs::read_to_string(root.join(path)).map_err(|e| e.to_string()),
    )
    .unwrap();
    let embedded =
        helixlang::execute(&source.replace("./plot.hxs", "plot.hxs")).unwrap();
    assert_eq!(
        mapped.execution().result,
        Some(Value::List([Value::Int(25)].into()))
    );
    assert_eq!(embedded.result, mapped.execution().result);
    assert_eq!(svg::to_svg(&embedded.figure), svg::to_svg(mapped.figure()));
}

fn library_sources() -> BTreeSet<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("library");
    let mut dirs = vec![root.clone()];
    let mut files = BTreeSet::new();
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|ext| ext == "hxs") {
                files.insert(path.strip_prefix(&root).unwrap().to_owned());
            }
        }
    }
    files
}

#[test]
fn old_names_and_private_modules_are_not_public_imports() {
    let old = "agreement areas bins contours distributions flows groups hexbin lines
        marks matrix micro panels parallel points quantiles radial raincloud ranges
        regression ridges scales sectors sets signals stages stocks survival table themes
        vectors";
    let mut private: BTreeSet<_> = old
        .split_whitespace()
        .map(|name| format!("{name}.hxs"))
        .collect();
    for path in library_sources() {
        if path != Path::new("plot.hxs") {
            private.insert(path.file_name().unwrap().to_str().unwrap().to_owned());
        }
    }
    for path in private {
        let source = format!("import('{path}') as @p; 1");
        let error = &compile_with_loader(
            "main.hxs",
            &source,
            &Vars::new(),
            Font::builtin(),
            |_| panic!("Unexpected project resolution for {path}"),
            |_| panic!("Unexpected project read for {path}"),
        )
        .unwrap_err()[0];
        assert!(
            error
                .diag
                .msg
                .contains(&format!("Unknown standard library `{path}`")),
            "{error}"
        );
        assert!(error.diag.msg.contains("plot.hxs"), "{error}");
        assert!(error.diag.msg.contains(&format!("./{path}")), "{error}");
    }
}

#[test]
fn a_local_namesake_and_a_standard_library_have_separate_identities() {
    let mut resolved = Vec::new();
    let mut read = Vec::new();
    let output = compile_with_loader(
        "main.hxs",
        r#"import("plot.hxs") as @by;
           import("plot.hxs") as @m;
           import("./plot.hxs") as @r;
           import("lib/../plot.hxs") as @same;
           import("lib/other.hxs") as @other;
           draw @m:geom:dot("accent",@r);
           draw @other;
           [@same,count(@by:data:split([],[],"key"))]"#,
        &Vars::new(),
        Font::builtin(),
        |path| {
            resolved.push(path.to_owned());
            Ok(path.into())
        },
        |id| {
            read.push(id.to_owned());
            Ok(match id {
                "plot.hxs" => "3",
                "lib/other.hxs" => "import('./plot.hxs') as @r; import('plot.hxs') as @m; @m:geom:dot('warm',@r)",
                "lib/plot.hxs" => "5",
                _ => panic!("Unexpected project read: {id}"),
            }.into())
        },
    ).unwrap();
    assert_eq!(
        resolved,
        ["plot.hxs", "plot.hxs", "lib/other.hxs", "lib/plot.hxs"]
    );
    assert_eq!(read, ["plot.hxs", "lib/other.hxs", "lib/plot.hxs"]);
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
        ("Plot.hxs", "./Plot.hxs"),
        ("./plot.hxs", "Missing file plot.hxs"),
        ("lib/../plot.hxs", "Missing file plot.hxs"),
        ("../plot.hxs", "outside project"),
        ("geom/marks.hxs", "Missing file geom/marks.hxs"),
        ("./data/rows.hxs", "Missing file data/rows.hxs"),
        ("std:geom/marks.hxs", "relative .hxs"),
        ("std:plot.hxs", "relative .hxs"),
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
        |_| Ok("std:plot.hxs".into()),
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
    let files = library_sources();
    let twice = format!("import('plot.hxs') as @also;\n{MARK}");
    for source in ["draw circle([0,0],3);", MARK, &twice] {
        execute_with_profile(source, &Vars::new(), Font::builtin(), &mut profile)
            .unwrap();
        assert_eq!(profile.budgets, 1);
        assert!(profile.sites.keys().any(|(name, _, _)| &**name == "hxs"));
        let mut initialized = BTreeSet::new();
        for ((name, line, col), site) in &profile.sites {
            assert_eq!(site.visits, 1, "{name}:{line}:{col}");
            if &**name != "hxs" {
                initialized.insert(PathBuf::from(name.strip_prefix("std:").unwrap()));
            }
        }
        if source.contains("import(") {
            assert_eq!(initialized, files);
        } else {
            assert!(initialized.is_empty());
        }
    }
    let fail =
        "import('plot.hxs') as @m; each [1,2] as @x { str:len(fmt('%(:600000)',0)); }";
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
fn binding_the_function_once_preserves_the_drawing_under_the_wasm_limit() {
    let bound = include_str!("../docs/LESSONS.md")
        .split_once("## 逐点调用库函数时超限\n")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let repeated = bound
        .replace("@plot:position:jitter as @jitter;\n", "")
        .replace("@jitter(", "@plot:position:jitter(");
    let vars = Vars::new();
    let font = Font::builtin();
    let mut profile = WorkProfile::default();
    let original = execute_with_profile(&repeated, &vars, font, &mut profile).unwrap();
    let baseline = profile.charged;
    let result = helixlang::WorkOptions {
        limit: 1_000_000,
        profile: Some(&mut profile),
    }
    .execute(bound, &vars, font)
    .unwrap();
    assert_eq!(result.figure.items.len(), 1024);
    assert_eq!(svg::to_svg(&result.figure), svg::to_svg(&original.figure));
    assert!(profile.charged < baseline);
}

#[test]
fn single_source_diagnostics_distinguish_the_definition_and_the_caller() {
    let bad = MARK.replace("accent", "not-a-color");
    let err = &compile(&bad).unwrap_err()[0];
    assert_eq!((err.line, err.col), (2, 8));
    assert!(
        err.msg.starts_with("std:geom/marks.hxs:1:")
            && err.msg.contains("called at hxs:3:17"),
        "{err}"
    );
    let err = &compile("import('custom.hxs') as @c; @c").unwrap_err()[0];
    assert!(err.msg.contains("./custom.hxs"), "{err}");
    let err = &compile("import('./plot.hxs') as @m; @m").unwrap_err()[0];
    assert!(err.msg.contains("file source"), "{err}");
}

#[test]
fn a_library_can_explain_a_failed_precondition_at_the_check_site() {
    let ok = helixlang::execute("if(true,7,fail('unreachable'))").unwrap();
    assert_eq!(ok.result, Some(Value::Int(7)));
    let err =
        &helixlang::execute("1 as @v;\nfail('Expected two values')").unwrap_err()[0];
    assert_eq!((err.line, err.col), (2, 1));
    assert_eq!(err.msg, "Expected two values");
    for value in ["0", "null", "[]", "''", "'   '"] {
        let err = &helixlang::execute(&format!("fail({value})")).unwrap_err()[0];
        assert!(err.msg.contains("nonempty text"), "{err}");
    }
    for call in ["fail()", "fail('a','b')"] {
        assert!(
            helixlang::execute(call).unwrap_err()[0]
                .msg
                .contains("Arity")
        );
    }
    let files = [
        (
            "main.hxs".into(),
            "import('./positive.hxs') as @check;\nmap([1,0,2],@check)".into(),
        ),
        (
            "positive.hxs".into(),
            "n=>if(@n>0,@n,\n    fail(fmt(\"Expected a positive count, got %(@n)\")))"
                .into(),
        ),
    ]
    .into();
    let err = &compile_files("main.hxs", &files, &Vars::new(), Font::builtin())
        .unwrap_err()[0];
    assert_eq!(err.file, "positive.hxs");
    assert_eq!((err.diag.line, err.diag.col), (2, 5));
    assert!(
        err.diag.msg.contains("positive count, got 0")
            && err.diag.msg.contains("called at main.hxs:2:")
            && err.diag.msg.contains("`map` item 2"),
        "{err:?}"
    );
}

#[test]
fn statistics_and_scale_diagnostics_name_the_first_invalid_input() {
    for (expr, file, wanted) in [
        (
            "@p:stat:linear([1,2],[1,2])",
            "stat/regression",
            vec!["at least three", "pairs"],
        ),
        (
            "@p:stat:linear([1,1,1],[1,2,3])",
            "stat/regression",
            vec!["distinct", "x"],
        ),
        (
            "@p:stat:linear([1,null,3],[1,2,null])",
            "stat/regression",
            vec!["row 2", "finite"],
        ),
        (
            "@p:stat:linear([1,2,3],[1,2])",
            "stat/regression",
            vec!["equal", "length"],
        ),
        (
            "@p:stat:linear_bands(@p:stat:linear([1,2,3],[1,2,3]),[1],0)",
            "stat/regression",
            vec!["positive", "critical"],
        ),
        (
            "@p:stat:loess([1,2,3],[1,2,3],[1,1],1)",
            "stat/regression",
            vec!["grid", "increasing"],
        ),
        (
            "@p:stat:loess([1,2,3],[1,2,3],[1],0.5)",
            "stat/regression",
            vec!["span", "three"],
        ),
        (
            "@p:stat:loess([0,0,0],[1,2,3],[0],1)",
            "stat/regression",
            vec!["radius", "x=0"],
        ),
        (
            "@p:stat:loess([1,2,3],[1,2,3],[2],1)",
            "stat/regression",
            vec!["positive weight", "x=2"],
        ),
        (
            "@p:stat:agreement([1,2],[1,null])",
            "stat/comparison",
            vec!["finite", "item 2"],
        ),
        (
            "@p:stat:agreement([1],[2])",
            "stat/comparison",
            vec!["at least two", "pairs"],
        ),
        (
            "@p:stat:cor([[1,2],[3,null]])",
            "stat/comparison",
            vec!["column 2", "row 2"],
        ),
        (
            "@p:stat:cor([[1,2],[3,4,5]])",
            "stat/comparison",
            vec!["column 2", "length"],
        ),
        (
            "@p:scale:columns([[1,2],[3,4]],0)",
            "stat/comparison",
            vec!["positive", "size"],
        ),
        (
            "@p:stat:regions([[1],[null]])",
            "stat/comparison",
            vec!["set 2", "null"],
        ),
        (
            "@p:stat:contour_grid([[1,2],[null,4]],1,1)",
            "stat/contours",
            vec!["row 2", "column 1"],
        ),
        (
            "@p:stat:contour_grid([[1,2],[3]],1,1)",
            "stat/contours",
            vec!["grid", "row 2"],
        ),
        (
            "@p:stat:isoband([],2,1)",
            "stat/contours",
            vec!["lower", "upper"],
        ),
        (
            "@p:stat:smooth_grid([[1],[2,3]])",
            "stat/binning",
            vec!["row 2", "width"],
        ),
        (
            "@p:stat:smooth_grid([[1],[null]])",
            "stat/binning",
            vec!["row 2", "column 1"],
        ),
        (
            "@p:stat:smooth_grid([[1.79e308,1.79e308,1.79e308]])",
            "stat/binning",
            vec!["Non-finite", "smoothed"],
        ),
        (
            "@p:stat:hexbin([[1,2],[2]],1)",
            "stat/binning",
            vec!["item 2", "[x, y]"],
        ),
        (
            "@p:stat:hexbin([],0)",
            "stat/binning",
            vec!["radius", "positive"],
        ),
        (
            "@p:stat:hexbin([[1e308,1]],1)",
            "stat/binning",
            vec!["hexagon", "range"],
        ),
        (
            "@p:geom:hexagon([2,null],1)",
            "stat/binning",
            vec!["center", "finite"],
        ),
        (
            "@p:stat:km([[1,0],[2,2]])",
            "stat/survival",
            vec!["row 2", "0 or 1"],
        ),
        (
            "@p:stat:km([[1]])",
            "stat/survival",
            vec!["row 1", "time", "event"],
        ),
        (
            "@p:stat:risk([],[2,2])",
            "stat/survival",
            vec!["times", "increasing"],
        ),
        (
            "@p:stat:risk(17,[2])",
            "stat/survival",
            vec!["array", "time", "risk"],
        ),
        (
            "@p:stat:risk([1],[2])",
            "stat/survival",
            vec!["item 1", "time", "risk"],
        ),
        (
            "@p:stat:risk([[['time',1],['risk',3]],[1,2]],[2])",
            "stat/survival",
            vec!["item 2", "time", "risk"],
        ),
        (
            "@p:stat:risk([[['time',1],['risk',-1]]],[2])",
            "stat/survival",
            vec!["positive", "risk"],
        ),
        (
            "@p:stat:stage_rates([1,null,3])",
            "layout/groups",
            vec!["item 2", "nonnegative"],
        ),
        (
            "@p:stat:boxplot([0,3,null,4])",
            "stat/distribution",
            vec!["item 3", "finite number", "null"],
        ),
        (
            "@p:stat:five([3,'bad',null])",
            "stat/distribution",
            vec!["item 2", "finite number", "bad"],
        ),
        (
            "@p:stat:ecdf([])",
            "stat/distribution",
            vec!["nonempty", "sample"],
        ),
        (
            "@p:stat:quantile([3,4],2)",
            "stat/distribution",
            vec!["probability", "[0, 1]", "got 2"],
        ),
        (
            "@p:stat:quantile([3,4],null)",
            "stat/distribution",
            vec!["probability", "got null"],
        ),
        (
            "@p:stat:normal_quantile(null)",
            "stat/distribution",
            vec!["probability", "got null"],
        ),
        (
            "@p:stat:bin_density([],[0,1])",
            "stat/binning",
            vec!["nonempty", "sample"],
        ),
        (
            "@p:stat:bin_density([0],[-1e308,1e308])",
            "stat/binning",
            vec!["finite", "width"],
        ),
        (
            "@p:scale:axis([1,-2,null],true)",
            "scale/axis",
            vec!["item 2", "positive", "got -2"],
        ),
        (
            "@p:scale:axis([1,0,3],true)",
            "scale/axis",
            vec!["item 2", "positive", "got 0"],
        ),
        (
            "@p:scale:axis([1,-3,-4],true)",
            "scale/axis",
            vec!["item 2", "positive", "got -3"],
        ),
        (
            "@p:scale:axis([3,1/0],false)",
            "scale/axis",
            vec!["item 2", "finite number", "Inf"],
        ),
        (
            "@p:scale:axis([],false)",
            "scale/axis",
            vec!["nonempty", "axis"],
        ),
        (
            "@p:scale:axis('x',false)",
            "scale/axis",
            vec!["array", "axis"],
        ),
        (
            "@p:scale:frame([0,0],[100,80],options(min=1,max=3),options(min=0,max=5)) as @f; @f:at(2,8)",
            "scale/axis",
            vec!["y coordinate", "[0, 5]", "got 8"],
        ),
        (
            "@p:scale:frame([0,0],[100,80],options(min=1,max=3),options(min=0,max=5)) as @f; @f:x(-1)",
            "scale/axis",
            vec!["x coordinate", "[1, 3]", "got -1"],
        ),
        (
            "@p:scale:frame([0,0],[100,80],options(min=1,max=3),options(min=0,max=5)) as @f; @f:y(null)",
            "scale/axis",
            vec!["y coordinate", "[0, 5]", "null"],
        ),
        (
            "@p:scale:frame([0,0],[100,80],options(min=1,max=3),options(min=0,max=5,window=[2,1]))",
            "scale/axis",
            vec!["y", "window", "increas"],
        ),
    ] {
        let src = format!("import('plot.hxs') as @p;\n{expr}");
        let e = &helixlang::execute(&src).unwrap_err()[0];
        assert!(
            e.msg.contains(&format!("std:{file}.hxs:"))
                && e.msg.contains("called at hxs:2:"),
            "{expr}: {e}"
        );
        assert!(!e.msg.contains("Wrong operand type"), "{expr}: {e}");
        for part in wanted {
            assert!(e.msg.contains(part), "{part}: {e}");
        }
    }
}

#[test]
fn ordinary_statistics_fit_the_browser_budget() {
    for expression in [
        "range(0,5000) as @x; @p:stat:linear(@x,@x) as @m; @m:slope==1",
        "range(0,7000) as @x; abs(last(first(@p:stat:cor([@x,@x])))-1)<1e-12",
        "range(0,10000) as @x; @p:stat:agreement(@x,reverse(@x)) as @a;
            @a:bias==0 and @a:high>0",
        "map(range(0,6500),i=>[@i%37,@i%31]) as @points;
            sum(map(@p:stat:hexbin(@points,1),p=>last(@p)))==6500",
    ] {
        let src = format!("import('plot.hxs') as @p;{expression}");
        let result = helixlang::WorkOptions {
            limit: 1_000_000,
            profile: None,
        }
        .execute(&src, &Vars::new(), Font::builtin())
        .unwrap_or_else(|e| panic!("{expression}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{expression}");
    }
}
