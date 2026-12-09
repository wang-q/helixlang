//! AST → IR: style resolution, group transforms, named points.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::font::{Face, Font};
use crate::ir::{
    ANCHORS, Anchor, Arrow, Bounds, Cap, Figure, Item, MathStyle, P, Place, Rgba, Seg,
    Shape, Style,
};
use crate::{geom, math, palette, parse, vars};
use parse::{Coord, Diag, Key, Stmt, Value, nearest};

/// A grid line that lands within this of the far corner counts as on it: the
/// last line is eleven additions of `step`, not exactly the corner.
const GRID_TOL: f32 = 1e-3;

/// Past this many lines on one axis the lattice is shot noise, not a figure.
const GRID_MAX: i32 = 2048;

/// Compiles a figure source into the IR. Reports every error it finds.
///
/// A figure with no variables is compiled as it stands; one that names values
/// the caller has to supply goes through [`compile_with`].
pub fn compile(src: &str) -> Result<Figure, Vec<Diag>> {
    compile_with(src, &vars::Vars::new())
}

/// Compiles a figure source with every `$name` filled in from `vars`.
///
/// The binding happens on the source, before the parser sees it — a variable
/// is a name for a literal, not an expression (see [`crate::vars`]). Line
/// numbers survive it, so a diagnostic still points where the author was
/// looking.
pub fn compile_with(src: &str, vars: &vars::Vars) -> Result<Figure, Vec<Diag>> {
    compile_with_font(src, vars, Font::builtin())
}

/// Compiles a figure source with `vars`, measuring every run in `font`.
///
/// This is the entry a view uses: it hands in the face it actually draws with,
/// so the bounds the figure reports are the bounds on screen.
pub fn compile_with_font(
    src: &str,
    vars: &vars::Vars,
    font: &Font,
) -> Result<Figure, Vec<Diag>> {
    let (src, lets) = crate::vars::substitute_lets_with(src, vars, font)?;
    let stmts = parse::parse(&src)?;
    let mut compiler = Compiler::default();
    compiler.declare(&stmts);
    compiler.collect(&stmts, Xf::IDENTITY);
    compiler.emit_all(&stmts, Xf::IDENTITY, font);
    if !compiler.diags.is_empty() {
        return Err(compiler.diags);
    }
    let bounds =
        bounds_of(&compiler.items, font).unwrap_or(Bounds::point(P::new(0.0, 0.0)));
    Ok(Figure {
        items: compiler.items,
        names: compiler.names,
        bounds,
        splits: compiler.splits,
        lets,
        font: Arc::new(font.clone()),
    })
}

/// A figure from items a caller built itself, bounded the way the parser bounds
/// a file's.
///
/// The bounds are not decoration: the SVG writer makes its `viewBox` from them,
/// and a reader that fits the figure into a slot needs them too. Going through
/// the same pass means a drawn figure and a parsed one are the same kind of
/// object, which is the point of having the IR in the first place.
pub fn figure_of(items: Vec<Item>) -> Figure {
    figure_of_with(items, Font::builtin())
}

/// [`figure_of`] measuring every run in `font`.
pub fn figure_of_with(items: Vec<Item>, font: &Font) -> Figure {
    let bounds = bounds_of(&items, font).unwrap_or(Bounds::point(P::new(0.0, 0.0)));
    Figure {
        items,
        names: BTreeMap::new(),
        bounds,
        splits: Vec::new(),
        // Items a caller built itself have no page behind them, so there is
        // nothing to read back.
        lets: BTreeMap::new(),
        font: Arc::new(font.clone()),
    }
}

/// The union of every item's bounds, measured in `font`.
fn bounds_of(items: &[Item], font: &Font) -> Option<Bounds> {
    let mut bounds: Option<Bounds> = None;
    for item in items {
        if let Some(b) = item_bounds(item, font) {
            match &mut bounds {
                Some(acc) => {
                    acc.include(b.min);
                    acc.include(b.max);
                }
                None => bounds = Some(b),
            }
        }
    }
    bounds
}

/// Translate, rotate and uniformly scale. Groups compose these; nothing else
/// does, so a `circle` stays a circle.
#[derive(Clone, Copy)]
struct Xf {
    tx: f32,
    ty: f32,
    cos: f32,
    sin: f32,
    s: f32,
}

impl Xf {
    const IDENTITY: Xf = Xf {
        tx: 0.0,
        ty: 0.0,
        cos: 1.0,
        sin: 0.0,
        s: 1.0,
    };

    fn apply(self, p: P) -> P {
        let x = p.x * self.s;
        let y = p.y * self.s;
        P::new(
            self.tx + x * self.cos - y * self.sin,
            self.ty + x * self.sin + y * self.cos,
        )
    }

    /// The point in the frame `self` maps from: coordinates that names live in
    /// are world coordinates, and an operator such as `-|` works on the numbers
    /// the author wrote, which are the ones before this transform.
    fn unapply(self, p: P) -> P {
        let x = p.x - self.tx;
        let y = p.y - self.ty;
        P::new(
            (x * self.cos + y * self.sin) / self.s,
            (-x * self.sin + y * self.cos) / self.s,
        )
    }

    /// `self` first, then `outer`.
    fn then(self, outer: Xf) -> Xf {
        let t = outer.apply(P::new(self.tx, self.ty));
        Xf {
            tx: t.x,
            ty: t.y,
            cos: outer.cos * self.cos - outer.sin * self.sin,
            sin: outer.sin * self.cos + outer.cos * self.sin,
            s: outer.s * self.s,
        }
    }

    fn degrees(self) -> f32 {
        self.sin.atan2(self.cos).to_degrees()
    }
}

#[derive(Default)]
struct Compiler {
    names: BTreeMap<String, Place>,
    /// Named paths, in world space, for `(name, t)` coordinates. A second table
    /// on purpose: a path is a shape, a point is a place, and one name may not
    /// stand for both.
    paths: BTreeMap<String, geom::Path>,
    styles: Vec<BTreeMap<String, Vec<Key>>>,
    items: Vec<Item>,
    diags: Vec<Diag>,
    /// The layer being filled, where it started, and where the ones before it
    /// ended.
    layer: u32,
    layer_start: usize,
    splits: Vec<usize>,
    /// How deep in `group { … }` the compiler is; `layer` is only legal at 1.
    depth: u32,
    /// Every word a name was given to, with the line and the statement that
    /// claimed it. One table for points and shapes: a name is one thing.
    declared: BTreeMap<String, (u32, &'static str)>,
}

impl Compiler {
    /// Pass zero: who claimed which word.
    ///
    /// TikZ lets a later `\xdef` overwrite an earlier name, and the figure goes
    /// on drawing — with one shape where the author meant two. A word that is
    /// already taken is reported where the second one is written, which is the
    /// only place the mistake can be seen.
    fn declare(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            if let Stmt::Group { body, .. } = stmt {
                self.declare(body);
            }
            let (name, what) = match stmt {
                Stmt::Point { name, .. } => (Some(name.as_str()), "point"),
                Stmt::Rect { keys, .. } => (keyed_name(keys), "rect"),
                Stmt::Circle { keys, .. } => (keyed_name(keys), "circle"),
                _ => (None, ""),
            };
            let Some(name) = name else {
                continue;
            };
            match self.declared.get(name) {
                Some((line, first)) => self.diags.push(Diag {
                    line: stmt.line(),
                    col: 1,
                    msg: format!(
                        "名字 `{name}` 已经有主：第 {line} 行的 `{first}` 用了它"
                    ),
                }),
                None => {
                    self.declared.insert(name.to_string(), (stmt.line(), what));
                }
            }
        }
    }

