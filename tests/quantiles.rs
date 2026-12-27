use helixlang::{compile, execute, expr::Value};

const LIB: &str = "import('quantiles.hxs') as @l;";

#[test]
fn ties_and_sample_order() {
    for source in [
        r#"@l:ecdf([3,1,1,2])==[[1,0.5],[2,0.75],[3,1]] as @test;
        @l:qq([3,1,2],p=>@p) as @q;
        @test
        and item(@q,1)==[0.5,2]
        and abs(@l:normal(0.975)-1.959964)<0.00001"#,
        r#"@l:ecdf([3,1.0,1,3])==[[1,0.5],[3,1]] and @l:qq([4],@l:normal)==[[0,4]]
        and @l:ecdf([2,2,2])==[[2,1]]"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@l:normal(0)",
        "@l:qq([],p=>@p)",
        "@l:ecdf([])",
        "@l:qq([1,null],p=>@p)",
        "@l:normal(1)",
        "@l:qq([1,2],p=>null)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn connect_normal_quantiles() {
    let source = r#"draw line(@l:qq([1,2,3],@l:normal));"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 1);
}

#[test]
fn normal_tails_and_plotting_positions() {
    let source = r#"abs(@l:normal(0.001)+3.090232306)<1e-7
        and abs(@l:normal(0.999)-3.090232306)<1e-7 and @l:normal(0.5)==0
        and first(first(@l:qq(range(0,11),p=>@p)))==0.5/11
        and first(first(@l:qq(range(0,10),p=>@p)))==0.625/10.25"#;
    assert_eq!(
        execute(&format!("{LIB}{source}")).unwrap().result,
        Some(Value::Bool(true))
    );
}
