//! Words: boxes, line breaking, anchors, and the runs they are set in.

use super::coords::{Lines, Xf};
use super::style::Keys;
use super::{Compiler, line_gap};
use crate::ast::{Diag, Key, Value, nearest};
use crate::font::{Cut, Face, Font};
use crate::ir::{Anchor, Bounds, MathStyle, P, Rgba};
use crate::math;
use crate::shape::{ANCHORS, Shape, ShapeKind};

/// Move a run's box center around a shared pivot; writers rotate each run
/// around its own box center, so its baseline must retain that local offset.
pub(super) fn turned_text(
    pos: P,
    center: P,
    anchor: Anchor,
    w: f32,
    half: f32,
    turn: f32,
) -> P {
    if turn == 0.0 {
        return pos;
    }
    let (x0, x1) = anchor_span(pos.x, w, anchor);
    let middle = (x0 + x1) / 2.0;
    let dx = middle - center.x;
    let dy = pos.y + half - center.y;
    let (sin, cos) = turn.to_radians().sin_cos();
    P::new(
        center.x + dx * cos - dy * sin - (middle - pos.x),
        center.y + dx * sin + dy * cos - half,
    )
}

/// Half a lower-case `x` at this size, in pixels: how far `mid` sits above the
/// baseline.
///
/// One expression for both readers — a line of type and a shape's box — so the
/// two cannot disagree about what `mid` means.
pub(super) fn half_ex(face: Face, font: &Font, size: f32) -> f32 {
    0.5 * face.x_height(font) * size
}

/// Where a shape's words put their two lines.
///
/// The answer is `Node::lines`, which knows whether the words are one part or
/// two; this is the `None` arm for a shape with no words at all. A formula
/// answers with the type size of the box it sits in — `ex` is the surrounding
/// font's, not the formula's, which is what TeX does too.
pub(super) fn word_lines(node: Option<&Node>, font: &Font) -> Lines {
    match node {
        Some(n) => n.lines(font),
        None => Lines::default(),
    }
}

/// The shape a pair of opposite corners of a statement's own frame makes.
///
/// `half` is how far the corner is from the middle along each of the frame's
/// axes; `gx` carries that frame to the page. One reader for the collect pass
/// (which needs the anchors before the writer runs) and for the writer (which
/// hangs the labels on them), so a name and a label can never disagree about
/// where the border is.
pub(super) fn span_shape(
    center: P,
    half: (f32, f32),
    gx: Xf,
    kind: ShapeKind,
    lines: Lines,
    outer: f32,
    tilt: f32,
) -> Shape {
    let c = gx.apply(center);
    // `outer` is the separation `outersep=` writes, in the statement's own
    // frame: the border the anchors answer with is the written one pushed out
    // by it, while the path itself is still drawn at `half`. PGF reads it the
    // other way round — its saved anchors hold the separation and its
    // background path takes it back out (`pgfmoduleshapes.code.tex:930-1010`,
    // `:1098-1102`) — which is the same pair of points.
    let grow = |h: f32| if h > 0.0 { outer / h } else { 0.0 };
    let (ox, oy) = (grow(half.0), grow(half.1));
    let u = gx.apply(P::new(center.x + half.0 * (1.0 + ox), center.y));
    let v = gx.apply(P::new(center.x, center.y + half.1 * (1.0 + oy)));
    // Both lines are distances from the middle in the shape's own units; as
    // fractions of the half-height they ride every transform `v` rides. The
    // height they are a fraction of is the written one: a separation moves the
    // anchors, not the words on the baseline.
    let lines = lines.over(half.1 * (1.0 + oy));
    Shape {
        center: c,
        u: (u.x - c.x, u.y - c.y),
        v: (v.x - c.x, v.y - c.y),
        kind,
        base: lines.base,
        mid: lines.mid,
        tilt,
    }
}

/// A page-aligned rectangle around `b`, as a shape.
///
/// The box the anchors read is the page's own: PGF makes both a `group`'s
/// `local bounding box` and the `current bounding box` node a `rectangle` out
/// of picture coordinates with an identity transform
/// (`modules/pgfmoduleshapes.code.tex:1147`, `:1116-1123`), so a turned group
/// never turns it. One reader for the two, so the box `(ink.…)` answers with
/// and the box `group name=` hands out cannot disagree about which corners
/// they are.
pub(super) fn box_shape(b: Bounds) -> Shape {
    let center = P::new((b.min.x + b.max.x) / 2.0, (b.min.y + b.max.y) / 2.0);
    let half = ((b.max.x - b.min.x) / 2.0, (b.max.y - b.min.y) / 2.0);
    span_shape(
        center,
        half,
        Xf::IDENTITY,
        ShapeKind::Box,
        Lines::default(),
        0.0,
        0.0,
    )
}

/// The separation a named shape's border answers with, in the statement's own
/// frame.
///
/// `outersep=` is a length of ink, not a coordinate: like `pad` and `corner` it
/// keeps its number when a group is scaled, so it is divided by the scale to
/// travel in a frame that will multiply it back.
pub(super) fn sep(xf: Xf, k: &BoxKeys) -> f32 {
    k.outer.unwrap_or(0.0) / xf.s.abs()
}