    /// Pass one: every `point` and every named path, in world space. Names are
    /// usable before they are written, which is what makes a figure read
    /// top-down; a point may sit on a path and a path may end on a point, so one
    /// sweep resolves one link of either chain — sweep until neither table moves.
    ///
    /// The number of `point` and named-path statements bounds the rounds: a chain
    /// can be no longer than the things it runs through.
    fn collect(&mut self, stmts: &[Stmt], xf: Xf) {
        for _ in 0..=point_count(stmts) + path_count(stmts) {
            let before = (self.names.clone(), self.paths.clone());
            self.collect_pass(stmts, xf);
            self.collect_paths(stmts, xf);
            if self.names == before.0 && self.paths == before.1 {
                return;
            }
        }
    }

    fn collect_pass(&mut self, stmts: &[Stmt], xf: Xf) {
        for stmt in stmts {
            match stmt {
                Stmt::Point { at, name, .. } => {
                    let Some(p) = self.silent_point(at, xf) else {
                        continue;
                    };
                    self.names.insert(name.clone(), Place::Point(p));
                }
                Stmt::Rect { a, b, keys, .. } => {
                    let Some(name) = keyed_name(keys) else {
                        continue;
                    };
                    let (Some(pa), Some(pb)) =
                        (self.silent_local(a, xf), self.silent_local(b, xf))
                    else {
                        continue;
                    };
                    // Two opposite corners hold everything the anchors need: the
                    // middle, and half of each edge as a world vector. Reading
                    // them in local space is what makes a turned group turn the
                    // anchors with the shape.
                    let center = P::new((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0);
                    let c = xf.apply(center);
                    let u =
                        xf.apply(P::new(center.x + (pb.x - pa.x).abs() / 2.0, center.y));
                    let v =
                        xf.apply(P::new(center.x, center.y + (pb.y - pa.y).abs() / 2.0));
                    let shape = Shape {
                        center: c,
                        u: (u.x - c.x, u.y - c.y),
                        v: (v.x - c.x, v.y - c.y),
                    };
                    self.names.insert(name.to_string(), Place::Shape(shape));
                }
                Stmt::Circle {
                    center, r, keys, ..
                } => {
                    let Some(name) = keyed_name(keys) else {
                        continue;
                    };
                    let Some(c) = self.silent_point(center, xf) else {
                        continue;
                    };
                    // A circle has no width and height apart: both vectors are
                    // the radius, so `east` lands on the rim and not on the
                    // corner of a box that contains it.
                    let e = xf.apply(P::new(c.x + r, c.y));
                    let n = xf.apply(P::new(c.x, c.y + r));
                    let shape = Shape {
                        center: c,
                        u: (e.x - c.x, e.y - c.y),
                        v: (n.x - c.x, n.y - c.y),
                    };
                    self.names.insert(name.to_string(), Place::Shape(shape));
                }
                Stmt::Group { keys, body, .. } => {
                    self.collect_pass(body, self.group_xf(keys, xf));
                }
                _ => {}
            }
        }
    }

    /// Every stroke that carries `name=`: the same four shapes `arrow` accepts,
    /// because a name names a stroke with two ends and a length to walk.
    fn collect_paths(&mut self, stmts: &[Stmt], xf: Xf) {
        for stmt in stmts {
            if let Stmt::Group { keys, body, .. } = stmt {
                self.collect_paths(body, self.group_xf(keys, xf));
                continue;
            }
            if let Stmt::Line { closed: true, .. } = stmt {
                continue;
            }
            let Some(name) = path_name(stmt) else {
                continue;
            };
            let Some(item) = self.stroke_item(stmt, xf) else {
                continue;
            };
            if let Some(path) = geom::resolve(&item) {
                self.paths.insert(name.to_string(), path);
            }
        }
    }

    /// The transform a `group` adds. Keys that cannot be read yet count as zero
    /// here: this pass only needs a number to place later statements, and the
    /// emit pass reports what is actually wrong.
    fn group_xf(&self, keys: &[Key], xf: Xf) -> Xf {
        let mut sink = Vec::new();
        let mut k = Keys::new(keys.to_vec());
        let at = k.coord("at", &mut sink);
        let rotate = k.num("rotate", &mut sink).unwrap_or(0.0);
        let scale = k.num("scale", &mut sink).unwrap_or(1.0);
        let origin = at
            .as_ref()
            .and_then(|c| self.silent_point(c, xf))
            .unwrap_or(P::new(0.0, 0.0));
        let inner = Xf {
            tx: origin.x,
            ty: origin.y,
            cos: rotate.to_radians().cos(),
            sin: rotate.to_radians().sin(),
            s: scale,
        };
        inner.then(xf)
    }

    /// The `corner=` a stroke statement will be drawn with, read without
    /// reporting anything: the collect pass runs before diagnostics are worth
    /// raising, and the emit pass repeats the reading with a voice.
    ///
    /// A corner may come from a `style=`, so the style chain is followed here as
    /// well — first match wins, the same order `Keys::take` uses, or a label on
    /// the path would sit on a line the figure does not draw.
    fn silent_corner(&self, keys: &[Key]) -> f32 {
        self.corner_in(keys, 0).unwrap_or(0.0).max(0.0)
    }

    fn corner_in(&self, keys: &[Key], depth: usize) -> Option<f32> {
        if let Some(d) = keys.iter().find_map(|k| match (k.name.as_str(), &k.value) {
            ("corner", Some(Value::Num(n))) => Some(*n as f32),
            _ => None,
        }) {
            return Some(d);
        }
        if depth > 8 {
            return None;
        }
        keys.iter().find_map(|k| match (k.name.as_str(), &k.value) {
            ("style", Some(Value::Ident(name))) => self
                .lookup_style(name)
                .and_then(|def| self.corner_in(def, depth + 1)),
            _ => None,
        })
    }

    /// A coordinate, or `None` when it names something not collected yet. Silent:
    /// this pass runs before the tables are complete, so a miss is either a later
    /// round's job or the emit pass's error to report.
    fn silent_point(&self, c: &Coord, xf: Xf) -> Option<P> {
        match c {
            Coord::Abs(x, y) => Some(xf.apply(P::new(*x, *y))),
            Coord::Named(n) => self.names.get(n).map(Place::at),
            Coord::Anchor { name, anchor } => {
                self.names.get(name).and_then(|place| match place {
                    Place::Shape(s) => s.anchor(anchor),
                    Place::Point(_) => None,
                })
            }
            Coord::OnPath { name, t } => self
                .paths
                .get(name)
                .and_then(|p| geom::at(p, *t))
                .map(|h| h.p),
            Coord::Derived { .. } => Some(xf.apply(self.silent_local(c, xf)?)),
        }
    }

    /// The same coordinate, in the frame the operators work in. A name holds a
    /// world point, so it is pulled back through `xf` before its x or its y is
    /// borrowed; a literal pair was written in this frame already.
    fn silent_local(&self, c: &Coord, xf: Xf) -> Option<P> {
        match c {
            Coord::Abs(x, y) => Some(P::new(*x, *y)),
            Coord::Named(n) => self.names.get(n).map(|p| xf.unapply(p.at())),
            Coord::Anchor { name, anchor } => self
                .names
                .get(name)
                .and_then(|place| match place {
                    Place::Shape(s) => s.anchor(anchor),
                    Place::Point(_) => None,
                })
                .map(|p| xf.unapply(p)),
            Coord::OnPath { name, t } => self
                .paths
                .get(name)
                .and_then(|p| geom::at(p, *t))
                .map(|h| xf.unapply(h.p)),
            Coord::Derived { base, ops } => {
                let mut p = self.silent_local(base, xf)?;
                for op in ops {
                    p = self.silent_op(op, p, xf)?;
                }
                Some(p)
            }
        }
    }

    fn silent_op(&self, op: &parse::Op, p: P, xf: Xf) -> Option<P> {
        Some(match op {
            parse::Op::Across(c) => {
                let o = self.silent_local(c, xf)?;
                P::new(o.x, p.y)
            }
            parse::Op::Down(c) => {
                let o = self.silent_local(c, xf)?;
                P::new(p.x, o.y)
            }
            parse::Op::Offset(dx, dy) => P::new(p.x + dx, p.y + dy),
            parse::Op::Partway(t, c) => {
                let o = self.silent_local(c, xf)?;
                P::new(p.x + t * (o.x - p.x), p.y + t * (o.y - p.y))
            }
        })
    }

    /// The shape a stroke statement draws, with a thrown-away style: geometry
    /// only, for the path table.
    fn stroke_item(&self, stmt: &Stmt, xf: Xf) -> Option<Item> {
        let style = Style::default();
        match stmt {
            Stmt::Line {
                pts, closed, keys, ..
            } => {
                let pts: Vec<P> = pts
                    .iter()
                    .map(|c| self.silent_point(c, xf))
                    .collect::<Option<_>>()?;
                // A corner changes the geometry the path table reports, so it
                // has to be read here too — otherwise a label at `(name, 0.5)`
                // would sit on the sharp polyline the figure does not draw.
                // A corner that does not fit is left sharp: the emit pass is
                // where it becomes a diagnostic.
                let corner = self.silent_corner(keys);
                if corner > 0.0
                    && pts.len() >= 2
                    && let Ok((start, segs)) = geom::rounded(&pts, *closed, corner)
                {
                    return Some(Item::Path {
                        start,
                        segs,
                        closed: *closed,
                        style,
                    });
                }
                Some(Item::Line {
                    pts,
                    closed: *closed,
                    style,
                })
            }
            Stmt::Curve { pts, .. } => {
                let p: Vec<P> = pts
                    .iter()
                    .map(|c| self.silent_point(c, xf))
                    .collect::<Option<_>>()?;
                Some(Item::Curve {
                    p0: p[0],
                    c1: p[1],
                    c2: p[2],
                    p3: p[3],
                    style,
                })
            }
            Stmt::Bend { from, to, lift, .. } => {
                let a = self.silent_point(from, xf)?;
                let b = self.silent_point(to, xf)?;
                let (c1, c2) = bend_controls(a, b, *lift);
                Some(Item::Curve {
                    p0: a,
                    c1,
                    c2,
                    p3: b,
                    style,
                })
            }
            Stmt::Arc {
                center,
                r,
                from,
                to,
                ..
            } => {
                let c = self.silent_point(center, xf)?;
                Some(Item::Arc {
                    center: c,
                    r: *r * xf.s,
                    from: *from + xf.degrees(),
                    to: *to + xf.degrees(),
                    style,
                })
            }
            _ => None,
        }
    }

    fn emit_all(&mut self, stmts: &[Stmt], xf: Xf, font: &Font) {
        self.styles.push(BTreeMap::new());
        self.depth += 1;
        for stmt in stmts {
            self.emit(stmt, xf, font);
        }
        self.depth -= 1;
        self.styles.pop();
    }

    fn emit(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        match stmt {
            Stmt::Style { name, keys, .. } => {
                self.styles
                    .last_mut()
                    .expect("scope")
                    .insert(name.clone(), keys.clone());
            }
            Stmt::Layer { n, line, .. } => self.switch_layer(*n, *line),
            Stmt::Group { keys, body, .. } => {
                let line = stmt.line();
                let mut keys = self.keys(keys.clone());
                let at = keys.coord("at", &mut self.diags);
                let rotate = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
                let scale = keys.num("scale", &mut self.diags).unwrap_or(1.0);
                self.report_leftovers(&keys);
                let origin = at.map_or(P::new(0.0, 0.0), |c| self.point(&c, xf, line));
                let inner = Xf {
                    tx: origin.x,
                    ty: origin.y,
                    cos: rotate.to_radians().cos(),
                    sin: rotate.to_radians().sin(),
                    s: scale,
                };
                self.emit_all(body, inner.then(xf), font);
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
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`point`");
                self.names.insert(name.clone(), Place::Point(p));
                if *dot {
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

    fn emit_shape(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        match stmt {
            Stmt::Line {
                pts, closed, keys, ..
            } => {
                let line = stmt.line();
                let pts: Vec<P> = pts.iter().map(|c| self.point(c, xf, line)).collect();
                let mut keys = self.keys(keys.clone());
                // The name was read in the collect pass; take it so it is not
                // reported as a key this statement cannot use. A closed line has
                // no end to walk from, so it cannot carry one.
                let named = keys.take("name");
                if *closed && named.is_some() {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "闭合的 `line` 没有端点，取不了名字".into(),
                    });
                }
                let corner = self.corner(&mut keys, line);
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                let item = self.stroked(pts, *closed, corner, style, line);
                if *closed {
                    self.no_ends(&style, line, "闭合的 `line`");
                } else {
                    self.no_direction(&item, &style, line);
                }
                self.push(item);
            }
            Stmt::Curve { pts, keys, .. } => {
                let line = stmt.line();
                let p: Vec<P> = pts.iter().map(|c| self.point(c, xf, line)).collect();
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                let item = Item::Curve {
                    p0: p[0],
                    c1: p[1],
                    c2: p[2],
                    p3: p[3],
                    style,
                };
                self.no_direction(&item, &style, line);
                self.push(item);
            }
            Stmt::Bend {
                from,
                to,
                lift,
                keys,
                ..
            } => {
                let line = stmt.line();
                let a = self.point(from, xf, line);
                let b = self.point(to, xf, line);
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                let (c1, c2) = bend_controls(a, b, *lift);
                let item = Item::Curve {
                    p0: a,
                    c1,
                    c2,
                    p3: b,
                    style,
                };
                self.no_direction(&item, &style, line);
                self.push(item);
            }
            Stmt::Arc {
                center,
                r,
                from,
                to,
                keys,
                ..
            } => {
                let line = stmt.line();
                let c = self.point(center, xf, line);
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let style = self.resolve_style(&mut keys);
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
                        msg: "`arc` 不能同时写 `fill` 与 `arrow`：填充用弦收口，收口后没有端点；\
                              要箭头就只描边，要扇形就另写一条 `wedge`"
                            .into(),
                    });
                    return;
                }
                let from = from + xf.degrees();
                let item = Item::Arc {
                    center: c,
                    r: r * xf.s,
                    from,
                    to: from + span,
                    style,
                };
                self.no_direction(&item, &style, line);
                self.push(item);
            }
            Stmt::Wedge {
                center,
                inner,
                outer,
                from,
                to,
                keys,
                ..
            } => {
                let line = stmt.line();
                let c = self.point(center, xf, line);
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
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
                // degenerate path the browser silently drops.
                let span = (to - from).rem_euclid(360.0);
                if !(0.5..=359.5).contains(&span) {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg:
                            "`wedge` 要跨开一点：0.5° ≤ to − from ≤ 359.5°。整圈用两块拼"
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
            Stmt::Rect { a, b, keys, .. } => {
                let line = stmt.line();
                let pa = self.point(a, xf, line);
                let pb = self.point(b, xf, line);
                let mut keys = self.keys(keys.clone());
                // The name was read in the collect pass, as a shape: it keeps
                // its nine anchors and nothing else. Taking the key here keeps
                // it from being reported as one this statement cannot use.
                let _ = keys.take("name");
                let corner = self.corner(&mut keys, line);
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`rect`");
                if xf.sin.abs() > f32::EPSILON {
                    // A turned rectangle is no longer an axis-aligned box, and
                    // the two given corners are *opposite* ones: their min/max
                    // describes a different, smaller shape (28×28 at 30° came
                    // out 10×38). Four corners as one closed stroke keep it. The
                    // corners have to be read in local space, which a named
                    // point no longer has — it was resolved to world space when
                    // it was defined.
                    match (a, b) {
                        (Coord::Abs(ax, ay), Coord::Abs(bx, by)) => {
                            let corners: Vec<P> = [
                                (*ax, *ay),
                                (*bx, *ay),
                                (*bx, *by),
                                (*ax, *by),
                            ]
                            .iter()
                            .map(|&(x, y)| xf.apply(P::new(x, y)))
                            .collect();
                            let item = self.stroked(corners, true, corner, style, line);
                            self.push(item);
                        }
                        _ => self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: "旋转的 group 里 rect 的两个角都要写绝对坐标：命名点已经是\
                                  世界坐标，转不回去了"
                                .into(),
                        }),
                    }
                } else {
                    self.push(Item::Rect {
                        min: P::new(pa.x.min(pb.x), pa.y.min(pb.y)),
                        max: P::new(pa.x.max(pb.x), pa.y.max(pb.y)),
                        radius: corner,
                        style,
                    });
                }
            }
            Stmt::Grid {
                a, b, step, keys, ..
            } => {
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
                        msg: "`grid` 是一组线，没有可填的面；要底色另写一条 `rect`"
                            .into(),
                    });
                }
                while let Some(k) = keys.take("name") {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`grid` 是一组线，没有单一的路径名可用".into(),
                    });
                }
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`grid`");

                // The lattice is phased on the lower corner, not on the canvas
                // origin: a data box starts wherever the author put it, and an
                // origin phase would leave the frame's left edge without a line.
                let turned = xf.sin.abs() > f32::EPSILON;
                let (lo, hi, step) = if turned {
                    match (a, b) {
                        (Coord::Abs(ax, ay), Coord::Abs(bx, by)) => (
                            P::new(ax.min(*bx), ay.min(*by)),
                            P::new(ax.max(*bx), ay.max(*by)),
                            *step,
                        ),
                        _ => {
                            self.diags.push(Diag {
                                line,
                                col: 1,
                                msg: "旋转的 group 里 grid 的两个角都要写绝对坐标：命名点已经\
                                      是世界坐标，转不回去了"
                                    .into(),
                            });
                            return;
                        }
                    }
                } else {
                    let pa = self.point(a, xf, line);
                    let pb = self.point(b, xf, line);
                    (
                        P::new(pa.x.min(pb.x), pa.y.min(pb.y)),
                        P::new(pa.x.max(pb.x), pa.y.max(pb.y)),
                        (step.0 * xf.s, step.1 * xf.s),
                    )
                };
                let span = (hi.x - lo.x, hi.y - lo.y);
                if step.0 <= 0.0 || step.1 <= 0.0 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!(
                            "`grid` 的 `step=` 要大于 0，这里 {}",
                            step.0.min(step.1)
                        ),
                    });
                    return;
                }
                if span.0 <= 0.0 || span.1 <= 0.0 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`grid` 的两个角点在 x 和 y 上都要有跨度，否则没有网格可画"
                            .into(),
                    });
                    return;
                }
                let (Some(nx), Some(ny)) = (
                    self.grid_steps(span.0, step.0, "x", line),
                    self.grid_steps(span.1, step.1, "y", line),
                ) else {
                    return;
                };
                let place = |x: f32, y: f32| {
                    if turned {
                        xf.apply(P::new(x, y))
                    } else {
                        P::new(x, y)
                    }
                };
                for k in 0..=nx {
                    let x = lo.x + k as f32 * step.0;
                    self.push(Item::Line {
                        pts: vec![place(x, lo.y), place(x, hi.y)],
                        closed: false,
                        style,
                    });
                }
                for k in 0..=ny {
                    let y = lo.y + k as f32 * step.1;
                    self.push(Item::Line {
                        pts: vec![place(lo.x, y), place(hi.x, y)],
                        closed: false,
                        style,
                    });
                }
            }
            Stmt::Circle {
                center, r, keys, ..
            } => {
                let line = stmt.line();
                let c = self.point(center, xf, line);
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`circle`");
                self.push(Item::Circle {
                    center: c,
                    r: r * xf.s,
                    style,
                });
            }
            Stmt::Text { at, text, keys, .. } => {
                let line = stmt.line();
                let (pos, tangent) = self.place(at, xf, line);
                let mut keys = self.keys(keys.clone());
                self.no_opacity(&mut keys, "`text`");
                let anchor = keys.anchor(&mut self.diags);
                let valign = keys.valign(&mut self.diags);
                // `size` is a typographic length, not a geometric one: a group's
                // `scale` moves the point the text sits on, never how big it is.
                let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
                let mono = keys.flag("mono", &mut self.diags);
                let color = keys
                    .color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
                let rotate = keys.num("rotate", &mut self.diags);
                let sloped = keys.flag("sloped", &mut self.diags);
                let above = keys.num("above", &mut self.diags);
                let below = keys.num("below", &mut self.diags);
                // Both of these are the path speaking: an angle and a side only
                // exist on a path, and each has exactly one way to be said.
                if sloped && rotate.is_some() {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`sloped` 与 `rotate=` 只能写一个".into(),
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
                        msg: "`sloped` / `above=` / `below=` 要配 `(路径名, t)` 坐标"
                            .into(),
                    });
                }
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`text`");
                let face = if mono { Face::Mono } else { Face::Ui };
                // The point a run is placed on is its baseline; a figure that
                // is laid out in rows thinks in the middle of a line, and the
                // distance between the two is the face's own numbers.
                let mut pos = P::new(pos.x, pos.y + valign.shift(face, size, font));
                let mut rotate = rotate.unwrap_or(0.0);
                // A point on a path is already in world space, `group` included,
                // so the group's own turn is not added on top. The normal is the
                // one to the left of travel, which is "above" a stroke that runs
                // from left to right.
                let turn = if let Some((tx, ty)) = tangent {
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
                self.push(Item::Text {
                    pos,
                    anchor,
                    text: text.clone(),
                    size,
                    color,
                    face,
                    rotate: rotate + turn,
                });
            }
            Stmt::Math {
                at, latex, keys, ..
            } => {
                let line = stmt.line();
                let pos = self.point(at, xf, line);
                let mut keys = self.keys(keys.clone());
                self.no_opacity(&mut keys, "`math`");
                let anchor = keys.anchor(&mut self.diags);
                let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
                let color = keys
                    .color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
                let inline = keys.flag("inline", &mut self.diags);
                let display = keys.flag("display", &mut self.diags);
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
                    Ok(set) => self.push(Item::Math {
                        pos,
                        anchor,
                        latex: latex.clone(),
                        size,
                        color,
                        style,
                        metrics: set.metrics,
                        parts: set.parts,
                    }),
                    Err(err) => self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!("公式排版失败：{err}"),
                    }),
                }
            }
            Stmt::Tree {
                at, newick, keys, ..
            } => {
                let line = stmt.line();
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_style(&mut keys);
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
                        msg: "`tree` 要一个 `depth=`：根到最深那片叶的横向距离"
                            .to_string(),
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
            Stmt::Group { .. }
            | Stmt::Point { .. }
            | Stmt::Style { .. }
            | Stmt::Layer { .. } => {}
        }
    }

    /// Moves to the next layer, cutting the drawing where the last one ended.
    ///
    /// Numbers go up by one and start at nought: the file reads back to front,
    /// because that is the order the marks are stacked in, and a layer that
    /// skipped a number would leave a slice of the stack nobody named.
    fn switch_layer(&mut self, n: u32, line: u32) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`layer` 只能在顶层用：group 里的图元跟着外面那一层走".to_string(),
            });
            return;
        }
        if n == self.layer {
            return;
        }
        if n == self.layer + 1 {
            // A layer with nothing in it is a depth the caller passes and
            // nothing is drawn at: the depth list and the file's layers would
            // stop lining up.
            if self.items.len() == self.layer_start {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "第 {} 层没有任何图元，`layer` 要从 0 起一层一层写",
                        self.layer
                    ),
                });
                return;
            }
            self.splits.push(self.items.len());
            self.layer = n;
            self.layer_start = self.items.len();
            return;
        }
        self.diags.push(Diag {
            line,
            col: 1,
            msg: format!(
                "层号要一个一个加：当前是第 {} 层，不能跳到第 {n} 层",
                self.layer
            ),
        });
    }

    /// Resolves one coordinate. `line` is the statement it came from: a missing
    /// name is reported there, not at a made-up position.
    fn point(&mut self, c: &Coord, xf: Xf, line: u32) -> P {
        match c {
            Coord::Abs(x, y) => xf.apply(P::new(*x, *y)),
            Coord::Named(name) => match self.names.get(name) {
                Some(place) => place.at(),
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!("没有叫 `{name}` 的点"),
                    });
                    P::new(0.0, 0.0)
                }
            },
            Coord::Anchor { name, anchor } => self.anchor_at(name, anchor, line),
            Coord::OnPath { name, t } => match self.on_path(name, *t, line) {
                Some(hit) => hit.p,
                None => P::new(0.0, 0.0),
            },
            // The operators work where the author wrote the numbers, so the whole
            // chain is computed in the statement's own frame and then placed —
            // which is why `(o -| p)` inside a turned group turns with it.
            Coord::Derived { base, ops } => {
                let mut p = self.local_point(base, xf, line);
                for op in ops {
                    p = match op {
                        parse::Op::Across(c) => {
                            let o = self.local_point(c, xf, line);
                            P::new(o.x, p.y)
                        }
                        parse::Op::Down(c) => {
                            let o = self.local_point(c, xf, line);
                            P::new(p.x, o.y)
                        }
                        parse::Op::Offset(dx, dy) => P::new(p.x + dx, p.y + dy),
                        parse::Op::Partway(t, c) => {
                            let o = self.local_point(c, xf, line);
                            P::new(p.x + t * (o.x - p.x), p.y + t * (o.y - p.y))
                        }
                    };
                }
                xf.apply(p)
            }
        }
    }

    /// One operator's right-hand side, in the frame the operators work in, with
    /// the missing-name errors reported at the statement.
    fn local_point(&mut self, c: &Coord, xf: Xf, line: u32) -> P {
        match c {
            Coord::Abs(x, y) => P::new(*x, *y),
            Coord::Named(name) => match self.names.get(name) {
                Some(place) => xf.unapply(place.at()),
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!("没有叫 `{name}` 的点"),
                    });
                    P::new(0.0, 0.0)
                }
            },
            Coord::Anchor { name, anchor } => {
                let p = self.anchor_at(name, anchor, line);
                xf.unapply(p)
            }
            Coord::OnPath { name, t } => match self.on_path(name, *t, line) {
                Some(hit) => xf.unapply(hit.p),
                None => P::new(0.0, 0.0),
            },
            Coord::Derived { .. } => xf.unapply(self.point(c, xf, line)),
        }
    }

    /// One of a shape's nine anchors, in world space, or a diagnostic saying
    /// what went wrong: no such name, a name that is a bare point, an anchor
    /// word that does not exist.
    fn anchor_at(&mut self, name: &str, anchor: &str, line: u32) -> P {
        let failed = |msg: String| Diag { line, col: 1, msg };
        match self.names.get(name) {
            None => {
                self.diags.push(failed(format!("没有叫 `{name}` 的点")));
                P::new(0.0, 0.0)
            }
            Some(Place::Point(_)) => {
                self.diags
                    .push(failed(format!("`{name}` 是一个点，没有方位")));
                P::new(0.0, 0.0)
            }
            Some(Place::Shape(s)) => match s.anchor(anchor) {
                Some(p) => p,
                None => {
                    let hint = nearest(anchor, &ANCHORS)
                        .map(|n| format!("，是不是 `{n}`"))
                        .unwrap_or_default();
                    self.diags.push(failed(format!(
                        "`{name}` 没有叫 `{anchor}` 的方位{hint}；方位有 {}",
                        ANCHORS.join(" ")
                    )));
                    P::new(0.0, 0.0)
                }
            },
        }
    }

    /// The point and unit direction at `t` of the named path. Reports a path that
    /// is not there, a `t` outside `0..=1`, and a path with no length to walk:
    /// a zero-length `line` has two ends but no fraction of the way between them.
    fn on_path(&mut self, name: &str, t: f32, line: u32) -> Option<geom::Hit> {
        let Some(path) = self.paths.get(name).cloned() else {
            // A named shape lives in the other table: it has anchors, not a
            // length to walk, so `(frame, 0.5)` is a different mistake from a
            // name that was never written.
            let msg = match self.names.get(name) {
                Some(Place::Shape(_)) => {
                    format!("`{name}` 是一个形状，只有方位，没有端点与参数")
                }
                _ => format!("没有叫 `{name}` 的路径"),
            };
            self.diags.push(Diag { line, col: 1, msg });
            return None;
        };
        if !(0.0..=1.0).contains(&t) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("路径参数要在 0 与 1 之间：`({name}, {t})`"),
            });
            return None;
        }
        let hit = geom::at(&path, t);
        if hit.is_none() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("路径 `{name}` 没有长度，量不到 `t`"),
            });
        }
        hit
    }

    /// Where a statement that may sit on a path puts its point, and the direction
    /// there when it does sit on one.
    fn place(&mut self, c: &Coord, xf: Xf, line: u32) -> (P, Option<(f32, f32)>) {
        match c {
            Coord::OnPath { name, t } => match self.on_path(name, *t, line) {
                Some(hit) => (hit.p, Some(hit.tangent)),
                None => (P::new(0.0, 0.0), None),
            },
            _ => (self.point(c, xf, line), None),
        }
    }

    fn resolve_style(&mut self, keys: &mut Keys) -> Style {
        let mut style = Style::default();
        apply_style_keys(&mut style, keys, &mut self.diags);
        style
    }

    /// Builds a key list, splicing the referenced styles in at the end so this
    /// statement's own keys win: `take` always finds the first match.
    fn keys(&mut self, items: Vec<Key>) -> Keys {
        let mut keys = Keys::new(items);
        self.expand_style(&mut keys, 0);
        keys
    }

    fn expand_style(&mut self, keys: &mut Keys, depth: usize) {
        let Some(k) = keys.take("style") else {
            return;
        };
        let Some(Value::Ident(name)) = k.value else {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`style=` 后面要一个样式的名字".to_string(),
            });
            return;
        };
        if depth > 8 {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("样式 `{name}` 引用了自己"),
            });
            return;
        }
        match self.lookup_style(&name).cloned() {
            Some(def) => {
                let mut inner = Keys::new(def);
                self.expand_style(&mut inner, depth + 1);
                keys.items.extend(inner.items);
            }
            None => self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("没有叫 `{name}` 的样式"),
            }),
        }
    }

    fn lookup_style(&self, name: &str) -> Option<&Vec<Key>> {
        self.styles.iter().rev().find_map(|scope| scope.get(name))
    }

    fn report_leftovers(&mut self, keys: &Keys) {
        for k in &keys.items {
            // Two different mistakes, two different sentences: a misspelling
            // wants the nearest name, while a real key that this statement does
            // not take wants to be told it is real. Without the split,
            // `line … color=border` answered "未知的键 `color`，是不是 `color`？"
            // -- the hint pointing at the word itself.
            let msg = if KEY_NAMES.contains(&k.name.as_str()) {
                format!("键 `{}` 不能用在这条语句上", k.name)
            } else {
                let hint = nearest(&k.name, &KEY_NAMES)
                    .map(|n| format!("，是不是 `{n}`？"))
                    .unwrap_or_default();
                format!("未知的键 `{}`{}", k.name, hint)
            };
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg,
            });
        }
    }

    /// Rejects `arrow` on a statement whose shape has no ends. The accepted
    /// shapes are open strokes: `line` (not closed), `curve`, `bend`, `arc`.
    /// This is checked after the style is resolved, so an `arrow` inherited
    /// through `style=` is caught too; `line` is this statement's own line even
    /// when the key itself came from the style.
    fn no_ends(&mut self, style: &Style, line: u32, subject: &str) {
        if !matches!(style.arrow, Arrow::No) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("{subject} 没有端点，画不了箭头"),
            });
        }
    }

    /// The turn an `arc` covers, in `0..360`. A full turn or more is reported
    /// rather than drawn: the SVG writer emits one `A`, and an `A` whose ends
    /// coincide is dropped whole by the browser (SVG 1.1 F.6.2) — a figure that
    /// compiles must not lose half of itself on the way out.
    ///
    /// The two overflows get one sentence each: `0 → 450` has nothing to do
    /// with a full circle, so the "use `circle`" line would be advice for a
    /// figure the author is not drawing.
    fn arc_span(&mut self, from: f32, to: f32, line: u32) -> Option<f32> {
        let delta = to - from;
        let msg = if delta.abs() == 360.0 {
            "整圈用 `circle`，或拆成两条 180° 的 `arc`"
        } else if delta.abs() > 360.0 {
            "一条 `arc` 只画不足一圈，拆成多条"
        } else {
            return Some(delta.rem_euclid(360.0));
        };
        self.diags.push(Diag {
            line,
            col: 1,
            msg: msg.into(),
        });
        None
    }

    /// How many steps one axis takes, or a diagnostic. A step that leaves only
    /// the corner line is not a lattice, and one that makes thousands is shot
    /// noise — both are said here instead of drawn.
    fn grid_steps(
        &mut self,
        span: f32,
        step: f32,
        axis: &str,
        line: u32,
    ) -> Option<i32> {
        let last = ((span + GRID_TOL) / step).floor();
        if last < 1.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`grid` 的 `step=` 太大：{axis} 向跨度 {span} 只放得下一条边线，不成网格"
                ),
            });
            return None;
        }
        if last > GRID_MAX as f32 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`grid` 太密：{axis} 向会有 {} 条线，上限是 {GRID_MAX}；把 `step=` 调大",
                    last + 1.0
                ),
            });
            return None;
        }
        Some(last as i32)
    }

    /// Rejects `arrow` on an open path with no length: the head would have no
    /// direction to point in, so it would be silently dropped.
    fn no_direction(&mut self, item: &Item, style: &Style, line: u32) {
        if matches!(style.arrow, Arrow::No) {
            return;
        }
        let Some(path) = geom::resolve(item) else {
            return;
        };
        if geom::length(&path) <= 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "这条路径没有长度，画不了箭头".into(),
            });
            return;
        }
        if style.stroke.is_none() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`arrow` 要开笔画（`stroke=`），它画在描边上".into(),
            });
        }
    }

    /// Rejects `opacity` where the statement already carries alpha in its
    /// colour: `text` and `math`. The key is real, so it would otherwise be
    /// resolved into a `Style` the statement never reads and silently vanish.
    fn no_opacity(&mut self, keys: &mut Keys, subject: &str) {
        if let Some(k) = keys.take("opacity") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "{subject} 没有 `opacity`：淡写用 `color=名字@0.4`，不出现就交空串"
                ),
            });
        }
    }

    fn push(&mut self, item: Item) {
        self.items.push(item);
    }

    /// `corner=`: how far each edge is cut back at a vertex — TikZ's *inset*,
    /// not a radius. On a right angle the two are the same number; on any other
    /// angle they are not, and the one that reads "how much of the corner is
    /// gone" is the one an author can measure.
    ///
    /// The number is **not** multiplied by `scale`: TikZ keeps the inset out of
    /// the transformation ("the inset is *not* scaled if you use a scaling
    /// option like `scale=2`", `pgfmanual-en-tikz-paths.tex:393`), so it belongs
    /// with `width` and `size`, not with the coordinates.
    ///
    /// A negative inset is not a corner anyone can ask for, so it is refused
    /// where it is written rather than read as zero and forgotten.
    fn corner(&mut self, keys: &mut Keys, line: u32) -> f32 {
        let Some(d) = keys.num("corner", &mut self.diags) else {
            return 0.0;
        };
        if d < 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`corner={}` 是切掉多少，不能是负数；尖角写 `corner=0` 或不写",
                    fmt_num(d)
                ),
            });
            return 0.0;
        }
        d
    }

    /// One stroke, rounded or not.
    ///
    /// `corner = 0` — and every path too short to round — keeps `Item::Line`, so
    /// a figure that never asks for a corner is byte-for-byte what it was
    /// before the key existed. Otherwise the polyline becomes one
    /// `Item::Path`: each vertex replaced by a single cubic, one `cap` at each
    /// real end, one style throughout.
    ///
    /// A corner that cannot fit is reported, not clipped: TikZ warns that
    /// "very short line segments … may cause inadvertent effects"
    /// (`pgfmanual-en-tikz-paths.tex:421`), which is exactly the silent
    /// degradation this language does not do.
    fn stroked(
        &mut self,
        pts: Vec<P>,
        closed: bool,
        corner: f32,
        style: Style,
        line: u32,
    ) -> Item {
        if corner > 0.0 && pts.len() >= 2 {
            match geom::rounded(&pts, closed, corner) {
                Ok((start, segs)) => {
                    return Item::Path {
                        start,
                        segs,
                        closed,
                        style,
                    };
                }
                Err(too_short) => self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`corner={}` 放不下：顶点 ({}, {}) 到 ({}, {}) 这一段长 {}，\
                         两端各要切 {}，一共要 {}；把 `corner` 调小，或把这段拉长",
                        fmt_num(corner),
                        fmt_num(too_short.from.x),
                        fmt_num(too_short.from.y),
                        fmt_num(too_short.to.x),
                        fmt_num(too_short.to.y),
                        fmt_num(too_short.len),
                        fmt_num(corner),
                        fmt_num(too_short.need),
                    ),
                }),
            }
        }
        Item::Line { pts, closed, style }
    }
}

