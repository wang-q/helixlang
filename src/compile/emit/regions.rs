//! Intersections, compound paths and Boolean regions.

use crate::ast::{Diag, Stmt, Value};
use crate::compile::Compiler;
use crate::compile::layout::bounds::{draws_one_path, subpaths_of};
use crate::compile::resolve::coords::{At, Xf};
use crate::compile::style::Ink;
use crate::font::Font;
use crate::ir::{Arrow, Heads, Item, P};

impl Compiler<'_> {
    pub(super) fn emit_meet(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Meet {
            a, b, take, line, ..
        } = stmt
        else {
            unreachable!()
        };
        let _ = self.meet_at(a, b, *take, At::writing(xf, *line));
    }

    pub(super) fn emit_paths(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let (word, body, keys, mut subpaths) = match stmt {
            Stmt::Paths { body, keys, .. } => {
                ("paths", body.as_slice(), keys, Vec::new())
            }
            Stmt::Boolean {
                op,
                a,
                b,
                keys,
                line,
            } => {
                let Some(left) = self.boolean_input(a, *line) else {
                    return;
                };
                let Some(right) = self.boolean_input(b, *line) else {
                    return;
                };
                match crate::compile::path::boolean::combine(op, &left, &right) {
                    Ok(parts) => ("boolean", &[][..], keys, parts),
                    Err(msg) => {
                        self.diags.push(Diag {
                            line: *line,
                            col: 1,
                            msg,
                        });
                        return;
                    }
                }
            }
            Stmt::SvgPath { subpaths, keys, .. } => {
                let mut paths = subpaths.clone();
                for path in &mut paths {
                    let map = |p: &mut P| *p = xf.apply(P::new(p.x, -p.y));
                    map(&mut path.start);
                    for seg in &mut path.segs {
                        match seg {
                            crate::Seg::Line(p) => map(p),
                            crate::Seg::Curve { c1, c2, to } => {
                                map(c1);
                                map(c2);
                                map(to);
                            }
                        }
                    }
                }
                ("svg", &[][..], keys, paths)
            }
            _ => unreachable!(),
        };
        let line = stmt.line();
        let mut keys = self.keys(keys.clone());
        let merge = word == "paths" && keys.flag("merge", &mut self.diags);
        let name = keys.take("name").and_then(|k| match k.value {
            Some(Value::Ident(name)) => Some(name),
            _ => {
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("`{word} name=` requires a region name"),
                });
                None
            }
        });
        let marks = self.read_marks(&mut keys);
        let mut style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        // Two keys that would each have to say what they mean across a
        // jump: the teeth would run along it, and an end would be the
        // end of one subpath out of several. Both are dropped, so what
        // is drawn after the sentence is the path without them.
        if style.zigzag {
            style.zigzag = false;
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("`{word}` does not support `zigzag`: zigzag runs along one path, and the jump between subpaths would grow a row of teeth too; write separate statements for zigzag"),
            });
        }
        if !matches!(style.arrow, Arrow::No) {
            style.arrow = Arrow::No;
            style.heads = Heads::NONE;
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("`{word}` does not support `arrow=`: one path has only one endpoint, while each subpath has its own start and end"),
            });
        }
        let mut refused = false;
        let saved = self.held.take();
        for inner in body {
            if !draws_one_path(inner) {
                refused = true;
                self.diags.push(Diag {
                    line: inner.line(),
                    col: 1,
                    msg: "`paths` accepts only shapes that draw one path: `line`, `curve`, `spline`, `bend`, `parabola`, `brace`, `arc`, `rect`, `circle`, `ellipse`, `svg`; text, points, grids, trees, and groups are not allowed"
                        .into(),
                });
                continue;
            }
            self.held = Some(Vec::new());
            self.emit(inner, xf, font);
            let got = self.held.take().unwrap_or_default();
            for item in &got {
                // A statement that resolves to no geometry — a line with
                // one point — is simply not there, like it is when it is
                // written on its own.
                if let Some(more) = subpaths_of(item) {
                    subpaths.extend(more);
                }
            }
        }
        self.held = saved;
        if subpaths.is_empty() {
            // One sentence per mistake: a body of refused statements has
            // already said what was wrong with it.
            if !refused {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`paths` contains no drawable path: all written coordinates fall on one point, or there is no shape statement"
                        .into(),
                });
            }
            return;
        }
        if merge {
            match crate::geom::merge_path(&subpaths, false) {
                Ok(path) => subpaths = vec![path],
                Err(msg) => {
                    self.diags.push(Diag { line, col: 1, msg });
                    return;
                }
            }
        }
        if style.dashexpand && subpaths.len() > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`dashexpand` only applies to a single subpath: multiple subpaths need their own dash spacing; write separate statements".into(),
            });
            return;
        }
        if let Some(name) = name {
            let mut mask = crate::compile::layout::bounds::mask_style();
            mask.fillrule = style.fillrule;
            self.regions.insert(
                name,
                Item::Path {
                    subpaths: subpaths.clone(),
                    style: mask,
                },
            );
        }
        let item = Item::Path { subpaths, style };
        // Several subpaths have no single end to hand on, and a closed
        // one has none either: the chain of `turn` stops here.
        self.carry = None;
        self.push_marked(item, line, marks);
    }
}
