//! PNG output for compiled figures.
use crate::Figure;
use helixdraw_render::png;
pub use png::{Layer, Raster};

/// Render a region for reuse in vector documents.
pub fn rasterize(
    fig: &Figure,
    bounds: crate::Bounds,
    scale: u32,
    layers: &[Layer],
) -> Result<Raster, String> {
    png::rasterize(&fig.font, bounds, scale, layers)
}

/// Render at a positive integer number of pixels per logical unit.
/// Returns an error for invalid geometry, missing glyphs or oversized images.
pub fn to_png(fig: &Figure, scale: u32) -> Result<Vec<u8>, String> {
    png::to_png(fig.drawing(), scale)
}

/// Draw layers in order using the figure bounds and font.
pub fn render(fig: &Figure, scale: u32, layers: &[Layer]) -> Result<Vec<u8>, String> {
    png::render(fig.drawing(), scale, layers)
}
