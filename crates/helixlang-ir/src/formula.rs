//! Local formula geometry in em, measured right and down from the top left.
use super::{Cap, Join, MathBox, MathPart, P, PathCmd, Rgba, Stroke};
use crate::font::math::{FontId, glyph_slot};

/// The final output of the layout engine: a flat list of drawing commands
/// with absolute coordinates, ready for platform renderers.
#[derive(Debug, Clone)]
pub struct MathLayout {
    /// Nominal baseline before expanding the visible area, in em.
    pub baseline: f64,
    /// Axis for aligning fallback glyphs, in em above the baseline.
    pub axis: f64,
    /// Drawing order, back to front.
    pub items: Vec<MathDraw>,
    /// Horizontal advance in em.
    pub width: f64,
    /// Height above the baseline after including visible ink.
    pub height: f64,
    /// Depth below the baseline after including visible ink.
    pub depth: f64,
}

/// A single drawing instruction with absolute position.
#[derive(Debug, Clone, PartialEq)]
pub enum MathDraw {
    /// Draw a glyph outline at the given position.
    Glyph {
        x: f64,
        y: f64,
        scale: f64,
        font: FontId,
        /// Unicode character after layout, before mapping it to a font slot.
        char_code: u32,
        color: Rgba,
    },
    /// Draw a horizontal line (fraction bars, overlines, etc.).
    Line {
        x: f64,
        y: f64,
        width: f64,
        thickness: f64,
        color: Rgba,
        /// If true, render as a dashed line (for \hdashline).
        dashed: bool,
    },
    /// Draw a filled rectangle.
    Rect {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        color: Rgba,
    },
    /// All contours of a path share a single nonzero fill or round stroke.
    Path {
        x: f64,
        y: f64,
        commands: Vec<MathPath>,
        fill: bool,
        color: Rgba,
    },
}

impl MathDraw {
    /// Stroke width of an unfilled outline, in em.
    pub const OUTLINE_WIDTH: f32 = 0.04;
    /// Both the ink and the gap of a dashed rule, in units of its thickness.
    pub const DASH_FACTOR: f32 = 3.0;

    /// An unfilled formula contour uses a solid round pen at the projected width.
    pub fn outline_stroke(color: Rgba, width: f32) -> Stroke {
        Stroke {
            color,
            width,
            cap: Cap::Round,
            join: Join::Round,
            miterlimit: 10.,
            dash: None,
            dashphase: 0.,
        }
    }
}

/// Local contour commands relative to the origin of a formula path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MathPath {
    MoveTo {
        x: f64,
        y: f64,
    },
    LineTo {
        x: f64,
        y: f64,
    },
    CubicTo {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        x: f64,
        y: f64,
    },
    QuadTo {
        x1: f64,
        y1: f64,
        x: f64,
        y: f64,
    },
    Close,
}

impl MathPath {
    /// Apply the same coordinate transform to the endpoint and all controls.
    pub fn map_points(mut self, map: impl Fn(f64, f64) -> (f64, f64)) -> Self {
        let apply = |x: &mut f64, y: &mut f64| (*x, *y) = map(*x, *y);
        match &mut self {
            Self::MoveTo { x, y } | Self::LineTo { x, y } => apply(x, y),
            Self::QuadTo { x1, y1, x, y } => {
                apply(x1, y1);
                apply(x, y);
            }
            Self::CubicTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                apply(x1, y1);
                apply(x2, y2);
                apply(x, y);
            }
            Self::Close => {}
        }
        self
    }
}

/// A formula laid out once: what it measures, and what it is made of.
#[derive(Debug)]
pub struct Typeset {
    /// Measured box, in logical pixels.
    pub metrics: MathBox,
    /// Drawable pieces, in the formula's own frame.
    pub parts: Vec<MathPart>,
}

/// A view of one formula instruction in baseline-relative, y-up logical pixels.
/// The font stays typed and the path borrows its original contours.
#[derive(Debug, Clone, Copy)]
pub enum ProjectedMathPart<'a> {
    /// A character at its baseline origin and scaled em size.
    Glyph {
        at: P,
        size: f32,
        font: FontId,
        /// Character in the drawing, for example `𝑥`.
        ch: char,
        /// Character in the font's cmap, for example `x` in Math-Italic.
        slot: char,
        color: Rgba,
    },
    /// Horizontal rule starting at the left end of its center line.
    Rule {
        at: P,
        width: f32,
        thickness: f32,
        dashed: bool,
        color: Rgba,
    },
    /// Filled rectangle with its bottom left corner at `at`.
    Rect { at: P, size: P, color: Rgba },
    /// Contours sharing a fill or stroke.
    Path {
        cmds: ProjectedMathPath<'a>,
        fill: bool,
        width: f32,
        color: Rgba,
    },
}

/// A borrowed formula path projected one command at a time.
#[derive(Debug, Clone, Copy)]
pub struct ProjectedMathPath<'a> {
    commands: &'a [MathPath],
    x: f64,
    y: f64,
    ascent: f32,
    size: f32,
}

