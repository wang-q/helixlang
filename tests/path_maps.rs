use helixlang::{Font, Item, P, Vars, compile, compile_with_source_map, pdf, svg};
#[test]
fn symbols_and_maps() {
    let f=compile("draw paths() | sides(5) | inner(4) | r(10) | at([20,20]) | fill('accent') {} draw paths() | sides(6) | r(5) | fill('warm') {} draw group() | at([10,20]) { draw paths() | affine([1,0,1,1,0,0]) {draw line([1,2],[3,4]);} } draw paths() | viewport([0,0,1,1,10,20,80,40]) {draw line([1,1],[0,0]);}").unwrap();
    for (i, p) in [
        P::new(30., 20.),
        P::new(5., 0.),
        P::new(13., 22.),
        P::new(80., 40.),
    ]
    .iter()
    .enumerate()
    {
        let Item::Path { subpaths, .. } = &f.items[i] else {
            panic!()
        };
        assert_eq!(subpaths[0].start, *p);
        if i < 2 {
            assert_eq!(subpaths[0].segs.len(), [9, 5][i]);
        }
    }
    assert!(svg::to_svg(&f).contains("<path"));
    pdf::to_pdf(&f).unwrap();
}
#[test]
fn invalid_inputs() {
    for s in [
        "draw paths() | sides(2) | r(4) {}",
        "draw paths() | sides(3.5) | r(4) {}",
        "draw paths() | sides(5) | r(4) | inner(5) {}",
        "draw paths() | affine([1,2,3]) {draw line([0,0],[1,1]);}",
        "draw paths() | viewport([0,0,0,1,0,0,1,1]) {draw line([0,0],[1,1]);}",
    ] {
        assert!(compile(s).is_err(), "{s}");
    }
}
#[test]
fn depth_tracks_origins() {
    let m=compile_with_source_map("draw group() | depth(3) {draw circle([0,0],3);}\ndraw circle([0,0],4);\ndraw group() | depth(-1) | floating() {draw circle([0,0],50);}\nlayer 1;\ndraw group() | depth(-9) {draw circle([0,0],1);}",&Vars::new(),Font::builtin()).unwrap();
    assert_eq!(
        m.origins().iter().map(|o| o.line).collect::<Vec<_>>(),
        [3, 2, 1, 5]
    );
    assert_eq!(m.figure().splits, [3]);
    assert!(m.figure().size().0 < 20.);
}