fn item_bounds(item: &Item, font: &Font) -> Option<Bounds> {
    match item {
        Item::Line { pts, style, .. } => {
            let pad = style.width * 0.5;
            let mut b = Bounds::point(pts.first().copied().unwrap_or(P::new(0.0, 0.0)));
            for p in pts {
                b.include(*p);
            }
            b.min = P::new(b.min.x - pad, b.min.y - pad);
            b.max = P::new(b.max.x + pad, b.max.y + pad);
            Some(b)
        }
        Item::Curve {
            p0,
            c1,
            c2,
            p3,
            style,
        } => {
            let mut b = Bounds::point(*p0);
            for i in 0..=16 {
                let t = i as f32 / 16.0;
                let q = bezier(*p0, *c1, *c2, *p3, t);
                b.include(q);
            }
            let pad = style.width * 0.5;
            b.min = P::new(b.min.x - pad, b.min.y - pad);
            b.max = P::new(b.max.x + pad, b.max.y + pad);
            Some(b)
        }
        Item::Arc {
            center,
            r,
            from,
            to,
            ..
        } => {
            let mut b = Bounds::point(*center);
            for i in 0..=24 {
                let a = (from + (to - from) * i as f32 / 24.0).to_radians();
                b.include(P::new(center.x + r * a.cos(), center.y + r * a.sin()));
            }
            Some(b)
        }
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            ..
        } => {
            // The centre is *not* part of the shape, so it must not widen the
            // box: a wedge on the right of the origin has its left edge at
            // `inner`, not at 0.
            let at = |degrees: f32, r: f32| {
                let a = degrees.to_radians();
                P::new(center.x + r * a.cos(), center.y + r * a.sin())
            };
            let mut b = Bounds::point(at(*from, *inner));
            for i in 0..=24 {
                let degrees = from + (to - from) * i as f32 / 24.0;
                for r in [inner, outer] {
                    b.include(at(degrees, *r));
                }
            }
            Some(b)
        }
        Item::Rect { min, max, .. } => Some(Bounds {
            min: *min,
            max: *max,
        }),
        Item::Path {
            start, segs, style, ..
        } => {
            // A corner cuts *inside* the polyline it came from, so the box of
            // the vertices still holds the curve — what has to be added is the
            // control points' reach, which `bezier` samples answer.
            let mut b = Bounds::point(*start);
            let mut at = *start;
            for seg in segs {
                match seg {
                    Seg::Line(to) => {
                        b.include(*to);
                        at = *to;
                    }
                    Seg::Curve { c1, c2, to } => {
                        for i in 0..=16 {
                            b.include(bezier(at, *c1, *c2, *to, i as f32 / 16.0));
                        }
                        at = *to;
                    }
                }
            }
            let pad = style.width * 0.5;
            b.min = P::new(b.min.x - pad, b.min.y - pad);
            b.max = P::new(b.max.x + pad, b.max.y + pad);
            Some(b)
        }
        Item::Circle { center, r, .. } => Some(Bounds {
            min: P::new(center.x - r, center.y - r),
            max: P::new(center.x + r, center.y + r),
        }),
        Item::Text {
            pos,
            anchor,
            text,
            size,
            face,
            rotate,
            ..
        } => {
            let w = face.width(font, text, *size);
            let (x0, x1) = anchor_span(pos.x, w, *anchor);
            // The em box, not the ink: a figure reserves room for the font,
            // which leaves a little air above a Latin capital and none above
            // an ideograph.
            let b = Bounds {
                min: P::new(x0, pos.y - face.descent(font) * size),
                max: P::new(x1, pos.y + face.ascent(font) * size),
            };
            Some(turned(b, *rotate))
        }
        Item::Math {
            pos,
            anchor,
            metrics,
            ..
        } => {
            let (x0, x1) = anchor_span(pos.x, metrics.width, *anchor);
            Some(Bounds {
                min: P::new(x0, pos.y - metrics.descent),
                max: P::new(x1, pos.y + metrics.ascent),
            })
        }
        Item::Point { pos, dot: true, .. } => Some(Bounds {
            min: P::new(pos.x - 2.0, pos.y - 2.0),
            max: P::new(pos.x + 2.0, pos.y + 2.0),
        }),
        Item::Point { .. } => None,
    }
}

