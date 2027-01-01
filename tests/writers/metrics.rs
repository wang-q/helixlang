//! The checked-in HXS examples must fit the built-in ASCII coverage.
use helixlang::font;
use std::path::Path;

#[test]
fn every_ascii_character_in_a_figure_has_its_own_row() {
    // A width estimate for a missing ASCII character could shift a figure.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("figures");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).expect("figures directory") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("hxs") {
            continue;
        }
        let src = std::fs::read_to_string(&path).expect("read");
        for ch in src
            .chars()
            .filter(|c| c.is_ascii() && !c.is_ascii_control())
        {
            assert!(
                font::measured(ch),
                "{} lacks a measured advance for {ch:?}",
                path.display()
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "No printable ASCII in figures/*.hxs");
}
