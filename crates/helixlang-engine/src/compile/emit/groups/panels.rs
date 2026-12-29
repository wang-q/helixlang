//! Align cell origins as in a PGF matrix. Each cell is emitted once per
//! pass, then translated in place, including its clips and marker batches.

use crate::ast::{Diag, Stmt};
use crate::compile::Compiler;
use crate::compile::resolve::{cell_outputs, coords::Xf};
use crate::font::Font;
use crate::ir::{Item, P, Place, Seg};
use std::collections::BTreeMap;

pub(super) struct Grid {
    pub columns: usize,
    pub gap: (f32, f32),
    pub min_step: Option<(f32, f32)>,
}

// Signed extrema on one side of an origin need not straddle zero.
#[derive(Clone, Copy)]
struct Span {
    min: f32,
    max: f32,
}
impl Span {
    const EMPTY: Self = Self {
        min: f32::INFINITY,
        max: f32::NEG_INFINITY,
    };
    fn include(&mut self, x: f32) {
        self.min = self.min.min(x);
        self.max = self.max.max(x);
    }
}

// Compute offsets only after all cells have contributed their two sides.
fn origins(spans: &[Span], gap: f32, min_step: Option<f32>) -> Vec<f32> {
    let mut out = vec![0.];
    for pair in spans.windows(2) {
        let last = *out.last().unwrap();
        let next = last + pair[0].max + gap - pair[1].min;
        out.push(min_step.map_or(next, |step| next.max(last + step)));
    }
    out
}

impl<'a> Compiler<'a> {
    pub(super) fn emit_panels(
        &mut self,
        body: &[Stmt],
        grid: Grid,
        xf: Xf,
        font: &'a Font,
    ) -> BTreeMap<String, Place> {
        let cols = grid.columns.min(body.len());
        let mut horizontal = vec![Span::EMPTY; cols];
        let mut vertical = vec![Span::EMPTY; body.len().div_ceil(cols)];
        let mut cells = Vec::with_capacity(body.len());
        let mut out = BTreeMap::new();
        // Project page boxes onto the right and down directions of the grid.
        // The cell drawings already contain the entire scale and rotation.
        let c = xf.s.signum() * xf.cos;
        let s = xf.s.signum() * xf.sin;
        let origin = Xf {
            tx: 0.,
            ty: 0.,
            ..xf
        };
        for (i, stmt) in body.iter().enumerate() {
            let before = self.diags.len();
            let child = self.local_body(std::slice::from_ref(stmt), origin, font);
            if self.diags.len() != before {
                return out;
            }
            let Some(b) = child.measured_from(0, font) else {
                self.diags.push(Diag {
                    line: stmt.line(),
                    col: 1,
                    msg: format!("Group cell {} has no measurable content", i + 1),
                });
                return out;
            };
            for x in [b.min.x, b.max.x] {
                for y in [b.min.y, b.max.y] {
                    horizontal[i % cols].include(c * x + s * y);
                    vertical[i / cols].include(s * x - c * y);
                }
            }
            let mut places = Vec::new();
            cell_outputs(stmt, &mut |name| {
                if let Some(&place) = child.names.get(name) {
                    places.push((name.to_owned(), place));
                }
            });
            let start = self.items.len();
            self.append_body(child);
            cells.push((start..self.items.len(), places));
        }
        let xs = origins(&horizontal, grid.gap.0, grid.min_step.map(|p| p.0));
        let ys = origins(&vertical, grid.gap.1, grid.min_step.map(|p| p.1));
        for (i, (items, places)) in cells.into_iter().enumerate() {
            let (x, y) = (xs[i % cols], ys[i / cols]);
            let delta = P::new(xf.tx + c * x + s * y, xf.ty + s * x - c * y);
            if !crate::ir::point_is_finite(delta) {
                self.diags.push(Diag {
                    line: body[i].line(),
                    col: 1,
                    msg: format!(
                        "Group cell {} exceeds the finite numeric range",
                        i + 1
                    ),
                });
                return out;
            }
            for item in &mut self.items[items] {
                translate(item, delta);
            }
            for (name, mut place) in places {
                let p = match &mut place {
                    Place::Point(p) => p,
                    Place::Shape(shape) => &mut shape.center,
                };
                *p = p.shifted(delta.x, delta.y);
                out.insert(name, place);
            }
        }
        out
    }
}

fn translate(item: &mut Item, d: P) {
    let shift = |p: &mut P| *p = p.shifted(d.x, d.y);
    match item {
        Item::Markers(batch) => crate::scatter::translate(batch, d),
        Item::Line { pts, .. } => pts.iter_mut().for_each(shift),
        Item::Curve { p0, c1, c2, p3, .. } => {
            [p0, c1, c2, p3].into_iter().for_each(shift)
        }
        Item::Rect { min, max, .. } => {
            shift(min);
            shift(max);
        }
        Item::Circle { center, .. }
        | Item::Ellipse { center, .. }
        | Item::Arc { center, .. }
        | Item::Wedge { center, .. } => shift(center),
        Item::Text { pos, .. } | Item::Math { pos, .. } | Item::Point { pos, .. } => {
            shift(pos)
        }
        Item::Path { subpaths, .. } => {
            for sub in subpaths {
                shift(&mut sub.start);
                for seg in &mut sub.segs {
                    match seg {
                        Seg::Line(p) => shift(p),
                        Seg::Curve { c1, c2, to } => {
                            [c1, c2, to].into_iter().for_each(shift)
                        }
                    }
                }
            }
        }
        Item::Clip { region, items } => {
            translate(region, d);
            for item in items {
                translate(item, d);
            }
        }
        Item::Opacity { items, .. } => {
            for item in items {
                translate(item, d);
            }
        }
    }
}
