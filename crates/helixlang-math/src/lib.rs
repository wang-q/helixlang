//! Mathematical layout in em units, converted to figure coordinates at the baseline.
mod engine;
mod font;
mod hbox;
mod katex_svg;
mod layout_box;
mod layout_options;
pub mod node;
mod parts;
mod resource_limits;
mod scoped_options;
mod spacing;
mod stacked_delim;
mod surd;
mod svg;
mod to_display;
mod types;
mod vbox;

pub use font::font_id::{font_bytes, font_data, font_face, ttf_file, vertical};
pub use parts::Typeset;
pub use svg::Fragment;

use engine::layout;
use helixlang_figure::ir::{MathStyle, Rgba};
use layout_options::LayoutOptions;
use node::Node;
use resource_limits::validate_layout;
use to_display::to_display_list;
use types::{MathStyle as Engine, display_item::DisplayList};

/// An owned layout in em units. Parts and SVG share the same unrounded positions.
#[derive(Debug)]
pub struct Prepared {
    list: DisplayList,
    // A zero-height box can have ink outside its nominal bounds.
    baseline: f64,
}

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
    Ok(Prepared {
        list: to_display_list(&result),
        baseline: result.height,
    })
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

/// Typesets a formula into an SVG fragment.
pub fn fragment(
    nodes: &[Node],
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Fragment, String> {
    Ok(prepare(nodes, ink, style)?.fragment(size))
}

impl Prepared {
    /// Write SVG without first rounding glyph coordinates to figure pixels.
    pub fn fragment(&self, size: f32) -> Fragment {
        let (body, view_box) = svg::fragment(&self.list, size);
        Fragment {
            body,
            view_box,
            ascent: self.baseline as f32 * size,
        }
    }
}

#[cfg(test)]
mod tests;
