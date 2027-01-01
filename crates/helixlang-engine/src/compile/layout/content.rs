//! Baseline layout shared by prose, formulas, labels and rows.

use super::text::{Align, column};
use crate::ast::{Diag, Formula, RowPiece, Stmt};
use crate::compile::style::KeyExt;
use crate::compile::{Compiler, resolve::coords::Xf, style::Keys};
use crate::font::{Cut, Face, Font};
use crate::ir::{Anchor, Item, MathStyle, P, Rgba};
use crate::{math, runs};

use crate::ir::layout::{MeasuredRow as Row, map_row_points as map_points};
pub(in crate::compile) use crate::ir::layout::{MeasuredRun, half_ex};
pub(in crate::compile) use crate::ir::{anchor_span, layout::Measure};
pub(in crate::compile) use helixdraw_typeset::fragment::{Block, Options};

/// Resolve one parsed input before the drawing chooses its anchor and rotation.
pub(in crate::compile) fn measure(
    input: &Formula,
    style: MathStyle,
    options: Options<'_>,
) -> Result<Block, String> {
    helixdraw_typeset::fragment::typeset(&math::parts(input, style)?, options)
}

/// Pure formulas keep the exact baseline and native anchor. The runs of a
/// paragraph turn together around the center of the measured block.
pub(in crate::compile) fn place(
    block: Block,
    pos: P,
    anchor: Anchor,
    rotate: f32,
) -> impl Iterator<Item = Item> {
    let width = block.measure().width;
    let formula = block.is_formula();
    let mut row = block.into_row();
    if formula {
        let [
            (
                Item::Math {
                    pos: at,
                    anchor: a,
                    rotate: r,
                    ..
                },
                _,
            ),
        ] = row.items.as_mut_slice()
        else {
            unreachable!("a formula has one math item")
        };
        (*at, *a, *r) = (pos, anchor, rotate);
    } else {
        let x = anchor_span(pos.x, width, anchor).0;
        for (item, _) in &mut row.items {
            map_points(item, |p| p.shifted(x, pos.y));
        }
        place_row(&mut row, P::new(x, pos.y), x + width, rotate);
    }
    row.items.into_iter().map(|(item, _)| item)
}