fn anchor_span(x: f32, w: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + w),
        Anchor::Center => (x - w * 0.5, x + w * 0.5),
        Anchor::East => (x - w, x),
    }
}

/// The box a turned run covers: its four corners swung about its own middle.
///
/// A run turns in place (`rotate=` pivots on the middle of the box), so the box
/// is the same box, seen at an angle. The box a reader can draw a frame around
/// is the axis-aligned one that holds it.
fn turned(b: Bounds, degrees: f32) -> Bounds {
    if degrees == 0.0 {
        return b;
    }
    let middle = P::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = |p: P| {
        let (dx, dy) = (p.x - middle.x, p.y - middle.y);
        P::new(
            middle.x + dx * cos - dy * sin,
            middle.y + dx * sin + dy * cos,
        )
    };
    let mut out = Bounds::point(at(b.min));
    for corner in [
        P::new(b.min.x, b.max.y),
        P::new(b.max.x, b.min.y),
        P::new(b.max.x, b.max.y),
    ] {
        out.include(at(corner));
    }
    out
}

/// A number as a diagnostic writes it: two decimals at most, no trailing zeros.
///
/// A message about a corner has to show the coordinates the author wrote, not
/// `59.999996`: the point of the message is that the number is recognisable.
fn fmt_num(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn bezier(p0: P, c1: P, c2: P, p3: P, t: f32) -> P {
    let u = 1.0 - t;
    let a = u * u * u;
    let b = 3.0 * u * u * t;
    let c = 3.0 * u * t * t;
    let d = t * t * t;
    P::new(
        a * p0.x + b * c1.x + c * c2.x + d * p3.x,
        a * p0.y + b * c1.y + c * c2.y + d * p3.y,
    )
}

/// Moves one of the items a sub-layout produced into the statement's frame.
///
/// `tree` only emits lines and text; anything else would mean a sub-layout grew
/// a new kind of output without this function being told, so it is passed
/// through untouched rather than silently mangled.
fn mapped(item: Item, xf: Xf) -> Item {
    match item {
        Item::Line { pts, closed, style } => Item::Line {
            pts: pts.into_iter().map(|p| xf.apply(p)).collect(),
            closed,
            style,
        },
        Item::Text {
            pos,
            anchor,
            text,
            size,
            color,
            face,
            rotate,
        } => Item::Text {
            pos: xf.apply(pos),
            anchor,
            text,
            size,
            color,
            face,
            rotate: rotate + xf.degrees(),
        },
        other => other,
    }
}

/// Every key the language accepts, for the "did you mean" hint.
pub const KEY_NAMES: [&str; 27] = [
    "stroke", "fill", "width", "dash", "arrow", "cap", "opacity", "anchor", "valign",
    "size", "color", "mono", "name", "style", "at", "rotate", "scale", "corner", "gap",
    "depth", "mode", "support", "inline", "display", "sloped", "above", "below",
];

/// How many statements a tree holds that put a name in the place table, groups
/// included — points, and the named shapes whose anchors are places too. A name
/// chain can be no longer than this, so it also bounds the sweeps `collect`
/// needs.
fn point_count(stmts: &[Stmt]) -> usize {
    stmts
        .iter()
        .map(|stmt| match stmt {
            Stmt::Point { .. } => 1,
            Stmt::Rect { keys, .. } | Stmt::Circle { keys, .. } => {
                usize::from(keyed_name(keys).is_some())
            }
            Stmt::Group { body, .. } => point_count(body),
            _ => 0,
        })
        .sum()
}

/// How many named paths a tree holds, groups included. Bounds the same sweeps,
/// for the other chain.
fn path_count(stmts: &[Stmt]) -> usize {
    stmts
        .iter()
        .map(|stmt| match stmt {
            Stmt::Group { body, .. } => path_count(body),
            other => usize::from(path_name(other).is_some()),
        })
        .sum()
}

/// The name a stroke statement gives its path. The four shapes `arrow` accepts
/// are the four that can carry one.
fn path_name(stmt: &Stmt) -> Option<&str> {
    let keys = match stmt {
        Stmt::Line { keys, .. }
        | Stmt::Curve { keys, .. }
        | Stmt::Bend { keys, .. }
        | Stmt::Arc { keys, .. } => keys,
        _ => return None,
    };
    keyed_name(keys)
}

/// The `name=` a key list carries, if it carries one spelled as a word.
fn keyed_name(keys: &[Key]) -> Option<&str> {
    keys.iter().find_map(|k| match (k.name.as_str(), &k.value) {
        ("name", Some(Value::Ident(s))) => Some(s.as_str()),
        _ => None,
    })
}

/// The two cubic control points of a `bend`: the control point of the quadratic
/// through the chord's midpoint, lifted `lift` above it, turned into a cubic so
/// the IR has one curve type only. A quadratic reaches half its control height,
/// hence the factor of two.
fn bend_controls(a: P, b: P, lift: f32) -> (P, P) {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let len = (dx * dx + dy * dy).sqrt().max(1e-4);
    let ctrl = P::new(
        (a.x + b.x) * 0.5 - dy / len * lift * 2.0,
        (a.y + b.y) * 0.5 + dx / len * lift * 2.0,
    );
    let c1 = P::new(
        a.x + (ctrl.x - a.x) * 2.0 / 3.0,
        a.y + (ctrl.y - a.y) * 2.0 / 3.0,
    );
    let c2 = P::new(
        b.x + (ctrl.x - b.x) * 2.0 / 3.0,
        b.y + (ctrl.y - b.y) * 2.0 / 3.0,
    );
    (c1, c2)
}

struct Keys {
    items: Vec<Key>,
}

/// Which part of a line of text its point names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VAlign {
    /// The baseline. Default, and what a point on a page usually means.
    Base,
    /// The middle of the line box: what a row of a table means.
    Middle,
    /// The top of the ascent.
    Top,
    /// The bottom of the descent.
    Bottom,
}

