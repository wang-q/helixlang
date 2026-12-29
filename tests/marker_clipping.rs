//! Only the writer may skip a marker, after the whole table has been checked.
use helixlang::{
    Figure, Font, Item, Var, Vars, compile_with, compile_with_source_map, pdf, svg,
    table,
};

const VIEW: &str = "draw chart([0,0],[100,100],
    x_axis=options(min=-20,max=20,inner=true,window=[0,10]),y_axis=options(min=-20,max=20,inner=true,window=[0,10]))
    | scatter(data=@t,x='x',y='y',r=4,magnitude='size',max=4,
      tone='t',domain=[0,1],palette=[alpha('warm',0.4),alpha('accent',0.4)],stroke='text',width=4);";
const SHOW: &str = "-0.55\t3\t4\t1\n4\t4\t1\t0\n4\t4\t1\t1\n8\t10.35\t1\t1\n";
const HIDE: &str = "-10\t2\t1\t1\n4\t15\t1\t0\n17\t2\t4\t0\n";
fn vars(rows: &str) -> Vars {
    let cols = table::read_columns(&format!("x\ty\tsize\tt\n{rows}")).unwrap();
    Vars::from([("t".into(), Var::Columns("t".into(), cols))])
}
fn count(items: &[Item]) -> usize {
    items
        .iter()
        .map(|it| match it {
            Item::Markers(m) => m.centers().len(),
            Item::Clip { items, .. } | Item::Opacity { items, .. } => count(items),
            _ => 0,
        })
        .sum()
}
fn same(f: &Figure, want: &Figure) {
    assert_eq!(svg::to_svg(f), svg::to_svg(want));
    assert_eq!(pdf::to_pdf(f).unwrap(), pdf::to_pdf(want).unwrap());
    #[cfg(feature = "png")]
    {
        use helixlang::{png, terminal};
        assert_eq!(png::to_png(f, 2).unwrap(), png::to_png(want, 2).unwrap());
        assert_eq!(
            terminal::render(f, &Default::default()).unwrap(),
            terminal::render(want, &Default::default()).unwrap()
        );
    }
}
#[test]
fn overlapping_rows_keep_their_original_colors_radii_order_and_sources() {
    let input = vars(&format!("{HIDE}{SHOW}{HIDE}"));
    for chart in [
        VIEW.to_owned(),
        format!("draw group(at=[120,30],rotate=90,opacity=0.75){{{VIEW}}}"),
    ] {
        let map = compile_with_source_map(&chart, &input, Font::builtin()).unwrap();
        let f = map.figure();
        assert_eq!(count(&f.items), 10);
        let traced = svg::to_svg_with_source_map(f, map.origins()).unwrap();
        assert_eq!(traced.matches("<circle ").count(), 4);
        let reference = compile_with(&chart, &vars(SHOW)).unwrap();
        same(f, &reference);
    }
    let f = compile_with(VIEW, &vars(HIDE)).unwrap();
    assert_eq!(count(&f.items), 3);
    assert!(!svg::to_svg(&f).contains("<circle "));
    pdf::to_pdf(&f).unwrap();
    let invalid = HIDE.replace("17\t2\t4\t0", "17\t2\t4\t2");
    assert!(
        compile_with(VIEW, &vars(&invalid)).unwrap_err()[0]
            .msg
            .contains("row 3")
    );
}

#[test]
fn nested_clip_survives_an_intervening_opacity_group() {
    let src = format!(
        "draw rect([20,20],[60,60],name='outer');
        draw group(clip='outer') {{ draw group(opacity=0.5) {{ {VIEW} }} }}"
    );
    let f = compile_with(&src, &vars(SHOW)).unwrap();
    let reference = compile_with(&src, &vars("4\t4\t1\t0\n4\t4\t1\t1\n")).unwrap();
    assert_eq!(count(&f.items), 4);
    same(&f, &reference);
    assert_eq!(svg::to_svg(&f).matches("<circle ").count(), 2);
}

#[test]
fn outlines_use_their_ink_bounds_and_unclipped_batches_keep_every_item() {
    let base = VIEW.split_once(",r=4").unwrap().0;
    for mark in ["Circle", "Diamond", "Triangle"] {
        let src = format!("{base},mark='{mark}',width=4);");
        let rows = "0\t0\t1\t0\n9\t10\t1\t0\n";
        let all = vars(&format!("{rows}{HIDE}"));
        let fig = compile_with(&src, &all).unwrap();
        same(&fig, &compile_with(&src, &vars(rows)).unwrap());
        let full = compile_with(&src.replace(",window=[0,10]", ""), &all).unwrap();
        assert_eq!(count(&full.items), 5);
        assert!(!svg::to_svg(&full).contains("clip-path"));
    }
}
