//! Dispatch statements and lower them to IR items.

mod chart;
mod grid;
mod groups;
mod lines;
mod math;
mod regions;
mod shapes;
mod text;
mod tree;

use crate::ast::{Coord, Diag, Op, Stmt};
use crate::compile::resolve::coords::Xf;
use crate::compile::style::Ink;
use crate::compile::{Compiler, NamedPath, path_binding};
use crate::font::Font;
use crate::geom;
use crate::ir::{Item, Place};
use std::collections::BTreeMap;

// Moving a sampled point along the drawing axes drops its path tangent.
fn path_requirement(mut at: Option<&Coord>, message: &str) -> String {
    while let Some(Coord::Derived { base, ops }) = at {
        if !ops.iter().all(|op| matches!(op, Op::Offset(..))) {
            break;
        }
        if matches!(base.as_ref(), Coord::OnPath { .. }) {
            return format!(
                "{message}. `offset` returns a position without the path tangent. Use `above` or `below` for a normal offset."
            );
        }
        at = Some(base);
    }
    message.to_owned()
}

impl<'a> Compiler<'a> {
    pub(in crate::compile) fn emit_all(
        &mut self,
        stmts: &[Stmt],
        xf: Xf,
        font: &'a Font,
    ) {
        self.styles.push(BTreeMap::new());
        self.depth += 1;
        for stmt in stmts {
            self.emit(stmt, xf, font);
        }
        self.depth -= 1;
        self.styles.pop();
    }

    fn emit(&mut self, stmt: &Stmt, xf: Xf, font: &'a Font) {
        let previous = self.active_source.clone();
        if self.item_sources.is_some()
            && let Some(tables) = &self.source_tables
        {
            self.active_source = Some(tables.at_line(stmt.line()));
        }
        // A reference to the running box excludes the statement's own items.
        let before = self.ink_before.replace((font, self.items.len()));
        self.emit_stmt(stmt, xf, font);
        self.ink_before = before;
        self.active_source = previous;
    }

