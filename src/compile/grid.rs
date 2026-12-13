//! `grid`: where the lattice is pinned, how many lines it has, and the lines.

use super::Compiler;
use super::coords::Xf;
use super::style::{Ink, Keys};
use crate::font::Font;
use crate::ir::{Item, P};
use crate::parse::{Diag, Stmt, Value};

/// A grid line that lands within this of the far corner counts as on it: the
/// last line is eleven additions of `step`, not exactly the corner.
pub(super) const GRID_TOL: f32 = 1e-3;

/// Past this many lines on one axis the lattice is shot noise, not a figure.
pub(super) const GRID_MAX: i32 = 2048;

/// Where a `grid`'s lines are measured from: see [`Stmt::Grid`]'s `phase=`.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Phase {
    /// Multiples of the step in the statement's own frame, as PGF has it.
    Origin,
    /// The near corner, so that the box's left and bottom edges have a line.
    Corner,
}

impl Compiler {
    pub(super) fn emit_grid(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Grid {
            a, b, step, keys, ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let mut keys = self.keys(keys.clone());
        // A lattice is a set of open strokes, so it has no face for paint,
        // shading, or a fill rule. These keys are expanded from `style=` too;
        // reading them here prevents a style from carrying them into a `Line`
        // where they would have no effect.
        for name in [
            "fill",
            "pattern",
            "patterncolor",
            "shading",
            "shadeangle",
            "fillrule",
        ] {
            while let Some(k) = keys.take(name) {
                let msg = if name == "fillrule" {
                    "`grid` 是一组开放线段，没有可按 `fillrule=` 计数的面"
                } else {
                    "`grid` 是一组线，没有可填的面；要底色另写一条 `rect`"
                };
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: msg.into(),
                });
            }
        }
        while let Some(k) = keys.take("name") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`grid` 是一组线，没有单一的路径名可用".into(),
            });
        }
        let phase = self.grid_phase(&mut keys);
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        self.no_ends(&style, line, "`grid`");

        // The lattice is built in the statement's own frame and each
        // line mapped from there: a turned grid is still a square grid,
        // and a corner may be a named point like a `rect`'s. Working in
        // that frame is also what the phase is measured in.
        let step = *step;
        let pa = self.local_point(a, xf, line);
        let pb = self.local_point(b, xf, line);
        let lo = P::new(pa.x.min(pb.x), pa.y.min(pb.y));
        let hi = P::new(pa.x.max(pb.x), pa.y.max(pb.y));
        let span = (hi.x - lo.x, hi.y - lo.y);
        // A step of zero switches that direction off, which is how TikZ
        // draws a grid of one direction only: "if the x-step or y-step
        // is 0, the corresponding lines are not drawn"
        // (`pgfmanual-en-tikz-paths.tex:656`). Negative steps are
        // refused: the box already says where the lattice stops, and a
        // step backwards would put every line outside it.
        if step.0 < 0.0 || step.1 < 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`grid` 的 `step=` 不能是负数，这里 {}；要让一向不画就写 0",
                    step.0.min(step.1)
                ),
            });
            return;
        }
        if step.0 == 0.0 && step.1 == 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`grid` 的 `step=` 两向都是 0，没有线可画".into(),
            });
            return;
        }
        if span.0 <= 0.0 || span.1 <= 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`grid` 的两个角点在 x 和 y 上都要有跨度，否则没有网格可画".into(),
            });
            return;
        }
        let nx = if step.0 > 0.0 {
            self.grid_steps(lo.x, hi.x, step.0, phase, "x", line)
        } else {
            None
        };
        let ny = if step.1 > 0.0 {
            self.grid_steps(lo.y, hi.y, step.1, phase, "y", line)
        } else {
            None
        };
        // A direction that was asked for and could not be fitted has
        // been reported; half a lattice is not what the author asked
        // for, so the statement draws nothing.
        if (step.0 > 0.0 && nx.is_none()) || (step.1 > 0.0 && ny.is_none()) {
            return;
        }
        let place = |x: f32, y: f32| xf.apply(P::new(x, y));
        if let Some((x0, n)) = nx {
            for k in 0..n {
                let x = x0 + k as f32 * step.0;
                self.push(Item::Line {
                    pts: vec![place(x, lo.y), place(x, hi.y)],
                    closed: false,
                    style,
                });
            }
        }
        if let Some((y0, n)) = ny {
            for k in 0..n {
                let y = y0 + k as f32 * step.1;
                self.push(Item::Line {
                    pts: vec![place(lo.x, y), place(hi.x, y)],
                    closed: false,
                    style,
                });
            }
        }
    }
    /// `phase=`: where the lattice is pinned along both axes.
    ///
    /// The default is PGF's: on this statement's own origin, so that the lines
    /// are the multiples of the step (`pgfcorepathconstruct.code.tex:1150-1156`).
    /// `corner` pins the first line to the near corner instead, which frames a
    /// data box whose corner is not a multiple of the step.
    pub(super) fn grid_phase(&mut self, keys: &mut Keys) -> Phase {
        let Some(k) = keys.take("phase") else {
            return Phase::Origin;
        };
        match k.value {
            Some(Value::Ident(word)) => match word.as_str() {
                "origin" => Phase::Origin,
                "corner" => Phase::Corner,
                _ => {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`phase={word}` 不认识；有两个：`origin`（连上原点，与 TikZ 一样）\
                             与 `corner`（贴着两个角的最小值）"
                        ),
                    });
                    Phase::Origin
                }
            },
            _ => {
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`phase=` 要一个词：`origin` 或 `corner`".to_string(),
                });
                Phase::Origin
            }
        }
    }

    /// The first line of one axis and how many there are, or a diagnostic.
    ///
    /// A step that leaves fewer than two lines is not a lattice, and one that
    /// makes thousands is shot noise — both are said here instead of drawn.
    pub(super) fn grid_steps(
        &mut self,
        lo: f32,
        hi: f32,
        step: f32,
        phase: Phase,
        axis: &str,
        line: u32,
    ) -> Option<(f32, i32)> {
        // PGF's first line: the integer part of `lo / step`, then one step up
        // if that landed below the corner — `\divide` truncates toward zero,
        // which for a negative quotient is already a rounding up
        // (`pgfcorepathconstruct.code.tex:1150-1156`). `phase=corner` simply
        // starts at the corner.
        let start = match phase {
            Phase::Origin => {
                let k = ((lo - GRID_TOL) / step).ceil() * step;
                // `ceil` of a small negative number is -0, and a stamp of `-0`
                // in the SVG is a different byte from `0`.
                if k == 0.0 { 0.0 } else { k }
            }
            Phase::Corner => lo,
        };
        let count = ((hi + GRID_TOL - start) / step).floor() + 1.0;
        if count < 2.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`grid` 的 `step=` 太大：{axis} 向从 {lo} 到 {hi} 只落得下 {} 条线，\
                     不成网格；把 `step=` 调小，或者让框多跨一格",
                    count.max(0.0)
                ),
            });
            return None;
        }
        if count > GRID_MAX as f32 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`grid` 太密：{axis} 向会有 {count} 条线，上限是 {GRID_MAX}；把 `step=` 调大"
                ),
            });
            return None;
        }
        Some((start, count as i32))
    }
}
