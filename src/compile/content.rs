//! Baseline layout shared by prose, formulas, labels and rows.

use super::{Compiler, coords::Xf, style::Keys};
use crate::ast::{Diag, RowPiece, Stmt};
use crate::font::{Face, Font};
use crate::ir::{Anchor, Item, MathBox, MathStyle, P, Rgba};
use crate::{math, runs};

pub(super) fn anchor_span(x: f32, w: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + w),
        Anchor::Center => (x - w * 0.5, x + w * 0.5),
        Anchor::East => (x - w, x),
    }
}

/// Move a run's box center around a shared pivot; writers rotate each run
/// around its own box center, so its baseline must retain that local offset.
pub(super) fn turned_text(
    pos: P,
    center: P,
    anchor: Anchor,
    w: f32,
    half: f32,
    turn: f32,
) -> P {
    if turn == 0.0 {
        return pos;
    }
    let (x0, x1) = anchor_span(pos.x, w, anchor);
    let middle = (x0 + x1) / 2.0;
    let dx = middle - center.x;
    let dy = pos.y + half - center.y;
    let (sin, cos) = turn.to_radians().sin_cos();
    P::new(
        center.x + dx * cos - dy * sin - (middle - pos.x),
        center.y + dx * sin + dy * cos - half,
    )
}

/// Half a lower-case `x` at this size, in pixels: how far `mid` sits above the
/// baseline.
///
/// One expression for both readers — a line of type and a shape's box — so the
/// two cannot disagree about what `mid` means.
pub(super) fn half_ex(face: Face, font: &Font, size: f32) -> f32 {
    0.5 * face.x_height(font) * size
}

/// A measured box relative to its baseline. Keep the font's own order of
/// operations for the center so pixel rounding agrees with the writers.
#[derive(Clone, Copy)]
pub(super) struct Measure {
    pub width: f32,
    pub up: f32,
    pub down: f32,
    pub half: f32,
}

impl Measure {
    pub fn text(width: f32, face: Face, font: &Font, size: f32) -> Self {
        Self {
            width,
            up: face.ascent(font) * size,
            down: face.descent(font) * size,
            half: face.half(font) * size,
        }
    }

    pub fn formula(m: MathBox) -> Self {
        Self {
            width: m.width,
            up: m.ascent,
            down: m.descent,
            half: (m.ascent - m.descent) * 0.5,
        }
    }
}

/// Keep the unrounded advance independent of the visible, pixel-aligned run.
pub(super) struct MeasuredRun<'a> {
    pub words: &'a str,
    pub lead: f32,
    pub width: f32,
    pub advance: f32,
}

pub(super) fn measure_run<'a>(
    run: &'a runs::Run,
    face: Face,
    size: f32,
    font: &Font,
) -> MeasuredRun<'a> {
    let words = run.text.trim();
    let advance = face.width(font, run.cut, &run.text, size);
    let lead = &run.text[..run.text.len() - run.text.trim_start().len()];
    MeasuredRun {
        words,
        advance,
        lead: face.width(font, run.cut, lead, size),
        width: if words.len() == run.text.len() {
            advance
        } else {
            face.width(font, run.cut, words, size)
        },
    }
}

/// A baseline and its measured pieces before a shared rotation.
#[derive(Default)]
struct Row {
    items: Vec<(Item, Measure)>,
    up: f32,
    down: f32,
}

impl Row {
    fn push(&mut self, item: Item, measure: Measure) {
        let Measure { up, down, .. } = measure;
        self.up = self.up.max(up);
        self.down = self.down.max(down);
        self.items.push((item, measure));
    }

    fn turn(&mut self, start: P, end: f32, angle: f32) {
        if angle == 0.0 {
            return;
        }
        let pivot = P::new((start.x + end) * 0.5, start.y + (self.up - self.down) * 0.5);
        for (item, m) in &mut self.items {
            let (Item::Text { pos, .. } | Item::Math { pos, .. }) = item else {
                unreachable!()
            };
            *pos = turned_text(*pos, pivot, Anchor::West, m.width, m.half, angle);
        }
    }
}

