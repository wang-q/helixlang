//! The drawing arms of `emit_shape`, one per statement kind.

use super::bounds::{draws_one_path, subpaths_of};
use super::content::{
    Measure, MeasuredRun, anchor_span, half_ex, measure_run, turned_text,
};
use super::coords::{
    At, Corners, Reach, Xf, arc_center, bend_curve, bend_on, half_way, legs_said, spun,
};
use super::decorate::mapped;
use super::marks::MarkLook;
use super::style::{Ink, Keys};
use super::text::{BoxKeys, Patch, node_in, outer_sep, sep, span_shape, word_lines};
use super::{
    Compiler, NamedPath, carry_of, keyed_name, kind_word, line_gap, path_binding,
    shape_word,
};
use crate::ast::{Coord, Diag, Leg, Stmt, Value};
use crate::font::{Face, Font};
use crate::ir::{Anchor, Arrow, Heads, Item, MathStyle, P, Rgba, Style, TipMode};
use crate::shape::{ShapeKind, poly};
use crate::{geom, math, palette, runs};

/// `shape=`: which border a `rect` draws inside its box.
///
/// The box is the shape's bounding box in every case but the trapezium: a
/// diamond's four vertices are the middle of its four sides, a triangle's are
/// the middle of the top side and the two lower corners, a dart's are the middle
/// of the east side, the two west corners and a notch between them, a trapezium's
/// top edge is the box's width and its bottom hangs wider. TikZ's `diamond`,
/// `isosceles triangle`, `dart` and `trapezium` are node shapes whose **size**
/// is built from the words and an angle (`pgflibraryshapes.geometric.code.tex:234`,
/// `:1992`, `:3006`, `:947`); a box here is something the author writes, so the
/// same four borders are one word each and the angles follow from the box
/// (`docs/DESIGN.md`). `shape aspect` and `shape border uses incircle` change
/// that size in TikZ, so here they are written into `size=`.
pub(super) fn shape_of(keys: &mut Keys, diags: &mut Vec<Diag>) -> Option<ShapeKind> {
    let Some(k) = keys.take("shape") else {
        return Some(ShapeKind::Box);
    };
    let word = match k.value {
        Some(Value::Ident(ref s)) => s.as_str(),
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`shape=` requires one word: `box`, `diamond`, `triangle`, `dart`, or `trapezium`"
                    .to_string(),
            });
            return None;
        }
    };
    match kind_word(word) {
        Some(kind) => Some(kind),
        None => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "`shape=` accepts `box`, `diamond`, `triangle`, `dart`, or `trapezium`; `{word}` is not one of them"
                ),
            });
            None
        }
    }
}

/// The ink a polygon draws: the border itself, at the size written.
///
/// `gx` carries the statement's own space to the page, `half` is half the
/// written box — not the [`Shape`]'s, which `outersep=` has already pushed out —
/// and `tilt` is `borderrotate=`: the border turns about the middle, in the
/// statement's frame, so a `group` turns it further.
pub(super) fn poly_ink(
    kind: ShapeKind,
    center: P,
    half: (f32, f32),
    gx: Xf,
    tilt: f32,
    style: Style,
) -> Item {
    let (pts, n) = poly(kind, half, tilt);
    let pts = pts[..n]
        .iter()
        .map(|&(sx, sy)| {
            gx.apply(P::new(center.x + sx * half.0, center.y + sy * half.1))
        })
        .collect();
    Item::Line {
        pts,
        closed: true,
        style,
    }
}

