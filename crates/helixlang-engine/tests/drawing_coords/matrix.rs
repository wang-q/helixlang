use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn correlations_and_common_scales() {
    for source in [
        r#"[9007199254740992.0,9007199254740993,9007199254740994,9007199254740995] as @x;
        @plot:scale:columns([@x,reverse(@x)],3)==[[0,1,2,3],[3,2,1,0]]
        and abs(last(first(@plot:stat:cor([@x,[4,3,2,1]])))+1)<1e-12"#,
        r#"@plot:stat:cor([[1,2,3],[3,2,1],[1,0,1],[2,2,2]]) as @m;
        abs(item(first(@m),1)+1)<1e-10
        and abs(item(first(@m),2))<1e-10
        and is_null(last(first(@m)))
        and @plot:scale:columns([[1,2,3],[4,4,4]],10)==[[0,5,10],[5,5,5]]"#,
        r#"@plot:scale:columns([[-1e308,0,1e308],[1,1,1]],10)==[[0,5,10],[5,5,5]]
        and @plot:scale:columns([[9007199254740992,9007199254740993],[1,1]],10)==[[0,10],[5,5]]
        and { @plot:stat:cor([[1,2,3],[2,4,6]]) as @m;abs(last(first(@m))-1)<1e-10 }"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@plot:stat:cor([])",
        "@plot:scale:columns([[1,2],[3,4]],0)",
        "@plot:stat:cor([[1],[1]])",
        "@plot:stat:cor([[1,2],[1,2,3]])",
        "@plot:scale:columns([[1,2],[1,null]],1)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn draw_one_point_per_row() {
    let source = r#"@plot:scale:columns([[1,2],[4,1]],30) as [@x,@y];each zip_strict(@x,@y) as @p {draw circle(@p,1);}"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 2);
}
