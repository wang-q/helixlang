use helixlang_engine::{Font, Options, Vars, compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn normal_qq_fits_the_web_budget_and_keeps_every_pair() {
    for callback in ["dist:normal_quantile", "@plot:stat:normal_quantile"] {
        let src = format!("{LIB}@plot:stat:qq(reverse(range(0,4000)),{callback})");
        let out = Options {
            limit: 1_000_000,
            ..Default::default()
        }
        .execute(&src, &Vars::new(), Font::builtin())
        .unwrap();
        let Some(Value::List(pairs)) = out.result else {
            panic!("{callback}")
        };
        assert_eq!(pairs.len(), 4000);
        let mut previous = f64::NEG_INFINITY;
        for (i, pair) in pairs.iter().enumerate() {
            let Value::List(row) = pair else {
                panic!("{pair:?}")
            };
            let [Value::Float(q), Value::Int(y)] = &row[..] else {
                panic!("{row:?}")
            };
            assert!(*q > previous && *y == i as i64, "{callback} at {i}");
            previous = *q;
            if i == 0 || i == 3999 {
                assert!(
                    (q.abs() - 3.6622599308877).abs() < 1e-10,
                    "{callback} at {i}"
                );
            }
        }
    }
}

#[test]
fn qq_accepts_a_fixed_df_and_preserves_tail_precision() {
    let src = r#"@plot:stat:qq([3,1,2],p=>dist:t_quantile(@p,4)) as @q;
        abs(first(first(@q))+0.9753483985094544)<1e-10
        and item(@q,1)==[0,2] and abs(first(last(@q))-0.9753483985094544)<1e-10
        and abs(dist:normal_cdf(9,upper_tail=true)/1.1285884059538408e-19-1)<1e-10
        and abs(@plot:stat:normal_quantile(1e-20)+9.262340089798405)<1e-10
        and dist:normal_quantile(0)==-Inf and dist:normal_quantile(1)==Inf"#;
    assert_eq!(
        execute(&format!("{LIB}{src}")).unwrap().result,
        Some(Value::Bool(true))
    );
}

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
