//! Size scatter images before allocation. Paint one at a time on vector export.
use super::{Canvas, MAX_PIXELS, Raster, Transform, sk};
use crate::ast::Diag;
use crate::ir::{Bounds, Item, Markers, P};
use crate::render::ClipBounds;
use crate::{Font, bounds_of};

const TOO_LARGE: &str = "Scatter images exceed 64 megapixels in total. Reduce the raster scale or chart size";

struct Region {
    bounds: Bounds,
    width: u32,
    height: u32,
}

fn crop(batch: &Markers, font: &Font, clip: ClipBounds) -> Option<Bounds> {
    if clip.0.is_none() {
        return bounds_of(&batch.extremes()?, font);
    }
    // Clip each footprint before taking the union. Two outliers on opposite
    // sides must not count as an image spanning the whole window.
    clip.visible(batch, font)
        .filter_map(|(_, b)| b)
        .reduce(|mut a, b| {
            a.include(b.min);
            a.include(b.max);
            a
        })
}

fn measure(
    batch: &Markers,
    font: &Font,
    clip: ClipBounds,
    scale: u32,
) -> Result<Option<Region>, &'static str> {
    let Some(b) = crop(batch, font, clip) else {
        return Ok(None);
    };
    // Round outwards and leave one transparent pixel for the filter.
    let s = f64::from(scale);
    let extent = |lo: f32, hi: f32| {
        let a = (f64::from(lo) * s).floor() - 1.;
        let b = (f64::from(hi) * s).ceil() + 1.;
        ((a / s) as f32, (b / s) as f32, (b - a) as u32)
    };
    let (l, r, width) = extent(b.min.x, b.max.x);
    let (bottom, top, height) = extent(b.min.y, b.max.y);
    let bounds = Bounds {
        min: P::new(l, bottom),
        max: P::new(r, top),
    };
    if width == 0 || height == 0 || l >= r || bottom >= top || !bounds.is_finite() {
        return Err("Invalid scatter raster dimensions");
    }
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(TOO_LARGE);
    }
    Ok(Some(Region {
        bounds,
        width,
        height,
    }))
}

pub(crate) fn check(items: &[Item], font: &Font) -> Result<(), Diag> {
    let mut remaining = MAX_PIXELS;
    walk(items, font, ClipBounds::default(), &mut remaining)
}

fn walk(
    items: &[Item],
    font: &Font,
    clip: ClipBounds,
    remaining: &mut u64,
) -> Result<(), Diag> {
    for item in items {
        match item {
            Item::Clip { items, .. } => {
                walk(items, font, clip.within(item, font, 0.), remaining)?;
            }
            Item::Opacity { items, .. } => walk(items, font, clip, remaining)?,
            Item::Markers(batch) => {
                let Some(request) = batch.raster else {
                    continue;
                };
                let error = |msg: &str| Diag {
                    line: request.line,
                    col: request.col,
                    msg: msg.into(),
                };
                if let Some(r) =
                    measure(batch, font, clip, request.scale).map_err(error)?
                {
                    let pixels = u64::from(r.width) * u64::from(r.height);
                    *remaining = remaining
                        .checked_sub(pixels)
                        .ok_or_else(|| error(TOO_LARGE))?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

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
    .markers(batch, font, ClipBounds(Some(bounds)))?;
    Ok(Some(Raster::new(bounds, pixels).interpolate(true)))
}
