//! Clip scopes and their nested source locations.

use crate::ast::{Diag, Value};
use crate::compile::style::Keys;
use crate::compile::{Compiler, SourceOrigin};
use crate::ir::Item;

impl Compiler<'_> {
    /// `group() | clip("window")`: the region a group is shown through.
    ///
    /// The name is read from the same two tables coordinates read from — a named
    /// shape, or a named path — because a region is something the figure already
    /// has, not a second way of saying what it has.
    pub(in crate::compile) fn clip_key(
        &mut self,
        keys: &mut Keys,
        line: u32,
    ) -> Option<Item> {
        let key = keys.take("clip")?;
        let name = match key.value {
            Some(Value::Ident(name)) => name,
            _ => {
                self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "`clip` requires a name: `draw group() | clip('hole') { … }`, where `hole` is a named shape or path"
                        .to_string(),
                });
                return None;
            }
        };
        let start = key.line.max(line);
        self.region_named(&name, start)
    }

    /// `clip "hole";`: the rest of the picture is shown only inside `hole`.
    ///
    /// PGF's clip is a path written into the state, and everything after it in
    /// the scope is cut by it (`pgfmanual-en-tikz-actions.tex:1195-1256`). A
    /// state that lives between statements is the one thing this language does
    /// not have, so the cut is said at a boundary a statement can point at: the
    /// top of the picture, where "everything after" is the rest of the file.
    /// Inside a group the same thought is `group() | clip("window")` — the group's body is
    /// the rest of *that* scope.
    ///
    /// The folding happens in [`Compiler::close_clips`], once the statements it
    /// holds have been written.
    pub(in crate::compile) fn place_clip(&mut self, name: &str, line: u32) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`clip` is only allowed at top level: to clip inside a group, write `draw group() | clip('name') { … }`"
                    .to_string(),
            });
            return;
        }
        if !self.splits.is_empty() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg:
                    "`clip` cannot be written after `layer`: a clip masks the rest of the whole picture, and layers would cut it into stacks"
                        .to_string(),
            });
            return;
        }
        let Some(region) = self.region_named(name, line) else {
            return;
        };
        self.clips
            .push((self.items.len(), region, self.active_source.clone()));
        // What the region hides cannot be walked to: the end of a stroke inside
        // it may be outside the window.
        self.carry = None;
    }

    /// Folds everything written after each `clip` into that clip.
    ///
    /// From the last one back, so a second `clip` lands inside the first: two
    /// windows intersect, which is what PGF's accumulated clipping does
    /// (`pgfmanual-en-tikz-actions.tex:1202-1206`).
    pub(in crate::compile) fn close_clips(&mut self) {
        while let Some((at, region, source)) = self.clips.pop() {
            self.fold_clip(at, region, source);
        }
    }

    /// Wraps the items and origins from `at` into a clip, keeping each child's
    /// own origin under the clip statement's origin.
    pub(in crate::compile) fn fold_clip(
        &mut self,
        at: usize,
        region: Item,
        source: Option<SourceOrigin>,
    ) {
        self.floating.retain(|i| *i < at);
        let held = self.items.split_off(at);
        let mut origin = source;
        if let Some(sources) = self.item_sources.as_mut() {
            let children = sources.split_off(at);
            origin
                .as_mut()
                .expect("tracked items have a source statement")
                .children = children;
        }
        self.push_item_with_source(
            Item::Clip {
                region: Box::new(region),
                items: held,
            },
            origin,
        );
    }
}
