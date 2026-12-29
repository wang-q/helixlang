use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn censoring_ties_and_log_log_intervals() {
    for case in [
        r#"@plot:geom:survival_steps(@plot:stat:km([[0,1],[1,0]]))==[[0,1],[0,0.5],[1,0.5]]"#,
        r#"@plot:stat:km([[4,1],[1,0],[3,0],[1,1],[2,1]]) as @rows;
        @rows as [@a,@b,@c,@d];
        [@a:risk,@a:events,@a:censored,@a:survival]==[5,1,1,0.8]
        and abs(@a:low-0.2038092632676)<1e-9 and abs(@b:high-0.8630711827388)<1e-9
        and @c:survival==@b:survival and @d:survival==0 and is_null(@d:low)
        and @plot:stat:risk(@rows,[0,1,1.5,3,4,5])==[5,5,3,2,1,0]"#,
        r#"@plot:stat:km([[0,0],[2,0]]) as @a;all(@a,r=>@r:survival==1 and @r:low==1)"#,
        r#"@plot:stat:km([[0,1],[0,1]]) as [@a];@a:survival==0 and @a:events==2"#,
    ] {
        let result =
            execute(&format!("{LIB}{case}")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{case}");
    }
}

#[test]
fn invalid_inputs() {
    for case in [
        "@plot:stat:km([])",
        "@plot:stat:km([[1,2]])",
        "@plot:stat:km([[-1,0]])",
        "@plot:stat:km([[1,null]])",
        "@plot:stat:risk(@plot:stat:km([[1,1]]),[2,1])",
        "@plot:stat:risk([[['time',1],['risk',null]]],[1])",
        "@plot:stat:risk([[['time',1],['risk',-1]]],[1])",
        "@plot:stat:risk([[['time',null],['risk',1]]],[1])",
    ] {
        assert!(execute(&format!("{LIB}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draw_example() {
    let source = r#"@plot:stat:km([[1,1],[2,0],[3,1]]) as @a;
    draw line(@plot:geom:survival_steps(@a));"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn dense_risk_tables_fit_the_browser_budget_and_include_ties() {
    use helixlang_engine::{Font, Options, Vars};
    let src = format!(
        "{LIB}
        range(0,1024) as @times;
        @plot:stat:km(map(@times,t=>[@t,@t%2])) as @rows;
        @plot:stat:risk(@rows,@times)==reverse(range(1,1025))
        and @plot:stat:risk(@rows,[0,0.5,1022.9,1023,1024])==[1024,1023,1,1,0]
        and @plot:stat:risk(@rows,[])==[]"
    );
    let result = Options {
        limit: 1_000_000,
        ..Default::default()
    }
    .execute(&src, &Vars::new(), Font::builtin())
    .unwrap();
    assert_eq!(result.result, Some(Value::Bool(true)));
}