impl Compiler<'_> {
    pub(super) fn scaled_radius(
        &mut self,
        radius: f32,
        xf: Xf,
        line: u32,
        shape: &str,
    ) -> Option<f32> {
        let radius = radius * xf.s.abs();
        if !radius.is_finite() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "The scaled radius of `{shape}` exceeds the finite numeric range"
                ),
            });
            None
        } else {
            Some(radius)
        }
    }

    /// Draws one statement: the frame, then one arm per kind.
    pub(super) fn emit_shape(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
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

    pub(super) fn emit_line(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Line {
            pts,
            steps,
            closed,
            keys,
            ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let written = pts;
        let (pts, opened) = self.run(written, xf, line);
        // The turn has been read; from here on this statement is the
        // one that must hand on an end, or leave none.
        self.carry = None;
        // An opening `turn` makes the previous end the first vertex and
        // its step the second: both lists grow at the front, or the
        // points and the legs stop lining up.
        let mut grown = Vec::new();
        let written = if opened {
            grown.push(Coord::Abs(0.0, 0.0));
            grown.extend_from_slice(written);
            grown.as_slice()
        } else {
            written
        };
        let mut grown_steps = Vec::new();
        let steps = if opened {
            grown_steps.push(Leg::Line);
            grown_steps.extend_from_slice(steps);
            grown_steps.as_slice()
        } else {
            steps
        };
        let mut keys = self.keys(keys.clone());
        let borders = ["startborder", "endborder"].map(|n| keys.take(n));
        if (*closed || steps.iter().any(|s| matches!(s, Leg::Sin | Leg::Cos)))
            && borders.iter().any(Option::is_some)
        {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "Custom borders require an open polyline with straight legs".into(),
            });
            return;
        }
        let pts = match self.trim_ends(&pts, written, steps, borders) {
            Ok(pts) => pts,
            Err(d) => {
                self.diags.push(d);
                return;
            }
        };
        // The name was read in the collect pass; take it so it is not
        // reported as a key this statement cannot use.
        let _ = keys.take("name");
        let decoration = keys.take("decorate");
        let marks = self.read_marks(&mut keys);
        let wave = keys.pair("wave", &mut self.diags);
        if wave.is_some() && decoration.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`decorate=` cannot be combined with `wave=`".into(),
            });
            return;
        }
        let mut corner = self.corner(&mut keys);
        if opened && corner.asked() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`corner=` assigns one number to each written vertex: this statement begins with `turn`, and the incoming segment has no written vertex to count"
                    .to_string(),
            });
            corner = Corners::All(0.0);
        }
        let mut style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        if wave.is_some() {
            // The sampled snake still meets the chord tangentially at each end.
            // Keep ordinary heads on that tangent when shortening its tiny end samples.
            for end in [Arrow::Start, Arrow::End] {
                let on = match end {
                    Arrow::Start => matches!(style.arrow, Arrow::Start | Arrow::Both),
                    Arrow::End => matches!(style.arrow, Arrow::End | Arrow::Both),
                    _ => false,
                };
                let (tips, n) = style.heads.list(end, style.width);
                if on
                    && tips[..n]
                        .iter()
                        .all(|tip| matches!(tip.mode, TipMode::Quick))
                {
                    match end {
                        Arrow::Start => style.heads.quick_start = true,
                        Arrow::End => style.heads.quick_end = true,
                        _ => unreachable!(),
                    }
                }
            }
        }
        let stepped = steps.iter().any(|step| *step != Leg::Line);
        // Both of these rebuild the path out of straight pieces they
        // count themselves, so a step that was told how to walk is not
        // theirs to walk.
        if stepped {
            let legs = legs_said(steps);
            if wave.is_some() {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`wave=` and {legs} cannot be in the same `line`: `wave=` follows the straight chord between two points, and this segment already bends"
                    ),
                });
            }
            if corner.asked() {
                let why = if steps.iter().any(|s| matches!(s, Leg::Sin | Leg::Cos)) {
                    "Rounded corners round the angle between two straight edges; a `sin` / `cos` segment has no such angle"
                } else {
                    "`corner=` assigns one number to each written vertex; the bend of `-|` / `|-` is not one of the coordinates"
                };
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`corner=` and {legs} cannot be in the same `line`: {why}"
                    ),
                });
            }
        }
        let pts = match wave {
            Some((amp, len)) if !stepped => {
                self.waved(pts, amp, len, *closed, &corner, line)
            }
            _ => pts,
        };
        let item = if stepped {
            self.curved(pts, steps, *closed, style)
        } else {
            self.stroked(pts, *closed, corner, style, line)
        };
        if *closed {
            self.no_ends(&style, line, "A closed `line`");
        }
        self.carry = carry_of(&item);
        self.push_open_path_marked(item, line, marks, decoration);
    }

    pub(super) fn emit_curve(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Curve { pts, keys, .. } = stmt else {
            unreachable!()
        };
        let line = stmt.line();
        let p = self.curve_points(pts, xf, line);
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
        let decoration = keys.take("decorate");
        let marks = self.read_marks(&mut keys);
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        let borders = ["startborder", "endborder"].map(|n| keys.take(n));
        self.report_leftovers(&keys);
        let item = match self.curve_item(pts, &p, style, borders) {
            Ok(item) => item,
            Err(diag) => {
                self.diags.push(diag);
                return;
            }
        };
        self.carry = carry_of(&item);
        self.push_open_path_marked(item, line, marks, decoration);
    }

    pub(super) fn emit_spline(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Spline {
            pts, keys, closed, ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let Some(points) = self.spline_points(pts, xf, *closed, line) else {
            return;
        };
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
        let decoration = keys.take("decorate");
        let marks = self.read_marks(&mut keys);
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        let borders = ["startborder", "endborder"].map(|n| keys.take(n));
        self.report_leftovers(&keys);
        let item = match self.spline_item(pts, &points, *closed, style, borders) {
            Ok(item) => item,
            Err(diag) => {
                self.diags.push(diag);
                return;
            }
        };
        if *closed {
            self.no_ends(&style, line, "A closed `spline`");
        }
        self.carry = carry_of(&item);
        self.push_open_path_marked(item, line, marks, decoration);
    }

    pub(super) fn emit_bend(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Bend {
            from,
            to,
            out_deg,
            in_deg,
            loose_out,
            loose_in,
            min_dist,
            keys,
            ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let a = self.point(from, xf, line);
        let b = self.follow(to, xf, a, line);
        let shape_a = self.shape_named(from);
        let shape_b = self.shape_named(to);
        // Two ends on one spot with the same angle at both: the two
        // border points are one point, so there is neither a chord nor
        // a loop to draw. A loop leaves by one direction and comes back
        // by another.
        if a == b && *out_deg == *in_deg {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`bend` with both ends at the same point requires `out=` and `in=` to be two different angles: one leaves, one returns"
                    .to_string(),
            });
            return;
        }
        let (p0, c1, c2, p3) = bend_curve(
            a,
            b,
            shape_a.as_ref(),
            shape_b.as_ref(),
            *out_deg,
            *in_deg,
            Reach {
                near: *loose_out,
                far: *loose_in,
                min: *min_dist,
            },
        );
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
        let decoration = keys.take("decorate");
        let marks = self.read_marks(&mut keys);
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        let item = Item::Curve {
            p0,
            c1,
            c2,
            p3,
            style,
        };
        self.carry = carry_of(&item);
        self.push_open_path_marked(item, line, marks, decoration);
    }

    pub(super) fn emit_parabola(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Parabola {
            from,
            to,
            apex,
            at,
            height,
            keys,
            ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let a = self.point(from, xf, line);
        let b = self.follow(to, xf, a, line);
        // The bend is a point of its own, or a place on the chord
        // lifted by `height` in the statement's own frame: a group's
        // turn lifts it the same way `++` lifts a step.
        let apex = match apex {
            Some(c) => self.point(c, xf, line),
            None => bend_on(a, b, *at, *height, xf.vector(P::new(0.0, 1.0))),
        };
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
        let decoration = keys.take("decorate");
        let marks = self.read_marks(&mut keys);
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        // The two ends keep their tangent when a shape's border pulls
        // them in: the control point beside each is the direction the
        // curve leaves it by.
        let a = self.border_of(from, a, half_way(a, apex));
        let b = self.border_of(to, b, half_way(b, apex));
        let (start, segs) = geom::parabola(a, b, apex);
        let item = Item::path(start, segs, false, style);
        self.carry = carry_of(&item);
        self.push_open_path_marked(item, line, marks, decoration);
    }

    pub(super) fn emit_brace(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Brace {
            from,
            to,
            amp,
            aspect,
            mirror,
            keys,
            ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let a = self.point(from, xf, line);
        let b = self.follow(to, xf, a, line);
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        let (start, segs) = geom::brace(a, b, *amp, *aspect, *mirror);
        let item = Item::path(start, segs, false, style);
        self.carry = carry_of(&item);
        self.push_open_path(item, line);
    }

    pub(super) fn emit_arc(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Arc {
            center,
            r,
            from,
            to,
            keys,
            ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let start = from + xf.radial_degrees();
        let Some(radius) = self.scaled_radius(*r, xf, line, "arc") else {
            return;
        };
        let c = match center {
            Some(c) => self.point(c, xf, line),
            None => match self.carry {
                Some(carry) => arc_center(carry.end, radius, start),
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "An `arc` without `center=` starts at the end of the previous stroke, but no previous stroke is available: write it after a path that leaves an endpoint (`line`, `curve`, `spline`, `bend`, `parabola`, `brace`, `arc`), or write `center=`"
                            .into(),
                    });
                    return;
                }
            },
        };
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
        let decoration = keys.take("decorate");
        let marks = self.read_marks(&mut keys);
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        let Some(span) = self.arc_span(*from, *to, line) else {
            return;
        };
        if style.fill.is_some() && !matches!(style.arrow, Arrow::No) {
            // Filling closes the two ends with the chord, and a closed
            // shape has no ends to aim an arrow at (the same line as
            // "a closed shape cannot take an arrow", §3.1).
            self.diags.push(Diag {
                line,
                col: 1,
                msg:
                    "`arc` cannot write both `fill` and `arrow`: a fill closes with the chord and leaves no endpoints; keep the stroke only for an arrow, or write a separate `wedge` for a sector"
                        .into(),
            });
            return;
        }
        let from = start;
        let item = Item::Arc {
            center: c,
            r: radius,
            from,
            to: from + span,
            style,
        };
        self.carry = carry_of(&item);
        self.push_open_path_marked(item, line, marks, decoration);
    }

    pub(super) fn emit_wedge(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            keys,
            ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let c = self.point(center, xf, line);
        let mut keys = self.keys(keys.clone());
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        self.no_ends(&style, line, "`wedge`");
        if (to - from).abs() > 360.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg:
                    "A single `wedge` draws less than a full turn; split it into several"
                        .into(),
            });
            return;
        }
        // A wedge that closes on itself is a ring, and one arc cannot
        // draw it: two half-turns can. Say so instead of emitting a
        // degenerate path the browser silently drops. The span keeps
        // its sign, as an `arc`'s does: `to` below `from` is the turn
        // the other way round, not the long way round.
        let span = to - from;
        if !(0.5..=359.5).contains(&span.abs()) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`wedge` needs a positive span: 0.5° ≤ |to − from| ≤ 359.5°. Combine two pieces for a full turn"
                    .into(),
            });
            return;
        }
        let from = from + xf.radial_degrees();
        let Some(inner) = self.scaled_radius(*inner, xf, line, "wedge") else {
            return;
        };
        let Some(outer) = self.scaled_radius(*outer, xf, line, "wedge") else {
            return;
        };
        self.push(Item::Wedge {
            center: c,
            inner,
            outer,
            from,
            to: from + span,
            style,
        });
    }

    pub(super) fn emit_rect(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Rect { pts, fit, keys, .. } = stmt else {
            unreachable!()
        };
        let line = stmt.line();
        let node = node_in(keys, font, &mut self.diags);
        // Claimed again at the end of the statement, for the one case
        // the collect pass cannot measure (`name_late`).
        let late = keyed_name(keys);
        let mut keys = self.keys(keys.clone());
        // The name was read in the collect pass, as a shape: it keeps
        // its fifteen common anchors and nothing else. Taking the key here keeps
        // it from being reported as one this statement cannot use.
        let _ = keys.take("name");
        // `split` is a circle's word: a box cut in two is TikZ's
        // `rectangle split`, which stacks parts of their own heights
        // (`docs/DESIGN.md`), not a chord across the middle.
        if let Some(k) = keys.take("split") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`split` is only for `circle`: splitting a box in two is TikZ's `rectangle split`, which is not supported here"
                    .into(),
            });
            return;
        }
        // `fit` is a flag of the statement, not of a style: what a box
        // wraps is a fact about that line of the file.
        if keys.flag("fit", &mut self.diags) && !*fit {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`fit` cannot be used inside `style=`: what a statement surrounds must be written on that statement"
                    .into(),
            });
        }
        if node.is_some() && (xf.s - 1.0).abs() > 1e-6 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "A text-sized shape cannot be inside `scale=`: the box scales with coordinates while the text does not; either write an explicit `size=` or make the text a separate `text`"
                    .into(),
            });
            return;
        }
        // The label's own keys were read by `node_in`, from the
        // statement as written; taking them here keeps the shape from
        // reporting them as keys it cannot use. `min=` is not one of
        // them: `node_in` never looks at it, and it is read two lines
        // down into the box — taking it here would read `None` and
        // leave the floor silently unapplied.
        //
        // The face, size, cut and colour are read again because the
        // labels hung on this shape are set from them
        // (`push_marks`), and `node_in` keeps them to itself.
        let mut look = MarkLook {
            size: keys.size("font", &mut self.diags).unwrap_or(12.0),
            face: keys.face(&mut self.diags),
            cut: keys.cut(&mut self.diags),
            color: if node.is_some() {
                keys.color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or_else(palette::text)
            } else {
                keys.ink_color("color", palette::text(), &mut self.diags)
            },
            label_gap: 0.0,
            pin_gap: 0.0,
        };
        look.label_gap = keys.num("labeldistance", &mut self.diags).unwrap_or(0.0);
        look.pin_gap = keys
            .num("pindistance", &mut self.diags)
            .unwrap_or_else(|| look.default_pin_gap(font));
        let marks = keys.marks(&["label", "labelmath", "pin", "pinmath"]);
        for name in [
            "text",
            "math",
            "font",
            "inset",
            "cut",
            "face",
            "align",
            "textwidth",
            "textheight",
            "textdepth",
            "color",
            "lower",
            "lowermath",
            "lowerfont",
            "lowercut",
            "lowerface",
            "lowercolor",
        ] {
            let _ = keys.take(name);
        }
        let k = BoxKeys {
            size: keys.pair("size", &mut self.diags),
            hang: keys.hang(&mut self.diags),
            pad: keys.num("pad", &mut self.diags),
            node: node.as_ref().map(|n| self.node_box(n)),
            lines: word_lines(node.as_ref(), font),
            min: keys.nonnegative("min", &mut self.diags),
            minw: keys.nonnegative("minw", &mut self.diags),
            minh: keys.nonnegative("minh", &mut self.diags),
            outer: outer_sep(&mut keys, &mut self.diags),
            border: keys.num("borderrotate", &mut self.diags),
        };
        // A shape's own turn, read before the leftovers are reported:
        // `rotate=` is the shape's word here, not one it cannot use.
        let spin = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
        let kind = match shape_of(&mut keys, &mut self.diags) {
            Some(k) => k,
            None => return,
        };
        // The border's own turn, and the one shape it cannot turn: a
        // box that turns is a turned box, which `rotate=` already is.
        let tilt = k.border.unwrap_or(0.0);
        if tilt != 0.0 && !kind.is_polygon() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`borderrotate=` only turns polygons (`shape=diamond` / `triangle` / `dart` / `trapezium`): use `rotate=` to turn a box"
                    .into(),
            });
            return;
        }
        let corner = self.corner_num(&mut keys, line, "`rect`");
        if kind.is_polygon() && corner != 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`corner=` is for the four right angles of a box: a {} has {} corners and cannot be rounded",
                    shape_word(kind),
                    poly(kind, (1.0, 1.0), 0.0).1
                ),
            });
            return;
        }
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        self.no_ends(&style, line, "`rect`");
        let turned = xf.sin.abs() > f32::EPSILON || spin != 0.0;

        if !*fit && k.size.is_none() && k.node.is_none() && !k.has_floor() {
            // Two written corners, through the same reader as always: a
            // name is in world space already, and `unapply`-ing it only
            // to map it back would move the last digits of every box.
            if k.pad.is_some() {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`pad=` is for `fit`: this box has nothing to surround".into(),
                });
                return;
            }
            if k.hang.is_some() {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg:
                        "`anchor=` requires `size=`: the box needs dimensions to know which side sits on this point"
                            .into(),
                });
                return;
            }
            if pts.len() != 2 {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`rect` takes two corners, `size=` with one point, or `fit` with things to surround; got {} coordinates",
                        pts.len()
                    ),
                });
                return;
            }
            if turned || kind.is_polygon() {
                // Four corners as one closed stroke: the two written
                // corners are *opposite* ones, and their min/max
                // describes a different, smaller shape (28×28 at 30°
                // came out 10×38). A polygon is a closed stroke at any
                // angle, so it takes this path even unturned.
                let a = self.local_point(&pts[0], xf, line);
                let b = self.local_point(&pts[1], xf, line);
                let mid = P::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                let gx = spun(xf, self.pivot_of(pts, *fit, xf, mid), spin);
                let item = if kind.is_polygon() {
                    let half = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
                    poly_ink(kind, mid, half, gx, tilt, style)
                } else {
                    self.box_path(a, b, gx, corner, style, line)
                };
                self.push(item);
                let half = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
                let shape = span_shape(mid, half, gx, kind, k.lines, sep(xf, &k), tilt);
                self.name_late(late, shape);
                self.push_marks(marks, &shape, font, look, xf.degrees());
            } else {
                let pa = self.point(&pts[0], xf, line);
                let pb = self.point(&pts[1], xf, line);
                self.push(Item::Rect {
                    min: P::new(pa.x.min(pb.x), pa.y.min(pb.y)),
                    max: P::new(pa.x.max(pb.x), pa.y.max(pb.y)),
                    radius: corner,
                    style,
                });
                let mid = P::new((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0);
                let half = ((pb.x - pa.x).abs() / 2.0, (pb.y - pa.y).abs() / 2.0);
                let shape = span_shape(
                    mid,
                    half,
                    Xf::IDENTITY,
                    ShapeKind::Box,
                    k.lines,
                    sep(xf, &k),
                    0.0,
                );
                self.name_late(late, shape);
                self.push_marks(marks, &shape, font, look, xf.degrees());
            }
            return;
        }

        let corners = if kind.is_polygon() {
            self.poly_corners(pts, *fit, &k, kind, At::writing(xf, line))
        } else {
            self.rect_corners(pts, *fit, &k, At::writing(xf, line))
        };
        let Some((a, b)) = corners else {
            return;
        };
        let mid = P::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let gx = spun(xf, self.pivot_of(pts, *fit, xf, mid), spin);
        if kind.is_polygon() {
            let half = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
            let item = poly_ink(kind, mid, half, gx, tilt, style);
            self.push(item);
        } else if turned {
            let item = self.box_path(a, b, gx, corner, style, line);
            self.push(item);
        } else {
            let pa = xf.apply(a);
            let pb = xf.apply(b);
            self.push(Item::Rect {
                min: P::new(pa.x.min(pb.x), pa.y.min(pb.y)),
                max: P::new(pa.x.max(pb.x), pa.y.max(pb.y)),
                radius: corner,
                style,
            });
        }
        if let Some(n) = node {
            self.push_node(n, gx.apply(mid), gx.degrees(), font);
        }
        let half = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
        let shape = span_shape(mid, half, gx, kind, k.lines, sep(xf, &k), tilt);
        self.name_late(late, shape);
        self.push_marks(marks, &shape, font, look, xf.degrees());
    }

    pub(super) fn emit_ellipse(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Ellipse { pts, fit, keys, .. } = stmt else {
            unreachable!()
        };
        let line = stmt.line();
        let node = node_in(keys, font, &mut self.diags);
        let late = keyed_name(keys);
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
        let _ = keys.flag("fit", &mut self.diags);
        let pad = keys.num("pad", &mut self.diags);
        if let Some(k) = keys.take("split") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`split` is only for `circle`: an ellipse has no split form".into(),
            });
            return;
        }
        while let Some(k) = keys.take("corner") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "An ellipse has no corners: `corner=` is for `rect`".into(),
            });
        }
        if let Some(k) = keys.take("borderrotate") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "An ellipse has no border corners: `borderrotate=` only turns polygons; use `rotate=` to turn it"
                    .into(),
            });
        }
        let mut look = MarkLook {
            size: keys.size("font", &mut self.diags).unwrap_or(12.0),
            face: keys.face(&mut self.diags),
            cut: keys.cut(&mut self.diags),
            color: if node.is_some() {
                keys.color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or_else(palette::text)
            } else {
                keys.ink_color("color", palette::text(), &mut self.diags)
            },
            label_gap: 0.0,
            pin_gap: 0.0,
        };
        look.label_gap = keys.num("labeldistance", &mut self.diags).unwrap_or(0.0);
        look.pin_gap = keys
            .num("pindistance", &mut self.diags)
            .unwrap_or_else(|| look.default_pin_gap(font));
        let marks = keys.marks(&["label", "labelmath", "pin", "pinmath"]);
        for name in [
            "text",
            "math",
            "font",
            "inset",
            "cut",
            "face",
            "align",
            "textwidth",
            "textheight",
            "textdepth",
            "color",
            "lower",
            "lowermath",
            "lowerfont",
            "lowercut",
            "lowerface",
            "lowercolor",
        ] {
            let _ = keys.take(name);
        }
        let k = BoxKeys {
            size: keys.pair("size", &mut self.diags),
            hang: keys.hang(&mut self.diags),
            pad,
            node: node.as_ref().map(|n| self.node_box(n)),
            lines: word_lines(node.as_ref(), font),
            min: keys.nonnegative("min", &mut self.diags),
            minw: keys.nonnegative("minw", &mut self.diags),
            minh: keys.nonnegative("minh", &mut self.diags),
            outer: outer_sep(&mut keys, &mut self.diags),
            border: None,
        };
        let spin = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        self.no_ends(&style, line, "`ellipse`");
        if node.is_some() && (xf.s - 1.0).abs() > 1e-6 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "A text-sized ellipse cannot be inside `scale=`: its axes scale with coordinates while the text does not; either write an explicit `size=` or make the text a separate `text`"
                    .into(),
            });
            return;
        }
        // An ellipse asks for the box it is inscribed in, and a box has
        // three ways to be known (`docs/DESIGN.md`); two corners is not
        // one of them, because an ellipse has no corners to name.
        if !*fit && k.size.is_none() && k.node.is_none() && !k.has_floor() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: if pts.len() == 2 {
                    "An ellipse has no two-corner form: write `size=` with a center, or `fit` with things to surround"
                        .into()
                } else {
                    "`ellipse` requires a size: `size=`, text expansion, or `fit` around things"
                        .into()
                },
            });
            return;
        }
        if k.has_floor() && k.node.is_none() && k.size.is_none() && !*fit {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`min=` is a floor for a text-sized ellipse: with no text, give the size with `size=`".into(),
            });
            return;
        }
        let Some((a, b)) = self.oval_corners(pts, *fit, &k, At::writing(xf, line))
        else {
            return;
        };
        let mid = P::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let gx = spun(xf, self.pivot_of(pts, *fit, xf, mid), spin);
        let turned = xf.sin.abs() > f32::EPSILON || spin != 0.0;
        if turned {
            let item = self.oval_path(a, b, gx, style);
            self.push(item);
        } else {
            let pa = xf.apply(a);
            let pb = xf.apply(b);
            self.push(Item::Ellipse {
                center: P::new((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0),
                rx: (pb.x - pa.x).abs() / 2.0,
                ry: (pb.y - pa.y).abs() / 2.0,
                style,
            });
        }
        if let Some(n) = node {
            self.push_node(n, gx.apply(mid), gx.degrees(), font);
        }
        let half = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
        let shape =
            span_shape(mid, half, gx, ShapeKind::Ellipse, k.lines, sep(xf, &k), 0.0);
        self.name_late(late, shape);
        self.push_marks(marks, &shape, font, look, xf.degrees());
    }

    pub(super) fn emit_circle(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Circle {
            pts,
            r,
            through,
            fit,
            keys,
            ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let node = node_in(keys, font, &mut self.diags);
        let late = keyed_name(keys);
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
        let _ = keys.flag("fit", &mut self.diags);
        // `split` is TikZ's `circle split`: the circle is cut across the
        // middle and the two halves hold the two parts of the text. Read
        // here beside the words, because the two keys are one idea and
        // `node_in` has already said so when only one of them is written.
        let split = keys.flag("split", &mut self.diags);
        let pad = keys.num("pad", &mut self.diags);
        for (name, why) in [
            (
                "size",
                "`size=` is for `rect`: a circle's size is just `r=`",
            ),
            (
                "anchor",
                "`circle` hangs by its center; to sit on an edge, include `r` in the coordinate",
            ),
            (
                "rotate",
                "A rotated circle is the same circle: for rotated text write a separate `text … rotate=`, and anchor names remain north/south/east/west",
            ),
            (
                "borderrotate",
                "A circle has no border corners: `borderrotate=` only turns polygons, and a rotated circle is the same circle",
            ),
        ] {
            if let Some(k) = keys.take(name) {
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: why.to_string(),
                });
            }
        }
        let mut look = MarkLook {
            size: keys.size("font", &mut self.diags).unwrap_or(12.0),
            face: keys.face(&mut self.diags),
            cut: keys.cut(&mut self.diags),
            color: if node.is_some() {
                keys.color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or_else(palette::text)
            } else {
                keys.ink_color("color", palette::text(), &mut self.diags)
            },
            label_gap: 0.0,
            pin_gap: 0.0,
        };
        look.label_gap = keys.num("labeldistance", &mut self.diags).unwrap_or(0.0);
        look.pin_gap = keys
            .num("pindistance", &mut self.diags)
            .unwrap_or_else(|| look.default_pin_gap(font));
        let marks = keys.marks(&["label", "labelmath", "pin", "pinmath"]);
        // `min=` stays: it is read into the box below, and only the
        // label's own keys are `node_in`'s.
        for name in [
            "text",
            "math",
            "font",
            "inset",
            "cut",
            "face",
            "align",
            "textwidth",
            "textheight",
            "textdepth",
            "color",
            "lower",
            "lowermath",
            "lowerfont",
            "lowercut",
            "lowerface",
            "lowercolor",
        ] {
            let _ = keys.take(name);
        }
        // Read before the leftover report, not after it: `min=` is not a
        // label key, so asking for it later would both report it unused
        // and read it too late to hold the radius up.
        let k = BoxKeys {
            size: None,
            hang: None,
            pad,
            node: node.as_ref().map(|n| self.node_box(n)),
            lines: word_lines(node.as_ref(), font),
            min: keys.nonnegative("min", &mut self.diags),
            minw: keys.nonnegative("minw", &mut self.diags),
            minh: keys.nonnegative("minh", &mut self.diags),
            outer: outer_sep(&mut keys, &mut self.diags),
            border: None,
        };
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        self.no_ends(&style, line, "`circle`");
        if node.is_some() && (xf.s - 1.0).abs() > 1e-6 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "A text-sized circle cannot be inside `scale=`: its radius scales with coordinates while the text does not; either write an explicit `r=` or make the text a separate `text`"
                    .into(),
            });
            return;
        }
        let Some((local_center, local_r)) =
            self.circle_at(pts, *r, through.as_deref(), *fit, &k, At::writing(xf, line))
        else {
            return;
        };
        // The plain form keeps reading its centre the way it always has:
        // a name is already in world space, and pulling it back through
        // `unapply` only to push it forward again would move the last
        // digits of every circle that sits on a named point.
        let c = if *fit {
            xf.apply(local_center)
        } else {
            self.point(&pts[0], xf, line)
        };
        let Some(r) = self.scaled_radius(local_r, xf, line, "circle") else {
            return;
        };
        self.push(Item::Circle {
            center: c,
            r,
            style,
        });
        if split && let Some(stroke) = style.stroke {
            // The cut is part of the border, not a second line: it takes
            // the border's width, dash and colour, and it is **not**
            // doubled — TikZ strokes a shape's foreground path once,
            // while `double` only wraps the background path
            // (`pgflibraryshapes.multipart.code.tex:166-179`; the
            // manual's own `circle split` on page 231 shows a doubled
            // rim over a single chord).
            let chord = Style {
                stroke: Some(stroke),
                fill: None,
                double: None,
                core: None,
                arrow: Arrow::No,
                heads: Heads::NONE,
                ..style
            };
            self.push(Item::Line {
                pts: vec![
                    xf.apply(P::new(local_center.x - local_r, local_center.y)),
                    xf.apply(P::new(local_center.x + local_r, local_center.y)),
                ],
                closed: false,
                style: chord,
            });
        }
        if let Some(n) = node {
            self.push_node(n, c, xf.degrees(), font);
        }
        // A circle has one radius and no corner, so its frame only
        // decides which way `label=60` points: the two half-axes are
        // the radius along the frame's own axes.
        let shape = span_shape(
            local_center,
            (local_r, local_r),
            xf,
            ShapeKind::Circle,
            k.lines,
            sep(xf, &k),
            0.0,
        );
        self.name_late(late, shape);
        self.push_marks(marks, &shape, font, look, xf.degrees());
    }

    pub(super) fn emit_text(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Text { at, text, keys, .. } = stmt else {
            unreachable!()
        };
        let line = stmt.line();
        let (pos, tangent) = self.place(at, xf, line);
        let mut keys = self.keys(keys.clone());
        self.no_opacity(&mut keys, "`text`");
        self.no_zigzag(&mut keys, "`text`");
        self.no_shadow(&mut keys, "`text`");
        self.no_fading(&mut keys, "`text`");
        let (anchor, mut valign) = keys.anchor(&mut self.diags);
        if let Some(old) = keys.valign(&mut self.diags) {
            valign = old;
        }
        // `size` is a typographic length, not a geometric one: a group's
        // `scale` moves the point the text sits on, never how big it is.
        let size = keys.nonnegative("size", &mut self.diags).unwrap_or(12.0);
        let face = keys.text_face(&mut self.diags);
        let color = keys.ink_color("color", Rgba::rgb(0.95, 0.97, 1.0), &mut self.diags);
        let rotate = keys.num("rotate", &mut self.diags);
        let along = keys.flag("along", &mut self.diags);
        let sloped = keys.flag("sloped", &mut self.diags);
        let upsidedown = keys.flag("upsidedown", &mut self.diags);
        let above = keys.num("above", &mut self.diags);
        let below = keys.num("below", &mut self.diags);
        // `bg=` is TikZ's `node[fill=white]`: the patch a label wears so
        // that it can cross a grid line instead of the line running
        // through it. `inset=` is the gap between ink and patch edge,
        // TikZ's `inner sep`; it is a length, so `scale` moves it.
        let bg = keys.color("bg", &mut self.diags).flatten();
        let inset = if bg.is_some() {
            keys.num("inset", &mut self.diags).unwrap_or(2.0)
        } else {
            2.0
        };
        // Both of these are the path speaking: an angle and a side only
        // exist on a path, and each has exactly one way to be said.
        if sloped && rotate.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`sloped` and `rotate=` cannot both be written".into(),
            });
        }
        // `upsidedown` says what a run that climbs leftwards should read
        // like; with no `sloped` there is no angle for it to keep.
        if upsidedown && !sloped {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`upsidedown` is only written with `sloped`: it says whether text along a path should be turned upright"
                    .into(),
            });
        }
        if above.is_some() && below.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`above=` and `below=` cannot both be written".into(),
            });
        }
        if tangent.is_none() && (sloped || above.is_some() || below.is_some()) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`sloped` / `above=` / `below=` require a `(path, t)` coordinate"
                    .into(),
            });
        }
        let style = self.resolve_words(&mut keys, "`text`");
        self.no_ends(&style, line, "`text`");
        // A string may hold more than one line (`\n`) and more than one
        // ink (`[words]{color=ink}`) — TikZ's `align=center` plus `\\`, and its
        // `\textcolor`. One line of one run is what almost every `text`
        // is, and it keeps the code path (and the bytes) it always had.
        let lines = match runs::parse(text) {
            Ok(lines) => lines,
            Err(bad) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: bad.msg,
                });
                return;
            }
        };
        if along {
            let Coord::OnPath { name, t } = at else {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`along` requires a `(path, t)` coordinate".into(),
                });
                return;
            };
            if tangent.is_none() {
                return; // The path lookup already diagnosed the coordinate.
            }
            if lines.len() != 1 || sloped || rotate.is_some() || bg.is_some() {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg:
                        "`along` requires one line without `sloped`, `rotate=` or `bg=`"
                            .into(),
                });
                return;
            }
            let length = geom::length(&self.paths[name].geometry);
            let width = self.line_widths(&lines, face, size, font)[0];
            let (mut distance, end) = anchor_span(t * length, width, anchor);
            if distance < 0.0 || end > length || !width.is_finite() {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!("`along` text does not fit on path `{name}` at t={t}"),
                });
                return;
            }
            let half = face.half(font) * size;
            let offset = above.unwrap_or(0.0) - below.unwrap_or(0.0)
                + valign.shift(face, size, font, 1);
            for run in &lines[0] {
                let Some(ink) = self.ink(Some(run), color, line) else {
                    return;
                };
                for ch in run.text.chars() {
                    // PGF decorations.text walks half a box on either side of its centre.
                    let w = face.width(font, run.cut, ch.encode_utf8(&mut [0; 4]), size);
                    let middle = distance + w / 2.0;
                    distance += w;
                    if ch.is_whitespace() || size == 0.0 {
                        continue;
                    }
                    let Some(hit) =
                        geom::at(&self.paths[name].geometry, middle / length)
                    else {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!("Cannot place `along` text on path `{name}`"),
                        });
                        return;
                    };
                    let (tx, ty) = hit.tangent;
                    // The writers rotate around the ink box centre, not the baseline.
                    let pos = P::new(
                        hit.p.x - ty * (offset + half),
                        hit.p.y + tx * (offset + half) - half,
                    );
                    self.push(Item::Text {
                        pos,
                        anchor: Anchor::Center,
                        text: ch.to_string(),
                        text_length: Some(w),
                        size,
                        color: ink,
                        face,
                        cut: run.cut,
                        rotate: ty.atan2(tx).to_degrees(),
                    });
                }
            }
            return;
        }
        let simple = lines.len() == 1 && lines[0].len() <= 1;
        // The point a run is placed on is its baseline; a figure that
        // is laid out in rows thinks in the middle of a line, and the
        // distance between the two is the face's own numbers.
        let mut pos = P::new(pos.x, pos.y + valign.shift(face, size, font, lines.len()));
        let mut rotate = rotate.unwrap_or(0.0);
        // A point on a path is already in world space, `group` included,
        // so the group's own turn is not added on top. A run that
        // travels leftwards is turned round first, so that the words
        // read left to right — PGF negates the direction when its `x`
        // is negative (`pgfcoretransformations.code.tex:481-487`), and
        // `upsidedown` is the switch that keeps the path's own way.
        let turn = if let Some((tx, ty)) = tangent {
            let (tx, ty) = if sloped && !upsidedown && tx < 0.0 {
                (-tx, -ty)
            } else {
                (tx, ty)
            };
            if sloped {
                rotate = ty.atan2(tx).to_degrees();
            }
            let d = above.unwrap_or(0.0) - below.unwrap_or(0.0);
            if d != 0.0 {
                pos = P::new(pos.x - ty * d, pos.y + tx * d);
            }
            0.0
        } else {
            xf.degrees()
        };
        if let Some(bg) = bg {
            let patch_turn = rotate + turn;
            if size == 0.0 && patch_turn != 0.0 {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`bg=` only works on unturned text: its background box cannot follow `rotate=` / `sloped`".into(),
                });
            } else if size > 0.0 {
                let widths = self.line_widths(&lines, face, size, font);
                self.backdrop(
                    pos,
                    Patch {
                        w: widths.iter().copied().fold(0.0, f32::max),
                        up: face.ascent(font) * size
                            + (lines.len().saturating_sub(1)) as f32 * line_gap(size),
                        down: face.descent(font) * size,
                        anchor,
                        inset,
                        color: bg,
                        turn: patch_turn,
                    },
                    line,
                );
            }
        }
        if simple {
            let ink = match self.ink(lines[0].first(), color, line) {
                Some(ink) => ink,
                None => return,
            };
            if size == 0.0 {
                return;
            }
            self.push(Item::Text {
                pos,
                anchor,
                text: runs::plain(&lines[0]),
                text_length: None,
                size,
                color: ink,
                face,
                cut: lines[0].first().map(|r| r.cut).unwrap_or_default(),
                rotate: rotate + turn,
            });
            return;
        }
        // A block: every line is one row of runs, laid from the line's
        // own left edge — the anchor is the block's, not each run's.
        let widths = self.line_widths(&lines, face, size, font);
        let block_width = widths.iter().copied().fold(0.0, f32::max);
        let center = P::new(
            pos.x
                + match anchor {
                    Anchor::West => block_width / 2.0,
                    Anchor::Center => 0.0,
                    Anchor::East => -block_width / 2.0,
                },
            pos.y + face.half(font) * size
                - lines.len().saturating_sub(1) as f32 * line_gap(size) / 2.0,
        );
        for (k, line_runs) in lines.iter().enumerate() {
            let baseline = P::new(pos.x, pos.y - k as f32 * line_gap(size));
            let mut x = match anchor {
                Anchor::West => pos.x,
                Anchor::Center => pos.x - widths[k] / 2.0,
                Anchor::East => pos.x - widths[k],
            };
            for run in line_runs {
                let ink = match self.ink(Some(run), color, line) {
                    Some(ink) => ink,
                    None => continue,
                };
                // A run often opens or closes with the space that joins
                // it to the word beside it — `an [equilateral]{color=warm} on`
                // is three runs, and the space belongs to neither word.
                // It is spent in the coordinate instead: SVG drops a
                // text node's edge whitespace (whether it does depends
                // on `xml:space`, which a rasteriser may ignore), and a
                // run that *keeps* the space has to stretch its letters
                // over it to stay the measured width, which is what puts
                // the next colour inside the last letter. So the run is
                // its ink, the space is a gap, and the width the layout
                // added up is the one the two of them occupy.
                let MeasuredRun {
                    words,
                    lead,
                    width,
                    advance,
                } = measure_run(run, face, size, font);
                if !words.is_empty() && size > 0.0 {
                    // A run starts on a whole pixel. Glyph origins are
                    // rounded to the pixel grid by whoever draws the
                    // text, and a run that starts at 513.76 rounds every
                    // one of its twenty letters up: it comes out eight
                    // pixels wider than it was measured, and the next
                    // colour starts inside it. On the grid, the error
                    // stays under half a pixel, which is what makes a
                    // run's measured width mean anything.
                    self.push(Item::Text {
                        pos: turned_text(
                            P::new((x + lead).round(), baseline.y),
                            center,
                            Anchor::West,
                            width,
                            face.half(font) * size,
                            rotate + turn,
                        ),
                        anchor: Anchor::West,
                        text: words.to_string(),
                        size,
                        color: ink,
                        face,
                        cut: run.cut,
                        rotate: rotate + turn,
                        text_length: Some(width),
                    });
                }
                x += advance;
            }
        }
    }

    pub(super) fn emit_math(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Math {
            at, latex, keys, ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let pos = self.point(at, xf, line);
        let mut keys = self.keys(keys.clone());
        self.no_opacity(&mut keys, "`math`");
        self.no_zigzag(&mut keys, "`math`");
        self.no_shadow(&mut keys, "`math`");
        self.no_fading(&mut keys, "`math`");
        let (anchor, mut valign) = keys.anchor(&mut self.diags);
        if let Some(old) = keys.valign(&mut self.diags) {
            valign = old;
        }
        let size = keys.nonnegative("size", &mut self.diags).unwrap_or(12.0);
        let color = keys.ink_color("color", Rgba::rgb(0.95, 0.97, 1.0), &mut self.diags);
        let rotate = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
        let inline = keys.flag("inline", &mut self.diags);
        let display = keys.flag("display", &mut self.diags);
        // Same patch as `text`: a formula set over a grid needs its own
        // ground, and the box the engine already measured is that ground.
        let bg = keys.color("bg", &mut self.diags).flatten();
        let inset = if bg.is_some() {
            keys.num("inset", &mut self.diags).unwrap_or(2.0)
        } else {
            2.0
        };
        if bg.is_some() && rotate != 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`bg=` cannot be combined with a rotated formula".into(),
            });
        }
        let style = if inline && display {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`inline` and `display` cannot both be written".into(),
            });
            MathStyle::Inline
        } else if inline {
            MathStyle::Inline
        } else {
            MathStyle::Display
        };
        let paint = self.resolve_words(&mut keys, "`math`");
        self.no_ends(&paint, line, "`math`");
        match math::typeset(latex, size, color, style) {
            Ok(set) => {
                // The anchor names a point of the measured box: the
                // baseline is where the formula is set, so `north` has
                // to lift it by the ascent the engine reported.
                let pos = P::new(
                    pos.x,
                    pos.y
                        + valign.shift_box(
                            Measure::formula(set.metrics),
                            half_ex(Face::Ui, font, size),
                        ),
                );
                if size > 0.0
                    && let Some(bg) = bg
                {
                    self.backdrop(
                        pos,
                        Patch {
                            w: set.metrics.width,
                            up: set.metrics.ascent,
                            down: set.metrics.descent,
                            anchor,
                            inset,
                            color: bg,
                            turn: 0.0,
                        },
                        line,
                    );
                }
                if size == 0.0 {
                    return;
                }
                self.push(Item::Math {
                    rotate,
                    pos,
                    anchor,
                    latex: latex.clone(),
                    size,
                    color,
                    style,
                    metrics: set.metrics,
                    parts: set.parts,
                });
            }
            Err(err) => self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("Formula typesetting failed: {err}"),
            }),
        }
    }

    pub(super) fn tree_options(
        &mut self,
        keys: &[crate::ast::Key],
        xf: Xf,
        line: u32,
    ) -> Option<super::trees::TreeView> {
        let collapse_count = keys.iter().filter(|k| k.name == "collapse").count();
        let mut keys = self.keys(keys.to_vec());
        if let Some(k) = keys.take("name")
            && !matches!(k.value, Some(Value::Ident(_)))
        {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "Tree `name=` requires a prefix".into(),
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
                    "`tree` branches are open segments, with no face for `fillrule=` to count"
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
                msg: "`supportpos=` must be between 0 and 1".into(),
            });
        }
        if keys.marks(&["collapse"]).len() != collapse_count {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "Write `collapse=` directly on the tree".into(),
            });
        }
        let branches = self.branch_styles(&mut keys, style);
        if mode == crate::tree::Mode::Tidy
            && (support_pos.is_some() || !branches.is_empty())
        {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`supportpos=` and `branch=` require a rectangular tree".into(),
            });
        }
        self.report_leftovers(&keys);
        let Some(depth) = depth else {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`tree` requires `depth=`: a horizontal distance".to_string(),
            });
            return None;
        };
        Some(super::trees::TreeView {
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
        let root = match super::trees::root(newick, keys, view.timed) {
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
            self.push(mapped(item, place, text_angle));
        }
    }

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
                match super::boolean::combine(op, &left, &right) {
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
        if style.dashexpand && subpaths.len() > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`dashexpand` only applies to a single subpath: multiple subpaths need their own dash spacing; write separate statements".into(),
            });
            return;
        }
        if let Some(name) = name {
            let mut mask = super::bounds::mask_style();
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
