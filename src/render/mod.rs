//! Output formats sharing the same figure IR.

use helixlang_figure::scatter::ClipBounds;

pub mod pdf;
#[cfg(feature = "png")]
pub mod png;
pub mod svg;

#[cfg(feature = "png")]
pub mod terminal;
