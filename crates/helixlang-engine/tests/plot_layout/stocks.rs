use helixlang_engine::{compile, execute};

const IMPORT: &str = r#"import("plot.hxs") as @plot;"#;

#[test]
fn positions_and_counts() {
    for case in [
        r#"@plot:scale:prices([3,5,2,4],[1,6],100)==[40,80,20,60]"#,
        r#"@plot:scale:prices([4,4,4,4],[1,6],100)==[60,60,60,60]"#,
    ] {
        let result = execute(&format!("{IMPORT}{case}"))
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, execute("true").unwrap().result, "{case}");
    }
}

#[test]
fn rejects_invalid_inputs() {
    for case in [
        r#"@plot:scale:prices([1,2,0,null],[0,2],10)"#,
        r#"@plot:scale:prices([3,4,1,5],[0,6],80)"#,
        r#"@plot:scale:prices([3,5,4,5],[0,6],80)"#,
        r#"@plot:scale:prices([3,5,2,4],[3,6],80)"#,
        r#"@plot:scale:prices([1,1,1,1],[1,1],80)"#,
    ] {
        assert!(execute(&format!("{IMPORT}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draws_example() {
    let source = r#"each [[3,5,2,4],[4,5,2,3],[3,3,3,3]] as @row { draw @plot:geom:candle(@row,12,"accent"); }"#;
    let fig = compile(&format!("{IMPORT}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn falling_candles_keep_open_and_close_order() {
    let source = r#"@plot:scale:prices([9,10,5,6],[5,10],50)==[40,50,0,10]"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}
