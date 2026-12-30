//! Encode a figure or a sequence of layers as a transparent PNG.
pub use super::raster::{Layer, Raster, rasterize};
use crate::ir::Drawing;

/// Render at a positive integer number of pixels per logical unit.
/// Returns an error for invalid geometry, missing glyphs or oversized images.
pub fn to_png(fig: Drawing<'_>, scale: u32) -> Result<Vec<u8>, String> {
    render(fig, scale, &[Layer::Items(fig.items)])
}

/// Draw layers in order using the figure bounds and font.
pub fn render(
    fig: Drawing<'_>,
    scale: u32,
    layers: &[Layer],
) -> Result<Vec<u8>, String> {
    super::raster::paint(fig.font, fig.bounds, scale, layers, false)?
        .pixels
        .encode_png()
        .map_err(|e| e.to_string())
}
