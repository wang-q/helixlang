//! Metadata and alternative text on a compiled HXS figure.
use helixlang::{compile, pdf};
use helixlang_render::pdf as writer;

#[test]
fn the_tree_keeps_its_title_and_description_through_the_host_api() {
    let tree = compile(include_str!("../figures/tree.hxs")).unwrap();
    let page = tree.drawing();
    let metadata = pdf::PdfMetadata {
        title: Some("Tree"),
        ..Default::default()
    };
    let titled = pdf::to_pdf_with_metadata(&tree, metadata).unwrap();
    assert_eq!(
        titled,
        writer::to_pdf_with_metadata(page, metadata).unwrap()
    );
    assert_ne!(titled, pdf::to_pdf(&tree).unwrap());
    let alt = "Tree of four species";
    let tagged = pdf::to_pdf_with_alt(&tree, metadata, alt).unwrap();
    assert_eq!(
        tagged,
        writer::to_pdf_with_alt(page, metadata, alt).unwrap()
    );
    assert_ne!(tagged, titled);
    assert_eq!(
        pdf::to_pdf_with_alt(&tree, metadata, " ").unwrap_err(),
        writer::to_pdf_with_alt(page, metadata, " ").unwrap_err()
    );
}
