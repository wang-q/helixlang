//! Typeset formula geometry.

use super::{Anchor, Bounds, P, Rgba, anchor_span};

/// Which of TeX's two formula styles a formula is set in.
///
/// The symbols are the same size either way; what changes is the inside. In
/// `Inline`, a fraction's numerator and denominator drop a script level and a
/// `\sum`'s limits sit to the right of it — that is what keeps a formula from
/// growing sideways and vertically when it shares a line with prose. In
/// `Display`, they get the room TeX gives a formula that stands alone.
///
/// The default is `Display`, which is the opposite of TeX's own default and
/// deliberate: a figure has no lines of prose to sit inside, so a formula here
/// is almost always a thing standing on its own. `Inline` is for the case that
/// does look like a line — a label set beside a value, where the formula has to
/// keep the height of the text next to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MathStyle {
    /// TeX's display style: full-size fractions, limits stacked over and under.
    #[default]
    Display,
    /// TeX's text style: smaller fractions, limits pushed to the side.
    Inline,
}

/// Metrics of a typeset formula, in logical pixels.
#[derive(Clone, Copy, Debug, Default)]
pub struct MathBox {
    /// Advance width from the left edge of the box.
    pub width: f32,
    /// Height above the baseline.
    pub ascent: f32,
    /// Depth below the baseline.
    pub descent: f32,
}

/// A formula in drawing coordinates, before rotation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MathPlacement {
    /// Left end of the baseline, the origin of [`MathLayout::pixels`](crate::MathLayout::pixels).
    pub origin: P,
    /// Pivot for rotation, measured from the baseline before rounding the edges.
    pub center: P,
    /// Axis-aligned box with the full ascent and descent.
    pub bounds: Bounds,
}

impl MathBox {
    /// Position this box at a baseline anchor in logical pixels.
    pub fn place(self, pos: P, anchor: Anchor) -> MathPlacement {
        let (left, right) = anchor_span(pos.x, self.width, anchor);
        MathPlacement {
            origin: P::new(left, pos.y),
            center: math_center(self, pos, anchor),
            bounds: Bounds {
                min: P::new(left, pos.y - self.descent),
                max: P::new(right, pos.y + self.ascent),
            },
        }
    }
}

/// Center of a formula given its baseline position and horizontal anchor.
pub fn math_center(metrics: MathBox, pos: P, anchor: Anchor) -> P {
    let shift = match anchor {
        Anchor::West => metrics.width * 0.5,
        Anchor::Center => 0.0,
        Anchor::East => -metrics.width * 0.5,
    };
    P::new(
        pos.x + shift,
        pos.y + (metrics.ascent - metrics.descent) * 0.5,
    )
}

/// One segment of an outline, in the formula's own frame.
#[derive(Clone, Copy, Debug)]
pub enum PathCmd {
    /// Start a new contour.
    Move(P),
    /// Straight to.
    Line(P),
    /// Quadratic with the given control point.
    Quad(P, P),
    /// Cubic with two control points.
    Cubic(P, P, P),
    /// Close the contour back to its start.
    Close,
}

/// One drawing instruction of a typeset formula, relative to the formula box's
/// left baseline (y up, logical pixels).
///
/// This is deliberately **not** a general path type: it is the closed set of
/// things a formula is made of. Anything else the typesetter produces is a
/// reason to extend this enum, not to widen [`Item`](crate::Item).
#[derive(Clone, Debug)]
pub enum MathPart {
    /// One glyph, placed by its own baseline origin.
    Glyph {
        /// Baseline origin of the glyph.
        at: P,
        /// Em size of the glyph: the formula's size times the script scale.
        size: f32,
        /// Face, as the typesetter names it (`Main-Regular`, `Math-Italic`, …).
        face: String,
        /// The character to draw from that face.
        ch: char,
        /// Colour.
        color: Rgba,
    },
    /// A horizontal rule (fraction bar, `\bar`), centred on `at.y`.
    Rule {
        /// Left end, on the rule's centre line.
        at: P,
        /// Length.
        width: f32,
        /// Thickness.
        thickness: f32,
        /// Use equal dashes and gaps, each three times the rule thickness.
        dashed: bool,
        /// Colour.
        color: Rgba,
    },
    /// A filled box.
    Rect {
        /// Bottom-left corner.
        at: P,
        /// Width and height.
        size: P,
        /// Colour.
        color: Rgba,
    },
    /// A filled or stroked outline, such as an overbrace.
    Path {
        /// Contours, in the formula's frame.
        cmds: Vec<PathCmd>,
        /// Fill the outline, or stroke it.
        fill: bool,
        /// Stroke width, used when `fill` is false.
        width: f32,
        /// Colour.
        color: Rgba,
    },
}

impl MathPart {
    pub(super) fn geometry_is_finite(&self) -> bool {
        match self {
            MathPart::Glyph { at, size, .. } => at.is_finite() && size.is_finite(),
            MathPart::Rule {
                at,
                width,
                thickness,
                ..
            } => at.is_finite() && width.is_finite() && thickness.is_finite(),
            MathPart::Rect { at, size, .. } => at.is_finite() && size.is_finite(),
            MathPart::Path { cmds, width, .. } => {
                width.is_finite()
                    && cmds.iter().all(|cmd| match cmd {
                        PathCmd::Move(p) | PathCmd::Line(p) => p.is_finite(),
                        PathCmd::Quad(a, b) => a.is_finite() && b.is_finite(),
                        PathCmd::Cubic(a, b, c) => {
                            a.is_finite() && b.is_finite() && c.is_finite()
                        }
                        PathCmd::Close => true,
                    })
            }
        }
    }
}
