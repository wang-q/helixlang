//! Pair computed coordinates without losing their original row order.
use helixlang::{Item, P, Var, Vars, compile_with, pdf, svg};

#[test]
fn pairs_two_computed_columns_into_one_path() {
    let src = "let x = $( 12 - 2 * $i ) for 3;
               let y = $( ($i - 1) * 5 ) for 3;
               let path = points($x, $y);
               line $path;";
    let fig = compile_with(src, &Vars::new()).unwrap();
    let [Item::Line { pts, .. }] = fig.items.as_slice() else {
        panic!("expected one line")
    };
    assert_eq!(pts, &[P::new(10., 0.), P::new(8., 5.), P::new(6., 10.)]);
}

#[test]
fn invalid_columns_are_rejected_at_the_binding() {
    for (y, message) in [
        (Var::Nums(vec![1.]), "length"),
        (Var::Text("bad".into()), "numeric"),
        (Var::Nums(vec![0., f32::NAN]), "finite"),
    ] {
        let vars = Vars::from([("x".into(), Var::Nums(vec![1., 2.])), ("y".into(), y)]);
        let err = compile_with("\nlet p = points($x,$y); line $p;", &vars).unwrap_err();
        assert_eq!(err[0].line, 2);
        assert!(err[0].msg.contains(message), "{err:?}");
    }
}

#[test]
fn coverage_peak_reports_depth_independently_of_canvas_height() {
    let data = include_str!("../figures/coverage.tsv");
    let vars = Vars::from([(
        "coverage".into(),
        helixlang::table::read(data).unwrap().rows,
    )]);
    let src = include_str!("../figures/coverage.hxs");
    for (height, y) in [(240, 248), (120, 154)] {
        let fig = compile_with(
            &src.replace("let height = 240;", &format!("let height = {height};")),
            &vars,
        )
        .unwrap();
        let out = svg::to_svg(&fig);
        assert!(out.contains(">235.0</text>"));
        assert!(out.contains(&format!("cx=\"300\" cy=\"-{y}\"")));
        assert!(pdf::to_pdf(&fig).unwrap().starts_with(b"%PDF"));
    }
}
