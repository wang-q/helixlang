//! Non-layered tidy trees, after A. van der Ploeg (2014), doi:10.1002/spe.2213.
//! Work in preorder indices with depth pointing right and sibling offsets
//! increasing downwards. Contours store relative steps, including the thread
//! to a deeper sibling where a shorter subtree ends.

use super::{Options, Placed};
use crate::font::{Cut, Face, Font};
use crate::ir::{Anchor, Item, P};
use crate::shape::{Shape, ShapeKind};

const PAD: f32 = 4.0;
const TOP: usize = 0;
const BOTTOM: usize = 1;

#[derive(Clone, Copy)]
struct Step {
    id: usize,
    down: f64,
}

impl Step {
    fn shifted(self, delta: f64) -> Self {
        Self {
            down: self.down + delta,
            ..self
        }
    }
    fn next(self, arena: &[BoxNode], side: usize) -> Option<Self> {
        arena[self.id].next[side].map(|s| s.shifted(self.down))
    }
}

struct BoxNode {
    right: f64,
    half: f64,
    down: f64,
    next: [Option<Step>; 2],
    tail: [Step; 2],
}

impl Placed {
    fn size(&self, opt: &Options) -> f32 {
        if self.children.is_empty() {
            opt.label
        } else {
            opt.support
        }
    }

    fn measure(&self, opt: &Options, font: &Font) -> Option<Shape> {
        let size = self.size(opt);
        if self.name.is_empty() || size == 0.0 {
            return None;
        }
        let face = Face::Ui;
        let w = face.width(font, Cut::Plain, &self.name, size) * 0.5 + PAD;
        let h = (face.ascent(font) + face.descent(font)) * size * 0.5 + PAD;
        let base = -face.half(font) * size;
        Some(Shape {
            center: P::new(0., 0.),
            u: (w, 0.),
            v: (0., h),
            kind: ShapeKind::Box,
            base: base / h,
            mid: (base + face.x_height(font) * size * 0.5) / h,
            tilt: 0.,
        })
    }
}

pub(super) fn pack(nodes: &mut [Placed], opt: &Options, font: &Font) {
    let mut arena: Vec<BoxNode> = Vec::with_capacity(nodes.len());
    for (id, node) in nodes.iter_mut().enumerate() {
        node.frame = node.measure(opt, font);
        let (w, h) = node
            .frame
            .map_or((0., 0.), |s| (f64::from(s.u.0), f64::from(s.v.1)));
        let x = node
            .parent
            .map_or(0., |p| arena[p].right + f64::from(opt.depth) + w);
        node.x = x as f32;
        arena.push(BoxNode {
            right: x + w,
            half: h,
            down: 0.,
            next: [None; 2],
            tail: [Step { id, down: 0. }; 2],
        });
    }
    // Descendants precede parents in reverse preorder. The last pass then
    // accumulates each subtree's translation just once.
    for (id, node) in nodes.iter().enumerate().rev() {
        if !node.children.is_empty() {
            merge(&mut arena, id, &node.children, f64::from(opt.gap));
        }
    }
    for (id, node) in nodes.iter_mut().enumerate() {
        if let Some(parent) = node.parent {
            arena[id].down += arena[parent].down;
        }
        node.y = -arena[id].down as f32;
        if let Some(frame) = &mut node.frame {
            frame.center = P::new(node.x, node.y);
        }
    }
}