impl Compiler<'_> {
    /// How wide each line of a block is, in pixels.
    pub(super) fn line_widths(
        &self,
        lines: &[Vec<runs::Run>],
        face: Face,
        size: f32,
        font: &Font,
    ) -> Vec<f32> {
        lines
            .iter()
            .map(|line| {
                line.iter()
                    .map(|run| face.width(font, run.cut, &run.text, size))
                    .sum()
            })
            .collect()
    }

    pub(super) fn emit_row(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Row {
            at, pieces, keys, ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let start = self.point(at, xf, line);
        let mut keys = self.keys(keys.clone());
        self.no_opacity(&mut keys, "`row`");
        self.no_zigzag(&mut keys, "`row`");
        self.no_shadow(&mut keys, "`row`");
        self.no_fading(&mut keys, "`row`");
        let rotate = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
        let mut row = Row::default();
        let size = keys.nonnegative("size", &mut self.diags).unwrap_or(12.0);
        let face = keys.face(&mut self.diags);
        let color = keys.ink_color("color", Rgba::rgb(0.95, 0.97, 1.0), &mut self.diags);
        let gap = keys.num("gap", &mut self.diags).unwrap_or(6.0);
        let style = self.resolve_words(&mut keys, "`row`");
        self.no_ends(&style, line, "`row`");
        // Every piece is laid from the left edge of the one before it,
        // on one baseline: the row is a line of prose, and a formula in
        // the middle of it sits on that prose's baseline, not on its
        // own centre.
        let mut x = start.x;
        for (k, piece) in pieces.iter().enumerate() {
            let last_piece = k + 1 == pieces.len();
            let (RowPiece::Text(_, local) | RowPiece::Math(_, local)) = piece;
            let mut local = Keys::new(local.clone());
            let size = local.nonnegative("size", &mut self.diags).unwrap_or(size);
            let color = local.ink_color("color", color, &mut self.diags);
            match piece {
                RowPiece::Text(text, _) => {
                    let face = local.face_named("face", &mut self.diags).unwrap_or(face);
                    let cut = local.cut(&mut self.diags);
                    self.report_leftovers(&local);
                    let lines = match runs::parse_with_cut(text, cut) {
                        Ok(lines) => lines,
                        Err(bad) => {
                            self.diags.push(Diag {
                                line,
                                col: 1,
                                msg: bad.msg,
                            });
                            return;
                        }
                    };
                    if lines.len() != 1 {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: "A `row` piece is a single line: write two `row` statements for a line break"
                                .to_string(),
                        });
                        return;
                    }
                    let runs = &lines[0];
                    for (i, run) in runs.iter().enumerate() {
                        let ink = match self.ink(Some(run), color, line) {
                            Some(ink) => ink,
                            None => continue,
                        };
                        // The same two rules as a `text`: the run is its
                        // ink without its edge spaces, and it starts on a
                        // whole pixel so the width it was measured at is
                        // the width the next piece starts from.
                        let MeasuredRun {
                            words,
                            lead,
                            width,
                            advance,
                        } = measure_run(run, face, size, font);
                        if !words.is_empty() && size > 0.0 {
                            let more = !last_piece || i + 1 < runs.len();
                            row.push(
                                Item::Text {
                                    pos: P::new((x + lead).round(), start.y),
                                    anchor: Anchor::West,
                                    text: words.to_string(),
                                    size,
                                    color: ink,
                                    face,
                                    cut: run.cut,
                                    rotate,
                                    text_length: if more { Some(width) } else { None },
                                },
                                Measure::text(width, face, font, size),
                            );
                        }
                        x += advance;
                    }
                }
                RowPiece::Math(latex, _) => {
                    self.report_leftovers(&local);
                    match math::typeset(latex, size, color, MathStyle::Inline) {
                        Ok(set) => {
                            if size > 0.0 {
                                row.push(
                                    Item::Math {
                                        rotate,
                                        pos: P::new(x.round(), start.y),
                                        anchor: Anchor::West,
                                        latex: latex.clone(),
                                        size,
                                        color,
                                        style: MathStyle::Inline,
                                        metrics: set.metrics,
                                        parts: set.parts,
                                    },
                                    Measure::formula(set.metrics),
                                );
                            }
                            x += set.metrics.width;
                        }
                        Err(err) => {
                            self.diags.push(Diag {
                                line,
                                col: 1,
                                msg: format!("Formula typesetting failed: {err}"),
                            });
                            return;
                        }
                    }
                }
            }
            if !last_piece {
                x += gap;
            }
        }
        row.turn(start, x, rotate);
        for (item, _) in row.items {
            self.push(item);
        }
    }
}
