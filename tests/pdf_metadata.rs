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

#[test]
fn tagged_figure_has_a_parent_and_alternative_text() {
    let f = compile(include_str!("../figures/tree.hxs")).unwrap();
    let tagged =
        helixlang::pdf::to_pdf_with_alt(&f, Default::default(), "Tree").unwrap();
    let pdf = String::from_utf8_lossy(&tagged);
    for token in [
        "/StructTreeRoot",
        "/StructParents 0",
        "/Marked true",
        "/ParentTree",
        "/MCID 0",
        "/S /Figure",
        "/Alt (Tree)",
        "/K 0",
    ] {
        assert!(pdf.contains(token), "{token}");
    }
    assert!(helixlang::pdf::to_pdf_with_alt(&f, Default::default(), " ").is_err());
}

#[test]
fn ordered_pages() {
    let a = helixlang::compile(
        "page options() | bbox([[0,0],[120,60]]); draw text([10,20],\"First\");",
    )
    .unwrap();
    let b = helixlang::compile(
        "page options() | bbox([[0,0],[60,120]]); draw text([10,20],\"Second\");",
    )
    .unwrap();
    let bytes = helixlang::pdf::to_pdf_pages(&[&a, &b]).unwrap();
    let t = String::from_utf8_lossy(&bytes);
    assert_eq!(t.matches("/MediaBox").count(), 2);
    assert!(t.contains("/Count 2"));
    assert!(helixlang::pdf::to_pdf_pages(&[]).is_err());
    assert_eq!(
        helixlang::pdf::to_pdf_pages(&[&a]).unwrap(),
        helixlang::pdf::to_pdf(&a).unwrap()
    );
}