/// `outersep=`, read where the shape is written.
///
/// Automatic separation is measured in world pixels, just like a numeric value.
pub(super) fn outer_sep(keys: &mut Keys, diags: &mut Vec<Diag>) -> Option<f32> {
    let k = keys.take("outersep")?;
    match k.value {
        Some(Value::Num(n)) if n >= 0.0 => Some(n as f32),
        Some(Value::Num(_)) => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`outersep=` cannot be negative: anchors must fall outside the border".to_string(),
            });
            None
        }
        Some(Value::Ident(ref s)) if s == "auto" => {
            // Invalid style keys are diagnosed once, when the shape is drawn.
            let mut sink = Vec::new();
            let stroke = keys.items.iter().find(|k| k.name == "stroke");
            let drawn = stroke.map_or(!keys.wrote_ink, |key| {
                super::style::color_of(key, &mut sink).flatten().is_some()
            });
            let width = keys
                .items
                .iter()
                .find(|k| k.name == "width")
                .and_then(|key| super::style::width_of(key, &mut sink))
                .unwrap_or_else(|| crate::ir::Style::default().width);
            Some(if drawn { width * 0.5 } else { 0.0 })
        }
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`outersep=` requires a number in pixels or `auto`: how far outside the border anchors sit".to_string(),
            });
            None
        }
    }
}

/// The three keys that describe a box's geometry, already read.
///
/// `size=` and `pad=` are lengths; `hang` is where the box's anchor sits, as a
/// multiple of each half-side. Both passes need the same three numbers, so they
/// are read once here and passed on rather than re-read (`docs/DESIGN.md`).
#[derive(Clone, Copy)]
pub(super) struct BoxKeys {
    pub(super) size: Option<(f32, f32)>,
    pub(super) hang: Option<Hang>,
    pub(super) pad: Option<f32>,
    /// How far outside the written border the anchors sit: TikZ's `outer sep`,
    /// a length of ink.
    pub(super) outer: Option<f32>,
    /// The frame the shape's words need, if it holds any (`docs/DESIGN.md`).
    pub(super) node: Option<(f32, f32)>,
    /// TikZ's `minimum size`: a floor under both sides of the frame, not a size.
    pub(super) min: Option<f32>,
    /// `minimum width` / `minimum height`: the same floor on one side only.
    pub(super) minw: Option<f32>,
    pub(super) minh: Option<f32>,
    /// `borderrotate=`: the border's own angle, which moves the border and
    /// leaves the words where they are. Only a polygon has one.
    pub(super) border: Option<f32>,
    /// Where the words' baseline and their mid-line sit, as distances above the
    /// middle of the frame. Both `0.0` for a shape with no words.
    pub(super) lines: Lines,
}

/// Which point of a box a coordinate hangs the box by.
///
/// The nine compass words are multiples of the two half-sides, so they are
/// known the moment the word is read. A baseline word is not: how far above the
/// middle the baseline sits depends on the words, and how much of the frame
/// that is depends on the frame's final height, which `min=` and the ellipse's
/// `√2` both move. So the word is kept, and the height is filled in when the
/// box is known.
#[derive(Clone, Copy)]
pub(super) enum Hang {
    /// A compass word: a multiple of each half-side.
    Corner(f32, f32),
    /// `base`, `base_west` or `base_east`: the multiple along the width, with
    /// the height read off the box.
    Base(f32),
    /// `mid`, `mid_west` or `mid_east`: the same, one line higher.
    Mid(f32),
}

/// The words a box may hang by: the nine compass words, and the three that name
/// a baseline. One table for both, so `anchor=base_west` and `(a.base_west)`
/// cannot drift apart.
pub(super) fn hang_word(word: &str) -> Option<Hang> {
    if let Some(sx) = Shape::base_sign(word) {
        return Some(Hang::Base(sx));
    }
    if let Some(sx) = Shape::mid_sign(word) {
        return Some(Hang::Mid(sx));
    }
    Shape::sign(word).map(|(sx, sy)| Hang::Corner(sx, sy))
}

impl BoxKeys {
    /// The floor under the frame's width, and under its height. `min=` is
    /// TikZ's `minimum size`, one number for both sides; the two per-side keys
    /// ask for a taller or a wider box without moving the other side, which is
    /// what `node[minimum height=1cm]` means.
    pub(super) fn floor_w(&self) -> f32 {
        self.min.unwrap_or(0.0).max(self.minw.unwrap_or(0.0))
    }

    pub(super) fn floor_h(&self) -> f32 {
        self.min.unwrap_or(0.0).max(self.minh.unwrap_or(0.0))
    }

    /// Whether any floor was written. `size=` and a floor answer the same
    /// question twice, so one of them has to be refused.
    pub(super) fn has_floor(&self) -> bool {
        self.min.is_some() || self.minw.is_some() || self.minh.is_some()
    }

    /// The anchor a box hangs by, as a multiple of each half-side, for a frame
    /// `h` tall. A word that names a line — `base` or `mid` — keeps its distance
    /// from the middle whatever the frame's height turns out to be; that is what
    /// hanging by it means, and why the height has to wait until now.
    pub(super) fn hang_pair(&self, h: f32) -> (f32, f32) {
        let line = |d: f32| if h > 0.0 { d / (h / 2.0) } else { 0.0 };
        match self.hang {
            Some(Hang::Base(sx)) => (sx, line(self.lines.base)),
            Some(Hang::Mid(sx)) => (sx, line(self.lines.mid)),
            Some(Hang::Corner(sx, sy)) => (sx, sy),
            None => (0.0, 0.0),
        }
    }
}

