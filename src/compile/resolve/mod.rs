//! Name declaration, forward references and coordinate resolution.

pub(super) mod coords;
pub(super) mod tree;

mod collect;
pub(super) use collect::{group_count, named_region, path_count, place_count};
mod declare;

use crate::ast::{Coord, Diag, Key};
use crate::compile::layout::bounds::bounds_of;
use crate::compile::layout::text::box_shape;
use crate::compile::resolve::coords::{At, Xf};
use crate::compile::style::Keys;
use crate::compile::{Compiler, INK};
use crate::font::Font;
use crate::geom;
use crate::ir::{P, Place};
use crate::shape::Shape;

impl Compiler<'_> {
    /// The transform a `group` adds. Keys that cannot be read yet count as zero
    /// here: this pass only needs a number to place later statements, and the
    /// emit pass reports what is actually wrong.
    pub(in crate::compile) fn group_xf(&self, keys: &[Key], xf: Xf) -> Xf {
        let mut sink = Vec::new();
        // The writer expands a group's `style=` before taking these keys. The
        // prepasses must place forward names in that same frame.
        let mut expanded = Vec::new();
        for name in [
            "at",
            "rotate",
            "scale",
            "sloped",
            "upsidedown",
            "above",
            "below",
        ] {
            if let Some(key) = self.key_in(keys, name, 0) {
                expanded.push(key);
            }
        }
        let mut k = Keys::new(expanded);
        let at = k.coord("at", &mut sink);
        let rotate = k.num("rotate", &mut sink).unwrap_or(0.0);
        let scale = k.num("scale", &mut sink).unwrap_or(1.0);
        if k.flag("sloped", &mut sink)
            && let Some(Coord::OnPath { name, t }) = &at
            && let Some(path) = self.paths.get(name)
            && let Some(hit) = geom::at(&path.geometry, *t)
        {
            let offset = k.num("above", &mut sink).unwrap_or(0.)
                - k.num("below", &mut sink).unwrap_or(0.);
            return sloped_group(
                hit,
                xf,
                scale,
                k.flag("upsidedown", &mut sink),
                offset,
            );
        }
        let origin = at
            .as_ref()
            .and_then(|c| self.silent_local(c, xf))
            .unwrap_or(P::new(0.0, 0.0));
        let inner = Xf::group(origin, rotate, scale);
        inner.then(xf)
    }

    /// What a name in a coordinate stands for: one the file wrote, or the word
    /// the picture keeps for itself.
    ///
    /// `ink` is not in `names`: it moves with every statement, so it is answered
    /// from the compiler's own box instead of being stored where a name the
    /// author wrote lives. `bbox` freezes it — PGF stops counting at the end of
    /// the path that says so (`basiclayer/pgfcorepathusage.code.tex:78`), so from
    /// then on the box is the frame that was written down.
    ///
    /// `None` also during the collect pass, which runs before anything is
    /// drawn: a shape whose corners want the box gets measured by the writer,
    /// and its name — if it carries one — is registered there.
    pub(in crate::compile) fn place_of(&self, name: &str) -> Option<Place> {
        if name == INK {
            return self.frame.or(self.ink).map(|b| Place::Shape(box_shape(b)));
        }
        self.names.get(name).copied()
    }

    /// `group name=panel`: the box the group's ink covers, as one more entry in
    /// the shape table.
    ///
    /// Measured once the body is written, from the items it left behind, and the
    /// box is the page's own: PGF's `local bounding box` collects the canvas
    /// coordinates of a scope (`pgfmoduleshapes.code.tex:1147`) and makes a
    /// `rectangle` of them with an identity transform, so the node is never
    /// turned by the scope's. `panel.north` is therefore the top of the box on
    /// the page even when the group is turned; a direction in the group's own
    /// frame comes from a shape the group drew.
    pub(in crate::compile) fn name_group(
        &mut self,
        name: &str,
        start: usize,
        line: u32,
        font: &Font,
    ) {
        let Some(ink) = bounds_of(&self.items[start..], font) else {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "Nothing in the group has an extent: the bounding box of `{name}` is empty (a `point` without `dot` and a `meet` that draws nothing take no space)"
                ),
            });
            return;
        };
        let shape = box_shape(ink);
        self.names.insert(name.to_string(), Place::Shape(shape));
    }

    /// Registers a shape's name when the collect pass could not.
    ///
    /// A box whose corners read `(ink.…)` is only measurable while it is being
    /// written, so its name reaches the table at the end of its own statement —
    /// the rule `group name=` already follows. A statement *above* it still
    /// cannot see the name, and that is the honest answer: the box did not
    /// exist yet. Everything else was already registered by `collect_pass`, and
    /// this leaves it alone.
    pub(in crate::compile) fn name_late(&mut self, name: Option<&str>, shape: Shape) {
        let Some(name) = name else {
            return;
        };
        if name != INK && !self.names.contains_key(name) {
            self.names.insert(name.to_string(), Place::Shape(shape));
        }
    }

    /// The shape a coordinate names, if it names one rather than a point.
    ///
    /// Returned by value because one of the two answers — `ink` — is built from
    /// the compiler's own box rather than found in the table.
    pub(in crate::compile) fn shape_named(&self, c: &Coord) -> Option<Shape> {
        let Coord::Named(name) = c else {
            return None;
        };
        match self.place_of(name) {
            Some(Place::Shape(shape)) => Some(shape),
            _ => None,
        }
    }

    /// Why a coordinate names nothing.
    ///
    /// A word the picture keeps for itself is a different mistake from a name
    /// the file never wrote: `ink` is there all along, it just has no box yet
    /// when it is the first thing in the file.
    pub(in crate::compile) fn no_place(&self, name: &str) -> String {
        if name == INK {
            format!(
                "`{INK}` is the box up to here: nothing has been drawn before this statement"
            )
        } else {
            format!("No point named `{name}`")
        }
    }

    /// Where a statement that may sit on a path puts its point, and the direction
    /// there when it does sit on one.
    pub(in crate::compile) fn place(
        &mut self,
        c: &Coord,
        xf: Xf,
        line: u32,
    ) -> (P, Option<(f32, f32)>) {
        match c {
            Coord::OnPath { name, t } => match self.on_path(name, *t, line) {
                Some(hit) => (hit.p, Some(hit.tangent)),
                None => (P::new(0.0, 0.0), None),
            },
            _ => (self.point(c, xf, line), None),
        }
    }

    /// Reports, unless this is the collect pass.
    ///
    /// The collect pass runs before the tables are complete, so a miss there is
    /// either next round's job or the writer's error to report — saying it twice
    /// would put the same sentence in the file twice.
    pub(in crate::compile) fn note(&mut self, at: At, msg: String) {
        if !at.quiet {
            self.diags.push(Diag {
                line: at.line,
                col: 1,
                msg,
            });
        }
    }
}

// Both the hit and its tangent already include the parent rotation.
pub(super) fn sloped_group(
    hit: geom::Hit,
    xf: Xf,
    scale: f32,
    keep: bool,
    offset: f32,
) -> Xf {
    let (x, y) = hit.tangent;
    let (x, y) = if !keep && x < 0. { (-x, -y) } else { (x, y) };
    let origin = P::new(hit.p.x - y * offset, hit.p.y + x * offset);
    Xf::group(origin, y.atan2(x).to_degrees(), xf.s.abs() * scale)
}
