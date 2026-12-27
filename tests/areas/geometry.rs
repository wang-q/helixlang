use super::*;

#[test]
fn both_edges_agree_with_the_same_forward_line_in_every_step_mode() {
    for mode in ["linear", "step-after", "step-before", "step-mid"] {
        let src = format!(
            r#"draw group(at=[210,15],rotate=90,scale=1.5) {{
            draw chart([0,0],[120,80],x_axis=options(logarithmic=true))
                | area(x=[1,100,1000],low=[1,4,0],high=[8,7,6],interpolate="{mode}")
                | line(x=[1,100,1000],y=[8,7,6],interpolate="{mode}",width=2.5)
                | line(x=[1,100,1000],y=[1,4,0],interpolate="{mode}",width=2.5);
        }}"#
        );
        let fig = compile(&src).unwrap();
        let edges: Vec<_> = fig
            .items
            .iter()
            .filter_map(|it| match it {
                Item::Line {
                    pts,
                    closed: false,
                    style,
                } if style.width == 2.5 => Some(pts),
                _ => None,
            })
            .collect();
        assert_eq!(edges.len(), 2);
        let expected = edges[0]
            .iter()
            .chain(edges[1].iter().rev())
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(polygons(&fig)[0].0, expected, "{mode}");
    }
}

#[test]
fn gaps_split_before_log_mapping_and_fit_the_gradient_to_each_run() {
    let src = "draw chart([0,0],[120,80],x_axis=options(logarithmic=true))
        | area(x=[1,10,100,110],y=[1,2,3,4],gap=10,
            style=options(fill=['warm','accent'],shading=['axis',90]),
            interpolate='step-mid',legend='Joined');";
    let fig = compile(src).unwrap();
    let faces = polygons(&fig);
    assert_eq!(faces.len(), 3);
    assert!(matches!(
        faces[0].1.fill,
        Some(Paint::Shade { angle: 90., .. })
    ));
    assert_eq!(faces[0].1.fill, faces[1].1.fill);
    assert_eq!(faces[1].1.fill, faces[2].1.fill);
    assert_eq!(faces[0].0.len(), 8);
    assert_eq!(faces[1].0.len(), 8);
    assert!(faces[0].0.iter().all(|p| p.x <= 40.));
    assert!(faces[1].0.iter().all(|p| p.x >= 80.));
    point(faces[0].0[1], 20., 20.);
    reject(&src.replace("100,110", "100,100.0000001"), "row 4");
}

#[test]
fn reversed_cubics_swap_control_points_and_keep_the_forward_tangent() {
    let src = r#"draw group(at=[210,15],rotate=45) {
        draw chart([0,0],[120,80])
            | area(x=[1,3,4,6],low=[0,1,2,1],high=[4,6,3,5],interpolate="monotone")
            | line(x=[1,3,4,6],y=[4,6,3,5],interpolate="monotone")
            | line(x=[1,3,4,6],y=[0,1,2,1],interpolate="monotone");
    }"#;
    let fig = compile(src).unwrap();
    let paths: Vec<_> = fig
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Path { subpaths, .. } => Some(&subpaths[0]),
            _ => None,
        })
        .collect();
    assert_eq!(paths.len(), 3);
    let (area, upper, lower) = (paths[0], paths[1], paths[2]);
    assert!(area.closed);
    assert_eq!(area.start, upper.start);
    assert_eq!(area.segs.len(), 7);
    assert_eq!(&area.segs[..3], &upper.segs);
    let mut last = lower.start;
    for (front, back) in lower.segs.iter().zip(area.segs[4..].iter().rev()) {
        let &Seg::Curve { c1, c2, to } = front else {
            panic!()
        };
        assert_eq!(
            back,
            &Seg::Curve {
                c1: c2,
                c2: c1,
                to: last
            }
        );
        last = to;
    }
    assert_eq!(area.segs[3], Seg::Line(last));
}

#[test]
fn monotone_height_checks_the_curve_between_observations() {
    let src = "draw chart([0,0],[170,110])
        | area(x=[0,1,8,9,10],low=[0,0,0,5,5],high=[0,1,1,5,8],gap=2,
               interpolate='monotone');";
    let ds = compile(src).unwrap_err();
    assert!(
        ds.iter()
            .any(|d| d.line == 3 && d.msg.contains("rows 3 and 4")),
        "{ds:?}"
    );
    // A negative control height alone does not imply that the curves cross.
    let valid = compile(&src.replace("1,5,8", "1,6,8")).unwrap();
    assert_eq!(polygons(&valid).len(), 1);
    assert!(valid.items.iter().any(|i| matches!(i, Item::Path { .. })));
    for args in [
        "y=[1,-2,3]",
        "low=[1,2,3],high=[1,2,3]",
        "low=[0,0,0],high=[1,0,1]",
    ] {
        let src = format!(
            "draw chart([0,0],[120,60]) | area(x=[1,2,3],{args},interpolate='monotone');"
        );
        let fig = compile(&src).unwrap();
        helixlang::pdf::to_pdf(&fig).unwrap();
    }
}

#[test]
fn vertical_jumps_need_a_span_and_are_distinct_from_rounding() {
    for mode in ["linear", "step-after", "step-before", "step-mid"] {
        let src = format!(
            "draw chart([0,0],[120,60]) | area(x=[0,1,1,2],y=[0,1,2,3],interpolate='{mode}');"
        );
        let fig = compile(&src).unwrap();
        let face = polygons(&fig)[0].0;
        assert!(face.contains(&P::new(60., 20.)));
        assert!(face.contains(&P::new(60., 40.)));
        reject(&src.replace("0,1,1,2", "0,1,1.00000001,2"), "row 3");
    }
    reject(
        "draw chart([0,0],[120,60]) | area(x=[0,1,1,2],y=[0,1,2,3],interpolate='monotone');",
        "row 3",
    );
    reject(
        "draw chart([0,0],[120,60]) | area(x=[0,1,4,4],y=[0,1,2,3],gap=2);",
        "row 4",
    );
}
