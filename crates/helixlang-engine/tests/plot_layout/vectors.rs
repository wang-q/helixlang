use helixlang_engine::{compile, execute};

const IMPORT: &str = r#"import("plot.hxs") as @plot;"#;

#[test]
fn positions_and_counts() {
    for case in [
        r#"@plot:geom:vector_tip([20,12],[-3,4],2)==[14,20]"#,
        r#"@plot:scale:feathers(65)==[1,1,1] and @plot:scale:feathers(2.5)==[0,0,1] and @plot:scale:feathers(100)==[2,0,0]"#,
    ] {
        let result = execute(&format!("{IMPORT}{case}"))
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, execute("true").unwrap().result, "{case}");
    }
}

#[test]
fn rejects_invalid_inputs() {
    for case in [
        r#"@plot:geom:vector_tip([0,0],[1],1)"#,
        r#"@plot:geom:vector_tip([1,2],[null,1],2)"#,
        r#"@plot:scale:feathers(-1)"#,
        r#"@plot:geom:vector_tip([1,2],[1,2],0)"#,
        r#"@plot:geom:barb(0,20,0,"warm")"#,
    ] {
        assert!(execute(&format!("{IMPORT}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draws_example() {
    let source =
        r#"each [0,5,10,50,65] as @v { draw @plot:geom:barb(90,@v,48,"accent"); }"#;
    let fig = compile(&format!("{IMPORT}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn rounding_and_carry() {
    let source = r#"map([0,2.4,2.5,7.5,47.5,55,115],s=>@plot:scale:feathers(@s))==
    [[0,0,0],[0,0,0],[0,0,1],[0,1,0],[1,0,0],[1,0,1],[2,1,1]]"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}
