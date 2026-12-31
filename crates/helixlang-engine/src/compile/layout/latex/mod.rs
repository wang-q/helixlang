//! Mix prose and already measured formulas in baseline-relative coordinates.
mod environments;
mod flow;

use super::content::{Measure, MeasuredFormula, Row, anchor_span, half_ex, map_points};
use super::text::{Align, Patch, column};
use crate::ast::{Diag, Formula, Stmt};
use crate::compile::{Compiler, resolve::coords::Xf};
use crate::font::{Cut, Face, Font};
use crate::ir::{Anchor, Item, MathStyle, P, Rgba};
use helixlang_syntax::latex::{Baseline, FontChange, Fragment};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Typeface {
    pub(super) face: Face,
    pub(super) cut: Cut,
}

impl Typeface {
    fn changed(mut self, change: FontChange, default: Face) -> Self {
        let bold = self.cut.bold();
        let italic = self.cut.italic();
        match change {
            FontChange::Bold => self.cut = Cut::new(true, italic),
            FontChange::Medium => self.cut = Cut::new(false, italic),
            FontChange::Italic => self.cut = Cut::new(bold, true),
            FontChange::Upright => self.cut = Cut::new(bold, false),
            FontChange::Emphasis => self.cut = Cut::new(bold, !italic),
            FontChange::Family(face) => self.face = face,
            FontChange::Normal => {
                self.face = default;
                self.cut = Cut::Plain;
            }
        }
        self
    }
}

#[derive(Default)]
pub(in crate::compile) struct Block {
    row: Row,
    last_base: f32,
    width: f32,
}

impl Block {
    pub(super) fn measure(&self) -> Measure {
        let ext = self.row.extents;
        Measure {
            width: self.width,
            up: ext.up,
            down: ext.down,
            half: (ext.up - ext.down) * 0.5,
        }
    }

    fn shift(&mut self, dx: f32, dy: f32) {
        for (item, _) in &mut self.row.items {
            map_points(item, |p| p.shifted(dx, dy));
        }
    }

    // A box ending in text can become the prefix of a longer line.
    fn keep_last_width(&mut self) {
        if let Some((Item::Text { text_length, .. }, Some(m))) =
            self.row.items.last_mut()
        {
            *text_length = Some(m.width);
        }
    }

    pub(super) fn append_to(mut self, row: &mut Row, x: f32, y: f32, more: bool) {
        if more {
            self.keep_last_width();
        }
        row.extents
            .include(self.row.extents.up, self.row.extents.down);
        self.shift(x, y);
        row.items.append(&mut self.row.items);
    }

    fn add(&mut self, mut child: Self, x: f32, y: f32) {
        let ext = child.row.extents;
        self.row.extents.include(ext.up + y, ext.down - y);
        self.width = self.width.max(x + child.width);
        child.shift(x, y);
        self.row.items.append(&mut child.row.items);
    }

    fn stack(&mut self, line: Self, x: f32, first: bool, size: f32, gap: f32) {
        let base = if first {
            0.
        } else {
            (self.last_base - crate::compile::line_gap(size))
                .min(-self.row.extents.down - line.row.extents.up)
                - gap
        };
        self.last_base = base + line.last_base;
        self.add(line, x, base);
    }

    fn rebase(&mut self, baseline: Baseline, size: f32) {
        let dy = match baseline {
            Baseline::Top => return,
            Baseline::Center => size * 0.25 - self.measure().half,
            Baseline::Bottom => -self.last_base,
        };
        self.shift(0., dy);
        self.row.extents.up += dy;
        self.row.extents.down -= dy;
        self.last_base += dy;
    }

    pub(super) fn place(
        mut self,
        pos: P,
        anchor: Anchor,
        rotation: f32,
    ) -> impl Iterator<Item = Item> {
        let x = anchor_span(pos.x, self.width, anchor).0;
        self.shift(x, pos.y);
        self.row.place(P::new(x, pos.y), x + self.width, rotation);
        self.row.items.into_iter().map(|(item, _)| item)
    }
}

