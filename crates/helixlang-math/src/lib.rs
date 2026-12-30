//! Mathematical layout in em units, converted to figure coordinates at the baseline.
mod contours;
mod engine;
mod font;
mod hbox;
mod layout_box;
mod layout_options;
pub mod node;
mod resource_limits;
mod scoped_options;
mod spacing;
mod stacked_delim;
mod surd;
mod to_display;
mod types;
mod vbox;

pub use helixlang_figure::ir::{MathLayout as Prepared, Typeset};
pub use helixlang_figure::math_font::{
    font_bytes, font_data, font_face, ttf_file, vertical,
};

use engine::layout;
use helixlang_figure::ir::{MathStyle, Rgba};
use layout_options::LayoutOptions;
use node::Node;
use resource_limits::validate_layout;
use to_display::to_display_list;
use types::MathStyle as Engine;

/// Validate and lay out resolved nodes once, without generating SVG or pixel geometry.
pub fn prepare(nodes: &[Node], ink: Rgba, style: MathStyle) -> Result<Prepared, String> {
    resource_limits::validate_input(nodes)?;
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
