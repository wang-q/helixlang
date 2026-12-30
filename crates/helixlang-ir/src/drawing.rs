use crate::{Bounds, Item, font::Font};

/// A resolved page in logical pixels, in back-to-front drawing order.
/// The frame includes any explicit cropping or padding.
#[derive(Clone, Copy, Debug)]
pub struct Drawing<'a> {
    pub items: &'a [Item],
    pub bounds: Bounds,
    pub font: &'a Font,
}

impl Drawing<'_> {
    /// Width and height of the supplied frame in logical pixels.
    pub fn size(self) -> (f32, f32) {
        self.bounds.size()
    }
}

/// Drawing text must be representable in XML 1.0, including host-supplied labels.
pub fn check_text(text: &str) -> Result<(), String> {
    if let Some(ch) = text.chars().find(|&ch| {
        !matches!(ch, '\t' | '\n' | '\r' | ' '..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
    }) {
        return Err(format!(
            "Drawing text cannot contain U+{:04X} (invalid XML character)",
            ch as u32
        ));
    }
    Ok(())
}
