use super::grid;
use crate::ast::{Coord, Diag, Stmt, Value};
use crate::compile::Compiler;
use crate::compile::resolve::coords::Xf;
use crate::compile::resolve::{
    group_count, named_region, path_count, place_count, sloped_group,
};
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
        let mut keys = self.keys(keys.to_vec());
        let at = keys.coord("at", &mut self.diags);
        let rotate = keys.num("rotate", &mut self.diags);
        let sloped = keys.flag("sloped", &mut self.diags);
        let keep = keys.flag("upsidedown", &mut self.diags);
        let depth = keys.num("depth", &mut self.diags);
        if depth.is_some() && (self.depth != 1 || !self.clips.is_empty()) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "Group depth requires a top-level group outside page clips".into(),
            });
            return;
        }
        let opacity = keys.num("opacity", &mut self.diags);
        if opacity.is_some_and(|o| !(0.0..=1.0).contains(&o)) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "Group opacity must be in [0, 1]".into(),
            });
            return;
        }
        let floating = keys.flag("floating", &mut self.diags);
        let above = keys.num("above", &mut self.diags);
        let below = keys.num("below", &mut self.diags);
        let step = keys.num("step", &mut self.diags);
        let stop = keys.num("stop", &mut self.diags);
        let fail = |msg: &str| Diag {
            line,
            col: 1,
            msg: msg.into(),
        };
        if (above.is_some() && below.is_some())
            || (!sloped && (above.is_some() || below.is_some() || step.is_some()))
        {
            self.diags.push(fail("Group offsets and spacing require `sloped` and at most one of `above=`, `below=`"));
            return;
        }
        if stop.is_some() && step.is_none() {
            self.diags.push(fail("Group `stop=` requires `step=`"));
            return;
        }
        let offset = above.unwrap_or(0.) - below.unwrap_or(0.);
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
                msg: "`sloped` and `rotate=` cannot both be written".into(),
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
                            msg:
                                "`name=` requires an identifier: the group name is only used to write `anchor('name','east')`"
                                    .into(),
                        });
                None
            }
        };
        let clip = self.clip_key(&mut keys, line);
        self.report_leftovers(&keys);
        if scale.abs() < 1e-6 {
            // The inverse frame is used to pull named places back into
            // the group's coordinates. Near zero, that division loses
            // enough precision to make the place unusable.
            self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "The absolute value of `scale=` cannot be less than 0.000001: too close to zero makes coordinates in the group unstable to map".into(),
                    });
            return;
        }
        let mut extra = Vec::new();
        let named = name.is_some();
        let composed = if sloped {
            let Some(Coord::OnPath { name, t }) = at else {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`sloped` requires `at=on_path('path', t)`".into(),
                });
                return;
            };
            let Some(hit) = self.on_path(&name, t, line) else {
                return;
            };
            if let Some(step) = step {
                if self.repeating
                    || named
                    || place_count(body) + path_count(body) + group_count(body) > 0
                    || named_region(body)
                {
                    self.diags.push(fail(
                        "Repeated groups cannot nest repetitions or declare names",
                    ));
                    return;
                }
                let stop = stop.unwrap_or(1.);
                if step <= 0. || !(0.0..=1.).contains(&t) || !(t..=1.).contains(&stop) {
                    self.diags.push(fail(
                        "Expected positive `step=` and 0 <= start <= stop <= 1",
                    ));
                    return;
                }
                let path = &self.paths[&name].geometry;
                let mut sampler = geom::ForwardPathSampler::new(path);
                let count = (stop - t) * sampler.total / step;
                // Allow for roundoff in decimal start and stop fractions.
                let count = (count + 4. * f32::EPSILON * count).floor();
                if !count.is_finite() || count >= grid::GRID_MAX as f32 {
                    self.diags
                        .push(fail("Group spacing exceeds 2048 placements"));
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
        if self.has_path_anchors
            && !self.repeating
            && step.is_none()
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
        if step.is_some() {
            self.repeating = true;
            for frame in std::iter::once(composed).chain(extra) {
                self.carry = None;
                let before = self.diags.len();
                self.emit_all(body, frame, font);
                if self.diags.len() != before {
                    break;
                }
            }
            self.carry = None;
            self.repeating = false;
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
            let items = self.items.split_off(start);
            let excluded = self
                .floating
                .split_off(&start)
                .into_iter()
                .map(|i| i - start)
                .collect();
            let mut origin = self.active_source.clone();
            if let Some(sources) = self.item_sources.as_mut() {
                origin.as_mut().expect("tracked group").children =
                    sources.split_off(start);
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
}
