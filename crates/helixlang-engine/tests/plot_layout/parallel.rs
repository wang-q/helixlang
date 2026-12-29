use helixlang_engine::{compile, execute};

const IMPORT: &str = r#"import("plot.hxs") as @plot;"#;

#[test]
fn positions_and_counts() {
    for case in [
        r#"@plot:coord:parallel([1,20,5],[[0,2],[20,10],[0,10]],40,100)==[[0,50],[40,0],[80,50]]"#,
        r#"@plot:coord:parallel([1,null,0],[[0,2],[20,10],[0,10]],40,100)==[[0,50],null,[80,0]]"#,
    ] {
        let result = execute(&format!("{IMPORT}{case}"))
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, execute("true").unwrap().result, "{case}");
    }
}

#[test]
fn rejects_invalid_inputs() {
    for case in [
        r#"@plot:coord:parallel([1,2,3],[[0,1],[0,2],[0,3]],1e308,10)"#,
        r#"@plot:coord:parallel([1],[[0,2]],1,1)"#,
        r#"@plot:coord:parallel([1,2],[[1,1],[0,2]],1,1)"#,
        r#"@plot:coord:parallel([1,3],[[0,1],[0,2]],1,1)"#,
        r#"@plot:coord:parallel([1,2],[[0,2]],1,1)"#,
    ] {
        assert!(execute(&format!("{IMPORT}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draws_example() {
    let source =
        r#"draw line(@plot:coord:parallel([1,3,2],[[0,2],[0,4],[0,4]],60,100));"#;
    let fig = compile(&format!("{IMPORT}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn swapping_axis_and_value_together_preserves_height() {
    let source = r#"@plot:coord:parallel([1,5,0],[[0,4],[10,0],[-1e308,1e308]],15,200) as @p;
@p==[[0,50],[15,100],[30,100]]"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}
