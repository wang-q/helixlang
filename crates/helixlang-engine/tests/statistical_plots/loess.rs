use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn direct_local_linear_fit() {
    for case in [
        r#"all([1e-200,1e200],s=>{
            [0,@s,2*@s,3*@s] as @x;
            abs(first(@plot:stat:loess(@x,[1,3,5,7],[@s],1))-3)<1e-12
        })"#,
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

#[test]
fn offsets_can_be_in_the_query_or_in_the_sample() {
    for case in [
        r#"[9007199254740992.0,9007199254740994.0,9007199254740996.0,9007199254740998.0] as @x;
        abs(first(@plot:stat:loess(@x,[0,2,4,6],[9007199254740993],1))-1)<1e-12"#,
        r#"[9007199254740993,9007199254740994,9007199254740995,9007199254740996] as @x;
        abs(first(@plot:stat:loess(@x,[1,2,3,4],[9007199254740992.0],1)))<1e-12"#,
        r#"[9007199254740992.0,9007199254740993,9007199254740994,9007199254740995] as @y;
        @plot:stat:loess([0,1,2,3],@y,[0,2],1)==[9007199254740992,9007199254740994]"#,
    ] {
        assert_eq!(
            execute(&format!("{LIB}{case}")).unwrap().result,
            Some(Value::Bool(true)),
            "{case}"
        );
    }
}
