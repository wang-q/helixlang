//! Line extents and baseline-relative measurements shared by text and formulas.
use crate::{
    Anchor, Bounds, MathBox, P, anchor_span,
    font::{Face, Font},
};

/// Distances from one baseline. Formula boxes use f64 em, drawings use f32 pixels.
#[derive(Clone, Copy, Default)]
pub struct LineExtents<T> {
    pub up: T,
    pub down: T,
}

impl<T: PartialOrd> LineExtents<T> {
    /// Extend each side independently, keeping any minimum set by the caller.
    pub fn include(&mut self, up: T, down: T) {
        if up > self.up {
            self.up = up;
        }
        if down > self.down {
            self.down = down;
        }
    }
}

/// A measured box relative to its baseline. Keep the font's own order of
/// operations for the center so pixel rounding agrees with the writers.
#[derive(Clone, Copy)]
pub struct Measure {
    pub width: f32,
    pub up: f32,
    pub down: f32,
    pub half: f32,
}

impl Measure {
    pub fn text(width: f32, face: Face, font: &Font, size: f32) -> Self {
        Self {
            width,
            up: face.ascent(font) * size,
            down: face.descent(font) * size,
            half: face.half(font) * size,
        }
    }

    pub fn formula(m: MathBox) -> Self {
        Self {
            width: m.width,
            up: m.ascent,
            down: m.descent,
            half: (m.ascent - m.descent) * 0.5,
        }
    }

    /// Center relative to the anchor, before rounding either horizontal edge.
    pub fn center(self, pos: P, anchor: Anchor) -> P {
        let shift = match anchor {
            Anchor::West => self.width * 0.5,
            Anchor::Center => 0.0,
            Anchor::East => -self.width * 0.5,
        };
        P::new(pos.x + shift, pos.y + self.half)
    }

    /// Unrotated advance box in logical pixels, excluding glyph overhangs.
    pub fn bounds(self, pos: P, anchor: Anchor) -> Bounds {
        let (left, right) = anchor_span(pos.x, self.width, anchor);
        Bounds {
            min: P::new(left, pos.y - self.down),
            max: P::new(right, pos.y + self.up),
        }
    }
}
