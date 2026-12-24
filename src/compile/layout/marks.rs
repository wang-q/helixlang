//! Labels, pins, and the words they hang on a shape.

use crate::ast::{Diag, Key, Value};
use crate::compile::layout::bounds::{
    framed, item_bounds, region_of_path, region_of_shape, words_box,
};
use crate::compile::layout::content::{Measure, anchor_span, half_ex, turned_text};
use crate::compile::layout::text::{
    Align, Justified, LabelLine, Node, NodeBody, Part, Patch, VAlign, anchor_pair,
    box_shape, edge, inward, inward_y, stretches, toward,
};
use crate::compile::resolve::coords::{At, Crossable, turned};
use crate::compile::style::{
    Keys, SNAKE_AMP, SNAKE_SEG, apply_style_keys, color_of, ink_named, split_alpha,
    width_of,
};
use crate::compile::{Compiler, INK, line_gap, shape_word};
use crate::font::{Cut, Face, Font};
use crate::ir::{Anchor, Bounds, Item, MathStyle, P, Paint, Place, Rgba, Style};
use crate::shape::{Shape, ShapeKind};
use crate::{geom, math, palette};

impl MarkLook {
    /// How far a `pin=` sets its words from the border when the statement says
    /// nothing: TikZ's `pin distance` is `3ex`
    /// (`pgfmanual-en-tikz-shapes.tex:2323`), three x-heights of the font the
    /// words are set in.
    pub(in crate::compile) fn default_pin_gap(self, font: &Font) -> f32 {
        3.0 * self.face.x_height(font) * self.size
    }
}

