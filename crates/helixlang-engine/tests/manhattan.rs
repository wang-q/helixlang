use helixlang_engine::{compile, execute, expr::Value};

const LIB: &str = "import('plot.hxs') as @plot;";

#[test]
fn empty_groups_reserve_their_span() {
    for source in [
        r#"@plot:layout:offsets([10,20,3],2)==[0,12,34]
        and @plot:layout:sites([[10,[]],[20,[[0,1],[20,0.01]]]],2)==[[12,0,1],[32,2,1]]"#,
        r#"@plot:layout:sites([[2,[[2,1],[0,0.1]]],[2,[]],[4,[[2,0.01]]]],1)==[[2,0,0],[0,1,0],[8,2,0]]"#,
    ] {
        let result = execute(&format!("{LIB}{source}")).unwrap();
        assert_eq!(result.result, Some(Value::Bool(true)), "{source}");
    }
}

#[test]
fn invalid_inputs() {
    for expr in [
        "@plot:layout:offsets([1e308,1],1)",
        "@plot:layout:offsets([1e308,1e308],0)",
        "@plot:layout:sites([[1,[[-1,1]]]],0)",
        "@plot:layout:offsets([],2)",
        "@plot:layout:sites([[10,[[11,0.3]]]],0)",
        "@plot:layout:offsets([1,-1],0)",
        "@plot:layout:offsets([1],-2)",
    ] {
        assert!(execute(&format!("{LIB}{expr}")).is_err(), "{expr}");
    }
}

#[test]
fn the_score_function_is_reused_across_sites() {
    use helixlang_engine::{Font, Options, Vars};
    let source = format!(
        "{LIB} @plot:layout:sites([[8192,map(range(0,8192),i=>[@i,0.01])]],0) as @rows;
        count(@rows)==8192 and first(@rows)==[0,2,0] and last(@rows)==[8191,2,0]"
    );
    let result = Options {
        limit: 1_000_000,
        ..Default::default()
    }
    .execute(&source, &Vars::new(), Font::builtin())
    .unwrap();
    assert_eq!(result.result, Some(Value::Bool(true)));
}

#[test]
fn draw_both_groups() {
    let source = r#"each @plot:layout:sites([[3,[[1,0.1]]],[2,[[2,1]]]],2) as [@x,@y,@i] {draw circle([@x,@y],1);}"#;
    let fig = compile(&format!("{LIB}{source}")).unwrap();
    assert_eq!(fig.items.len(), 2);
}

#[test]
#[ignore = "checks a million precomputed genomic positions in a single batch"]
fn million_sites() {
    use helixlang_engine::{Item, Paint, Var, Vars, compile_with, table};
    use std::fmt::Write;
    let mut tsv = String::from("pos\tscore\tband\n");
    for i in 0..1_000_000 {
        let chr = i / 100_000;
        writeln!(tsv, "{}\t{}\t{}", i + chr * 1000, i % 9, chr % 2).unwrap();
    }
    let vars = Vars::from([(
        "sites".into(),
        Var::Columns("sites".into(), table::read_columns(&tsv).unwrap()),
    )]);
    let source = r#"draw chart([0,0],[1009,160],
        x_axis=options(min=0,max=1009000),y_axis=options(min=0,max=8))
        | scatter(data=@sites,x='pos',y='score',r=1,tone='band',
            domain=[0,1],palette=['#62ccbc','#879cfa']);"#;
    let fig = compile_with(source, &vars).unwrap();
    let mut batches = fig.items.iter().filter_map(|item| {
        if let Item::Markers(b) = item {
            Some(b)
        } else {
            None
        }
    });
    let batch = batches.next().unwrap();
    assert!(batches.next().is_none());
    assert_eq!(batch.paths().len(), 1_000_000);
    for (i, p) in batch.paths().enumerate() {
        let Item::Circle { center, style, .. } = p else {
            panic!()
        };
        let Some(Paint::Solid(c)) = style.fill else {
            panic!()
        };
        assert!((center.x - (i + i / 100_000 * 1000) as f32 / 1000.).abs() < 0.001);
        assert_eq!(center.y, (i % 9) as f32 * 20.);
        assert_eq!(c.hex(), ["#62ccbc", "#879cfa"][i / 100_000 % 2]);
    }
}
