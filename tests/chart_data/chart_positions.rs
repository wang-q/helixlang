//! Category-relative positions belong to the axis, even when a layer is sparse.
use helixlang::{Figure, Item, P, Var, Vars, compile, compile_with, svg, table};

const CHART: &str = "draw chart([0,0],[200,120],
    x_axis=options(categorical=['Jan','Feb'],dodge=['A','B']),
    y_axis=options(min=0,max=6))";
const A: &str = " | bar(x=['Jan','Feb'],y=[2,3],fill='accent',dodge='A')";
const B: &str = " | bar(x=['Jan','Feb'],y=[4,5],fill='warm',dodge='B')";
const POINTS: &str = " | scatter(x=['Jan','Feb'],y=[4,5],error=[0.5,0.5],dodge='B',
    labels=['JanB','FebB'],r=3,stroke='text',fill='paper')";

fn centers(fig: &Figure) -> Vec<P> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Circle { center, .. } => Some(*center),
            _ => None,
        })
        .collect()
}

fn blocks(fig: &Figure) -> Vec<(P, P)> {
    fig.items
        .iter()
        .filter_map(|item| match item {
            Item::Line {
                closed: true, pts, ..
            } => Some((pts[0], pts[2])),
            _ => None,
        })
        .collect()
}

fn close(a: P, b: P) -> bool {
    (a.x - b.x).abs() < 0.001 && (a.y - b.y).abs() < 0.001
}

fn segment(fig: &Figure, a: P, b: P) {
    assert!(fig.items.iter().any(|item| matches!(item,Item::Line{pts,..} if pts.len()==2 && close(pts[0],a) && close(pts[1],b))),
        "missing segment {a:?} to {b:?}");
}

