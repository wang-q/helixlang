//! Area and color are independent of the point's position and paint order.
use helixlang::{
    Figure, Item, P, Paint, Style, Var, Vars, bounds_of, compile, compile_with, pdf,
    svg, table,
};

const DATA: &str = "x\ty\tn\tt\n1\t1\t1\t-2\n2\t3\t4\t0\n3\t2\t9\t2";
const CHART: &str = "draw chart([0,0],[220,120],x_axis=options(min=0,max=4),y_axis=options(min=0,max=4))";
const MAPPED: &str = "magnitude='n',max=9,r=12,tone='t',domain=[-2,2],palette=['#2867a5','#e8e5d7','#be4e36']";

fn columns(data: &str) -> Vars {
    Vars::from([(
        "d".into(),
        Var::Columns("d".into(), table::read_columns(data).unwrap()),
    )])
}
fn disks(fig: &Figure) -> Vec<(P, f32, Style)> {
    fig.items
        .iter()
        .filter_map(|it| match it {
            Item::Circle { center, r, style } => Some((*center, *r, style.clone())),
            _ => None,
        })
        .collect()
}
fn ink(style: &Style) -> String {
    let Some(Paint::Solid(c)) = style.fill else {
        panic!("Expected solid fill")
    };
    c.hex()
}

#[test]
fn three_stations_keep_their_counts_and_temperatures_in_every_input_form() {
    let src = format!("{CHART} | scatter(data=@d,x='x',y='y',{MAPPED});");
    let rows = Vars::from([("d".into(), table::read(DATA).unwrap().rows)]);
    let fig = compile_with(&src, &rows).unwrap();
    let expected = [
        (P::new(55., 30.), 4., "#2867a5"),
        (P::new(110., 90.), 8., "#e8e5d7"),
        (P::new(165., 60.), 12., "#be4e36"),
    ];
    let pts = disks(&fig);
    assert_eq!(pts.len(), 3);
    for ((p, r, style), (q, s, c)) in pts.iter().zip(expected) {
        assert_eq!((*p, *r), (q, s));
        assert_eq!(ink(style), c);
        assert!(style.stroke.is_none());
    }
    let direct = src
        .replace("data=@d,x='x',y='y'", "x=[1,2,3],y=[1,3,2]")
        .replace("'n'", "[1,4,9]")
        .replace("'t'", "[-2,0,2]");
    for other in [
        compile(&direct).unwrap(),
        compile_with(&src, &columns(DATA)).unwrap(),
        compile(
            &direct
                .replace("| scatter(", "| scatter(options(")
                .replace(");", "));"),
        )
        .unwrap(),
        compile(
            &direct
                .replace("| scatter(", "| scatter(style=options(")
                .replace(");", "));"),
        )
        .unwrap(),
        compile(
            &direct
                .replace("draw chart", "draw concat(chart")
                .replace(" | scatter(", ",[['items',[['scatter',options(")
                .replace(");", ")]]]]);"),
        )
        .unwrap(),
    ] {
        assert_eq!(svg::to_svg(&fig), svg::to_svg(&other));
    }
}

#[test]
fn zero_retains_axis_extent_and_error_bars_but_leaves_no_marker() {
    let a=compile("draw chart([0,0],[100,80]) | scatter(x=[0,1,2],y=[1,2,3],r=8,magnitude=[0,1,4]);").unwrap();
    let b = disks(&a);
    assert_eq!(b.len(), 2);
    assert_eq!((b[0].0, b[0].1), (P::new(50., 40.), 4.));
    assert_eq!(b[1].1, 8.);
    let e=compile("draw chart([0,0],[100,80]) | scatter(x=[0,2],y=[2,3],r=7,magnitude=[0,0],error=[1,0],stroke='#123456');").unwrap();
    assert!(disks(&e).is_empty());
    assert_eq!(e.items.iter().filter(|i|matches!(i,Item::Line{style,..} if style.stroke.is_some_and(|s|s.hex()=="#123456"))).count(),3);
    let z = "x\ty\tn\n1\t2\t0\n1\t2\t0";
    let src = "draw chart([0,0],[100,80]) | scatter(data=@d,x='x',y='y',magnitude='n');";
    let fig = compile_with(src, &columns(z)).unwrap();
    assert!(!fig.items.iter().any(|i| matches!(i, Item::Markers(_))));
}

