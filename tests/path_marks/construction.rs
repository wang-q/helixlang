use helixlang::{Bounds, Item, P, Seg, Subpath, geom::*, svg};
const A: P = P::new(1., 0.);
const B: P = P::new(0., 1.);
const C: P = P::new(-1., 0.);
#[test]
fn three_points() {
    assert_eq!(circle_through(A, B, C).unwrap(), (P::new(0., 0.), 1.));
    assert!(circle_through(A, A, C).is_err());
    let arc = arc_through(A, B, C).unwrap();
    assert!(matches!(arc.segs[0],Seg::Curve{to,..} if to==B));
    let curve = bezier_through(A, B, C).unwrap();
    let Seg::Curve { c1, c2, .. } = curve.segs[0] else {
        panic!()
    };
    assert!((3. * (c1.y + c2.y) / 8. - 1.).abs() < 1e-5);
    let merged = merge_path(&[arc, curve], true).unwrap();
    assert_eq!(merged.segs.len(), 4);
    assert!(merge_path(&[merged], false).is_err());
}
#[test]
fn smooth() {
    assert!(hobby(&[A, A], false).is_err());
    let open = hobby(&[A, B, C], false).unwrap();
    let Seg::Curve { c1, c2, to } = open.segs[0] else {
        panic!()
    };
    assert_eq!(to, B);
    assert!((c1.y - 0.552285).abs() < 1e-4);
    assert!((c2.y - 1.).abs() < 1e-4);
    let ring = hobby(&[A, B, C, P::new(0., -1.)], true).unwrap();
    assert!(ring.closed);
    assert_eq!(ring.segs.len(), 4);
    assert!(
        matches!(ring.segs[3],Seg::Curve{to,c2,..} if to==A && (c2.x-1.).abs()<1e-5)
    );
}
#[test]
fn projected_symbols() {
    let unit = Bounds {
        min: P::new(-1., -1.),
        max: P::new(1., 1.),
    };
    let page = Bounds {
        min: P::new(0., 0.),
        max: P::new(80., 40.),
    };
    assert!(viewport(Bounds::ORIGIN, page).is_err());
    let star = star(P::new(0., 0.), 5, 1., 0.5, 0.).unwrap();
    assert_eq!(star.segs.len(), 9);
    let mapped = transform_path(&star, viewport(unit, page).unwrap()).unwrap();
    assert_eq!(mapped.start, P::new(80., 20.));
    let hex = polygon(A, 6, 1., 0.).unwrap();
    let plane = project_plane(&hex, [P::new(10., 10.), P::new(4., 2.), P::new(-4., 2.)])
        .unwrap();
    assert_eq!(plane.start, P::new(18., 14.));
    let item = |p: Subpath| Item::Path {
        subpaths: vec![p],
        style: helixlang::compile("draw circle([0,0],2, fill='accent');")
            .unwrap()
            .items[0]
            .style()
            .unwrap()
            .clone(),
    };
    let fig = layered_figure(vec![
        (2, vec![item(mapped)]),
        (-1, vec![item(plane.clone())]),
        (2, vec![item(hex)]),
    ]);
    assert_eq!(fig.splits, vec![1]);
    assert!(matches!(&fig.items[0],Item::Path{subpaths,..} if subpaths[0]==plane));
    assert!(svg::to_svg(&fig).contains("<path"));
    helixlang::pdf::to_pdf(&fig).unwrap();
    assert!(polygon(A, 2, 1., 0.).is_err());
}
#[test]
fn language_paths() {
    for code in [
        "draw paths(merge=true) {draw line([0,0],[10,0]); draw line([10,0],[10,10]);}",
        "draw spline([0,0],[10,20],[30,0], via='hobby');",
        "draw spline([0,0],[10,20],[30,0], via='arc');",
        "draw spline([0,0],[10,20],[30,0], via='bezier');",
        "draw spline([0,0],[10,20],[30,0], via='circle');",
    ] {
        let f = helixlang::compile(code).unwrap();
        assert!(matches!(&f.items[0],Item::Path{subpaths,..} if subpaths.len()==1));
    }
    assert!(helixlang::compile("draw spline([0,0],[10,20], via='arc');").is_err());
}
