use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn leverage_residuals_and_cook_distance() {
    for case in [
        r#"last(@plot:stat:diagnostics(@plot:stat:linear([1,1,8],[1,3,7]))) as @r;
        @r:hat==1 and is_null(@r:standard) and is_null(@r:cook)"#,
        r#"@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]) as @m;
        @plot:stat:diagnostics(@m) as @d;item(@d,2) as @p;
        abs(sum(map(@d,v=>@v:hat))-2)<1e-10 and abs(sum(map(@d,v=>@v:residual)))<1e-10
        and abs(@p:standard+1.878500404549)<1e-9 and abs(@p:cook-0.38980530016225)<1e-10"#,
        r#"all(@plot:stat:diagnostics(@plot:stat:linear([1,2,3],[1,2,3])),r=>is_null(@r:standard) and is_null(@r:cook))"#,
        r#"last(@plot:stat:diagnostics(@plot:stat:linear([0,0,1],[1,3,4]))) as @p;is_null(@p:cook)"#,
    ] {
        let result =
            execute(&format!("{LIB}{case}")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{case}");
    }
}

#[test]
fn invalid_inputs() {
    for case in [
        "@plot:stat:diagnostics(null)",
        "@plot:stat:diagnostics(@plot:stat:linear([0,1,2],[null,1,2]))",
    ] {
        assert!(execute(&format!("{LIB}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draw_example() {
    let source = r#"each @plot:stat:diagnostics(@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9])) as @p {draw circle([@p:fit,@p:residual],1);}"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}