#[test]
fn a_large_middle_disk_sets_the_bounds_and_keeps_its_neighbors() {
    let input =
        "x\ty\tn\tt\n0\t1\t1\t10\n1\t2\t0\t11\n2\t2\t400\t12\n2\t2\t1\t11\n4\t3\t1\t14";
    let src = "draw chart([0,0],[100,80]) | scatter(data=@d,x='x',y='y',magnitude='n',r=100,tone='t',domain=[10,14],palette=[alpha('#000000',0.2),alpha('#ffffff',0.8)],stroke='warm',width=2);";
    let fig = compile_with(src, &columns(input)).unwrap();
    let batch = fig
        .items
        .iter()
        .find(|item| matches!(item, Item::Markers(_)))
        .unwrap();
    let bounds = bounds_of(std::slice::from_ref(batch), &fig.font).unwrap();
    assert_eq!(
        (bounds.min, bounds.max),
        (P::new(-51., -61.), P::new(151., 141.))
    );
    let Item::Markers(batch) = batch else {
        unreachable!()
    };
    assert_eq!(batch.centers().len(), 4);
    assert_eq!(batch.centers()[1], batch.centers()[2]);
    let filled = batch
        .paths()
        .map(|p| match p {
            Item::Circle { style, .. } => ink(&style),
            _ => panic!(),
        })
        .collect::<Vec<_>>();
    assert_eq!(filled, ["#00000033", "#80808080", "#40404059", "#ffffffcc"]);
    let rows = Vars::from([("d".into(), table::read(input).unwrap().rows)]);
    for transform in ["scale=1", "rotate=37", "scale=-2", "opacity=0.5"] {
        let text = format!("draw group({transform}) {{ {src} }}");
        let a = compile_with(&text, &rows).unwrap();
        let b = compile_with(&text, &columns(input)).unwrap();
        assert_eq!(a.size(), b.size());
        assert_eq!(svg::to_svg(&a), svg::to_svg(&b));
        assert_eq!(pdf::to_pdf(&a).unwrap(), pdf::to_pdf(&b).unwrap());
        #[cfg(feature = "png")]
        assert_eq!(
            helixlang::png::to_png(&a, 1).unwrap(),
            helixlang::png::to_png(&b, 1).unwrap()
        );
    }
}

#[test]
fn a_fixed_circle_uses_the_same_ink_and_radius_in_the_key() {
    let fig=compile(&format!("{CHART} | scatter(x=[2],y=[2],r=20,fill='#ffcc88',stroke='#008844',width=3,legend='Class') | scatter(x=[3],y=[3],r=11,fill='none',stroke='accent',legend='B');")).unwrap();
    let pts = disks(&fig);
    assert_eq!(pts.len(), 4);
    assert_eq!(pts[0].1, 20.);
    assert_eq!(&pts[0].1, &pts[1].1);
    assert_eq!(pts[0].2.fill, pts[1].2.fill);
    assert_eq!(pts[0].2.stroke, pts[1].2.stroke);
    assert_eq!(pts[0].2.stroke.unwrap().hex(), "#008844");
    assert_eq!(ink(&pts[0].2), "#ffcc88");
    assert_eq!(pts[0].2.width, 3.);
    assert_eq!(pts[2].2.fill, None);
    assert!(pts[1].0.y - pts[3].0.y > 33.);
    let text = fig
        .items
        .iter()
        .find_map(|i| match i {
            Item::Text { pos, text, .. } if text == "Class" => Some(pos),
            _ => None,
        })
        .unwrap();
    assert!(text.x > pts[1].0.x + 21.5);
    let b=compile(&format!("{CHART} | scatter(x=[1,2],y=[3,2],r=5,stroke='warm',legend_key=['site','S']) | line(x=[1,2],y=[3,2],legend='S',legend_key=['site','S']);")).unwrap();
    assert_eq!(disks(&b).len(), 3);
}

#[test]
fn malformed_or_misplaced_channels_report_the_first_bad_row() {
    for (keys, msg) in [
        ("magnitude=[1,-1]", "row 2"),
        ("magnitude=[1,2],max=1", "row 2"),
        ("magnitude=[1]", "length"),
        ("magnitude=[1,null]", "row 2"),
        ("magnitude=[1,1/0]", "row 2"),
        ("magnitude=[0,0],max=0", "max"),
        ("max=2", "magnitude"),
        ("r=0", "r"),
        ("r=[1,2]", "r"),
        ("r=-2", "r"),
        ("r=1e-100", "r"),
        ("magnitude=[1e-200,1e300]", "row 1"),
        ("mark='Square',r=5", "Circle"),
        ("mark=group([circle([0,0],1)]),magnitude=[1,2]", "Circle"),
        ("tone=[0,1]", "domain"),
        ("domain=[0,1]", "tone"),
        ("tone=[0,2],domain=[0,1],palette=['warm','accent']", "row 2"),
        (
            "tone=[1,1],domain=[1,1],palette=['warm','accent']",
            "domain",
        ),
        (
            "tone=[1,1],domain=[1,2,3],palette=['warm','accent']",
            "domain",
        ),
        ("tone=[0,1],domain=[0,1],palette=['warm']", "palette"),
        (
            "tone=[0,1],domain=[0,1],palette=['warm','wrong']",
            "palette",
        ),
        (
            "tone=[0,1],domain=[0,1],palette=['warm','accent'],fill='bg'",
            "fill",
        ),
        (
            "tone=[0,1],domain=[0,1],palette=['warm','accent'],legend='A'",
            "legend",
        ),
        ("magnitude=[1,2],legend_key=['a','b']", "legend"),
        ("r=2,fill='none',stroke='none'", "visible"),
    ] {
        let text = format!("{CHART}\n | scatter(x=[1,2],y=[1,2],{keys});");
        let errors = compile(&text).unwrap_err();
        assert!(
            errors.iter().any(|d| d.line == 2 && d.msg.contains(msg)),
            "{keys} {errors:?}"
        );
    }
    for name in ["magnitude", "tone"] {
        let src = format!(
            "{CHART} | scatter(data=@d,x='x',y='y',{name}='missing',domain=[0,1],palette=['warm','accent']);"
        );
        let src = if name == "magnitude" {
            src.replace(",domain=[0,1],palette=['warm','accent']", "")
        } else {
            src
        };
        for vars in [
            columns(DATA),
            Vars::from([("d".into(), table::read(DATA).unwrap().rows)]),
        ] {
            assert!(
                compile_with(&src, &vars)
                    .unwrap_err()
                    .iter()
                    .any(|e| e.msg.contains("missing"))
            );
        }
    }
    for keys in [
        "magnitude=[1,2]",
        "tone=[1,2]",
        "palette=['warm','accent']",
        "domain=[1,2]",
    ] {
        for kind in ["line", "area"] {
            assert!(
                compile(&format!("{CHART} | {kind}(x=[1,2],y=[1,2],{keys});")).is_err()
            );
        }
    }
}

