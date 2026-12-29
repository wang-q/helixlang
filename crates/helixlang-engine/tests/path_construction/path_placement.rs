use helixlang_engine::{Item, P, compile};

#[test]
fn concave_border_uses_crossing_nearest_the_other_endpoint() {
    let fig = compile(
        "draw line([1,3],[12,3], startborder='wall', name='link');
 draw circle(on_path('link',0),1);
 draw line([0,0],[8,0],[8,6],[6,6],[6,1],[2,1],[2,6],[0,6], close=true, name='wall');",
    )
    .unwrap();
    assert!(matches!(&fig.items[0],Item::Line{pts,..} if pts[0]==P::new(8.,3.)));
    assert!(matches!(&fig.items[1],Item::Circle{center,..} if *center==P::new(8.,3.)));
}

#[test]
fn transformed_borders_trim_both_ends() {
    let fig = compile(
        "draw group(rotate=90, scale=2) {
 draw line([-2,-2],[2,-2],[2,2],[-2,2], close=true, name='a');
 draw line([8,-2],[12,-2],[12,2],[8,2], close=true, name='b');
 draw line([0,0],[10,0], startborder='a', endborder='b');
 }",
    )
    .unwrap();
    assert!(
        matches!(&fig.items[2],Item::Line{pts,..} if pts==&[P::new(0.,4.),P::new(0.,16.)])
    );
}

#[test]
fn reject_missing_open_and_missed_borders() {
    for key in [
        "| with(startborder='nope')",
        "| with(endborder='p')",
        "| with(startborder='q')",
        "| with(startborder=1)",
    ] {
        let src = format!(
            "draw line([0,0],[2,0], name='p'); draw line([0,0],[2,0],[1,1], close=true, name='q'); draw line([0,4],[5,4]) {key};"
        );
        assert!(compile(&src).is_err(), "{key}");
    }
}

#[test]
fn marks_use_pixel_spacing_and_left_normal() {
    let fig = compile(
        "group([circle([0,0],1)]) as @dot;
 draw line([100,0],[0,0], name='track');
 draw @dot | with(at=on_path('track',0.1), sloped=true, upsidedown=true, offset=3, step=20, stop=0.7);",
    )
    .unwrap();
    assert_eq!(fig.items.len(), 5);
    for (i, item) in fig.items[1..].iter().enumerate() {
        assert!(
            matches!(item,Item::Circle{center,..} if (center.x-(90.-i as f32*20.)).abs()<0.001 && center.y == -3.)
        );
    }
}

#[test]
fn repeated_groups_reject_ambiguous_names_and_invalid_steps() {
    for keys in [
        "| with(step=0)",
        "| with(step=0.00001)",
        "| with(step=2, stop=0.1)",
        "| with(stop=0.9)",
        "| offset([1,2,3])",
        "| with(step=10, name='a')",
    ] {
        assert!(compile(&format!("draw line([0,0],[100,0], name='p'); draw group(at=on_path('p',0.2), sloped=true) {keys} {{draw circle([0,0],1);}}")).is_err(),"{keys}");
    }
}

#[test]
fn rotated_mark_offset_agrees_with_forward_anchors() {
    let fig = compile(
        "draw circle('dot',2);
    options(at=on_path('p',0.5), sloped=true, offset=-4) as @follow;
    draw group(style=@follow) { draw point([2,0],'dot'); }
    draw line([0,0],[0,80], name='p');",
    )
    .unwrap();
    assert!(matches!(&fig.items[0],Item::Circle{center,..} if *center==P::new(4.,42.)));
}

#[test]
fn nested_repeats_and_names_in_bodies_are_diagnosed() {
    for body in [
        "draw point([1,1],'n');",
        "draw group(at=on_path('p',0), sloped=true, step=1) { draw circle([0,0],1); }",
        "draw line([0,0],[1,1], name='b');",
    ] {
        let src = format!(
            "draw line([0,0],[20,0], name='p'); draw group(at=on_path('p',0), sloped=true, step=5) {{ {body} }}"
        );
        assert!(
            compile(&src)
                .unwrap_err()
                .iter()
                .any(|d| d.msg.contains("Repeated groups"))
        );
    }
}

#[test]
fn overlapping_borders_must_not_reverse_a_connector() {
    let source = "draw line([-1,-1],[7,-1],[7,1],[-1,1], close=true, name='a');
    draw line([5,-1],[12,-1],[12,1],[5,1], close=true, name='b');
    draw line([0,0],[10,0], startborder='a', endborder='b');";
    assert!(
        compile(source)
            .unwrap_err()
            .iter()
            .any(|d| d.msg.contains("overlap"))
    );
}

#[test]
fn repeat_on_a_curve_preserves_clip_and_source_mapping() {
    let source = "draw circle([0,0],100, name='mask');
 draw curve([0,0],[0,30],[30,30],[30,0], name='p');
 draw group(at=on_path('p',0), sloped=true, step=18, clip='mask') {
 draw circle([0,0],1);
 }";
    let f = helixlang_engine::compile_with_source_map(
        source,
        &Default::default(),
        helixlang_engine::Font::builtin(),
    )
    .unwrap();
    let marks = &f.origins()[2].children;
    assert_eq!(marks.len(), 4);
    assert!(marks.iter().all(|m| m.line == 4));
}

#[test]
fn custom_borders_follow_controls_knots_and_corners() {
    for path in [
        "draw curve([0,0],[5,0],[10,5],[10,10])",
        "draw spline([0,0],[5,0],[10,5],[10,10])",
        "draw line([0,0],hv([10,10]))",
    ] {
        let f = compile(&format!(
            "draw line([-2,-2],[2,-2],[2,2],[-2,2], close=true, name='a');
        draw line([8,8],[12,8],[12,12],[8,12], close=true, name='b');
        {path} | with(startborder='a', endborder='b', name='link');
        draw circle(on_path('link',0),1); draw circle(on_path('link',1),1);"
        ))
        .unwrap();
        for (item, expected) in
            f.items[3..].iter().zip([P::new(2., 0.), P::new(10., 8.)])
        {
            assert!(matches!(item,Item::Circle{center,..} if *center==expected));
        }
    }
    for path in [
        "draw curve([0,0],[1,0],[10,5],[10,10])",
        "draw spline([0,0],[5,0],[10,5], close=true)",
    ] {
        assert!(
            compile(&format!(
                "draw line([-2,-2],[2,-2],[2,2],[-2,2], close=true, name='a'); {path} | with(startborder='a');"
            ))
            .is_err()
        );
    }
}

#[test]
fn transformed_connector_samples_agree_with_emitted_endpoints() {
    let fig = compile(
        "draw group(rotate=90, scale=2) {
        draw circle(on_path('link',0),1);
        draw circle(on_path('link',1),1);
        draw line([0,0],[10,0], startborder='a', endborder='b', name='link');
        draw line([-2,-2],[2,-2],[2,2],[-2,2], close=true, name='a');
        draw line([8,-2],[12,-2],[12,2],[8,2], close=true, name='b');
    }",
    )
    .unwrap();
    let Item::Line { pts, .. } = &fig.items[2] else {
        panic!("Expected connector")
    };
    for (i, expected) in [P::new(0., 4.), P::new(0., 16.)].iter().enumerate() {
        assert_eq!(pts[i], *expected);
        assert!(matches!(&fig.items[i],Item::Circle{center,..} if center==expected));
    }
}
