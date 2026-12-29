use helixlang_engine::{compile, execute};

const IMPORT: &str = r#"import("plot.hxs") as @plot;"#;

#[test]
fn positions_and_counts() {
    for case in [
        r#"@plot:layout:stage_bands([10,5,0],100,30)==[[[-50,0],[50,0],[25,-30],[-25,-30]],[[-25,-30],[25,-30],[0,-60],[0,-60]]]"#,
        r#"@plot:stat:stage_rates([40,20,0,0])==[0.5,0,null]"#,
    ] {
        let result = execute(&format!("{IMPORT}{case}"))
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, execute("true").unwrap().result, "{case}");
    }
}

#[test]
fn rejects_invalid_inputs() {
    for case in [
        r#"@plot:layout:stage_bands([1,2,3],1,1e308)"#,
        r#"@plot:stat:stage_rates([1e-300,1e300])"#,
        r#"@plot:layout:stage_bands([1],1,1)"#,
        r#"@plot:layout:stage_bands([0,0],20,10)"#,
        r#"@plot:stat:stage_rates([1,-1])"#,
        r#"@plot:layout:stage_bands([1,2],1,0)"#,
    ] {
        assert!(execute(&format!("{IMPORT}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draws_example() {
    let source = r#"draw line(first(@plot:layout:stage_bands([40,20],160,45)),close=true,fill="accent");"#;
    let fig = compile(&format!("{IMPORT}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn zero_and_recovery() {
    let source = r#"@plot:stat:stage_rates([1,0,1,2])==[0,null,2]"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}
