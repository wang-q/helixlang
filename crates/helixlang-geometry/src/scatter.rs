//! Scatter batches, clip envelopes and raster dimensions.

use crate::ir::{Bounds, Disks, Item, MarkerKind, MarkerRaster, Markers, P, Style};
use crate::mark;
use crate::{Font, bounds_of};

pub fn circles(
    centers: Vec<P>,
    disks: Box<Disks>,
    raster: Option<MarkerRaster>,
) -> Item {
    Item::Markers(Box::new(Markers::new(
        centers,
        MarkerKind::Circles(disks),
        raster,
    )))
}

pub fn outline(
    centers: Vec<P>,
    spec: &mark::Spec,
    style: &Style,
    direction: (f32, f32),
    raster: Option<MarkerRaster>,
) -> Item {
    let mark = mark::prepare(spec, style, direction, 1.);
    Item::Markers(Box::new(Markers::new(
        centers,
        MarkerKind::Outline(Box::new(mark)),
        raster,
    )))
}

pub fn translate(batch: &mut Markers, delta: P) {
    batch.translate(delta)
}

pub fn request(batch: &Markers) -> Option<MarkerRaster> {
    batch.request()
}

/// A conservative envelope only. The renderer still applies the actual clip.
#[derive(Default, Clone, Copy)]
pub struct ClipBounds(Option<Bounds>);

impl ClipBounds {
    pub fn new(bounds: Bounds) -> Self {
        Self(Some(bounds))
    }

    pub fn within(self, item: &Item, font: &Font, pixel: f32) -> Self {
        // For a Clip the compiler measures the region, even if it has no ink.
        let Some(b) = crate::bounds::item_bounds(item, font).filter(|b| b.is_finite())
        else {
            return self;
        };
        let extent = b
            .min
            .x
            .abs()
            .max(b.min.y.abs())
            .max(b.max.x.abs())
            .max(b.max.y.abs());
        // Allow for coordinate formatting, f32 arithmetic and a mask pixel.
        let mut b = b.grow(0.02 + extent * 8. * f32::EPSILON + pixel);
        if let Some(parent) = self.0 {
            b.min.x = b.min.x.max(parent.min.x);
            b.min.y = b.min.y.max(parent.min.y);
            b.max.x = b.max.x.min(parent.max.x);
            b.max.y = b.max.y.min(parent.max.y);
        }
        Self(Some(b))
    }

    pub fn paths(self, batch: &Markers, font: &Font) -> impl Iterator<Item = Item> {
        self.visible(batch, font).map(|(i, _)| batch.at(i))
    }

    /// Retain input order and the intersection with the clip, if measuring one.
    fn visible(
        self,
        batch: &Markers,
        font: &Font,
    ) -> impl Iterator<Item = (usize, Option<Bounds>)> {
        // One measurement for all copies of the same transformed outline.
        let outline = match (batch.kind(), self.0) {
            (MarkerKind::Outline(mark), Some(_)) => {
                crate::bounds::item_bounds(&mark.at(P::new(0., 0.)), font)
            }
            _ => None,
        };
        batch
            .centers()
            .iter()
            .enumerate()
            .filter_map(move |(i, &p)| {
                let Some(view) = self.0 else {
                    return Some((i, None));
                };
                let bounds = match batch.kind() {
                    MarkerKind::Outline(_) => outline.map(|b| Bounds {
                        min: P::new(p.x + b.min.x, p.y + b.min.y),
                        max: P::new(p.x + b.max.x, p.y + b.max.y),
                    }),
                    MarkerKind::Circles(d) => {
                        Some(Bounds::point(p).grow(d.radius_at(i) + d.style.edge()))
                    }
                };
                let Some(mut b) = bounds else {
                    return Some((i, None));
                };
                b.min.x = b.min.x.max(view.min.x);
                b.min.y = b.min.y.max(view.min.y);
                b.max.x = b.max.x.min(view.max.x);
                b.max.y = b.max.y.min(view.max.y);
                (b.min.x <= b.max.x && b.min.y <= b.max.y).then_some((i, Some(b)))
            })
    }
}

pub const MAX_PIXELS: u64 = 64 * 1024 * 1024;

pub const TOO_LARGE: &str = "Scatter images exceed 64 megapixels in total. Reduce the raster scale or chart size";

pub struct Region {
    pub bounds: Bounds,
    pub width: u32,
    pub height: u32,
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

/// Measure one image independently of any other batches.
pub fn measure(
    batch: &Markers,
    font: &Font,
    clip: ClipBounds,
    scale: u32,
) -> Result<Option<Region>, &'static str> {
    RasterBudget::default().measure(batch, font, clip, scale)
}

/// All rasterized scatter series on a page share the same pixel limit,
/// including series inside clips and transparency groups.
#[derive(Default)]
pub struct RasterBudget {
    used: u64,
}

impl RasterBudget {
    /// Measure the visible image and count its pixels before allocation.
    pub fn measure(
        &mut self,
        batch: &Markers,
        font: &Font,
        clip: ClipBounds,
        scale: u32,
    ) -> Result<Option<Region>, &'static str> {
        if scale == 0 {
            return Err("Invalid scatter raster dimensions");
        }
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
        let pixels = u64::from(width) * u64::from(height);
        if pixels > MAX_PIXELS - self.used {
            return Err(TOO_LARGE);
        }
        self.used += pixels;
        Ok(Some(Region {
            bounds,
            width,
            height,
        }))
    }
}
