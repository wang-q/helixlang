use helixlang::{compile, execute, expr::Value};

const LIB: &str = "import('ridges.hxs') as @l;";

#[test]
fn symmetric_density_and_peak_height() {
    for source in [
        r#"@l:curve([-1,1],[-1,0,1],1,10) as @a;last(first(@a))==last(last(@a)) and first(item(@a,1))==0"#,
        r#"@l:curve([0],[-1,0,1],1,2) as @a;
        abs(last(item(@a,1))-0.797884561)<1e-8"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@l:curve([1],[1,1],1,2)",
        "@l:curve([1],[2,1],1,2)",
        "@l:curve([1],[1,2],0,2)",
        "@l:ridge([[1,1],[2,-1]],'warm')",
        "@l:curve([],[1,2],1,2)",
        "@l:curve([1],[1],1,2)",
        "@l:curve([1],[1,2],1,-1)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn fill_and_outline_are_separate() {
    let source = r#"draw @l:ridge(@l:curve([0],[-10,0,10],4,180),'warm');"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 2);
}
