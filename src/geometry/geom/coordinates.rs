//! Coordinate calculations shared by constant expressions and layout.

use crate::{ast, ir::P};

pub(crate) fn polar(angle: f32, radius: f32) -> P {
    let (sin, cos) = angle.to_radians().sin_cos();
    P::new(radius * cos, radius * sin)
}

/// Interpolate or travel a fixed distance along a ray. Only a fixed
/// distance needs a nonzero direction. Rotation preserves its length.
pub(crate) fn along(p: P, to: P, step: ast::Step, turn: Option<f32>) -> Option<P> {
    let (dx, dy) = (to.x - p.x, to.y - p.y);
    let len = (dx * dx + dy * dy).sqrt();
    let (dx, dy) = match turn {
        Some(deg) => {
            let (sin, cos) = deg.to_radians().sin_cos();
            (dx * cos - dy * sin, dx * sin + dy * cos)
        }
        None => (dx, dy),
    };
    let k = match step {
        ast::Step::Part(t) => t,
        ast::Step::Length(d) => {
            if len == 0.0 {
                return None;
            }
            d / len
        }
    };
    Some(P::new(p.x + dx * k, p.y + dy * k))
}

/// The foot of the perpendicular from `through` on the line `p`–`onto`.
///
/// The line, not the segment: TikZ's `($(b)!(a)!(c)$)` drops it on the line
/// through the two points, so a foot beyond an end is an answer, not an error.
/// `None` only when the two points that name the line are the same point.
pub(crate) fn foot(p: P, through: P, onto: P) -> Option<P> {
    let (dx, dy) = (onto.x - p.x, onto.y - p.y);
    let d2 = dx * dx + dy * dy;
    if d2 == 0.0 {
        return None;
    }
    let t = ((through.x - p.x) * dx + (through.y - p.y) * dy) / d2;
    Some(P::new(p.x + t * dx, p.y + t * dy))
}
