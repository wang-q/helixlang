//! Resolve checked TeX fragments for the layout engine.
mod fragment;
mod tex;

use crate::ast::Formula;
use helixdraw_typeset::fragment::Part;
pub use helixdraw_typeset::{
    Prepared, Typeset, font_bytes, font_data, font_face, ttf_file, vertical,
};
use helixlang_figure::ir::{MathStyle, Rgba};
pub use helixlang_syntax::tex::{ParseNode, parse};

/// Resolve and lay out a parsed formula for reuse across formats and sizes.
pub fn prepare(
    nodes: &[ParseNode],
    ink: Rgba,
    style: MathStyle,
) -> Result<Prepared, String> {
    helixdraw_typeset::prepare(&tex::nodes(nodes)?, ink, style)
}

pub(crate) fn parts(
    formula: &Formula,
    style: MathStyle,
) -> Result<Vec<Part<'_>>, String> {
    fragment::lower(&formula.0, style)
}

#[cfg(test)]
mod tests;
