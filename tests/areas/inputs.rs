use super::*;

#[test]
fn zero_baseline_and_measured_endpoints_set_different_limits() {
    let signed =
        compile("draw chart([0,0],[100,60]) | area(x=[0,1,2],y=[2,-1,0]);").unwrap();
    let faces = polygons(&signed);
    assert_eq!(faces.len(), 1);
    assert!(faces[0].1.stroke.is_none());
    assert_eq!(
        faces[0].0,
        &[
            P::new(0., 60.),
            P::new(50., 0.),
            P::new(100., 20.),
            P::new(100., 20.),
            P::new(50., 20.),
            P::new(0., 20.)
        ]
    );
    let measured = compile(
        "draw chart([0,0],[100,60])
        | area(x=[0,1,2],low=[3,4,3],high=[8,7,9],fill='accent')
        | line(x=[0,1,2],y=[4,6,3.5]);",
    )
    .unwrap();
    let faces = polygons(&measured);
    assert_eq!(
        faces[0].0,
        &[
            P::new(0., 50.),
            P::new(50., 40.),
            P::new(100., 60.),
            P::new(100., 0.),
            P::new(50., 10.),
            P::new(0., 0.)
        ]
    );
    let log = compile(
        "draw chart([0,0],[100,60],y_axis=options(logarithmic=true))
        | area(x=[0,1],low=[1,10],high=[10,100]);",
    )
    .unwrap();
    assert_eq!(
        polygons(&log)[0].0,
        &[
            P::new(0., 30.),
            P::new(100., 60.),
            P::new(100., 30.),
            P::new(0., 0.)
        ]
    );
    let categories = compile(
        "draw chart([0,0],[100,60],x_axis=options(categorical=true))
        | area(x=['Z','A'],low=[-6,-4],high=[-4,-3]);",
    )
    .unwrap();
    assert_eq!(
        polygons(&categories)[0].0,
        &[
            P::new(25., 40.),
            P::new(75., 60.),
            P::new(75., 40.),
            P::new(25., 0.)
        ]
    );
}

#[test]
fn mixed_layers_keep_their_order_and_share_a_single_legend_row() {
    let src = r#"draw chart([0,0],[150,120])
        | area(x=[0,1],low=[1,2],high=[2,3],fill=alpha("accent",0.4),legend_key=["site","A"])
        | line(x=[0,1],y=[1,3],stroke="accent",legend_key=["site","A"],legend="River")
        | scatter(x=[0,1],y=[1,3],stroke="accent",legend_key=["site","A"])
        | area(x=[0,1],y=[-1,-2],fill="warm",legend="Bank");"#;
    let fig = compile(src).unwrap();
    let faces = polygons(&fig);
    assert_eq!(faces.len(), 4);
    assert_eq!(faces[0].1.fill, faces[1].1.fill);
    assert_eq!(faces[2].1.fill, faces[3].1.fill);
    assert_ne!(faces[0].1.fill, faces[2].1.fill);
    point(faces[0].0[0], 0., 96.);
    point(faces[2].0[1], 150., 0.);
    for label in ["River", "Bank"] {
        assert_eq!(
            fig.items
                .iter()
                .filter(|i| matches!(i, Item::Text{text,..} if text==label))
                .count(),
            1
        );
    }
    reject(&src.replace(",legend=\"River\"", ""), "missing");
}

#[test]
fn records_arrays_and_numeric_columns_agree() {
    let data = "date\tmin\tmax\n1\t0.2\t1\n3\t1\t5\n8\t2\t10\n";
    let records = Vars::from([("rows".into(), table::read(data).unwrap().rows)]);
    let cols = Vars::from([(
        "rows".into(),
        Var::Columns("rows".into(), table::read_columns(data).unwrap()),
    )]);
    for (keys, values) in [
        ("y='max'", "y=[1,5,10]"),
        ("low='min',high='max'", "low=[0.2,1,2],high=[1,5,10]"),
    ] {
        let src = format!(
            "draw chart([0,0],[120,60]) | area(data=@rows,x='date',{keys},fill='warm');"
        );
        let items = format!(
            "draw concat(chart([0,0],[120,60]),[['items',[['area',options(x=[1,3,8],{values},fill='warm')]]]]);"
        );
        let expected = svg::to_svg(&compile(&items).unwrap());
        for vars in [&records, &cols] {
            assert_eq!(svg::to_svg(&compile_with(&src, vars).unwrap()), expected);
        }
    }
    let src = "draw chart([0,0],[100,60]) | area(data=@rows,x='date',low='min',high=[1,5,10]);";
    assert!(compile_with(src, &records).is_ok());
    assert!(compile_with(src, &cols).is_err());
    let missing = src.replace("high=[1,5,10]", "high='missing'");
    for vars in [&records, &cols] {
        let err = compile_with(&missing, vars).unwrap_err();
        assert!(err.iter().any(|d| d.msg.contains("missing")), "{err:?}");
    }
}