fn merge(a: &mut [BoxNode], parent: usize, children: &[usize], gap: f64) {
    let first = children[0];
    let mut tails = a[first].tail;
    // Each boundary records the last x reached by a preceding sibling.
    // A slope change spreads extra clearance across intervening siblings.
    let mut boundaries = vec![(0, a[tails[BOTTOM].id].right)];
    let mut spacing = vec![(0., 0.); children.len()];
    for (k, &child) in children.iter().enumerate().skip(1) {
        let prev = children[k - 1];
        let mut upper = Some(Step {
            id: prev,
            down: a[prev].down,
        });
        let mut lower = Some(Step {
            id: child,
            down: 0.,
        });
        let mut shift = 0.;
        let mut boundary = boundaries.len() - 1;
        let mut first_pair = true;
        while let (Some(u), Some(l)) = (upper, lower) {
            let (x, y) = (a[u.id].right, a[l.id].right);
            while boundary > 0 && boundaries[boundary].1 < x {
                boundary -= 1;
            }
            let needed = u.down + a[u.id].half + gap + a[l.id].half - l.down;
            if first_pair || needed > shift {
                let left = boundaries[boundary].0;
                if k > left + 1 {
                    let delta = (needed - shift) / (k - left) as f64;
                    // Add a ramp on (left,k), returning to zero at k.
                    spacing[left + 1].0 += delta;
                    spacing[k].0 -= delta;
                    spacing[k].1 -= (k - left - 1) as f64 * delta;
                }
                shift = needed;
            }
            first_pair = false;
            match x.total_cmp(&y) {
                std::cmp::Ordering::Less => upper = u.next(a, BOTTOM),
                std::cmp::Ordering::Greater => lower = l.next(a, TOP),
                std::cmp::Ordering::Equal => {
                    upper = u.next(a, BOTTOM);
                    lower = l.next(a, TOP);
                }
            }
        }
        let reach = a[a[child].tail[BOTTOM].id].right;
        while boundaries.last().is_some_and(|&(_, x)| x <= reach) {
            boundaries.pop();
        }
        boundaries.push((k, reach));
        // Join the exhausted contour to the unvisited suffix of the other.
        let end = a[child].tail[BOTTOM].shifted(shift);
        if let Some(rest) = upper {
            a[end.id].next[BOTTOM] = Some(rest.shifted(-end.down));
        } else {
            tails[BOTTOM] = end;
        }
        if let Some(rest) = lower {
            let top = tails[TOP];
            a[top.id].next[TOP] = Some(rest.shifted(shift - top.down));
            tails[TOP] = a[child].tail[TOP].shifted(shift);
        }
        a[child].down = shift;
    }
    let last = *children.last().unwrap();
    let mut rate = 0.;
    let mut offset = 0.;
    for (&id, (slope, reset)) in children.iter().zip(spacing) {
        rate += slope;
        offset += rate + reset;
        a[id].down += offset;
    }
    let center = (a[last].down + a[last].half - a[first].half) * 0.5;
    for &id in children {
        a[id].down -= center;
    }
    a[parent].next = [first, last].map(|id| {
        Some(Step {
            id,
            down: a[id].down,
        })
    });
    a[parent].tail = tails.map(|s| s.shifted(-center));
}

pub(super) fn render(nodes: &[Placed], opt: &Options) -> Vec<Item> {
    let mut items = Vec::new();
    let mut stroke = |pts, closed| {
        items.push(Item::Line {
            pts,
            closed,
            style: opt.branch.clone(),
        })
    };
    for node in nodes {
        let Some(&first) = node.children.first() else {
            continue;
        };
        let last = *node.children.last().unwrap();
        let start = node.x + node.frame.map_or(0., |s| s.u.0);
        let fork = start + opt.depth * 0.5;
        if node.children.len() > 1 {
            stroke(vec![P::new(start, node.y), P::new(fork, node.y)], false);
            stroke(
                vec![P::new(fork, nodes[first].y), P::new(fork, nodes[last].y)],
                false,
            );
        }
        for &id in &node.children {
            let c = &nodes[id];
            let end = c.x - c.frame.map_or(0., |s| s.u.0);
            let x = if first == last { start } else { fork };
            stroke(vec![P::new(x, c.y), P::new(end, c.y)], false);
        }
    }
    for node in nodes {
        if let Some(s) = node.frame {
            let (x, y, w, h) = (node.x, node.y, s.u.0, s.v.1);
            stroke(
                vec![
                    P::new(x - w, y - h),
                    P::new(x + w, y - h),
                    P::new(x + w, y + h),
                    P::new(x - w, y + h),
                ],
                true,
            );
        }
    }
    for node in nodes {
        if let Some(s) = node.frame {
            items.push(Item::Text {
                pos: P::new(node.x, node.y + s.base * s.v.1),
                anchor: Anchor::Center,
                text: node.name.clone(),
                size: node.size(opt),
                color: opt.label_color,
                face: Face::Ui,
                cut: Cut::Plain,
                rotate: 0.,
                text_length: None,
            });
        }
    }
    items
}
