//! Positions, bounds, named places and subpaths.

use crate::shape::Shape;

/// A point in logical pixels, y up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct P {
    /// Horizontal coordinate.
    pub x: f32,
    /// Vertical coordinate, pointing up.
    pub y: f32,
}

impl P {
    /// Builds a point.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Shifts the point by `(dx, dy)`.
    pub const fn shifted(self, dx: f32, dy: f32) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }

    pub(crate) fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// Axis-aligned geometric bounds; paint alpha does not shrink them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    /// Lower-left corner.
    pub min: P,
    /// Upper-right corner.
    pub max: P,
}

impl Default for Bounds {
    fn default() -> Self {
        Self::ORIGIN
    }
}

impl Bounds {
    /// Bounds of a single point.
    pub const fn point(p: P) -> Self {
        Self { min: p, max: p }
    }

    /// Degenerate bounds at the origin, for `Figure::default`.
    pub const ORIGIN: Self = Self {
        min: P::new(0.0, 0.0),
        max: P::new(0.0, 0.0),
    };

    /// Grows the bounds so they contain `p`.
    pub fn include(&mut self, p: P) {
        self.min.x = self.min.x.min(p.x);
        self.min.y = self.min.y.min(p.y);
        self.max.x = self.max.x.max(p.x);
        self.max.y = self.max.y.max(p.y);
    }

    /// Width and height.
    pub fn size(&self) -> (f32, f32) {
        (self.max.x - self.min.x, self.max.y - self.min.y)
    }

    /// Whether both corners and the resulting width and height are finite.
    pub fn is_finite(&self) -> bool {
        let (width, height) = self.size();
        [
            self.min.x, self.min.y, self.max.x, self.max.y, width, height,
        ]
        .iter()
        .all(|value| value.is_finite())
    }

    /// Grows the bounds by `pad` on every side: how far a stroke's ink reaches
    /// outside the geometry it was drawn on.
    pub fn grow(self, pad: f32) -> Self {
        Self {
            min: P::new(self.min.x - pad, self.min.y - pad),
            max: P::new(self.max.x + pad, self.max.y + pad),
        }
    }
}

/// What one name in a figure stands for.
///
/// A name is a place, and a closed shape is a place with eight more around it.
/// Keeping both in one table is the point: `(frame)` has one interpretation, and
/// two statements cannot quietly claim the same word
/// (`docs/HELIXLANG.md` §2.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// A `point`, or the center of a shape asked for by its bare name.
    Point(P),
    /// A named shape or group box, reduced to what its anchors need.
    Shape(Shape),
}

impl Place {
    /// Where the name sits when no anchor is named: a point's position, or a
    /// shape's middle. `(frame)` therefore means `(frame.center)`.
    pub fn at(&self) -> P {
        match self {
            Place::Point(p) => *p,
            Place::Shape(s) => s.center,
        }
    }
}

/// One piece of an [`Item::Path`](crate::ir::Item::Path), after its start point.
///
/// Deliberately two kinds and no arc: a rounded corner is a cubic with the
/// classic handle (`κ = 4/3·tan π/8`), which is what TikZ draws too, and an arc
/// here would need a second spelling of the same curve. A path that truly needs
/// an arc waits for a figure that asks for one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    /// Straight on to this point.
    Line(P),
    /// Cubic Bézier to `to`.
    Curve {
        /// First control point.
        c1: P,
        /// Second control point.
        c2: P,
        /// End point.
        to: P,
    },
}

/// One continuous run of an [`Item::Path`](crate::ir::Item::Path).
///
/// A path of one subpath is a stroke from its start to its last point. Two or
/// more are the pieces of one stroke that do not touch: the pen lifts between
/// them, and the fill still counts the whole as one face, which is the point.
#[derive(Clone, Debug, PartialEq)]
pub struct Subpath {
    /// Where this run starts.
    pub start: P,
    /// The segments after it.
    pub segs: Vec<Seg>,
    /// Whether the last point joins `start`.
    pub closed: bool,
}

impl Subpath {
    /// A run from its start, its segments and whether it closes.
    pub fn new(start: P, segs: Vec<Seg>, closed: bool) -> Self {
        Self {
            start,
            segs,
            closed,
        }
    }
}