/// Where a hang word sits on a box.
///
/// The nine compass words, plus the three short spellings `text` has always
/// taken, so that `anchor=` reads the same on a label and on a box.
/// The words `anchor=` on a line of type takes, and the two axes each names.
///
/// The compass words are `Shape::sign`'s table, so `anchor=north_east` and
/// `(a.north_east)` name one point; `base`, `base_west` and `base_east` are the
/// baseline spellings, which only a line of type has. TikZ spells them with a
/// space (`anchor=base west`); here the two halves are joined with `_`, as they
/// are in `(a.north_east)`.
pub(super) fn anchor_pair(word: &str) -> Option<(Anchor, VAlign)> {
    Some(match word {
        "base" => (Anchor::Center, VAlign::Base),
        "base_west" => (Anchor::West, VAlign::Base),
        "base_east" => (Anchor::East, VAlign::Base),
        "mid" => (Anchor::Center, VAlign::Mid),
        "mid_west" => (Anchor::West, VAlign::Mid),
        "mid_east" => (Anchor::East, VAlign::Mid),
        "north" => (Anchor::Center, VAlign::North),
        "south" => (Anchor::Center, VAlign::South),
        "west" => (Anchor::West, VAlign::Center),
        "east" => (Anchor::East, VAlign::Center),
        "center" => (Anchor::Center, VAlign::Center),
        "north_west" => (Anchor::West, VAlign::North),
        "north_east" => (Anchor::East, VAlign::North),
        "south_west" => (Anchor::West, VAlign::South),
        "south_east" => (Anchor::East, VAlign::South),
        _ => return None,
    })
}

/// The words a "did you mean" hint offers for an anchor on a line of type.
pub(super) const ANCHORS_TEXT: [&str; 15] = [
    "base",
    "center",
    "north",
    "south",
    "east",
    "west",
    "north_east",
    "north_west",
    "south_east",
    "south_west",
    "base_west",
    "base_east",
    "mid",
    "mid_west",
    "mid_east",
];

/// A shape's own label — TikZ's *node text*, and the reason a node is one object
/// rather than a box plus a string dropped at its centre.
///
/// The words are measured **before** the shape is sized: PGF's `circle` takes
/// its radius from the text's half diagonal plus `inner sep`
/// (`pgfmoduleshapes.code.tex:1198-1250`), and every other shape grows its frame
/// the same way. `inset=` is that `inner sep`.
///
/// One place we do not copy TikZ: a written `size=` (or `r=`) is **exact** here,
/// and words that do not fit are reported with the numbers, instead of the shape
/// quietly growing past them. TikZ's `minimum size` is a floor and its frame is
/// the max of the two; with `size=` already meaning "this is the size" in a
/// figure, a second, weaker floor is a third way to answer "how big is this box".
pub(super) struct Node {
    /// The words every node has: TikZ's `text` part, which sits in the upper
    /// half when the shape is split.
    pub(super) upper: Part,
    /// The other half of a split shape — `circle … split` — where TikZ's
    /// `\nodepart{lower}` puts its words. `None` for a node of one part.
    pub(super) lower: Option<Part>,
    /// `inner sep`, on every side. One number for the whole node: TikZ has one
    /// `inner sep` too, and the two halves are separated by it, not by a number
    /// of their own.
    pub(super) inset: f32,
}

impl Node {
    /// The box the words need, `inset` included: what the shape has to hold.
    ///
    /// A split node is twice as tall as its taller half plus two insets above
    /// and below, because each half is a part plus one inset on either side of
    /// it — the gap to the divider and the gap to the border. PGF counts the
    /// same three things in its `circle split` radius
    /// (`pgflibraryshapes.multipart.code.tex:53-77`): the taller part's height,
    /// `2 · inner ysep`, and half a line width.
    pub(super) fn frame(&self) -> (f32, f32) {
        let (w, h) = (self.upper.w, self.upper.up + self.upper.down);
        let Some(lower) = &self.lower else {
            return (w + 2.0 * self.inset, h + 2.0 * self.inset);
        };
        let w = w.max(lower.w);
        let h = h.max(lower.up + lower.down);
        (w + 2.0 * self.inset, 2.0 * h + 4.0 * self.inset)
    }

    /// Where the upper half's words put their two lines, measured from the
    /// middle of the shape: the baseline, and half an `x` above it.
    pub(super) fn lines(&self, font: &Font) -> Lines {
        let p = &self.upper;
        let base = (p.down - p.up) / 2.0;
        // A split node's upper part is centred in the upper half, so its
        // baseline is a quarter of the frame higher than a one-part node's.
        let base = base
            + if self.lower.is_some() {
                self.frame().1 / 4.0
            } else {
                0.0
            };
        Lines {
            base,
            mid: base + half_ex(p.face, font, p.size),
        }
    }
}

/// One half of a node's words: what it says, how it is set, and how big it came
/// out. Two of these make a split node; one makes every other.
pub(super) struct Part {
    pub(super) body: NodeBody,
    /// The cut the words are set in. TikZ says this in the style (`font=\itshape`);
    /// a shape here says it as a key, because the shape has no font of its own.
    pub(super) cut: Cut,
    /// Which edge of the ink box the lines are set against.
    pub(super) align: Align,
    /// The ink's box, measured from the baseline: what the shape has to hold.
    ///
    /// `up` and `down` are the words' own box until `textheight=` or
    /// `textdepth=` writes one; a written number replaces the measured one
    /// whole, line gaps included, because it is the author's claim about the
    /// box and not a floor under it (`minh=` is the floor).
    pub(super) w: f32,
    pub(super) up: f32,
    pub(super) down: f32,
    /// The type size the box was measured at.
    pub(super) size: f32,
    /// Which face the box was measured in. A formula keeps it too: its letters
    /// come from the engine's own faces, but `ex` — what `mid` is half of — is
    /// the surrounding text's, as it is in TeX.
    pub(super) face: Face,
    pub(super) color: Rgba,
}

