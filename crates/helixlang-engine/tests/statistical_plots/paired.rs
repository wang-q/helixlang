use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn linear_positions_and_ties() {
    for source in [
        r#"@plot:scale:interval([-3,-1,4],[-3,4],70,false)==[0,20,70]"#,
        r#"@plot:scale:interval([0,2,2],[0,2],10,false)==[0,10,10]"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@plot:geom:pair(2,null,'warm','accent')",
        "@plot:geom:stem(0,null,'warm')",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn equal_endpoints_and_negative_change() {
    let source = r#"draw @plot:geom:pair(3,3,'warm','accent');draw @plot:geom:stem(1,-8,'warm');"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 4);
}
