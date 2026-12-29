use super::*;

// ============================================================================
// Symbol layout
// ============================================================================

/// Advance width for glyphs missing from bundled KaTeX fonts (e.g. CJK in `\text{…}`).
///
/// The placeholder width must match what system font fallback draws at ~1em: using 0.5em
/// collapses.advance and Core Text / platform rasterizers still paint a full-width ideograph,
/// so neighbors overlap and the row looks "too large" / clipped.
fn missing_glyph_width_em(ch: char) -> f64 {
    match ch as u32 {
        // Hiragana / Katakana
        0x3040..=0x30FF | 0x31F0..=0x31FF => 1.0,
        // CJK Unified + extension / compatibility ideographs
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF => 1.0,
        // Hangul syllables
        0xAC00..=0xD7AF => 1.0,
        // Fullwidth ASCII, punctuation, currency
        0xFF01..=0xFF60 | 0xFFE0..=0xFFEE => 1.0,
        // Emoji / pictographs in supplementary planes (e.g. U+1F60A 😊) and related blocks:
        // system fallback draws ~one em, same rationale as CJK above (issue #49).
        0x1F000..=0x1FAFF => 1.0,
        // Dingbats (many BMP emoji / ornaments lack bundled TeX metrics)
        0x2700..=0x27BF => 1.0,
        // Miscellaneous Symbols (★ ☆ ☎ ☑ ☒ etc.)
        0x2600..=0x26FF => 1.0,
        // Miscellaneous Symbols and Arrows (⭐ ⬛ ⬜ etc.)
        0x2B00..=0x2BFF => 1.0,
        _ => 0.5,
    }
}

fn missing_glyph_height_em(ch: char, m: &crate::font::MathConstants) -> f64 {
    let ru = ch as u32;
    if (0x1F000..=0x1FAFF).contains(&ru) {
        // Supplementary-plane emoji: `missing_glyph_width_em` uses ~1em width for raster
        // parity (#49), but a 0.92·quad tall box inflates `\sqrt` `min_delim_height` past KaTeX’s
        // threshold so we pick Size1 surd (1em advance) instead of the small surd (0.833em),
        // visibly widening the gap before the radicand (golden 0955).
        (m.quad * 0.74).max(m.x_height)
    } else {
        (m.quad * 0.92).max(m.x_height)
    }
}

fn missing_glyph_metrics_fallback(ch: char, options: &LayoutOptions) -> (f64, f64, f64) {
    let m = get_global_metrics(options.style.size_index());
    let w = missing_glyph_width_em(ch);
    if w >= 0.99 {
        let h = missing_glyph_height_em(ch, m);
        (w, h, 0.0)
    } else {
        (w, m.x_height, 0.0)
    }
}

/// KaTeX `SymbolNode.toNode`: math symbols use `margin-right: italic` (advance = width + italic).
#[inline]
pub(super) fn math_glyph_advance_em(m: &crate::font::CharMetrics, mode: Mode) -> f64 {
    if mode == Mode::Math {
        m.width + m.italic
    } else {
        m.width
    }
}

