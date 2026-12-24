//! Selection and annotation of named Newick branches.
use crate::compile::{
    Compiler,
    resolve::coords::Xf,
    style::{Ink, Keys, apply_style_keys},
};
use crate::{
    Style,
    ast::{Diag, Key, Value},
    ir::Rgba,
    newick::{self, Node},
    tree::Options,
};
use std::collections::BTreeMap;

pub(in crate::compile) struct TreeView {
    pub options: Options,
    pub timed: bool,
    pub support_pos: Option<f32>,
    pub branches: BTreeMap<String, Style>,
}

fn label(key: &Key) -> Result<&str, String> {
    match &key.value {
        Some(Value::Ident(s) | Value::Str(s)) if !s.is_empty() => Ok(s),
        _ => Err(format!("`{}` needs a nonempty node label", key.name)),
    }
}

pub(in crate::compile) fn root(
    source: &str,
    keys: &[Key],
    timed: bool,
) -> Result<Node, String> {
    let mut root = newick::parse_lengths(source, timed)?;
    for key in keys.iter().filter(|k| k.name == "collapse") {
        let name = label(key)?;
        let mut count = 0;
        root.walk(&mut |n| count += usize::from(n.name == name));
        if count != 1 || root.name == name {
            return Err(format!(
                "`collapse('{name}')` requires a unique internal node below the root"
            ));
        }
        fn prune(node: &mut Node, name: &str) -> bool {
            let mut stack = vec![node];
            while let Some(node) = stack.pop() {
                if node.name == name && !node.is_leaf() {
                    node.children.clear();
                    return true;
                }
                stack.extend(&mut node.children);
            }
            false
        }
        if !prune(&mut root, name) {
            return Err(format!("Cannot collapse leaf `{name}`"));
        }
    }
    Ok(root)
}

impl Compiler<'_> {
    fn branch_styles(
        &mut self,
        keys: &mut Keys,
        base: Style,
    ) -> BTreeMap<String, Style> {
        let mut result = BTreeMap::new();
        for key in keys.marks(&["branch"]) {
            let bad = |msg: String| Diag {
                line: key.line,
                col: key.col,
                msg,
            };
            let Some(Value::Keys(local)) = key.value else {
                self.diags.push(bad(
                    "Expected `branch(options() | name('A') | stroke('warm'))`".into(),
                ));
                continue;
            };
            let mut local = Keys::new(local);
            let Some(k) = local.take("name") else {
                self.diags.push(bad("A branch needs `name`".into()));
                continue;
            };
            let name = match label(&k) {
                Ok(s) => s,
                Err(msg) => {
                    self.diags.push(bad(msg));
                    continue;
                }
            };
            if local.items.is_empty()
                || local.items.iter().any(|k| {
                    !matches!(k.name.as_str(), "stroke" | "width" | "dash" | "opacity")
                })
            {
                self.diags.push(bad(
                    "A branch accepts stroke, width, dash and opacity".into()
                ));
                continue;
            }
            let mut style = base;
            apply_style_keys(&mut style, &mut local, &mut self.diags);
            self.report_leftovers(&local);
            if result.insert(name.into(), style).is_some() {
                self.diags.push(bad(format!("Repeated branch `{name}`")));
            }
        }
        result
    }

    pub(in crate::compile) fn tree_options(
        &mut self,
        keys: &[crate::ast::Key],
        xf: Xf,
        line: u32,
    ) -> Option<TreeView> {
        let collapse_count = keys.iter().filter(|k| k.name == "collapse").count();
        let mut keys = self.keys(keys.to_vec());
        if let Some(k) = keys.take("name")
            && !matches!(k.value, Some(Value::Ident(_)))
        {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "Tree `name` requires a prefix".into(),
            });
        }
        // Branches are open strokes, including those between tidy frames.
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
                    "`tree` branches are open segments, with no face for `fillrule` to count"
                } else {
                    "`tree` branches are open segments and have no face to fill"
                };
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: msg.into(),
                });
            }
        }
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.no_ends(&style, line, "`tree`");
        let size = keys.nonnegative("size", &mut self.diags).unwrap_or(12.0);
        let color = keys.ink_color("color", Rgba::rgb(0.95, 0.97, 1.0), &mut self.diags);
        let support = keys.nonnegative("support", &mut self.diags);
        let gap = keys.nonnegative("gap", &mut self.diags).unwrap_or(40.0);
        let depth = keys.nonnegative("depth", &mut self.diags);
        let timed = matches!(keys.items.iter().find(|k|k.name=="mode").and_then(|k|k.value.as_ref()),Some(Value::Ident(s)) if s=="chronogram");
        if timed {
            keys.take("mode");
        }
        let mode = keys.mode(&mut self.diags);
        let support_pos = keys.num("supportpos", &mut self.diags);
        if support_pos.is_some_and(|t| !(0.0..=1.0).contains(&t)) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`supportpos` must be between 0 and 1".into(),
            });
        }
        if keys.marks(&["collapse"]).len() != collapse_count {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "Write `collapse` directly on the tree".into(),
            });
        }
        let branches = self.branch_styles(&mut keys, style);
        if mode == crate::tree::Mode::Tidy
            && (support_pos.is_some() || !branches.is_empty())
        {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`supportpos` and `branch` require a rectangular tree".into(),
            });
        }
        self.report_leftovers(&keys);
        let Some(depth) = depth else {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`tree` requires `depth`: a horizontal distance".to_string(),
            });
            return None;
        };
        Some(TreeView {
            timed,
            support_pos,
            branches,
            options: crate::tree::Options {
                gap: gap * xf.s.abs(),
                depth: depth * xf.s.abs(),
                mode,
                label: size,
                label_color: color,
                support: support.unwrap_or(if mode == crate::tree::Mode::Tidy {
                    size
                } else {
                    0.
                }),
                branch: style,
            },
        })
    }
}
