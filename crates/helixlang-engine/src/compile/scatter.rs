//! Check the total pixel budget and report the series that exceeds it.
use crate::{Diag, Font, Item};
use helixlang_figure::scatter::{ClipBounds, RasterBudget};

pub(super) fn check(items: &[Item], font: &Font) -> Result<(), Diag> {
    walk(
        items,
        font,
        ClipBounds::default(),
        &mut RasterBudget::default(),
    )
}

fn walk(
    items: &[Item],
    font: &Font,
    clip: ClipBounds,
    budget: &mut RasterBudget,
) -> Result<(), Diag> {
    for item in items {
        match item {
            Item::Clip { items, .. } => {
                walk(items, font, clip.within(item, font, 0.), budget)?;
            }
            Item::Opacity { items, .. } => walk(items, font, clip, budget)?,
            Item::Markers(batch) => {
                let Some(request) = batch.request() else {
                    continue;
                };
                budget
                    .measure(batch, font, clip, request.scale)
                    .map_err(|msg| Diag {
                        line: request.line,
                        col: request.col,
                        msg: msg.into(),
                    })?;
            }
            _ => {}
        }
    }
    Ok(())
}
