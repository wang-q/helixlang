//! Math statements and their node frames.

use crate::ast::{Diag, Stmt};
use crate::compile::Compiler;
use crate::compile::layout::content::{Measure, half_ex};
use crate::compile::layout::text::Patch;
use crate::compile::resolve::coords::Xf;
use crate::font::{Face, Font};
use crate::ir::{Item, MathStyle, P, Rgba};
use crate::math;

impl Compiler<'_> {
    pub(super) fn emit_math(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Math {
            at, latex, keys, ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let pos = self.point(at, xf, line);
        let mut keys = self.keys(keys.clone());
        self.no_opacity(&mut keys, "`math`");
        self.no_zigzag(&mut keys, "`math`");
        self.no_shadow(&mut keys, "`math`");
        self.no_fading(&mut keys, "`math`");
        let (anchor, mut valign) = keys.anchor(&mut self.diags);
        if let Some(old) = keys.valign(&mut self.diags) {
            valign = old;
        }
        let size = keys.nonnegative("size", &mut self.diags).unwrap_or(12.0);
        let color = keys.ink_color("color", Rgba::rgb(0.95, 0.97, 1.0), &mut self.diags);
        let rotate = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
        let inline = keys.flag("inline", &mut self.diags);
        let display = keys.flag("display", &mut self.diags);
        // Same patch as `text`: a formula set over a grid needs its own
        // ground, and the box the engine already measured is that ground.
        let bg = keys.color("bg", &mut self.diags).flatten();
        let inset = if bg.is_some() {
            keys.num("inset", &mut self.diags).unwrap_or(2.0)
        } else {
            2.0
        };
        if bg.is_some() && rotate != 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`bg=` cannot be combined with a rotated formula".into(),
            });
        }
        let style = if inline && display {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`inline` and `display` cannot both be written".into(),
            });
            MathStyle::Inline
        } else if inline {
            MathStyle::Inline
        } else {
            MathStyle::Display
        };
        let paint = self.resolve_words(&mut keys, "`math`");
        self.no_ends(&paint, line, "`math`");
        match math::typeset(latex, size, color, style) {
            Ok(set) => {
                // The anchor names a point of the measured box: the
                // baseline is where the formula is set, so `north` has
                // to lift it by the ascent the engine reported.
                let pos = P::new(
                    pos.x,
                    pos.y
                        + valign.shift_box(
                            Measure::formula(set.metrics),
                            half_ex(Face::Ui, font, size),
                        ),
                );
                if size > 0.0
                    && let Some(bg) = bg
                {
                    self.backdrop(
                        pos,
                        Patch {
                            w: set.metrics.width,
                            up: set.metrics.ascent,
                            down: set.metrics.descent,
                            anchor,
                            inset,
                            color: bg,
                            turn: 0.0,
                        },
                        line,
                    );
                }
                if size == 0.0 {
                    return;
                }
                self.push(Item::Math {
                    rotate,
                    pos,
                    anchor,
                    latex: latex.clone(),
                    size,
                    color,
                    style,
                    metrics: set.metrics,
                    parts: set.parts,
                });
            }
            Err(err) => self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("Formula typesetting failed: {err}"),
            }),
        }
    }
}
