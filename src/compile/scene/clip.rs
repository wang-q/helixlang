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

    /// Wraps the items and origins from `at` into a clip, keeping each child's
    /// own origin under the group's origin.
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
