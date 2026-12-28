use helixlang::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn paired_differences_and_sample_variance() {
    for case in [
        r#"@plot:stat:agreement([9007199254740993,9007199254740993],[9007199254740992,9007199254740992]) as @r;
        @r:bias==1"#,
        r#"@plot:stat:agreement([3,5,7],[3,4,5]) as @a;
        @a:points==[[3,0],[4.5,1],[6,2]] and @a:bias==1
        and abs(@a:low+0.96)<1e-10 and abs(@a:high-2.96)<1e-10
        and { @plot:stat:agreement([3,4,5],[3,5,7]) as @b; @b:low== -@a:high }"#,
        r#"@plot:stat:agreement([3,4],[1,2]) as @a;@a:low==@a:high and @a:bias==2"#,
    ] {
        let result =
            execute(&format!("{LIB}{case}")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{case}");
    }
}

#[test]
fn invalid_inputs() {
    for case in [
        "@plot:stat:agreement([1],[2])",
        "@plot:stat:agreement([1,2],[1])",
        "@plot:stat:agreement([1,2],[null,1])",
    ] {
        assert!(execute(&format!("{LIB}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draw_example() {
    let source = r#"@plot:stat:agreement([3,5,7],[3,4,5]) as @a; each @a:points as @p {draw circle(@p,1);}"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}
