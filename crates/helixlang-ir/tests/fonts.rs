//! Text and formula resources are both available without a layout engine.
use helixlang_ir::{
    font::{self, math},
    math_font,
};

#[test]
fn formula_font_paths_share_the_mapped_face() {
    let code = u32::from('𝐀');
    let (id, metric) =
        math_font::font_and_metric_for_mathematical_alphanumeric(code).unwrap();
    assert_eq!(id, font::math::FontId::MainBold);
    assert_eq!(metric, u32::from('A'));
    let face = math_font::font_face(id.as_str()).unwrap();
    assert!(std::ptr::eq(face, id.face().unwrap()));
    assert!(
        face.glyph_index(font::math::katex_ttf_glyph_char(id, code))
            .is_some()
    );
    assert!(font::Font::builtin().measured('A'));
}

#[test]
fn fallback_and_unknown_names_have_no_embedded_resources() {
    assert!(math::FontId::CjkRegular.face().is_none());
    for name in [math::FontId::CjkRegular.as_str(), "unknown"] {
        assert!(math::ttf_file(name).is_none());
        assert!(math::font_data(name).is_none());
        assert!(math::font_face(name).is_none());
        assert!(math::vertical(name).is_none());
    }
}

#[test]
fn each_face_states_its_own_baseline() {
    // `hhea`, in em. Two faces, two different numbers — which is the whole
    // reason one `BASELINE_EM` for the family was wrong: an italic variable and
    // a roman digit do not sit on the same line when they share it.
    let (ascent, descent) = math::vertical("Main-Regular").expect("Main-Regular");
    assert!((ascent - 0.903).abs() < 1e-4, "{ascent}");
    assert!((descent - 0.272).abs() < 1e-4, "{descent}");
    let (ascent, descent) = math::vertical("Math-Italic").expect("Math-Italic");
    assert!((ascent - 0.717).abs() < 1e-4, "{ascent}");
    assert!((descent - 0.218).abs() < 1e-4, "{descent}");
}

#[test]
fn double_struck_capitals_outside_the_alphanumeric_block_use_ams_slots() {
    let ams = math::FontId::AmsRegular;
    for (source, slot) in "ℂℍℕℙℚℝℤ".chars().zip("CHNPQRZ".chars()) {
        let code = u32::from(source);
        assert_eq!(
            math::font_and_metric_for_mathematical_alphanumeric(code),
            Some((ams, u32::from(slot)))
        );
        assert_eq!(math::katex_ttf_glyph_char(ams, code), slot);
        assert!(ams.face().unwrap().glyph_index(slot).is_some());
        assert_eq!(
            math::katex_ttf_glyph_char(math::FontId::MainRegular, code),
            source
        );
    }
}
