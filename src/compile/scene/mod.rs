//! Frame, layers, clipping and the ordered item stream.

mod clip;
mod frame;

use crate::ast::Diag;
use crate::compile::path::decorate::{shadow_copy, shortened, zigzagged};
use crate::compile::{Compiler, SourceOrigin};
use crate::ir::Item;

impl Compiler<'_> {
    /// Moves to the next layer, cutting the drawing where the last one ended.
    ///
    /// Numbers go up by one and start at nought: the file reads back to front,
    /// because that is the order the marks are stacked in, and a layer that
    /// skipped a number would leave a slice of the stack nobody named.
    pub(in crate::compile) fn switch_layer(&mut self, n: u32, line: u32) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`layer` is only allowed at top level: items inside a group belong to the surrounding layer".to_string(),
            });
            return;
        }
        if n == self.layer {
            return;
        }
        if !self.clips.is_empty() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg:
                    "`layer` cannot be written after `clip`: a clip masks the rest of the whole picture, and layers would cut it into stacks"
                        .to_string(),
            });
            return;
        }
        if n == self.layer + 1 {
            // A layer with nothing in it is a depth the caller passes and
            // nothing is drawn at: the depth list and the file's layers would
            // stop lining up.
            if self.items.len() == self.layer_start {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "Layer {} has no items; number `layer` from 0 upward one layer at a time",
                        self.layer
                    ),
                });
                return;
            }
            self.splits.push(self.items.len());
            self.layer = n;
            self.layer_start = self.items.len();
            return;
        }
        self.diags.push(Diag {
            line,
            col: 1,
            msg: format!(
                "Layer numbers must increase by one: currently on layer {}, cannot jump to layer {n}",
                self.layer
            ),
        });
    }

    pub(in crate::compile) fn push(&mut self, item: Item) {
        // A `paths` block is building one item out of several statements, so
        // what they draw waits here: shortening, teeth and a shadow are the
        // path's own, applied once to the whole thing below.
        if let Some(held) = self.held.as_mut() {
            held.push(item);
            return;
        }
        let item = shortened(zigzagged(item));
        let source = self.active_source.clone();
        self.push_final(item, source);
    }

    /// Pushes an item after shortening, teeth and marks have been applied.
    ///
    /// A shadow is a second copy of the same path, under it, so it goes in
    /// first: later items sit on top. Building it here rather than at the
    /// statement is what makes it follow the path the statement ended up with —
    /// a zigzagged path wears a zigzagged shadow, as it does in TikZ, where the
    /// shadow is a preaction on the very same path.
    pub(in crate::compile) fn push_final(
        &mut self,
        item: Item,
        source: Option<SourceOrigin>,
    ) {
        if let Some(copy) = shadow_copy(&item) {
            self.push_item_with_source(copy, source.clone());
        }
        self.push_item_with_source(item, source);
    }

    pub(in crate::compile) fn push_item_with_source(
        &mut self,
        item: Item,
        source: Option<SourceOrigin>,
    ) {
        self.items.push(item);
        if let Some(sources) = self.item_sources.as_mut() {
            sources.push(source.expect("tracked items have a source statement"));
        }
    }
}

impl Compiler<'_> {
    /// Reorder after measurement so references and floating indices stay in source order.
    pub(super) fn sort_depths(&mut self) {
        if self.depths.is_empty() {
            return;
        }
        let key = |i: &usize| self.depths.get(i).copied().unwrap_or(0.);
        let mut order: Vec<_> = (0..self.items.len()).collect();
        let mut start = 0;
        for end in self.splits.iter().copied().chain([self.items.len()]) {
            order[start..end].sort_by(|a, b| key(a).total_cmp(&key(b)));
            start = end;
        }
        let mut dest = vec![0; order.len()];
        for (i, j) in order.into_iter().enumerate() {
            dest[j] = i;
        }
        for i in 0..dest.len() {
            while dest[i] != i {
                let j = dest[i];
                self.items.swap(i, j);
                if let Some(s) = &mut self.item_sources {
                    s.swap(i, j);
                }
                dest.swap(i, j);
            }
        }
    }
}