    fn emit_stmt(&mut self, stmt: &Stmt, xf: Xf, font: &'a Font) {
        match stmt {
            Stmt::Style { name, keys, .. } => {
                self.styles
                    .last_mut()
                    .expect("scope")
                    .insert(name.clone(), keys.clone());
            }
            Stmt::Layer { n, line, .. } => self.switch_layer(*n, *line),
            Stmt::Bbox { a, b, line } => self.set_frame(a, b, xf, *line, font),
            Stmt::Clip { name, line } => self.place_clip(name, *line),
            Stmt::Trim { left, right, line } => self.cut_frame(*left, *right, *line),
            Stmt::Group { keys, body, .. } => {
                self.emit_group(keys, body, stmt.line(), xf, font)
            }
            Stmt::Point {
                at,
                name,
                dot,
                keys,
                ..
            } => {
                let line = stmt.line();
                let p = self.point(at, xf, line);
                let mut keys = self.keys(keys.clone());
                self.no_shadow(&mut keys, "`point`");
                self.no_fading(&mut keys, "`point`");
                self.no_zigzag(&mut keys, "`point`");
                let written = keys.items.clone();
                let quiet = self.diags.len();
                let style = self.resolve_ink(&mut keys, Ink::Fill);
                // A key that complained about its own value has already said
                // what is wrong with this statement; naming it again here would
                // report the same mistake twice.
                let clean = self.diags.len() == quiet;
                let named = clean && self.only_colour(&written, &keys, "`point`");
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`point`");
                if !*dot && clean {
                    // Without a dot the three inks have nothing to colour: this
                    // statement is TikZ's `\coordinate`, a name for a place.
                    self.no_dot_ink(&written, &keys, "`point`");
                }
                if *dot && !named && style.fill.is_none() && style.stroke.is_none() {
                    // `dot` asks for ink and the two keys that could give it
                    // were both said to be nothing: the author wrote a mark and
                    // the picture would have none.
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg:
                            "`point` asked for `dot` but this statement has no ink: `stroke('none')` / `fill('none')` remove that dot"
                                .into(),
                    });
                }
                self.names.insert(name.clone(), Place::Point(p));
                if *dot {
                    // A dot marks a place, not a direction, so nothing can be
                    // walked on from it.
                    self.carry = None;
                    self.push(Item::Point {
                        pos: p,
                        name: name.clone(),
                        dot: true,
                        style,
                    });
                }
            }
            _ => self.emit_shape(stmt, xf, font),
        }
    }
}
impl<'a> Compiler<'a> {
    /// Draws one statement: the frame, then one arm per kind.
    fn emit_shape(&mut self, stmt: &Stmt, xf: Xf, font: &'a Font) {
        // A `line` or a `curve` reads the end the statement before it left, so
        // its pair is not cleared until after its points are read — and an `arc`
        // written without `center=` reads it too, since that is where it starts.
        // Everything else either hands on its own end or cuts the chain; a
        // statement that draws nothing leaves the pair alone.
        let reads_it = matches!(stmt, Stmt::Line { .. } | Stmt::Curve { .. })
            || matches!(stmt, Stmt::Arc { center: None, .. });
        if !reads_it && !matches!(stmt, Stmt::Meet { .. } | Stmt::Spacing { .. }) {
            self.carry = None;
        }
        // Runtime names such as ink are available now. Register the same raw
        // geometry as collection, before push applies teeth or arrow cuts.
        let pending_path = path_binding(stmt)
            .filter(|(name, _)| !self.paths.contains_key(*name))
            .and_then(|(name, keys)| {
                let fillrule = if self.ident_in(keys, "fillrule", 0).as_deref()
                    == Some("evenodd")
                {
                    crate::ir::FillRule::EvenOdd
                } else {
                    crate::ir::FillRule::NonZero
                };
                self.stroke_item(stmt, xf, self.carry)
                    .and_then(|item| geom::resolve(&item))
                    .map(|geometry| (name.to_string(), NamedPath { geometry, fillrule }))
            });
        match stmt {
            Stmt::Line { .. } => self.emit_line(stmt, xf, font),
            Stmt::Curve { .. } => self.emit_curve(stmt, xf, font),
            Stmt::Spline { .. } => self.emit_spline(stmt, xf, font),
            Stmt::Bend { .. } => self.emit_bend(stmt, xf, font),
            Stmt::Parabola { .. } => self.emit_parabola(stmt, xf, font),
            Stmt::Brace { .. } => self.emit_brace(stmt, xf, font),
            Stmt::Arc { .. } => self.emit_arc(stmt, xf, font),
            Stmt::Wedge { .. } => self.emit_wedge(stmt, xf, font),
            Stmt::Rect { .. } => self.emit_rect(stmt, xf, font),
            Stmt::Ellipse { .. } => self.emit_ellipse(stmt, xf, font),
            Stmt::Chart { .. } => self.emit_chart(stmt, xf, font),
            Stmt::Grid { .. } => self.emit_grid(stmt, xf, font),
            Stmt::Circle { .. } => self.emit_circle(stmt, xf, font),
            Stmt::Text { .. } => self.emit_text(stmt, xf, font),
            Stmt::Math { .. } => self.emit_math(stmt, xf, font),
            Stmt::Row { .. } => self.emit_row(stmt, xf, font),
            Stmt::Tree { .. } => self.emit_tree(stmt, xf, font),
            Stmt::Meet { .. } => self.emit_meet(stmt, xf, font),
            Stmt::Boolean{..}|Stmt::SvgPath { .. } | Stmt::Paths { .. } => self.emit_paths(stmt, xf, font),
            Stmt::Group { .. }
            | Stmt::Point { .. }
            | Stmt::Style { .. }
            | Stmt::Layer { .. }
            // `spacing` was read while parsing, where the coordinates that obey
            // it are written; nothing is left for the drawing.
            | Stmt::Spacing { .. }
            // `bbox`, `trim` and `clip` change the frame or the window, neither
            // of which is an item of its own: `bbox` and `trim` were read in
            // `emit`, and a `clip` folds the items after it once the last
            // statement is in.
            | Stmt::Bbox { .. }
            | Stmt::Trim { .. }
            | Stmt::Clip { .. } => {}
        }
        if let Some((name, path)) = pending_path {
            self.paths.insert(name, path);
        }
    }
}
