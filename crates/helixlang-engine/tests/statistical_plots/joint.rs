use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn joint_density_matches_transposed_mass_grid() {
    for case in [
        r#"@plot:stat:kde2d([0,2],[0,2],[0,2],[0,2],0.1,0.1) as [@a,@b];
        first(@a)>7 and last(@b)>7 and last(@a)<1e-70 and first(@b)<1e-70"#,
        r#"first(first(@plot:stat:kde2d([0],[0],[40e-200],[0],1e-200,1e-200))) as @p;
        abs(@p/5.837603707130349e+51-1)<1e-10"#,
        r#"first(first(@plot:stat:kde2d([0],[0],[0],[30e-308],1e308,1e-308))) as @p;
        abs(@p/5.878997495532049e-197-1)<1e-10"#,
        r#"@plot:stat:kde2d([0,1],[1,3],[0,1,2],[0,3],1,2) as [@a,@b];
        abs(first(@a)-0.042948302692720)<1e-13 and abs(last(@a)-0.01258695343226)<1e-13
        and abs(item(@b,1)-0.054426193654054)<1e-13"#,
        r#"abs(first(first(gaussian_kde([0],[0],1,[0],[0],2)))-0.079577471545948)<1e-13"#,
        r#"map(range(-50,51),i=>@i/10) as @g;
        abs(sum(map(@plot:stat:kde2d([0],[0],@g,@g,1,1),row=>sum(@row)))/100-1)<1e-5"#,
    ] {
        let result =
            execute(&format!("{LIB}{case}")).unwrap_or_else(|e| panic!("{case}: {e:?}"));
        assert_eq!(result.result, Some(Value::Bool(true)), "{case}");
    }
}

#[test]
fn invalid_inputs() {
    for case in [
        "@plot:stat:kde2d([1],[],[0],[1],1,1)",
        "@plot:stat:kde2d([1],[1],[0],[2,1],1,1)",
        "@plot:stat:kde2d([1],[1],[0],[1],1,0)",
        "@plot:stat:kde2d([1],[null],[0],[1],1,1)",
        "gaussian_kde([1],[1],1,[2])",
        "gaussian_kde([1],[1],1,[2],[3])",
        "gaussian_kde([1],[1],1e-300,[2],[2],1e-300)",
    ] {
        assert!(execute(&format!("{LIB}{case}")).is_err(), "{case}");
    }
}

#[test]
fn draw_example() {
    let source = r#"@plot:stat:kde2d([1],[1],[0,1,2],[1],1,1) as [@row];
    draw line(zip_strict([0,1,2],@row));"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert!(!fig.items.is_empty());
}

#[test]
fn shares_both_limits_with_one_dimensional_statistics() {
    for (source, limit) in [
        (
            "bin_counts([],range(0,502),[],range(0,101)) as @b; gaussian_kde([0],range(0,500),1,[0],range(0,100),1)",
            "100000",
        ),
        (
            "range(0,1000) as @x; gaussian_kde(@x,[0],1) as @b; gaussian_kde(@x,range(0,100),1,@x,range(0,100),1)",
            "10000000",
        ),
    ] {
        assert!(
            execute(source)
                .unwrap_err()
                .iter()
                .any(|d| d.msg.contains(limit))
        );
    }
}
