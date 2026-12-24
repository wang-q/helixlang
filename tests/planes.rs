use helixlang::{Item, P, compile};
#[test]
fn planes_match_project() {
    for (plane, point) in [("xy", "2,3,5"), ("xz", "2,5,3"), ("zy", "5,3,-2")] {
        let f=compile(&format!("draw paths() | plane('{plane}') | offset(5) | view([30,40,50]) | anchors([['tip',[2,3]]]) {{draw line([2,3],[4,5]);}} draw project() | view([30,40,50]) | line(options() | p([{point}]) | p([8,9,10])); draw text('tip',\"A\");")).unwrap();
        let Item::Line { pts, .. } = &f.items[1] else {
            panic!()
        };
        let Item::Path { subpaths, .. } = &f.items[0] else {
            panic!()
        };
        let a = f.names["tip"].at();
        assert_eq!(a, subpaths[0].start);
        assert!((a.x - pts[0].x).hypot(a.y - pts[0].y) < 0.0001);
        assert!(helixlang::svg::to_svg(&f).contains(">A<"));
        helixlang::pdf::to_pdf(&f).unwrap();
        #[cfg(feature = "png")]
        helixlang::png::to_png(&f, 2).unwrap();
    }
}
#[test]
fn composed_anchor() {
    let f=compile("draw group() | at([10,20]) { draw paths() | viewport([0,0,1,1,0,0,40,60]) | plane('xy') | view([0,0,90]) | anchors([['label',[1,0]],['base',[0,0]]]) { draw line([0,0],[1,0]); } } draw line('base','label');").unwrap();
    assert_eq!(f.names["label"].at(), P::new(10., 60.));
}
#[test]
fn invalid_planes() {
    for k in [
        "| plane('bad')",
        "| plane('xz') | view([2,3])",
        "| offset(5)",
        "| anchors([['a',3]])",
        "| anchors([['a',[0,0]],['a',[1,1]]])",
        "| anchors([['ink',[0,0]]])",
    ] {
        assert!(
            compile(&format!("draw paths() {k} {{draw line([0,0],[1,1]);}}")).is_err(),
            "{k}"
        );
    }
}
