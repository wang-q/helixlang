//! Resolve forward references by probing named geometry.

use super::{group_outputs, isolated};
use crate::ast::{Key, Stmt};
use crate::compile::layout::text::{sep, span_shape};
use crate::compile::resolve::coords::{At, Xf, spun};
use crate::compile::{Carry, Compiler, keyed_name, kind_word, path_binding, path_end};
use crate::font::Font;
use crate::geom;
use crate::ir::{P, Place};
use crate::shape::ShapeKind;
use std::collections::BTreeMap;

/// How many collected place names a statement tree can add, including group
/// bodies: points, crossings, and named rectangles, ellipses, and circles. A
/// name chain can be no longer than this, so it also bounds `collect`'s sweeps.
pub(in crate::compile) fn place_count(stmts: &[Stmt]) -> usize {
    stmts
        .iter()
        .map(|stmt| match stmt {
            Stmt::Point { .. } | Stmt::Meet { .. } => 1,
            Stmt::Tree { keys, .. }
            | Stmt::Rect { keys, .. }
            | Stmt::Ellipse { keys, .. }
            | Stmt::Circle { keys, .. } => usize::from(keyed_name(keys).is_some()),
            Stmt::Group { keys, body, .. } if !isolated(keys) => place_count(body),
            _ => 0,
        })
        .sum()
}

/// How many named paths a tree holds, groups included. Bounds the same sweeps,
/// for the other chain.
pub(in crate::compile) fn path_count(stmts: &[Stmt]) -> usize {
    stmts
        .iter()
        .map(|stmt| match stmt {
            Stmt::Group { keys, body, .. } if !isolated(keys) => path_count(body),
            other => usize::from(path_binding(other).is_some()),
        })
        .sum()
}

/// An output belongs to the outermost statement that contains it. A private
/// body contributes its exported positions only, even inside a public group.
#[derive(Default)]
struct GroupProbe {
    end: usize,
    outputs: Vec<String>,
}

impl GroupProbe {
    fn new(stmts: &[Stmt]) -> Self {
        let mut plan = Self::default();
        for (i, stmt) in stmts.iter().enumerate() {
            visit_group(stmt, &mut |name| {
                plan.outputs.push(name.to_owned());
                plan.end = i + 1;
            });
        }
        plan
    }
}

fn visit_group(stmt: &Stmt, visit: &mut impl FnMut(&str)) {
    if let Stmt::Group { keys, body, .. } = stmt {
        group_outputs(keys, body, visit);
        if !isolated(keys) {
            for child in body {
                visit_group(child, visit);
            }
        }
    }
}

pub(in crate::compile) fn group_count(stmts: &[Stmt]) -> usize {
    let mut count = 0;
    for stmt in stmts {
        visit_group(stmt, &mut |_| count += 1);
    }
    count
}

pub(in crate::compile) fn named_region(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|stmt| match stmt {
        Stmt::Paths { keys, .. } | Stmt::Boolean { keys, .. } => {
            keyed_name(keys).is_some()
        }
        Stmt::Group { keys, body, .. } if !isolated(keys) => named_region(body),
        _ => false,
    })
}