/// Where a `label=` / `pin=` puts its words.
#[derive(Clone, Copy)]
pub(in crate::compile) enum Seat {
    /// A ray at this angle, in the shape's own frame: the border point is where
    /// the ray leaves, which is TikZ's `node.60`.
    Ray(f32),
    /// One of the shape's named anchors, with the angle that names the same
    /// place. `north` is the middle of the top side, `north_east` the corner of
    /// a box — the same points `(a.north)` and `(a.north_east)` read.
    Word(&'static str, f32),
    /// The middle: TikZ's `label=center:…`, which writes on top of the node.
    Center,
}

/// The place word a mark may be written with, as the anchor and its angle.
///
/// TikZ replaces `above`, `below`, `left`, `right` and the four corners with
/// `90`, `270`, `180`, `0`, `135`, … before it reads the place
/// (`pgfmanual-en-tikz-shapes.tex:2168`); here the words are the compass ones a
/// coordinate already uses, so the manual's `above` is written `north`.
pub(in crate::compile) fn seat_word(word: &str) -> Option<Seat> {
    Some(match word {
        "center" => Seat::Center,
        "north" => Seat::Word("north", 90.0),
        "south" => Seat::Word("south", 270.0),
        "east" => Seat::Word("east", 0.0),
        "west" => Seat::Word("west", 180.0),
        "north_east" => Seat::Word("north_east", 45.0),
        "north_west" => Seat::Word("north_west", 135.0),
        "south_east" => Seat::Word("south_east", 315.0),
        "south_west" => Seat::Word("south_west", 225.0),
        _ => return None,
    })
}

/// The place, the words and the options of one `label=` / `pin=` key.
pub(in crate::compile) struct Mark {
    /// Where the words sit on the shape.
    pub(in crate::compile) seat: Seat,
    /// What they say.
    pub(in crate::compile) words: String,
    /// The keys written in front of the place, `[red]` and its neighbours.
    pub(in crate::compile) opts: Vec<Key>,
}

/// The place and the words of one `label=` / `pin=` key.
///
/// Three forms are read: a place and a string (`north:"A"`, `60:"q"`), a string
/// alone (`"A"`), which is TikZ's default position, above (`north`), and either
/// of those behind a list of options (`[red]north:"A"`).
pub(in crate::compile) fn mark_value(k: &Key) -> Result<Mark, String> {
    let Some(value) = &k.value else {
        return Err(format!(
            "`{}` requires a position and some text: write `north:\"A\"` or `60:\"A\"`",
            k.name
        ));
    };
    let grouped;
    let (opts, value): (Vec<Key>, &Value) = match value {
        Value::Keys(options) => {
            let mut keys = Keys::new(options.clone());
            let Some(Value::Str(words)) = keys.take("text").and_then(|k| k.value) else {
                return Err(format!("`{}=` requires `text=` with a string", k.name));
            };
            let text = Value::Str(words);
            grouped = match keys.take("position") {
                None => text,
                Some(position) => {
                    let at = position
                        .value
                        .ok_or("`position=` requires an angle or anchor name")?;
                    Value::Beside(Box::new(at), Box::new(text))
                }
            };
            (keys.items, &grouped)
        }
        Value::Opts(opts, rest) => (opts.clone(), rest),
        other => (Vec::new(), other),
    };
    // TikZ's `label=$s$` names no place: the default is above.
    if let Value::Str(words) = value {
        return Ok(Mark {
            seat: Seat::Word("north", 90.0),
            words: words.clone(),
            opts,
        });
    }
    let Value::Beside(at, text) = value else {
        return Err(format!(
            "`{}` requires a position and some text: write `north:\"A\"` or `60:\"A\"`",
            k.name
        ));
    };
    let seat = match &**at {
        Value::Num(deg) => Seat::Ray(*deg as f32),
        Value::Ident(word) | Value::Str(word) => seat_word(word).ok_or_else(|| {
            format!(
                "The position of `{}` takes a finite angle in degrees (periodic modulo 360°) or one of nine anchor names (the manual's `above` is `north` here); `{word}` is not one",
                k.name
            )
        })?,
        _ => {
            return Err(format!("`{}` requires an angle or anchor name before the colon", k.name));
        }
    };
    let Value::Str(words) = &**text else {
        return Err(format!(
            "`{}` requires a quoted string after the colon",
            k.name
        ));
    };
    Ok(Mark {
        seat,
        words: words.clone(),
        opts,
    })
}

/// Which side of its own box a label turns to the shape, for a mark pushed out
/// at `deg`.
///
/// TikZ's rule (`pgfmanual-en-tikz-shapes.tex:2241`): a place within two degrees
/// of a major direction takes that direction's side — `0°` faces `west`, `90°`
/// `south` — and every place between two of them takes the corner between, so
/// `30°` is `south_west` and `110°` `south_east`. The two-degree window is what
/// makes `label=2` and `label=3` land differently, the "jump" the manual warns
/// about; the printed figure at page 251 shows it.
///
/// `\tikz@compute@direction` (`tikz.code.tex:916`) cuts its sectors at whole
/// numbers `4`, `87`, `94`, …, one degree looser than the prose on each side.
/// The prose and the picture agree with each other and not with that table, and
/// a reader is taught the window, so the window is what is written here.
pub(in crate::compile) fn face_away(deg: f32) -> &'static str {
    let d = deg.rem_euclid(360.0);
    // The window is closed at both ends and wraps at 0: 358° is `west` too.
    let near = |major: f32| {
        let apart = (d - major).abs();
        apart <= 2.0 || apart >= 358.0
    };
    if near(0.0) {
        "west"
    } else if near(90.0) {
        "south"
    } else if near(180.0) {
        "east"
    } else if near(270.0) {
        "north"
    } else if d < 90.0 {
        "south_west"
    } else if d < 180.0 {
        "south_east"
    } else if d < 270.0 {
        "north_east"
    } else {
        "north_west"
    }
}

/// How a shape's marks are set: the same face, size, cut and colour as the
/// words inside the shape, because a label belongs to the node it hangs on.
#[derive(Clone, Copy)]
pub(in crate::compile) struct MarkLook {
    pub(in crate::compile) size: f32,
    pub(in crate::compile) face: Face,
    pub(in crate::compile) cut: Cut,
    pub(in crate::compile) color: Rgba,
    /// `labeldistance=`: how far a label's words sit from the border.
    pub(in crate::compile) label_gap: f32,
    /// `pindistance=`: the same for a pin's words, `3ex` unless written.
    pub(in crate::compile) pin_gap: f32,
}

