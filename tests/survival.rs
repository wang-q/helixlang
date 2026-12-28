use helixlang::{compile, execute, expr::Value};

const LIB: &str = "import('survival.hxs') as @s;";

#[test]
fn censoring_ties_and_log_log_intervals() {
    for case in [
        r#"@s:steps(@s:km([[0,1],[1,0]]))==[[0,1],[0,0.5],[1,0.5]]"#,
        r#"@s:km([[4,1],[1,0],[3,0],[1,1],[2,1]]) as @rows;
        @rows as [@a,@b,@c,@d];
        [@a:risk,@a:events,@a:censored,@a:survival]==[5,1,1,0.8]
        and abs(@a:low-0.2038092632676)<1e-9 and abs(@b:high-0.8630711827388)<1e-9
        and @c:survival==@b:survival and @d:survival==0 and is_null(@d:low)
        and @s:risk(@rows,[0,1,1.5,3,4,5])==[5,5,3,2,1,0]"#,
        r#"@s:km([[0,0],[2,0]]) as @a;all(@a,r=>@r:survival==1 and @r:low==1)"#,
        r#"@s:km([[0,1],[0,1]]) as [@a];@a:survival==0 and @a:events==2"#,
    ] {
        let result =
            execute(&format!("{LIB}{case}")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{case}");
    }
}

#[test]
fn invalid_inputs() {
    for case in [
        "@s:km([])",
        "@s:km([[1,2]])",
        "@s:km([[-1,0]])",
        "@s:km([[1,null]])",
        "@s:risk(@s:km([[1,1]]),[2,1])",
        "@s:risk([[['time',1],['risk',null]]],[1])",
        "@s:risk([[['time',1],['risk',-1]]],[1])",
        "@s:risk([[['time',null],['risk',1]]],[1])",
    ] {
        assert!(execute(&format!("{LIB}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draw_example() {
    let source = r#"@s:km([[1,1],[2,0],[3,1]]) as @a;
    draw line(@s:steps(@a));"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn dense_risk_tables_fit_the_browser_budget_and_include_ties() {
    use helixlang::{Font, Vars, WorkOptions};
    let src = format!(
        "{LIB}
        range(0,1024) as @times;
        @s:km(map(@times,t=>[@t,@t%2])) as @rows;
        @s:risk(@rows,@times)==reverse(range(1,1025))
        and @s:risk(@rows,[0,0.5,1022.9,1023,1024])==[1024,1023,1,1,0]
        and @s:risk(@rows,[])==[]"
    );
    let result = WorkOptions {
        limit: 1_000_000,
        profile: None,
    }
    .execute(&src, &Vars::new(), Font::builtin())
    .unwrap();
    assert_eq!(result.result, Some(Value::Bool(true)));
}
