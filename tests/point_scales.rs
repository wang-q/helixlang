//! A subset must reuse its parent's scales.
use helixlang::{Item, compile, execute};
const LIB: &str = "import('scales.hxs') as @s;import('points.hxs') as @p;";
#[test]
fn same_radii_and_ink_as_a_mapped_point() {
    let src = format!(
        "{LIB}draw @s:sizes([1,4,9],9,12,'accent'); draw @s:bar([0,1],['#000000','#ffffff'],100);"
    );
    let fig = compile(&src).unwrap();
    assert_eq!(
        fig.items
            .iter()
            .filter_map(|i| if let Item::Circle { r, .. } = i {
                Some(*r)
            } else {
                None
            })
            .collect::<Vec<_>>(),
        [4., 8., 12.]
    );
    for s in [
        "@s:color(0,[-1e308,1e308],['#000000','#ffffff'])=='#808080'",
        "@s:color(0,[-1,1],['warm','#234567','accent'])=='#234567'",
        "@p:stack([1,2,1,3,1],-1)==[-1,-1,-2,-1,-3]",
        "all(range(0,100),i=>abs(@p:jitter(@i,0.3))<=0.3)",
    ] {
        assert_eq!(
            execute(&format!("{LIB}{s}")).unwrap().result,
            execute("true").unwrap().result
        );
    }
    for s in [
        "@s:radius(-1,4,10)",
        "@s:color(3,[0,1],['warm','accent'])",
        "@p:jitter(1,-1)",
        "@p:stack([1,2],0)",
    ] {
        assert!(execute(&format!("{LIB}{s}")).is_err());
    }
}
