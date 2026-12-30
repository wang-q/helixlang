use super::font::{font_width, glyph_bytes, needs_actual_text};
use super::{Ctx, TextRun};
use crate::ir::{MathDraw, MathPart, P, PathCmd};
use crate::span;
use pdf_writer::Finish;
use pdf_writer::{Name, Str, TextStr};

impl Ctx<'_> {
    pub(super) fn text(&mut self, run: TextRun<'_>) -> Result<(), String> {
        let TextRun {
            pos,
            anchor,
            text,
            size,
            colour,
            face,
            cut,
            rotate,
            text_length,
        } = run;
        if size <= 0.0 || text.is_empty() {
            return Ok(());
        }
        if !size.is_finite() || !rotate.is_finite() {
            return Err(
                "PDF writer: font size or rotation angle is not finite".to_string()
            );
        }
        let index = self
            .fonts
            .index_of(face, cut)
            .ok_or_else(|| "PDF writer: no font for this text".to_string())?;
        let entry = &self.fonts.entries[index];
        if entry.chars.is_empty() && !text.is_empty() {
            return Err("PDF writer: no font for this text".to_string());
        }
        let width = font_width(entry, text, size);
        let count = text.chars().count();
        let target = text_length.filter(|target| count > 1 && target.is_finite());
        let (x0, x1) = span(pos.x, target.unwrap_or(width), anchor);
        let baseline = P::new(x0, pos.y);
        let (bx, by) = self.xy(baseline)?;
        // The run turns about the middle of its own line box, the same pivot
        // `src/svg/mod.rs` rotates about; a face's box is not always the figure
        // font's (mono is Courier's, serif its own file).
        let pivot = P::new(
            (x0 + x1) * 0.5,
            pos.y + face.half(&self.fonts.figure_font) * size,
        );
        let (px, py) = self.xy(pivot)?;
        let matrix = if rotate == 0.0 {
            [1.0, 0.0, 0.0, 1.0, bx, by]
        } else {
            let (sin, cos) = rotate.to_radians().sin_cos();
            // The glyph origin, turned about the pivot: `p + R(b - p)`. Rotating
            // the text frame at the origin and then adding `b` would move the
            // run by `(I - R)b` as well.
            let (dx, dy) = (bx - px, by - py);
            [
                cos,
                sin,
                -sin,
                cos,
                px + cos * dx - sin * dy,
                py + sin * dx + cos * dy,
            ]
        };
        let glyphs = glyph_bytes(entry, text)?;
        if glyphs.is_empty() {
            return Ok(());
        }
        let replacement = text.chars().any(|ch| needs_actual_text(entry, ch));
        self.alpha(colour.a, 1.0)?;
        self.fill_colour(colour)?;
        if replacement {
            let mut mark = self
                .content
                .begin_marked_content_with_properties(Name(b"Span"));
            mark.properties().actual_text(TextStr(text));
            mark.finish();
        }
        self.content.begin_text();
        self.content.set_font(Name(entry.name.as_bytes()), size);
        self.content.set_text_matrix(matrix);
        if let Some(target) = target {
            // `Tc` adds to every glyph's advance. Spreading the difference over
            // all characters would move the last glyph one gap short of the
            // target; the SVG writer's `lengthAdjust="spacing"` adjusts the
            // gaps between characters, so the divisor is one less than the
            // count. A single character has no gap to stretch.
            let spacing = (target - width) / (count - 1) as f32;
            self.content.set_char_spacing(spacing);
        }
        self.content.show(Str(&glyphs));
        if text_length.is_some() {
            self.content.set_char_spacing(0.0);
        }
        self.content.end_text();
        if replacement {
            self.content.end_marked_content();
        }
        Ok(())
    }

    pub(super) fn math(
        &mut self,
        pos: P,
        size: f32,
        parts: &crate::ir::MathLayout,
    ) -> Result<(), String> {
        if size <= 0.0 {
            return Ok(());
        }
        let left = pos.x;
        for part in parts.pixels(size) {
            match &part {
                MathPart::Glyph {
                    at,
                    size: glyph_size,
                    face,
                    ch,
                    color,
                } => {
                    if *glyph_size <= 0.0 {
                        continue;
                    }
                    let Some(index) = self.fonts.math_index(face) else {
                        return Err(format!("PDF writer: math font `{face}` not found"));
                    };
                    let entry = &self.fonts.entries[index];
                    let cid = entry.cids.get(ch).copied().ok_or_else(|| {
                        format!("PDF writer: math font `{face}` has no glyph for `{ch}`")
                    })?;
                    let replacement = needs_actual_text(entry, *ch);
                    let (x, y) = self.xy(P::new(left + at.x, pos.y + at.y))?;
                    self.alpha(color.a, 1.0)?;
                    self.fill_colour(*color)?;
                    if replacement {
                        let mut mark = self
                            .content
                            .begin_marked_content_with_properties(Name(b"Span"));
                        mark.properties().actual_text(TextStr(&ch.to_string()));
                        mark.finish();
                    }
                    self.content.begin_text();
                    self.content
                        .set_font(Name(entry.name.as_bytes()), *glyph_size);
                    self.content.set_text_matrix([1.0, 0.0, 0.0, 1.0, x, y]);
                    let cid_bytes = cid.to_be_bytes();
                    self.content.show(Str(&cid_bytes));
                    self.content.end_text();
                    if replacement {
                        self.content.end_marked_content();
                    }
                }
                MathPart::Rule {
                    at,
                    width,
                    thickness,
                    color,
                    dashed,
                } => {
                    if *dashed {
                        let dash = MathDraw::DASH_FACTOR * thickness;
                        if dash <= 0. || !dash.is_finite() {
                            return Err("PDF writer: invalid formula dash length".into());
                        }
                        let (x, y) = self.xy(P::new(left + at.x, pos.y + at.y))?;
                        let (end, _) =
                            self.xy(P::new(left + at.x + width, pos.y + at.y))?;
                        self.content.save_state();
                        self.alpha(1., color.a)?;
                        self.stroke_colour(*color)?;
                        self.content.set_line_width(*thickness);
                        self.content
                            .set_line_cap(pdf_writer::types::LineCapStyle::ButtCap);
                        self.content.set_dash_pattern([dash, dash], 0.);
                        self.content.move_to(x, y);
                        self.content.line_to(end, y);
                        self.content.stroke();
                        self.content.restore_state();
                        self.current = None;
                        continue;
                    }
                    let min = P::new(left + at.x, pos.y + at.y - thickness * 0.5);
                    let max = P::new(min.x + width, min.y + thickness);
                    self.rectangle(min, max, *color)?;
                }
                MathPart::Rect { at, size, color } => {
                    let min = P::new(left + at.x, pos.y + at.y);
                    let max = P::new(min.x + size.x, min.y + size.y);
                    self.rectangle(min, max, *color)?;
                }
                MathPart::Path {
                    cmds,
                    fill,
                    width,
                    color,
                } => {
                    let mut current = P::new(0.0, 0.0);
                    let mut subpath_start = None;
                    for cmd in cmds {
                        match *cmd {
                            PathCmd::Move(p) => {
                                let (x, y) = self.xy(P::new(left + p.x, pos.y + p.y))?;
                                self.content.move_to(x, y);
                                current = p;
                                subpath_start = Some(p);
                            }
                            PathCmd::Line(p) => {
                                let (x, y) = self.xy(P::new(left + p.x, pos.y + p.y))?;
                                self.content.line_to(x, y);
                                current = p;
                            }
                            PathCmd::Quad(c, p) => {
                                // A quadratic is the cubic whose two controls
                                // split the trip at a third and two thirds.
                                let c1 = P::new(
                                    current.x + 2.0 / 3.0 * (c.x - current.x),
                                    current.y + 2.0 / 3.0 * (c.y - current.y),
                                );
                                let c2 = P::new(
                                    p.x + 2.0 / 3.0 * (c.x - p.x),
                                    p.y + 2.0 / 3.0 * (c.y - p.y),
                                );
                                let (c1x, c1y) =
                                    self.xy(P::new(left + c1.x, pos.y + c1.y))?;
                                let (c2x, c2y) =
                                    self.xy(P::new(left + c2.x, pos.y + c2.y))?;
                                let (x, y) = self.xy(P::new(left + p.x, pos.y + p.y))?;
                                self.content.cubic_to(c1x, c1y, c2x, c2y, x, y);
                                current = p;
                            }
                            PathCmd::Cubic(c1, c2, p) => {
                                let (c1x, c1y) =
                                    self.xy(P::new(left + c1.x, pos.y + c1.y))?;
                                let (c2x, c2y) =
                                    self.xy(P::new(left + c2.x, pos.y + c2.y))?;
                                let (x, y) = self.xy(P::new(left + p.x, pos.y + p.y))?;
                                self.content.cubic_to(c1x, c1y, c2x, c2y, x, y);
                                current = p;
                            }
                            PathCmd::Close => {
                                self.content.close_path();
                                if let Some(start) = subpath_start {
                                    current = start;
                                }
                            }
                        }
                    }
                    if *fill {
                        self.alpha(color.a, 1.0)?;
                        self.fill_colour(*color)?;
                        self.content.fill_nonzero();
                    } else {
                        if !width.is_finite() || *width < 0.0 {
                            return Err("PDF writer: line width must be a finite positive number".to_string());
                        }
                        self.alpha(1.0, color.a)?;
                        self.stroke_colour(*color)?;
                        self.stroke_state(&MathDraw::outline_stroke(*color, *width));
                        self.content.stroke();
                    }
                }
            }
        }
        Ok(())
    }
}
