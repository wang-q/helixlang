use helixlang_engine::{compile, execute};

const IMPORT: &str = r#"import("plot.hxs") as @plot;"#;

#[test]
fn positions_and_counts() {
    for case in [
        r#"@plot:geom:spark([4,4,4],[0,8],120,16)==[[0,8],[60,8],[120,8]]"#,
        r#"@plot:geom:spark([-1,1],[-1,1],50,12)==[[0,0],[50,12]]"#,
    ] {
        let result = execute(&format!("{IMPORT}{case}"))
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, execute("true").unwrap().result, "{case}");
    }
}

#[test]
fn rejects_invalid_inputs() {
    for case in [
        r#"@plot:geom:bullet([],0,0,20,5,"warm")"#,
        r#"@plot:geom:spark([2],[1,2],1,1)"#,
        r#"@plot:geom:spark([1,3],[0,2],1,1)"#,
        r#"@plot:geom:bullet([2,1],1,1,100,20,"accent")"#,
        r#"@plot:geom:bullet([2],1,3,100,20,"warm")"#,
        r#"@plot:geom:bullet([2],-1,1,100,20,"warm")"#,
    ] {
        assert!(execute(&format!("{IMPORT}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draws_example() {
    let source = r#"draw @plot:geom:bullet([50,75,100],80,85,200,30,"accent");draw @plot:geom:bullet([100],0,0,100,20,"warm");"#;
    let fig = compile(&format!("{IMPORT}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn shared_bounds() {
    let source = r#"last(@plot:geom:spark([4,3,2],[0,8],160,16))==last(@plot:geom:spark([1,2],[0,8],160,16))"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}
