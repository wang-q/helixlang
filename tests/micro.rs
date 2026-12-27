use helixlang::{compile, execute};

const IMPORT: &str = r#"import("micro.hxs") as @l;"#;

#[test]
fn positions_and_counts() {
    for case in [
        r#"@l:spark([4,4,4],[0,8],120,16)==[[0,8],[60,8],[120,8]]"#,
        r#"@l:spark([-1,1],[-1,1],50,12)==[[0,0],[50,12]]"#,
    ] {
        let result = execute(&format!("{IMPORT}{case}"))
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, execute("true").unwrap().result, "{case}");
    }
}

#[test]
fn rejects_invalid_inputs() {
    for case in [
        r#"@l:bullet([],0,0,20,5,"warm")"#,
        r#"@l:spark([2],[1,2],1,1)"#,
        r#"@l:spark([1,3],[0,2],1,1)"#,
        r#"@l:bullet([2,1],1,1,100,20,"accent")"#,
        r#"@l:bullet([2],1,3,100,20,"warm")"#,
        r#"@l:bullet([2],-1,1,100,20,"warm")"#,
    ] {
        assert!(execute(&format!("{IMPORT}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draws_example() {
    let source = r#"draw @l:bullet([50,75,100],80,85,200,30,"accent");draw @l:bullet([100],0,0,100,20,"warm");"#;
    let fig = compile(&format!("{IMPORT}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn shared_bounds() {
    let source =
        r#"last(@l:spark([4,3,2],[0,8],160,16))==last(@l:spark([1,2],[0,8],160,16))"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}