impl VAlign {
    /// How far the baseline sits from the named edge, in pixels, upwards.
    fn shift(self, face: Face, size: f32, font: &Font) -> f32 {
        match self {
            VAlign::Base => 0.0,
            VAlign::Middle => -face.half(font) * size,
            VAlign::Top => -face.ascent(font) * size,
            VAlign::Bottom => face.descent(font) * size,
        }
    }
}

impl Keys {
    fn new(items: Vec<Key>) -> Self {
        Self { items }
    }

    /// Removes every entry with this name and returns the first, so a key can be
    /// repeated by a style without the copy showing up as "unknown key". First
    /// wins, which is what makes statement keys override a referenced style.
    /// A bare flag, e.g. `inline` in `math … inline;`.
    ///
    /// A flag written with a value (`inline=true`) is worth naming: every other
    /// key here takes `name=value`, so the habit is easy to fall into.
    fn flag(&mut self, name: &str, diags: &mut Vec<Diag>) -> bool {
        let Some(k) = self.take(name) else {
            return false;
        };
        if k.value.is_some() {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("`{name}` 是裸标志，不写值"),
            });
        }
        true
    }

    fn take(&mut self, name: &str) -> Option<Key> {
        let mut found = None;
        self.items.retain(|k| {
            if k.name != name {
                return true;
            }
            if found.is_none() {
                found = Some(k.clone());
            }
            false
        });
        found
    }

    fn num(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<f32> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Num(n)) => Some(n as f32),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("键 `{name}` 要一个数"),
                });
                None
            }
        }
    }

    fn coord(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<Coord> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Coord(c)) => Some(c),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("键 `{name}` 要一个坐标"),
                });
                None
            }
        }
    }

    fn anchor(&mut self, diags: &mut Vec<Diag>) -> Anchor {
        let Some(k) = self.take("anchor") else {
            return Anchor::West;
        };
        match k.value {
            Some(Value::Ident(name)) => match name.as_str() {
                "w" => Anchor::West,
                "c" => Anchor::Center,
                "e" => Anchor::East,
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!("`anchor={name}` 不认识，只有 `w` `c` `e`"),
                    });
                    Anchor::West
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`anchor=` 要 `w` `c` 或 `e`".to_string(),
                });
                Anchor::West
            }
        }
    }

    /// `valign=` for `text`: which part of the line the point names.
    ///
    /// The default is the baseline, because that is what a point on a page
    /// means; `middle` is what a row means, and a row is how a figure that
    /// lays itself out thinks.
    fn valign(&mut self, diags: &mut Vec<Diag>) -> VAlign {
        let Some(k) = self.take("valign") else {
            return VAlign::Base;
        };
        match k.value {
            Some(Value::Ident(name)) => {
                match name.as_str() {
                    "base" => VAlign::Base,
                    "middle" => VAlign::Middle,
                    "top" => VAlign::Top,
                    "bottom" => VAlign::Bottom,
                    _ => {
                        diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!("`valign={name}` 不认识，只有 `base` `middle` `top` `bottom`"),
                    });
                        VAlign::Base
                    }
                }
            }
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`valign=` 要 `base` `middle` `top` 或 `bottom`".to_string(),
                });
                VAlign::Base
            }
        }
    }

    fn color(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<Option<Rgba>> {
        let k = self.take(name)?;
        color_of(&k, diags)
    }

    /// `mode=` for `tree`: which axis carries the information.
    fn mode(&mut self, diags: &mut Vec<Diag>) -> crate::tree::Mode {
        use crate::tree::Mode;
        let Some(k) = self.take("mode") else {
            return Mode::Phylogram;
        };
        match k.value {
            Some(Value::Ident(name)) => match name.as_str() {
                "phylogram" => Mode::Phylogram,
                "cladogram" => Mode::Cladogram,
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`mode={name}` 不认识，只有 `phylogram` `cladogram`"
                        ),
                    });
                    Mode::Phylogram
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`mode=` 要 `phylogram` 或 `cladogram`".to_string(),
                });
                Mode::Phylogram
            }
        }
    }
}

