use helixlang_engine::{compile, execute};

const IMPORT: &str = r#"import("plot.hxs") as @plot;"#;

#[test]
fn positions_and_counts() {
    for case in [
        r#"@plot:stat:regions([[1,1,2,3],[2,3,4],[3,5]]) as @r; sum(map(@r,p=>last(@p)))==5 and contains(@r,[[0,1,2],1]) and contains(@r,[[0,1],1])"#,
        r#"@plot:stat:regions([[1,"1"],[1.0]])==[[[0,1],1],[[0],1]]"#,
        r#"@plot:stat:regions([[],[]])==[] and @plot:stat:regions([[1,1],[1]])==[[[0,1],1]]"#,
    ] {
        let result = execute(&format!("{IMPORT}{case}"))
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, execute("true").unwrap().result, "{case}");
    }
}

#[test]
fn rejects_invalid_inputs() {
    for case in [
        r#"@plot:stat:regions([[null],[1]])"#,
        r#"@plot:stat:regions([])"#,
        r#"@plot:stat:regions([[1]])"#,
        r#"@plot:stat:regions([[1],2])"#,
    ] {
        assert!(execute(&format!("{IMPORT}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draws_example() {
    let source = r#"@plot:stat:regions([[1,2],[2,3]]) as @regions;
draw circle([0,0],20,name="a");
draw circle([20,0],20,name="b");
draw boolean("intersection","a","b",fill="accent");
draw text([10,0],str(last(item(@regions,1))),anchor="center");"#;
    let fig = compile(&format!("{IMPORT}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn multi_digit_indices_are_unambiguous() {
    let source = r#"map(range(0,24),i=>if(@i==1 or @i==23,["x"],if(@i==12 or @i==3,["y"],[]))) as @groups;
@plot:stat:regions(@groups)==[[[1,23],1],[[3,12],1]]"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}

#[test]
fn membership_is_grouped_once_even_for_large_overlapping_lists() {
    let source = r#"@plot:stat:regions([range(0,2000),range(1000,4000),range(2000,6000)])==
        [[[0],1000],[[0,1],1000],[[1,2],2000],[[2],2000]]"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}