impl Compiler<'_> {
    /// Pass one: every `point` and every named path, in world space. Names are
    /// usable before they are written, which is what makes a figure read
    /// top-down; a point may sit on a path and a path may end on a point, so one
    /// sweep resolves one link of either chain — sweep until neither table moves.
    ///
    /// The number of named places and paths bounds the rounds: a chain can be
    /// no longer than the things it runs through.
    pub(in crate::compile) fn collect(&mut self, stmts: &[Stmt], xf: Xf, font: &Font) {
        let paths = path_count(stmts);
        let bindings = place_count(stmts) + paths;
        // When only group outputs exist, their source order already matches
        // emission. A probe would recompile every nested isolated body.
        if bindings == 0 {
            return;
        }
        // A private body's positions depend on its frame and contents only.
        // Nested probes share this one map; retaining IR would duplicate large
        // chart batches. The nonempty slice belongs to the same immutable AST
        // throughout compilation, even for siblings on the same source line.
        let scope = stmts.as_ptr().addr();
        let cached = self
            .local_groups
            .get(&scope)
            .filter(|(frame, _)| *frame == xf);
        let (groups, probe) = if let Some((_, positions)) = cached {
            self.group_names.clone_from(positions);
            (group_count(stmts), None)
        } else {
            let plan = GroupProbe::new(stmts);
            let count = plan.outputs.len();
            (count, (count > 0).then_some(plan))
        };
        for round in 0..=bindings + groups {
            self.forget_group_names();
            let names_before = self.names.clone();
            let paths_before = self.paths.clone();
            self.collect_pass(stmts, xf, font);
            self.forget_group_names();
            if paths > 0 {
                self.collect_paths(stmts, xf, &mut None);
                self.forget_group_names();
            }
            self.collect_points_reverse(stmts, xf);
            let stable = self.names == names_before && self.paths == paths_before;
            // Each probe starts with the collected places and paths, never
            // the preceding group boxes. Even an empty first sweep needs a
            // measurement before a point can refer to an earlier group.
            if let Some(plan) = &probe
                && (round == 0 || !stable || !self.diags.is_empty())
            {
                let positions = self.probe_group_names(stmts, plan, xf, font);
                let changed = self.group_names != positions;
                self.group_names = positions;
                if changed {
                    continue;
                }
            }
            if stable {
                if probe.is_some() && self.depth > 0 {
                    self.local_groups
                        .insert(scope, (xf, self.group_names.clone()));
                }
                break;
            }
        }
    }

    /// Resolve point-to-point chains in reverse source order after the regular
    /// collection pass has made later shapes and paths available.
    fn collect_points_reverse(&mut self, stmts: &[Stmt], xf: Xf) {
        for stmt in stmts.iter().rev() {
            match stmt {
                Stmt::Point { at, name, .. } => {
                    if let Some(point) = self.silent_point(at, xf) {
                        self.names.insert(name.clone(), Place::Point(point));
                    }
                }
                Stmt::Group { keys, body, .. } if !isolated(keys) => {
                    let inner = self.group_xf(keys, xf);
                    self.collect_points_reverse(body, inner);
                }
                _ => {}
            }
        }
    }

    fn expose_group(&mut self, keys: &[Key], body: &[Stmt]) {
        group_outputs(keys, body, &mut |name| {
            if let Some(place) = self.group_names.get(name) {
                self.names.insert(name.to_owned(), *place);
            }
        });
    }

    fn forget_group_names(&mut self) {
        for name in self.group_names.keys() {
            self.names.remove(name);
        }
    }

    /// Group boxes depend on drawn ink, so measuring them shares the writer's
    /// geometry. The probe sees the names collected so far, and its results
    /// become visible at group boundaries in the next collection round.
    fn probe_group_names(
        &mut self,
        stmts: &[Stmt],
        plan: &GroupProbe,
        xf: Xf,
        font: &Font,
    ) -> BTreeMap<String, Place> {
        let mut names = self.names.clone();
        for name in self.group_names.keys() {
            names.remove(name);
        }
        let mut probe = Compiler {
            host: self.host,
            local_groups: std::mem::take(&mut self.local_groups),
            depth: self.depth,
            repeating: self.repeating,
            names,
            paths: self.paths.clone(),
            ..Compiler::default()
        };
        // A later duplicate can overwrite a group name on an invalid input.
        let end = if self.diags.is_empty() {
            plan.end
        } else {
            stmts.len()
        };
        probe.emit_all(&stmts[..end], xf, font);
        // Missing outputs can still collide with late path anchors. Preserve
        // the complete walk in that case, including on malformed input.
        if end < stmts.len()
            && plan
                .outputs
                .iter()
                .any(|name| !probe.names.contains_key(name))
        {
            probe.emit_all(&stmts[end..], xf, font);
        }
        self.local_groups = probe.local_groups;
        plan.outputs
            .iter()
            .filter_map(|name| probe.names.remove_entry(name))
            .collect()
    }

    pub(in crate::compile) fn collect_pass(
        &mut self,
        stmts: &[Stmt],
        xf: Xf,
        font: &Font,
    ) {
        for stmt in stmts {
            match stmt {
                Stmt::Point { at, name, .. } => {
                    let Some(p) = self.silent_point(at, xf) else {
                        continue;
                    };
                    self.names.insert(name.clone(), Place::Point(p));
                }
                Stmt::Tree {
                    keys, newick, at, ..
                } => {
                    let Some(prefix) = keyed_name(keys) else {
                        continue;
                    };
                    let Some(origin) = self.silent_point(at, xf) else {
                        continue;
                    };
                    let Ok(root) =
                        crate::compile::resolve::tree::root(newick, keys, false)
                    else {
                        continue;
                    };
                    // Emission reports diagnostics once, after forward references settle.
                    let prior = self.diags.len();
                    let view = self.tree_options(keys, xf, stmt.line());
                    self.diags.truncate(prior);
                    let Some(view) = view else {
                        continue;
                    };
                    let nodes = crate::tree::layout(&root, &view.options, font);
                    self.tree_points(prefix, &nodes, xf.tree_at(origin));
                }
                Stmt::Rect { pts, fit, keys, .. } => {
                    let Some(name) = keyed_name(keys) else {
                        continue;
                    };
                    let k = self.box_keys(keys, font, xf);
                    // `shape` is read here as well as in the writer: a border
                    // that is not the box changes the size a name answers with,
                    // so a name read before the writer runs has to know which.
                    let kind = self
                        .ident_in(keys, "shape")
                        .as_deref()
                        .and_then(kind_word)
                        .unwrap_or(ShapeKind::Box);
                    let corners = if kind.is_polygon() {
                        self.poly_corners(pts, *fit, &k, kind, At::collecting(xf))
                    } else {
                        self.rect_corners(pts, *fit, &k, At::collecting(xf))
                    };
                    let Some((pa, pb)) = corners else {
                        continue;
                    };
                    // Two opposite corners hold everything the anchors need: the
                    // middle, and half of each edge as a world vector. Reading
                    // them in local space is what makes a turned group turn the
                    // anchors with the shape.
                    let center = P::new((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0);
                    // The shape's own `rotate` turns the box where it stands,
                    // about the point it was placed at (two loose corners and
                    // `fit` have none: they turn about their middle).
                    let spin = self.num_in(keys, "rotate").unwrap_or(0.0);
                    let gx = spun(xf, self.pivot_of(pts, *fit, xf, center), spin);
                    let half = ((pb.x - pa.x).abs() / 2.0, (pb.y - pa.y).abs() / 2.0);
                    let shape = span_shape(
                        center,
                        half,
                        gx,
                        kind,
                        k.lines,
                        sep(xf, &k),
                        k.border.unwrap_or(0.0),
                    );
                    self.names.insert(name.to_string(), Place::Shape(shape));
                }
                Stmt::Ellipse { pts, fit, keys, .. } => {
                    let Some(name) = keyed_name(keys) else {
                        continue;
                    };
                    let k = self.box_keys(keys, font, xf);
                    // Two opposite corners are a box's way of saying where it
                    // is; an ellipse has no corners to name, and the writer
                    // refuses that form. Nothing to register here then.
                    if !*fit
                        && k.size.is_none()
                        && k.node.is_none()
                        && !k.has_floor()
                        && pts.len() == 2
                    {
                        continue;
                    }
                    let Some((pa, pb)) =
                        self.oval_corners(pts, *fit, &k, At::collecting(xf))
                    else {
                        continue;
                    };
                    let center = P::new((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0);
                    let spin = self.num_in(keys, "rotate").unwrap_or(0.0);
                    let gx = spun(xf, self.pivot_of(pts, *fit, xf, center), spin);
                    let half = ((pb.x - pa.x).abs() / 2.0, (pb.y - pa.y).abs() / 2.0);
                    let shape = span_shape(
                        center,
                        half,
                        gx,
                        ShapeKind::Ellipse,
                        k.lines,
                        sep(xf, &k),
                        0.0,
                    );
                    self.names.insert(name.to_string(), Place::Shape(shape));
                }
                Stmt::Circle {
                    pts,
                    r,
                    through,
                    fit,
                    keys,
                    ..
                } => {
                    let Some(name) = keyed_name(keys) else {
                        continue;
                    };
                    let k = self.box_keys(keys, font, xf);
                    let Some((c, r)) = self.circle_at(
                        pts,
                        *r,
                        through.as_deref(),
                        *fit,
                        &k,
                        At::collecting(xf),
                    ) else {
                        continue;
                    };
                    // A circle has no width and height apart: both vectors are
                    // the radius, so `east` lands on the rim and not on the
                    // corner of a box that contains it. Both are read in local
                    // space and mapped, the same way the corners above are.
                    let shape = span_shape(
                        c,
                        (r, r),
                        xf,
                        ShapeKind::Circle,
                        k.lines,
                        sep(xf, &k),
                        0.0,
                    );
                    self.names.insert(name.to_string(), Place::Shape(shape));
                }
                Stmt::Meet {
                    a, b, take, name, ..
                } => {
                    if let Some(p) = self.meet_at(a, b, *take, At::collecting(xf)) {
                        self.names.insert(name.clone(), Place::Point(p));
                    }
                }
                Stmt::Group { keys, body, .. } => {
                    if !isolated(keys) {
                        self.collect_pass(body, self.group_xf(keys, xf), font);
                    }
                    self.expose_group(keys, body);
                }
                _ => {}
            }
        }
    }

    /// Every stroke that carries `name`: a name is a start, a direction and a
    /// length to walk, which a closed stroke has as much as an open one — the
    /// walk simply comes back to where it began.
    ///
    /// `carry` is the end the previous stroke left, in writing order. Unnamed
    /// strokes have to set it too, or a named `line` opening with `turn` would
    /// be measured from the wrong place; only its registration depends on the
    /// name.
    pub(in crate::compile) fn collect_paths(
        &mut self,
        stmts: &[Stmt],
        xf: Xf,
        carry: &mut Option<Carry>,
    ) {
        for stmt in stmts {
            if let Stmt::Group { keys, body, .. } = stmt {
                // `emit` expands `style` before reading `clip`. Keep the
                // path walk in the same scope when a group gets its clip key
                // from a style.
                let clipped = self.key_in(keys, "clip").is_some()
                    || self.key_in(keys, "step").is_some()
                    || self.key_in(keys, "crossings").is_some();
                if clipped {
                    *carry = None;
                }
                if isolated(keys) {
                    *carry = None;
                } else {
                    self.collect_paths(body, self.group_xf(keys, xf), carry);
                }
                self.expose_group(keys, body);
                if clipped {
                    *carry = None;
                }
                continue;
            }
            match stmt {
                Stmt::Line { .. }
                | Stmt::Curve { .. }
                | Stmt::Spline { .. }
                | Stmt::Bend { .. }
                | Stmt::Parabola { .. }
                | Stmt::Brace { .. }
                | Stmt::Arc { .. } => {}
                // These leave no end but draw nothing either: reading one of
                // them must not cut the chain a `turn` follows.
                Stmt::Point { dot: false, .. }
                | Stmt::Meet { .. }
                | Stmt::Page { .. }
                | Stmt::Layer { .. } => continue,
                // Everything else draws, and draws something closed (a shape,
                // a grid, a tree) or without a direction (text, math).
                _ => {
                    *carry = None;
                    continue;
                }
            }
            let geometry = self
                .stroke_item(stmt, xf, *carry)
                .and_then(|item| geom::resolve(&item));
            *carry = geometry.as_ref().and_then(path_end);
            if let Some(geometry) = geometry
                && let Some((name, keys)) = path_binding(stmt)
            {
                self.paths
                    .insert(name.to_owned(), self.named_path(geometry, keys));
            }
        }
    }
}

#[test]
fn probe_prefix_includes_public_descendants_and_only_exported_ports() {
    let stmts = crate::parse::parse_subset(
        "draw point([0,0],'a');
         draw group() {
             draw group(name='g',ports=['b']) {
                 draw point([1,1],'b');
                 draw group(name='hidden') { draw circle([1,1],2); }
             }
         }
         draw group() { draw circle('g.b',3); }
         draw chart([0,0],[100,100]) | scatter(x=[1,2],y=[1,2]);",
    )
    .unwrap();
    let plan = GroupProbe::new(&stmts);
    assert_eq!(plan.end, 2);
    assert_eq!(plan.outputs, ["g", "g.b"]);
    assert_eq!(group_count(&stmts), plan.outputs.len());
}
