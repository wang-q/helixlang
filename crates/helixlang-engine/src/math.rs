//! Resolve checked TeX fragments and chemical notation for the layout engine.
pub(crate) mod chemical;
mod fragment;
mod tex;

use crate::ast::Formula;
use helixlang_figure::ir::{MathStyle, Rgba};
use helixlang_math::fragment::Part;
pub use helixlang_math::{
    Prepared, Typeset, font_bytes, font_data, font_face, ttf_file, vertical,
};

pub use helixlang_syntax::tex::{ParseNode, parse};

/// Resolve and lay out a parsed formula for reuse across formats and sizes.
pub fn prepare(
    nodes: &[ParseNode],
    ink: Rgba,
    style: MathStyle,
) -> Result<Prepared, String> {
    helixlang_math::prepare(&tex::nodes(nodes)?, ink, style)
}

pub(crate) fn parts(
    formula: &Formula,
    style: MathStyle,
) -> Result<Vec<Part<'_>>, String> {
    match formula {
        Formula::Tex(tree) => fragment::lower(tree, style),
        Formula::Chem(f) => Ok(vec![Part::Math {
            source: f.source(),
            style,
            body: chemical::nodes(f.source(), f.parts()),
        }]),
    }
}

#[cfg(test)]
mod tests;
