use helixlang_engine::{compile, execute};

const IMPORT: &str = r#"import("plot.hxs") as @plot;"#;

#[test]
fn positions_and_counts() {
    for case in [
        r#"@plot:layout:sankey(4,[[0,1,3],[0,2,2],[1,3,3],[2,3,2]],200,110,10) as [@nodes,@links];@nodes==[[0,0,100],[100,0,60],[100,70,110],[200,0,100]] and first(@links)==[0,0,100,0,60] and last(@links)==[100,70,200,60,40]"#,
        r#"@plot:layout:chord(2,[[0,1,3],[1,0,1]],4) as [@nodes,@links]; @nodes==[[90,-86],[-90,-266]] and first(@links)==[90,-42,-90,-222]"#,
        r#"@plot:layout:sankey(3,[[2,1,1],[0,2,1]],120,80,0) as [@n,@e];map(@n,p=>first(@p))==[0,120,60]"#,
    ] {
        let result = execute(&format!("{IMPORT}{case}"))
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, execute("true").unwrap().result, "{case}");
    }
}

#[test]
fn rejects_invalid_inputs() {
    for case in [
        r#"@plot:layout:chord(2,[[0,1,1e-30],[0,1,1]],4)"#,
        r#"@plot:layout:sankey(2,[[0,1,1],[0,1,1e-30]],100,100,0)"#,
        r#"@plot:layout:sankey(2,[[0,1,1e308],[0,1,1e308]],1,1,0)"#,
        r#"@plot:layout:sankey(2,[[0,1,1],[1,0,2]],1,1,0)"#,
        r#"@plot:layout:sankey(3,[[0,1,1],[0,2,1]],1,1,1)"#,
        r#"@plot:layout:chord(2,[[0,2,1]],2)"#,
        r#"@plot:layout:chord(2,[[0,1,0]],2)"#,
        r#"@plot:layout:chord(2,[[0,0,1]],2)"#,
        r#"@plot:layout:chord(3,[[0,1,3]],2)"#,
        r#"@plot:layout:chord(2,[[0,1,1]],180)"#,
    ] {
        assert!(execute(&format!("{IMPORT}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draws_example() {
    let source = r#"draw line(@plot:geom:ribbon([0,10,120,35,20]),close=true,fill="accent");draw line(@plot:geom:bridge([90,45,-50,-95],80),close=true,fill="warm");"#;
    let fig = compile(&format!("{IMPORT}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn repeated_links_reserve_distinct_ports() {
    let source = r#"[[0,1,2],[0,1,4],[1,2,6]] as @e;
@plot:layout:sankey(3,@e,240,60,8) as [@n,@b];
@plot:layout:chord(3,@e,8) as [@arcs,@ports];
@b==[[0,0,120,0,20],[0,20,120,20,40],[120,0,240,0,60]]
    and all(zip_strict(@ports,@e),([p,edge])=>{
        @p as [@a,@b,@c,@d];
        @a-@b==@c-@d and @a-@b==last(@edge)*14
    })"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}

#[test]
fn the_vertical_width_is_constant_on_every_sample() {
    let source = r#"@plot:geom:ribbon([5,12,225,95,31]) as @p;
all(zip_strict(slice(@p,0,end=25),reverse(slice(@p,25))),([a,b])=>
    first(@a)==first(@b) and abs(last(@b)-last(@a)-31)<1e-9)"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}
