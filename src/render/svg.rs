//! SVG output for compiled figures.
use crate::Figure;
use helixdraw_render::svg;
pub use svg::{Fragment, SvgOptions, formula_fragment, with_alt};

/// Embed only the TrueType glyphs used by selectable text.
pub fn to_svg_with_subsets(fig: &Figure) -> Result<String, String> {
    svg::to_svg_with_subsets(fig.drawing())
}

/// Wrap an SVG with embedded TrueType subsets in an HTML page.
pub fn to_html_with_subsets(fig: &Figure, title: &str) -> Result<String, String> {
    svg::to_html_with_subsets(fig.drawing(), title)
}

/// Reports non-finite geometry, invalid XML text, failed scatter exports and
/// missing glyphs when outlining text.
pub fn to_svg_with_options(fig: &Figure, options: SvgOptions) -> Result<String, String> {
    svg::to_svg_with_options(fig.drawing(), options)
}

/// Writes selectable SVG text with each used TTF or OTF file embedded in full.
pub fn to_svg_with_fonts(fig: &Figure) -> Result<String, String> {
    svg::to_svg_with_fonts(fig.drawing())
}

/// Writes a figure as an SVG document.
///
/// Output width and height are each at least one logical pixel. The caller must
/// supply valid IR; this writer does not return validation diagnostics.
///
/// # Panics
/// Panics on non-finite geometry, invalid XML text or a failed scatter export. Use
/// [`to_svg_with_options`] for unchecked IR.
pub fn to_svg(fig: &Figure) -> String {
    svg::to_svg(fig.drawing())
}

/// Writes an SVG with source-line attributes on each IR item.
///
/// `origins` must have one entry per top-level item in `fig`, and each clip
/// origin must have one child per item inside that clip. The ordinary
/// [`to_svg`] output remains unchanged and carries no source attributes.
pub fn to_svg_with_source_map(
    fig: &Figure,
    origins: &[crate::SourceOrigin],
) -> Result<String, &'static str> {
    svg::to_svg_with_source_map(fig.drawing(), origins)
}

/// Keep the viewBox in logical units and express the viewport in millimetres.
#[cfg(feature = "png")]
pub fn to_print_svg(
    fig: &Figure,
    images: &[(usize, &crate::png::Raster)],
) -> Result<String, String> {
    svg::to_print_svg(fig.drawing(), images)
}

/// Print physical dimensions and embed the glyphs used by selectable labels.
#[cfg(feature = "png")]
pub fn to_print_svg_with_subsets(
    fig: &Figure,
    images: &[(usize, &crate::png::Raster)],
) -> Result<String, String> {
    svg::to_print_svg_with_subsets(fig.drawing(), images)
}

/// Writes a figure into a page whose background is the palette's `bg`, so the
/// browser preview uses the figure's background colour.
///
/// # Panics
/// Panics on non-finite geometry, invalid XML text in the figure or title, or
/// a failed scatter export. Use [`to_html_with_options`] to receive a diagnostic.
pub fn to_html(fig: &Figure, title: &str) -> String {
    svg::to_html(fig.drawing(), title)
}

/// Writes an HTML page using the given SVG options.
pub fn to_html_with_options(
    fig: &Figure,
    title: &str,
    options: SvgOptions,
) -> Result<String, String> {
    svg::to_html_with_options(fig.drawing(), title, options)
}

/// Writes an HTML page with the same full font files as [`to_svg_with_fonts`].
pub fn to_html_with_fonts(fig: &Figure, title: &str) -> Result<String, String> {
    svg::to_html_with_fonts(fig.drawing(), title)
}