fn label(fig: &Figure, name: &str) -> P {
    fig.items
        .iter()
        .find_map(|item| match item {
            Item::Text { pos, text, .. } if text == name => Some(*pos),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing label {name}"))
}

#[test]
fn a_layer_or_a_whole_chart_can_omit_the_first_group() {
    let jan = (P::new(50., 0.), P::new(90., 80.));
    let feb = (P::new(150., 0.), P::new(190., 100.));
    for bars in [
        format!("{A}{B}"),
        format!("{B}{A}"),
        B.to_owned(),
        B.replace("'Jan','Feb'", "'Feb','Jan'")
            .replace("4,5", "5,4"),
    ] {
        let fig = compile(&format!("{CHART}{bars}{POINTS};")).unwrap();
        let rects = blocks(&fig);
        assert!(rects.contains(&jan) && rects.contains(&feb), "{rects:?}");
        assert_eq!(centers(&fig), [P::new(70., 80.), P::new(170., 100.)]);
        for (x, y, name) in [(70., 80., "JanB"), (170., 100., "FebB")] {
            segment(&fig, P::new(x, y - 10.), P::new(x, y + 10.));
            segment(&fig, P::new(x - 3., y + 10.), P::new(x + 3., y + 10.));
            let p = label(&fig, name);
            assert_eq!(p.x, x);
            assert!(p.y > y + 10.);
        }
    }
    let src = format!("{CHART}{A} | bar(x=['Feb'],y=[5],dodge='B'){POINTS};");
    let fig = compile(&src).unwrap();
    assert_eq!(blocks(&fig).len(), 3);
    assert!(blocks(&fig).contains(&feb));
    let inverted = compile(&src.replace("['A','B']", "['B','A']")).unwrap();
    assert_eq!(centers(&inverted), [P::new(30., 80.), P::new(130., 100.)]);
    let wide = compile(&src.replace("200,120", "400,120")).unwrap();
    assert_eq!(centers(&wide), [P::new(140., 80.), P::new(340., 100.)]);
}

#[test]
fn lines_bands_and_undodged_means_share_the_category_axis() {
    let fig=compile(&format!("{CHART}{B}
        | line(x=['Jan','Feb'],y=[2,3],error=[1,1],fill='accent',dodge='A',labels=['A1','A2'])
        | line(x=['Jan','Feb'],y=[3,4],stroke='text')
        | scatter(x=['Feb'],y=[4],r=2);")).unwrap();
    segment(&fig, P::new(30., 40.), P::new(130., 60.));
    segment(&fig, P::new(50., 60.), P::new(150., 80.));
    assert_eq!(centers(&fig), [P::new(150., 80.)]);
    assert_eq!(label(&fig, "A1").x, 30.);
    assert_eq!(label(&fig, "A2").x, 130.);
    assert!(
        fig.items
            .iter()
            .any(|item| matches!(item,Item::Line{pts,closed:true,..}
        if pts==&[P::new(30.,60.),P::new(130.,80.),P::new(130.,40.),P::new(30.,20.)]))
    );
}

#[test]
fn horizontal_points_errors_and_labels_follow_the_value_axis() {
    let src = "draw chart([0,0],[200,200],y_axis=options(categorical=['Jan','Feb'],dodge=['A','B']),
        x_axis=options(min=-5,max=5))
        | bar(y=['Jan','Feb'],x=[-2,3],dodge='B',labels=['minus','plus'])
        | scatter(y=['Jan','Feb'],x=[-2,3],low=[-4,2],high=[-1,3.5],
            r=4,dodge='B',labels=['left','right']);";
    let fig = compile(src).unwrap();
    let bars = blocks(&fig);
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].0, P::new(100., 110.));
    assert!(close(bars[0].1, P::new(60., 150.)));
    assert_eq!(bars[1], (P::new(100., 10.), P::new(160., 50.)));
    let dots = centers(&fig);
    assert!(close(dots[0], P::new(60., 130.)));
    assert_eq!(dots[1], P::new(160., 30.));
    segment(&fig, P::new(20., 130.), P::new(80., 130.));
    segment(&fig, P::new(140., 30.), P::new(170., 30.));
    segment(&fig, P::new(170., 27.), P::new(170., 33.));
    assert!(label(&fig, "left").x < 20. && label(&fig, "right").x > 170.);
    assert!(label(&fig, "minus").x < 60. && label(&fig, "plus").x > 160.);
    assert_eq!(label(&fig, "minus").y, label(&fig, "left").y);
    let symmetric =
        compile(&src.replace("low=[-4,2],high=[-1,3.5]", "error=[2,1]")).unwrap();
    segment(&symmetric, P::new(20., 130.), P::new(100., 130.));
    segment(&symmetric, P::new(140., 30.), P::new(180., 30.));
}

#[test]
fn absolute_intervals_and_text_can_come_from_records() {
    let t = table::read("month\tv\ta\tb\tname\nJan\t4\t1\t5.5\tBase\nFeb\t5\t3\t6\tTop")
        .unwrap()
        .rows;
    let vars = Vars::from([("t".into(), t)]);
    let src = format!(
        "{CHART} | bar(data=@t,x='month',y='v',dodge='B',labels='name')
        | scatter(data=@t,x='month',y='v',low='a',high='b',dodge='B',r=2);"
    );
    let fig = compile_with(&src, &vars).unwrap();
    segment(&fig, P::new(70., 20.), P::new(70., 110.));
    assert_eq!(label(&fig, "Base").x, 70.);
    assert_eq!(label(&fig, "Top").x, 170.);
    assert!(
        compile_with(&src.replace("labels='name'", "labels='missing'"), &vars)
            .unwrap_err()[0]
            .msg
            .contains("missing")
    );
    let direct = compile(&format!(
        "{CHART} | bar(x=['Jan','Feb'],y=[4,5],dodge='B',labels=['Base','Top'])
        | scatter(x=['Jan','Feb'],y=[4,5],low=[1,3],high=[5.5,6],dodge='B',r=2);"
    ))
    .unwrap();
    assert_eq!(svg::to_svg(&fig), svg::to_svg(&direct));
}

#[test]
fn numeric_intervals_determine_the_domain_including_on_log_scales() {
    let src="draw chart([0,0],[200,120],x_axis=options(min=0,max=2),y_axis=options(logarithmic=true))
        | scatter(x=[1],y=[10],low=[1],high=[1000],r=3);";
    let fig = compile(src).unwrap();
    segment(&fig, P::new(100., 0.), P::new(100., 120.));
    assert_eq!(centers(&fig), [P::new(100., 40.)]);
    let data = "x\ty\tlo\thi\n1\t10\t1\t1000";
    let vars = Vars::from([(
        "t".into(),
        Var::Columns("t".into(), table::read_columns(data).unwrap()),
    )]);
    let col = src.replace(
        "x=[1],y=[10],low=[1],high=[1000]",
        "data=@t,x='x',y='y',low='lo',high='hi'",
    );
    assert_eq!(
        svg::to_svg(&fig),
        svg::to_svg(&compile_with(&col, &vars).unwrap())
    );
    for bad in [
        src.replace("low=[1]", "low=[0]"),
        src.replace("logarithmic=true", "max=500"),
    ] {
        assert!(compile(&bad).is_err(), "{bad}");
    }
}

#[test]
fn invalid_group_references_and_columns_are_rejected() {
    let src = format!("{CHART}{A}{B}{POINTS};");
    for (from, to, expected) in [
        ("['A','B']", "[]", "dodge"),
        ("['A','B']", "['A','A']", "Duplicate"),
        ("['A','B']", "['A',' ']", "dodge"),
        ("['A','B']", "['A',1]", "dodge"),
        ("['A','B']", "'A'", "dodge"),
        (",dodge=['A','B']", "", "dodge"),
        (",dodge='A'", "", "dodge"),
        ("dodge='A'", "dodge='B'", "Duplicate"),
        ("dodge='A'", "dodge='X'", "X"),
        ("x_axis=", "stacked=true,x_axis=", "stacked"),
        ("JanB','FebB", "JanB", "length"),
        ("'FebB'", "3", "row 2"),
        ("'FebB'", "' '", "row 2"),
        ("error=[0.5,0.5]", "low=[1,2]", "high"),
        ("error=[0.5,0.5]", "high=[5,6]", "low"),
        (
            "error=[0.5,0.5]",
            "low=[1,2],high=[5,6],error=[1,1]",
            "error",
        ),
        ("error=[0.5,0.5]", "low=[1,2],high=[5,4]", "row 2"),
        ("error=[0.5,0.5]", "low=[1,6],high=[5,6]", "row 2"),
        ("error=[0.5,0.5]", "low=[1,null],high=[5,6]", "row 2"),
        ("error=[0.5,0.5]", "low=[1],high=[5,6]", "length"),
    ] {
        let bad = src.replace(from, to);
        assert_ne!(bad, src);
        let errors = compile(&bad).unwrap_err();
        assert!(
            errors.iter().any(|e| e.msg.contains(expected)),
            "{bad}\n{errors:?}"
        );
    }
    for bad in [
        "draw chart([0,0],[200,120],x_axis=options(dodge=['B'])) | scatter(x=[1],y=[1]);",
        "draw chart([0,0],[200,120]) | scatter(x=[1],y=[1],labels=['a']);",
        "draw chart([0,0],[200,120]) | line(x=[1],y=[1],dodge='B');",
        "draw chart([0,0],[200,120],y_axis=options(categorical=true,dodge=['A'])) | line(x=[1],y=['Jan'],dodge='A');",
        "draw chart([0,0],[200,120],x_axis=options(categorical=true,dodge=['A'])) | area(x=['Jan','Feb'],y=[1,2],dodge='A');",
    ] {
        assert!(compile(bad).is_err(), "{bad}");
    }
}

#[test]
fn names_labels_and_marker_extents_are_independent_of_legend_text() {
    let src="draw chart([0,0],[100,200],x_axis=options(categorical=true,dodge=['#x','#y']),y_axis=options(min=0,max=10))
        | scatter(x=['Jan'],y=[4],dodge='#y',r=18,fill='warm',labels=['here'],legend='same',legend_key=['key','y'])
        | scatter(x=['Jan'],y=[4],dodge='#x',r=2,fill='warm',labels=['there'],legend='same',legend_key=['key','x']);";
    let fig = compile(src).unwrap();
    let here = label(&fig, "here");
    let there = label(&fig, "there");
    assert_eq!([here.x, there.x], [70., 30.]);
    assert!(here.y - there.y >= 15.99);
    assert_eq!(
        fig.items
            .iter()
            .filter(|item| matches!(item,Item::Text{text,..} if text=="same"))
            .count(),
        2
    );
    let src = src.replace(
        "dodge='#x',r=2,fill='warm'",
        "dodge='#x',mark=group([circle([0,12],6,fill='accent',stroke='none')])",
    );
    let fig = compile(&src).unwrap();
    assert!(label(&fig, "there").y > 98.);
}

#[test]
fn data_labels_are_painted_after_later_stacked_segments_and_keep_their_sources() {
    let src = "draw chart([0,0],[200,120],stacked=true,x_axis=options(categorical=true))
        | bar(x=['A'],y=[2],fill='accent',labels=['Base'])
        | bar(x=['A'],y=[3],fill='warm',labels=['Top']);";
    let mapped = helixlang::compile_with_source_map(
        src,
        &Vars::new(),
        helixlang::Font::builtin(),
    )
    .unwrap();
    let fig = mapped.figure();
    let last_bar = fig
        .items
        .iter()
        .rposition(|it| matches!(it, Item::Line { closed: true, .. }))
        .unwrap();
    for (name, line) in [("Base", 2), ("Top", 3)] {
        let index = fig
            .items
            .iter()
            .position(|it| matches!(it,Item::Text{text,..} if text==name))
            .unwrap();
        assert!(index > last_bar, "the next bar hides {name}");
        assert_eq!(mapped.origins()[index].line, line);
    }
    assert!(!fig.items.iter().any(|i| matches!(i, Item::Clip { .. })));
    assert_eq!(svg::to_svg(&compile(src).unwrap()), svg::to_svg(fig));
}

#[test]
fn labels_clear_the_visible_edge_of_thick_interval_caps() {
    for series in [
        "scatter(x=['A','B'],y=[1,-1],r=2,error=[2,2],stroke='text',width=20,labels=['MAX','MIN'])",
        "scatter(x=['A','B'],y=[1,-1],r=2,low=[0,-3],high=[3,0],stroke='text',width=20,labels=['MAX','MIN'])",
    ] {
        let src = format!(
            "draw chart([0,0],[200,200],x_axis=options(categorical=true),y_axis=options(min=-5,max=5)) | {series};"
        );
        let fig = compile(&src).unwrap();
        let bounds = |name| {
            let t = fig
                .items
                .iter()
                .find(|i| matches!(i,Item::Text{text,..} if text==name))
                .unwrap();
            helixlang::bounds_of(std::slice::from_ref(t), &fig.font).unwrap()
        };
        assert!(
            (bounds("MAX").min.y - 174.).abs() < 0.01,
            "{series}: {:?}",
            bounds("MAX")
        );
        assert!(
            (bounds("MIN").max.y - 26.).abs() < 0.01,
            "{series}: {:?}",
            bounds("MIN")
        );
    }
}

fn text_bounds(fig: &Figure, label: &str) -> helixlang::Bounds {
    let t = fig
        .items
        .iter()
        .find(|it| matches!(it, Item::Text { text, .. } if text == label))
        .unwrap();
    helixlang::bounds_of(std::slice::from_ref(t), &fig.font).unwrap()
}

#[test]
fn endpoint_labels_make_room_for_categories_titles_and_the_whole_legend() {
    let src = "draw chart([0,0],[220,100],x_axis=options(min=-3,max=10),
        y_axis=options(categorical=true,title='Region'))
        | bar(y=['East','West','North','South'],x=[10,-3,6,4],
            labels=['10.0 units','-3','6.0','4.0'],legend='Output',fill='accent');";
    let f = compile(src).unwrap();
    let a = text_bounds(&f, "-3");
    let b = text_bounds(&f, "10.0 units");
    let names = text_bounds(&f, "West");
    assert!(a.min.x - names.max.x >= 3.99, "{a:?} {names:?}");
    assert!(a.max.x <= -8.99, "{a:?}");
    let near = compile(&src.replace("min=-3,max=10", "min=-3.4,max=10")).unwrap();
    assert!(text_bounds(&near, "-3").max.x <= -8.99);
    assert!(text_bounds(&f, "Region").max.x < text_bounds(&f, "South").min.x);
    assert!(text_bounds(&f, "Output").min.x > b.max.x + 23.);
    assert!(blocks(&f).last().unwrap().0.x >= b.max.x + 3.99);
    assert_eq!(blocks(&f)[0].1.x, 220.);
    let full = compile(&src.replace("min=-3,max=10", "min=-6,max=18")).unwrap();
    assert_eq!(blocks(&full).last().unwrap().0.x, 236.);
    assert_eq!(label(&full, "West").x, -9.);
    let rotated = compile(&format!("draw group(rotate=90){{{src}}}")).unwrap();
    assert!(
        text_bounds(&rotated, "-3").min.y - text_bounds(&rotated, "West").max.y >= 3.99
    );

    let v = "draw chart([0,0],[220,100],
        x_axis=options(categorical=true,autorotate=true,title='Region'),
        y_axis=options(min=-3,max=0))
        | bar(x=['East','West','North','South'],y=[-3,-2,-1,-2],labels=['low','b','c','d']);";
    for s in [v.to_string(), v.replace("220,100", "80,100")] {
        let f = compile(&s).unwrap();
        assert!(text_bounds(&f, "low").max.y <= -8.99);
        assert!(text_bounds(&f, "low").min.y - text_bounds(&f, "East").max.y >= 3.99);
        assert!(text_bounds(&f, "Region").max.y < text_bounds(&f, "South").min.y);
    }
}

