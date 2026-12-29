//! Panel placement uses measured ink on either side of each local origin.
use helixlang_engine::{
    Figure, Font, Item, P, Place, Vars, compile, compile_with_source_map,
};

fn near(x: f32, y: f32) {
    assert!((x - y).abs() < 1e-3, "{x} != {y}");
}

fn at(fig: &Figure, name: &str, anchor: &str) -> P {
    let Place::Shape(s) = fig.names[name] else {
        unreachable!()
    };
    s.anchor(anchor).unwrap()
}

#[test]
fn long_ticks_leave_the_requested_gap_between_actual_frames() {
    let src = "
        options(min=0,max=2,ticks=[0,1,2]) as @axis;
        options(min=0,max=2,ticks=[[0,'Experimental'],[1,'Reference'],[2,'Control']]) as @long;
        (y=>chart([0,0],[180,92],x_axis=@axis,y_axis=@y)
          | scatter(x=[0,1,2],y=[0,1,2],r=4,fill='accent')) as @panel;
        draw group(columns=2,gap=[12,20],at=[50,80],name='both') {
            draw group(name='left',ports=['origin']) {draw point([0,0],'origin'); draw @panel(@axis);}
            draw group(name='right',ports=['origin']) {draw point([0,0],'origin'); draw @panel(@long);}
        }
        draw point(anchor('right','west'),'mark');
        draw line('left.origin','right.origin',name='axis');
        draw point(on_path('axis',1),'last');
    ";
    let f = compile(src).unwrap();
    near(at(&f, "right", "west").x - at(&f, "left", "east").x, 12.);
    near(at(&f, "both", "west").x, at(&f, "left", "west").x);
    assert_eq!(f.names["left.origin"].at(), P::new(50., 80.));
    near(f.names["right.origin"].at().y, 80.);
    assert!(f.names["right.origin"].at().x > 50. + 180. + 70.);
    assert_eq!(f.names["mark"].at(), at(&f, "right", "west"));
    assert_eq!(f.names["last"].at(), f.names["right.origin"].at());
    assert!(!f.names.contains_key("origin"));
}

#[test]
fn maximum_reach_is_shared_by_column_and_row_even_with_a_short_last_row() {
    let f = compile(
        "
        draw group(columns=2,gap=[7,5],at=[2,4]) {
            draw rect([0,0],size=[10,12],name='a');
            draw rect([0,0],size=[20,16],name='b');
            draw rect([0,0],size=[30,10],name='c');
            draw rect([0,0],size=[10,20],name='d');
            draw rect([0,0],size=[10,10],name='e');
        }
    ",
    )
    .unwrap();
    for (name, x, y) in [
        ("a", 2., 4.),
        ("b", 35., 4.),
        ("c", 2., -20.),
        ("d", 35., -20.),
        ("e", 2., -41.),
    ] {
        let p = f.names[name].at();
        near(p.x, x);
        near(p.y, y);
    }
}

#[test]
fn a_translated_cell_moves_the_clip_contents_and_private_names_stay_private() {
    let map = compile_with_source_map(
        "
        draw group(columns=2,gap=10,name='pair',ports=['right.end']) {
            draw circle([0,0],5);
            draw group(opacity=0.5,name='right',ports=['end']) {
                draw rect([-10,-5],[10,5],name='window',stroke='none',fill='none');
                draw group(clip='window') {
                    draw line([-60,0],[60,0]);
                    draw point([10,0],'end');
                }
            }
        }
        draw point('pair.right.end','p');
    ",
        &Vars::new(),
        Font::builtin(),
    )
    .unwrap();
    let f = map.figure();
    assert_eq!(f.names.len(), 3);
    assert_eq!(f.names["p"].at(), P::new(35.5, 0.));
    let Item::Opacity { items, .. } = &f.items[1] else {
        unreachable!()
    };
    let clip = items
        .iter()
        .position(|i| matches!(i, Item::Clip { .. }))
        .unwrap();
    let Item::Clip { region, items } = &items[clip] else {
        unreachable!()
    };
    let Item::Line { pts, .. } = &items[0] else {
        unreachable!()
    };
    near(pts[0].x, -34.5);
    let Item::Line { pts, .. } = region.as_ref() else {
        unreachable!()
    };
    near(pts[0].x, 15.5);
    assert_eq!(map.origins()[1].line, 4);
    assert_eq!(map.origins()[1].children[clip].children[0].line, 7);
}

