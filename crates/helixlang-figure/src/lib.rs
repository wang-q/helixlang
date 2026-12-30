//! Resolved figures, named shapes and expression bindings.
//! Positions are in logical pixels with the y axis pointing up.

pub mod axis;
pub mod bounds;
pub mod geom;
mod geometry;
pub mod ir;
mod text;

pub use bounds::{bounds_of, figure_of, figure_of_with};
pub use geometry::shape;
pub use helixexpr as expr;
pub use helixlang_geometry::{mark, palette, scatter, tips, units};
pub use helixlang_ir::math_font;
pub use text::{font, runs};

pub use font::{Cut, Face, Font, text_width};
pub use ir::{
    Anchor, Arrow, Bounds, Cap, Drawing, Fading, Figure, Heads, Item, MathBox,
    MathStyle, P, Paint, Place, Rgba, Seg, Side, Style, Subpath, Tile, Tip, TipFill,
    TipKind, TipMode, Tips,
};
pub use shape::{ANCHORS, Shape, ShapeKind};