/// What one mark's own options say — TikZ's `label={[red]above:X}`.
///
/// Empty for a mark written without them, which is most of them; every field
/// then answers "as the statement says".
#[derive(Default)]
pub(in crate::compile) struct MarkOpts {
    /// The words' ink, from a bare palette word or `color=`.
    pub(in crate::compile) color: Option<Rgba>,
    /// Which side of its own box the words turn to the shape. TikZ's
    /// `label={[below]180:…}` sets it with a placement key; here it is the
    /// same `anchor=` a `text` reads.
    pub(in crate::compile) anchor: Option<(Anchor, VAlign)>,
    /// A name for the words' box, so `(名字.north)` reads where they sit.
    pub(in crate::compile) name: Option<String>,
    /// `pindistance=`: this pin's own reach.
    pub(in crate::compile) gap: Option<f32>,
    /// `pinedge={…}`: the look of the line the pin hangs by, and how much of
    /// its near end `shorten=` leaves out.
    pub(in crate::compile) edge: Option<(Style, f32)>,
    /// `pinedge={snake prelength=…}`: replace the hairline with PGF's sinusoidal
    /// `snake` decoration. The number is the straight lead before the first
    /// wave; `None` leaves the line straight.
    pub(in crate::compile) snake: Option<f32>,
    /// `draw`: the width of the frame round the words. A mark is a node in
    /// TikZ, and a node's `draw` strokes its own border — the words plus
    /// `inner sep` on every side (`pgfmoduleshapes.code.tex:888-889`).
    pub(in crate::compile) frame: Option<f32>,
    /// `inset=`: the gap between the words and that frame, in place of a third
    /// of the type size.
    pub(in crate::compile) inset: Option<f32>,
    /// `absolute`: the place is an angle on the paper rather than one in the
    /// shape's own frame (`tikz.code.tex:778-785`).
    pub(in crate::compile) absolute: bool,
}

/// The ink of a pin's hairline. TikZ's `every pin edge` is `help lines`, which
/// is `gray` (`tikz.code.tex:1559`); this palette's gray is the dim text ink.
pub(in crate::compile) fn text_dim() -> Rgba {
    palette::get("text_dim").unwrap_or_else(palette::text)
}

