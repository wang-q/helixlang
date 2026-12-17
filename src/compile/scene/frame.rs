//! Explicit bounding boxes and trimming.

use crate::ast::{Coord, Diag};
use crate::compile::Compiler;
use crate::compile::layout::bounds::bounds_of;
use crate::compile::resolve::coords::Xf;
use crate::font::Font;
use crate::ir::{Bounds, P};

impl Compiler<'_> {
    /// `bbox (0, 0) (120, 80);`: the frame the author wrote down.
    ///
    /// PGF stops counting *after* the path that says so: the flag is cleared at
    /// the end of `\pgfusepath` (`basiclayer/pgfcorepathusage.code.tex:78`) and
    /// the size update above it has already run (`:116`), so the box is this
    /// path plus everything drawn before it, and every later statement is drawn
    /// but not measured. That is why a second `bbox` cannot move the frame: at
    /// that point nothing is counted any more, and the way to move it is
    /// `\pgfresetboundingbox`, which this language does not have.
    pub(in crate::compile) fn set_frame(
        &mut self,
        a: &Coord,
        b: &Coord,
        xf: Xf,
        line: u32,
        font: &Font,
    ) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`bbox` is only allowed at top level: in PGF it only applies to the end of its group, and does not crop this layer here"
                    .to_string(),
            });
            return;
        }
        if self.frame.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "The figure box is already set by the earlier `bbox`: PGF stops counting after the first statement, so a second one cannot change it"
                    .to_string(),
            });
            return;
        }
        let p = self.point(a, xf, line);
        let q = self.point(b, xf, line);
        let mut frame = Bounds::point(p);
        frame.include(q);
        // What was drawn before this statement is already in the picture, and
        // PGF does not shrink a box that earlier paths made bigger.
        if let Some(ink) = bounds_of(&self.items, font) {
            frame.include(ink.min);
            frame.include(ink.max);
        }
        self.frame = Some(frame);
    }

    /// `trim left=0 right=120;`: where the frame stops, side by side.
    ///
    /// The two sides are independent, and a later statement overrides an
    /// earlier one on the side it writes. Nothing is drawn and no item changes:
    /// what is left of the cut is still painted, and the page's own edge is
    /// what hides it — the same division TikZ makes when TeX clips the box.
    pub(in crate::compile) fn cut_frame(
        &mut self,
        left: Option<f32>,
        right: Option<f32>,
        line: u32,
    ) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`trim` is only allowed at top level: it describes the paper of the whole figure".to_string(),
            });
            return;
        }
        if let Some(l) = left {
            self.trim.left = Some(l);
        }
        if let Some(r) = right {
            self.trim.right = Some(r);
        }
        self.trim.line = line;
    }

    /// The frame the figure ends up with: the one a `bbox` wrote down, or else
    /// the ink; then cut where `trim` says.
    ///
    /// Written once, here, rather than in each consumer: the SVG `viewBox`, the
    /// PNG's page and `Figure::size()` all read the same rectangle, which is
    /// the whole reason the frame lives on the figure and not on the drawing.
    pub(in crate::compile) fn frame_bounds(&mut self, font: &Font) -> Bounds {
        let mut b = match self.frame {
            Some(frame) => frame,
            None => {
                bounds_of(&self.items, font).unwrap_or(Bounds::point(P::new(0.0, 0.0)))
            }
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
                    "`trim` removes the whole figure: the left edge stops at {} and the right edge at {}, so the right edge is at or left of the left edge",
                    b.min.x, b.max.x
                ),
            });
            b.max.x = b.min.x;
        }
        b
    }
}
