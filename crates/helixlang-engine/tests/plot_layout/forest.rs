use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn logarithmic_positions_and_extreme_ranges() {
    for source in [
        r#"@plot:scale:interval([0.5,1,2],[0.25,4],80,true) as [@a,@b,@c];
        abs(@a-20)<1e-8
        and abs(@b-40)<1e-8
        and abs(@c-60)<1e-8"#,
        r#"@plot:scale:interval([-1e308,0,1e308],[-1e308,1e308],10,false)==[0,5,10]"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@plot:scale:interval([1,1,1],[1,1],10,false)",
        "@plot:geom:interval([2,1,3],'warm')",
        "@plot:scale:interval([0,1,2],[0,2],80,true)",
        "@plot:scale:interval([2,1,3],[0,4],80,false)",
        "@plot:scale:interval([1,1,3],[0,2],80,false)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn degenerate_interval_draws_only_the_estimate() {
    let source = r#"draw @plot:geom:interval([2,2,2],'warm');"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(matches!(
        fig.items.as_slice(),
        [helixlang_engine::Item::Circle { .. }]
    ));
}
