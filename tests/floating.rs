use helixlang::{Bounds, compile};
#[test]
fn annotation_keeps_drawing() {
    let f =
        compile("group { circle [0,0] r=10; group floating { text [90,10] \"GC\"; } }")
            .unwrap();
    assert_eq!(f.bounds, compile("circle [0,0] r=10;").unwrap().bounds);
    assert!(helixlang::svg::to_svg(&f).contains("GC"));
    assert_eq!(
        compile("group floating {circle [90,10] r=3;}")
            .unwrap()
            .bounds,
        Bounds::ORIGIN
    );
    assert!(compile("group floating=3 {circle [0,0] r=5;}").is_err());
}
#[test]
fn clipped_group_does_not_expand_frame() {
    let f=compile("rect [0,0] [100,100] name=w stroke=none fill=none; group clip=w floating {circle [50,50] r=20;} bbox [0,0] [20,20];").unwrap();
    assert_eq!(f.size(), (20., 20.));
}
