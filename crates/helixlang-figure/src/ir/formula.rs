//! Local formula geometry in em, measured right and down from the top left.
use super::{MathBox, MathPart, P, PathCmd, Rgba};
use crate::math_font::{FontId, katex_ttf_glyph_char};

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
    /// Draw an arbitrary contour (radical signs, large delimiters).
    Path {
        x: f64,
        y: f64,
        commands: Vec<MathPath>,
        fill: bool,
        color: Rgba,
    },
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

/// A formula laid out once: what it measures, and what it is made of.
#[derive(Debug)]
pub struct Typeset {
    /// Measured box, in logical pixels.
    pub metrics: MathBox,
    /// Drawable pieces, in the formula's own frame.
    pub parts: Vec<MathPart>,
}

impl MathLayout {
    /// Project this layout into baseline-relative figure coordinates.
    pub fn pixels(&self, size: f32) -> impl Iterator<Item = MathPart> + '_ {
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
            } => MathPart::Glyph {
                at: P::new(px(*x), up(*y)),
                size: px(*scale),
                face: font.as_str().to_owned(),
                ch: katex_ttf_glyph_char(*font, *char_code),
                color: *color,
            },
            MathDraw::Line {
                x,
                y,
                width,
                thickness,
                color,
                dashed,
            } => MathPart::Rule {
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
            } => MathPart::Rect {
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
            } => {
                // Path coordinates are relative to `(x, y)`, all in em.
                let tx = *x;
                let ty = *y;
                let at = |qx: f64, qy: f64| P::new(px(tx + qx), up(ty + qy));
                let mut cmds = Vec::with_capacity(commands.len());
                for cmd in commands {
                    cmds.push(match *cmd {
                        MathPath::MoveTo { x, y } => PathCmd::Move(at(x, y)),
                        MathPath::LineTo { x, y } => PathCmd::Line(at(x, y)),
                        MathPath::QuadTo { x1, y1, x, y } => {
                            PathCmd::Quad(at(x1, y1), at(x, y))
                        }
                        MathPath::CubicTo {
                            x1,
                            y1,
                            x2,
                            y2,
                            x,
                            y,
                        } => PathCmd::Cubic(at(x1, y1), at(x2, y2), at(x, y)),
                        MathPath::Close => PathCmd::Close,
                    });
                }
                MathPart::Path {
                    cmds,
                    fill: *fill,
                    width: size * 0.04,
                    color: *color,
                }
            }
        })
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