/// Move a run's box center around a shared pivot; writers rotate each run
/// around its own box center, so its baseline must retain that local offset.
pub(in crate::compile) fn turned_text(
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

fn place_row(row: &mut Row, start: P, end: f32, angle: f32) {
    let pivot = P::new(
        (start.x + end) * 0.5,
        start.y + (row.extents.up - row.extents.down) * 0.5,
    );
    let xf = Xf::IDENTITY.about(pivot, angle);
    for (item, measure) in &mut row.items {
        if let Item::Text { pos, rotate, .. } | Item::Math { pos, rotate, .. } = item {
            let m = measure.unwrap();
            pos.x = pos.x.round();
            *rotate = angle;
            *pos = turned_text(*pos, pivot, Anchor::West, m.width, m.half, angle);
        } else if angle != 0. {
            map_points(item, |p| xf.apply(p));
        }
    }
}

impl Compiler<'_> {
    /// How wide each line of a block is, in pixels.
    pub(in crate::compile) fn line_widths(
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

    pub(in crate::compile) fn emit_row(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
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
        let matrix = keys.flag("matrix", &mut self.diags);
        let (gap, rowsep) = match keys.with_number("gap", &mut self.diags) {
            Some((k, vertical)) => (k.number(&mut self.diags).unwrap_or(6.), vertical),
            None => (6., None),
        };
        let size = keys.nonnegative("size", &mut self.diags).unwrap_or(12.0);
        let face = keys.face(&mut self.diags);
        let color = keys.ink_color("color", Rgba::rgb(0.95, 0.97, 1.0), &mut self.diags);
        let style = self.resolve_words(&mut keys, "`row`");
        self.no_ends(&style, line, "`row`");
        let mut rows = Vec::new();
        let mut columns: Vec<f32> = Vec::new();
        let mut right = f32::NEG_INFINITY;
        for pieces in pieces.split(|p| matches!(p, RowPiece::Break)) {
            if pieces.is_empty()
                || (matrix && !columns.is_empty() && pieces.len() != columns.len())
            {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: if pieces.is_empty() {
                        "A line in `row` must contain text or a formula".into()
                    } else {
                        "Every line of a `matrix` must have the same number of cells"
                            .into()
                    },
                });
                return;
            }
            let mut row = Row::default();
            // First item and original horizontal origin of each matrix cell.
            let mut cells = Vec::new();
            let mut x = start.x;
            for (k, piece) in pieces.iter().enumerate() {
                let last_piece = k + 1 == pieces.len();
                let (RowPiece::Text(_, local) | RowPiece::Math(_, local)) = piece else {
                    unreachable!()
                };
                let origin = x;
                if matrix {
                    cells.push((row.items.len(), origin));
                }
                let mut local = Keys::new(local.clone());
                let size = local.nonnegative("size", &mut self.diags).unwrap_or(size);
                let color = local.ink_color("color", color, &mut self.diags);
                match piece {
                    RowPiece::Break => unreachable!(),
                    RowPiece::Text(text, _) => {
                        let face =
                            local.face_named("face", &mut self.diags).unwrap_or(face);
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
                            msg: "A `row` piece is a single line: put a line break between pieces"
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
                            let measured =
                                MeasuredRun::new(&run.text, face, run.cut, size, font);
                            if size > 0. {
                                let more = !last_piece || i + 1 < runs.len();
                                row.push_run(
                                    &measured,
                                    P::new(x, start.y),
                                    ink,
                                    font,
                                    more,
                                );
                            }
                            x += measured.advance;
                        }
                    }
                    RowPiece::Math(input, _) => {
                        let (face, cut, align, width) = if input.text_mode() {
                            let face = local
                                .face_named("face", &mut self.diags)
                                .unwrap_or(face);
                            let cut = local.cut(&mut self.diags);
                            let Some((align, width)) =
                                column(&mut local, Align::Left, &mut self.diags)
                            else {
                                return;
                            };
                            (face, cut, align, width)
                        } else {
                            (face, Cut::Plain, Align::Left, None)
                        };
                        self.report_leftovers(&local);
                        let options = Options {
                            font,
                            face,
                            cut,
                            size,
                            color,
                            width,
                            align,
                        };
                        let set = match measure(input, MathStyle::Inline, options) {
                            Ok(set) => set,
                            Err(msg) => {
                                self.diags.push(Diag { line, col: 1, msg });
                                return;
                            }
                        };
                        let m = set.measure();
                        if size > 0. {
                            set.append_to(&mut row, x, start.y, !last_piece);
                        }
                        x += m.width;
                    }
                }
                if matrix {
                    if k == columns.len() {
                        columns.push(0.0);
                    }
                    columns[k] = columns[k].max(x - origin);
                }
                if !last_piece {
                    x += gap;
                }
            }
            right = right.max(x);
            rows.push((row, cells));
        }
        // PGF matrices measure all cells before assigning shared column origins.
        if matrix {
            right = start.x;
            for width in &mut columns {
                let advance = *width;
                *width = right;
                right += advance + gap;
            }
            right -= gap;
        }
        let mut block = Row::default();
        let mut depth = 0.0;
        let mut previous_down = 0.0;
        for (i, (mut row, cells)) in rows.into_iter().enumerate() {
            if i == 0 {
                block.extents.up = row.extents.up;
            } else {
                let extent = previous_down + row.extents.up;
                depth += rowsep.map_or_else(
                    || crate::compile::line_gap(size).max(extent),
                    |sep| extent + sep,
                );
            }
            previous_down = row.extents.down;
            block.extents.down = depth + row.extents.down;
            let mut shift = 0.0;
            let mut cells = cells.into_iter().enumerate().peekable();
            for (j, (item, _)) in row.items.iter_mut().enumerate() {
                while let Some((k, (_, origin))) =
                    cells.next_if(|(_, (idx, _))| *idx == j)
                {
                    shift = columns[k] - origin;
                }
                map_points(item, |p| p.shifted(shift, -depth));
            }
            block.items.append(&mut row.items);
        }
        place_row(&mut block, start, right, rotate);
        for (item, _) in block.items {
            self.push(item);
        }
    }
}
