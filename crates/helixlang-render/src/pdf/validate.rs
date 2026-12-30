use crate::ir::{Fading, Item, MarkerKind, MathDraw, Paint, Rgba, Style, TipFill};

pub(super) fn pdf_values_are_finite(item: &Item) -> bool {
    if !crate::ir::geometry_is_finite(item)
        || item
            .style()
            .is_some_and(|style| !style_values_are_finite(style))
    {
        return false;
    }
    match item {
        Item::Markers(batch) => match batch.kind() {
            MarkerKind::Outline(mark) => style_values_are_finite(&mark.style),
            MarkerKind::Circles(disks) => {
                style_values_are_finite(&disks.style)
                    && disks
                        .colors
                        .as_ref()
                        .is_none_or(|colors| colors.iter().copied().all(rgba_is_finite))
            }
        },
        Item::Text { color, .. } if !rgba_is_finite(*color) => false,
        Item::Math { parts, .. } => parts.items.iter().all(|part| match part {
            MathDraw::Glyph { color, .. }
            | MathDraw::Line { color, .. }
            | MathDraw::Rect { color, .. }
            | MathDraw::Path { color, .. } => rgba_is_finite(*color),
        }),
        Item::Opacity { items, opacity, .. } => {
            (0.0..=1.0).contains(opacity) && items.iter().all(pdf_values_are_finite)
        }
        Item::Clip { region, items } => {
            pdf_values_are_finite(region) && items.iter().all(pdf_values_are_finite)
        }
        _ => true,
    }
}

fn style_values_are_finite(style: &Style) -> bool {
    style.stroke.is_none_or(rgba_is_finite)
        && style.double.is_none_or(rgba_is_finite)
        && style.fill.as_ref().is_none_or(paint_values_are_finite)
        && style.fading.is_none_or(|fade| match fade {
            Fading::Side { angle, .. } => angle.is_finite(),
            Fading::Circle { solid } | Fading::Ring { solid } => solid.is_finite(),
        })
        && style
            .heads
            .start
            .iter()
            .chain(style.heads.end.iter())
            .all(|tip| {
                tip.ink.is_none_or(rgba_is_finite)
                    && match tip.fill {
                        TipFill::Colour(color) => rgba_is_finite(color),
                        TipFill::Open | TipFill::Ink | TipFill::Path => true,
                    }
            })
}

fn paint_values_are_finite(paint: &Paint) -> bool {
    match paint {
        Paint::Solid(color)
        | Paint::Ball(color)
        | Paint::Fade(color)
        | Paint::Pattern { color, .. } => rgba_is_finite(*color),
        Paint::Shade { top, bottom, angle } => {
            rgba_is_finite(*top) && rgba_is_finite(*bottom) && angle.is_finite()
        }
        Paint::Radial { center, edge } => {
            rgba_is_finite(*center) && rgba_is_finite(*edge)
        }
    }
}

fn rgba_is_finite(color: Rgba) -> bool {
    [color.r, color.g, color.b, color.a]
        .into_iter()
        .all(f32::is_finite)
}
