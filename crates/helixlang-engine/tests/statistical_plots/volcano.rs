use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn inclusive_cutoffs_and_label_order() {
    for source in [
        r#"@plot:data:effect_class(-1,0.05,1,0.05)== -1
        and @plot:data:effect_class(1,0.05,1,0.05)==1
        and @plot:data:effect_class(2,0.1,1,0.05)==0
        and @plot:position:labels([99,98,1],0,100,12)==[100,88,1]"#,
        r#"@plot:position:labels([],0,4,1)==[] and @plot:position:labels([9,9,9],0,10,5)==[0,5,10]
        and @plot:position:labels([11,0,2],1,12,4)==[11,1,5]
        and @plot:data:effect_class(0.9,0.001,1,0.05)==0"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@plot:position:labels([1e308,1e308],0,1e308,2)",
        "@plot:position:labels([1,null],0,5,2)",
        "@plot:data:effect_class(-2,0,1,0.01)",
        "@plot:data:p_score(null)",
        "@plot:data:p_score(0)",
        "@plot:data:effect_class(1,1.1,2,0.01)",
        "@plot:position:labels([2,3,4],0,5,3)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn place_all_three_labels() {
    let source = r#"each @plot:position:labels([10,11,12],0,40,12) as @y {draw text([1,@y],'A');}"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 3);
}
