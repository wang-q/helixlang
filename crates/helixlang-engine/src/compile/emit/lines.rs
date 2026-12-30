//! Open strokes, curves, arcs and wedges.

use crate::ast::{Coord, Diag, Leg, Stmt};
use crate::compile::resolve::coords::{
    Corners, Reach, Xf, arc_center, bend_curve, bend_on, half_way, legs_said,
};
use crate::compile::style::Ink;
use crate::compile::{Compiler, carry_of};
use crate::font::Font;
use crate::ir::{Arrow, Item, P};
use crate::{geom, tips};

impl Compiler<'_> {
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
                msg: "`decorate` cannot be combined with `wave`".into(),
            });
            return;
        }
        let mut corner = self.corner(&mut keys);
        if opened && corner.asked() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`corner` assigns one number to each written vertex: this statement begins with `turn`, and the incoming segment has no written vertex to count"
                    .to_string(),
            });
            corner = Corners::All(0.0);
        }
        let (mut style, effects) = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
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
                        "`wave` and {legs} cannot be in the same `line`: `wave` follows the straight chord between two points, and this segment already bends"
                    ),
                });
            }
            if corner.asked() {
                let why = if steps.iter().any(|s| matches!(s, Leg::Sin | Leg::Cos)) {
                    "Rounded corners round the angle between two straight edges; a `sine` / `cosine` segment has no such angle"
                } else {
                    "`corner` assigns one number to each written vertex; the bend of `hv` / `vh` is not one of the coordinates"
                };
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`corner` and {legs} cannot be in the same `line`: {why}"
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
        // A wave meets its chord tangentially. Only a tip asking to follow
        // the curve overrides this at its own end.
        if wave.is_some()
            && style.arrow != Arrow::No
            && let [a, .., b] = pts.as_slice()
        {
            let tangent =
                |side| !style.heads.at(side).iter().any(|t| t.mode.on_the_curve());
            let start = matches!(style.arrow, Arrow::Start | Arrow::Both)
                && tangent(Arrow::Start);
            let end =
                matches!(style.arrow, Arrow::End | Arrow::Both) && tangent(Arrow::End);
            style.heads.quick_start = start;
            style.heads.quick_end = end;
            let chord = (b.x - a.x).hypot(b.y - a.y);
            let (left, right) = tips::shortening(&style.heads, style.arrow, style.width);
            let cut = if start { left } else { 0.0 } + if end { right } else { 0.0 };
            // A shorter remainder has no direction in geom::unit, even when
            // the chord contains no complete period and is drawn straight.
            if chord > 0.0 && style.heads_drawn(chord) && chord - cut < 1e-6 {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "Arrow tips need {cut:.3} pixels along the wave chord of length {chord:.3}; shorten the tips or lengthen the chord"
                    ),
                });
                return;
            }
        }
        let item = if stepped {
            self.curved(pts, steps, *closed, style.clone())
        } else {
            self.stroked(pts, *closed, corner, style.clone(), line)
        };
        if *closed {
            self.no_ends(&style, line, "A closed `line`");
        }
        self.carry = carry_of(&item);
        if let Some((_, wavelength)) = wave {
            if self.arrows_fit(&item, line) {
                self.push_marked(item, effects, marks, Some(wavelength));
            }
        } else {
            self.push_open_path_marked(item, effects, line, marks, decoration);
        }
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
        let (style, effects) = self.resolve_ink(&mut keys, Ink::Stroke);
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
        self.push_open_path_marked(item, effects, line, marks, decoration);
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
        let (style, effects) = self.resolve_ink(&mut keys, Ink::Stroke);
        let borders = ["startborder", "endborder"].map(|n| keys.take(n));
        let method = keys.take("via");
        let circle = matches!(method.as_ref().and_then(|k|k.value.as_ref()),Some(crate::ast::Value::Ident(m)) if m=="circle");
        self.report_leftovers(&keys);
        let item = match self.spline_item(
            pts,
            &points,
            *closed,
            style.clone(),
            borders,
            method,
        ) {
            Ok(item) => item,
            Err(diag) => {
                self.diags.push(diag);
                return;
            }
        };
        if *closed || circle {
            self.no_ends(&style, line, "A closed `spline`");
        }
        self.carry = carry_of(&item);
        self.push_open_path_marked(item, effects, line, marks, decoration);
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
                msg: "`bend` with both ends at the same point requires two different directions in `angle`, one leaving and one returning"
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
        let (style, effects) = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        let item = Item::Curve {
            p0,
            c1,
            c2,
            p3,
            style,
        };
        self.carry = carry_of(&item);
        self.push_open_path_marked(item, effects, line, marks, decoration);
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
        // turn lifts it the same way `advance` lifts a step.
        let apex = match apex {
            Some(c) => self.point(c, xf, line),
            None => bend_on(a, b, *at, *height, xf.vector(P::new(0.0, 1.0))),
        };
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
        let decoration = keys.take("decorate");
        let marks = self.read_marks(&mut keys);
        let (style, effects) = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        // The two ends keep their tangent when a shape's border pulls
        // them in: the control point beside each is the direction the
        // curve leaves it by.
        let a = self.border_of(from, a, half_way(a, apex));
        let b = self.border_of(to, b, half_way(b, apex));
        let (start, segs) = geom::parabola(a, b, apex);
        let item = Item::path(start, segs, false, style);
        self.carry = carry_of(&item);
        self.push_open_path_marked(item, effects, line, marks, decoration);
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
        let (style, effects) = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        let (start, segs) = geom::brace(a, b, *amp, *aspect, *mirror);
        let item = Item::path(start, segs, false, style);
        self.carry = carry_of(&item);
        self.push_open_path_marked(item, effects, line, None, None);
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
                        msg: "An `arc` without a center starts at the end of the previous stroke, but no previous stroke is available: write it after a path that leaves an endpoint (`line`, `curve`, `spline`, `bend`, `parabola`, `brace`, `arc`), or give the center in `arc([x,y])`"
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
        let (style, effects) = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        let Some(span) = self.arc_span(*from, *to, line) else {
            return;
        };
        if style.fill.is_some() && !matches!(style.arrow, Arrow::No) {
            // A filled arc closes along its chord and cannot carry arrows
            // (see `docs/spec/paths.md`).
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
        self.push_open_path_marked(item, effects, line, marks, decoration);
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
        let (style, effects) = self.resolve_ink(&mut keys, Ink::Stroke);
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
                msg: "The absolute span of `wedge` must be between 0.5° and 359.5° inclusive. Combine two pieces for a full turn."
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
        self.push_styled(
            Item::Wedge {
                center: c,
                inner,
                outer,
                from,
                to: from + span,
                style,
            },
            effects,
        );
    }
}
