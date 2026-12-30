//! Resolve TeX and chemical notation for the same mathematical layout engine.
pub(crate) mod chemical;
mod tex;

use crate::ast::Formula;
use helixlang_figure::ir::{MathStyle, Rgba};
pub use helixlang_math::{
    Prepared, Typeset, font_bytes, font_data, font_face, ttf_file, vertical,
};

/// Parse and lay out one TeX formula for reuse across output formats and sizes.
///
/// The ink and style belong to the layout. Choose a size in logical pixels
/// when requesting pixel geometry.
pub fn prepare(latex: &str, ink: Rgba, style: MathStyle) -> Result<Prepared, String> {
    helixlang_math::prepare(&tex::nodes(latex)?, ink, style)
}

/// Parse and measure a TeX formula, returning its drawable parts.
pub fn typeset(
    latex: &str,
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Typeset, String> {
    Ok(prepare(latex, ink, style)?.typeset(size))
}

pub(crate) fn prepare_formula(
    input: &Formula,
    ink: Rgba,
    style: MathStyle,
) -> Result<Prepared, String> {
    let nodes = match input {
        Formula::Tex(text) => tex::nodes(text)?,
        Formula::Chem(f) => chemical::nodes(f.source(), f.parts()),
    };
    helixlang_math::prepare(&nodes, ink, style)
}

#[cfg(test)]
mod tests;
