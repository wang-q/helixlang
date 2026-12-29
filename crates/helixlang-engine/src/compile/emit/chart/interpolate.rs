//! Interpolation of one uninterrupted run, in local plot coordinates.
use super::{Diag, Key, Plot, err, word};
use crate::ir::{Item, P, Seg, Style, Subpath};
use kurbo::Point;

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
            self.between(wide(prev), wide(p), row, |q| pts.push(narrow(q)))?;
        }
        pts.push(p);
        Ok(())
    }

    pub(super) fn between(
        self,
        prev: Point,
        p: Point,
        row: usize,
        mut push: impl FnMut(Point),
    ) -> Result<(), Diag> {
        match self {
            Self::StepAfter => push(Point::new(p.x, prev.y)),
            Self::StepBefore => push(Point::new(prev.x, p.y)),
            Self::StepMid => {
                let mid = prev.x.midpoint(p.x);
                push(Point::new(mid, prev.y));
                push(Point::new(mid, p.y));
            }
            Self::Monotone { .. } if p.x <= prev.x => {
                return Err(self.order_error(row));
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn order_error(self, row: usize) -> Diag {
        let Self::Monotone { line, col } = self else {
            unreachable!("only monotone interpolation requires order")
        };
        Diag {
            line,
            col,
            msg: format!(
                "Monotone interpolation needs strictly increasing mapped x positions within each segment at data row {row}"
            ),
        }
    }
}

fn wide(p: P) -> Point {
    Point::new(f64::from(p.x), f64::from(p.y))
}

pub(super) fn narrow(p: Point) -> P {
    P::new(p.x as f32, p.y as f32)
}

// Steffen's slope limiter. A plateau or a change of direction has zero slope.
fn tangent(a: Point, b: Point, c: Point) -> f64 {
    let h0 = b.x - a.x;
    let h1 = c.x - b.x;
    let s0 = (b.y - a.y) / h0;
    let s1 = (c.y - b.y) / h1;
    if s0 * s1 <= 0. {
        return 0.;
    }
    let p = (s0 * h1 + s1 * h0) / (h0 + h1);
    p.abs().min(2. * s0.abs()).min(2. * s1.abs()).copysign(p)
}

// The two area edges and any separately drawn line use the same controls.
// Work in local coordinates until both edges have been checked for crossing.
pub(super) fn cubics(pts: &[P]) -> impl Iterator<Item = [P; 4]> {
    controls(pts, wide).map(|c| c.map(narrow))
}

pub(super) fn controls<T: Copy>(
    pts: &[T],
    point: impl Fn(T) -> Point,
) -> impl Iterator<Item = [Point; 4]> {
    debug_assert!(pts.len() >= 3);
    let mut slope = tangent(point(pts[0]), point(pts[1]), point(pts[2]));
    pts.windows(2).enumerate().map(move |(i, pair)| {
        let (a, b) = (point(pair[0]), point(pair[1]));
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let endpoint = || (3. * dy / dx - slope) * 0.5;
        let (left, right) = match (i, pts.get(i + 2)) {
            (0, _) => (endpoint(), slope),
            (_, Some(&c)) => (slope, tangent(a, b, point(c))),
            (_, None) => (slope, endpoint()),
        };
        let control = |p: Point, h: f64, t: f64| Point::new(p.x + h, p.y + h * t);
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
