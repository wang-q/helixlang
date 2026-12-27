use helixlang::{compile, execute, expr::Value};

const LIB: &str = "import('points.hxs') as @l;";

#[test]
fn lane_order_and_reuse() {
    for source in [
        r#"@l:swarm([9,0,0,2],4,8)==[0,0,4,-4] and @l:swarm([0,4],4,0)==[0,0]"#,
        r#"@l:swarm([],1,0)==[] and @l:swarm([3,3,3],2,2)==[0,2,-2]"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@l:swarm([1],4,-1)",
        "@l:swarm([1,1],4,3)",
        "@l:swarm([1],0,3)",
        "@l:swarm([null],4,5)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn preserve_every_observation() {
    let source =
        r#"each zip_strict(@l:swarm([1,1,2],5,6),[1,1,2]) as @p {draw circle(@p,2);}"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 3);
}

#[test]
fn every_pair_clears_the_diameter() {
    let source = r#"map(range(0,120),i=>(@i*31)%89) as @ys;
    @l:swarm(@ys,6,120) as @xs;
    zip_strict(@xs,@ys) as @p;
    all(range(0,120),i=>{
        item(@p,@i) as [@x,@y];
        all(drop(@p,@i+1),([u,v])=>(@x-@u)*(@x-@u)+(@y-@v)*(@y-@v)>=36)
    })"#;
    assert_eq!(
        execute(&format!("{LIB}{source}")).unwrap().result,
        Some(Value::Bool(true))
    );
}
