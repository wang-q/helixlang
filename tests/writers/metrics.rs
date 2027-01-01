//! Text bounds after HXS layout and glyph coverage for the example figures.

use std::path::Path;

use helixlang::font;

fn ok(src: &str) -> helixlang::Figure {
    helixlang::compile(src).unwrap_or_else(|d| panic!("{src}: {d:?}"))
}

#[test]
fn an_east_anchored_run_ends_exactly_at_its_anchor() {
    let fig = ok("draw text([100, 50],\"Homo\", size=10, anchor='base_east');");
    let w = font::text_width("Homo", 10.0);
    assert!((fig.bounds.max.x - 100.0).abs() < 1e-3, "{:?}", fig.bounds);
    assert!(
        (fig.bounds.min.x - (100.0 - w)).abs() < 1e-3,
        "{:?}",
        fig.bounds
    );
}

#[test]
fn the_frame_includes_both_the_line_and_the_descender() {
    // The bundled regular g descends to -249 units per 1000 em.
    assert!(font::ascent() > 0.7, "{}", font::ascent());
    assert!(font::descent() > 0.1, "{}", font::descent());
    let fig = ok("draw text([0, 0],\"Hg\", size=20);");
    assert!((fig.bounds.max.y - 20.0 * font::ascent()).abs() < 1e-3);
    assert!((fig.bounds.min.y + 20.0 * 0.249).abs() < 1e-3);
    let cap = ok("draw text([0, 0],'H', size=20);");
    assert!((cap.bounds.min.y + 20.0 * font::descent()).abs() < 1e-3);
}

#[test]
fn every_ascii_character_in_a_figure_has_its_own_row() {
    // An ideograph is allowed to fall back to the table's `default`; that is
    // what the default is for. ASCII is not: its fallback is a half-width
    // guess, so a row that went missing would silently shrink the box. This
    // therefore checks that the table was regenerated after the figures
    // changed -- which is all one can check from here. Whether an ideograph's
    // *glyph* made it into the subset is decided by tools/make_font_subset.py,
    // which exits non-zero when a character has no outline.
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("figures");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).expect("figures directory") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("hxs") {
            continue;
        }
        let src = std::fs::read_to_string(&path).expect("read");
        for ch in src.chars().filter(|c| *c >= ' ') {
            assert!(
                font::measured(ch) || !ch.is_ascii(),
                "{} 里的 {ch:?} 不在表里——重跑 tools/make_font_subset.py",
                path.display()
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "figures/ 里一个 .hxs 都没找到");
}
