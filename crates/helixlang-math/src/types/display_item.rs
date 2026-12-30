use crate::types::Color;
use crate::types::path_command::PathCommand;

/// The final output of the layout engine: a flat list of drawing commands
/// with absolute coordinates, ready for platform renderers.
#[derive(Debug, Clone)]
pub struct DisplayList {
    pub items: Vec<DisplayItem>,
    pub width: f64,
    pub height: f64,
    pub depth: f64,
}

/// A single drawing instruction with absolute position.
#[derive(Debug, Clone, PartialEq)]
pub enum DisplayItem {
    /// Draw a glyph outline at the given position.
    GlyphPath {
        x: f64,
        y: f64,
        scale: f64,
        font: crate::font::FontId,
        char_code: u32,
        color: Color,
    },
    /// Draw a horizontal line (fraction bars, overlines, etc.).
    Line {
        x: f64,
        y: f64,
        width: f64,
        thickness: f64,
        color: Color,
        /// If true, render as a dashed line (for \hdashline).
        dashed: bool,
    },
    /// Draw a filled rectangle.
    Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        color: Color,
    },
    /// Draw an arbitrary SVG-style path (radical signs, large delimiters).
    Path {
        x: f64,
        y: f64,
        commands: Vec<PathCommand>,
        fill: bool,
        color: Color,
    },
}