/// A node's words. Two variants because the language has two kinds of run
/// everywhere else — `text` and `math` are separate statements — and a node that
/// took only one would be a third spelling of "put words here".
pub(super) enum NodeBody {
    Text {
        lines: Vec<LabelLine>,
    },
    Math {
        latex: String,
        style: MathStyle,
        set: math::Typeset,
    },
}

/// One line of a label, with the width it was measured at.
///
/// The width is kept rather than measured again: the block's own width is the
/// widest line, and `align=` needs each line's own width to place it against an
/// edge of that block.
pub(super) struct LabelLine {
    pub(super) text: String,
    pub(super) w: f32,
    /// Whether this line ends where the column ran out — a break this compiler
    /// made, with more of the same paragraph below it. TikZ's `justify` reaches
    /// exactly these lines: the last line of a paragraph, and every line the
    /// author ended with `\\`, keep their ragged right border (TeX gives those
    /// two an infinite stretch at the end, so the glue between words never
    /// stretches).
    pub(super) broken: bool,
}

/// What setting one justified line needs: the column it has to reach, and the
/// type it is set in.
///
/// The rest of the block's numbers — the baseline, the line gaps — are the same
/// for every line and already spent by the time a word is placed.
#[derive(Clone, Copy)]
pub(super) struct Justified {
    pub(super) column: f32,
    pub(super) size: f32,
    pub(super) face: Face,
    pub(super) cut: Cut,
    pub(super) color: Rgba,
}

/// Which edge of a box's ink the lines are set against — TikZ's `align`, without
/// the values that only change how a *broken* right border looks (`flush left`
/// and its two siblings say the same thing here: the breaks are the same, and
/// the border left over is ragged either way).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Align {
    Left,
    Center,
    Right,
    /// Both edges flush: the gaps between words grow until the line reaches the
    /// column. TikZ's `justify` — `pgfmanual-en-tikz-shapes.tex:1057-1067`.
    Justify,
}

/// `textheight=` / `textdepth=`: how tall the words' box is, in pixels.
///
/// A written box is the author's claim about the words, so it has to be a
/// length: zero is allowed (a box with no height is a line), a negative one is
/// not a box at all.
pub(super) fn box_side(
    keys: &mut Keys,
    name: &str,
    note: &mut Vec<Diag>,
) -> Option<f32> {
    let k = keys.take(name)?;
    let what = if name == "textheight" {
        "height"
    } else {
        "depth"
    };
    match k.value {
        Some(Value::Num(n)) if n >= 0.0 => Some(n as f32),
        Some(Value::Num(_)) => {
            note.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "`{name}=` cannot be negative: it is the {what} of the text box"
                ),
            });
            None
        }
        _ => {
            note.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "`{name}=` requires a number: it is the {what} of the text box"
                ),
            });
            None
        }
    }
}

/// How one part's words are set: the type, the face, and the box the author
/// wrote instead of measuring.
///
/// A split node has two of these, and the lower one starts as a copy of the
/// upper: TikZ's `every lower node part` style is empty until someone fills it
/// in, so a half that says nothing about its face is set like the other half.
#[derive(Clone, Copy)]
pub(super) struct TextLook {
    pub(super) size: f32,
    pub(super) cut: Cut,
    pub(super) face: Face,
    pub(super) color: Rgba,
    pub(super) align: Align,
    pub(super) textwidth: Option<f32>,
    pub(super) textheight: Option<f32>,
    pub(super) textdepth: Option<f32>,
}

