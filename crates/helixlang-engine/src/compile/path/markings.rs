//! Place marks and arrows on finished paths.

use crate::ast::{Diag, Key, Value};
use crate::compile::Compiler;
use crate::compile::layout::bounds;
use crate::compile::path::decorate::{decorated, shortened, stretched, zigzagged};
use crate::compile::style::{Effects, Keys};
use crate::ir::{Arrow, Item};
use crate::{geom, mark, parse::MAX_COPIES, tips};

/// Turns a geometry path back into one IR path item with the given style.
fn item_from_geom(path: &geom::Path, style: crate::ir::Style) -> Option<Item> {
    Some(Item::Path {
        subpaths: vec![bounds::path_subpath(path)?],
        style,
    })
}

/// The selected `mark` field after local options override style defaults.
pub(in crate::compile) struct Marks {
    specs: std::sync::Arc<[mark::Spec]>,
    opacity: f32,
    line: u32,
    col: u32,
}

impl Marks {
    fn place(
        &self,
        path: &geom::Path,
        style: &crate::ir::Style,
        placed: &mut usize,
    ) -> Result<mark::Placed, String> {
        // A single array can be repeated on every subpath of a compound path.
        if self.specs.len() > MAX_COPIES - *placed {
            return Err(format!(
                "A drawing can place at most {MAX_COPIES} path marks."
            ));
        }
        *placed += self.specs.len();
        mark::place(path, style, &self.specs, self.opacity)
    }
}

impl Compiler<'_> {
    pub(in crate::compile) fn read_marks(&mut self, keys: &mut Keys) -> Option<Marks> {
        let key = keys.take("mark")?;
        let Some(Value::Marks(specs)) = key.value else {
            self.diags.push(Diag {
                line: key.line,
                col: key.col,
                msg: if matches!(key.value, Some(Value::Array(_))) {
                    "A `group` drawing value is not a path mark; use it only as a scatter series `mark` option."
                } else {
                    "A chart shape name cannot mark a path. Use `mark('circle', at=0.5)` or an array of marks."
                }.into(),
            });
            return None;
        };
        if specs.is_empty() {
            return None;
        }
        let opacity =
            match Key::find(&keys.items, "opacity").and_then(|k| k.value.as_ref()) {
                Some(Value::Num(n)) => *n as f32,
                _ => 1.,
            };
        Some(Marks {
            specs,
            opacity,
            line: key.line,
            col: key.col,
        })
    }

    /// Measure marks on the complete path before reserving space for the tips.
    pub(in crate::compile) fn push_marked(
        &mut self,
        item: Item,
        effects: Effects,
        marks: Option<Marks>,
        wavelength: Option<f32>,
    ) {
        // A `paths` block applies decorations and tips to the combined path.
        if let Some(held) = self.held.as_mut() {
            held.push(item);
            return;
        }
        let mut item = if effects.zigzag {
            zigzagged(item)
        } else {
            item
        };
        let arrows = item.style().is_some_and(|style| style.arrow != Arrow::No);
        // Marks and dashes share the full path, before any cuts for tips.
        let written_path = if marks.is_some() || effects.dashexpand || arrows {
            geom::resolve(&item)
        } else {
            None
        };
        if effects.dashexpand || arrows {
            let len = written_path.as_ref().map_or(0., geom::length);
            if effects.dashexpand {
                self.usage.dash_length_overflow |= !len.is_finite();
                stretched(&mut item, len);
            }
            if arrows {
                item = shortened(item, len, wavelength.filter(|_| !effects.zigzag));
            }
        }
        let source = self.active_source.clone();
        let Some(marks) = marks else {
            return self.push_final(item, effects.shadow, source);
        };
        let Marks { line, col, .. } = marks;
        let Some(style) = item.style().cloned() else {
            self.push_final(item, effects.shadow, source);
            return;
        };
        if let Item::Path { subpaths, .. } = &item
            && subpaths.len() > 1
        {
            if marks
                .specs
                .iter()
                .any(|m| matches!(m.position, mark::Position::Length(_)))
            {
                self.diags.push(Diag {
                    line,
                    col,
                    msg: "A mark with `distance` needs a single subpath. Multiple subpaths have no shared arc length."
                        .into(),
                });
                self.push_final(item, effects.shadow, source);
                return;
            }
            if marks.specs.iter().any(|m| m.shorten.is_some()) {
                self.diags.push(Diag {
                    line,
                    col,
                    msg: "`shorten` in a mark needs a single subpath.".into(),
                });
                self.push_final(item, effects.shadow, source);
                return;
            }
            let mut placed_items = Vec::new();
            for sub in subpaths {
                let single = Item::Path {
                    subpaths: vec![sub.clone()],
                    style: style.clone(),
                };
                let Some(path) = geom::resolve(&single) else {
                    continue;
                };
                if geom::length(&path) <= 0.0 {
                    continue;
                }
                match marks.place(&path, &style, &mut self.usage.placed_marks) {
                    Ok(placed) => placed_items.extend(placed.items),
                    Err(msg) => {
                        self.diags.push(Diag { line, col, msg });
                        placed_items.clear();
                        break;
                    }
                }
            }
            self.push_final(item, effects.shadow, source.clone());
            for mark_item in placed_items {
                self.push_item_with_source(mark_item, source.clone());
            }
            return;
        }
        let Some(path) = written_path else {
            self.push_final(item, effects.shadow, source);
            return;
        };
        if marks.specs.iter().any(|m| m.shorten.is_some())
            && style.arrow != crate::ir::Arrow::No
        {
            self.diags.push(Diag {
                line,
                col,
                msg: "Mark shortening cannot be combined with `arrow` on the same path. Omit `shorten` or use `shorten='none'` on the mark."
                    .into(),
            });
            self.push_final(item, effects.shadow, source);
            return;
        }
        match marks.place(&path, &style, &mut self.usage.placed_marks) {
            Ok(placed) => {
                let host = if placed.trim_start > 0.0 || placed.trim_end > 0.0 {
                    let total = geom::length(&path);
                    let Some(cut) =
                        geom::slice(&path, placed.trim_start, total - placed.trim_end)
                            .and_then(|cut| item_from_geom(&cut, style))
                    else {
                        self.diags.push(Diag {
                            line,
                            col,
                            msg:
                                "Mark shortening leaves too little of the path to draw."
                                    .into(),
                        });
                        return;
                    };
                    cut
                } else {
                    item
                };
                self.push_final(host, effects.shadow, source.clone());
                for mark_item in placed.items {
                    self.push_item_with_source(mark_item, source.clone());
                }
            }
            Err(msg) => {
                self.diags.push(Diag { line, col, msg });
                self.push_final(item, effects.shadow, source);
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

    /// Check the end cuts before placing marks on the path.
    pub(in crate::compile) fn push_open_path_marked(
        &mut self,
        item: Item,
        effects: Effects,
        line: u32,
        marks: Option<Marks>,
        decoration: Option<Key>,
    ) {
        let item = if let Some(key) = decoration {
            let result = if effects.zigzag {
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
            self.push_marked(item, effects, marks, None);
        }
    }
}
