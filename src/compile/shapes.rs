//! The drawing arms of `emit_shape`, one per statement kind.

use super::bounds::*;
use super::coords::*;
use super::decorate::*;
use super::style::*;
use super::text::*;
use super::*;

/// A grid line that lands within this of the far corner counts as on it: the
/// last line is eleven additions of `step`, not exactly the corner.
pub(super) const GRID_TOL: f32 = 1e-3;

/// Past this many lines on one axis the lattice is shot noise, not a figure.
pub(super) const GRID_MAX: i32 = 2048;

/// Where a `grid`'s lines are measured from: see [`Stmt::Grid`]'s `phase=`.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Phase {
    /// Multiples of the step in the statement's own frame, as PGF has it.
    Origin,
    /// The near corner, so that the box's left and bottom edges have a line.
    Corner,
}

/// How much bigger an ellipse is than the words it holds: PGF multiplies each
/// half-axis by `1.4142136`, which puts the four corners of the words' frame on
/// the curve (`pgflibraryshapes.geometric.code.tex:39-40`). A circle needs the
/// half diagonal instead, which is why the two shapes have two rules.
pub(super) const OVAL_GROW: f32 = std::f32::consts::SQRT_2;

/// Where the ray toward a box's corner leaves a round shape: the same number
/// PGF uses for its diagonal anchors (`pgfmoduleshapes.code.tex:1286`).
pub(super) const CORNER_RAY: f32 = std::f32::consts::FRAC_1_SQRT_2;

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
                msg: "`shape=` 后面要一个词：`box` / `diamond` / `triangle` / `dart` / \
                      `trapezium`"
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
                    "`shape=` 收 `box` / `diamond` / `triangle` / `dart` / `trapezium`：`{word}` \
                     不在里面"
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