pub(super) fn layout_symbol(
    text: &str,
    mode: Mode,
    options: &LayoutOptions,
) -> LayoutBox {
    let ch = resolve_symbol_char(text, mode);

    if text == "\\shortmid" {
        return make_shortmid_box(options);
    }
    if text == "\\textunderscore" {
        return make_textunderscore_box(options);
    }
    if let Some(fitted) = layout_symbol_from_render_spec(text, mode, options, None) {
        return fitted;
    }

    // Synthetic symbols not present in any KaTeX font; built from SVG paths.
    match ch as u32 {
        0x2258 | 0xE258 => return make_corresponds_symbol(options),
        0x225E | 0xE25E => return make_measured_by_symbol(options),
        0x22B7 => return layout_imageof_origof(true, options), // \imageof  •—○
        0x22B6 => return layout_imageof_origof(false, options), // \origof   ○—•
        _ => {}
    }

    let char_code = ch as u32;

    if let Some((font_id, metric_cp)) =
        crate::font::font_and_metric_for_mathematical_alphanumeric(char_code)
    {
        let m = get_char_metrics(font_id, metric_cp);
        let (width, height, depth) = match m {
            Some(m) => (math_glyph_advance_em(&m, mode), m.height, m.depth),
            None => missing_glyph_metrics_fallback(ch, options),
        };
        return LayoutBox {
            width,
            height,
            depth,
            content: BoxContent::Glyph { font_id, char_code },
            color: options.color,
        };
    }

    let mut font_id = select_font(text, ch, mode, options);
    let mut metrics = get_char_metrics(font_id, char_code);

    if metrics.is_none()
        && mode == Mode::Math
        && font_id != FontId::MathItalic
        && let Some(m) = get_char_metrics(FontId::MathItalic, char_code)
    {
        font_id = FontId::MathItalic;
        metrics = Some(m);
    }

    // KaTeX `Main-Regular` has no metrics/cmap for some codepoints (e.g. U+2211) that only exist
    // in `Size1`/`Size2`. `\@char` yields `textord`, so we still rasterize via the normal lookup
    // chain (unicode fallback when Main has no glyph). Using `missing_glyph_metrics_fallback`
    // (0.5em wide) then clips the real fallback outline in PNG/SVG — borrow Size-font TeX metrics
    // for the box only, without switching `font_id`.
    let (width, height, depth) = if let Some(m) = metrics {
        (math_glyph_advance_em(&m, mode), m.height, m.depth)
    } else if mode == Mode::Math {
        let size_font = if options.style.is_display() {
            FontId::Size2Regular
        } else {
            FontId::Size1Regular
        };
        match get_char_metrics(size_font, char_code)
            .or_else(|| get_char_metrics(FontId::Size1Regular, char_code))
        {
            Some(m) => (math_glyph_advance_em(&m, mode), m.height, m.depth),
            None => missing_glyph_metrics_fallback(ch, options),
        }
    } else {
        missing_glyph_metrics_fallback(ch, options)
    };

    // If the glyph has no KaTeX metrics and is a wide fallback character (CJK, emoji, etc.),
    // switch font_id to CjkRegular so renderers can load it from a system Unicode font.
    if metrics.is_none() && missing_glyph_width_em(ch) >= 0.99 {
        font_id = FontId::CjkRegular;
    }

    LayoutBox {
        width,
        height,
        depth,
        content: BoxContent::Glyph { font_id, char_code },
        color: options.color,
    }
}

/// Fit a bundled replacement glyph into another symbol's metric box.
///
/// This keeps the input symbol's TeX atom class independent from presentation:
/// U+25CB WHITE CIRCLE remains an ordinary atom, while its bundled U+25EF glyph
/// is uniformly scaled and centered in U+25A1 WHITE SQUARE's metric box.
pub(super) fn layout_symbol_from_render_spec(
    text: &str,
    mode: Mode,
    options: &LayoutOptions,
    preferred_source_font: Option<FontId>,
) -> Option<LayoutBox> {
    let symbol_mode = match mode {
        Mode::Math => crate::font::Mode::Math,
        Mode::Text => crate::font::Mode::Text,
    };
    let spec = crate::font::get_symbol_render_spec(text, symbol_mode)?;
    let symbol = crate::font::get_symbol(text, symbol_mode)?;
    let source_codepoint = symbol.codepoint? as u32;
    let default_source_font = symbol_font_id(symbol.font);
    let target_font = symbol_font_id(spec.target_font);

    let (source_font, source) = preferred_source_font
        .and_then(|font_id| {
            get_char_metrics(font_id, source_codepoint).map(|metrics| (font_id, metrics))
        })
        .or_else(|| {
            get_char_metrics(default_source_font, source_codepoint)
                .map(|metrics| (default_source_font, metrics))
        })?;
    let target = get_char_metrics(target_font, spec.target_codepoint as u32)?;

    let source_width = math_glyph_advance_em(&source, mode);
    let source_total = source.height + source.depth;
    let target_width = math_glyph_advance_em(&target, mode);
    let target_total = target.height + target.depth;
    if source_width <= 0.0
        || source_total <= 0.0
        || target_width <= 0.0
        || target_total <= 0.0
    {
        return None;
    }

    // Preserve the replacement glyph's aspect ratio and contain it in the
    // target box. Any spare space is divided equally on the corresponding axis.
    let glyph_scale = (target_width / source_width).min(target_total / source_total);
    let scaled_width = source_width * glyph_scale;
    let side_padding = ((target_width - scaled_width) / 2.0).max(0.0);
    let source_center = (source.height - source.depth) * glyph_scale / 2.0;
    let target_center = (target.height - target.depth) / 2.0;
    let raise = target_center - source_center;

    let glyph = LayoutBox {
        width: source_width,
        height: source.height,
        depth: source.depth,
        content: BoxContent::Glyph {
            font_id: source_font,
            char_code: source_codepoint,
        },
        color: options.color,
    };
    let scaled = LayoutBox {
        width: scaled_width,
        height: source.height * glyph_scale,
        depth: source.depth * glyph_scale,
        content: BoxContent::Scaled {
            body: Box::new(glyph),
            child_scale: glyph_scale,
        },
        color: options.color,
    };
    let centered = LayoutBox {
        width: scaled_width,
        height: target.height,
        depth: target.depth,
        content: BoxContent::RaiseBox {
            body: Box::new(scaled),
            shift: raise,
        },
        color: options.color,
    };

    let mut result = make_hbox(vec![
        LayoutBox::new_kern(side_padding),
        centered,
        LayoutBox::new_kern(side_padding),
    ]);
    result.color = options.color;
    Some(result)
}