/// The words a shape holds, read from the statement's own keys.
///
/// A free function rather than a method because two passes read it: the collect
/// pass sizes a named shape's box before the writer runs, and it has nowhere to
/// put a complaint. The writer hands in its own list; the collect pass hands in a
/// scratch one and drops it, so a label that does not set is reported once.
///
/// The keys are read from the statement as written, not through `style=` chains:
/// `text=`/`math=` are the words themselves, and a node whose words came out of
/// a style would be a node whose size depends on what `style=` happened to mean.
/// `split` and `lower=` are read the same way, for the same reason: the frame is
/// twice as tall when the shape has two halves.
pub(super) fn node_in(items: &[Key], font: &Font, note: &mut Vec<Diag>) -> Option<Node> {
    let mut keys = Keys::new(items.to_vec());
    let text = keys.take("text");
    let math = keys.take("math");
    let lower = keys.take("lower");
    let lowermath = keys.take("lowermath");
    let split = keys.flag("split", note);
    let upper_given = text.is_some() || math.is_some();
    let lower_given = lower.is_some() || lowermath.is_some();
    if split && !(upper_given && lower_given) {
        let at = lower
            .as_ref()
            .or(lowermath.as_ref())
            .or(text.as_ref())
            .or(math.as_ref());
        note.push(Diag {
            line: at.map_or(1, |k| k.line),
            col: at.map_or(1, |k| k.col),
            msg: "`split` requires two text parts: write the upper half with `text=` / `math=` and the lower with `lower=` / `lowermath=`"
                .into(),
        });
        return None;
    }
    if !split && lower_given {
        let at = lower.as_ref().or(lowermath.as_ref());
        note.push(Diag {
            line: at.map_or(1, |k| k.line),
            col: at.map_or(1, |k| k.col),
            msg: "`lower=` / `lowermath=` are the lower half of a split shape: only `circle … split` has two text parts"
                .into(),
        });
        return None;
    }
    if !upper_given {
        if let Some(k) = keys.take("inset") {
            note.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`inset=` is the distance from text to border: this shape contains no text".into(),
            });
        }
        // The text box's height and depth are the words' box, so a shape
        // with no words has nothing to be tall: the same sentence `inset=`
        // gets, for the same reason.
        for name in ["textheight", "textdepth"] {
            if let Some(k) = keys.take(name) {
                note.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("`{name}=` gives the height and depth of the text box: this shape contains no text"),
                });
            }
        }
        return None;
    }
    let size = keys.size("font", note).unwrap_or(12.0);
    let color = keys.ink_color("color", Rgba::rgb(0.95, 0.97, 1.0), note);
    let inset = keys.num("inset", note).unwrap_or(3.0);
    // TikZ's `text height` / `text depth`: the words' box written instead of
    // measured (`pgfmanual-en-tikz-shapes.tex:1143-1165`). `textwidth=` writes
    // the width the same way, and a written height replaces the whole of it —
    // the gaps between lines are part of what the author wrote, not added to it.
    let textheight = box_side(&mut keys, "textheight", note);
    let textdepth = box_side(&mut keys, "textdepth", note);
    let cut = keys.cut(note);
    let face = keys.face(note);
    // Which edge the lines are set against. A one-line label cannot show the
    // difference, so this is read for every label and used only by a block.
    let align = match keys.take("align") {
        None => Align::Center,
        Some(k) => {
            let word = match &k.value {
                Some(Value::Ident(word)) => match word.as_str() {
                    "left" => Some(Align::Left),
                    "center" => Some(Align::Center),
                    "right" => Some(Align::Right),
                    "justify" => Some(Align::Justify),
                    _ => None,
                },
                _ => None,
            };
            match word {
                Some(align) => align,
                None => {
                    note.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`align=` accepts `left`, `center`, `right`, `justify`: which side the lines of text align to"
                            .into(),
                    });
                    return None;
                }
            }
        }
    };
    // `textwidth=` is TikZ's `text width`: the column the words are broken to.
    // A key rather than something measured from the frame, because "this wide"
    // is what the author decides and the frame is what follows it.
    let textwidth = match keys.take("textwidth") {
        None => None,
        Some(k) => match k.value {
            Some(Value::Num(n)) if (n as f32) > 0.0 => Some(n as f32),
            Some(Value::Num(_)) => {
                note.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`textwidth=` requires a positive number: the column width for wrapping".into(),
                });
                return None;
            }
            _ => {
                note.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`textwidth=` requires a number".into(),
                });
                return None;
            }
        },
    };
    let look = TextLook {
        size,
        cut,
        face,
        color,
        align,
        textwidth,
        textheight,
        textdepth,
    };
    let upper = part_in(text, math, ("text", "math"), look, font, note)?;
    let lower = if split {
        let half = TextLook {
            size: keys.size("lowerfont", note).unwrap_or(look.size),
            cut: keys.cut_named("lowercut", note).unwrap_or(look.cut),
            face: keys.face_named("lowerface", note).unwrap_or(look.face),
            color: keys.ink_color("lowercolor", look.color, note),
            ..look
        };
        Some(part_in(
            lower,
            lowermath,
            ("lower", "lowermath"),
            half,
            font,
            note,
        )?)
    } else {
        None
    };
    Some(Node {
        upper,
        lower,
        inset,
    })
}