#[test]
#[ignore = "checks every radius, center and color in a million-row input"]
fn million_mapped_circles_use_one_batch_in_input_order() {
    use std::fmt::Write;
    let mut data = String::from("x\ty\tn\tt\n");
    for i in 0..1_000_000 {
        let r = 1 + i % 4;
        writeln!(data, "{}\t{}\t{}\t{}", i % 1000, i / 1000, r * r, i % 3).unwrap();
    }
    let vars = columns(&data);
    let src = "draw chart([0,0],[999,999]) | scatter(data=@d,x='x',y='y',magnitude='n',max=16,r=4,tone='t',domain=[0,2],palette=['#000000','#dd0000','#ffffff']);";
    let fig = compile_with(src, &vars).unwrap();
    let mut batches = fig.items.iter().filter_map(|it| match it {
        Item::Markers(b) => Some(b),
        _ => None,
    });
    let batch = batches.next().unwrap();
    assert!(batches.next().is_none());
    assert_eq!(batch.paths().len(), 1_000_000);
    for (i, item) in batch.paths().enumerate() {
        let Item::Circle { center, r, style } = item else {
            panic!()
        };
        assert!(
            (center.x - (i % 1000) as f32).abs() < 0.001
                && (center.y - (i / 1000) as f32).abs() < 0.001
        );
        assert_eq!(r, (1 + i % 4) as f32);
        assert_eq!(ink(&style), ["#000000", "#dd0000", "#ffffff"][i % 3]);
    }
    let mut vars = vars;
    vars.insert(
        "last".into(),
        Var::Columns("last".into(), table::read_columns("x\ty\n1\t2").unwrap()),
    );
    let overflow =
        format!("{src}\ndraw chart([0,0],[50,50])|scatter(data=@last,x='x',y='y');");
    assert!(
        compile_with(&overflow, &vars)
            .unwrap_err()
            .iter()
            .any(|e| e.msg.contains("1000000"))
    );
}

#[test]
fn opposite_extreme_stops_still_mix_at_the_midpoint() {
    let source = format!(
        "{CHART} | scatter(x=[1,2,3],y=[1,2,3],tone=[-1e308,0,1e308],domain=[-1e308,1e308],palette=['#000000','#ffffff']);"
    );
    let colors = disks(&compile(&source).unwrap())
        .into_iter()
        .map(|(_, _, s)| ink(&s))
        .collect::<Vec<_>>();
    assert_eq!(colors, ["#000000", "#808080", "#ffffff"]);
}

#[test]
fn a_column_and_records_share_a_noncentral_neutral_color() {
    let input = "x\ty\tn\tt\n1\t1\t1\t-2\n2\t3\t4\t0\n3\t2\t9\t9";
    let src = format!("{CHART} | scatter(data=@d,x='x',y='y',{MAPPED});")
        .replace("[-2,2]", "[-2,0,9]");
    let data = Vars::from([("d".into(), table::read(input).unwrap().rows)]);
    let fig = compile_with(&src, &data).unwrap();
    assert_eq!(ink(&disks(&fig)[1].2), "#e8e5d7");
    assert_eq!(
        svg::to_svg(&fig),
        svg::to_svg(&compile_with(&src, &columns(input)).unwrap())
    );
    let bad = src.replace("[-2,0,9]", "[-2,0,8]");
    let ds = compile_with(&bad, &columns(input)).unwrap_err();
    assert!(ds[0].msg.contains("row 3"));
}
