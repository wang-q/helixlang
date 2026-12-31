//! Typeset resolved formulas and text fragments in baseline-relative coordinates.
mod contours;
mod engine;
pub mod fragment;
mod hbox;
mod layout_box;
mod layout_options;
mod metrics;
pub mod node;
mod resource_limits;
mod scoped_options;
mod spacing;
mod stacked_delim;
mod surd;
mod to_display;
mod types;
mod vbox;

pub use helixlang_ir::font::math::{
    font_bytes, font_data, font_face, ttf_file, vertical,
};
pub use helixlang_ir::{MathLayout as Prepared, Typeset};

use engine::layout;
use helixlang_ir::{MathStyle, Rgba};
use layout_options::LayoutOptions;
use node::Node;
use resource_limits::validate_layout;
use to_display::to_display_list;
use types::MathStyle as Engine;

/// Validate and lay out resolved nodes once, without generating SVG or pixel geometry.
pub fn prepare(nodes: &[Node], ink: Rgba, style: MathStyle) -> Result<Prepared, String> {
    let mut remaining = resource_limits::MAX_LAYOUT_OUTPUT_ITEMS;
    prepare_with_budget(nodes, ink, style, &mut remaining)
}

fn prepare_with_budget(
    nodes: &[Node],
    ink: Rgba,
    style: MathStyle,
    remaining: &mut usize,
) -> Result<Prepared, String> {
    resource_limits::validate_input(nodes, remaining)?;
    // The engine's `Text` is TeX's text style, which is the one an inline
    // formula gets. Spelling the mapping here rather than re-exporting the
    // engine's enum keeps the rest of the crate from learning eight style names
    // it never uses.
    let engine = match style {
        MathStyle::Display => Engine::Display,
        MathStyle::Inline => Engine::Text,
    };
    let opts = LayoutOptions::default().with_style(engine).with_color(ink);
    let result = layout(nodes, &opts);
    validate_layout(&result)?;
    Ok(to_display_list(&result))
}

/// Measures a formula and cuts it into drawable pieces.
///
/// One layout pass, so the box and the pieces can never disagree.
pub fn typeset(
    nodes: &[Node],
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Typeset, String> {
    Ok(prepare(nodes, ink, style)?.typeset(size))
}

#[cfg(test)]
mod tests;
