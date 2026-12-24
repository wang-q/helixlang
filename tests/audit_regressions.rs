use helixlang::{Font, Item, P, Seg, Vars, compile, compile_with_source_map};
#[test]
fn anchor_frame() {
    let f=compile("draw paths() | anchors([['p',[1,1]]]) {draw line([0,0],[1,1]);} draw group() | at('p') {draw circle([0,0],2) | name('c');} draw circle(anchor('c','center'),1);").unwrap();
    assert_eq!(f.names["c"].at(), P::new(1., 1.));
}
#[test]
fn local_precision() {
    let f=compile("draw group() | at([100000000,0]) {draw paths() | affine([10,0,0,1,-100000000,0]) | anchors([['p',[3,0]]]) {draw line([3,0],[10,0]);} draw circle('p',2);}").unwrap();
    let Item::Path { subpaths, .. } = &f.items[0] else {
        panic!()
    };
    assert_eq!(subpaths[0].start, P::new(30., 0.));
    assert_eq!(subpaths[0].segs, [Seg::Line(P::new(100., 0.))]);
    assert_eq!(f.names["p"].at(), subpaths[0].start);
}
#[test]
fn signed_zero() {
    let m = compile_with_source_map(
        "draw circle([0,0],2);\ndraw group() | depth(-0) {draw circle([0,0],4);}",
        &Vars::new(),
        Font::builtin(),
    )
    .unwrap();
    assert_eq!(m.origins()[0].line, 1);
}
#[test]
fn nested_rotated_path() {
    let f=compile("draw paths() | anchors([['a',[30,40]]]) {draw line([0,0],[1,1]);} draw group() | at('a') | rotate(90) {draw group() | at([5,0]) {draw line([0,0],[10,0]) | name('l'); draw circle([0,0],2) | name('c');}} draw point(on_path('l',0.5),'m');").unwrap();
    assert_eq!(f.names["c"].at(), P::new(30., 45.));
    assert_eq!(f.names["m"].at(), P::new(30., 50.));
}
