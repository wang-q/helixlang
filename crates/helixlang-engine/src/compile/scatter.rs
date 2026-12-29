//! Check the total pixel budget and report the series that exceeds it.
use crate::{Diag, Font, Item};
use helixlang_figure::scatter::{ClipBounds, MAX_PIXELS, TOO_LARGE, measure, request};

pub(super) fn check(items: &[Item], font: &Font) -> Result<(), Diag> {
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
                let Some(request) = request(batch) else {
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
