use helixlang::{compile, execute, expr::Value};

const LIB: &str = "import('matrix.hxs') as @l;";

#[test]
fn correlations_and_common_scales() {
    for source in [
        r#"@l:cor([[1,2,3],[3,2,1],[1,0,1],[2,2,2]]) as @m;
        abs(item(first(@m),1)+1)<1e-10
        and abs(item(first(@m),2))<1e-10
        and is_null(last(first(@m)))
        and @l:scale([[1,2,3],[4,4,4]],10)==[[0,5,10],[5,5,5]]"#,
        r#"@l:scale([[-1e308,0,1e308],[1,1,1]],10)==[[0,5,10],[5,5,5]]
        and @l:scale([[9007199254740992,9007199254740993],[1,1]],10)==[[0,10],[5,5]]
        and { @l:cor([[1,2,3],[2,4,6]]) as @m;abs(last(first(@m))-1)<1e-10 }"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@l:cor([])",
        "@l:scale([[1,2],[3,4]],0)",
        "@l:cor([[1],[1]])",
        "@l:cor([[1,2],[1,2,3]])",
        "@l:scale([[1,2],[1,null]],1)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn draw_one_point_per_row() {
    let source = r#"@l:scale([[1,2],[4,1]],30) as [@x,@y];each zip_strict(@x,@y) as @p {draw circle(@p,1);}"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 2);
}
