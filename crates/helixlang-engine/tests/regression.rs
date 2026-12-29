use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn compare_with_predict_lm() {
    for case in [
        r#"all([0,1e8,1e9,1e12],origin=>{
            map(range(0,4),i=>@origin+@i) as @x;
            @plot:stat:linear(@x,[1,3,5,7]) as @m;
            @m:slope==2 and @m:intercept==1-2*@origin
            and map(@plot:stat:linear_bands(@m,@x,2),r=>@r:fit)==[1,3,5,7]
        })"#,
        r#"all([1e-200,1e200],s=>{
            @plot:stat:linear([-1,0,1],[@s,-2*@s,@s]) as @m;
            @m:slope==0 and abs(@m:sigma/@s-sqrt(6))<1e-12
        })"#,
        r#"@plot:stat:linear([1000000000000000,1000000000000001,1000000000000003],[0,1,3]) as @m;
        abs(@m:slope-1)<1e-12 and @m:sigma<1e-12"#,
        r#"@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]) as @m;
        @plot:stat:linear_bands(@m,[1,3.5],dist:t_quantile(0.975,@m:n-2)) as [@a,@b];
        abs(@m:slope-1.457142857143)<1e-10 and abs(@m:intercept-0.4)<1e-10
        and abs(@a:low+0.236649270254)<1e-10 and abs(@a:upper-5.428326708828)<1e-10
        and @b:fit==5.5 and abs(@b:high-6.681058044706)<1e-10
        and abs(@b:lower-2.375214129775)<1e-10"#,
        r#"map([6,10],n=>{
            @plot:stat:linear(range(0,@n),map(range(0,@n),i=>@i%2)) as @m;
            dist:t_quantile(0.975,@m:n-2)
        }) as [@a,@b];
        abs(@a-2.7764451051977934)<1e-10 and abs(@b-2.3060041352041658)<1e-10"#,
        r#"@plot:stat:linear([0,1,2],[5,5,5]) as @m;
        first(@plot:stat:linear_bands(@m,[0],2)) as @b;@b:lower==5 and @b:upper==5"#,
        r#"@plot:stat:linear([10000000001,10000000002,10000000003],[1,3,5]) as @m;@m:slope==2"#,
    ] {
        let result =
            execute(&format!("{LIB}{case}")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{case}");
    }
}

#[test]
fn invalid_inputs() {
    for case in [
        "@plot:stat:linear([1,1,1],[1,2,3])",
        "@plot:stat:linear([1,2],[1,2])",
        "@plot:stat:linear([1,2,3],[2,3])",
        "@plot:stat:linear([1,2,3],[1,null,3])",
        "@plot:stat:linear_bands(@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]),[1,2],0)",
        "@plot:stat:linear_bands(@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]),[2,1],2)",
    ] {
        assert!(execute(&format!("{LIB}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draw_example() {
    let source = r#"@plot:stat:linear([1,2,3,4,5,6],[2,4,3,7,8,9]) as @m;
    draw line(map(@plot:stat:linear_bands(@m,[1,2,3],2),b=>[@b:x,@b:fit]));"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn mixed_integer_offsets_are_independent_of_the_first_pair() {
    let mut orders = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                if a != b && a != c && b != c {
                    orders.push([a, b, c, 6 - a - b - c]);
                }
            }
        }
    }
    assert_eq!(orders.len(), 24);
    let cases = r#"[1,3,5,7] as @values;
    all(@orders,order=>{
        map(@order,i=>item(@grid,@i)) as @x;
        map(@order,i=>item(@values,@i)) as @y;
        @plot:stat:linear(@x,@y) as @m;
        @plot:stat:linear_bands(@m,@grid,2) as @bands;
        @plot:stat:diagnostics(@m) as @stats;
        @plot:stat:loess(@x,@y,@grid,1) as @local;
        @m:slope==2 and @m:sigma==0
        and map(@stats,r=>@r:fit)==@y
        and all(@stats,r=>@r:residual==0 and is_null(@r:standard))
        and map(@bands,r=>@r:fit)==@values
        and all(@bands,r=>@r:low==@r:upper and @r:lower==@r:high)
        and abs(last(first(@plot:stat:cor([@x,@y])))-1)<1e-12
        and all(zip_strict(@local,@values),([a,b])=>abs(@a-@b)<1e-12)
    })"#;
    for grid in [
        "[9007199254740992.0,9007199254740993,9007199254740994,9007199254740995]",
        "[-9007199254740995,-9007199254740994,-9007199254740993,-9007199254740992.0]",
    ] {
        let src = format!("{LIB}{grid} as @grid; {orders:?} as @orders; {cases}");
        assert_eq!(
            execute(&src).unwrap().result,
            Some(Value::Bool(true)),
            "{grid}"
        );
    }
}

#[test]
fn residuals_use_the_local_response_even_when_the_fit_rounds() {
    let src = r#"[9007199254740992.0,9007199254740993,9007199254740994,9007199254740995] as @y;
    @plot:stat:linear([0,1,2,3],@y) as @m;
    @m:slope==1 and @m:sigma==0 and all(@plot:stat:diagnostics(@m),r=>@r:residual==0)"#;
    assert_eq!(
        execute(&format!("{LIB}{src}")).unwrap().result,
        Some(Value::Bool(true))
    );
}