impl ProjectedMathPath<'_> {
    /// Project endpoints and control points relative to the formula baseline.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = PathCmd> + '_ {
        let at = |x: f64, y: f64| {
            P::new(
                (self.x + x) as f32 * self.size,
                (self.ascent - (self.y + y) as f32) * self.size,
            )
        };
        self.commands.iter().map(move |cmd| match *cmd {
            MathPath::MoveTo { x, y } => PathCmd::Move(at(x, y)),
            MathPath::LineTo { x, y } => PathCmd::Line(at(x, y)),
            MathPath::QuadTo { x1, y1, x, y } => PathCmd::Quad(at(x1, y1), at(x, y)),
            MathPath::CubicTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => PathCmd::Cubic(at(x1, y1), at(x2, y2), at(x, y)),
            MathPath::Close => PathCmd::Close,
        })
    }
}

impl From<ProjectedMathPart<'_>> for MathPart {
    fn from(part: ProjectedMathPart<'_>) -> Self {
        match part {
            ProjectedMathPart::Glyph {
                at,
                size,
                font,
                slot,
                color,
                ..
            } => Self::Glyph {
                at,
                size,
                face: font.as_str().to_owned(),
                ch: slot,
                color,
            },
            ProjectedMathPart::Rule {
                at,
                width,
                thickness,
                dashed,
                color,
            } => Self::Rule {
                at,
                width,
                thickness,
                dashed,
                color,
            },
            ProjectedMathPart::Rect { at, size, color } => {
                Self::Rect { at, size, color }
            }
            ProjectedMathPart::Path {
                cmds,
                fill,
                width,
                color,
            } => Self::Path {
                cmds: cmds.iter().collect(),
                fill,
                width,
                color,
            },
        }
    }
}

impl ProjectedMathPart<'_> {
    pub(super) fn geometry_is_finite(&self) -> bool {
        match self {
            Self::Glyph { at, size, .. } => at.is_finite() && size.is_finite(),
            Self::Rule {
                at,
                width,
                thickness,
                ..
            } => at.is_finite() && width.is_finite() && thickness.is_finite(),
            Self::Rect { at, size, .. } => at.is_finite() && size.is_finite(),
            Self::Path { cmds, width, .. } => {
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

impl MathLayout {
    /// Extra space on the left and right, in em, for embedded glyphs and rectangles
    /// extending beyond the advance. These margins do not move anchors.
    pub fn horizontal_overhang(&self) -> (f64, f64) {
        let (mut left, mut right) = (0_f64, self.width);
        for item in &self.items {
            let (start, end) = match item {
                MathDraw::Rect { x, width, .. } => (*x, x + width),
                MathDraw::Glyph {
                    x,
                    scale,
                    font,
                    char_code,
                    ..
                } => {
                    let Some([min, _, max, _]) = font.glyph_bounds(*char_code) else {
                        continue;
                    };
                    (x + min * scale, x + max * scale)
                }
                _ => continue,
            };
            left = left.min(start);
            right = right.max(end);
        }
        (-left, right - self.width)
    }

    /// Project without allocating font names or intermediate path buffers.
    pub fn projected(&self, size: f32) -> impl Iterator<Item = ProjectedMathPart<'_>> {
        // The engine works in em, y down, with the top of the box at y = 0. Our
        // frame is y up with the origin on the baseline.
        let asc = self.height as f32;
        let px = move |v: f64| v as f32 * size;
        let up = move |v: f64| (asc - v as f32) * size;
        self.items.iter().map(move |item| match item {
            MathDraw::Glyph {
                x,
                y,
                scale,
                font,
                char_code,
                color,
            } => ProjectedMathPart::Glyph {
                at: P::new(px(*x), up(*y)),
                size: px(*scale),
                font: *font,
                ch: char::from_u32(*char_code).unwrap_or(char::REPLACEMENT_CHARACTER),
                slot: glyph_slot(*font, *char_code),
                color: *color,
            },
            MathDraw::Line {
                x,
                y,
                width,
                thickness,
                color,
                dashed,
            } => ProjectedMathPart::Rule {
                dashed: *dashed,
                at: P::new(px(*x), up(*y)),
                width: px(*width),
                thickness: px(*thickness),
                color: *color,
            },
            MathDraw::Rect {
                x,
                y,
                width,
                height,
                color,
            } => ProjectedMathPart::Rect {
                // Bottom-left: `y` is the top edge, `height` grows downward.
                at: P::new(px(*x), up(*y + *height)),
                size: P::new(px(*width), px(*height)),
                color: *color,
            },
            MathDraw::Path {
                x,
                y,
                commands,
                fill,
                color,
            } => ProjectedMathPart::Path {
                cmds: ProjectedMathPath {
                    commands,
                    x: *x,
                    y: *y,
                    ascent: asc,
                    size,
                },
                fill: *fill,
                width: size * MathDraw::OUTLINE_WIDTH,
                color: *color,
            },
        })
    }

    /// Return owned parts with face names and font slots. Use
    /// [`projected`](Self::projected) to also access the original characters.
    pub fn pixels(&self, size: f32) -> impl Iterator<Item = MathPart> + '_ {
        self.projected(size).map(MathPart::from)
    }

    /// Convert the visible dimensions to logical pixels.
    pub fn metrics(&self, size: f32) -> MathBox {
        MathBox {
            width: self.width as f32 * size,
            ascent: self.height as f32 * size,
            descent: self.depth as f32 * size,
        }
    }

    /// Collect all parts for clients using baseline-relative pixels.
    pub fn typeset(&self, size: f32) -> Typeset {
        Typeset {
            metrics: self.metrics(size),
            parts: self.pixels(size).collect(),
        }
    }
}