/// One part's words: a string broken into lines, or a formula.
///
/// `names` is what this part's two keys are called, so that a mistake inside the
/// lower half says `lower=` and not `text=`.
pub(super) fn part_in(
    text: Option<Key>,
    math: Option<Key>,
    names: (&str, &str),
    look: TextLook,
    font: &Font,
    note: &mut Vec<Diag>,
) -> Option<Part> {
    let TextLook {
        size,
        cut,
        face,
        color,
        align,
        textwidth,
        textheight,
        textdepth,
    } = look;
    let (text_name, math_name) = names;
    if let (Some(_), Some(second)) = (&text, &math) {
        note.push(Diag {
            line: second.line,
            col: second.col,
            msg: format!("`{text_name}=` and `{math_name}=` cannot both be written: one part holds only one kind of content"),
        });
        return None;
    }
    if let Some(k) = text {
        let Some(Value::Str(body)) = k.value else {
            note.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("`{text_name}=` requires a quoted string"),
            });
            return None;
        };
        // The two characters a `text` statement breaks lines on, and the same
        // line gap between the baselines. The spaces beside a break are not set:
        // a manual that writes `This is a\\ demonstration` means an indent only
        // if the author drew one, and TeX drops them too.
        let parts: Vec<&str> = body.split("\\n").collect();
        let last = parts.len() - 1;
        let texts: Vec<String> = parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                if last == 0 {
                    (*part).to_string()
                } else {
                    let head = if i == 0 { *part } else { part.trim_start() };
                    if i == last {
                        head.to_string()
                    } else {
                        head.trim_end().to_string()
                    }
                }
            })
            .collect();
        // A written `textwidth=` breaks every paragraph to that column. `\n`
        // still forces a break, and each forced line is broken on its own: the
        // author asked for that break, not for a paragraph.
        //
        // Every piece of a paragraph but its last ends where the column ran
        // out; that is the break `align=justify` stretches, and the reason a
        // last line and a written break are not stretched (see `LabelLine`).
        let mut lines: Vec<LabelLine> = Vec::new();
        match textwidth {
            Some(width) => {
                for one in &texts {
                    let pieces = match wrap_line(face, font, cut, size, one, width) {
                        Ok(pieces) => pieces,
                        Err((word, w)) => {
                            note.push(Diag {
                                line: k.line,
                                col: k.col,
                                msg: format!(
                                    "`textwidth=` cannot fit `{word}`: it needs {w:.1}, but this column is only {width:.1}"
                                ),
                            });
                            return None;
                        }
                    };
                    let last = pieces.len() - 1;
                    for (i, piece) in pieces.into_iter().enumerate() {
                        lines.push(LabelLine {
                            w: face.width(font, cut, &piece, size),
                            text: piece,
                            broken: i < last,
                        });
                    }
                }
            }
            None => {
                for text in &texts {
                    lines.push(LabelLine {
                        w: face.width(font, cut, text, size),
                        text: text.clone(),
                        broken: false,
                    });
                }
            }
        }
        // The box is the widest line, and the first line's ascent plus the last
        // line's descent: the breaks in between are whole line gaps. A written
        // width is kept even when every line is shorter — that is what the
        // author asked the frame to be.
        let w = textwidth
            .unwrap_or_else(|| lines.iter().fold(0.0f32, |wide, line| wide.max(line.w)));
        let up = textheight.unwrap_or_else(|| {
            face.ascent(font) * size + (lines.len() - 1) as f32 * line_gap(size)
        });
        let down = textdepth.unwrap_or_else(|| face.descent(font) * size);
        return Some(Part {
            body: NodeBody::Text { lines },
            cut,
            align,
            w,
            up,
            down,
            face,
            size,
            color,
        });
    }
    let Some(k) = math else {
        unreachable!("both forms absent should have returned above")
    };
    if textwidth.is_some() {
        note.push(Diag {
            line: k.line,
            col: k.col,
            msg: format!(
                "`textwidth=` applies only to `{text_name}=`: a formula's width is computed by the typesetter and does not wrap"
            ),
        });
        return None;
    }
    let Some(Value::Str(latex)) = k.value else {
        note.push(Diag {
            line: k.line,
            col: k.col,
            msg: format!("`{math_name}=` requires a quoted string"),
        });
        return None;
    };
    // A node's formula is set the way TikZ sets node text: text style, never
    // display — a display formula is taller than the line it sits in.
    if cut != Cut::Plain {
        note.push(Diag {
            line: k.line,
            col: k.col,
            msg: "`cut=` applies only to `text=`: slant in a formula is decided by the formula itself".into(),
        });
        return None;
    }
    if align != Align::Center {
        note.push(Diag {
            line: k.line,
            col: k.col,
            msg: "`align=` applies only to `text=`: a formula is one line and has no side to align".into(),
        });
        return None;
    }
    match math::typeset(&latex, size, color, MathStyle::Inline) {
        Ok(set) => {
            let (w, up, down) = (
                set.metrics.width,
                textheight.unwrap_or(set.metrics.ascent),
                textdepth.unwrap_or(set.metrics.descent),
            );
            Some(Part {
                body: NodeBody::Math {
                    latex,
                    style: MathStyle::Inline,
                    set,
                },
                cut,
                align,
                w,
                up,
                down,
                size,
                face,
                color,
            })
        }
        Err(why) => {
            note.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("Cannot typeset `{math_name}=`: {why}"),
            });
            None
        }
    }
}

/// Breaks one line of type into the pieces that fit `width`.
///
/// A break falls after a space or between two characters of a run written
/// without spaces: Chinese breaks between characters, and a hyphen is a place a
/// word may be cut. Punctuation that closes a phrase stays on the line it
/// closes, and punctuation that opens one stays on the line it opens — a `。`
/// at the head of a line is the one thing a reader notices.
///
/// The spaces beside a break are not set, the same rule a written `\n` follows.
/// A run wider than the column on its own comes back with its width: a figure
/// has no page to overflow onto, and a frame narrower than the word inside it
/// draws a lie.
pub(super) fn wrap_line(
    face: Face,
    font: &Font,
    cut: Cut,
    size: f32,
    line: &str,
    width: f32,
) -> Result<Vec<String>, (String, f32)> {
    if line.trim().is_empty() {
        return Ok(vec![String::new()]);
    }
    let mut out: Vec<String> = Vec::new();
    let mut start = 0;
    while start < line.len() {
        // The spaces a break left behind are a gap, not a line of their own.
        start = line.len() - line[start..].trim_start().len();
        if start >= line.len() {
            break;
        }
        let mut best: Option<usize> = None;
        let mut end = start;
        for ch in line[start..].chars() {
            end += ch.len_utf8();
            if face.width(font, cut, &line[start..end], size) > width + 1e-3 {
                break;
            }
            if end == line.len() {
                best = Some(end);
                break;
            }
            if may_break(&line[start..end], &line[end..]) {
                best = Some(end);
            }
        }
        let Some(end) = best else {
            // Not one atom fits: name the first one and what it asks for.
            let mut stop = start;
            for ch in line[start..].chars() {
                stop += ch.len_utf8();
                if stop < line.len() && may_break(&line[start..stop], &line[stop..]) {
                    break;
                }
            }
            let word = line[start..stop].trim().to_string();
            let w = face.width(font, cut, &word, size);
            return Err((word, w));
        };
        out.push(line[start..end].trim_end().to_string());
        start = end;
    }
    Ok(out)
}