#[test]
fn a_matrix_respects_the_groups_orientation_and_has_canvas_gaps() {
    let f = compile(
        "draw group([circle([0,0],4,name='a'),circle([0,0],6,name='b')],
        columns=2,gap=4,scale=2,rotate=90,at=[10,20]);",
    )
    .unwrap();
    assert_eq!(f.names["a"].at(), P::new(10., 20.));
    assert_eq!(f.names["b"].at(), P::new(10., 45.));
}

#[test]
fn reject_invalid_cell_counts_unmeasurable_cells_and_conflicts() {
    for (src, part) in [
        ("draw group(columns=1) {}", "empty"),
        ("draw group(columns=2) {draw point([0,0],'p');}", "cell 1"),
        (
            "draw group(columns=2) {draw circle([0,0],2,name='t');draw circle([0,0],1,name='t');}",
            "already taken",
        ),
        ("draw group(columns=1.5) {draw circle([0,0],1);}", "columns"),
        ("draw group(columns=0) {draw circle([0,0],1);}", "columns"),
        (
            "draw group(columns=1,gap=[-1,0]) {draw circle([0,0],1);}",
            "gap",
        ),
        (
            "draw group(columns=1,gap=[0,-2]) {draw circle([0,0],1);}",
            "gap",
        ),
        (
            "draw group(columns=1,gap='x') {draw circle([0,0],1);}",
            "gap",
        ),
        (
            "draw group(columns=1) {draw group(floating=true) {draw circle([0,0],1);}}",
            "cell 1",
        ),
        ("draw group(gap=1) {draw circle([0,0],1);}", "gap"),
    ] {
        let ds = compile(src).expect_err(src);
        assert!(ds.iter().any(|d| d.msg.contains(part)), "{src} {ds:?}");
    }
}

#[test]
fn column_markers_move_in_a_batch() {
    use helixlang_engine::{Var, compile_with, table};
    let vars = Vars::from([(
        "t".into(),
        Var::Columns("t".into(), table::read_columns("x\ty\n0\t1\n1\t2").unwrap()),
    )]);
    let src = "chart([0,0],[100,40]) | scatter(data=@t,x='x',y='y',r=3) as @c;
        draw group([@c,@c],columns=2,gap=11);";
    let f = compile_with(src, &vars).unwrap();
    let centers: Vec<_> = f
        .items
        .iter()
        .filter_map(|i| {
            if let Item::Markers(b) = i {
                Some(b.centers())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(centers.len(), 2);
    for i in 0..2 {
        near(centers[0][i].y, centers[1][i].y);
        near(centers[1][i].x - centers[0][i].x, (f.size().0 + 11.) / 2.);
    }
}

#[test]
#[ignore = "checks a million numeric rows across measured cells in release mode"]
fn cells_and_private_groups_share_one_numeric_row_budget() {
    use helixlang_engine::{Var, compile_with, table};
    let data = format!("x\ty\n{}", "0\t1\n1\t2\n".repeat(250_000));
    let vars = Vars::from([(
        "t".into(),
        Var::Columns("t".into(), table::read_columns(&data).unwrap()),
    )]);
    let src = "
        chart([0,0],[120,80]) | scatter(data=@t,x='x',y='y') as @c;
        draw group(columns=2,gap=10) {
            draw group(ports=[]) {draw @c;}
            draw group(ports=[]) {draw @c;}
        }";
    let f = compile_with(src, &vars).unwrap();
    let batches: Vec<_> = f
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Markers(b) => Some(b.centers()),
            _ => None,
        })
        .collect();
    assert_eq!(batches.len(), 2);
    assert_eq!(batches[0].len() + batches[1].len(), 1_000_000);
    near(batches[1][0].x - batches[0][0].x, (f.size().0 + 10.) / 2.);
    drop(f);
    let errors = compile_with(&format!("{src} draw @c;"), &vars).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|d| d.msg.contains("1000000 rows per figure")),
        "{errors:?}"
    );
}

