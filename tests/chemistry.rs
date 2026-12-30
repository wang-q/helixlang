//! Render the same sample programs exercised by the bond experiments.
use helixlang_engine::test_support;

fn check(hxs: String, items: usize) {
    println!("{hxs}");
    assert!(hxs.contains("draw chem("));
    assert!(!hxs.contains("draw math("));
    let fig = helixlang::compile(&hxs).unwrap();
    assert_eq!(fig.items.len(), items);
    assert!(helixlang::svg::to_svg(&fig).contains("<path"));
    assert!(helixlang::pdf::to_pdf(&fig).is_ok());
    #[cfg(feature = "png")]
    assert!(helixlang::png::to_png(&fig, 2).is_ok());
}

#[test]
fn ethane_isopropanol_and_fused_rings() {
    check(test_support::ethane_isopropanol_and_fused_rings(), 21);
}

#[test]
fn structures_from_text() {
    check(test_support::structures_from_text(), 38);
}
