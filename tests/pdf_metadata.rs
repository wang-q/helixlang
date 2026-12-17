use helixlang::{
    compile,
    pdf::{PdfMetadata, to_pdf, to_pdf_with_metadata},
};

#[test]
fn tree_metadata_is_optional() {
    let tree = compile(include_str!("../figures/tree.hxs")).unwrap();
    let plain = to_pdf(&tree).unwrap();
    assert_eq!(
        plain,
        to_pdf_with_metadata(&tree, PdfMetadata::default()).unwrap()
    );
    assert!(!plain.windows(5).any(|w| w == b"/Info"));
    let titled = to_pdf_with_metadata(
        &tree,
        PdfMetadata {
            title: Some("Tree"),
            ..Default::default()
        },
    )
    .unwrap();
    let text = String::from_utf8_lossy(&titled);
    assert!(text.contains("/Info ") && text.contains("/Title (Tree)"));
    assert!(!text.contains("/Author") && !text.contains("/Subject"));
}
