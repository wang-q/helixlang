use helixlang::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn direct_local_linear_fit() {
    for case in [
        r#"@plot:stat:loess([1,2,3,4,5,6],[2,4,3,7,8,9],[1,2.5,5],1) as [@a,@b,@c];
        abs(@a-1.989599461602)<1e-9 and abs(@b-3.976158570381)<1e-9
        and abs(@c-7.746732176699)<1e-9"#,
        r#"@plot:stat:loess([3,1,2,4,5],[7,3,5,9,11],[1,3,5],0.8) as @a;
        all(zip_strict(@a,[3,7,11]),([x,y])=>abs(@x-@y)<1e-10)"#,
    ] {
        let result =
            execute(&format!("{LIB}{case}")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{case}");
    }
}

#[test]
fn invalid_inputs() {
    for case in [
        "@plot:stat:loess([0,0,0],[1,2,3],[0],1)",
        "@plot:stat:loess([1,2,3],[1,2,3],[2],1)",
        "@plot:stat:loess([1,2,3],[1,2,3],[1],0.5)",
        "@plot:stat:loess([1,2,3],[1,2,3],[1],1.2)",
        "@plot:stat:loess([1,2,3],[1,2],[1],1)",
    ] {
        assert!(execute(&format!("{LIB}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draw_example() {
    let source = r#"[1,2,3,4] as @x;
    draw line(zip_strict(@x,@plot:stat:loess(@x,[1,4,2,5],@x,1)));"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}
