//! Coordinate calculations shared by constant expressions and layout.

use crate::P;

/// Distance along a ray, selected by `lerp` or `toward`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// The fraction in `lerp`. Values outside `0..=1` extend the segment.
    Part(f32),
    /// The distance in logical pixels in `toward`.
    Length(f32),
}

pub fn polar(angle: f32, radius: f32) -> P {
    let (sin, cos) = angle.to_radians().sin_cos();
    P::new(radius * cos, radius * sin)
}

/// Interpolate or travel a fixed distance along a ray. Only a fixed
/// distance needs a nonzero direction. Rotation preserves its length.
pub fn along(p: P, to: P, step: Step, turn: Option<f32>) -> Option<P> {
    let (x, y) = (f64::from(p.x), f64::from(p.y));
    let (u, v) = (f64::from(to.x), f64::from(to.y));
    let (dx, dy) = (u - x, v - y);
    let angle = turn.unwrap_or_default();
    let scale = match step {
        // Weights keep both endpoints exact even when one dominates the other.
        Step::Part(t) if angle == 0. && (0.0..=1.0).contains(&t) => {
            let t = f64::from(t);
            let mix = |a, b| ((1. - t) * a + t * b) as f32;
            return Some(P::new(mix(x, u), mix(y, v)));
        }
        Step::Part(t) => f64::from(t),
        Step::Length(d) => {
            let len = (dx * dx + dy * dy).sqrt();
            if len == 0.0 {
                return None;
            }
            f64::from(d) / len
        }
    };
    let (dx, dy) = if angle == 0. {
        (dx, dy)
    } else {
        let (sin, cos) = f64::from(angle).to_radians().sin_cos();
        (dx * cos - dy * sin, dx * sin + dy * cos)
    };
    // Add a drawing-space displacement with the same rounding as `offset`.
    // A step can exceed f32 even when its destination is representable.
    let add = |base: f32, component: f64| {
        let d = component * scale;
        if (d as f32).is_finite() {
            base + d as f32
        } else {
            (f64::from(base) + d) as f32
        }
    };
    Some(P::new(add(p.x, dx), add(p.y, dy)))
}

/// The foot of the perpendicular from `through` on the line `p`–`onto`.
///
/// The line, not the segment: TikZ's `($(b)!(a)!(c)$)` drops it on the line
/// through the two points, so a foot beyond an end is an answer, not an error.
/// `None` only when the two points that name the line are the same point.
pub fn foot(p: P, through: P, onto: P) -> Option<P> {
    let (x, y) = (f64::from(p.x), f64::from(p.y));
    let (dx, dy) = (f64::from(onto.x) - x, f64::from(onto.y) - y);
    let d2 = dx * dx + dy * dy;
    if d2 == 0.0 {
        return None;
    }
    // The foot shares a projection along the line with `through` and a
    // normal component with both endpoints. Solve in this basis to avoid
    // adding a large displacement back to a distant endpoint.
    let dot = f64::from(through.x) * dx + f64::from(through.y) * dy;
    let cross = x * f64::from(onto.y) - y * f64::from(onto.x);
    Some(P::new(
        ((dot * dx + cross * dy) / d2) as f32,
        ((dot * dy - cross * dx) / d2) as f32,
    ))
}
