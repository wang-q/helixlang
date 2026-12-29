//! Reserve place and path names before following references.

use crate::ast::{Diag, Key, Stmt};
use crate::compile::resolve::coords::Xf;
use crate::compile::{Compiler, INK, keyed_name, path_binding};
use crate::ir::{P, Place};

impl Compiler<'_> {
    /// Pass zero: who claimed which word.
    ///
    /// TikZ lets a later `\xdef` overwrite an earlier name, and the figure goes
    /// on drawing — with one shape where the author meant two. A word that is
    /// already taken is reported where the second one is written, which is the
    /// only place the mistake can be seen.
    pub(in crate::compile) fn declare(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            let path_name = match stmt {
                Stmt::Boolean { keys, .. }
                | Stmt::SvgPath { keys, .. }
                | Stmt::Paths { keys, .. } => keyed_name(keys),
                _ => path_binding(stmt).map(|(name, _)| name),
            };
            if let Some(name) = path_name {
                if name == INK {
                    self.diags.push(Diag {
                        line: stmt.line(),
                        col: 1,
                        msg: format!(
                            "`{INK}` is reserved for the box up to here (§2.4): choose another name"
                        ),
                    });
                }
                if let Some(first_line) = self.declared_paths.get(name) {
                    self.diags.push(Diag {
                        line: stmt.line(),
                        col: 1,
                        msg: format!(
                            "Path name `{name}` is already taken by a path on line {}",
                            self.declaration_line(*first_line)
                        ),
                    });
                } else {
                    self.declared_paths.insert(name.to_string(), stmt.line());
                }
            }
            let (name, what) = match stmt {
                Stmt::Point { name, .. } => (Some(name.as_str()), "point"),
                Stmt::Meet { name, .. } => (Some(name.as_str()), "meet"),
                Stmt::Rect { keys, .. } => (keyed_name(keys), "rect"),
                Stmt::Ellipse { keys, .. } => (keyed_name(keys), "ellipse"),
                Stmt::Circle { keys, .. } => (keyed_name(keys), "circle"),
                _ => (None, ""),
            };
            if let Some(name) = name {
                self.declare_place(name, what, stmt.line());
            }
            if let Stmt::Tree { keys, newick, .. } = stmt
                && let Some(prefix) = keyed_name(keys)
                && let Ok(root) =
                    crate::compile::resolve::tree::root(newick, keys, false)
            {
                root.walk(&mut |node| {
                    if node.name.is_empty() {
                        return;
                    }
                    let name = format!("{prefix}_{}", node.name);
                    if node.name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                        self.declare_place(&name, "tree", stmt.line());
                    } else {
                        self.diags.push(Diag {
                            line: stmt.line(),
                            col: 1,
                            msg: format!(
                                "Tree point `{name}` needs a label containing only letters, digits and underscores"
                            ),
                        });
                    }
                });
            }
            // A group's own name is claimed before its body, so an outer group
            // and an inner one that want the same word report the outer first.
            if let Stmt::Group { keys, body, .. } = stmt {
                super::group_positions(keys, &mut |name| {
                    self.declare_place(name, "group", stmt.line());
                });
                if Key::find(keys, "columns").is_some() {
                    // Cell outputs share a namespace, private to the grid
                    // when it selects its own ports. Keep both source lines.
                    let outer = Key::find(keys, "ports")
                        .map(|_| std::mem::take(&mut self.declared));
                    for cell in body {
                        super::cell_outputs(cell, &mut |name| {
                            if name != INK {
                                self.declare_place(name, "cell", cell.line());
                            }
                        });
                    }
                    if let Some(outer) = outer {
                        self.declared = outer;
                    }
                } else if !super::isolated(keys) {
                    self.declare(body);
                }
            }
        }
    }

    pub(in crate::compile) fn tree_points(
        &mut self,
        prefix: &str,
        nodes: &[crate::tree::Placed],
        place: Xf,
    ) {
        for node in nodes {
            if !node.name.is_empty() {
                let p = place.apply(P::new(node.x, node.y));
                let value = if let Some(mut frame) = node.frame {
                    let u = place.vector(P::new(frame.u.0, 0.));
                    let v = place.vector(P::new(0., frame.v.1));
                    frame.center = p;
                    frame.u = (u.x, u.y);
                    frame.v = (v.x, v.y);
                    Place::Shape(frame)
                } else {
                    Place::Point(p)
                };
                self.names.insert(format!("{prefix}_{}", node.name), value);
            }
        }
    }

    pub(in crate::compile) fn declare_place(
        &mut self,
        name: &str,
        what: &'static str,
        line_no: u32,
    ) {
        if name == INK {
            self.diags.push(Diag {
                line: line_no,
                col: 1,
                msg: format!(
                    "`{INK}` is reserved for the box up to here (§2.4): choose another name"
                ),
            });
        }
        match self.declared.get(name) {
            Some((line, first)) => self.diags.push(Diag {
                line: line_no,
                col: 1,
                msg: format!(
                    "Name `{name}` is already taken by `{first}` on line {}",
                    self.declaration_line(*line)
                ),
            }),
            None => {
                self.declared.insert(name.to_string(), (line_no, what));
            }
        }
    }
}
