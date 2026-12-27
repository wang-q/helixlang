use helixlang::{compile, execute, expr::Value};

const LIB: &str = "import('signals.hxs') as @l;";

#[test]
fn inclusive_cutoffs_and_label_order() {
    for source in [
        r#"@l:class(-1,0.05,1,0.05)== -1
        and @l:class(1,0.05,1,0.05)==1
        and @l:class(2,0.1,1,0.05)==0
        and @l:labels([99,98,1],0,100,12)==[100,88,1]"#,
        r#"@l:labels([],0,4,1)==[] and @l:labels([9,9,9],0,10,5)==[0,5,10]
        and @l:labels([11,0,2],1,12,4)==[11,1,5]
        and @l:class(0.9,0.001,1,0.05)==0"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@l:labels([1e308,1e308],0,1e308,2)",
        "@l:labels([1,null],0,5,2)",
        "@l:class(-2,0,1,0.01)",
        "@l:score(null)",
        "@l:score(0)",
        "@l:class(1,1.1,2,0.01)",
        "@l:labels([2,3,4],0,5,3)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn place_all_three_labels() {
    let source = r#"each @l:labels([10,11,12],0,40,12) as @y {draw text([1,@y],'A');}"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 3);
}