/// Splits `name@opacity` in two; a bare name carries no opacity.
fn split_alpha(name: &str) -> (&str, Option<&str>) {
    match name.split_once('@') {
        Some((base, spec)) => (base, Some(spec)),
        None => (name, None),
    }
}

fn color_of(k: &Key, diags: &mut Vec<Diag>) -> Option<Option<Rgba>> {
    match &k.value {
        Some(Value::Color(c)) => Some(Some(*c)),
        Some(Value::Ident(name)) => {
            if name == "none" {
                return Some(None);
            }
            // `gap@0.55`: the named ink at a stated opacity. The language does
            // no arithmetic on colours, so "the same ink, fainter" has to be
            // written as one literal; a figure that names its inks this way can
            // keep a state's whole palette in a `let` instead of asking the
            // caller to mix it.
            let (base, opacity) = split_alpha(name);
            let Some(c) = palette::get(base) else {
                let hint = nearest(base, &palette::NAMES)
                    .map(|n| format!("，是不是 `{n}`？"))
                    .unwrap_or_default();
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("没有叫 `{base}` 的颜色{hint}"),
                });
                return None;
            };
            let Some(spec) = opacity else {
                return Some(Some(c));
            };
            match spec.parse::<f32>() {
                Ok(a) if (0.0..=1.0).contains(&a) => {
                    Some(Some(Rgba::with_alpha(c.r, c.g, c.b, a)))
                }
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!("`@{spec}` 要是 0 到 1 之间的不透明度"),
                    });
                    None
                }
            }
        }
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("键 `{}` 要一个颜色", k.name),
            });
            None
        }
    }
}

