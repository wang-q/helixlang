mod panels;

use super::grid;
use crate::ast::{Coord, Diag, Stmt, Value};
use crate::compile::Compiler;
use crate::compile::resolve::coords::{At, Xf};
use crate::compile::resolve::{
    group_count, isolated, named_region, path_count, place_count, ports, sloped_group,
};
use crate::compile::style::KeyExt;
use crate::font::Font;
use crate::geom;
use crate::ir::P;

impl<'a> Compiler<'a> {
    pub(super) fn emit_group(
        &mut self,
        keys: &[crate::ast::Key],
        body: &[Stmt],
        line: u32,
        xf: Xf,
        font: &'a Font,
    ) {
        let local = isolated(keys);
        let declarations = keys;
        let mut keys = self.keys(keys.to_vec());
        let private = keys.take("ports").is_some();
        // Omitted distances were resolved before name collection.
        keys.take("spacing");
        let at = keys.coord("at", &mut self.diags);
        let rotate = keys.num("rotate", &mut self.diags);
        let sloped = keys.flag("sloped", &mut self.diags);
        let keep = keys.flag("upsidedown", &mut self.diags);
        let depth = keys.num("depth", &mut self.diags);
        if depth.is_some() && self.depth != 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "Group depth requires a top-level group".into(),
            });
            return;
        }
        let opacity = keys.num("opacity", &mut self.diags);
        let floating = keys.flag("floating", &mut self.diags);
        let offset = keys.num("offset", &mut self.diags);
        let step = keys.num("step", &mut self.diags);
        let stop = keys.num("stop", &mut self.diags);
        let fail = |msg: &str| Diag {
            line,
            col: 1,
            msg: msg.into(),
        };
        let crossings = keys.take("crossings");
        let repeated = step.is_some() || crossings.is_some();
        if crossings.is_some() && (at.is_some() || sloped || step.is_some()) {
            self.diags.push(fail(
                "`crossings` cannot be combined with `at`, `sloped` or `step`",
            ));
            return;
        }
        let grid = if let Some(columns) = keys.take("columns") {
            if body.is_empty() {
                self.diags
                    .push(fail("A group with `columns` cannot be empty"));
                return;
            }
            if repeated {
                self.diags.push(fail(
                    "Group `columns` cannot be combined with `step` or `crossings`",
                ));
                return;
            }
            let Some(Value::Num(n)) = columns.value else {
                unreachable!("validated columns")
            };
            let mut pair = |name| {
                let (key, vertical) = keys.with_number(name, &mut self.diags)?;
                let x = key.nonnegative(&mut self.diags)?;
                Some((x, vertical.unwrap_or(x)))
            };
            let grid = panels::Grid {
                columns: n as usize,
                gap: pair("gap").unwrap_or_default(),
                min_step: pair("min_step"),
            };
            Some(grid)
        } else {
            None
        };
        if !sloped && (offset.is_some() || step.is_some()) {
            self.diags.push(fail(
                "A numeric `offset` and `step` on a group require `sloped`",
            ));
            return;
        }
        if stop.is_some() && step.is_none() {
            self.diags.push(fail("Group `stop` requires `step`"));
            return;
        }
        let offset = offset.unwrap_or(0.);
        if keep && !sloped {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`upsidedown` requires `sloped`".into(),
            });
        }
        if sloped && rotate.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`sloped` and `rotate` cannot both be written".into(),
            });
        }
        let scale = keys.num("scale", &mut self.diags).unwrap_or(1.0);
        let name = match keys.take("name").map(|k| (k.value, k.line, k.col)) {
            None => None,
            Some((Some(Value::Ident(word)), _, _)) => Some(word),
            Some((_, at_line, col)) => {
                self.diags.push(Diag {
                    line: at_line,
                    col,
                    msg: "`name` requires nonempty text for the group".into(),
                });
                None
            }
        };
        if local && name.is_none() && ports(declarations).next().is_some() {
            self.diags
                .push(fail("A group with nonempty `ports` requires a `name`"));
            return;
        }
        let clip = self.clip_key(&mut keys, line);
        self.report_leftovers(&keys);
        if scale.abs() < 1e-6 {
            // The inverse frame is used to pull named places back into
            // the group's coordinates. Near zero, that division loses
            // enough precision to make the place unusable.
            self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "The absolute value of `scale` cannot be less than 0.000001: too close to zero makes coordinates in the group unstable to map".into(),
                    });
            return;
        }
        let mut extra = Vec::new();
        let named = name.is_some();
        if repeated
            && (self.repeating
                || named
                || (!local
                    && (place_count(body) + path_count(body) + group_count(body) > 0
                        || named_region(body))))
        {
            self.diags.push(fail(
                "Repeated groups cannot nest repetitions or declare names",
            ));
            return;
        }
        let composed = if let Some(key) = crossings {
            let Some(Value::Args(a, b)) = key.value else {
                unreachable!("validated crossings")
            };
            let (Value::Ident(a), Value::Ident(b)) = (*a, *b) else {
                unreachable!("validated names")
            };
            let Some((hits, _)) = self.ordered_crossings(&a, &b, At::writing(xf, line))
            else {
                return;
            };
            if hits.len() > grid::GRID_MAX as usize {
                self.diags
                    .push(fail("Group `crossings` exceeds 2048 placements"));
                return;
            }
            let mut frames = hits.into_iter().map(|point| {
                let mut frame =
                    Xf::group(P::new(0., 0.), rotate.unwrap_or(0.), scale).then(xf);
                frame.tx = point.x;
                frame.ty = point.y;
                frame
            });
            let first = frames.next().expect("nonempty crossings");
            extra.extend(frames);
            first
        } else if sloped {
            let Some(Coord::OnPath { name, t }) = at else {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: super::path_requirement(
                        at.as_ref(),
                        "`sloped` requires `at=on_path('path', t)`",
                    ),
                });
                return;
            };
            let Some(hit) = self.on_path(&name, t, line) else {
                return;
            };
            if let Some(step) = step {
                let stop = stop.unwrap_or(1.);
                if step <= 0. || !(0.0..=1.).contains(&t) || !(t..=1.).contains(&stop) {
                    self.diags.push(fail(
                        "Expected positive `step` and 0 <= start <= stop <= 1",
                    ));
                    return;
                }
                let path = &self.paths[&name].geometry;
                let sampler = geom::PathSampler::new(path);
                let count = (stop - t) * sampler.total / step;
                // Allow for roundoff in decimal start and stop fractions.
                let count = (count + 4. * f32::EPSILON * count).floor();
                if !count.is_finite() || count >= grid::GRID_MAX as f32 {
                    self.diags
                        .push(fail("Group `step` exceeds 2048 placements"));
                    return;
                }
                for i in 1..=count as usize {
                    let pos = (t + i as f32 * (step / sampler.total)).min(stop);
                    let Some(sample) = sampler.at_fraction(pos) else {
                        self.diags.push(fail("Cannot sample the group path"));
                        return;
                    };
                    extra.push(sloped_group(sample, xf, scale, keep, offset));
                }
            }
            sloped_group(hit, xf, scale, keep, offset)
        } else {
            let origin = at.map_or(P::new(0.0, 0.0), |c| self.local_point(&c, xf, line));
            Xf::group(origin, rotate.unwrap_or(0.), scale).then(xf)
        };
        if composed.s == 0.0 {
            self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "The combined scale of `group` underflows to zero, so coordinates in the group cannot be mapped".into(),
                    });
            return;
        }
        if !composed.is_finite() || extra.iter().any(|frame| !frame.is_finite()) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg:
                    "The combined transform of `group` exceeds the finite numeric range"
                        .into(),
            });
            return;
        }
        // Anchors become visible during emission, after the initial name pass.
        if !local
            && self.has_path_anchors
            && !self.repeating
            && !repeated
            && place_count(body) + path_count(body) > 0
        {
            self.collect_pass(body, composed, font);
            self.collect_paths(body, composed, &mut self.carry.clone());
            self.collect_pass(body, composed, font);
        }
        let start = self.items.len();
        let clipped = clip.is_some();
        if let Some(region) = clip {
            self.clips.push((start, region, self.active_source.clone()));
            // What the region hides cannot be walked to: the end of a
            // path inside it may be outside the hole.
            self.carry = None;
        }
        if repeated {
            self.repeating = true;
            for frame in std::iter::once(composed).chain(extra) {
                self.carry = None;
                let before = self.diags.len();
                if local {
                    let child = self.local_body(body, frame, font);
                    self.append_body(child);
                } else {
                    self.emit_all(body, frame, font);
                }
                if self.diags.len() != before {
                    break;
                }
            }
            self.carry = None;
            self.repeating = false;
        } else if local {
            let positions = if let Some(grid) = grid {
                self.emit_panels(body, grid, composed, font)
            } else {
                let mut child = self.local_body(body, composed, font);
                let names = std::mem::take(&mut child.names);
                self.append_body(child);
                names
            };
            if !private {
                self.names.extend(positions);
            } else if let Some(name) = &name {
                for port in ports(declarations) {
                    if let Some(place) = positions.get(port) {
                        self.names.insert(format!("{name}.{port}"), *place);
                    } else {
                        self.diags.push(fail(&format!(
                            "Group `{name}` has no position named `{port}` to export in `ports`"
                        )));
                    }
                }
            }
        } else {
            self.emit_all(body, composed, font);
        }
        if clipped {
            let (_, region, source) = self.clips.pop().expect("active group clip");
            self.fold_clip(start, region, source);
            self.carry = None;
        }
        if let Some(name) = name {
            self.name_group(&name, start, line, font);
        }
        if let Some(opacity) = opacity {
            self.fold_opacity(start, opacity);
        }
        if let Some(d) = depth {
            for i in start..self.items.len() {
                self.depths.insert(i, if d == 0. { 0. } else { d });
            }
        }
        if floating {
            self.floating.extend(start..self.items.len());
        }
        if clipped || opacity.is_some() || floating {
            // The group's items were folded or excluded after a possible
            // lookup inside the group, even if the item count stayed the same.
            self.ink_cache.take();
        }
    }

    pub(super) fn fold_opacity(&mut self, start: usize, opacity: f32) {
        let items = self.items.split_off(start);
        let excluded = self
            .floating
            .split_off(&start)
            .into_iter()
            .map(|i| i - start)
            .collect();
        let mut origin = self.active_source.clone();
        if let Some(sources) = self.item_sources.as_mut() {
            origin.as_mut().expect("tracked group").children = sources.split_off(start);
        }
        self.push_item_with_source(
            crate::Item::Opacity {
                opacity,
                items,
                excluded,
            },
            origin,
        );
    }

    /// A private body inherits the host and budgets, but has its own
    /// positions, paths, regions, current ink and previous stroke.
    fn local_body(&mut self, body: &[Stmt], xf: Xf, font: &'a Font) -> Self {
        let mut child = Compiler {
            host: self.host,
            local_groups: std::mem::take(&mut self.local_groups),
            source_tables: self.source_tables,
            item_sources: self.item_sources.as_ref().map(|_| Vec::new()),
            depth: self.depth,
            repeating: self.repeating,
            usage: std::mem::take(&mut self.usage),
            ..Self::default()
        };
        child.declare(body);
        child.collect(body, xf, font);
        child.emit_all(body, xf, font);
        self.local_groups = std::mem::take(&mut child.local_groups);
        self.usage = std::mem::take(&mut child.usage);
        self.diags.append(&mut child.diags);
        child
    }

    fn append_body(&mut self, child: Self) {
        self.label_overlaps.extend(child.label_overlaps);
        let start = self.items.len();
        self.floating
            .extend(child.floating.into_iter().map(|i| start + i));
        self.items.extend(child.items);
        if let Some(origins) = &mut self.item_sources {
            origins.extend(child.item_sources.expect("tracked local body"));
        }
        self.carry = None;
    }
}

