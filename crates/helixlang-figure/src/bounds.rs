//! Construct figures from resolved items.
use crate::{Bounds, Figure, Font, Item, P};
pub use helixdraw_geometry::bounds::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A figure from items a caller built itself, bounded the way the parser bounds
/// a file's.
///
/// The bounds are not decoration: the SVG writer makes its `viewBox` from them,
/// and a reader that fits the figure into a slot needs them too. Going through
/// the same pass means a drawn figure and a parsed one are the same kind of
/// object, which is the point of having the IR in the first place.
///
/// This only measures the supplied items; it does not run the source compiler's
/// validation or transformations. The caller must supply valid, resolved IR.
pub fn figure_of(items: Vec<Item>) -> Figure {
    figure_of_with(items, Font::builtin())
}

/// [`figure_of`] using `font` for UI text metrics and retaining it for writers.
/// Serif and mono retain their built-in metrics, as in `compile_with_font`.
pub fn figure_of_with(items: Vec<Item>, font: &Font) -> Figure {
    let bounds = bounds_of(&items, font).unwrap_or(Bounds::point(P::new(0.0, 0.0)));
    Figure {
        items,
        names: BTreeMap::new(),
        bounds,
        splits: Vec::new(),
        // Items a caller built itself have no page behind them, so there is
        // nothing to read back.
        bindings: BTreeMap::new(),
        font: Arc::new(font.clone()),
    }
}
