use helixdraw_ir::font::Font;
use helixexpr::Value;
use helixlang_syntax::{compiler::Frontend, parse::WorkProfile, vars::Vars};
use std::collections::BTreeMap;

#[test]
fn virtual_files_prepare_statements_and_a_result_without_layout() {
    let vars = Vars::new();
    let files = BTreeMap::from([
        (
            "sub/main.hxs".into(),
            "import('../r.hxs') as @r;\ndraw circle([0,0],@r); @r".into(),
        ),
        ("r.hxs".into(), "3".into()),
    ]);
    let mut report = WorkProfile::default();
    let (entry, program) =
        Frontend::new(&vars, Font::builtin(), 1000, Some(&mut report))
            .files("./sub/main.hxs", &files)
            .unwrap();
    assert_eq!(entry, "sub/main.hxs");
    assert_eq!(program.stmts.len(), 1);
    assert_eq!(program.result, Some(Value::Int(3)));
    assert_eq!(report.budgets, 1);
}

#[test]
fn duplicate_paths_fail_before_evaluation() {
    let files =
        BTreeMap::from([("a.hxs".into(), "1".into()), ("./a.hxs".into(), "2".into())]);
    let errors = Frontend::new(&Vars::new(), Font::builtin(), 1000, None)
        .files("a.hxs", &files)
        .err()
        .unwrap();
    assert!(errors[0].diag.msg.contains("Duplicate project files"));
}
