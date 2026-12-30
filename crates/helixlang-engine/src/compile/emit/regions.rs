//! Intersections, compound paths and Boolean regions.

use crate::ast::{Coord, Diag, Stmt, Value};
use crate::compile::Compiler;
use crate::compile::layout::bounds::{draws_one_path, subpaths_of};
use crate::compile::resolve::coords::{At, Xf};
use crate::compile::style::Ink;
use crate::font::Font;
use crate::ir::{Arrow, Heads, Item, P};

impl<'a> Compiler<'a> {
    pub(super) fn emit_meet(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Meet {
            a,
            b,
            take,
            line,
            name,
        } = stmt
        else {
            unreachable!()
        };
        if let Some(p) = self.meet_at(a, b, *take, At::writing(xf, *line)) {
            self.names.insert(name.clone(), crate::Place::Point(p));
        }
    }

    pub(super) fn emit_paths(&mut self, stmt: &Stmt, xf: Xf, font: &'a Font) {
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
        let mut mapping = None;
        let mut plane = None;
        let mut anchors = None;
        if word == "paths" {
            let fail = |msg: String| Diag { line, col: 1, msg };
            anchors = keys.take("anchors");
            if let Some(k) = keys.take("plane") {
                let offset = keys.num("offset", &mut self.diags).unwrap_or(0.);
                match plane_matrix(k, keys.take("view"), offset) {
                    Ok(m) => plane = Some(m),
                    Err(msg) => {
                        self.diags.push(fail(msg));
                        return;
                    }
                }
            }
            if let Some(n) = keys.num("sides", &mut self.diags) {
                let center = keys
                    .coord("at", &mut self.diags)
                    .map_or(P::new(0., 0.), |p| self.local_point(&p, xf, line));
                let angle = keys.num("angle", &mut self.diags).unwrap_or(0.);
                if !body.is_empty() || n.fract() != 0. || merge {
                    self.diags.push(fail(
                        "Expected integer sides with an empty body and no merge".into(),
                    ));
                    return;
                }
                let shape = match keys.take("r").and_then(|k| k.value) {
                    Some(Value::Coord(Coord::Abs(inner, outer))) => {
                        crate::geom::star(center, n as usize, outer, inner, angle)
                    }
                    Some(Value::Num(r)) => {
                        crate::geom::polygon(center, n as usize, r as f32, angle)
                    }
                    _ => {
                        Err("A polygon requires `r=radius` or `r=[inner,outer]`.".into())
                    }
                };
                match shape {
                    Ok(shape) => subpaths.push(shape),
                    Err(msg) => {
                        self.diags.push(fail(msg));
                        return;
                    }
                }
                mapping = Some([1., 0., 0., 1., 0., 0.]);
            }
            if let Some(k) = keys.take("affine").or_else(|| keys.take("viewport")) {
                match path_matrix(k) {
                    Ok(m) => mapping = Some(m),
                    Err(msg) => {
                        self.diags.push(fail(msg));
                        return;
                    }
                }
            }
        }
        let name = keys.take("name").and_then(|k| match k.value {
            Some(Value::Ident(name)) => Some(name),
            _ => {
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("`{word}` requires a region name passed to `name`"),
                });
                None
            }
        });
        let marks = self.read_marks(&mut keys);
        let (mut style, mut effects) = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        // Two keys that would each have to say what they mean across a
        // jump: the teeth would run along it, and an end would be the
        // end of one subpath out of several. Both are dropped, so what
        // is drawn after the sentence is the path without them.
        if effects.zigzag {
            effects.zigzag = false;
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
                msg: format!("`{word}` does not support `arrow`: one path has only one endpoint, while each subpath has its own start and end"),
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
            // Keep literal vertices local until the complete map is known.
            // Named coordinates and relative steps still require the page frame.
            let local = (mapping.is_some() || plane.is_some())
                && match inner {
                    Stmt::Line { pts, .. }
                    | Stmt::Curve { pts, .. }
                    | Stmt::Spline { pts, .. }
                    | Stmt::Rect { pts, .. }
                    | Stmt::Ellipse { pts, .. }
                    | Stmt::Circle { pts, .. } => {
                        !pts.is_empty()
                            && pts.iter().all(|c| {
                                matches!(
                                    c,
                                    crate::ast::Coord::Abs(..)
                                        | crate::ast::Coord::Polar { .. }
                                )
                            })
                    }
                    Stmt::SvgPath { .. } => true,
                    _ => false,
                };
            self.emit(inner, if local { Xf::IDENTITY } else { xf }, font);
            let got = self.held.take().unwrap_or_default();
            for item in &got {
                // A statement that resolves to no geometry — a line with
                // one point — is simply not there, like it is when it is
                // written on its own.
                if let Some(more) = subpaths_of(item) {
                    for mut path in more {
                        if mapping.is_some() || plane.is_some() {
                            map_vertices(&mut path, |q| {
                                if local { q } else { xf.unapply(q) }
                            });
                        }
                        subpaths.push(path);
                    }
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
        let apply = |v: P| {
            let (mut x, mut y) = (v.x as f64, v.y as f64);
            for matrix in [mapping, plane].into_iter().flatten() {
                let [a, b, c, d, e, f] = matrix.map(f64::from);
                (x, y) = (a * x + c * y + e, b * x + d * y + f);
            }
            let (s, c, t) = (xf.sin as f64, xf.cos as f64, xf.s as f64);
            P::new(
                (xf.tx as f64 + t * (c * x - s * y)) as f32,
                (xf.ty as f64 + t * (s * x + c * y)) as f32,
            )
        };
        if let Some(k) = anchors {
            let Some(Value::Keys(entries)) = k.value else {
                self.diags.push(Diag {
                    line,
                    col: k.col,
                    msg: "Expected `anchors=[['name',[x,y]], ...]`".into(),
                });
                return;
            };
            for entry in entries {
                let fail = |msg: String| Diag {
                    line: entry.line,
                    col: entry.col,
                    msg,
                };
                let point = match entry.value {
                    Some(Value::Coord(c)) => self.local_point(&c, xf, line),
                    _ => {
                        self.diags
                            .push(fail("Expected an anchor coordinate".into()));
                        continue;
                    }
                };
                let q = apply(point);
                if !crate::ir::point_is_finite(q)
                    || entry.name == "ink"
                    || self.names.contains_key(&entry.name)
                    || self.declared.contains_key(&entry.name)
                {
                    self.diags.push(fail(format!(
                        "Invalid or duplicate anchor `{}`",
                        entry.name
                    )));
                    continue;
                }
                self.has_path_anchors = true;
                self.names.insert(entry.name, crate::Place::Point(q));
            }
        }
        if mapping.is_some() || plane.is_some() {
            for p in &mut subpaths {
                map_vertices(p, apply);
            }
        }
        if effects.dashexpand && subpaths.len() > 1 {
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
        self.push_marked(item, effects, marks, None);
    }
}

fn path_matrix(k: crate::ast::Key) -> Result<[f32; 6], String> {
    let Some(Value::List(v)) = k.value else {
        return Err("Expected a numeric tuple for path mapping".into());
    };
    match (k.name.as_str(), v.as_slice()) {
        ("affine", [a, b, c, d, e, f]) => Ok([*a, *b, *c, *d, *e, *f]),
        ("viewport", [x, y, u, v, a, b, c, d]) => crate::geom::viewport(
            crate::Bounds {
                min: P::new(*x, *y),
                max: P::new(*u, *v),
            },
            crate::Bounds {
                min: P::new(*a, *b),
                max: P::new(*c, *d),
            },
        ),
        _ => {
            Err("Expected six affine coefficients or eight viewport coordinates".into())
        }
    }
}

/// Project the local basis using the same rotation as project.
/// CeTZ on-zy rotates around Y by +90 degrees, so local X points towards -Z.
fn plane_matrix(
    key: crate::ast::Key,
    view: Option<crate::ast::Key>,
    offset: f32,
) -> Result<[f32; 6], String> {
    use crate::geom::projection::rotation;
    use crate::parse::project::triple;
    let rotate = rotation(view.as_ref().map(triple).transpose()?.unwrap_or([0.; 3]));
    let axis = match key.value {
        Some(Value::Ident(s)) => s,
        _ => String::new(),
    };
    let (x, y, z) = ([1., 0., 0.], [0., 1., 0.], [0., 0., 1.]);
    let (u, v, n) = match axis.as_str() {
        "xy" => (x, y, z),
        "xz" => (x, z, y),
        "zy" => ([0., 0., -1.], y, x),
        _ => return Err("Expected `plane='xy'`, `plane='xz'` or `plane='zy'`".into()),
    };
    let (u, v, o) = (rotate(u), rotate(v), rotate(n.map(|a| a * offset as f64)));
    Ok([u[0], u[1], v[0], v[1], o[0], o[1]].map(|a| a as f32))
}

fn map_vertices(path: &mut crate::Subpath, map: impl Fn(P) -> P) {
    path.start = map(path.start);
    for seg in &mut path.segs {
        match seg {
            crate::Seg::Line(q) => *q = map(*q),
            crate::Seg::Curve { c1, c2, to } => {
                *c1 = map(*c1);
                *c2 = map(*c2);
                *to = map(*to);
            }
        }
    }
}