/// Which edge of the words' box `align=` sets a line against: the sideways
/// offset from the box's centre, and the anchor that lands on it.
///
/// `justify` sets both edges, so a line that does not stretch — the last of a
/// paragraph, a line of one word — starts at the left edge, which is what
/// TikZ's `justify` does without a `text width` (`pgfmanual-en-tikz-shapes.tex:1057-1058`).
pub(super) fn edge(align: Align, w: f32) -> (f32, Anchor) {
    match align {
        Align::Left | Align::Justify => (-w / 2.0, Anchor::West),
        Align::Center => (0.0, Anchor::Center),
        Align::Right => (w / 2.0, Anchor::East),
    }
}

/// Whether a line has a gap for `align=justify` to widen.
///
/// The gaps are the spaces between words, so a line of one word offers none —
/// and neither does a line of Chinese, which this language breaks between
/// characters: there is no glue to stretch, and the line keeps its ragged
/// border, as TeX's does when the interword glue is missing.
pub(super) fn stretches(line: &str) -> bool {
    line.split(' ').filter(|word| !word.is_empty()).count() > 1
}

/// Whether a line may end between these slices, dropping adjacent spaces.
fn may_break(before: &str, after: &str) -> bool {
    // Dropping a gap must not strand punctuation at either edge of a line.
    if before.trim_end().ends_with(NO_BREAK_AFTER)
        || after.trim_start().starts_with(NO_BREAK_BEFORE)
    {
        return false;
    }
    let (Some(a), Some(b)) = (before.chars().next_back(), after.chars().next()) else {
        return false;
    };
    if a.is_whitespace() || b.is_whitespace() {
        // One gap between words, never a line break inside it.
        return !(a.is_whitespace() && b.is_whitespace());
    }
    if a == '-' {
        return b != '-';
    }
    is_cjk(a) || is_cjk(b)
}

/// A character Chinese type sets without spaces between its neighbours.
pub(super) fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x2E80..=0x9FFF | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFFEF
    )
}

/// Punctuation that may not start a line.
pub(super) const NO_BREAK_BEFORE: &[char] = &[
    '，', '。', '、', '；', '：', '？', '！', '）', '」', '』', '》', '〉', '】', '”',
    '’', ',', '.', ';', ':', '?', '!', ')', ']', '}', '%',
];

/// Punctuation that may not end a line.
pub(super) const NO_BREAK_AFTER: &[char] =
    &['（', '「', '『', '《', '〈', '【', '“', '‘', '(', '[', '{'];

/// A line of type's own ground (`bg=`), in the words the box needs.
///
/// `up`/`down` are the ink's reach from the baseline, already in pixels: a run
/// gets them from the font table, a formula from the typesetter's measured box.
/// `turn` is the run's angle, carried so the patch can refuse to be built under
/// a run that no longer sits square on it.
pub(super) struct Patch {
    pub(super) w: f32,
    pub(super) up: f32,
    pub(super) down: f32,
    pub(super) anchor: Anchor,
    pub(super) inset: f32,
    pub(super) color: Rgba,
    pub(super) turn: f32,
}

pub(super) fn anchor_span(x: f32, w: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + w),
        Anchor::Center => (x - w * 0.5, x + w * 0.5),
        Anchor::East => (x - w, x),
    }
}

/// The unit vector from `from` to `to`, and `(0, 0)` when they are one point.
pub(super) fn toward(from: P, to: P) -> (f32, f32) {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let len = (dx * dx + dy * dy).sqrt();
    if len == 0.0 {
        (0.0, 0.0)
    } else {
        (dx / len, dy / len)
    }
}

/// Which way a box hung by this side moves when it has to grow inward: a box
/// whose `west` edge sits on a point moves east to keep its border there while
/// its words make room for a frame.
pub(super) fn inward(anchor: Anchor) -> f32 {
    match anchor {
        Anchor::West => 1.0,
        Anchor::East => -1.0,
        Anchor::Center => 0.0,
    }
}

/// The same for the vertical side. A frame's border is its em box, so `base`
/// and `mid` — which sit inside that box rather than on an edge of it — have
/// nowhere to move to.
pub(super) fn inward_y(valign: VAlign) -> f32 {
    match valign {
        VAlign::North => -1.0,
        VAlign::South => 1.0,
        VAlign::Center | VAlign::Base | VAlign::Mid => 0.0,
    }
}

/// Which part of a line of text its point names, vertically.
///
/// The three box words are the ones a shape has too — `north` is the top of the
/// line box, `center` its middle, `south` its bottom — and `base` is the
/// baseline, which a shape does not have. A word may name both axes at once
/// (`north_east`); the horizontal half is `Anchor`, and it is the same table a
/// shape reads for `(name.north_east)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VAlign {
    /// The top of the line box.
    North,
    /// The middle of the line box: what a row of a table means.
    Center,
    /// The bottom of the line box.
    South,
    /// The baseline. What a point on a page usually means, and the default.
    Base,
    /// Half a lower-case `x` above the baseline: TikZ's `mid`, which centres a
    /// row of words whose tails would make their middles wobble.
    Mid,
}

impl VAlign {
    /// How far the baseline sits from the named edge, in pixels, upwards, for
    /// a block of `lines` lines whose baselines are one `line_gap` apart.
    ///
    /// Only the lines *below* the first matter: the anchor names the edge of the
    /// whole block, and every line after the first sits lower. `north` and `base`
    /// are therefore the same whatever the count is.
    pub(super) fn shift(self, face: Face, size: f32, font: &Font, lines: usize) -> f32 {
        let below = (lines.saturating_sub(1)) as f32 * line_gap(size);
        match self {
            VAlign::Base => 0.0,
            VAlign::Mid => -half_ex(face, font, size),
            VAlign::Center => -face.half(font) * size + below / 2.0,
            VAlign::North => -face.ascent(font) * size,
            VAlign::South => face.descent(font) * size + below,
        }
    }

