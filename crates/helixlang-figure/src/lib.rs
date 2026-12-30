//! Resolved figures, geometry and font metrics shared by HelixLang's compiler and writers.
//! Positions are in logical pixels with the y axis pointing up.

pub mod axis;
pub mod bounds;
mod geometry;
pub mod ir;
mod math_alpha;
pub mod math_font;
pub mod palette;
mod path;
pub mod scatter;
mod text;
pub mod units;

pub use bounds::{bounds_of, figure_of, figure_of_with};
pub use geometry::{geom, shape};
pub use helixexpr as expr;
pub use path::{mark, tips};
pub use text::{font, runs};

pub use font::{Cut, Face, Font, text_width};
pub use ir::{
    Anchor, Arrow, Bounds, Cap, Fading, Figure, Heads, Item, MathBox, MathStyle, P,
    Paint, Place, Rgba, Seg, Side, Style, Subpath, Tile, Tip, TipFill, TipKind, TipMode,
    Tips,
};
pub use shape::{ANCHORS, Shape, ShapeKind};

mod base64;
#[doc(hidden)]
pub use base64::base64;
