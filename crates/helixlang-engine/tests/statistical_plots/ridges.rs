use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn symmetric_density_and_peak_height() {
    for source in [
        r#"@plot:stat:ridge_curve([-1,1],[-1,0,1],1,10) as @a;last(first(@a))==last(last(@a)) and first(item(@a,1))==0"#,
        r#"@plot:stat:ridge_curve([0],[-1,0,1],1,2) as @a;
        abs(last(item(@a,1))-0.797884561)<1e-8"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@plot:stat:ridge_curve([1],[1,1],1,2)",
        "@plot:stat:ridge_curve([1],[2,1],1,2)",
        "@plot:stat:ridge_curve([1],[1,2],0,2)",
        "@plot:geom:ridge([[1,1],[2,-1]],'warm')",
        "@plot:stat:ridge_curve([],[1,2],1,2)",
        "@plot:stat:ridge_curve([1],[1],1,2)",
        "@plot:stat:ridge_curve([1],[1,2],1,-1)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn fill_and_outline_are_separate() {
    let source =
        r#"draw @plot:geom:ridge(@plot:stat:ridge_curve([0],[-10,0,10],4,180),'warm');"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 2);
}
