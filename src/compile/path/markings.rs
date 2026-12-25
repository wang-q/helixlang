//! Place marks and arrows on finished paths.

use crate::ast::{Diag, Key, Value};
use crate::compile::Compiler;
use crate::compile::layout::bounds;
use crate::compile::path::decorate::{decorated, shortened, zigzagged};
use crate::compile::style::Keys;
use crate::ir::{Arrow, Item};
use crate::{geom, tips};

/// Turns a geometry path back into one IR path item with the given style.
fn item_from_geom(path: &geom::Path, style: crate::ir::Style) -> Option<Item> {
    Some(Item::Path {
        subpaths: vec![bounds::path_subpath(path)?],
        style,
    })
}

impl Compiler<'_> {
    /// Reads the repeated `mark` keys of a path statement.
    pub(in crate::compile) fn read_marks(
        &mut self,
        keys: &mut Keys,
    ) -> Vec<crate::mark::Spec> {
        let raw = keys.marks(&["mark"]);
        if raw.is_empty() {
            return Vec::new();
        }
        let mut specs = Vec::new();
        for key in raw {
            match key.value {
                Some(Value::Str(ref text)) => match crate::mark::parse(text) {
                    Ok(spec) => specs.push(spec),
                    Err(msg) => self.diags.push(Diag {
                        line: key.line,
                        col: key.col,
                        msg,
                    }),
                },
                _ => self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "`mark` requires a quoted string, like `mark('0.5:Circle')`"
                        .into(),
                }),
            }
        }
        specs
    }

    /// Pushes a path statement together with its marks.
    pub(in crate::compile) fn push_marked(
        &mut self,
        item: Item,
        line: u32,
        marks: Vec<crate::mark::Spec>,
    ) {
        if marks.is_empty() {
            return self.push(item);
        }
        if let Some(held) = self.held.as_mut() {
            held.push(item);
            return;
        }
        let item = zigzagged(item);
        // Measure marks before arrow tips take their share of the path.
        let written_path = geom::resolve(&item);
        let item = shortened(item);
        let source = self.active_source.clone();
        let Some(style) = item.style().copied() else {
            self.push_final(item, source);
            return;
        };
        if let Item::Path { subpaths, .. } = &item
            && subpaths.len() > 1
        {
            if marks
                .iter()
                .any(|m| matches!(m.position, crate::mark::Position::Length(_)))
            {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`mark` with a pixel position needs a single subpath: a `paths` block with several subpaths has no shared arc length"
                        .into(),
                });
                self.push_final(item, source);
                return;
            }
            if marks.iter().any(|m| m.shorten.is_some()) {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`shorten=` in a mark needs a single subpath: a `paths` block with several subpaths has no one end to cut"
                        .into(),
                });
                self.push_final(item, source);
                return;
            }
            let mut placed_items = Vec::new();
            let Item::Path {
                subpaths,
                style: path_style,
            } = &item
            else {
                unreachable!()
            };
            for sub in subpaths {
                let single = Item::Path {
                    subpaths: vec![sub.clone()],
                    style: *path_style,
                };
                let Some(path) = geom::resolve(&single) else {
                    continue;
                };
                if geom::length(&path) <= 0.0 {
                    continue;
                }
                match crate::mark::place(&path, path_style, &marks) {
                    Ok(placed) => placed_items.extend(placed.items),
                    Err(msg) => {
                        self.diags.push(Diag { line, col: 1, msg });
                        placed_items.clear();
                        break;
                    }
                }
            }
            self.push_final(item, source.clone());
            for mark_item in placed_items {
                self.push_final(mark_item, source.clone());
            }
            return;
        }
        let Some(path) = written_path else {
            self.push_final(item, source);
            return;
        };
        if marks.iter().any(|m| m.shorten.is_some())
            && style.arrow != crate::ir::Arrow::No
        {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "Mark shortening cannot be combined with `arrow` on the same path. To keep the arrow, use `shorten=none` inside the mark string."
                    .into(),
            });
            self.push_final(item, source);
            return;
        }
        match crate::mark::place(&path, &style, &marks) {
            Ok(placed) => {
                let host = if placed.trim_start > 0.0 || placed.trim_end > 0.0 {
                    let total = geom::length(&path);
                    geom::slice(&path, placed.trim_start, total - placed.trim_end)
                        .and_then(|cut| item_from_geom(&cut, style))
                        .unwrap_or(item)
                } else {
                    item
                };
                self.push_final(host, source.clone());
                for mark_item in placed.items {
                    self.push_final(mark_item, source.clone());
                }
            }
            Err(msg) => {
                self.diags.push(Diag { line, col: 1, msg });
                self.push_final(item, source);
            }
        }
    }

    /// Whether a path's arrow cuts fit, reporting a diagnostic when they do not.
    pub(in crate::compile) fn arrows_fit(&mut self, item: &Item, line: u32) -> bool {
        if self.held.is_none()
            && let Some(style) = item.style()
            && style.arrow != crate::ir::Arrow::No
            && let Some(path) = geom::resolve(item)
            && !path.closed
        {
            let length = geom::length(&path);
            if length > 0.0 && style.heads_drawn(length) {
                let (start, end) =
                    tips::shortening(&style.heads, style.arrow, style.width);
                let (start_limit, end_limit) = geom::arrow_cut_limits(
                    &path,
                    style.heads.cuts_quickly(Arrow::Start),
                    style.heads.cuts_quickly(Arrow::End),
                    matches!(item, Item::Line { .. }),
                );
                if start > start_limit * 0.999
                    || end > end_limit * 0.999
                    || start + end > length
                {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!(
                            "The arrow tip needs clipping by {:.3} pixels; path length {:.3}, start segment allows {:.3}, end segment allows {:.3}; shorten the tip or lengthen an end segment",
                            start + end, length, start_limit, end_limit
                        ),
                    });
                    return false;
                }
            }
        }
        true
    }

    /// Rejects arrow cuts that exceed an endpoint segment or overlap.
    pub(in crate::compile) fn push_open_path(&mut self, item: Item, line: u32) {
        if self.arrows_fit(&item, line) {
            self.push(item);
        }
    }

    /// [`push_open_path`] with the statement's marks placed after the path.
    pub(in crate::compile) fn push_open_path_marked(
        &mut self,
        item: Item,
        line: u32,
        marks: Vec<crate::mark::Spec>,
        decoration: Option<Key>,
    ) {
        let item = if let Some(key) = decoration {
            let result = if item.style().is_some_and(|s| s.zigzag) {
                Err("cannot be combined with `zigzag=true`".into())
            } else {
                decorated(&item, &key)
            };
            match result {
                Ok(item) => item,
                Err(msg) => {
                    self.diags.push(Diag {
                        line: key.line,
                        col: key.col,
                        msg: format!("`decorate`: {msg}"),
                    });
                    return;
                }
            }
        } else {
            item
        };
        if self.arrows_fit(&item, line) {
            self.push_marked(item, line, marks);
        }
    }
}
