//! Baseline placement of a single run, before rotation.
use crate::{
    Bounds, Item, P, anchor_span,
    font::{self, Face, Font},
};

/// Layout of an ordinary text item in drawing coordinates. The line box
/// excludes ink extending beyond the first or last glyph's advance.
pub struct TextPlacement<'a> {
    /// Left end of the baseline.
    pub origin: P,
    /// Rotation pivot of the line box.
    pub center: P,
    /// Unrotated line box, including ascent and descent.
    pub bounds: Bounds,
    /// Advance in logical pixels, before rounding either edge.
    pub width: f32,
    /// Extra space between adjacent characters when a target width applies.
    pub gap: Option<f32>,
    text: &'a str,
    size: f32,
    file: Option<&'a Font>,
}

impl Item {
    /// Measure a text run using the current drawing font.
    /// Single characters have no gap in which to adjust the width.
    pub fn text_placement<'a>(&'a self, font: &'a Font) -> Option<TextPlacement<'a>> {
        let Item::Text {
            pos,
            anchor,
            ref text,
            size,
            face,
            cut,
            text_length,
            ..
        } = *self
        else {
            return None;
        };
        let natural = face.width(font, cut, text, size);
        let (width, gap) = match text_length {
            Some(target) if text.chars().nth(1).is_some() => {
                let gaps = text.chars().count() - 1;
                (target, Some((target - natural) / gaps as f32))
            }
            _ => (natural, None),
        };
        let (left, right) = anchor_span(pos.x, width, anchor);
        Some(TextPlacement {
            origin: P::new(left, pos.y),
            center: P::new((left + right) * 0.5, pos.y + face.half(font) * size),
            bounds: Bounds {
                min: P::new(left, pos.y - face.descent(font) * size),
                max: P::new(right, pos.y + face.ascent(font) * size),
            },
            width,
            gap,
            text,
            size,
            file: font::file(face, font, cut),
        })
    }
}

impl TextPlacement<'_> {
    /// Baseline origins in character order, including spaces. Measurement
    /// uses the usual missing-character estimates. Outline consumers still
    /// check that the selected font actually has each glyph.
    pub fn positions(&self) -> impl Iterator<Item = (char, P)> + '_ {
        let mut em = 0.;
        let metrics = self.file.and_then(font::face);
        self.text.chars().enumerate().map(move |(i, ch)| {
            // Match Face::width: mono uses an index, proportional fonts
            // accumulate advances in em. Never accumulate page coordinates.
            let offset = if let Some(file) = self.file {
                let start = em;
                em += file.advance_in(metrics.as_ref(), ch);
                start
            } else {
                i as f32 * Face::MONO_ADVANCE
            };
            let x =
                self.origin.x + offset * self.size + i as f32 * self.gap.unwrap_or(0.);
            (ch, P::new(x, self.origin.y))
        })
    }
}
