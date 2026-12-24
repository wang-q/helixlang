//! Coordinate calculations shared by constant expressions and layout.

use crate::{ast, ir::P};

pub(crate) fn polar(angle: f32, radius: f32) -> P {
    let (sin, cos) = angle.to_radians().sin_cos();
    P::new(radius * cos, radius * sin)
}

/// Interpolate or travel a fixed distance along a ray. Only a fixed
/// distance needs a nonzero direction. Rotation preserves its length.
pub(crate) fn along(p: P, to: P, step: ast::Step, turn: Option<f32>) -> Option<P> {
    // A fraction only needs the usual drawing arithmetic. For a fixed
    // distance the squared length can overflow or underflow f32 even when
    // both endpoints and the displacement are representable.
    let (dx, dy, k) = match step {
        ast::Step::Part(t) => (to.x - p.x, to.y - p.y, t),
        ast::Step::Length(d) => {
            let dx = f64::from(to.x) - f64::from(p.x);
            let dy = f64::from(to.y) - f64::from(p.y);
            let len = (dx * dx + dy * dy).sqrt();
            if len == 0.0 {
                return None;
            }
            let k = f64::from(d) / len;
            ((dx * k) as f32, (dy * k) as f32, 1.)
        }
    };
    let (dx, dy) = match turn {
        Some(deg) => {
            let (sin, cos) = deg.to_radians().sin_cos();
            (dx * cos - dy * sin, dx * sin + dy * cos)
        }
        None => (dx, dy),
    };
    Some(P::new(p.x + dx * k, p.y + dy * k))
}

/// The foot of the perpendicular from `through` on the line `p`–`onto`.
///
/// The line, not the segment: TikZ's `($(b)!(a)!(c)$)` drops it on the line
/// through the two points, so a foot beyond an end is an answer, not an error.
/// `None` only when the two points that name the line are the same point.
pub(crate) fn foot(p: P, through: P, onto: P) -> Option<P> {
    let (x, y) = (f64::from(p.x), f64::from(p.y));
    let (dx, dy) = (f64::from(onto.x) - x, f64::from(onto.y) - y);
    let d2 = dx * dx + dy * dy;
    if d2 == 0.0 {
        return None;
    }
    let t = ((f64::from(through.x) - x) * dx + (f64::from(through.y) - y) * dy) / d2;
    Some(P::new((x + t * dx) as f32, (y + t * dy) as f32))
}
