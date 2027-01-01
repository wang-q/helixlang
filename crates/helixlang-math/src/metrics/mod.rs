//! TeX character metrics and style-dependent layout constants.

mod constants;
mod data;

pub(crate) use constants::{MathConstants, get_global_metrics};
use data::MetricsEntry;
use helixdraw_ir::font::math::{FontId, glyph_slot};

/// Per-character font metrics, all values in em units.
#[derive(Debug, Clone, Copy)]
pub struct CharMetrics {
    pub depth: f64,
    pub height: f64,
    pub italic: f64,
    pub skew: f64,
    pub width: f64,
}

fn get_metrics_table(font_id: FontId) -> &'static [MetricsEntry] {
    match font_id {
        FontId::AmsRegular => data::AMS_REGULAR,
        FontId::CaligraphicRegular => data::CALIGRAPHIC_REGULAR,
        FontId::FrakturRegular => data::FRAKTUR_REGULAR,
        FontId::FrakturBold => data::FRAKTUR_BOLD,
        FontId::MainBold => data::MAIN_BOLD,
        FontId::MainBoldItalic => data::MAIN_BOLDITALIC,
        FontId::MainItalic => data::MAIN_ITALIC,
        FontId::MainRegular => data::MAIN_REGULAR,
        FontId::MathBoldItalic => data::MATH_BOLDITALIC,
        FontId::MathItalic => data::MATH_ITALIC,
        FontId::SansSerifBold => data::SANSSERIF_BOLD,
        FontId::SansSerifItalic => data::SANSSERIF_ITALIC,
        FontId::SansSerifRegular => data::SANSSERIF_REGULAR,
        FontId::ScriptRegular => data::SCRIPT_REGULAR,
        FontId::Size1Regular => data::SIZE1_REGULAR,
        FontId::Size2Regular => data::SIZE2_REGULAR,
        FontId::Size3Regular => data::SIZE3_REGULAR,
        FontId::Size4Regular => data::SIZE4_REGULAR,
        FontId::TypewriterRegular => data::TYPEWRITER_REGULAR,
        FontId::CjkRegular => &[],
    }
}

/// Look up character metrics for a given font and character code.
///
/// Uses binary search on the sorted metrics table for O(log n) lookup.
pub fn get_char_metrics(font_id: FontId, char_code: u32) -> Option<CharMetrics> {
    let slot = glyph_slot(font_id, char_code) as u32;
    let table = get_metrics_table(font_id);
    table
        .binary_search_by_key(&slot, |entry| entry.0)
        .ok()
        .map(|idx| {
            let (_, depth, height, italic, skew, width) = table[idx];
            CharMetrics {
                depth,
                height,
                italic,
                skew,
                width,
            }
        })
}