impl Compiler {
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
            Stmt::Grid { .. } => self.emit_grid(stmt, xf, font),
            Stmt::Circle { .. } => self.emit_circle(stmt, xf, font),
            Stmt::Text { .. } => self.emit_text(stmt, xf, font),
            Stmt::Math { .. } => self.emit_math(stmt, xf, font),
            Stmt::Row { .. } => self.emit_row(stmt, xf, font),
            Stmt::Tree { .. } => self.emit_tree(stmt, xf, font),
            Stmt::Meet { .. } => self.emit_meet(stmt, xf, font),
            Stmt::Paths { .. } => self.emit_paths(stmt, xf, font),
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
        let pts = self.trim_ends(&pts, written, steps);
        let mut keys = self.keys(keys.clone());
        // The name was read in the collect pass; take it so it is not
        // reported as a key this statement cannot use.
        let _ = keys.take("name");
        let wave = keys.pair("wave", &mut self.diags);
        let mut corner = self.corner(&mut keys);
        if opened && corner.asked() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`corner=` 一个数对一个写下的顶点：这一句以 `turn` 开头，\
                      接上的那一段没有写下的顶点，数不进去"
                    .to_string(),
            });
            corner = Corners::All(0.0);
        }
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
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
                        "`wave=` 与 {legs} 不能写在同一句 `line` 里：蛇形沿两个点连的\
                         直弦撒，这一段已经拐了弯"
                    ),
                });
            }
            if corner.asked() {
                let why = if steps.iter().any(|s| matches!(s, Leg::Sin | Leg::Cos)) {
                    "圆角磨的是两条直边的夹角，`sin` / `cos` 的段没有夹角"
                } else {
                    "`corner=` 一个数对一个写下的顶点，`-|` / `|-` 的拐点不在坐标里"
                };
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!("`corner=` 与 {legs} 不能写在同一句 `line` 里：{why}"),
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
            self.no_ends(&style, line, "闭合的 `line`");
        }
        self.carry = carry_of(&item);
        self.push(item);
    }

    pub(super) fn emit_curve(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Curve { pts, keys, .. } = stmt else {
            unreachable!()
        };
        let line = stmt.line();
        let p = self.curve_points(pts, xf, line);
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        let item = self.curve_item(pts, &p, style);
        self.carry = carry_of(&item);
        self.push(item);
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
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        let item = self.spline_item(pts, &points, *closed, style);
        if *closed {
            self.no_ends(&style, line, "闭合的 `spline`");
        }
        self.carry = carry_of(&item);
        self.push(item);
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
                msg: "`bend` 的两端在一处时 `out=` 与 `in=` 要写两个不同的角：一端出去、一端回来"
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
        self.push(item);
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
        self.push(item);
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
        self.push(item);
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
        let start = from + xf.degrees();
        let radius = r * xf.s;
        let c = match center {
            Some(c) => self.point(c, xf, line),
            None => match self.carry {
                Some(carry) => arc_center(carry.end, radius, start),
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "不写 `center=` 的 `arc` 从上一笔的末端起笔，这里前面没有\
                              一笔：它要么写在一条留下端点的路径之后（`line`、`curve`、\
                              `bend`、`arc`、`parabola`），要么把 `center=` 写出来"
                            .into(),
                    });
                    return;
                }
            },
        };
        let mut keys = self.keys(keys.clone());
        let _ = keys.take("name");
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
                    "`arc` 不能同时写 `fill` 与 `arrow`：填充用弦收口，收口后没有端点；\
                      要箭头就只描边，要扇形就另写一条 `wedge`"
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
        self.push(item);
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
                msg: "一条 `wedge` 只画不足一圈，拆成多条".into(),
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
                msg: "`wedge` 要跨开一点：0.5° ≤ |to − from| ≤ 359.5°。整圈用两块拼"
                    .into(),
            });
            return;
        }
        let from = from + xf.degrees();
        self.push(Item::Wedge {
            center: c,
            inner: inner * xf.s,
            outer: outer * xf.s,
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
        // its nine anchors and nothing else. Taking the key here keeps
        // it from being reported as one this statement cannot use.
        let _ = keys.take("name");
        // `split` is a circle's word: a box cut in two is TikZ's
        // `rectangle split`, which stacks parts of their own heights
        // (`docs/DESIGN.md`), not a chord across the middle.
        if let Some(k) = keys.take("split") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`split` 只给 `circle`：方块拆两半是 TikZ 的 `rectangle split`，\
                      这里不收"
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
                msg: "`fit` 不能放在 `style=` 里：一条语句围什么，得在这条语句上写"
                    .into(),
            });
        }
        if node.is_some() && (xf.s - 1.0).abs() > 1e-6 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "字撑开的形状不能放在 `scale=` 里：框会跟着坐标缩，字不会；\
                      要么写死 `size=`，要么把字写成另一条 `text`"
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
            size: keys.num("font", &mut self.diags).unwrap_or(12.0),
            face: keys.face(&mut self.diags),
            cut: keys.cut(&mut self.diags),
            color: keys
                .color("color", &mut self.diags)
                .flatten()
                .unwrap_or_else(palette::text),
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
            min: keys.num("min", &mut self.diags),
            minw: keys.num("minw", &mut self.diags),
            minh: keys.num("minh", &mut self.diags),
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
                msg: "`borderrotate=` 只转多边形（`shape=diamond` / `triangle` / \
                      `dart` / `trapezium`）：盒子要转就写 `rotate=`"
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
                    "`corner=` 是给盒子的四个直角的：{}的角是 {} 个尖，磨不了",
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
                    msg: "`pad=` 是给 `fit` 的：这个盒子没有要围的东西".into(),
                });
                return;
            }
            if k.hang.is_some() {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg:
                        "`anchor=` 要配 `size=`：盒子得有尺寸，才知道哪一边落在这个点上"
                            .into(),
                });
                return;
            }
            if pts.len() != 2 {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`rect` 要么两个角，要么 `size=` 加一个点，要么 `fit` 加一串要\
                         围住的东西（这里给了 {} 个坐标）",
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
                msg: "`split` 只给 `circle`：椭圆没有拆开的写法".into(),
            });
            return;
        }
        while let Some(k) = keys.take("corner") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "椭圆没有角：`corner=` 是给 `rect` 的".into(),
            });
        }
        if let Some(k) = keys.take("borderrotate") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "椭圆没有边框角：`borderrotate=` 只转多边形，要转写 `rotate=`"
                    .into(),
            });
        }
        let mut look = MarkLook {
            size: keys.num("font", &mut self.diags).unwrap_or(12.0),
            face: keys.face(&mut self.diags),
            cut: keys.cut(&mut self.diags),
            color: keys
                .color("color", &mut self.diags)
                .flatten()
                .unwrap_or_else(palette::text),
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
            min: keys.num("min", &mut self.diags),
            minw: keys.num("minw", &mut self.diags),
            minh: keys.num("minh", &mut self.diags),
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
                msg: "字撑开的椭圆不能放在 `scale=` 里：轴会跟着坐标缩，字不会；\
                      要么写死 `size=`，要么把字写成另一条 `text`"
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
                    "椭圆没有两个角：写 `size=` 加一个中心，或 `fit` 加一串要围住的东西"
                        .into()
                } else {
                    "`ellipse` 要一个尺寸：`size=`、`text=` 撑开，或 `fit` 围住东西"
                        .into()
                },
            });
            return;
        }
        if k.has_floor() && k.node.is_none() && k.size.is_none() && !*fit {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`min=` 是字撑开的椭圆的下限：没有字，尺寸写 `size=`".into(),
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

    pub(super) fn emit_grid(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Grid {
            a, b, step, keys, ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let mut keys = self.keys(keys.clone());
        // A lattice is a set of strokes: there is no face to fill and no
        // single path to name. `fill=` left to the style would paint
        // nothing and say nothing, and a name would point at one line of
        // many — both are refused where they are written.
        while let Some(k) = keys.take("fill") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`grid` 是一组线，没有可填的面；要底色另写一条 `rect`".into(),
            });
        }
        while let Some(k) = keys.take("name") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`grid` 是一组线，没有单一的路径名可用".into(),
            });
        }
        let phase = self.grid_phase(&mut keys);
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        self.no_ends(&style, line, "`grid`");

        // The lattice is built in the statement's own frame and each
        // line mapped from there: a turned grid is still a square grid,
        // and a corner may be a named point like a `rect`'s. Working in
        // that frame is also what the phase is measured in.
        let step = *step;
        let pa = self.local_point(a, xf, line);
        let pb = self.local_point(b, xf, line);
        let lo = P::new(pa.x.min(pb.x), pa.y.min(pb.y));
        let hi = P::new(pa.x.max(pb.x), pa.y.max(pb.y));
        let span = (hi.x - lo.x, hi.y - lo.y);
        // A step of zero switches that direction off, which is how TikZ
        // draws a grid of one direction only: "if the x-step or y-step
        // is 0, the corresponding lines are not drawn"
        // (`pgfmanual-en-tikz-paths.tex:656`). Negative steps are
        // refused: the box already says where the lattice stops, and a
        // step backwards would put every line outside it.
        if step.0 < 0.0 || step.1 < 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`grid` 的 `step=` 不能是负数，这里 {}；要让一向不画就写 0",
                    step.0.min(step.1)
                ),
            });
            return;
        }
        if step.0 == 0.0 && step.1 == 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`grid` 的 `step=` 两向都是 0，没有线可画".into(),
            });
            return;
        }
        if span.0 <= 0.0 || span.1 <= 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`grid` 的两个角点在 x 和 y 上都要有跨度，否则没有网格可画".into(),
            });
            return;
        }
        let nx = if step.0 > 0.0 {
            self.grid_steps(lo.x, hi.x, step.0, phase, "x", line)
        } else {
            None
        };
        let ny = if step.1 > 0.0 {
            self.grid_steps(lo.y, hi.y, step.1, phase, "y", line)
        } else {
            None
        };
        // A direction that was asked for and could not be fitted has
        // been reported; half a lattice is not what the author asked
        // for, so the statement draws nothing.
        if (step.0 > 0.0 && nx.is_none()) || (step.1 > 0.0 && ny.is_none()) {
            return;
        }
        let place = |x: f32, y: f32| xf.apply(P::new(x, y));
        if let Some((x0, n)) = nx {
            for k in 0..n {
                let x = x0 + k as f32 * step.0;
                self.push(Item::Line {
                    pts: vec![place(x, lo.y), place(x, hi.y)],
                    closed: false,
                    style,
                });
            }
        }
        if let Some((y0, n)) = ny {
            for k in 0..n {
                let y = y0 + k as f32 * step.1;
                self.push(Item::Line {
                    pts: vec![place(lo.x, y), place(hi.x, y)],
                    closed: false,
                    style,
                });
            }
        }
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
            ("size", "`size=` 是给 `rect` 的：圆的尺寸就是一个 `r=`"),
            ("anchor", "`circle` 挂的是圆心；要贴边就把 `r` 算进坐标"),
            (
                "rotate",
                "圆转过去还是同一个圆：要转字就另写一条 `text … rotate=`，\
                 方位词也仍是东南西北",
            ),
            (
                "borderrotate",
                "圆没有边框角：`borderrotate=` 只转多边形，圆转过去还是同一个圆",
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
            size: keys.num("font", &mut self.diags).unwrap_or(12.0),
            face: keys.face(&mut self.diags),
            cut: keys.cut(&mut self.diags),
            color: keys
                .color("color", &mut self.diags)
                .flatten()
                .unwrap_or_else(palette::text),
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
            min: keys.num("min", &mut self.diags),
            minw: keys.num("minw", &mut self.diags),
            minh: keys.num("minh", &mut self.diags),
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
                msg: "字撑开的圆不能放在 `scale=` 里：半径会跟着坐标缩，字不会；\
                      要么写死 `r=`，要么把字写成另一条 `text`"
                    .into(),
            });
            return;
        }
        let Some((local_center, r)) =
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
        self.push(Item::Circle {
            center: c,
            r: r * xf.s,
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
                    xf.apply(P::new(local_center.x - r, local_center.y)),
                    xf.apply(P::new(local_center.x + r, local_center.y)),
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
        let shape =
            span_shape(c, (r, r), xf, ShapeKind::Circle, k.lines, sep(xf, &k), 0.0);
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
        let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
        let face = keys.face(&mut self.diags);
        let color = keys
            .color("color", &mut self.diags)
            .flatten()
            .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
        let rotate = keys.num("rotate", &mut self.diags);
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
                msg: "`sloped` 与 `rotate=` 只能写一个".into(),
            });
        }
        // `upsidedown` says what a run that climbs leftwards should read
        // like; with no `sloped` there is no angle for it to keep.
        if upsidedown && !sloped {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`upsidedown` 只与 `sloped` 一起写：它说的是顺着路径写的那一行字要不要翻正"
                    .into(),
            });
        }
        if above.is_some() && below.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`above=` 与 `below=` 只能写一个".into(),
            });
        }
        if tangent.is_none() && (sloped || above.is_some() || below.is_some()) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`sloped` / `above=` / `below=` 要配 `(路径名, t)` 坐标".into(),
            });
        }
        let style = self.resolve_style(&mut keys);
        self.report_leftovers(&keys);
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
        let simple = lines.len() == 1 && lines[0].len() <= 1;
        if !simple && (sloped || rotate.is_some()) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "多行或多色的字还不能转：转过去要逐段算位置，先用 `group rotate=`"
                    .into(),
            });
        }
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
                    turn: rotate + turn,
                },
                line,
            );
        }
        if simple {
            let ink = match self.ink(lines[0].first(), color, line) {
                Some(ink) => ink,
                None => return,
            };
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
                let words = run.text.trim();
                let lead = face.width(
                    font,
                    run.cut,
                    &run.text[..run.text.len() - run.text.trim_start().len()],
                    size,
                );
                if !words.is_empty() {
                    // A run starts on a whole pixel. Glyph origins are
                    // rounded to the pixel grid by whoever draws the
                    // text, and a run that starts at 513.76 rounds every
                    // one of its twenty letters up: it comes out eight
                    // pixels wider than it was measured, and the next
                    // colour starts inside it. On the grid, the error
                    // stays under half a pixel, which is what makes a
                    // run's measured width mean anything.
                    self.push(Item::Text {
                        pos: P::new((x + lead).round(), baseline.y),
                        anchor: Anchor::West,
                        text: words.to_string(),
                        size,
                        color: ink,
                        face,
                        cut: run.cut,
                        rotate: rotate + turn,
                        text_length: Some(face.width(font, run.cut, words, size)),
                    });
                }
                x += face.width(font, run.cut, &run.text, size);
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
        let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
        let color = keys
            .color("color", &mut self.diags)
            .flatten()
            .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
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
        let style = if inline && display {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`inline` 与 `display` 只能写一个".into(),
            });
            MathStyle::Inline
        } else if inline {
            MathStyle::Inline
        } else {
            MathStyle::Display
        };
        let paint = self.resolve_style(&mut keys);
        self.report_leftovers(&keys);
        self.no_ends(&paint, line, "`math`");
        match math::typeset(latex, size, color, style) {
            Ok(set) => {
                // The anchor names a point of the measured box: the
                // baseline is where the formula is set, so `north` has
                // to lift it by the ascent the engine reported.
                let pos = P::new(
                    pos.x,
                    pos.y
                        + valign.shift_math(
                            set.metrics.ascent,
                            set.metrics.descent,
                            half_ex(Face::Ui, font, size),
                        ),
                );
                if let Some(bg) = bg {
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
                self.push(Item::Math {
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
                msg: format!("公式排版失败：{err}"),
            }),
        }
    }

    pub(super) fn emit_row(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let Stmt::Row {
            at, pieces, keys, ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let start = self.point(at, xf, line);
        let mut keys = self.keys(keys.clone());
        self.no_opacity(&mut keys, "`row`");
        self.no_zigzag(&mut keys, "`row`");
        self.no_shadow(&mut keys, "`row`");
        self.no_fading(&mut keys, "`row`");
        // One size, one colour and one gap for the whole line: that is
        // what a row is, next to a handful of `text` and `math` that
        // happen to stand in a line.
        let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
        let face = keys.face(&mut self.diags);
        let color = keys
            .color("color", &mut self.diags)
            .flatten()
            .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
        let gap = keys.num("gap", &mut self.diags).unwrap_or(6.0);
        let style = self.resolve_style(&mut keys);
        self.report_leftovers(&keys);
        self.no_ends(&style, line, "`row`");
        // Every piece is laid from the left edge of the one before it,
        // on one baseline: the row is a line of prose, and a formula in
        // the middle of it sits on that prose's baseline, not on its
        // own centre.
        let mut x = start.x;
        for (k, piece) in pieces.iter().enumerate() {
            let last_piece = k + 1 == pieces.len();
            match piece {
                parse::RowPiece::Text(text) => {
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
                    if lines.len() != 1 {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: "`row` 的一段只有一行：要换行就写两条 `row`"
                                .to_string(),
                        });
                        return;
                    }
                    let runs = &lines[0];
                    for (i, run) in runs.iter().enumerate() {
                        let ink = match self.ink(Some(run), color, line) {
                            Some(ink) => ink,
                            None => continue,
                        };
                        // The same two rules as a `text`: the run is its
                        // ink without its edge spaces, and it starts on a
                        // whole pixel so the width it was measured at is
                        // the width the next piece starts from.
                        let words = run.text.trim();
                        let lead = face.width(
                            font,
                            run.cut,
                            &run.text[..run.text.len() - run.text.trim_start().len()],
                            size,
                        );
                        if !words.is_empty() {
                            let more = !last_piece || i + 1 < runs.len();
                            self.push(Item::Text {
                                pos: P::new((x + lead).round(), start.y),
                                anchor: Anchor::West,
                                text: words.to_string(),
                                size,
                                color: ink,
                                face,
                                cut: run.cut,
                                rotate: 0.0,
                                text_length: if more {
                                    Some(face.width(font, run.cut, words, size))
                                } else {
                                    None
                                },
                            });
                        }
                        x += face.width(font, run.cut, &run.text, size);
                    }
                }
                parse::RowPiece::Math(latex) => {
                    match math::typeset(latex, size, color, MathStyle::Inline) {
                        Ok(set) => {
                            self.push(Item::Math {
                                pos: P::new(x.round(), start.y),
                                anchor: Anchor::West,
                                latex: latex.clone(),
                                size,
                                color,
                                style: MathStyle::Inline,
                                metrics: set.metrics,
                                parts: set.parts,
                            });
                            x += set.metrics.width;
                        }
                        Err(err) => {
                            self.diags.push(Diag {
                                line,
                                col: 1,
                                msg: format!("公式排版失败：{err}"),
                            });
                            return;
                        }
                    }
                }
            }
            if !last_piece {
                x += gap;
            }
        }
    }

    pub(super) fn emit_tree(&mut self, stmt: &Stmt, xf: Xf, _font: &Font) {
        let Stmt::Tree {
            at, newick, keys, ..
        } = stmt
        else {
            unreachable!()
        };
        let line = stmt.line();
        let mut keys = self.keys(keys.clone());
        let style = self.resolve_ink(&mut keys, Ink::Stroke);
        self.no_ends(&style, line, "`tree`");
        let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
        let color = keys
            .color("color", &mut self.diags)
            .flatten()
            .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
        let support = keys.num("support", &mut self.diags).unwrap_or(0.0);
        let gap = keys.num("gap", &mut self.diags).unwrap_or(40.0);
        let depth = keys.num("depth", &mut self.diags);
        let mode = keys.mode(&mut self.diags);
        self.report_leftovers(&keys);
        let Some(depth) = depth else {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`tree` 要一个 `depth=`：根到最深那片叶的横向距离".to_string(),
            });
            return;
        };
        let root = match crate::newick::parse(newick) {
            Ok(root) => root,
            Err(msg) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!("这棵树没能读进来：{msg}"),
                });
                return;
            }
        };
        let options = crate::tree::Options {
            gap,
            depth,
            mode,
            label: size,
            label_color: color,
            support,
            branch: style,
        };
        // The layout works around the root at the origin; `place` puts
        // that origin where the statement said, and carries the group's
        // rotation and scale along with it.
        let origin = self.point(at, xf, line);
        let place = Xf {
            tx: origin.x,
            ty: origin.y,
            cos: xf.cos,
            sin: xf.sin,
            s: xf.s,
        };
        for item in crate::tree::draw(&root, &options) {
            self.push(mapped(item, place));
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
        let Stmt::Paths { body, keys, .. } = stmt else {
            unreachable!()
        };
        let line = stmt.line();
        let mut keys = self.keys(keys.clone());
        if keys.take("name").is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`paths` 还没有 `name=`：一条名字是一条走法，`(名字, t)` 要在几条\
                      子路径上算弧长，这一轮没做"
                    .into(),
            });
        }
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
                msg: "`paths` 没有 `zigzag`：锯齿沿一条路径撒，子路径之间那一跳也会\
                      长出一排齿。要锯齿就分开写几句"
                    .into(),
            });
        }
        if !matches!(style.arrow, Arrow::No) {
            style.arrow = Arrow::No;
            style.heads = Heads::NONE;
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`paths` 没有 `arrow=`：一条路径的端点只有一个，几段子路径各有各的\
                      起头与收尾"
                    .into(),
            });
        }
        let mut subpaths = Vec::new();
        let mut refused = false;
        let saved = self.held.take();
        for inner in body {
            if !draws_one_path(inner) {
                refused = true;
                self.diags.push(Diag {
                    line: inner.line(),
                    col: 1,
                    msg: "`paths` 里只放画一条路径的形状：`line`、`curve`、`spline`、\
                          `bend`、`parabola`、`brace`、`arc`、`rect`、`circle`、\
                          `ellipse`；文字、点、网格、树、组都不行"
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
                    msg: "`paths` 里没有一条画得出来的路径：写下的坐标全落在一处，\
                          或者没有一句形状"
                        .into(),
                });
            }
            return;
        }
        let item = Item::Path { subpaths, style };
        // Several subpaths have no single end to hand on, and a closed
        // one has none either: the chain of `turn` stops here.
        self.carry = None;
        self.push(item);
    }

    /// The two corners a `rect` occupies, in its own space.
    ///
    /// Three ways to know a box, one answer (`docs/DESIGN.md`): two corners
    /// as written, one point plus `size=` and the anchor the box hangs by, or a
    /// list of things to wrap. Which one was meant cannot be decided while
    /// parsing, because `size=` may arrive through a `style=`.
    pub(super) fn rect_corners(
        &mut self,
        pts: &[Coord],
        fit: bool,
        k: &BoxKeys,
        at: At,
    ) -> Option<(P, P)> {
        if fit {
            if k.size.is_some() {
                self.note(
                    at,
                    "`size=` 与 `fit` 只能写一个：`fit` 的尺寸是围出来的".into(),
                );
                return None;
            }
            if k.hang.is_some() {
                self.note(at, "`fit` 的框自己摆，不再写 `anchor=`".into());
                return None;
            }
            if k.node.is_some() {
                self.note(
                    at,
                    "`fit` 的尺寸是围出来的，装不下字：字写成另一条 `text`，或改用 `size=`".into(),
                );
                return None;
            }
            if k.has_floor() {
                self.note(at, "`fit` 的尺寸是围出来的，不再写 `min=` 这个下限".into());
                return None;
            }
            return self.fit_corners(pts, k.pad.unwrap_or(0.0), at);
        }
        match k.size {
            Some((w, h)) => {
                if k.has_floor() {
                    self.note(
                        at,
                        "`min=` 是字撑开的框的下限，`size=` 已经是尺寸：两个一起写没有意义".into(),
                    );
                    return None;
                }
                if pts.len() != 1 {
                    self.note(
                        at,
                        format!(
                            "`size=` 之后只给一个点（`anchor=` 说盒子的哪一边落在它上面），\
                             这里给了 {} 个坐标",
                            pts.len()
                        ),
                    );
                    return None;
                }
                if w < 0.0 || h < 0.0 {
                    self.note(
                        at,
                        format!(
                            "`size=({}, {})` 里的负数不是尺寸：宽和高都要 ≥ 0",
                            fmt_num(w),
                            fmt_num(h)
                        ),
                    );
                    return None;
                }
                if let Some((tw, th)) = k.node
                    && (tw > w + 1e-3 || th > h + 1e-3)
                {
                    self.note(
                        at,
                        format!(
                            "字放不进 {}×{} 的盒子：它要 {}×{}（四边各留 `inset=`）；改 `size=` 或缩 `font=`",
                            fmt_num(w),
                            fmt_num(h),
                            fmt_num(tw),
                            fmt_num(th)
                        ),
                    );
                    return None;
                }
                let p = self.local_maybe(&pts[0], at)?;
                // The anchor sits at this fraction of the box, so the box starts
                // that much before it: `west` (sx = -1) starts at the point, and
                // `center` starts half a width before it. A baseline word is the
                // same sum with the fraction the frame gives it.
                let (sx, sy) = k.hang_pair(h);
                let min = P::new(p.x - (sx + 1.0) / 2.0 * w, p.y - (sy + 1.0) / 2.0 * h);
                Some((min, P::new(min.x + w, min.y + h)))
            }
            None => {
                if k.pad.is_some() {
                    self.note(at, "`pad=` 是给 `fit` 的：这个盒子没有要围的东西".into());
                    return None;
                }
                if k.has_floor() && k.node.is_none() {
                    self.note(
                        at,
                        "`min=` 是字撑开的框的下限：没有字，尺寸写 `size=`（或两个角）"
                            .into(),
                    );
                    return None;
                }
                // The fourth way to know a box: no size written, but words
                // inside. Then the box *is* the words plus `inset`, and one
                // point says where it hangs — which is all a node is.
                if let Some((tw, th)) = k.node {
                    if pts.len() != 1 {
                        self.note(
                            at,
                            format!(
                                "装字的盒子要一个点（`anchor=` 说盒子的哪一边落在它上面）：\
                                 这里给了 {} 个坐标",
                                pts.len()
                            ),
                        );
                        return None;
                    }
                    // `min=` is TikZ's `minimum size`: the box never comes out
                    // smaller than this, which is how a Petri place stays a
                    // readable circle when its label is three characters long.
                    let (tw, th) = (tw.max(k.floor_w()), th.max(k.floor_h()));
                    let p = self.local_maybe(&pts[0], at)?;
                    let (sx, sy) = k.hang_pair(th);
                    let min =
                        P::new(p.x - (sx + 1.0) / 2.0 * tw, p.y - (sy + 1.0) / 2.0 * th);
                    return Some((min, P::new(min.x + tw, min.y + th)));
                }
                if pts.len() != 2 {
                    self.note(
                        at,
                        format!(
                            "`rect` 要么两个角，要么 `size=` 加一个点，要么 `fit` 加一串\
                             要围住的东西（这里给了 {} 个坐标）",
                            pts.len()
                        ),
                    );
                    return None;
                }
                let a = self.local_maybe(&pts[0], at)?;
                let b = self.local_maybe(&pts[1], at)?;
                Some((a, b))
            }
        }
    }

    /// The box an ellipse is inscribed in, read the way PGF's `ellipse` shape
    /// reads its own: the same three ways to know a box as a `rect`, two
    /// different answers in the corners.
    ///
    /// - **Words grow the ellipse by `√2`, not by half an edge.** PGF multiplies
    ///   each half-axis by `1.4142136`, so the four corners of the words' frame
    ///   lie on the curve; an ellipse built like a `rect` cuts them off. A
    ///   written `size=` is exact, and then the question is whether those corners
    ///   are inside the curve — not whether they are inside the box.
    /// - **A hang word names a point on the border, not a corner of the box.**
    ///   `anchor=north_east` puts the curve's north-east point on the coordinate,
    ///   the same point `(e.north_east)` reads back (`Shape::anchor`), so the two
    ///   readers of that word still agree.
    pub(super) fn oval_corners(
        &mut self,
        pts: &[Coord],
        fit: bool,
        k: &BoxKeys,
        at: At,
    ) -> Option<(P, P)> {
        if fit {
            return self.rect_corners(pts, fit, k, at);
        }
        let mut box_keys = *k;
        // With a size written, the words are asked about below, against the
        // curve the size gives; the box test would be a weaker question with a
        // wrong sentence attached.
        box_keys.node = if k.size.is_some() {
            None
        } else {
            k.node.map(|(w, h)| (w * OVAL_GROW, h * OVAL_GROW))
        };
        box_keys.hang = Some(Hang::Corner(0.0, 0.0));
        let (mut a, mut b) = self.rect_corners(pts, false, &box_keys, at)?;
        let (sx, sy) = k.hang_pair(b.y - a.y);
        if sx != 0.0 || sy != 0.0 {
            // A corner hangs the *curve* by that corner, which is outside the
            // frame the corners gave; a side or a baseline hangs by a point
            // that is on the frame already.
            let corner =
                matches!(k.hang, Some(Hang::Corner(cx, cy)) if cx != 0.0 && cy != 0.0);
            let f = if corner { CORNER_RAY } else { 1.0 };
            let dx = sx * f * (b.x - a.x) / 2.0;
            let dy = sy * f * (b.y - a.y) / 2.0;
            a = P::new(a.x - dx, a.y - dy);
            b = P::new(b.x - dx, b.y - dy);
        }
        if let Some((tw, th)) = k.node {
            let (rx, ry) = ((b.x - a.x) / 2.0, (b.y - a.y) / 2.0);
            if rx > 0.0 && ry > 0.0 {
                let (u, v) = (tw / 2.0 / rx, th / 2.0 / ry);
                if u * u + v * v > 1.0 + 1e-4 {
                    self.note(
                        at,
                        format!(
                            "字放不进 {}×{} 的椭圆：四角要落在曲线上，它要 {}×{}（四边各留 \
                             `inset=`）；改 `size=` 或缩 `font=`",
                            fmt_num(b.x - a.x),
                            fmt_num(b.y - a.y),
                            fmt_num(tw * OVAL_GROW),
                            fmt_num(th * OVAL_GROW)
                        ),
                    );
                    return None;
                }
            }
        }
        Some((a, b))
    }

    /// The box a polygon stands in: the same three ways to know a box as a
    /// `rect`, with two differences.
    ///
    /// - **Words grow the box by the polygon's own rule** ([`poly_grow`]). A
    ///   written `size=` is exact, and then the question is whether the words
    ///   are inside the polygon, not whether they are inside the box around it.
    /// - **A compass word hangs the box by the border, not by the corner.** The
    ///   corner of the box is outside a diamond and a triangle, so
    ///   `anchor=east` puts where the horizontal ray leaves the slant on the
    ///   coordinate. The baseline and midline words hang by the line they name,
    ///   which is inside the shape and unchanged.
    pub(super) fn poly_corners(
        &mut self,
        pts: &[Coord],
        fit: bool,
        k: &BoxKeys,
        kind: ShapeKind,
        at: At,
    ) -> Option<(P, P)> {
        if fit {
            return self.rect_corners(pts, fit, k, at);
        }
        let mut box_keys = *k;
        // A written size asks its own question below; the frame test `rect` does
        // would be a weaker question with a wrong sentence attached.
        box_keys.node = if k.size.is_some() {
            None
        } else {
            k.node.map(|(w, h)| poly_grow(kind, w, h))
        };
        box_keys.hang = Some(Hang::Corner(0.0, 0.0));
        let (mut a, mut b) = self.rect_corners(pts, false, &box_keys, at)?;
        let tilt = k.border.unwrap_or(0.0);
        let half = ((b.x - a.x) / 2.0, (b.y - a.y) / 2.0);
        let (border, n) = poly(kind, half, tilt);
        let (sx, sy) = k.hang_pair(b.y - a.y);
        if sx != 0.0 || sy != 0.0 {
            let (fx, fy) = match k.hang {
                // A baseline or midline word keeps its height and travels
                // sideways, so on a polygon it lands where that horizontal ray
                // leaves the border — the same point `(名字.base_east)` is.
                Some(Hang::Base(_)) | Some(Hang::Mid(_)) => {
                    ShapeKind::leave(&border[..n], (0.0, sy), (sx, 0.0))
                        .unwrap_or((sx, sy))
                }
                _ => ShapeKind::reach(&border[..n], (sx, sy)),
            };
            let dx = fx * (b.x - a.x) / 2.0;
            let dy = fy * (b.y - a.y) / 2.0;
            a = P::new(a.x - dx, a.y - dy);
            b = P::new(b.x - dx, b.y - dy);
        }
        if let (Some((tw, th)), Some(_)) = (k.node, k.size) {
            let (rx, ry) = ((b.x - a.x) / 2.0, (b.y - a.y) / 2.0);
            if rx > 0.0 && ry > 0.0 {
                // A hair inside, so a box the author sized to touch still fits.
                // The check is against the border as the box built it, before
                // `borderrotate=` turned it: a turn is a choice about the
                // picture, and what `size=` promises is the box.
                let (flat, m) = poly(kind, half, 0.0);
                let f = 1.0 - 1e-4;
                let inside = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .iter()
                    .all(|&(qx, qy)| {
                        ShapeKind::holds(
                            &flat[..m],
                            (qx * f * tw / 2.0 / rx, qy * f * th / 2.0 / ry),
                        )
                    });
                if !inside {
                    let (nw, nh) = poly_grow(kind, tw, th);
                    self.note(
                        at,
                        format!(
                            "字放不进 {}×{} 的{}：它要 {}×{}（四角都在里的最小框）；改 `size=` \
                             或缩 `font=`",
                            fmt_num(b.x - a.x),
                            fmt_num(b.y - a.y),
                            shape_word(kind),
                            fmt_num(nw),
                            fmt_num(nh)
                        ),
                    );
                    return None;
                }
            }
        }
        Some((a, b))
    }

    /// The box that wraps a list of places, in the statement's own space.
    ///
    /// Every item contributes the corners it occupies, pulled back through the
    /// frame: a frame inside a turned `group` therefore hugs along the group's
    /// own axes and turns with it (`docs/DESIGN.md`).
    pub(super) fn fit_corners(
        &mut self,
        pts: &[Coord],
        pad: f32,
        at: At,
    ) -> Option<(P, P)> {
        let mut b: Option<(P, P)> = None;
        for c in pts {
            for p in self.item_corners(c, at)? {
                match &mut b {
                    None => b = Some((p, p)),
                    Some((lo, hi)) => {
                        lo.x = lo.x.min(p.x);
                        lo.y = lo.y.min(p.y);
                        hi.x = hi.x.max(p.x);
                        hi.y = hi.y.max(p.y);
                    }
                }
            }
        }
        let (mut lo, mut hi) = b?;
        let (w, h) = (hi.x - lo.x, hi.y - lo.y);
        // `pad` is a length, not a coordinate: like `corner` it keeps its number
        // when a group is scaled, so it is divided by the scale to travel in a
        // frame that will multiply it back.
        let d = pad / at.xf.s.abs();
        lo = P::new(lo.x - d, lo.y - d);
        hi = P::new(hi.x + d, hi.y + d);
        if hi.x < lo.x || hi.y < lo.y {
            self.note(
                at,
                format!(
                    "`pad={}` 把框收反了：围出来的东西只有 {}×{}",
                    fmt_num(pad),
                    fmt_num(w),
                    fmt_num(h)
                ),
            );
            return None;
        }
        Some((lo, hi))
    }

    /// The corners one `fit` item contributes, in the statement's own space.
    ///
    /// A named shape contributes four; everything else is one point — including
    /// `(名字.center)` and `(路径名, t)`, which are coordinates and not shapes
    /// (`docs/DESIGN.md`).
    pub(super) fn item_corners(&mut self, c: &Coord, at: At) -> Option<Vec<P>> {
        if let Coord::Named(name) = c {
            match self.place_of(name) {
                Some(Place::Shape(s)) => {
                    let (cx, cy) = (s.center.x, s.center.y);
                    // The box's four corners, and whatever the border puts
                    // outside them: a trapezium's base hangs wider than the
                    // box it was given. `fit` covers what is on the page, so
                    // it takes the union and stays the bigger frame.
                    let mut b = Bounds::point(P::new(cx, cy));
                    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    {
                        b.include(P::new(
                            cx + sx * s.u.0 + sy * s.v.0,
                            cy + sx * s.u.1 + sy * s.v.1,
                        ));
                    }
                    let e = s.extent();
                    b.include(e.min);
                    b.include(e.max);
                    return Some(vec![
                        at.xf.unapply(b.min),
                        at.xf.unapply(P::new(b.max.x, b.min.y)),
                        at.xf.unapply(b.max),
                        at.xf.unapply(P::new(b.min.x, b.max.y)),
                    ]);
                }
                Some(Place::Point(_)) => {}
                None => {
                    if self.paths.contains_key(name) {
                        self.note(
                            at,
                            format!("`{name}` 是一条线，没有外框；`fit` 围的是点与形状"),
                        );
                        return None;
                    }
                    // A name nobody wrote falls through to `local_maybe`, which
                    // says so in the writer's voice.
                }
            }
        }
        let p = self.local_maybe(c, at)?;
        Some(vec![p])
    }

    /// `phase=`: where the lattice is pinned along both axes.
    ///
    /// The default is PGF's: on this statement's own origin, so that the lines
    /// are the multiples of the step (`pgfcorepathconstruct.code.tex:1150-1156`).
    /// `corner` pins the first line to the near corner instead, which frames a
    /// data box whose corner is not a multiple of the step.
    pub(super) fn grid_phase(&mut self, keys: &mut Keys) -> Phase {
        let Some(k) = keys.take("phase") else {
            return Phase::Origin;
        };
        match k.value {
            Some(Value::Ident(word)) => match word.as_str() {
                "origin" => Phase::Origin,
                "corner" => Phase::Corner,
                _ => {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`phase={word}` 不认识；有两个：`origin`（连上原点，与 TikZ 一样）\
                             与 `corner`（贴着两个角的最小值）"
                        ),
                    });
                    Phase::Origin
                }
            },
            _ => {
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`phase=` 要一个词：`origin` 或 `corner`".to_string(),
                });
                Phase::Origin
            }
        }
    }

    /// The first line of one axis and how many there are, or a diagnostic.
    ///
    /// A step that leaves fewer than two lines is not a lattice, and one that
    /// makes thousands is shot noise — both are said here instead of drawn.
    pub(super) fn grid_steps(
        &mut self,
        lo: f32,
        hi: f32,
        step: f32,
        phase: Phase,
        axis: &str,
        line: u32,
    ) -> Option<(f32, i32)> {
        // PGF's first line: the integer part of `lo / step`, then one step up
        // if that landed below the corner — `\divide` truncates toward zero,
        // which for a negative quotient is already a rounding up
        // (`pgfcorepathconstruct.code.tex:1150-1156`). `phase=corner` simply
        // starts at the corner.
        let start = match phase {
            Phase::Origin => {
                let k = ((lo - GRID_TOL) / step).ceil() * step;
                // `ceil` of a small negative number is -0, and a stamp of `-0`
                // in the SVG is a different byte from `0`.
                if k == 0.0 { 0.0 } else { k }
            }
            Phase::Corner => lo,
        };
        let count = ((hi + GRID_TOL - start) / step).floor() + 1.0;
        if count < 2.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`grid` 的 `step=` 太大：{axis} 向从 {lo} 到 {hi} 只落得下 {} 条线，\
                     不成网格；把 `step=` 调小，或者让框多跨一格",
                    count.max(0.0)
                ),
            });
            return None;
        }
        if count > GRID_MAX as f32 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`grid` 太密：{axis} 向会有 {count} 条线，上限是 {GRID_MAX}；把 `step=` 调大"
                ),
            });
            return None;
        }
        Some((start, count as i32))
    }
}