impl Compiler<'_> {
    /// A name as a face: the shape or the path it stands for.
    ///
    /// One lookup for the two ways a window is written — `group clip=名字` and
    /// `clip (名字)` — because both name the same two tables and a difference
    /// between them would be a second answer to one question.
    pub(in crate::compile) fn region_named(
        &mut self,
        name: &str,
        line: u32,
    ) -> Option<Item> {
        if self.names.contains_key(name)
            && (self.paths.contains_key(name) || self.regions.contains_key(name))
        {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`{name}` is both a place name and a path name: `clip` requires a non-conflicting shape or path name"
                ),
            });
            return None;
        }
        if let Some(region) = self.regions.get(name) {
            let mut mask = region.clone();
            if let Item::Path { subpaths, .. } = &mut mask {
                for sub in subpaths {
                    sub.closed = true;
                }
            }
            return Some(mask);
        }
        match self.place_of(name) {
            Some(Place::Shape(shape)) => Some(region_of_shape(&shape)),
            Some(Place::Point(_)) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!("`{name}` is a point and encloses no face to clip to"),
                });
                None
            }
            None => match self.paths.get(name) {
                Some(path) => match region_of_path(&path.geometry) {
                    Ok(mut region) => {
                        region.style_mut().expect("clip region has style").fillrule =
                            path.fillrule;
                        Some(region)
                    }
                    Err(why) => {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!("`{name}` cannot be a clip region: {why}"),
                        });
                        None
                    }
                },
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!("No shape or path named `{name}`, so `clip=` cannot clip to it"),
                    });
                    None
                }
            },
        }
    }

    /// The patch a run stands on, when it asked for one (`bg=`).
    ///
    /// This is `node[fill=white]` in TikZ, and it earns its keep in the first
    /// figure of the manual: every tick label and every coloured formula sits
    /// on a grid line, and a grid line through a digit reads as a smudge. The
    /// patch is axis-aligned, so a turned run cannot wear one — the patch would
    /// stay put while the run swung out from under it.
    pub(in crate::compile) fn backdrop(&mut self, pos: P, patch: Patch, line: u32) {
        let Patch {
            w,
            up,
            down,
            anchor,
            inset,
            color,
            turn,
        } = patch;
        if turn != 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`bg=` only works on unturned text: its background box cannot follow `rotate=` / `sloped`".into(),
            });
            return;
        }
        let (x0, x1) = anchor_span(pos.x, w, anchor);
        self.push(Item::Rect {
            min: P::new(x0 - inset, pos.y - down - inset),
            max: P::new(x1 + inset, pos.y + up + inset),
            radius: 0.0,
            style: Style {
                fill: Some(Paint::Solid(color)),
                ..Style::default()
            },
        });
    }

    /// The frame a `rect` needs to hold these words: `inset` on every side.
    pub(in crate::compile) fn node_box(&self, n: &Node) -> (f32, f32) {
        n.frame()
    }

    /// The node's words, each part centred in the half it sits in.
    ///
    /// A run is placed by its baseline, and "centred" means the middle of the
    /// ink, not the middle of the line: the two differ by half of what hangs
    /// above the baseline against what hangs below. A split node's halves are
    /// a quarter of the frame above and below the middle, which is where
    /// `Node::lines` takes the baseline from.
    pub(in crate::compile) fn push_node(
        &mut self,
        n: Node,
        center: P,
        turn: f32,
        font: &Font,
    ) {
        let quarter = if n.lower.is_some() {
            n.frame().1 / 4.0
        } else {
            0.0
        };
        let (sin, cos) = turn.to_radians().sin_cos();
        let upper = P::new(center.x - quarter * sin, center.y + quarter * cos);
        self.push_part(n.upper, upper, turn, font);
        if let Some(lower) = n.lower {
            self.push_part(
                lower,
                P::new(center.x + quarter * sin, center.y - quarter * cos),
                turn,
                font,
            );
        }
    }

    /// One part of a node's words, its ink centred on `center`.
    pub(in crate::compile) fn push_part(
        &mut self,
        part: Part,
        center: P,
        turn: f32,
        font: &Font,
    ) {
        let Part {
            body,
            cut,
            align,
            w,
            up,
            down,
            size,
            face,
            color,
        } = part;
        let pos = P::new(center.x, center.y + (down - up) / 2.0);
        match body {
            // One line keeps the one statement it always was: the same point,
            // the same anchor, the same bytes. `align=` still says which edge
            // meets the column — with no column written the box is that line's
            // own width, so the three edges are one point; with one written the
            // line sits against the named edge, as TikZ's `text width` plus
            // `align` does (and `justify` on one line is `left`,
            // `pgfmanual-en-tikz-shapes.tex:1057-1058`).
            NodeBody::Text { lines } if lines.len() == 1 => {
                let Some(line) = lines.into_iter().next() else {
                    return;
                };
                let (dx, anchor) = edge(align, w);
                let pos = turned_text(
                    P::new(pos.x + dx, pos.y),
                    center,
                    anchor,
                    line.w,
                    face.half(font) * size,
                    turn,
                );
                self.push(Item::Text {
                    pos,
                    anchor,
                    text: line.text,
                    size,
                    color,
                    face,
                    cut,
                    rotate: turn,
                    text_length: None,
                });
            }
            // A block: every line is a run of its own, set against the edge
            // `align=` names. The offsets are from the box's centre and they
            // turn with it, so a turned shape carries its lines round in one
            // piece rather than spinning each line where it stands.
            NodeBody::Text { lines } => {
                if lines.is_empty() {
                    return;
                }
                // `up` is the reach above the *first* baseline, so the gaps are
                // already counted in it: the first line sits half the block's
                // extra height lower than a one-line label's baseline would.
                let gaps = (lines.len() - 1) as f32 * line_gap(size);
                let base = (down - up) / 2.0 + gaps;
                for (k, line) in lines.iter().enumerate() {
                    let (dx, anchor) = edge(align, w);
                    let dy = base - k as f32 * line_gap(size);
                    let pos = P::new(center.x + dx, center.y + dy);
                    // A justified line goes out word by word, so the stretch
                    // lands in the gaps the author wrote rather than between
                    // every pair of letters.
                    if align == Align::Justify && line.broken && stretches(&line.text) {
                        let set = Justified {
                            column: w,
                            size,
                            face,
                            cut,
                            color,
                        };
                        self.push_words(line, pos, center, turn, set, font);
                        continue;
                    }
                    self.push(Item::Text {
                        pos: turned_text(
                            pos,
                            center,
                            anchor,
                            line.w,
                            face.half(font) * size,
                            turn,
                        ),
                        anchor,
                        text: line.text.clone(),
                        size,
                        color,
                        face,
                        cut,
                        rotate: turn,
                        text_length: None,
                    });
                }
            }
            NodeBody::Math { latex, style, set } => self.push(Item::Math {
                rotate: 0.0,
                pos,
                anchor: Anchor::Center,
                latex,
                size,
                color,
                style,
                metrics: set.metrics,
                parts: set.parts,
            }),
        }
    }

    /// One justified line, set word by word to the column's width.
    ///
    /// TeX stretches the glue between words and nothing else: the letters keep
    /// the spacing their font gave them, which is why the line is written as a
    /// run per word instead of one run told to be wider (`textLength` would
    /// spread the extra over every pair of letters). The extra goes in equal
    /// shares, one per gap, as an unadorned interword glue does.
    pub(in crate::compile) fn push_words(
        &mut self,
        line: &LabelLine,
        start: P,
        center: P,
        turn: f32,
        set: Justified,
        font: &Font,
    ) {
        let Justified {
            column,
            size,
            face,
            cut,
            color,
        } = set;
        let words: Vec<&str> = line
            .text
            .split(' ')
            .filter(|word| !word.is_empty())
            .collect();
        let gaps = (words.len() - 1) as f32;
        let space = face.width(font, cut, " ", size);
        let natural: f32 = words
            .iter()
            .map(|word| face.width(font, cut, word, size))
            .sum::<f32>()
            + gaps * space;
        // The column is what the wrap fitted the line into, so the extra is the
        // width the line left unused. A line that already reaches the column —
        // or one the numbers say is wider — is set as it stands.
        let stretch = ((column - natural) / gaps).max(0.0);
        let mut at = 0.0;
        for (k, word) in words.iter().enumerate() {
            let w = face.width(font, cut, word, size);
            let pos = turned_text(
                P::new(start.x + at, start.y),
                center,
                Anchor::West,
                w,
                face.half(font) * size,
                turn,
            );
            self.push(Item::Text {
                pos,
                anchor: Anchor::West,
                text: (*word).to_string(),
                size,
                color,
                face,
                cut,
                rotate: turn,
                // The next word's place was worked out from this one's measured
                // advance, so the viewer is told how wide this word is meant to
                // be — the same claim a line of several inks makes. The last
                // word has nothing after it to land inside, and stays as it is.
                text_length: if k + 1 < words.len() { Some(w) } else { None },
            });
            at += w + space + stretch;
        }
    }

    /// TikZ's `label=` and `pin=`: words set against the border of this shape.
    ///
    /// The shape has already drawn its frame and its own words; what arrives
    /// here is one key per mark, in the order they were written. A `pin` is two
    /// items — the hairline from the border, then the words — so a shape with
    /// three `pin=` options draws three pins, as TikZ does.
    ///
    /// The words face away from the shape: the place is read on the border, and
    /// the text's own anchor is the side of its box turned toward it, so the box
    /// grows outward. That anchor is the whole point of the key — written as a
    /// separate `text` it would be the author's job to pick it, and picking it
    /// by hand is what `label=` exists to avoid.
    ///
    /// `turn` is the **picture's** angle, not the shape's: a label stands up
    /// inside its scope, so a shape that writes `rotate=` moves the place on the
    /// border and leaves the words where they are.
    pub(in crate::compile) fn push_marks(
        &mut self,
        marks: Vec<Key>,
        shape: &Shape,
        font: &Font,
        look: MarkLook,
        turn: f32,
    ) {
        for k in marks {
            let pin = k.name.starts_with("pin");
            let is_math = k.name.ends_with("math");
            let Mark {
                seat,
                words,
                opts: mark_keys,
            } = match mark_value(&k) {
                Ok(mark) => mark,
                Err(msg) => {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg,
                    });
                    continue;
                }
            };
            if words.contains(['\n', '\r']) {
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`{}` is a single line: write a separate `text` for two lines, or use that anchor name",
                        k.name
                    ),
                });
                continue;
            }
            let mut opts = self.mark_opts(mark_keys, pin, &k);
            let mut look = look;
            if let Some(c) = opts.color {
                look.color = c;
            }
            let (on, dir) = match seat {
                Seat::Center => (shape.center, (0.0, 0.0)),
                Seat::Ray(deg) => {
                    // Where the ray leaves: in the shape's own frame, unless
                    // `absolute` reads it on the paper — a box turned 80° has a
                    // paper `east` that its own `east` no longer points at
                    // (`tikz.code.tex:778-785`).
                    let dir = if opts.absolute {
                        let (sin, cos) = deg.to_radians().sin_cos();
                        (cos, sin)
                    } else {
                        shape.dir_at(deg)
                    };
                    (shape.border_dir(dir), dir)
                }
                Seat::Word(word, deg) => {
                    let p = if opts.absolute {
                        let (sin, cos) = deg.to_radians().sin_cos();
                        shape.border_dir((cos, sin))
                    } else {
                        shape.anchor(word).unwrap_or(shape.center)
                    };
                    (p, toward(shape.center, p))
                }
            };
            // Which side of its own box the words turn to the shape is read off
            // the way the place actually came out, not off the angle as written:
            // a label on a turned box faces the point the paper shows, which is
            // how TikZ picks it too (`tikz.code.tex:803-816`).
            let away = match seat {
                Seat::Center => "center",
                _ => face_away(dir.1.atan2(dir.0).to_degrees()),
            };
            let gap = if pin {
                opts.gap.unwrap_or(look.pin_gap)
            } else {
                look.label_gap
            };
            let at = P::new(on.x + dir.0 * gap, on.y + dir.1 * gap);
            if pin {
                let (style, trim) = match opts.edge.take() {
                    Some(edge) => edge,
                    None => (
                        Style {
                            stroke: Some(text_dim()),
                            ..Style::default()
                        },
                        0.0,
                    ),
                };
                // `shorten=` on the edge bites the near end — the end that
                // stays on the border — so a tip written there stands clear of
                // the shape it points at.
                let from = P::new(on.x + dir.0 * trim, on.y + dir.1 * trim);
                let pts = match opts.snake {
                    Some(pre) => geom::snake(from, at, pre, SNAKE_SEG, SNAKE_AMP),
                    None => vec![from, at],
                };
                self.push(Item::Line {
                    pts,
                    closed: false,
                    style,
                });
            }
            let (anchor, valign) = match opts.anchor {
                Some(pair) => pair,
                None => match anchor_pair(away) {
                    Some(pair) => pair,
                    None => continue,
                },
            };
            let mut item = if is_math {
                match math::typeset(&words, look.size, look.color, MathStyle::Inline) {
                    Ok(set) => Item::Math {
                        rotate: 0.0,
                        pos: P::new(
                            at.x,
                            at.y + valign.shift_box(
                                Measure::formula(set.metrics),
                                half_ex(look.face, font, look.size),
                            ),
                        ),
                        anchor,
                        latex: words,
                        size: look.size,
                        color: look.color,
                        style: MathStyle::Inline,
                        metrics: set.metrics,
                        parts: set.parts,
                    },
                    Err(why) => {
                        self.diags.push(Diag {
                            line: k.line,
                            col: k.col,
                            msg: format!(
                                "Cannot typeset the formula in `{}`: {why}",
                                k.name
                            ),
                        });
                        continue;
                    }
                }
            } else {
                Item::Text {
                    pos: P::new(
                        at.x,
                        at.y + valign.shift(look.face, look.size, font, 1),
                    ),
                    anchor,
                    text: words,
                    size: look.size,
                    color: look.color,
                    face: look.face,
                    cut: look.cut,
                    // A label stands up: it is a node of its own, put down at a
                    // point on the shape's border, so the shape's own `rotate=`
                    // never reaches its words — the manual's `center:R` on a box
                    // turned 90° prints the `R` upright. The picture's own turn
                    // does reach it, the way it reaches everything inside a
                    // `scope` (`tikz.code.tex:890-905`).
                    rotate: turn,
                    text_length: None,
                }
            };
            // `draw`: the words stand in a frame of their own. TikZ's node
            // border is the words plus `inner sep` on every side, a third of the
            // type size unless written (`pgfmoduleshapes.code.tex:888-889`), and
            // the node is hung by that border — so the frame's near side sits on
            // the point and the words move `inset` in from it.
            //
            // The move happens in the picture's frame, not the page's: a label
            // inside a turned `group` is hung by its turned side, so both the
            // words and their frame are read in the frame they will be turned
            // in.
            let mut frame = None;
            if let Some(width) = opts.frame
                && let Some(b) = words_box(&item, font)
            {
                let pad = opts.inset.unwrap_or(look.size / 3.0);
                let middle =
                    P::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
                // From the frame's own middle to the point it hangs by: the
                // words' reach to their anchor, plus the air the frame adds.
                let (ox, oy) = (
                    at.x - middle.x - pad * inward(anchor),
                    at.y - middle.y - pad * inward_y(valign),
                );
                let (sin, cos) = turn.to_radians().sin_cos();
                let (rx, ry) = (ox * cos - oy * sin, ox * sin + oy * cos);
                let (dx, dy) = (at.x - rx - middle.x, at.y - ry - middle.y);
                match &mut item {
                    Item::Text { pos, .. } | Item::Math { pos, .. } => {
                        pos.x += dx;
                        pos.y += dy;
                    }
                    _ => {}
                }
                let b = Bounds {
                    min: P::new(b.min.x + dx, b.min.y + dy),
                    max: P::new(b.max.x + dx, b.max.y + dy),
                }
                .grow(pad);
                // The stroke is the words' own ink, so `[red draw]` reddens
                // both, and it is laid down before the words so a fill would
                // stand under them.
                let style = Style {
                    stroke: Some(look.color),
                    width,
                    ..Style::default()
                };
                self.push(framed(b, turn, style));
                frame = Some(turned(b, turn));
            }
            // `name=` on a mark names the box those words sit in, so a later
            // statement can hang from `(名字.north)`: TikZ's
            // `label={[name=label node]…}`. The entry carries the same numbers
            // the ink does — the em box, not the drawn glyphs — and the frame's
            // box when there is one, since a named node is the whole node.
            if let Some(name) = opts.name.take()
                && let Some(ink) = frame.or_else(|| item_bounds(&item, font))
            {
                if name == INK {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`{INK}` is reserved for the box up to here (§2.4): choose another name"
                        ),
                    });
                } else if let Some((line, what)) = self.declared.get(&name) {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "Name `{name}` is already taken by `{what}` on line {}",
                            self.declaration_line(*line)
                        ),
                    });
                } else {
                    let name_for_msg = name.clone();
                    match self.names.entry(name) {
                        std::collections::btree_map::Entry::Occupied(_) => {
                            self.diags.push(Diag {
                                line: k.line,
                                col: k.col,
                                msg: format!(
                                    "Name `{name_for_msg}` is already taken by an earlier label"
                                ),
                            });
                        }
                        std::collections::btree_map::Entry::Vacant(slot) => {
                            slot.insert(Place::Shape(box_shape(ink)));
                        }
                    }
                }
            }
            self.push(item);
        }
    }

    /// The options in front of a mark's words: TikZ's `label={[red]…}`.
    ///
    /// A mark is a node in TikZ — `label` and `pin` run `node` again — so its
    /// options are a node's: an ink, an anchor of its own, a name, and for a pin
    /// the look of the line it hangs by. This language gives a node no option
    /// list (a shape is a statement), so what a mark needs of one is read here,
    /// and what is left over is reported like any statement's leftover key.
    pub(in crate::compile) fn mark_opts(
        &mut self,
        opts: Vec<Key>,
        pin: bool,
        k: &Key,
    ) -> MarkOpts {
        let mut out = MarkOpts::default();
        if opts.is_empty() {
            return out;
        }
        let mut keys = Keys::new(opts);
        // A bare palette word is the words' ink: TikZ writes `[red]`, and the
        // word stands where a key would.
        let mut bare: Option<(String, u32)> = None;
        keys.items.retain(|key| {
            if key.value.is_none()
                && bare.is_none()
                && palette::get(split_alpha(&key.name).0).is_some()
            {
                bare = Some((key.name.clone(), key.line));
                false
            } else {
                true
            }
        });
        if let Some((name, line)) = bare {
            out.color = ink_named(&name, line, &mut self.diags);
        }
        if let Some(key) = keys.take("color") {
            match color_of(&key, &mut self.diags) {
                Some(Some(c)) => out.color = Some(c),
                Some(None) => self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: format!(
                        "Text in `{}` always needs a color: `color=none` makes no sense",
                        k.name
                    ),
                }),
                // `color_of` has already said what is wrong with the value.
                None => {}
            }
        }
        if keys.items.iter().any(|key| key.name == "anchor") {
            out.anchor = Some(keys.anchor(&mut self.diags));
        }
        if let Some(key) = keys.take("name") {
            match key.value {
                Some(Value::Ident(word)) => out.name = Some(word),
                _ => self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "`name=` requires an identifier: the box exists only to be referenced as `(name.anchor)`"
                        .to_string(),
                }),
            }
        }
        if let Some(key) = keys.take("pindistance") {
            if !pin {
                self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "`pindistance=` is only for `pin=`: the distance for `label=` goes on the statement (`labeldistance=`)"
                        .to_string(),
                });
            } else {
                match key.value {
                    Some(Value::Num(n)) => out.gap = Some(n as f32),
                    _ => self.diags.push(Diag {
                        line: key.line,
                        col: key.col,
                        msg: "`pindistance=` requires a number: the length of the hairline".to_string(),
                    }),
                }
            }
        }
        if let Some(key) = keys.take("pinedge") {
            if !pin {
                self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "`pinedge=` is only for `pin=`: `label=` has no hairline"
                        .to_string(),
                });
            } else {
                match key.value {
                    Some(Value::Keys(list)) => {
                        let mut line = Keys::new(list);
                        let mut style = Style {
                            stroke: Some(text_dim()),
                            ..Style::default()
                        };
                        apply_style_keys(&mut style, &mut line, &mut self.diags);
                        // `shorten=` is not a style key: it says how much of
                        // the line to leave out, which is geometry.
                        let trim = line.num("shorten", &mut self.diags).unwrap_or(0.0);
                        // `snake` decorates the hairline itself, and
                        // `prelength=` is the straight lead before the first
                        // wave. Both are the pin edge's own, not style keys;
                        // TikZ spells them `decorate` / `decoration={snake,pre
                        // length=4pt}` on `every pin edge`
                        // (`pgfmanual-en-tikz-shapes.tex:2347-2354`).
                        let snake = line.flag("snake", &mut self.diags);
                        let pre = line.take("prelength").and_then(|key| match key.value {
                            Some(Value::Num(n)) if n >= 0.0 => Some(n as f32),
                            Some(Value::Num(_)) => {
                                self.diags.push(Diag {
                                    line: key.line,
                                    col: key.col,
                                    msg: "`prelength=` cannot be negative: it is the straight lead before the snake".into(),
                                });
                                None
                            }
                            _ => {
                                self.diags.push(Diag {
                                    line: key.line,
                                    col: key.col,
                                    msg: "Key `prelength` requires a number".into(),
                                });
                                None
                            }
                        });
                        if snake {
                            out.snake = Some(pre.unwrap_or(0.0));
                        } else if pre.is_some() {
                            self.diags.push(Diag {
                                line: key.line,
                                col: key.col,
                                msg: "`prelength=` sets the straight lead for `snake`: first write `pinedge={snake}`"
                                    .to_string(),
                            });
                        }
                        self.report_leftovers(&line);
                        out.edge = Some((style, trim));
                    }
                    _ => self.diags.push(Diag {
                        line: key.line,
                        col: key.col,
                        msg: "`pinedge=` requires a key group: `pinedge={stroke=blue width=thick}`"
                            .to_string(),
                    }),
                }
            }
        }
        // A mark is a node, so `draw` gives it a border of its own: the words'
        // box stroked, with `inset=` of air around them. `width=` is that
        // stroke's thickness — `{red,draw,thick}` in TikZ, whose bare `thick`
        // is this language's `width=thick`.
        let frame = keys.flag("draw", &mut self.diags);
        if frame {
            out.frame = Some(match keys.take("width") {
                Some(k) => width_of(&k, &mut self.diags).unwrap_or(1.0),
                None => 1.0,
            });
            out.inset = keys.num("inset", &mut self.diags);
        } else {
            for (name, why) in [
                (
                    "width",
                    "`width=` is the stroke width of the frame: the label has no `draw`, so no frame exists to stroke",
                ),
                (
                    "inset",
                    "`inset=` is the distance from text to frame: the label has no `draw`, so there is no frame around the text",
                ),
            ] {
                if let Some(key) = keys.take(name) {
                    self.diags.push(Diag {
                        line: key.line,
                        col: key.col,
                        msg: why.to_string(),
                    });
                }
            }
        }
        // Where the place is measured: TikZ's `absolute` reads the angle on the
        // paper, this language's default reads it in the shape's own frame.
        out.absolute = keys.flag("absolute", &mut self.diags);
        self.report_leftovers(&keys);
        out
    }

    /// What a name in a `meet` stands for: a rim to cross, or a stroke to walk.
    pub(in crate::compile) fn crossable_of(
        &mut self,
        name: &str,
        at: At,
    ) -> Option<Crossable> {
        if self.names.contains_key(name)
            && (self.paths.contains_key(name) || self.regions.contains_key(name))
        {
            self.note(
                at,
                format!(
                    "`{name}` is both a place name and a path name: `meet` requires names that do not conflict"
                ),
            );
            return None;
        }
        if let Some(path) = self.paths.get(name) {
            return Some(Crossable::Stroke(path.geometry.clone()));
        }
        match self.place_of(name) {
            Some(Place::Shape(s)) if s.kind == ShapeKind::Circle => {
                Some(Crossable::Rim {
                    center: s.center,
                    radius: (s.u.0 * s.u.0 + s.u.1 * s.u.1).sqrt(),
                })
            }
            Some(Place::Shape(s)) if s.kind == ShapeKind::Ellipse => {
                self.note(
                    at,
                    format!(
                        "`{name}` is an ellipse: `meet` takes two paths, two circles, or a circle and a straight path; an ellipse has no single radius"
                    ),
                );
                None
            }
            Some(Place::Shape(s)) => {
                self.note(
                    at,
                    format!(
                        "`{name}` is a {}: `meet` takes two paths, two circles, or a circle and a straight path",
                        shape_word(s.kind)
                    ),
                );
                None
            }
            Some(Place::Point(_)) => {
                self.note(
                    at,
                    format!(
                        "`{name}` is a point: `meet` needs a circle rim or a path with `name=`"
                    ),
                );
                None
            }
            None => {
                self.note(at, format!("No circle or path named `{name}`"));
                None
            }
        }
    }
}
