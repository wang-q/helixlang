use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn half_violin_and_all_observations() {
    for case in [
        r#"@plot:layout:raincloud([1,2,2,3],[0,1,2,3,4],1,10,1,3) as @r;
        @r:five==[1,1.75,2,2.25,3] and map(@r:points,p=>last(@p))==[1,2,2,3]
        and count(unique(@r:points))==4 and all(@r:cloud,p=>first(@p)<=0)"#,
        r#"@plot:layout:raincloud([2,2,2],[1,2,3],1,10,1,1) as @r;@r:five==[2,2,2,2,2]"#,
    ] {
        let result =
            execute(&format!("{LIB}{case}")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{case}");
    }
}

#[test]
fn invalid_inputs() {
    for case in [
        "@plot:layout:raincloud([],[-1,1],1,1,1,1)",
        "@plot:layout:raincloud([1,1],[0,1,2],1,2,2,0)",
        "@plot:layout:raincloud([1],[0,1,2],1,-1,2,1)",
    ] {
        assert!(execute(&format!("{LIB}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draw_example() {
    let source = r#"@plot:layout:raincloud([2,3,4],[0,2,4,6],1,40,2,4) as @a;
    draw line(@a:cloud,close=true,fill="accent");"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}
