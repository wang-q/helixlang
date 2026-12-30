//! Placement of laid out nodes.

use crate::ast::{Diag, Stmt};
use crate::compile::path::decorate::mapped;
use crate::compile::resolve::coords::Xf;
use crate::compile::{Compiler, keyed_name};
use crate::font::Font;

impl Compiler<'_> {
    pub(super) fn emit_tree(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Tree {
            at, newick, keys, ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let prefix = keyed_name(keys);
        let Some(view) = self.tree_options(keys, xf, line) else {
            return;
        };
        let options = view.options;
        let root = match crate::compile::resolve::tree::root(newick, keys, view.timed) {
            Ok(root) => root,
            Err(msg) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!("Could not read this tree: {msg}"),
                });
                return;
            }
        };
        let origin = self.point(at, xf, line);
        let place = xf.tree_at(origin);
        let nodes = crate::tree::layout(&root, &options, font);
        if let Some(prefix) = prefix {
            self.tree_points(prefix, &nodes, place);
        }
        // Framed text follows the local axes, including a reflected baseline.
        let text_angle = if options.mode == crate::tree::Mode::Tidy {
            place.radial_degrees()
        } else {
            place.degrees()
        };
        for name in view.branches.keys() {
            if nodes.iter().skip(1).filter(|n| &n.name == name).count() != 1 {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "Branch `{name}` must identify exactly one visible non-root node"
                    ),
                });
            }
        }
        if view.timed {
            self.time_axis(&nodes, &options, place, font, line);
        }
        for item in
            crate::tree::annotated(&nodes, &options, view.support_pos, &view.branches)
        {
            self.push_styled(mapped(item, place, text_angle), view.effects);
        }
    }
}
