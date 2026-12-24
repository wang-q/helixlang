//! Explicit bounding boxes and trimming.

use crate::ast::{Coord, Diag};
use crate::compile::Compiler;
use crate::compile::resolve::coords::Xf;
use crate::font::Font;
use crate::ir::{Bounds, P};

impl Compiler<'_> {
    /// Apply a page value at its position in the drawing. Only `bbox`
    /// freezes the current ink. The horizontal limits remain independent.
    pub(in crate::compile) fn apply_page(
        &mut self,
        bbox: Option<&[Coord; 2]>,
        left: Option<f32>,
        right: Option<f32>,
        xf: Xf,
        line: u32,
        font: &Font,
    ) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`page` is only allowed at top level.".into(),
            });
            return;
        }
        if let Some([a, b]) = bbox {
            self.set_frame(a, b, xf, line, font);
        }
        if left.is_some() || right.is_some() {
            self.trim.left = left.or(self.trim.left);
            self.trim.right = right.or(self.trim.right);
            self.trim.line = line;
        }
    }

    /// `page options() | bbox([[0,0],[120,80]]);`
    ///
    /// PGF stops counting *after* the path that says so: the flag is cleared at
    /// the end of `\pgfusepath` (`basiclayer/pgfcorepathusage.code.tex:78`) and
    /// the size update above it has already run (`:116`), so the box is this
    /// path plus everything drawn before it, and every later statement is drawn
    /// but not measured. That is why a second `bbox` cannot move the frame: at
    /// that point nothing is counted any more, and the way to move it is
    /// `\pgfresetboundingbox`, which this language does not have.
    fn set_frame(&mut self, a: &Coord, b: &Coord, xf: Xf, line: u32, font: &Font) {
        if self.frame.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "The frame is already set by the earlier `bbox`. Only one `page` statement can set the frame.".into(),
            });
            return;
        }
        let p = self.point(a, xf, line);
        let q = self.point(b, xf, line);
        let mut frame = Bounds::point(p);
        frame.include(q);
        // What was drawn before this statement is already in the picture, and
        // PGF does not shrink a box that earlier paths made bigger.
        if let Some(ink) = self.measured_from(0, font) {
            frame.include(ink.min);
            frame.include(ink.max);
        }
        self.frame = Some(frame);
    }

    /// Use the fixed frame or the measured ink, then apply page limits.
    ///
    /// Written once, here, rather than in each consumer: the SVG `viewBox`, the
    /// PNG's page and `Figure::size()` all read the same rectangle, which is
    /// the whole reason the frame lives on the figure and not on the drawing.
    pub(in crate::compile) fn frame_bounds(&mut self, font: &Font) -> Bounds {
        let mut b = match self.frame {
            Some(frame) => frame,
            None => self
                .measured_from(0, font)
                .unwrap_or(Bounds::point(P::new(0.0, 0.0))),
        };
        if let Some(l) = self.trim.left {
            b.min.x = b.min.x.max(l);
        }
        if let Some(r) = self.trim.right {
            b.max.x = b.max.x.min(r);
        }
        if (self.trim.left.is_some() || self.trim.right.is_some()) && b.min.x >= b.max.x
        {
            self.diags.push(Diag {
                line: self.trim.line,
                col: 1,
                msg: format!(
                    "`page` removes the whole figure. The left edge ({}) must be left of the right edge ({}).",
                    b.min.x, b.max.x
                ),
            });
            b.max.x = b.min.x;
        }
        b
    }
}
