//! Resolve each marker batch at its position in a vector document.
use crate::{
    ClipBounds, Font,
    ir::{Item, Markers},
};
use std::borrow::Cow;

#[derive(Default)]
pub(crate) struct Scatter {
    #[cfg(feature = "png")]
    budget: helixdraw_geometry::scatter::RasterBudget,
}

pub(crate) enum Batch<I> {
    Paths(I),
    #[cfg(feature = "png")]
    Image(Option<crate::raster::Raster>),
}

impl Scatter {
    /// Remeasure in the current clip. A host can move a batch after compilation.
    pub(crate) fn export<'a>(
        &mut self,
        batch: &'a Markers,
        font: &'a Font,
        clip: ClipBounds,
    ) -> Result<Batch<impl Iterator<Item = Item> + use<'a>>, Cow<'static, str>> {
        match batch.raster_scale() {
            None => Ok(Batch::Paths(clip.paths(batch, font))),
            #[cfg(not(feature = "png"))]
            Some(_) => Err("Raster scatter requires the `png` feature".into()),
            #[cfg(feature = "png")]
            Some(scale) => {
                let region = self.budget.measure(batch, font, clip, scale)?;
                let image = region
                    .map(|r| crate::raster::paint_scatter(batch, font, r))
                    .transpose()?;
                Ok(Batch::Image(image))
            }
        }
    }
}
