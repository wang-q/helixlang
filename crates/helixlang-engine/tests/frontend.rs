use helixlang_engine::{Font, Options, Vars, WorkProfile};
use std::collections::BTreeMap;

#[test]
fn rejected_inputs_clear_the_previous_work_report() {
    let vars = Vars::new();
    let mut profile = WorkProfile::default();
    for row in [true, false] {
        Options {
            profile: Some(&mut profile),
            ..Options::default()
        }
        .execute("abs(1)", &vars, Font::builtin())
        .unwrap();
        assert!(profile.charged > 0);
        let options = Options {
            profile: Some(&mut profile),
            ..Options::default()
        };
        if row {
            options
                .execute_with_row("1", &vars, &["a"], &[])
                .unwrap_err();
        } else {
            options
                .compile_files("missing.hxs", &BTreeMap::new(), &vars, Font::builtin())
                .unwrap_err();
        }
        assert_eq!((profile.budgets, profile.charged), (0, 0));
        assert!(profile.sites.is_empty());
    }
}

#[test]
fn layout_errors_use_the_normalized_entry() {
    let files = BTreeMap::from([(
        "sub/main.hxs".into(),
        "1 as @a;\ndraw circle(anchor('unknown','east'),2);".into(),
    )]);
    let errors = Options::default()
        .compile_files("./sub/./main.hxs", &files, &Vars::new(), Font::builtin())
        .unwrap_err();
    assert_eq!(errors[0].file, "sub/main.hxs");
    assert_eq!(errors[0].diag.line, 2);
    assert!(errors[0].diag.msg.contains("unknown"));
}
