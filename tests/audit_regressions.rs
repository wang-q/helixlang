use helixlang::{Font, Item, P, Seg, Vars, compile, compile_with_source_map};
#[test]
fn anchor_frame() {
    let f=compile("paths anchors={p=[1,1]} {line [0,0] [1,1];} group at='p' {circle [0,0] r=2 name=c;} circle anchor('c','center') r=1;").unwrap();
    assert_eq!(f.names["c"].at(), P::new(1., 1.));
}
#[test]
fn local_precision() {
    let f=compile("group at=[100000000,0] {paths affine=[10,0,0,1,-100000000,0] anchors={p=[3,0]} {line [3,0] [10,0];} circle 'p' r=2;}").unwrap();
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
        "circle [0,0] r=2;\ngroup depth=-0 {circle [0,0] r=4;}",
        &Vars::new(),
        Font::builtin(),
    )
    .unwrap();
    assert_eq!(m.origins()[0].line, 1);
}
#[test]
fn nested_rotated_path() {
    let f=compile("paths anchors={a=[30,40]} {line [0,0] [1,1];} group at='a' rotate=90 {group at=[5,0] {line [0,0] [10,0] name=l; circle [0,0] r=2 name=c;}} point on_path('l',0.5) name=m;").unwrap();
    assert_eq!(f.names["c"].at(), P::new(30., 45.));
    assert_eq!(f.names["m"].at(), P::new(30., 50.));
}
