use helixlang::{compile, execute};

const IMPORT: &str = r#"import("contours.hxs") as @l;"#;

#[test]
fn positions_and_counts() {
    for case in [
        r#"@l:grid([[0,1],[0,1]],20,10) as @m;@l:isolines(@m,0.5) as @ls; count(@ls)==2 and all(@ls,s=>all(@s,p=>first(@p)==10))"#,
        r#"@l:grid([[1,1],[1,1]],1,1) as @m;count(@l:isolines(@m,1))==0 and count(@l:band(@m,0,1))==0 and count(@l:band(@m,1,2))==2"#,
        r#"count(@l:isolines(@l:grid([[1,0],[0,1]],1,1),0.5))==2"#,
        r#"count(@l:isolines(@l:grid([[0,0],[0,1]],1,1),1))==0"#,
    ] {
        let result = execute(&format!("{IMPORT}{case}"))
            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, execute("true").unwrap().result, "{case}");
    }
}

#[test]
fn rejects_invalid_inputs() {
    for case in [
        r#"@l:grid([[1,2],[3,null]],1,1)"#,
        r#"@l:grid([[1,2,3],[1,2,3]],1e308,1)"#,
        r#"@l:isolines([],null)"#,
        r#"@l:grid([[1,2],[3]],1,1)"#,
        r#"@l:grid([[1],[2]],1,1)"#,
        r#"@l:grid([[1,2],[3,4]],0,1)"#,
        r#"@l:band([],2,1)"#,
    ] {
        assert!(execute(&format!("{IMPORT}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draws_example() {
    let source = r#"@l:grid([[0,1,2],[1,2,3]],30,30) as @m; each @l:band(@m,0.5,2) as @p {draw line(@p,close=true,fill="warm");}"#;
    let fig = compile(&format!("{IMPORT}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn a_shared_level_edge_is_emitted_once() {
    let source = r#"count(@l:isolines(@l:grid([[1,0],[0,1]],1,1),1))==1"#;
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
    @l:grid([[@a,@b],[@c,@d]],3,4) as @m;
    flat_map(window([0,0.5,1,1.5,2,3],2),([lo,hi])=>@l:band(@m,@lo,@hi)) as @parts;
    map(@parts,p=>@area(@p)) as @areas;
    all(@areas,x=>@x>0) and abs(sum(@areas)-12)<1e-8
})"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}

#[test]
fn extreme_readings_interpolate_once_per_edge() {
    let source = r#"@l:grid([[-1e308,1e308],[-1e308,1e308]],2,2) as @m;
all(@l:isolines(@m,0),s=>all(@s,p=>first(@p)==1))"#;
    let result = execute(&format!("{IMPORT}{source}")).unwrap();
    assert_eq!(result.result, execute("true").unwrap().result);
}

#[test]
fn contour_work_limit_matches_the_profile() {
    use helixlang::{Font, Vars, WorkOptions, WorkProfile};
    let src = r#"import("contours.hxs") as @l;
65 as @n;
map(range(0,@n),j=>map(range(0,@n),i=>@i+@j)) as @z;
@l:grid(@z,1,1) as @m;
count(@l:isolines(@m,@n-1))+count(@l:band(@m,0,@n-1))"#;
    let vars = Vars::new();
    let font = Font::builtin();
    let expected = Some(helixlang::expr::Value::Int(4288));
    assert_eq!(execute(src).unwrap().result, expected);
    let mut profile = WorkProfile::default();
    let run = |limit, profile| WorkOptions { limit, profile }.execute(src, &vars, font);
    assert_eq!(run(1_466_975, Some(&mut profile)).unwrap().result, expected);
    assert_eq!((profile.budgets, profile.charged), (1, 1_466_975));
    let err = WorkOptions {
        limit: 1_466_974,
        profile: Some(&mut profile),
    }
    .execute(src, &vars, font)
    .unwrap_err();
    assert!(err[0].msg.contains("work budget exhausted"), "{err:?}");
    assert_eq!(profile.budgets, 1);
    assert_eq!(profile.charged, 1_466_974);
}