fn apply_style_keys(style: &mut Style, keys: &mut Keys, diags: &mut Vec<Diag>) {
    if let Some(k) = keys.take("stroke")
        && let Some(c) = color_of(&k, diags)
    {
        style.stroke = c;
    }
    if let Some(k) = keys.take("fill")
        && let Some(c) = color_of(&k, diags)
    {
        style.fill = c;
    }
    if let Some(n) = keys.num("width", diags) {
        style.width = n;
    }
    if let Some(k) = keys.take("dash") {
        match k.value {
            Some(Value::Pair(a, b)) => style.dash = Some((a, b)),
            Some(Value::Ident(ref s)) if s == "solid" => style.dash = None,
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`dash=` 要 `段长,间隔` 或 `solid`".to_string(),
            }),
        }
    }
    if let Some(k) = keys.take("arrow") {
        style.arrow = match k.value {
            Some(Value::Ident(ref s)) => match s.as_str() {
                "start" => Arrow::Start,
                "end" => Arrow::End,
                "both" => Arrow::Both,
                "none" => Arrow::No,
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`arrow={s}` 不认识，只有 `start` `end` `both` `none`"
                        ),
                    });
                    Arrow::No
                }
            },
            _ => Arrow::No,
        };
    }
    if let Some(k) = keys.take("cap") {
        style.cap = match k.value {
            Some(Value::Ident(ref s)) if s == "round" => Cap::Round,
            Some(Value::Ident(ref s)) if s == "butt" => Cap::Butt,
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`cap=` 要 `round` 或 `butt`".to_string(),
                });
                Cap::Butt
            }
        };
    }
    if let Some(k) = keys.take("opacity") {
        if let Some(Value::Num(n)) = k.value {
            let a = n.clamp(0.0, 1.0) as f32;
            if let Some(c) = style.stroke {
                style.stroke = Some(Rgba::with_alpha(c.r, c.g, c.b, c.a * a));
            }
            if let Some(c) = style.fill {
                style.fill = Some(Rgba::with_alpha(c.r, c.g, c.b, c.a * a));
            }
        } else {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`opacity=` 要一个 0 到 1 的数".to_string(),
            });
        }
    }
}