struct Typesetter<'a> {
    font: &'a Font,
    face: Face,
    size: f32,
    color: Rgba,
    source: &'a str,
    remaining: usize,
    numbering: usize,
}

impl Typesetter<'_> {
    fn charge(&mut self, cost: usize) -> Result<(), String> {
        self.remaining = self
            .remaining
            .checked_sub(cost)
            .ok_or("LaTeX fragment layout limit exceeded")?;
        Ok(())
    }

    fn formula(&mut self, range: &std::ops::Range<usize>) -> Result<Block, String> {
        let formula = Formula::Tex(self.source[range.clone()].into());
        let set =
            MeasuredFormula::new(&formula, self.size, self.color, MathStyle::Inline)
                .map_err(|msg| {
                    format!(
                        "LaTeX inline formula starting at byte {}: {msg}",
                        range.start
                    )
                })?;
        let measure = Measure::formula(set.metrics);
        let mut block = Block::default();
        let item = set.place(P::new(0., 0.), Anchor::West, 0.);
        if let Item::Math { parts, .. } = &item {
            self.charge(1 + parts.items.len())?;
        }
        block.row.push(item, measure);
        block.width = measure.width;
        Ok(block)
    }
}

pub(super) fn typeset(
    input: &Fragment,
    font: &Font,
    face: Typeface,
    size: f32,
    color: Rgba,
    width: Option<f32>,
    align: Align,
) -> Result<Block, String> {
    Typesetter {
        font,
        face: face.face,
        size,
        color,
        source: input.source(),
        remaining: 65_536,
        numbering: 0,
    }
    .block(input.parts(), face, width, align)
}

impl Compiler<'_> {
    pub(in crate::compile) fn emit_latex(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Latex {
            at,
            fragment,
            keys,
            line,
        } = stmt
        else {
            unreachable!()
        };
        let line = *line;
        let at = self.point(at, xf, line);
        let mut keys = self.keys(keys.clone());
        let subject = "A LaTeX fragment";
        self.no_opacity(&mut keys, subject);
        self.no_zigzag(&mut keys, subject);
        self.no_shadow(&mut keys, subject);
        self.no_fading(&mut keys, subject);
        let (anchor, valign) = keys.anchor(&mut self.diags);
        let size = keys.nonnegative("size", &mut self.diags).unwrap_or(12.);
        let face = Typeface {
            face: keys.face(&mut self.diags),
            cut: keys.cut(&mut self.diags),
        };
        let color = keys.ink_color("color", Rgba::rgb(0.95, 0.97, 1.0), &mut self.diags);
        let Some((align, width)) = column(&mut keys, Align::Left, &mut self.diags)
        else {
            return;
        };
        let rotate = keys.num("rotate", &mut self.diags).unwrap_or(0.);
        let (bg, inset) = keys.backdrop(&mut self.diags);
        if bg.is_some() && rotate != 0. {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "A rotated LaTeX fragment cannot have a background".into(),
            });
        }
        let style = self.resolve_words(&mut keys, subject);
        self.no_ends(&style, line, subject);
        let block = match typeset(fragment, font, face, size, color, width, align) {
            Ok(block) => block,
            Err(msg) => {
                self.diags.push(Diag { line, col: 1, msg });
                return;
            }
        };
        if size == 0. {
            return;
        }
        let m = block.measure();
        let pos = at.shifted(0., valign.shift_box(m, half_ex(face.face, font, size)));
        if let Some(bg) = bg {
            self.backdrop(
                pos,
                Patch {
                    w: m.width,
                    up: m.up,
                    down: m.down,
                    anchor,
                    inset,
                    color: bg,
                    turn: 0.,
                },
                line,
            );
        }
        for item in block.place(pos, anchor, rotate) {
            self.push(item);
        }
    }
}
