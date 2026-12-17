//! Selection and annotation of named Newick branches.
use super::{
    Compiler,
    style::{Keys, apply_style_keys},
};
use crate::{
    Style,
    ast::{Diag, Key, Value},
    newick::{self, Node},
    tree::Options,
};
use std::collections::BTreeMap;

pub(super) struct TreeView {
    pub options: Options,
    pub timed: bool,
    pub support_pos: Option<f32>,
    pub branches: BTreeMap<String, Style>,
}

fn label(key: &Key) -> Result<&str, String> {
    match &key.value {
        Some(Value::Ident(s) | Value::Str(s)) if !s.is_empty() => Ok(s),
        _ => Err(format!("`{}=` needs a nonempty node label", key.name)),
    }
}

pub(super) fn root(source: &str, keys: &[Key], timed: bool) -> Result<Node, String> {
    let mut root = newick::parse_lengths(source, timed)?;
    for key in keys.iter().filter(|k| k.name == "collapse") {
        let name = label(key)?;
        let mut count = 0;
        root.walk(&mut |n| count += usize::from(n.name == name));
        if count != 1 || root.name == name {
            return Err(format!(
                "`collapse={name}` requires a unique internal node below the root"
            ));
        }
        fn prune(node: &mut Node, name: &str) -> bool {
            if node.name == name && !node.is_leaf() {
                node.children.clear();
                return true;
            }
            node.children.iter_mut().any(|n| prune(n, name))
        }
        if !prune(&mut root, name) {
            return Err(format!("Cannot collapse leaf `{name}`"));
        }
    }
    Ok(root)
}

impl Compiler<'_> {
    pub(super) fn branch_styles(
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
                self.diags
                    .push(bad("Expected `branch={name=... stroke=...}`".into()));
                continue;
            };
            let mut local = Keys::new(local);
            let Some(k) = local.take("name") else {
                self.diags.push(bad("A branch needs `name=`".into()));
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
}
