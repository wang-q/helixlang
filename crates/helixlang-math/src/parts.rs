//! Convert unrounded em coordinates to baseline-relative figure parts.
use crate::Prepared;
use crate::font::katex_ttf_glyph_char;
use crate::types::{PathCommand, display_item::DisplayItem};
use helixlang_figure::ir::{MathBox, MathPart, P, PathCmd};

/// A formula laid out once: what it measures, and what it is made of.
#[derive(Debug)]
pub struct Typeset {
    /// Measured box, in logical pixels.
    pub metrics: MathBox,
    /// Drawable pieces, in the formula's own frame.
    pub parts: Vec<MathPart>,
}

impl Prepared {
    /// Project this layout into baseline-relative figure coordinates.
    pub fn typeset(&self, size: f32) -> Typeset {
        let list = &self.list;
        // The engine works in em, y down, with the top of the box at y = 0. Our
        // frame is y up with the origin on the baseline.
        let asc = list.height as f32;
        let px = |v: f64| v as f32 * size;
        let up = |v: f64| (asc - v as f32) * size;
        let mut parts = Vec::with_capacity(list.items.len());
        for item in &list.items {
            parts.push(match item {
                DisplayItem::GlyphPath {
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
                DisplayItem::Line {
                    x,
                    y,
                    width,
                    thickness,
                    color,
                    ..
                } => MathPart::Rule {
                    at: P::new(px(*x), up(*y)),
                    width: px(*width),
                    thickness: px(*thickness),
                    color: *color,
                },
                DisplayItem::Rect {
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
                DisplayItem::Path {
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
                            PathCommand::MoveTo { x, y } => PathCmd::Move(at(x, y)),
                            PathCommand::LineTo { x, y } => PathCmd::Line(at(x, y)),
                            PathCommand::QuadTo { x1, y1, x, y } => {
                                PathCmd::Quad(at(x1, y1), at(x, y))
                            }
                            PathCommand::CubicTo {
                                x1,
                                y1,
                                x2,
                                y2,
                                x,
                                y,
                            } => PathCmd::Cubic(at(x1, y1), at(x2, y2), at(x, y)),
                            PathCommand::Close => PathCmd::Close,
                        });
                    }
                    MathPart::Path {
                        cmds,
                        fill: *fill,
                        width: size * 0.04,
                        color: *color,
                    }
                }
            });
        }
        Typeset {
            metrics: MathBox {
                width: list.width as f32 * size,
                ascent: list.height as f32 * size,
                descent: list.depth as f32 * size,
            },
            parts,
        }
    }
}
