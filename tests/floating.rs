use helixlang::{Bounds, compile};
#[test]
fn annotation_keeps_drawing() {
    let f =
        compile("draw group() { draw circle([0,0],10); draw group() | floating() { draw text([90,10],\"GC\"); } }")
            .unwrap();
    assert_eq!(f.bounds, compile("draw circle([0,0],10);").unwrap().bounds);
    assert!(helixlang::svg::to_svg(&f).contains("GC"));
    assert_eq!(
        compile("draw group() | floating() {draw circle([90,10],3);}")
            .unwrap()
            .bounds,
        Bounds::ORIGIN
    );
    assert!(compile("draw group() | floating(3) {draw circle([0,0],5);}").is_err());
}
#[test]
fn clipped_group_does_not_expand_frame() {
    let f=compile("draw rect([0,0],[100,100]) | name('w') | stroke('none') | fill('none'); draw group() | clip('w') | floating() {draw circle([50,50],20);} page options() | bbox([[0,0],[20,20]]);").unwrap();
    assert_eq!(f.size(), (20., 20.));
}