#[test]
fn inspect_each_chart_once_and_keep_every_label() {
    let one = "draw chart([0,0],[240,140],
        x_axis=options(categorical=true),y_axis=options(min=0,max=6))
        | scatter(x=['A','A','A'],y=[1,1,1],labels=['first','second','third']);";
    let run = helixlang::execute(&format!("draw group(at=[10,20]) {{ {one} }}\n{one}"))
        .unwrap();
    assert_eq!(run.label_overlaps().len(), 2);
    for d in run.label_overlaps() {
        assert!(d.msg.contains("series 1 row") && d.msg.contains("and series 1 row"));
    }
    for label in ["first", "second", "third"] {
        assert_eq!(
            run.figure
                .items
                .iter()
                .filter(|i| matches!(i, Item::Text { text, .. } if text == label))
                .count(),
            2
        );
    }
    let unambiguous = one.replace("[1,1,1]", "[1,3,5]");
    assert!(
        helixlang::execute(&unambiguous)
            .unwrap()
            .label_overlaps()
            .is_empty()
    );
}

#[test]
fn hidden_or_inner_axis_labels_do_not_reserve_outer_space() {
    let base = "draw chart([0,0],[200,120],x_axis=options(categorical=true),
        y_axis=options(min=-10,max=5,window=[-4,4]))
        | scatter(x=['A','B'],y=[-1,0],low=[-9,0],high=[1,1],r=6,labels=['h','v']);";
    let f = compile(base).unwrap();
    assert!(
        !f.items
            .iter()
            .any(|i| matches!(i, Item::Text { text, .. } if text == "h"))
    );
    let moved = compile(&base.replace("-9,0", "-4,0")).unwrap();
    assert!(label(&moved, "A").y < label(&f, "A").y);
    assert!(text_bounds(&moved, "h").min.y - text_bounds(&moved, "A").max.y >= 3.99);
    let inner =
        compile(&base.replace("categorical=true", "categorical=true,inner=true"))
            .unwrap();
    assert_eq!(label(&f, "v"), label(&inner, "v"));
}
