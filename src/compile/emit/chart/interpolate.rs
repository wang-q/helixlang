//! Interpolation of one uninterrupted run, in local plot coordinates.
use super::{Diag, Key, Plot, err, word};
use crate::ir::{Item, P, Seg, Style, Subpath};

#[derive(Clone, Copy)]
pub(super) enum Interpolation {
    Linear,
    StepAfter,
    StepBefore,
    StepMid,
    Monotone { line: u32, col: u32 },
}

impl Interpolation {
    pub(super) fn read(key: &Key, band: bool) -> Result<Self, Diag> {
        let mode = match word(key)? {
            "linear" => Self::Linear,
            "step-after" => Self::StepAfter,
            "step-before" => Self::StepBefore,
            "step-mid" => Self::StepMid,
            "monotone" => Self::Monotone {
                line: key.line,
                col: key.col,
            },
            value => {
                return Err(err(
                    key,
                    format!(
                        "Unknown `interpolate` value {value:?}. Expected linear, step-after, step-before, step-mid or monotone"
                    ),
                ));
            }
        };
        if band && !matches!(mode, Self::Linear) {
            return Err(err(key, "An error band requires linear interpolation"));
        }
        Ok(mode)
    }

    // Only the original observations participate in gap detection and error bars.
    pub(super) fn append(self, pts: &mut Vec<P>, p: P, row: usize) -> Result<(), Diag> {
        if let Some(&prev) = pts.last() {
            match self {
                Self::StepAfter => pts.push(P::new(p.x, prev.y)),
                Self::StepBefore => pts.push(P::new(prev.x, p.y)),
                Self::StepMid => {
                    let mid = prev.x.midpoint(p.x);
                    pts.extend([P::new(mid, prev.y), P::new(mid, p.y)]);
                }
                Self::Monotone { line, col } if p.x <= prev.x => {
                    return Err(Diag {
                        line,
                        col,
                        msg: format!(
                            "Monotone interpolation needs strictly increasing mapped x positions within each segment at data row {row}"
                        ),
                    });
                }
                _ => {}
            }
        }
        pts.push(p);
        Ok(())
    }
}

// Steffen's slope limiter. A plateau or a change of direction has zero slope.
fn tangent(a: P, b: P, c: P) -> f64 {
    let h0 = b.x as f64 - a.x as f64;
    let h1 = c.x as f64 - b.x as f64;
    let s0 = (b.y as f64 - a.y as f64) / h0;
    let s1 = (c.y as f64 - b.y as f64) / h1;
    if s0 * s1 <= 0. {
        return 0.;
    }
    let p = (s0 * h1 + s1 * h0) / (h0 + h1);
    p.abs().min(2. * s0.abs()).min(2. * s1.abs()).copysign(p)
}

// The two area edges and any separately drawn line use the same controls.
// Work in local coordinates until both edges have been checked for crossing.
pub(super) fn cubics(pts: &[P]) -> impl Iterator<Item = [P; 4]> {
    debug_assert!(pts.len() >= 3);
    let mut slope = tangent(pts[0], pts[1], pts[2]);
    pts.windows(2).enumerate().map(move |(i, pair)| {
        let (a, b) = (pair[0], pair[1]);
        let dx = b.x as f64 - a.x as f64;
        let dy = b.y as f64 - a.y as f64;
        let endpoint = || (3. * dy / dx - slope) * 0.5;
        let (left, right) = match (i, pts.get(i + 2)) {
            (0, _) => (endpoint(), slope),
            (_, Some(&c)) => (slope, tangent(a, b, c)),
            (_, None) => (slope, endpoint()),
        };
        let control = |p: P, h: f64, t: f64| {
            P::new((p.x as f64 + h) as f32, (p.y as f64 + h * t) as f32)
        };
        slope = right;
        [a, control(a, dx / 3., left), control(b, -dx / 3., right), b]
    })
}

impl Plot<'_, '_> {
    pub(super) fn monotone(&mut self, pts: &[P], style: Style) {
        // A single open subpath keeps the dash phase across all intervals.
        let segs = cubics(pts)
            .map(|[_, c1, c2, to]| Seg::Curve {
                c1: self.frame.apply(c1),
                c2: self.frame.apply(c2),
                to: self.frame.apply(to),
            })
            .collect();
        self.compiler.push(Item::Path {
            subpaths: vec![Subpath {
                start: self.frame.apply(pts[0]),
                segs,
                closed: false,
            }],
            style,
        });
    }
}
