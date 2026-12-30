use helixlang_syntax::{
    ast::{Key, Stmt, Value},
    parse::parse_subset,
};

#[test]
fn the_selected_scatter_mark_is_lowered_before_layout() {
    let src = "options(mark=group([line([0,0],[1,1]),circle([0,0],2)])) as @s;
        draw chart([0,0],[10,10]) | scatter(x=[1],y=[1],style=@s);";
    let statements = parse_subset(src).unwrap();
    let Stmt::Chart { keys, .. } = &statements[0] else {
        panic!()
    };
    let Some(Value::Keys(series)) = &Key::find(keys, "scatter").unwrap().value else {
        panic!()
    };
    let Some(Value::Symbol(Ok(body))) = &Key::find(series, "mark").unwrap().value else {
        panic!()
    };
    assert!(matches!(
        body.as_ref(),
        [Stmt::Line { .. }, Stmt::Circle { .. }]
    ));
}
