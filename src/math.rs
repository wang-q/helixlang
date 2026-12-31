//! String-based formula convenience API. Figure writers consume resolved IR.
pub use crate::svg::Fragment;
use crate::{MathStyle, Rgba, ir::MathLayout, svg};
pub use helixlang_engine::math::{
    Typeset, font_bytes, font_data, font_face, ttf_file, vertical,
};

/// One layout shared by pixel geometry and SVG fragments.
#[derive(Debug)]
pub struct Prepared {
    /// Drawing commands ready for an `Item::Math`.
    pub layout: MathLayout,
}

impl Prepared {
    /// Convert the layout into baseline-relative figure parts.
    pub fn typeset(&self, size: f32) -> Typeset {
        self.layout.typeset(size)
    }
    /// Serialize the layout without reinterpreting TeX.
    pub fn fragment(&self, size: f32) -> Fragment {
        svg::formula_fragment(&self.layout, size)
    }
}

/// Parse and lay out a formula once.
///
/// ```
/// use helixlang::{math, MathStyle, Rgba};
/// let formula = math::prepare(r"\frac{1}{2}", Rgba::rgb(0., 0., 0.), MathStyle::Display)?;
/// let parts = formula.typeset(18.);
/// let svg = formula.fragment(18.);
/// assert_eq!(parts.metrics.ascent, svg.ascent);
/// # Ok::<(), String>(())
/// ```
pub fn prepare(latex: &str, ink: Rgba, style: MathStyle) -> Result<Prepared, String> {
    let nodes = helixlang_engine::math::parse(latex)?;
    let layout = helixlang_engine::math::prepare(&nodes, ink, style)?;
    Ok(Prepared { layout })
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

/// Parse and render a standalone formula fragment.
pub fn fragment(
    latex: &str,
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Fragment, String> {
    Ok(prepare(latex, ink, style)?.fragment(size))
}