#[test]
fn reflected_cells_expose_the_first_crossing_in_each_local_direction() {
    let f = compile(
        r#"
        group([
          line([-24,0],[24,0], name="cut",stroke="text_dim"),
          circle([0,0],14,text="X",stroke="accent",name="disk",font=12),
          group([circle([0,0],1.5,fill="warm",stroke="none",name="mark")],
                crossings=["cut","disk"],ports=[]),
          meet("cut","disk",take=1,name="edge")
        ],ports=["disk","edge"]) as @unit;
        draw group(columns=2,gap=20,rotate=90,at=[50,10],name="row",
              ports=["a.edge","b.edge","a.disk","b.disk"]) {
            draw @unit | with(name="a",scale=-2);
            draw @unit | with(name="b",scale=1);
        }
        draw point(anchor("row.a.disk","west"),"start");
        draw point(anchor("row.b.disk","west"),"end");
        draw line("row.a.edge","row.b.edge",stroke="text",dash=[2,3]);
    "#,
    )
    .unwrap();
    // The first cell runs down the page, the second one up. Its origin
    // uses 48.5 below, 20 between frames, and 24.5 above the gap.
    assert_eq!(f.names["row.a.disk"].at(), P::new(50., 10.));
    assert_eq!(f.names["row.b.disk"].at(), P::new(50., 103.));
    assert_eq!(f.names["start"].at(), P::new(50., 38.));
    assert_eq!(f.names["end"].at(), P::new(50., 89.));
    for (i, p) in [(3, "start"), (8, "end")] {
        assert!(
            matches!(f.items[i],Item::Circle {center,..} if center==f.names[p].at())
        );
        assert!(matches!(
            f.items[i - 1],
            Item::Text {
                size: 12.,
                rotate: 90.,
                ..
            }
        ));
    }
    let Item::Line { pts, .. } = f.items.last().unwrap() else {
        panic!("missing connector")
    };
    assert_eq!(pts, &[f.names["start"].at(), f.names["end"].at()]);
    assert_eq!(f.names.len(), 7);
}

#[test]
fn a_duplicate_cell_output_is_reported_once_on_the_second_cell() {
    for scope in ["", ",ports=[]"] {
        let errors = compile(&format!(
            "draw group(columns=2{scope}) {{
    draw rect([0,0],size=[10,10],name='n');
    draw circle([0,0],4,name='n');
}}"
        ))
        .unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].line, 3);
        assert!(errors[0].msg.contains("on line 2"), "{errors:?}");
    }
}

#[test]
fn origin_spacing_is_a_lower_bound_on_measured_panel_distances() {
    let source = "draw group(columns=2,min_step=[16,22],gap=6) {
        draw circle([0,0],3,stroke='none',fill='accent',name='a');
        draw circle([0,0],2,stroke='none',fill='accent',name='b');
        draw circle([0,0],5,stroke='none',fill='accent',name='c');
    }";
    let fig = compile(source).unwrap();
    assert_eq!(fig.names["b"].at(), P::new(16., 0.));
    assert_eq!(fig.names["c"].at(), P::new(0., -22.));
    let large = compile(&source.replace(",3,stroke", ",18,stroke")).unwrap();
    assert_eq!(large.names["b"].at(), P::new(26., 0.));
    assert_eq!(large.names["c"].at(), P::new(0., -29.));
    let rotated =
        compile(&source.replace("min_step=[16,22]", "min_step=22,rotate=90")).unwrap();
    near(rotated.names["b"].at().y, 22.);
    near(rotated.names["c"].at().x, 22.);
    for bad in ["[-1,2]", "[1,-2]", "[1,2,3]", "'1'", "1/0"] {
        assert!(compile(&source.replace("[16,22]", bad)).is_err(), "{bad}");
    }
    assert!(compile(&source.replace("columns=2,", "")).is_err());
}
