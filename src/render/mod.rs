//! Output formats sharing the same figure IR.

pub mod pdf;
#[cfg(feature = "png")]
pub mod png;
pub mod svg;

#[cfg(feature = "png")]
pub mod terminal;
