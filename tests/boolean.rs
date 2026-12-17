use helixlang::{Item, compile, pdf, svg};
const PAIR: &str =
    "rect (0,0) (10,10) name=a stroke=none;rect (5,0) (15,10) name=b stroke=none;";
#[test]
fn coincident_edges_and_four_operations() {
    for (op, n) in [
        ("union", 1),
        ("intersection", 1),
        ("difference", 1),
        ("xor", 2),
    ] {
        let src = format!("{PAIR} boolean {op} a b fill=accent;");
        let f = compile(&src).unwrap();
        assert!(
            matches!(f.items.last(),Some(Item::Path{subpaths,..}) if subpaths.len()==n && subpaths.iter().all(|s|s.closed)),
            "{op}"
        );
        assert!(pdf::to_pdf(&f).is_ok());
        assert_eq!(svg::to_svg(&f), svg::to_svg(&compile(&src).unwrap()));
    }
}
#[test]
fn curved_hole_can_be_reused() {
    let f=compile("circle (50,50) r=40 name=a; circle (50,50) r=15 name=b; boolean difference a b name=ring fill=accent; group clip=ring {rect (0,0) (100,100) fill=warm;}").unwrap();
    assert!(matches!(&f.items[2],Item::Path{subpaths,..} if subpaths.len()==2));
    assert!(pdf::to_pdf(&f).is_ok());
}
#[test]
fn independent_winding_rules() {
    for (rule, ok) in [("evenodd", false), ("nonzero", true)] {
        let s = format!(
            "paths name=a fillrule={rule} {{rect (0,0) (20,20); rect (2,2) (18,18);}} rect (5,5) (10,10) name=b; boolean intersection a b;"
        );
        assert_eq!(compile(&s).is_ok(), ok, "{rule}");
    }
}
#[test]
fn invalid_or_empty_regions_fail() {
    for stmt in [
        "boolean minus a b;",
        "boolean xor a a;",
        "boolean difference a a;",
        "boolean union a missing;",
        "line (1,1) (3,2) (2,4) name=c;boolean union a c;",
        "rect (10,0) (20,10) name=c;boolean intersection a c;",
        "line (0,0) (1,0) (2,0) close name=c;boolean union a c;",
        "line (0,0) (8,8) (0,7) (6,0) close name=c; boolean union a c;",
    ] {
        assert!(compile(&format!("{PAIR}{stmt}")).is_err(), "{stmt}");
    }
}

#[test]
fn explicit_closure_and_tangency() {
    for src in [
        "svg \"M0 0 H10 V10\" name=a; rect (0,0) (5,5) name=b; boolean union a b;",
        "circle (0,0) r=10 name=a; circle (20,0) r=10 name=b; boolean intersection a b;",
        "line (0,0) (10,0) (10,0) (10,10) close name=a; rect (1,1) (20,20) name=b; boolean union a b;",
    ] {
        assert!(compile(src).is_err(), "{src}");
    }
}
