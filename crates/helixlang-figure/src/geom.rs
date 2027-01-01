//! Path geometry and layered figure construction.
use crate::{Figure, Item};
pub use helixdraw_geometry::geom::*;

/// Draw lower depths first, preserving order at equal depth.
pub fn layered_figure(mut layers: Vec<(i32, Vec<Item>)>) -> Figure {
    layers.sort_by_key(|l| l.0);
    let mut items = vec![];
    let mut splits = vec![];
    let mut previous = None;
    for (depth, mut batch) in layers {
        if batch.is_empty() {
            continue;
        }
        if previous.is_some_and(|p| p != depth) {
            splits.push(items.len());
        }
        items.append(&mut batch);
        previous = Some(depth);
    }
    let mut fig = crate::figure_of(items);
    fig.splits = splits;
    fig
}
