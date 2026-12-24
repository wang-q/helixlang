//! Closed node shapes and their borders.

use crate::ast::{Diag, Stmt, Value};
use crate::compile::layout::marks::MarkLook;
use crate::compile::layout::text::{
    BoxKeys, node_in, outer_sep, sep, span_shape, word_lines,
};
use crate::compile::resolve::coords::{At, Xf, spun};
use crate::compile::style::{Ink, Keys};
use crate::compile::{Compiler, keyed_name, kind_word, shape_word};
use crate::font::Font;
use crate::ir::{Arrow, Heads, Item, P, Style};
use crate::palette;
use crate::shape::{ShapeKind, poly};

/// `shape`: which border a `rect` draws inside its box.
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
/// that size in TikZ, so here they are written into `size`.
fn shape_of(keys: &mut Keys, diags: &mut Vec<Diag>) -> Option<ShapeKind> {
    let Some(k) = keys.take("shape") else {
        return Some(ShapeKind::Box);
    };
    let word = match k.value {
        Some(Value::Ident(ref s)) => s.as_str(),
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`shape` requires one word: `box`, `diamond`, `triangle`, `dart`, or `trapezium`"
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
                    "`shape` accepts `box`, `diamond`, `triangle`, `dart`, or `trapezium`; `{word}` is not one of them"
                ),
            });
            None
        }
    }
}

/// The ink a polygon draws: the border itself, at the size written.
///
/// `gx` carries the statement's own space to the page, `half` is half the
/// written box — not the [`Shape`]'s, which `outersep` has already pushed out —
/// and `tilt` is `borderrotate`: the border turns about the middle, in the
/// statement's frame, so a `group` turns it further.
fn poly_ink(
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
    pub(in crate::compile) fn scaled_radius(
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
        // `split_node()` is a circle's word: a box cut in two is TikZ's
        // `rectangle split`, which stacks parts of their own heights
        // (`docs/DESIGN.md`), not a chord across the middle.
        if let Some(k) = keys.take("split") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`split_node` is only for `circle`: splitting a box in two is TikZ's `rectangle split`, which is not supported here"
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
                msg: "`fit` cannot be used inside `style`: what a statement surrounds must be written on that statement"
                    .into(),
            });
        }
        if node.is_some() && (xf.s - 1.0).abs() > 1e-6 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "A text-sized shape cannot be inside `scale`: the box scales with coordinates while the text does not; either write an explicit `size` or make the text a separate `text`"
                    .into(),
            });
            return;
        }
        // The label's own keys were read by `node_in`, from the
        // statement as written; taking them here keeps the shape from
        // reporting them as keys it cannot use. `minimum` is not one of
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
        // `rotate` is the shape's word here, not one it cannot use.
        let spin = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
        let kind = match shape_of(&mut keys, &mut self.diags) {
            Some(k) => k,
            None => return,
        };
        // The border's own turn, and the one shape it cannot turn: a
        // box that turns is a turned box, which `rotate` already is.
        let tilt = k.border.unwrap_or(0.0);
        if tilt != 0.0 && !kind.is_polygon() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`borderrotate` only turns polygons (`shape('diamond')` / `triangle` / `dart` / `trapezium`): use `rotate` to turn a box"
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
                    "`corner` is for the four right angles of a box: a {} has {} corners and cannot be rounded",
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
                    msg: "`pad` is for `fit`: this box has nothing to surround".into(),
                });
                return;
            }
            if k.hang.is_some() {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg:
                        "`anchor` requires `size`: the box needs dimensions to know which side sits on this point"
                            .into(),
                });
                return;
            }
            if pts.len() != 2 {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`rect` takes two corners, `size` with one point, or `fit` with things to surround; got {} coordinates",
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
                msg: "`split_node` is only for `circle`: an ellipse has no split form"
                    .into(),
            });
            return;
        }
        while let Some(k) = keys.take("corner") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "An ellipse has no corners: `corner` is for `rect`".into(),
            });
        }
        if let Some(k) = keys.take("borderrotate") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "An ellipse has no border corners: `borderrotate` only turns polygons; use `rotate` to turn it"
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
                msg: "A text-sized ellipse cannot be inside `scale`: its axes scale with coordinates while the text does not; either write an explicit `size` or make the text a separate `text`"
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
                    "An ellipse has no two-corner form: write `size` with a center, or `fit` with things to surround"
                        .into()
                } else {
                    "`ellipse` requires a size: `size`, text expansion, or `fit` around things"
                        .into()
                },
            });
            return;
        }
        if k.has_floor() && k.node.is_none() && k.size.is_none() && !*fit {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`minimum` is a floor for a text-sized ellipse: with no text, give the size with `size`".into(),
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
        // `split_node()` is TikZ's `circle split`: the circle is cut across the
        // middle and the two halves hold the two parts of the text. Read
        // here beside the words, because the two keys are one idea and
        // `node_in` has already said so when only one of them is written.
        let split = keys.flag("split", &mut self.diags);
        let pad = keys.num("pad", &mut self.diags);
        for (name, why) in [
            ("size", "`size` is for `rect`: a circle's size is just `r`"),
            (
                "anchor",
                "`circle` hangs by its center; to sit on an edge, include `r` in the coordinate",
            ),
            (
                "rotate",
                "A rotated circle is the same circle. Rotate the label separately with `draw text([0,0],'A') | rotate(30);`. Anchors keep their compass directions.",
            ),
            (
                "borderrotate",
                "A circle has no border corners: `borderrotate` only turns polygons, and a rotated circle is the same circle",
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
        // `minimum` stays: it is read into the box below, and only the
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
        // Read before the leftover report, not after it: `minimum` is not a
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
                msg: "A text-sized circle cannot be inside `scale`: its radius scales with coordinates while the text does not; either write an explicit `r` or make the text a separate `text`"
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
        // decides which way `label([60,"A"])` points: the two half-axes are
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
}
