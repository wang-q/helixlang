use helixlang::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn ties_and_sample_order() {
    for source in [
        r#"@plot:stat:ecdf([3,1,1,2])==[[1,0.5],[2,0.75],[3,1]] as @test;
        @plot:stat:qq([3,1,2],p=>@p) as @q;
        @test
        and item(@q,1)==[0.5,2]
        and abs(@plot:stat:normal_quantile(0.975)-1.959964)<0.00001"#,
        r#"@plot:stat:ecdf([3,1.0,1,3])==[[1,0.5],[3,1]] and @plot:stat:qq([4],@plot:stat:normal_quantile)==[[0,4]]
        and @plot:stat:ecdf([2,2,2])==[[2,1]]"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@plot:stat:normal_quantile(0)",
        "@plot:stat:qq([],p=>@p)",
        "@plot:stat:ecdf([])",
        "@plot:stat:qq([1,null],p=>@p)",
        "@plot:stat:normal_quantile(1)",
        "@plot:stat:qq([1,2],p=>null)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn connect_normal_quantiles() {
    let source = r#"draw line(@plot:stat:qq([1,2,3],@plot:stat:normal_quantile));"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 1);
}

#[test]
fn normal_tails_and_plotting_positions() {
    let source = r#"abs(@plot:stat:normal_quantile(0.001)+3.090232306)<1e-7
        and abs(@plot:stat:normal_quantile(0.999)-3.090232306)<1e-7 and @plot:stat:normal_quantile(0.5)==0
        and first(first(@plot:stat:qq(range(0,11),p=>@p)))==0.5/11
        and first(first(@plot:stat:qq(range(0,10),p=>@p)))==0.625/10.25"#;
    assert_eq!(
        execute(&format!("{LIB}{source}")).unwrap().result,
        Some(Value::Bool(true))
    );
}
