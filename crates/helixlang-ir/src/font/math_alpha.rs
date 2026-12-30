//! Mathematical alphanumerics and their slots in the bundled fonts.

use super::math::FontId;

/// Resolve a mathematical letter or digit to a bundled face and its ASCII slot.
/// The TeX metrics table and the font's cmap use that same slot.
pub fn font_and_metric_for_mathematical_alphanumeric(cp: u32) -> Option<(FontId, u32)> {
    // Seven double-struck capitals are in Letterlike Symbols.
    if cp < 0x1D400 {
        let slot = match cp {
            0x2102 => 'C',
            0x210D => 'H',
            0x2115 => 'N',
            0x2119 => 'P',
            0x211A => 'Q',
            0x211D => 'R',
            0x2124 => 'Z',
            _ => return None,
        };
        return Some((FontId::AmsRegular, slot as u32));
    }
    const LETTERS52: u32 = 52;
    const BASES_LETTERS: &[(u32, FontId)] = &[
        (0x1D400, FontId::MainBold),       // bold
        (0x1D434, FontId::MathItalic),     // italic
        (0x1D468, FontId::MathBoldItalic), // bold italic
        (0x1D504, FontId::FrakturRegular), // Fraktur
        (0x1D56C, FontId::FrakturBold),    // bold Fraktur
        (0x1D5A0, FontId::SansSerifRegular),
        (0x1D5D4, FontId::SansSerifBold),
        (0x1D608, FontId::SansSerifItalic),
        (0x1D670, FontId::TypewriterRegular),
    ];
    for &(base, fid) in BASES_LETTERS {
        if cp >= base && cp < base + LETTERS52 {
            let i = cp - base;
            let metric = if i < 26 { 0x41 + i } else { 0x61 + (i - 26) };
            return Some((fid, metric));
        }
    }
    if (0x1D538..0x1D538 + 26).contains(&cp) {
        return Some((FontId::AmsRegular, 0x41 + (cp - 0x1D538)));
    }
    if (0x1D49C..0x1D49C + 26).contains(&cp) {
        return Some((FontId::ScriptRegular, 0x41 + (cp - 0x1D49C)));
    }
    if cp == 0x1D55C {
        return Some((FontId::AmsRegular, u32::from(b'k')));
    }
    for &(base, fid) in &[
        (0x1D7CE, FontId::MainBold),
        (0x1D7E2, FontId::SansSerifRegular),
        (0x1D7EC, FontId::SansSerifBold),
        (0x1D7F6, FontId::TypewriterRegular),
    ] {
        if cp >= base && cp < base + 10 {
            return Some((fid, 0x30 + (cp - base)));
        }
    }
    None
}

/// The slot used by both the TeX metrics and the embedded font's cmap.
/// The drawing instruction keeps the original character for text extraction.
pub fn glyph_slot(font_id: FontId, display_char_code: u32) -> char {
    if let Some((mapped_font, metric)) =
        font_and_metric_for_mathematical_alphanumeric(display_char_code)
        && mapped_font == font_id
    {
        return char::from_u32(metric).unwrap_or('\u{fffd}');
    }
    char::from_u32(display_char_code).unwrap_or('\u{fffd}')
}
