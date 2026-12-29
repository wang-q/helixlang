//! Output formats sharing the same figure IR.

use crate::Font;
use crate::ir::{Bounds, Item, MarkerKind, Markers, P};

pub mod pdf;
#[cfg(feature = "png")]
pub mod png;
pub mod svg;

#[cfg(feature = "png")]
pub mod terminal;

/// A conservative envelope only. The renderer still applies the actual clip.
#[derive(Default, Clone, Copy)]
struct ClipBounds(Option<Bounds>);

impl ClipBounds {
    fn within(self, item: &Item, font: &Font, pixel: f32) -> Self {
        // For a Clip the compiler measures the region, even if it has no ink.
        let Some(b) = crate::compile::item_bounds(item, font).filter(|b| b.is_finite())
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

    fn paths(self, batch: &Markers, font: &Font) -> impl Iterator<Item = Item> {
        self.visible(batch, font).map(|(i, _)| batch.at(i))
    }

    /// Retain input order and the intersection with the clip, if measuring one.
    fn visible(
        self,
        batch: &Markers,
        font: &Font,
    ) -> impl Iterator<Item = (usize, Option<Bounds>)> {
        // One measurement for all copies of the same transformed outline.
        let outline = match (&batch.mark, self.0) {
            (MarkerKind::Outline(mark), Some(_)) => {
                crate::compile::item_bounds(&mark.at(P::new(0., 0.)), font)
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
                let bounds = match &batch.mark {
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
