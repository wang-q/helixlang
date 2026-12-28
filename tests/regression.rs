use helixlang::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn compare_with_predict_lm() {
    for case in [
        r#"@plot:stat:linear([1000000000000000,1000000000000001,1000000000000003],[0,1,3]) as @m;
        abs(@m:slope-1)<1e-12 and @m:sigma<1e-12"#,
        r#"@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]) as @m;
        @plot:stat:linear_bands(@m,[1,3.5],2.7764451051978) as [@a,@b];
        abs(@m:slope-1.457142857143)<1e-10 and abs(@m:intercept-0.4)<1e-10
        and abs(@a:low+0.236649270254)<1e-10 and abs(@a:upper-5.428326708828)<1e-10
        and @b:fit==5.5 and abs(@b:high-6.681058044706)<1e-10
        and abs(@b:lower-2.375214129775)<1e-10"#,
        r#"@plot:stat:linear([0,1,2],[5,5,5]) as @m;
        first(@plot:stat:linear_bands(@m,[0],2)) as @b;@b:lower==5 and @b:upper==5"#,
        r#"@plot:stat:linear([10000000001,10000000002,10000000003],[1,3,5]) as @m;@m:slope==2"#,
    ] {
        let result =
            execute(&format!("{LIB}{case}")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{case}");
    }
}

#[test]
fn invalid_inputs() {
    for case in [
        "@plot:stat:linear([1,1,1],[1,2,3])",
        "@plot:stat:linear([1,2],[1,2])",
        "@plot:stat:linear([1,2,3],[2,3])",
        "@plot:stat:linear([1,2,3],[1,null,3])",
        "@plot:stat:linear_bands(@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]),[1,2],0)",
        "@plot:stat:linear_bands(@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]),[2,1],2)",
    ] {
        assert!(execute(&format!("{LIB}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draw_example() {
    let source = r#"@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]) as @m;
    draw line(map(@plot:stat:linear_bands(@m,[1,2,3],2),b=>[@b:x,@b:fit]));"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}
