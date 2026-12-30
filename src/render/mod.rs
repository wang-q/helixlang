//! Adapt compiled figures to the borrowed drawing APIs.
pub mod pdf;
#[cfg(feature = "png")]
pub mod png;
pub mod svg;
#[cfg(feature = "png")]
pub mod terminal;
