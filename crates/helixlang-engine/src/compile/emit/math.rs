//! Place one TeX fragment or chemical formula using its measured baseline.

use crate::ast::{Diag, Stmt};
use crate::compile::Compiler;
use crate::compile::layout::content::{Options, half_ex, measure, place};
use crate::compile::layout::text::{Align, Patch, column};
use crate::compile::resolve::coords::Xf;
use crate::font::{Cut, Face, Font};
use crate::ir::{MathStyle, Rgba};

impl Compiler<'_> {
    pub(super) fn emit_math(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Math {
            at, formula, keys, ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let at = self.point(at, xf, line);
        let mut keys = self.keys(keys.clone());
        let text = formula.text_mode();
        let subject = if text {
            "A LaTeX fragment"
        } else {
            "A formula"
        };
        self.no_opacity(&mut keys, subject);
        self.no_zigzag(&mut keys, subject);
        self.no_shadow(&mut keys, subject);
        self.no_fading(&mut keys, subject);
        let (anchor, valign) = keys.anchor(&mut self.diags);
        let size = keys.nonnegative("size", &mut self.diags).unwrap_or(12.);
        let color = keys.ink_color("color", Rgba::rgb(0.95, 0.97, 1.0), &mut self.diags);
        let rotate = keys.num("rotate", &mut self.diags).unwrap_or(0.);
        let (face, cut, align, width) = if text {
            let face = keys.face(&mut self.diags);
            let cut = keys.cut(&mut self.diags);
            let Some((align, width)) = column(&mut keys, Align::Left, &mut self.diags)
            else {
                return;
            };
            (face, cut, align, width)
        } else {
            (Face::Ui, Cut::Plain, Align::Left, None)
        };
        let style = if !text && keys.flag("inline", &mut self.diags) {
            MathStyle::Inline
        } else {
            MathStyle::Display
        };
        let (bg, inset) = keys.backdrop(&mut self.diags);
        if bg.is_some() && rotate != 0. {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: if text {
                    "A rotated LaTeX fragment cannot have a background"
                } else {
                    "`bg` cannot be combined with a rotated formula"
                }
                .into(),
            });
        }
        let paint = self.resolve_words(&mut keys, subject);
        self.no_ends(&paint, line, subject);
        let options = Options {
            font,
            face,
            cut,
            size,
            color,
            width,
            align,
        };
        let set = match measure(formula, style, options) {
            Ok(set) => set,
            Err(msg) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: if text {
                        msg
                    } else {
                        format!("Formula typesetting failed: {msg}")
                    },
                });
                return;
            }
        };
        if size == 0. {
            return;
        }
        let m = set.measure();
        let pos = at.shifted(0., valign.shift_box(m, half_ex(face, font, size)));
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
        for item in place(set, pos, anchor, rotate) {
            self.push(item);
        }
    }
}