fn symbol_font_id(font: crate::font::SymbolFont) -> FontId {
    match font {
        crate::font::SymbolFont::Main => FontId::MainRegular,
        crate::font::SymbolFont::Ams => FontId::AmsRegular,
    }
}

/// Resolve a symbol name to its actual character.
pub(super) fn resolve_symbol_char(text: &str, mode: Mode) -> char {
    let font_mode = match mode {
        Mode::Math => crate::font::Mode::Math,
        Mode::Text => crate::font::Mode::Text,
    };

    if let Some(raw) = text.chars().next() {
        let ru = raw as u32;
        if (0x1D400..=0x1D7FF).contains(&ru) {
            return raw;
        }
    }

    if let Some(info) = crate::font::get_symbol(text, font_mode)
        && let Some(cp) = info.codepoint
    {
        return cp;
    }

    text.chars().next().unwrap_or('?')
}

/// Select the font for a math symbol.
/// Uses the symbol table's font field for AMS symbols, and character properties
/// to choose between MathItalic (for letters and Greek) and MainRegular.
fn select_font(
    text: &str,
    resolved_char: char,
    mode: Mode,
    _options: &LayoutOptions,
) -> FontId {
    let font_mode = match mode {
        Mode::Math => crate::font::Mode::Math,
        Mode::Text => crate::font::Mode::Text,
    };

    if let Some(info) = crate::font::get_symbol(text, font_mode)
        && info.font == crate::font::SymbolFont::Ams
    {
        return FontId::AmsRegular;
    }

    match mode {
        Mode::Math => {
            if resolved_char.is_ascii_lowercase()
                || resolved_char.is_ascii_uppercase()
                || is_math_italic_greek(resolved_char)
            {
                FontId::MathItalic
            } else {
                FontId::MainRegular
            }
        }
        Mode::Text => FontId::MainRegular,
    }
}

/// Lowercase Greek letters and variant forms use Math-Italic in math mode.
/// Uppercase Greek (U+0391–U+03A9) stays upright in Main-Regular per TeX convention.
fn is_math_italic_greek(ch: char) -> bool {
    matches!(
        ch,
        '\u{03B1}'
            ..='\u{03C9}'
                | '\u{03D1}'
                | '\u{03D5}'
                | '\u{03D6}'
                | '\u{03F1}'
                | '\u{03F5}'
    )
}

pub(super) fn is_arrow_accent(label: &str) -> bool {
    matches!(
        label,
        "\\overrightarrow"
            | "\\overleftarrow"
            | "\\Overrightarrow"
            | "\\overleftrightarrow"
            | "\\underrightarrow"
            | "\\underleftarrow"
            | "\\underleftrightarrow"
            | "\\overleftharpoon"
            | "\\overrightharpoon"
            | "\\overlinesegment"
            | "\\underlinesegment"
    )
}