    /// The same, for a formula: the engine measured its box, and those numbers
    /// are the ones to place it by — a formula's descent is deeper than a line
    /// of text's, so `north` / `south` / `center` come from `metrics`.
    pub(super) fn shift_math(self, up: f32, down: f32, ex: f32) -> f32 {
        match self {
            VAlign::Base => 0.0,
            VAlign::Mid => -ex,
            VAlign::Center => -(up - down) * 0.5,
            VAlign::North => -up,
            VAlign::South => down,
        }
    }
}

impl Keys {
    /// `anchor=` on a run of text or a formula: which point of its box the
    /// coordinate names.
    ///
    /// One word may name both axes. The nine compass words are the ones a shape
    /// reads for `(name.north_east)` — one table, two readers — and `base`, plus
    /// `base_west` / `base_east`, are the three a line of type has and a shape
    /// does not. So `anchor=` says the same thing on a label and on a box, as in
    /// TikZ, and `west` is the middle of the left edge there too.
    pub(super) fn anchor(&mut self, diags: &mut Vec<Diag>) -> (Anchor, VAlign) {
        let Some(k) = self.take("anchor") else {
            return (Anchor::West, VAlign::Base);
        };
        match k.value {
            Some(Value::Ident(name)) => match anchor_pair(&name) {
                Some(pair) => pair,
                None => {
                    let hint = nearest(&name, &ANCHORS_TEXT)
                        .map(|n| format!(" (did you mean `{n}`?)"))
                        .unwrap_or_default();
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "Unknown `anchor={name}`{hint}; anchors are {}",
                            ANCHORS_TEXT.join(" ")
                        ),
                    });
                    (Anchor::West, VAlign::Base)
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`anchor=` requires an anchor name, such as `base` or `north_east`"
                        .to_string(),
                });
                (Anchor::West, VAlign::Base)
            }
        }
    }

    /// `valign=` was the vertical half of the anchor, before `anchor=` took both
    /// axes. It still reads, so that an old figure says what to write instead of
    /// "unknown key", and it maps onto the word that means the same point.
    pub(super) fn valign(&mut self, diags: &mut Vec<Diag>) -> Option<VAlign> {
        let k = self.take("valign")?;
        let word = match &k.value {
            Some(Value::Ident(word)) => word.as_str(),
            _ => "",
        };
        let today = match word {
            "base" => "base",
            "middle" => "center",
            "top" => "north",
            "bottom" => "south",
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`valign=` accepts `base`, `middle`, `top`, `bottom`"
                        .to_string(),
                });
                return None;
            }
        };
        diags.push(Diag {
            line: k.line,
            col: k.col,
            msg: format!(
                "`valign={word}` is merged into `anchor=`: write `anchor={today}` here"
            ),
        });
        Some(match word {
            "middle" => VAlign::Center,
            "top" => VAlign::North,
            "bottom" => VAlign::South,
            _ => VAlign::Base,
        })
    }

    /// `anchor=` on a box: which of its twelve points the box is hung by.
    pub(super) fn hang(&mut self, diags: &mut Vec<Diag>) -> Option<Hang> {
        let k = self.take("anchor")?;
        let Some(Value::Ident(word)) = k.value else {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`anchor=` requires an anchor name, such as `west` or `north_east`"
                    .to_string(),
            });
            return None;
        };
        match hang_word(&word) {
            Some(hang) => Some(hang),
            None => {
                let hint = nearest(&word, &ANCHORS)
                    .map(|n| format!(" (did you mean `{n}`?)"))
                    .unwrap_or_default();
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "Unknown `anchor={word}`{hint}; anchors are {}",
                        ANCHORS.join(" ")
                    ),
                });
                None
            }
        }
    }
}

impl Compiler {
    /// `size=`, `anchor=` and `pad=`, read through `style=` chains and without a
    /// word about anything wrong on the way.
    pub(super) fn box_keys(&self, keys: &[Key], font: &Font) -> BoxKeys {
        // A label's words are measured here too, silently: the collect pass has
        // to know how big a named shape is before the writer runs. What is wrong
        // with a label (and there are only two things that can be) is the
        // writer's sentence to say.
        let mut sink = Vec::new();
        let node = node_in(keys, font, &mut sink);
        BoxKeys {
            size: self.pair_in(keys, "size", 0),
            hang: self
                .ident_in(keys, "anchor", 0)
                .and_then(|word| hang_word(&word)),
            pad: self.num_in(keys, "pad", 0),
            outer: if self.ident_in(keys, "outersep", 0).as_deref() == Some("auto") {
                let mut expanded = Keys::new(keys.to_vec());
                expanded.items = ["outersep", "stroke", "width"]
                    .iter()
                    .filter_map(|name| self.key_in(keys, name, 0))
                    .collect();
                outer_sep(&mut expanded, &mut sink)
            } else {
                self.num_in(keys, "outersep", 0)
            },
            node: node.as_ref().map(|n| self.node_box(n)),
            min: self.num_in(keys, "min", 0),
            minw: self.num_in(keys, "minw", 0),
            minh: self.num_in(keys, "minh", 0),
            border: self.num_in(keys, "borderrotate", 0),
            // The words' baseline, as a distance above the middle of their
            // frame: `push_node` puts a run at `+(down - up)/2`, so that is
            // where the shape's `base` anchors have to be.
            lines: word_lines(node.as_ref(), font),
        }
    }
}