#[test]
fn ambiguous_or_invalid_data_is_rejected_at_the_source() {
    for (args, part) in [
        ("x=[0,1]", "y"),
        ("x=[0,1],y=[1,2],high=[2,3]", "high"),
        ("x=[0,1],low=[0,1]", "high"),
        ("x=[0,1],high=[1,2]", "low"),
        ("x=[0],y=[1]", "two"),
        ("x=[],y=[]", "empty"),
        ("x=[0,1],low=[1],high=[2,3]", "length"),
        ("x=[0,1],low=[0,1],high=[1,null]", "row 2"),
        ("x=[0,1],low=[0,4],high=[2,3]", "row 2"),
        ("x=[0,0],y=[1,2]", "row 2"),
        ("x=[0,4,1],y=[1,2,3]", "row 3"),
        ("x=[0,1],y=[1,2],error=[1,1]", "error"),
        ("x=[0,1],y=[1,2],stroke='warm'", "stroke"),
        ("x=[0,1],y=[1,2],mark='Circle'", "mark"),
        ("x=[0,1],y=[1,2],fill='none'", "fill"),
        ("x=[0,1],y=[1,2],fill=alpha('accent',0)", "fill"),
        (
            "x=[0,1],y=[1,2],fill=[alpha('accent',0),alpha('warm',0)],shading='axis'",
            "fill",
        ),
        ("x=[0,1],y=[1,2],gap=0", "gap"),
        ("x=[0,1,5],y=[1,2,3],gap=2", "two"),
        ("x=[0,1],y=[1,2],interpolate='spline'", "interpolate"),
    ] {
        reject(
            &format!("draw chart([0,0],[100,60])\n | area({args});"),
            part,
        );
    }
    let src =
        "draw chart([0,0],[100,60])\n | area(x=[0,1],low=[1,3],\n        high=[2,1]);";
    let diag = &compile(src).unwrap_err()[0];
    assert_eq!((diag.line, diag.col), (3, 9), "{diag:?}");
    for (axis, columns, part) in [
        ("y_axis=options(min=1,max=3)", "y=[2,3]", "limits"),
        ("y_axis=options(logarithmic=true)", "y=[2,3]", "positive"),
        (
            "y_axis=options(logarithmic=true)",
            "low=[-1,1],high=[2,3]",
            "positive",
        ),
        ("y_axis=options(categorical=true)", "y=[2,3]", "categorical"),
        ("stacked=true", "y=[2,3]", "bars"),
    ] {
        reject(
            &format!("draw chart([0,0],[100,60],{axis}) | area(x=[0,1],{columns});"),
            part,
        );
    }
    reject(
        "draw chart([0,0],[100,60],x_axis=options(categorical=true)) | scatter(x=['B','A'],y=[1,2]) | area(x=['A','B'],y=[1,2]);",
        "row 2",
    );
    reject(
        "draw chart([0,0],[100,60]) | line(x=[1,2],y=[2,3],low=[1,2]);",
        "low",
    );
}

#[test]
fn columnar_and_record_errors_identify_the_same_bad_endpoint() {
    let t = "x\tvalue\tlo\n1\t3\t1\n2\t4\t5\n3\t6\t4\n";
    let src = "draw chart([0,0],[100,60])\n | area(data=@s,x='x',low='lo',\n    high='value');";
    for source in [
        table::read(t).unwrap().rows,
        Var::Columns("s".into(), table::read_columns(t).unwrap()),
    ] {
        let ds = compile_with(src, &Vars::from([("s".into(), source)])).unwrap_err();
        assert_eq!((ds[0].line, ds[0].col), (3, 5));
        assert!(ds[0].msg.contains("row 2"));
    }
}

#[test]
#[ignore = "checks both endpoints of a million-row area and the shared row limit"]
fn million_numeric_intervals_keep_both_edges_and_charge_other_series() {
    use std::fmt::Write;
    let mut data = String::from("x\tlo\thi\n");
    let n = 1_000_000;
    for i in 0..n {
        writeln!(
            data,
            "{i}\t{}\t{}",
            if i % 1000 == 100 { 0 } else { 20 },
            if i % 1000 == 800 { 100 } else { 80 }
        )
        .unwrap();
    }
    let vars = Vars::from([
        (
            "s".into(),
            Var::Columns("s".into(), table::read_columns(&data).unwrap()),
        ),
        (
            "one".into(),
            Var::Columns("one".into(), table::read_columns("x\ty\n0\t1\n").unwrap()),
        ),
    ]);
    drop(data);
    let src = "draw chart([0,0],[1000,100],x_axis=options(min=0,max=1000000))
        | area(data=@s,x='x',low='lo',high='hi')";
    let fig = compile_with(&format!("{src};"), &vars).unwrap();
    let faces = polygons(&fig);
    assert_eq!(faces.len(), 1);
    let pts = faces[0].0;
    assert_eq!(pts.len(), 2 * n);
    for i in 0..n {
        let x = i as f32 / 1000.;
        point(pts[i], x, if i % 1000 == 800 { 100. } else { 80. });
        point(
            pts[2 * n - 1 - i],
            x,
            if i % 1000 == 100 { 0. } else { 20. },
        );
    }
    // Only the visible steps and their boundary intersections need storage.
    let zoom = src
        .replace("min=0", "min=0,window=[500795,500805]")
        .replace("low='lo'", "low='lo',interpolate='step-mid'");
    let clipped = compile_with(&format!("{zoom};"), &vars).unwrap();
    let visible = clipped
        .items
        .iter()
        .find_map(|it| {
            let Item::Clip { items, .. } = it else {
                return None;
            };
            items.iter().find_map(|item| match item {
                Item::Line {
                    pts, closed: true, ..
                } => Some(pts),
                _ => None,
            })
        })
        .unwrap();
    assert!(visible.len() < 80);
    for x in [450., 500., 550.] {
        assert!(visible.iter().any(|p| p.x == x && p.y == 100.));
    }
    let errors = compile_with(
        &format!("{src}\n  | scatter(data=@one,x='x',y='y');"),
        &vars,
    )
    .unwrap_err();
    assert!(
        errors
            .iter()
            .any(|d| d.line == 3 && d.msg.contains("1000000 rows")),
        "{errors:?}"
    );
}
