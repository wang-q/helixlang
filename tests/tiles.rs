//! Numeric rectangle endpoints must share their projection with other layers.
use helixlang::{Item, P, Paint, compile};
const EXAMPLE: &str = "draw chart([0,0],[210,160]) | tile(x=[0,1,0,1],upper=[1,3,1,3],low=[0,0,2,2],high=[2,2,4,4],tone=[1,1,0,3],domain=[0,3],palette=['#000000','#ffffff']) | scatter(x=[1,3],y=[2,4],r=3,stroke='warm');";
#[test]
fn the_boundary_point_joins_the_last_cell() {
    let fig = compile(EXAMPLE).unwrap();
    let blocks = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Line { pts, style, .. } if style.fill.is_some() => {
                Some((pts, style.fill))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(blocks.len(), 4);
    for ((pts, fill), (a, b, c)) in blocks.iter().zip([
        (0., 0., "#555555"),
        (70., 0., "#555555"),
        (0., 80., "#000000"),
        (70., 80., "#ffffff"),
    ]) {
        assert!(pts.contains(&P::new(a, b)));
        assert!(pts.contains(&P::new(if a == 0. { 70. } else { 210. }, b + 80.)));
        let Some(Paint::Solid(color)) = fill else {
            panic!()
        };
        assert_eq!(color.hex(), c);
    }
    assert!(
        fig.items
            .iter()
            .any(|i| matches!(i,Item::Circle{center,..} if *center==P::new(70.,80.)))
    );
}
#[test]
fn both_log_endpoints_are_projected() {
    let fig=compile("options(logarithmic=true,min=1,max=100) as @a; draw chart([0,0],[200,100],x_axis=@a,y_axis=@a) | tile(style=options(x=[1],upper=[10],low=[10],high=[100],fill='warm'));").unwrap();
    assert!(fig.items.iter().any(|i|matches!(i,Item::Line{pts,style,..} if style.fill.is_some() && pts.contains(&P::new(100.,50.)) && pts.contains(&P::new(0.,100.)))));
}
#[test]
fn malformed_rectangles_are_refused() {
    for keys in [
        "upper=[1]",
        "low=[2]",
        "low=[0,1]",
        "tone=[1]",
        "y=[1]",
        "mark='Circle'",
        "fill='none'",
        "error=[1]",
        "legend='tile'",
        "upper=[1.00000000001]",
    ] {
        let mut src="draw chart([0,0],[100,80],x_axis=options(min=0,max=2)) | tile(x=[1],upper=[2],low=[0],high=[2],fill='warm');".to_string();
        let k = keys.split('=').next().unwrap();
        if ["upper", "low", "fill"].contains(&k) {
            src = src.replace(
                match k {
                    "upper" => "upper=[2]",
                    "low" => "low=[0]",
                    _ => "fill='warm'",
                },
                keys,
            )
        } else {
            src = src.replace("fill='warm'", keys);
        }
        assert!(compile(&src).is_err(), "{src}");
    }
}
#[test]
fn stacked_bins_use_both_edges_and_keep_empty_slots() {
    let src = "draw chart([0,0],[90,100],stacked=true) | histogram(x=[0,1],upper=[1,3],y=[0,2]) | histogram(x=[0,1],upper=[1,3],y=[1,3]);";
    let fig = compile(src).unwrap();
    assert!(fig.items.iter().any(|i|matches!(i,Item::Line{pts,style,..} if style.fill.is_some() && pts.contains(&P::new(30.,40.)) && pts.contains(&P::new(90.,100.)))));
    for change in [
        "x=[0,1.1],upper=[1,3]",
        "x=[0,1],upper=[1,4]",
        "x=[0],upper=[1]",
    ] {
        assert!(compile(&src.replacen("x=[0,1],upper=[1,3]", change, 1)).is_err());
    }
}

#[test]
fn tile_table_columns_and_mapping_keys_keep_their_order() {
    use helixlang::{Vars, compile_with, svg, table};
    let vars = Vars::from([(
        "d".to_string(),
        table::read("l\tr\tb\tt\tv\n0\t1\t0\t1\t0\n1\t2\t0\t1\t4")
            .unwrap()
            .rows,
    )]);
    let chart = "draw chart([0,0],[200,100]) | tile(data=@d,x='l',upper='r',low='b',high='t',tone='v',domain=[0,4],palette=['accent','warm']);";
    let regular=compile("draw chart([0,0],[200,100]) | tile(x=[0],upper=[1],low=[0],high=[1],fill='accent') | tile(x=[1],upper=[2],low=[0],high=[1],fill='warm');").unwrap();
    assert_eq!(
        svg::to_svg(&compile_with(chart, &vars).unwrap()),
        svg::to_svg(&regular)
    );
    for more in [
        "legend='A'",
        "fill='warm'",
        "mark='Circle'",
        "y='b'",
        "width=2",
        "error='v'",
    ] {
        assert!(
            compile_with(&chart.replace("data=@d", &format!("{more},data=@d")), &vars)
                .is_err(),
            "{more}"
        );
    }
    for field in ["l", "r", "t", "b", "v"] {
        assert!(
            compile_with(&chart.replace(&format!("'{field}'"), "'missing'"), &vars)
                .unwrap_err()
                .iter()
                .any(|d| d.msg.contains("missing"))
        );
    }
}

#[test]
fn stacking_checks_total_height_and_includes_other_layers() {
    let head = "draw chart([0,0],[180,120],stacked=true,y_axis=options(max=8))";
    let series = " | histogram(x=[0,1],upper=[1,3],y=[2,4])";
    let src = format!("{head}{series} | line(x=[0,3],y=[7,7]){series};");
    compile(&src).unwrap();
    assert!(compile(&src.replace("max=8", "max=7")).is_err());
    assert!(
        compile(&src.replace("[2,4]", "[2,1e308]")).unwrap_err()[0]
            .msg
            .contains("Non-finite")
    );
}
