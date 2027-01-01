//! HXS path construction and the layer order of assembled figures.
use helixlang::{Bounds, Item, P, Subpath, geom::*, svg};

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
    let star = star(P::new(0., 0.), 5, 1., 0.5, 0.).unwrap();
    let mapped = transform_path(&star, viewport(unit, page).unwrap()).unwrap();
    let hex = polygon(P::new(1., 0.), 6, 1., 0.).unwrap();
    let plane = project_plane(&hex, [P::new(10., 10.), P::new(4., 2.), P::new(-4., 2.)])
        .unwrap();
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
