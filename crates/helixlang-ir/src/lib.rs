//! Drawing instructions in logical pixels, with the y axis pointing up.
//! Each formula carries its own local geometry in em. A consumer can traverse
//! items without a compiler, expression evaluator or typesetting engine.

mod drawing;
pub use drawing::{Drawing, check_text};
pub mod font;
pub use font::math as math_font;
mod marker;
pub use marker::{MarkerOutline, OutlineCommand};
mod formula;
pub use formula::{
    MathDraw, MathLayout, MathPath, ProjectedMathPart, ProjectedMathPath, Typeset,
};
mod geometry;
mod item;
pub mod layout;
mod math;
mod source;
pub use source::{PicCall, SourceOrigin};
mod style;
mod text;
pub use text::TextPlacement;
mod tips;

pub use geometry::{Bounds, P, Seg, Subpath};
pub use item::{Disks, Item, MarkerKind, MarkerRaster, Markers};
pub use math::{MathBox, MathPart, MathPlacement, MathStyle, PathCmd, math_center};
pub use style::{
    Anchor, Cap, Dash, Fading, FillRule, Join, Paint, PaintPass, Rgba, Side, Stroke,
    Style, Tile, anchor_span, mix,
};
pub use tips::{
    ARROW_HEAD_HALF, Arrow, Heads, MAX_TIPS, Tip, TipFill, TipKind, TipMode, TipStack,
    Tips, head_len,
};

/// Check coordinates before passing a point to a layout or output transform.
pub fn point_is_finite(point: P) -> bool {
    point.is_finite()
}

/// Check the geometry of an item, including nested items.
pub fn geometry_is_finite(item: &Item) -> bool {
    item.geometry_is_finite()
}

pub fn outer_width(style: &Style) -> f32 {
    style.outer_width()
}
