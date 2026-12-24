use helixlang::{Item, compile, pdf, svg};
#[test]
fn rotated_axes_and_cube() {
    let f = compile(
        "draw project() | view([0,0,90]) | line(options() | p([0,0,0]) | p([30,0,0]));",
    )
    .unwrap();
    assert!(
        matches!(&f.items[0],Item::Line{pts,..} if pts[1].x.abs()<0.001 && pts[1].y==30.)
    );
    let f = compile(include_str!("../figures/cube.hxs")).unwrap();
    assert_eq!(f.items.len(), 4);
    assert!(pdf::to_pdf(&f).is_ok());
    assert!(svg::to_svg(&f).contains("A"));
}
#[test]
fn perspective_clips_and_sorts() {
    let f = compile(
        r#"draw project() | mode('perspective') | distance(100) | near(10)
 | point(options() | p([5,0,50]) | r(2))
 | point(options() | p([1,0,99]) | r(2))
 | line(options() | p([1,0,0]) | p([1,0,100]))
 | text(options() | p([2,0,-100]) | text("far"));"#,
    )
    .unwrap();
    assert_eq!(f.items.len(), 3);
    assert!(matches!(&f.items[0],Item::Text{pos,..} if pos.x==1.));
    assert!(matches!(&f.items[1],Item::Line{pts,..} if pts[1].x==10.));
    assert!(matches!(&f.items[2],Item::Circle{center,..} if center.x==10.));
}
#[test]
fn malformed_scenes_fail() {
    for s in [
        "| distance(2)",
        "| view([1,2])",
        "| mode('unknown')",
        "| point(options() | p([1,2]))",
        "| line(options() | p([1,2,3]))",
        "| face(options() | p([1,2,3]))",
        "| mode('perspective') | near(10) | distance(1)",
        "| cull('bad')",
        "| point(options() | p([1,2,3]) | r(1) | bogus())",
    ] {
        assert!(compile(&format!("draw project() {s};")).is_err(), "{s}");
    }
}

#[test]
fn clipped_faces_and_split_polylines_keep_their_sources() {
    let src = "draw project() | mode('perspective') | distance(10) | near(2)
    | face(options() | p([-1,0,0]) | p([1,0,0]) | p([0,1,10]) | fill('accent'))
    | line(options() | p([-2,0,0]) | p([0,0,10]) | p([2,0,0]));";
    let f = helixlang::compile_with_source_map(
        src,
        &Default::default(),
        helixlang::Font::builtin(),
    )
    .unwrap();
    assert_eq!(
        f.origins().iter().map(|s| s.line).collect::<Vec<_>>(),
        [2, 3, 3]
    );
    assert!(
        matches!(&f.figure().items[0],Item::Line{pts,closed:true,..} if pts.len()==4)
    );
    assert!(
        compile("draw project() | cull() | face(options() | p([0,0,0]) | p([0,1,0]) | p([1,0,0]) | unknown());").is_err()
    );
}

#[test]
fn ortho_cube_and_perspective_vanishing_point() {
    let cube = include_str!("../figures/cube.hxs").replace("perspective", "ortho");
    assert_eq!(compile(&cube).unwrap().items.len(), 4);
    let f = compile(
        "draw project() | mode('perspective') | distance(100) | line(options() | p([50,0,0]) | p([50,0,-9900]));",
    )
    .unwrap();
    assert!(matches!(&f.items[0],Item::Line{pts,..} if pts[1].x==0.5));
}

#[test]
fn crossing_faces_split_at_the_depth_change_sort_around_the_plane() {
    let f = compile(
        "draw project()
    | face(options() | p([0,-5,0]) | p([10,-5,10]) | p([10,5,10]) | p([0,5,0]) | fill('warm'))
    | face(options() | p([-10,-5,-10]) | p([0,-5,0]) | p([0,5,0]) | p([-10,5,-10]) | fill('warm'))
    | face(options() | p([-8,-8,0]) | p([8,-8,0]) | p([8,8,0]) | p([-8,8,0]) | fill('accent'));",
    )
    .unwrap();
    assert_eq!(f.items.len(), 3);
    for (item, x) in f.items.iter().zip([-10., -8., 0.]) {
        assert!(matches!(item,Item::Line{pts,closed:true,..} if pts[0].x==x));
    }
}

#[test]
fn crossing_unstroked_faces_split_only_where_their_intervals_overlap() {
    for camera in ["", "| mode('perspective') | distance(100)"] {
        let src = format!("draw project() {camera}
        | face(options() | p([-10,-5,-10]) | p([10,-5,10]) | p([10,5,10]) | p([-10,5,-10]) | fill('warm') | stroke('none'))
        | face(options() | p([-8,-8,0]) | p([8,-8,0]) | p([8,8,0]) | p([-8,8,0]) | fill('accent') | stroke('none'));");
        let f = compile(&src).unwrap();
        assert_eq!(f.items.len(), 3);
        for (item, sign) in [(&f.items[0], -1.), (&f.items[2], 1.)] {
            assert!(
                matches!(item,Item::Line{pts,..} if pts.len()==4 && pts.iter().all(|p| p.x*sign>=0.) && pts.iter().filter(|p|p.x==0.).count()==2)
            );
        }
        assert_eq!(
            compile(&src.replace(",-8,0", ",6,0")).unwrap().items.len(),
            2
        );
        assert_eq!(
            compile(&src.replace("| stroke('none')", "| stroke('text')"))
                .unwrap()
                .items
                .len(),
            2
        );
    }
}

#[test]
fn near_clipped_faces_keep_sources_with_reversed_plane_winding() {
    let src = "draw project() | mode('perspective') | distance(10) | near(5)
        | face(options() | p([-8,-4,-8]) | p([8,-4,8]) | p([8,4,8]) | p([-8,4,-8]) | fill('warm') | stroke('none'))
        | face(options() | p([-6,6,0]) | p([6,6,0]) | p([6,-6,0]) | p([-6,-6,0]) | fill('accent') | stroke('none'));";
    let f = helixlang::compile_with_source_map(
        src,
        &Default::default(),
        helixlang::Font::builtin(),
    )
    .unwrap();
    assert_eq!(
        f.origins().iter().map(|s| s.line).collect::<Vec<_>>(),
        [2, 3, 2]
    );
    let Item::Line { pts, .. } = &f.figure().items[2] else {
        panic!("Expected the near half of the first face");
    };
    assert_eq!(pts.iter().filter(|p| p.x == 10.).count(), 2);
    assert_eq!(pts.iter().filter(|p| p.x == 0.).count(), 2);
}

#[test]
fn clipped_container_preserves_split_face_order_in_svg() {
    let source = "draw rect([-20,-20],[20,20]) | name('window') | stroke('none') | fill('none');
draw group() | clip('window') {
draw project() | mode('perspective') | distance(10) | near(5)
 | face(options() | p([-8,-4,-8]) | p([8,-4,8]) | p([8,4,8]) | p([-8,4,-8]) | fill('warm') | stroke('none'))
 | face(options() | p([-6,6,0]) | p([6,6,0]) | p([6,-6,0]) | p([-6,-6,0]) | fill('accent') | stroke('none'));
}";
    let mapped = helixlang::compile_with_source_map(
        source,
        &Default::default(),
        helixlang::Font::builtin(),
    )
    .unwrap();
    let out = svg::to_svg_with_source_map(mapped.figure(), mapped.origins()).unwrap();
    let lines: Vec<_> = out
        .split("data-hxs-line=\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap())
        .collect();
    assert_eq!(lines, ["1", "2", "4", "5", "4"]);
}
