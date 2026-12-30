//! Paint one scatter image at a time on vector export.
use super::{Canvas, Raster, Transform, sk};
use crate::{Font, ir::Markers};
use helixlang_figure::scatter::{ClipBounds, Region, measure};

pub(in crate::render) fn paint(
    batch: &Markers,
    font: &Font,
    clip: ClipBounds,
    scale: u32,
) -> Result<Option<Raster>, String> {
    // Hosts may reuse the same markers in a different clip after compilation.
    let Some(Region {
        bounds,
        width,
        height,
    }) = measure(batch, font, clip, scale)?
    else {
        return Ok(None);
    };
    let mut pixels =
        sk::Pixmap::new(width, height).ok_or("Invalid scatter raster canvas")?;
    let (w, h) = bounds.size();
    let (sx, sy) = (width as f32 / w, height as f32 / h);
    let transform =
        Transform::from_row(sx, 0., 0., -sy, -sx * bounds.min.x, sy * bounds.max.y);
    Canvas {
        pixels: &mut pixels,
        transform,
        mask: None,
    }
    .markers(batch, font, ClipBounds::new(bounds))?;
    Ok(Some(Raster::new(bounds, pixels).interpolate(true)))
}
