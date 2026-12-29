//! Positions, angles and areas are checked before the renderers consume them.
use helixlang_engine::{Item, compile, execute};
const LIB: &str = "import('plot.hxs') as @plot;";
fn check(expr: &str) {
    assert_eq!(
        execute(&format!("{LIB}{expr}"))
            .unwrap_or_else(|e| panic!("{expr} {e:?}"))
            .result,
        execute("true").unwrap().result,
        "{expr}"
    );
}
#[test]
fn zero_weight_keeps_a_slot_and_a_full_ring_is_open_in_the_center() {
    check("@plot:coord:slices([1,0,3])==[[90,0],[0,0],[0,-270]]");
    let fig = compile(&format!(
        "{LIB}draw @plot:geom:pie([0,5],['warm','accent'],[25,80]);"
    ))
    .unwrap();
    let mut total = 0.;
    for item in fig.items {
        let Item::Wedge {
            inner,
            outer,
            from,
            to,
            ..
        } = item
        else {
            panic!()
        };
        assert_eq!((inner, outer), (25., 80.));
        total += from - to;
    }
    assert_eq!(total, 360.);
    let fig = compile(&format!(
        "{LIB}draw @plot:geom:pie([1,999],['warm','accent'],[0,80]);"
    ))
    .unwrap();
    assert_eq!(fig.items.len(), 3);
}
#[test]
fn roses_share_the_same_boundary_at_every_layer() {
    let fig = compile(&format!(
        "{LIB}draw @plot:geom:rose([[1,4,9],[3,5,0]],['warm','accent'],[30,90],9);"
    ))
    .unwrap();
    let mut ends = [30.; 3];
    let mut n = 0;
    for item in fig.items {
        let Item::Wedge {
            inner,
            outer,
            from,
            to,
            ..
        } = item
        else {
            panic!()
        };
        let i = n % 3;
        assert_eq!(inner, ends[i]);
        assert_eq!((from + to) / 2., 90. - i as f32 * 120.);
        assert!(
            ((outer * outer - inner * inner) / 800. - [1., 4., 9., 3., 5.][n]).abs()
                < 1e-5
        );
        ends[i] = outer;
        n += 1;
    }
    assert_eq!(n, 5);
}
#[test]
fn radar_and_tracks_are_independent_scales() {
    check(
        "@plot:coord:radar([70,60,50,40],[[0,80],[0,80],[0,80],[0,80]],160) as @v;count(@v)==4 and abs(last(first(@v))-140)<0.001 and abs(first(last(@v))+80)<0.001",
    );
    check(
        "@plot:coord:radar([2,4,8],[[0,4],[0,8],[0,16]],50)==@plot:coord:radar([1,1,1],[[0,2],[0,2],[0,2]],50)",
    );
    check(
        "@plot:coord:tracks([0,1,2],2,[10,40],270)==[[10,20,90,90],[20,30,90,-45],[30,40,90,-180]]",
    );
    check(
        "@plot:coord:radar_band([1,2,3],[4,5,6]) as @v;count(@v)==8 and first(@v)==item(@v,3) and item(@v,4)==last(@v)",
    );
    compile(&format!(
        "{LIB}draw line(@plot:coord:radar_band([2,2,2],[8,7,9]),close=true,fill='warm',stroke='none');"
    ))
    .unwrap();
}
#[test]
fn invalid_scales_and_disappearing_slices_are_errors() {
    for s in [
        "@plot:coord:slices([])",
        "@plot:coord:slices([1,-1])",
        "@plot:coord:slices([0,0])",
        "@plot:coord:slices([1,1e-30])",
        "@plot:coord:slices([1e308,1e308])",
        "@plot:geom:pie([1],[],[0,20])",
        "@plot:geom:pie([1],['warm'],[5,5])",
        "@plot:geom:rose([[1,2],[2,1]],['warm','accent'],[0,10],2)",
        "@plot:geom:rose([[1,2],[1]],['warm','accent'],[0,10],4)",
        "@plot:coord:radar([1,2],[[0,2],[0,2]],10)",
        "@plot:coord:radar([1,2,3],[[0,1],[0,2],[0,2]],10)",
        "@plot:coord:radar_band([1,3,2],[2,2,3])",
        "@plot:coord:tracks([1,-2],2,[0,20],360)",
        "@plot:coord:tracks([1],2,[0,20],361)",
    ] {
        assert!(execute(&format!("{LIB}{s}")).is_err(), "{s}");
    }
}