#[test]
fn nested_private_bodies_charge_once_and_probes_leave_the_budget_alone() {
    let stmts = crate::parse::parse_subset(
        r#"draw point([0,0],'origin');
        draw group(name='outer',ports=['b']) {
            draw point([10,20],'b');
            draw group(name='inner',ports=['c']) {
                draw point([1,0],'c');
                draw line([0,0],[100,0],mark=mark('Circle',at=0.5));
            }
        }
        draw group(name='other',ports=['b']) {
            draw point([0,0],'b');
            draw line([0,0],[50,0],mark=mark('Circle',at=0.5));
        }"#,
    )
    .unwrap();
    let mut compiler = Compiler::default();
    let font = Font::builtin();
    compiler.usage.placed_marks = 7;
    compiler.declare(&stmts);
    compiler.collect(&stmts, Xf::IDENTITY, font);
    assert_eq!(compiler.usage.placed_marks, 7);
    assert!(compiler.group_names.contains_key("outer.b"));
    compiler.emit_all(&stmts, Xf::IDENTITY, font);
    assert!(compiler.diags.is_empty(), "{:?}", compiler.diags);
    assert_eq!(compiler.usage.placed_marks, 9);
    assert!(compiler.names.contains_key("other.b"));
    assert!(!compiler.names.contains_key("inner.c"));
}
