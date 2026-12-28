use helixlang::{compile, execute};

const IMPORT: &str = r#"import("plot.hxs") as @plot;"#;

#[test]
fn positions_and_counts() {
    for case in [
        r#"@plot:stat:contour_grid([[0,1],[0,1]],20,10) as @m;@plot:stat:isolines(@m,0.5) as @ls; count(@ls)==2 and all(@ls,s=>all(@s,p=>first(@p)==10))"#,
        r#"@plot:stat:contour_grid([[1,1],[1,1]],1,1) as @m;count(@plot:stat:isolines(@m,1))==0 and count(@plot:stat:isoband(@m,0,1))==0 and count(@plot:stat:isoband(@m,1,2))==2"#,
        r#"count(@plot:stat:isolines(@plot:stat:contour_grid([[1,0],[0,1]],1,1),0.5))==2"#,
        r#"count(@plot:stat:isolines(@plot:stat:contour_grid([[0,0],[0,1]],1,1),1))==0"#,
    ] {
        let result = execute(&format!("{IMPORT}{case}"))
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, execute("true").unwrap().result, "{case}");
    }
}

#[test]
fn rejects_invalid_inputs() {
    for case in [
        r#"@plot:stat:contour_grid([[1,2],[3,null]],1,1)"#,
        r#"@plot:stat:contour_grid([[1,2,3],[1,2,3]],1e308,1)"#,
        r#"@plot:stat:isolines([],null)"#,
        r#"@plot:stat:contour_grid([[1,2],[3]],1,1)"#,
        r#"@plot:stat:contour_grid([[1],[2]],1,1)"#,
        r#"@plot:stat:contour_grid([[1,2],[3,4]],0,1)"#,
        r#"@plot:stat:isoband([],2,1)"#,
    ] {
        assert!(execute(&format!("{IMPORT}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draws_example() {
    let source = r#"@plot:stat:contour_grid([[0,1,2],[1,2,3]],30,30) as @m; each @plot:stat:isoband(@m,0.5,2) as @p {draw line(@p,close=true,fill="warm");}"#;
    let fig = compile(&format!("{IMPORT}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn a_shared_level_edge_is_emitted_once() {
    let source =
        r#"count(@plot:stat:isolines(@plot:stat:contour_grid([[1,0],[0,1]],1,1),1))==1"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}

#[test]
fn bands_partition_all_three_level_cells_and_plateaus() {
    let source = r#"(poly=>{
    sum(map(window(concat(@poly,[first(@poly)]),2),([a,b])=>
        first(@a)*last(@b)-first(@b)*last(@a)))/2
}) as @area;
all(range(0,81),i=>{
    map([1,3,9,27],k=>floor(@i/@k)%3) as [@a,@b,@c,@d];
    @plot:stat:contour_grid([[@a,@b],[@c,@d]],3,4) as @m;
    flat_map(window([0,0.5,1,1.5,2,3],2),([lo,hi])=>@plot:stat:isoband(@m,@lo,@hi)) as @parts;
    map(@parts,p=>@area(@p)) as @areas;
    all(@areas,x=>@x>0) and abs(sum(@areas)-12)<1e-8
})"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}

#[test]
fn extreme_readings_interpolate_once_per_edge() {
    let source = r#"@plot:stat:contour_grid([[-1e308,1e308],[-1e308,1e308]],2,2) as @m;
all(@plot:stat:isolines(@m,0),s=>all(@s,p=>first(@p)==1))"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}

#[test]
fn contour_work_limit_matches_the_profile() {
    use helixlang::{Font, Vars, WorkOptions, WorkProfile};
    let small = include_str!("../docs/maintenance/large-data-graphics.md")
        .split_once("### 区间裁剪\n")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let large = small.replace("49 as @n", "65 as @n");
    let vars = Vars::new();
    let font = Font::builtin();
    let mut profile = WorkProfile::default();
    let mut run = |src: &str, limit: u64| {
        let out = WorkOptions {
            limit: usize::try_from(limit).unwrap(),
            profile: Some(&mut profile),
        }
        .execute(src, &vars, font);
        assert_eq!(profile.budgets, 1);
        (out, profile.charged)
    };

    let (result, base) = run(small, 1_000_000);
    assert_eq!(
        result.unwrap().result,
        Some(helixlang::expr::Value::Int(2448))
    );
    // Both grids pay the same library initialization cost. Pin the additional
    // work of the larger grid and check both sides of the single-unit boundary.
    let exact = base + 623_920;
    let expected = Some(helixlang::expr::Value::Int(4288));
    assert_eq!(execute(&large).unwrap().result, expected);
    let (result, charged) = run(&large, exact);
    assert_eq!(result.unwrap().result, expected);
    assert_eq!(charged, exact);
    let (result, charged) = run(&large, exact - 1);
    let err = result.unwrap_err();
    assert!(err[0].msg.contains("work budget exhausted"), "{err:?}");
    assert_eq!(charged, exact - 1);
}
