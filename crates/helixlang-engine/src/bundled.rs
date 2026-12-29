//! The packaged source directory must agree with the embedded standard library.
use crate::{Font, Options, Vars, WorkProfile, expr::Value};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

const MARK: &str = "// Header\nimport('plot.hxs') as @m;\ndraw @m:geom:dot('accent',3);";

#[test]
fn embedded_files_match_the_relative_project() {
    let source = r#"import("./plot.hxs") as @p;
        @p:stat as @stat;
        [1,2,2,3,4,25] | @stat:boxplot() as @box;
        draw @p:geom:box(10,6,@box:five,"warm");
        @box:outliers"#;
    let mapped = Options::default()
        .compile_with_loader(
            "main.hxs",
            source,
            &Vars::new(),
            Font::builtin(),
            |path| Ok(path.into()),
            |path| {
                helixlang_syntax::LIBRARIES
                    .iter()
                    .find(|(name, _)| *name == path)
                    .map(|(_, text)| text.to_string())
                    .ok_or_else(|| path.to_string())
            },
        )
        .unwrap();
    let embedded = crate::execute(&source.replace("./plot.hxs", "plot.hxs")).unwrap();
    assert_eq!(
        mapped.execution().result,
        Some(Value::List([Value::Int(25)].into()))
    );
    assert_eq!(mapped.execution().result, embedded.result);
    assert_eq!(mapped.figure().items.len(), embedded.figure.items.len());
}
fn library_sources() -> BTreeSet<PathBuf> {
    helixlang_syntax::LIBRARIES
        .iter()
        .map(|(name, _)| PathBuf::from(name))
        .collect()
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
        let error = &Options::default()
            .compile_with_loader(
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
fn profile_counts_only_reachable_files_and_initializes_each_once() {
    let mut profile = WorkProfile::default();
    let files = library_sources();
    let twice = format!("import('plot.hxs') as @also;\n{MARK}");
    for source in ["draw circle([0,0],3);", MARK, &twice] {
        Options {
            profile: Some(&mut profile),
            ..Default::default()
        }
        .execute(source, &Vars::new(), Font::builtin())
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
    let errors = Options {
        limit: 1_000_000,
        profile: Some(&mut profile),
        ..Default::default()
    }
    .execute(fail, &Vars::new(), Font::builtin())
    .unwrap_err();
    assert!(errors[0].msg.contains("Limit"), "{errors:?}");
    assert_eq!(profile.budgets, 1);
}
