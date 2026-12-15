//! TikZ's arrow-tip specifications, read into heads.
//!
//! `docs/HELIXLANG.md` §2.3「箭头样式」 has the grammar; this module is the reader. A
//! specification is TikZ's own text — `->`, `-{Stealth[length=8, open]}`,
//! `>->`, `<<<->>>` — because the manual's whole chapter on arrows is written
//! in it, and the alternative (a flat key per parameter) is thirteen keys that
//! nothing but an arrow tip would ever use.
//!
//! It is quoted in the language (`arrow="-Stealth"`) for the same reason a
//! label is: what lies between the quotes is one literal, and the layer that
//! reads it is here, not the key grammar. That also keeps `[` `]` `>` `<` out
//! of the tokeniser, where they would fight with `[shift=]` and with the paths
//! themselves.

use crate::geom;
use crate::ir::{
    Arrow, Heads, MAX_TIPS, P, Rgba, Style, Tip, TipFill, TipKind, TipMode,
};
use crate::palette;
use crate::units::PT;

/// The path a spec is read against: how wide its stroke is, and how wide a
/// doubled stroke covers.
#[derive(Clone, Copy)]
struct Frame {
    /// The path's own line width.
    width: f32,
    /// What the stroke covers across: `2 · width + core` for a doubled line.
    total: f32,
}

/// A length written in an arrow key: a dimension plus factors of the line
/// width and of the outer line width.
///
/// TikZ's `length=0pt 3 .5` is dimension 0, three line widths, and an outer
/// factor of one half; the factor decides which of the two widths a doubled
/// line contributes (`pgfmanual-en-tikz-arrows.tex:317-356`).
#[derive(Clone, Copy)]
struct Size {
    dim: f32,
    lwf: f32,
    outer: f32,
}

impl Size {
    fn at(self, f: Frame) -> f32 {
        let w = self.outer * f.width + (1.0 - self.outer) * f.total;
        self.dim + self.lwf * w
    }
}

/// A length written as a multiple of the tip's own length: `width'`.
#[derive(Clone, Copy)]
struct OfLength {
    dim: f32,
    lf: f32,
    lwf: f32,
}

impl OfLength {
    fn at(self, f: Frame, length: f32) -> f32 {
        self.dim + self.lf * length + self.lwf * f.total
    }
}

#[derive(Clone, Copy)]
enum LineWidth {
    Stroke(Size),
    Length(OfLength),
}

/// The options written after one tip, before they are resolved.
///
/// Collected rather than applied in place because two of them look at the
/// length: `width'` is a multiple of it, and TikZ promises that a later
/// `length=` still counts (`pgfmanual-en-tikz-arrows.tex:450-458`).
#[derive(Clone, Copy, Default)]
struct Opts {
    length: Option<Size>,
    width: Option<Size>,
    width_of: Option<OfLength>,
    inset: Option<Size>,
    inset_of: Option<OfLength>,
    angle: Option<(f32, Size)>,
    angle_of: Option<f32>,
    line: Option<LineWidth>,
    sep: Option<Size>,
    fill: Option<TipFill>,
    ink: Option<Option<Rgba>>,
    scale_l: Option<f32>,
    scale_w: Option<f32>,
    slant: Option<f32>,
    arc: Option<f32>,
    reversed: bool,
    harpoon: bool,
    swap: bool,
    cap: Option<bool>,
    join: Option<bool>,
    mode: Option<TipMode>,
}

/// Reads `arrow=`'s quoted value.
///
/// Returns the ends the spec asks for together with the tips themselves: an
/// empty side means "no head there", which is what `-Stealth` says.
pub(crate) fn read(
    spec: &str,
    width: f32,
    core: Option<f32>,
) -> Result<(Arrow, Heads), String> {
    let chars: Vec<char> = spec.chars().collect();
    let mut at = 0;
    let mut depth = 0i32;
    let mut dash = None;
    while at < chars.len() {
        match chars[at] {
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            '-' if depth == 0 => {
                dash = Some(at);
                break;
            }
            _ => {}
        }
        at += 1;
    }
    let Some(dash) = dash else {
        return Err(format!(
            "`{spec}` is not an arrow style: write it as `start-end`, with either half possibly empty (`->`, `-Stealth`, `>->`)"
        ));
    };
    let frame = Frame {
        width,
        total: match core {
            Some(c) => 2.0 * width + c,
            None => width,
        },
    };
    let start = side(&chars[..dash], frame, false)?;
    let mut end = side(&chars[dash + 1..], frame, true)?;
    // TikZ lists an end specification from the path outwards — the last tip
    // written is the one at the very end (`pgfmanual-en-tikz-arrows.tex:1380-1383`)
    // — while a start specification is listed the other way round. Flipping the
    // end here means one order everywhere: `[0]` is the outermost tip.
    end.tips.reverse();
    if start.tips.len() > MAX_TIPS || end.tips.len() > MAX_TIPS {
        return Err(format!("An end can stack at most {MAX_TIPS} arrows"));
    }
    let arrow = match (start.tips.is_empty(), end.tips.is_empty()) {
        (true, true) => Arrow::No,
        (false, true) => Arrow::Start,
        (true, false) => Arrow::End,
        (false, false) => Arrow::Both,
    };
    // The dot names the tip on the path's own side of it: the first one written
    // after it at the start, the last one written before it at the end. In this
    // one order those are `k` and `n - k` (`pgfmanual-en-tikz-arrows.tex:1537-1560`).
    let nend = end.tips.len();
    let mut heads = Heads::NONE;
    for (slot, tip) in heads.start.iter_mut().zip(&start.tips) {
        *slot = *tip;
    }
    for (slot, tip) in heads.end.iter_mut().zip(&end.tips) {
        *slot = *tip;
    }
    heads.nstart = start.tips.len();
    heads.nend = nend;
    heads.stop_start = start.dot.map_or(0, |k| k as u8);
    heads.stop_end = end.dot.map_or(0, |k| (nend - k) as u8);
    heads.quick_start = start.quick;
    heads.quick_end = end.quick;
    Ok((arrow, heads))
}

/// How much of the path each end gives up to its tips.
///
/// Zero when nothing needs it: a tip that draws no ink of its own, or a stack
/// of them, leaves the path as it was written. Every tip that does draw asks
/// the line to stop inside it — a filled one too, because its outline is nought
/// wide at its point and the stroke's square end would stand in that notch; see
/// [`Tip::shorten`].
///
/// The line reaches the outermost tip unless a `.` says otherwise — TikZ's rule
/// — so the tips further in are threaded by it. The dot's count is the tip the
/// line stops at; a count of `n` means no tip at all, and the line stops behind
/// the whole stack.
///
/// Public because it is a contract, not a helper: a renderer that draws the IR
/// itself puts each tip back where the path *used to* end, and the sum it needs
/// is this one. Copying it is how the two drift apart — a change to the way the
/// parts are added would then be wrong in the copy, and wrong silently.
pub fn shortening(heads: &Heads, arrow: Arrow, width: f32) -> (f32, f32) {
    let at = |end, on: bool, stop: u8| {
        if !on {
            return 0.0;
        }
        let (tips, n) = heads.list(end, width);
        if n == 0 || !tips[..n].iter().any(|t| t.shorten(width) > 0.0) {
            return 0.0;
        }
        let b = (stop as usize).min(n);
        // Everything outside the tip the line stops at is threaded: the line
        // runs through those to their own backs, so each of them costs its
        // painted length (`length` plus the ink in front of its point).
        let mut back: f32 = tips[..b]
            .iter()
            .map(|t| t.length + t.lead(width) + t.sep)
            .sum();
        if b < n {
            back += tips[b].shorten(width);
        }
        back.max(0.0)
    };
    (
        at(
            Arrow::Start,
            matches!(arrow, Arrow::Start | Arrow::Both),
            heads.stop_start,
        ),
        at(
            Arrow::End,
            matches!(arrow, Arrow::End | Arrow::Both),
            heads.stop_end,
        ),
    )
}

/// One side of a specification: its tips, and how many of them come before a `.`.
struct Side {
    tips: Vec<Tip>,
    dot: Option<usize>,
    /// A `quick` was written anywhere in this side.
    quick: bool,
}

/// Reads one side of the specification.
///
/// `tail` says this is the end specification: `<` there is the barb turned
/// round, since a tip's frame already points out of the path
/// (`pgfmanual-en-tikz-arrows.tex:103-109`).
fn side(cs: &[char], f: Frame, tail: bool) -> Result<Side, String> {
    let mut out: Vec<Tip> = Vec::new();
    let mut dot: Option<usize> = None;
    let mut all = Opts::default();
    // A `quick` written anywhere on this side, before or after a name. Every
    // tip's mode starts as `Quick`, so the mode alone cannot tell "written"
    // from "not written", and the cut the line takes hangs on that.
    let mut asked = false;
    let mut at = 0;
    while at < cs.len() {
        match cs[at] {
            c if c.is_whitespace() => at += 1,
            '[' => {
                let (body, next) = bracket(cs, at)?;
                let opts = options(&body)?;
                if opts.mode == Some(TipMode::Quick) {
                    asked = true;
                }
                if let Some(last) = out.last_mut() {
                    *last = apply(*last, opts, f);
                } else {
                    all = merge(all, opts);
                }
                at = next;
            }
            '{' => {
                let (body, next) = brace(cs, at)?;
                let inner = side(&body, f, tail)?;
                let base = out.len();
                for tip in inner.tips {
                    push(&mut out, tip)?;
                }
                if let Some(k) = inner.dot {
                    dot = Some(one_dot(dot, base + k)?);
                }
                asked |= inner.quick;
                at = next;
            }
            _ => {
                let stop = cs[at..]
                    .iter()
                    .position(|c| *c == '[' || *c == '{')
                    .map_or(cs.len(), |p| at + p);
                let name: String = cs[at..stop].iter().collect();
                let name = name.trim();
                let first = cs[at];
                // The longest run up to the next bracket first, then a single
                // character (`pgfmanual-en-tikz-arrows.tex:1420-1429`). That is
                // what makes `>.` and `.>>>` readable: neither run is a name,
                // and the letter the parser peels off is the barb or the dot.
                let (kind, used, next) = match kind_of(name) {
                    Some(kind) => (kind, name.chars().count(), stop),
                    None => match single(first) {
                        Some(kind) => (kind, 1, at + 1),
                        // A dot is not an arrow: it says where the line stops,
                        // and options written after it have no effect
                        // (`pgfmanual-en-tikz-arrows.tex:1569`).
                        None if first == '.' => {
                            dot = Some(one_dot(dot, out.len())?);
                            let mut peek = at + 1;
                            while peek < cs.len() && cs[peek].is_whitespace() {
                                peek += 1;
                            }
                            at = if peek < cs.len() && cs[peek] == '[' {
                                bracket(cs, peek)?.1
                            } else {
                                at + 1
                            };
                            continue;
                        }
                        None => {
                            let help = if name.ends_with('.') {
                                ": a `.` immediately after a name is treated as part of the name; separate it (`Stealth[] . Stealth[]`)"
                            } else {
                                "; see `docs/HELIXLANG.md` §2.3 (arrow styles) for the known names"
                            };
                            return Err(format!(
                                "Unknown arrow style name `{name}`{help}"
                            ));
                        }
                    },
                };
                let mut tip = apply(defaults(kind, f), all, f);
                // `<` at the end of a line is the barb turned round — TikZ's
                // start-side letter, which this one tip serves with its frame.
                if tail && used == 1 && first == '<' {
                    tip.reversed = !tip.reversed;
                }
                at = next;
                // Options that follow the name belong to this tip only.
                let mut peek = at;
                while peek < cs.len() && cs[peek].is_whitespace() {
                    peek += 1;
                }
                if peek < cs.len() && cs[peek] == '[' {
                    let (body, next) = bracket(cs, peek)?;
                    let opts = options(&body)?;
                    if opts.mode == Some(TipMode::Quick) {
                        asked = true;
                    }
                    tip = apply(tip, opts, f);
                    at = next;
                }
                push(&mut out, tip)?;
            }
        }
    }
    // One tip asking to be put on the curve decides for its whole side: TikZ
    // reads a `quick` beside a `flex` as `flex` too, because the shortening
    // of the two cannot be mixed (`pgfmanual-en-tikz-arrows.tex:1453-1460`).
    if out.iter().any(|t| t.mode.on_the_curve()) {
        asked = false;
        for t in &mut out {
            if t.mode == TipMode::Quick {
                t.mode = TipMode::Flex(1.0);
            }
        }
    }
    Ok(Side {
        tips: out,
        dot,
        quick: asked,
    })
}

/// A side carries at most one `.`: two would name two ends for one line.
fn one_dot(seen: Option<usize>, at: usize) -> Result<usize, String> {
    match seen {
        Some(_) => {
            Err("Write only one `.` per end: a line stops at only one tip".into())
        }
        None => Ok(at),
    }
}

fn push(out: &mut Vec<Tip>, tip: Tip) -> Result<(), String> {
    if out.len() == MAX_TIPS {
        return Err(format!("An end can stack at most {MAX_TIPS} arrows"));
    }
    out.push(tip);
    Ok(())
}

/// The text between `[` and its `]`, and where reading resumes.
fn bracket(cs: &[char], at: usize) -> Result<(Vec<char>, usize), String> {
    let mut depth = 0;
    for i in at..cs.len() {
        match cs[i] {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Ok((cs[at + 1..i].to_vec(), i + 1));
                }
            }
            _ => {}
        }
    }
    Err("A `[` in an arrow style has no closing `]`".into())
}

/// The text between `{` and its `}`, and where reading resumes.
fn brace(cs: &[char], at: usize) -> Result<(Vec<char>, usize), String> {
    let mut depth = 0;
    for i in at..cs.len() {
        match cs[i] {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Ok((cs[at + 1..i].to_vec(), i + 1));
                }
            }
            _ => {}
        }
    }
    Err("A `{` in an arrow style has no closing `}`".into())
}

/// The tip a name selects, if it is a name.
///
/// TikZ's rule (`pgfmanual-en-tikz-arrows.tex:1420-1429`) is the longest run up
/// to the next bracket first, then a single character; the table here is that
/// same rule with a shorter list. Case is part of the name: `to` is the old
/// barb of the basic layer, while `To` is `arrows.meta`'s shorthand for the
/// modern `\rightarrow` (`pgflibraryarrows.meta.code.tex:1598`, and the manual
/// says so on page 217). Names the library defines but this language draws no
/// shape for are not listed at all, so writing one reports it rather than
/// drawing something else under that name.
fn kind_of(name: &str) -> Option<TipKind> {
    let name = name.trim();
    Some(match name {
        ">" | "to" => TipKind::To,
        "To" | "Computer Modern Rightarrow" | "computer modern rightarrow" => {
            TipKind::CmRight
        }
        "Stealth" | "stealth" => TipKind::Stealth,
        "Latex" | "latex" => TipKind::Latex,
        "Triangle" | "triangle" => TipKind::Triangle,
        "Kite" => TipKind::Kite,
        "|" | "Bar" | "bar" => TipKind::Bar,
        "o" | "Circle" => TipKind::Circle,
        "Bracket" => TipKind::Bracket,
        "Hooks" | "Hook" => TipKind::Hook,
        "_" => TipKind::Space,
        "Implies" => TipKind::Implies,
        "Classical TikZ Rightarrow" | "classical tikz rightarrow" => {
            TipKind::ClassicalRight
        }
        "Butt Cap" | "butt cap" => TipKind::ButtCap,
        "Round Cap" | "round cap" => TipKind::RoundCap,
        "Triangle Cap" | "triangle cap" => TipKind::TriangleCap,
        "Fast Round" | "fast round" => TipKind::FastRound,
        "Fast Triangle" | "fast triangle" => TipKind::FastTriangle,
        _ => return None,
    })
}

/// The single-character shorthands, minus the ones that are ordinary names.
///
/// `<` is the barb seen from the other side: a tip's frame already points out
/// of the path, so the same `to` that comes to a point at the end of a line
/// leaves the start of one pointing the other way
/// (`pgfmanual-en-tikz-arrows.tex:103-109`).
fn single(c: char) -> Option<TipKind> {
    match c {
        '>' | '<' => Some(TipKind::To),
        '|' => Some(TipKind::Bar),
        'o' => Some(TipKind::Circle),
        '_' => Some(TipKind::Space),
        _ => None,
    }
}

/// What the table in [`defaults`] was fitted at, as a factor: a TikZ point
/// counted as `4/3` pixels, which is what a 96 dpi screen makes of it. The
/// paper here is 152.4 dpi, so those dimensions are 1.5875 short of `PT` and
/// are multiplied by this on the way into a [`Tip`].
const FROM_96: f32 = PT / (4.0 / 3.0);

/// The gap between two tips written at one end (`>>`), in pixels: 1.173 at the
/// table's 96 dpi plus three tenths of the path's width. Caps sit edge to edge
/// and take none.
const SEP: f32 = 1.173 * FROM_96;

/// A fresh tip of this kind, with TikZ's default sizes.
///
/// Every one of them is now a declaration in the library read as it stands
/// (`Stealth` is `3pt 4.5`, a length of `3pt` plus 4.5 line widths); none is
/// fitted to the manual's picture any more. The numbers in the table below are
/// what those dimensions came to when a point was counted as `4/3` pixels, the
/// reading a 96 dpi screen gives — the paper here is 152.4 dpi, so each one is
/// stretched by [`FROM_96`] on the way into a [`Tip`]. The two heads built by
/// `stroked` take `PT` itself and are not stretched again.
fn defaults(kind: TipKind, f: Frame) -> Tip {
    // `Implies` is the one tip with no size of its own: TikZ builds it out of
    // the two widths of the stroke under it, so it is made here before the
    // tables below — which are "a dimension plus line-width factors" — can
    // speak about it.
    if kind == TipKind::Implies {
        return implies(f);
    }
    // The old barb is the one tip drawn from a `pt` constant of its own rather
    // than from a length and a `width'`, so it too is made before the tables.
    if kind == TipKind::To {
        return barb(f);
    }
    // `Triangle` is spelled as an angle and a length rather than as a length
    // and a `width'`, so its two numbers come out of that construction.
    if kind == TipKind::Triangle {
        return triangle(f);
    }
    // The two heads from the manual's arrow library are stroked curves sized by
    // their own pen, not outlines sized by a table.
    if kind.painted_length() {
        return stroked(kind, f);
    }
    let w = f.width;
    let (dim, lwf) = match kind {
        TipKind::To => (0.0, 0.0),
        TipKind::Stealth => (4.0, 4.5),
        TipKind::Latex => (4.0, 4.5),
        // Made by `triangle` above, from an `angle` and a length.
        TipKind::Triangle => (0.0, 0.0),
        TipKind::Kite => (4.8, 5.4),
        TipKind::Bar => (0.0, 0.0),
        // `length = +2.39365pt +3.191538` (`libraries/pgflibraryarrows.meta.code.tex:1219`):
        // the dimension is `2.39365pt`, which at this table's 96 dpi is the same
        // 3.1915 the line-width factor beside it names, so the tip grows by one
        // diameter per line width.
        TipKind::Circle => (3.191533, 3.191538),
        TipKind::Bracket => (1.0, 1.0),
        // The library writes `length = +0.75pt 1.25` and then takes half a line
        // width off it in the setup code, so what reaches back from the front
        // is `0.75pt + 0.75` of a line width
        // (`libraries/pgflibraryarrows.meta.code.tex:224`、`:249`).
        TipKind::Hook => (1.0, 0.75),
        TipKind::Space => (0.0, 0.0),
        // Sized by `implies` above, from the stroke rather than from a table.
        TipKind::Implies => (0.0, 0.0),
        // Sized by `stroked` above.
        TipKind::ClassicalRight | TipKind::CmRight => (0.0, 0.0),
        // Caps are the line's own width: their body is half of it
        // (`defaults = {length = +0pt .5}`), and a fast one is that again,
        // because its inset is another half (`pgflibraryarrows.meta.code.tex:1335`、
        // `:1453`).
        TipKind::ButtCap | TipKind::RoundCap | TipKind::TriangleCap => (0.0, 0.5),
        TipKind::FastRound | TipKind::FastTriangle => (0.0, 1.0),
    };
    let length = dim * FROM_96 + lwf * w;
    // The width is a length of its own. TikZ writes it either as a dimension
    // plus line-width factors (`width = +3pt 4`) or as a multiple of the
    // length (`width' = +0pt .75`, `:59-62`); the fraction kept here is the
    // second of those two — the number a later `length=` multiplies.
    let (wdim, lf, wlwf) = match kind {
        TipKind::To => (0.0, 0.0, 0.0),
        TipKind::Stealth => (0.0, 0.75, 0.0),
        TipKind::Latex => (0.0, 0.75, 0.0),
        TipKind::Triangle => (0.0, 0.0, 0.0),
        TipKind::Kite => (0.0, 0.5, 0.0),
        // `Bar` and `Bracket` are the two lengths of one `Tee Barb`, and the
        // library hands both the same `width = +3pt 4`
        // (`libraries/pgflibraryarrows.meta.code.tex:443`、`:1596-1597`).
        TipKind::Bar => (4.0, 0.0, 4.0),
        // `width' = +0pt 1` (`libraries/pgflibraryarrows.meta.code.tex:1220`): the
        // disc is as tall as it is long.
        TipKind::Circle => (0.0, 1.0, 0.0),
        TipKind::Bracket => (4.0, 0.0, 4.0),
        // `Hooks` is written as `width' = +0pt 4 -1`: four times the length it
        // was declared with, less a line width — and the setup code takes
        // another one off, which leaves exactly `4 · length`
        // (`libraries/pgflibraryarrows.meta.code.tex:225`、`:249-250`).
        TipKind::Hook => (0.0, 4.0, 0.0),
        TipKind::Space => (0.0, 0.0, 0.0),
        // Sized by `implies` above.
        TipKind::Implies => (0.0, 0.0, 0.0),
        // Sized by `stroked` above.
        TipKind::ClassicalRight | TipKind::CmRight => (0.0, 0.0, 0.0),
        // As thick as the line, and no wider.
        TipKind::ButtCap
        | TipKind::RoundCap
        | TipKind::TriangleCap
        | TipKind::FastRound
        | TipKind::FastTriangle => (0.0, 0.0, 1.0),
    };
    let width = wdim * FROM_96 + lf * length + wlwf * w;
    // The fraction, kept as the tip's own `width'`: zero where the width is
    // written out, so a later `length=` leaves those alone.
    let width_of = lf;
    let inset = match kind {
        TipKind::Stealth => 0.325 * length,
        TipKind::Kite => 0.25 * length,
        // `Bracket` is the `Tee Barb` whose inset is its whole length: the bar
        // stands on the path's end and the two arms reach back from it
        // (`inset' = +0pt +1`, `libraries/pgflibraryarrows.meta.code.tex:1597`).
        TipKind::Bracket => length,
        // The fast caps are set forward by half a line width, which is what
        // scoops their back out (`inset = +0pt .5`).
        TipKind::FastRound | TipKind::FastTriangle => 0.5 * w,
        _ => 0.0,
    };
    let line = match kind {
        // A closed tip is filled and not stroked: stroking it as well is what
        // TikZ does, and it would make the default head a little fatter than
        // the triangle this language drew before tips existed.
        TipKind::Bar | TipKind::Bracket | TipKind::Hook => w,
        _ => 0.0,
    };
    // Caps sit edge to edge: their bodies are exactly the line's width, so a
    // stack of them reads as one end. Every other tip keeps the padding TikZ
    // gives it, which is where the gap in `>>` comes from.
    let sep = if kind.is_cap() { 0.0 } else { SEP + 0.3 * w };
    Tip {
        kind,
        length,
        tipend: 0.0,
        width,
        width_of,
        inset,
        line,
        ink: None,
        fill: TipFill::Ink,
        cap_round: false,
        join_round: false,
        reversed: false,
        harpoon: false,
        swap: false,
        slant: 0.0,
        arc: 180.0,
        sep,
        mode: TipMode::Quick,
    }
}

/// The old barb, `to`: the tip `->` has always meant.
///
/// It is not a filled shape and not a table of line widths either. TikZ's
/// declaration draws it as two cubics that start at the back's two corners and
/// meet at the point, stroked with a pen of its own, with round caps and a
/// round join (`basiclayer/pgfcorearrows.code.tex:1143-1169`). Every number in
/// that drawing is a multiple of `t = 0.28pt + 0.3w`, and its two extends add
/// up to `1.05pt + 1.925w` — which is `3.75t` from the point to the back plus
/// the pen at either end, what [`Tip::length`] keeps here.
///
/// The ink lands on the path's end rather than behind it: the round join
/// reaches half a pen past the point (that is [`Tip::lead`]), and the point
/// therefore sits half a pen back. The line stops `0.75t` behind the point,
/// where the declaration's own frame starts; [`Tip::shorten`] answers the whole
/// stretch from the path's end, `0.21pt + 0.625w`.
fn barb(f: Frame) -> Tip {
    let w = f.width.max(0.0);
    let pen = 0.8 * w;
    // The one number the whole drawing is a multiple of: a fifth of a point
    // plus three tenths of the line's width (the library's `\pgfutil@tempdima`).
    let t = 0.28 * PT + 0.3 * w;
    Tip {
        kind: TipKind::To,
        // `3.75t` behind the point, plus the pen of the round caps at either
        // end, is the `1.05pt + 1.925w` the two extends add up to.
        length: 3.75 * t,
        tipend: 0.0,
        // Eight `t` across, which is the `4t` either side the declaration
        // draws to; half a pen of ink goes outside that.
        width: 8.0 * t,
        // The old declaration knows no `width'`: a written `length=` leaves
        // the width where it is.
        width_of: 0.0,
        inset: 0.0,
        line: pen,
        ink: None,
        fill: TipFill::Ink,
        cap_round: true,
        join_round: true,
        reversed: false,
        harpoon: false,
        swap: false,
        slant: 0.0,
        arc: 180.0,
        sep: SEP + 0.3 * w,
        mode: TipMode::Quick,
    }
}

/// `Triangle`: `arrows.meta`'s `Stealth[inset=0, angle=60:2.7pt 3.6]`
/// (`libraries/pgflibraryarrows.meta.code.tex:1593`).
///
/// The `angle` key takes a full angle and a length, halves the angle and walks
/// that far along the polar line, so the walk's two coordinates are the
/// length and half the width (`basiclayer/pgfcorearrows.code.tex:568-577`).
/// At `60` the walk is `2.7pt + 3.6w`, and the head comes out `√3/2` of it
/// deep and all of it wide — a triangle whose two flanks meet at 60°:
/// 8.05 by 9.29 at line width 1, where a `Stealth` is 10.83 by 8.12.
///
/// The walk assigns the width itself, and TikZ runs it after every `width'`,
/// so nothing ties the width to the length: a written `length=` leaves it.
fn triangle(f: Frame) -> Tip {
    let w = f.width.max(0.0);
    let d = 2.7 * PT + 3.6 * w;
    Tip {
        kind: TipKind::Triangle,
        length: 0.866_025_4 * d,
        tipend: 0.0,
        width: d,
        width_of: 0.0,
        inset: 0.0,
        line: 0.0,
        ink: None,
        fill: TipFill::Ink,
        cap_round: false,
        join_round: false,
        reversed: false,
        harpoon: false,
        swap: false,
        slant: 0.0,
        arc: 180.0,
        sep: SEP + 0.3 * w,
        mode: TipMode::Quick,
    }
}

/// The `Implies` head, made out of the stroke it sits on.
///
/// TikZ gives this tip no size of its own. Every length in its drawing is a
/// multiple of `a = .25·outer + .25·inner`, the two widths of the doubled
/// stroke under it (`pgflibraryarrows.meta.code.tex:764-766`), and its own pen
/// is `b = .5·outer − .5·inner` — which under a doubled line is the line's
/// width, since the outer pass is `2·width + core` and the inner one `core`.
/// A line that is not doubled has no inner pass, so `a` falls to a quarter of
/// the width; that is why the manual says the tip only makes sense on a
/// doubled line (`pgfmanual-en-tikz-arrows.tex:2155-2158`).
///
/// The frame here has its origin at the path's end, and the shape straddles
/// it: the back of the two limbs is `1.34a` behind the end and the point
/// `2.06a` beyond it. So `length` — what stacking measures — is the part
/// behind the origin, and the writer needs no offset for the rest.
fn implies(f: Frame) -> Tip {
    let inner = (f.total - 2.0 * f.width).max(0.0);
    let a = 0.25 * (f.total + inner);
    // PGF also keeps `b = .5·(outer − inner)` and records the tip end at
    // `2.06a + .5b` (`:764-769`). The printed rows on page 178 measure the
    // line stopping exactly that far before the written endpoint; the head's
    // own point then sits `.5b` short of it.
    let b = 0.5 * (f.total - inner);
    Tip {
        kind: TipKind::Implies,
        length: 1.34 * a,
        tipend: 2.06 * a + 0.5 * b,
        width: 5.3 * a,
        // Its widths come from the doubled stroke under it, not from its
        // length, so a written `length=` does not move them.
        width_of: 0.0,
        inset: 0.0,
        // The stroke is the limb's own thickness, one line width.
        line: f.width.max(0.0),
        ink: None,
        fill: TipFill::Ink,
        cap_round: true,
        join_round: true,
        reversed: false,
        harpoon: false,
        swap: false,
        slant: 0.0,
        arc: 180.0,
        sep: SEP + 0.3 * f.width.max(0.0),
        mode: TipMode::Quick,
    }
}

/// The two heads the arrow library draws as a single stroked curve.
///
/// Neither is filled: both are one open path drawn with a pen of their own, so
/// their ink is the pen's width around the curve. The library prints every
/// number these need — `length` as a dimension plus a multiple of the path's
/// width, `width'` as a multiple of that length, and `line width` as a factor
/// of the path's width (`pgflibraryarrows.meta.code.tex:529-536`、
/// `:663-671`) — and both default to a round cap and a round join, which is
/// what `round` in their defaults asks for.
///
/// `length` here counts the whole painted length, the pen's half width at both
/// ends included, while a [`Tip`] keeps what reaches back from the drawn point;
/// the constructor takes the pen off and [`apply`] puts it back.
fn stroked(kind: TipKind, f: Frame) -> Tip {
    let w = f.width.max(0.0);
    let (dim, lwf, ratio, pen) = match kind {
        TipKind::ClassicalRight => (1.05 * PT, 1.925, 1.9237, 0.8 * w),
        _ => (1.6 * PT, 2.2, 2.096_774, w),
    };
    let painted = dim + lwf * w;
    Tip {
        kind,
        length: (painted - pen).max(0.0),
        tipend: 0.0,
        width: ratio * painted,
        // `width'` in their defaults is this multiple of the painted length
        // (`pgflibraryarrows.meta.code.tex:532`、`:667`).
        width_of: ratio,
        inset: 0.0,
        line: pen,
        ink: None,
        fill: TipFill::Ink,
        cap_round: true,
        join_round: true,
        reversed: false,
        harpoon: false,
        swap: false,
        slant: 0.0,
        arc: 180.0,
        sep: SEP + 0.3 * w,
        mode: TipMode::Quick,
    }
}

fn merge(mut a: Opts, b: Opts) -> Opts {
    a.length = b.length.or(a.length);
    a.width = b.width.or(a.width);
    a.width_of = b.width_of.or(a.width_of);
    a.inset = b.inset.or(a.inset);
    a.inset_of = b.inset_of.or(a.inset_of);
    a.angle = b.angle.or(a.angle);
    a.angle_of = b.angle_of.or(a.angle_of);
    a.line = b.line.or(a.line);
    a.sep = b.sep.or(a.sep);
    a.fill = b.fill.or(a.fill);
    a.ink = b.ink.or(a.ink);
    a.scale_l = b.scale_l.or(a.scale_l);
    a.scale_w = b.scale_w.or(a.scale_w);
    a.slant = b.slant.or(a.slant);
    a.arc = b.arc.or(a.arc);
    a.reversed ^= b.reversed;
    a.harpoon |= b.harpoon;
    a.swap |= b.swap;
    a.cap = b.cap.or(a.cap);
    a.join = b.join.or(a.join);
    a.mode = b.mode.or(a.mode);
    a
}

/// Applies one `[…]` list to a tip.
fn apply(mut tip: Tip, o: Opts, f: Frame) -> Tip {
    // The two stroked heads count their pen twice: `length` is the whole
    // painted length and `width'` a multiple of it, while a tip keeps what is
    // drawn behind the point. The arithmetic below is done in the painted
    // units and converted back on the way out.
    let pen = if tip.kind.painted_length() {
        tip.pen(f.width).max(0.0)
    } else {
        0.0
    };
    let mut length = tip.length + pen;
    let mut width = tip.width;
    // `width'` is a late option in TikZ: a length written later moves the width
    // with it unless the width was named itself (`pgfmanual-en-tikz-arrows.tex:450-458`).
    let mut wide = false;
    if let Some(s) = o.length {
        length = s.at(f);
    }
    if let Some((deg, s)) = o.angle {
        // Half the angle is the one the polar walk takes: its cosine lands on
        // the axis as the length and twice its sine spans the width
        // (`basiclayer/pgfcorearrows.code.tex:568-577`).
        let d = s.at(f);
        let half = deg.to_radians() / 2.0;
        length = half.cos() * d;
        width = 2.0 * half.sin() * d;
        wide = true;
    }
    if let Some(deg) = o.angle_of {
        width = 2.0 * (deg.to_radians() / 2.0).tan() * length;
        wide = true;
    }
    if let Some(s) = o.width {
        width = s.at(f);
        wide = true;
    }
    if let Some(s) = o.width_of {
        width = s.at(f, length);
        wide = true;
    }
    if !wide && tip.width_of > 0.0 {
        // `width'` is a multiple of the length (`Stealth`'s is `+0pt .75`,
        // `pgflibraryarrows.meta.code.tex:59-62`), so a `length=` written in
        // this list moves the width with it unless a width was written too.
        // The length here counts the pen of a stroked head, which is what its
        // `width'` multiplies as well.
        width = tip.width_of * length;
    }
    // A `Stealth`'s default inset is a fraction of the length (`inset'` is
    // `0 0.325`), and so is a `Bracket`'s (`0 1`: the back of the bar is at
    // the very end of its arms, `libraries/pgflibraryarrows.meta.code.tex:1597`),
    // so a new length moves either unless the inset was named itself. A cap's
    // inset is half a line width, and stays put.
    let mut inset = if matches!(
        tip.kind,
        TipKind::Stealth | TipKind::Kite | TipKind::Bracket
    ) && tip.length > 0.0
    {
        tip.inset * (length / tip.length)
    } else {
        tip.inset
    };
    if let Some(s) = o.inset {
        inset = s.at(f);
    }
    if let Some(s) = o.inset_of {
        inset = s.at(f, length);
    }
    if let Some(s) = o.sep {
        tip.sep = s.at(f);
    }
    let sl = o.scale_l.unwrap_or(1.0);
    let sw = o.scale_w.unwrap_or(1.0);
    // `Implies` has no size of its own; writing `length=` scales the head
    // drawn from the stroke, so the tip end TikZ records scales with it.
    if tip.kind == TipKind::Implies && tip.length > 0.0 {
        tip.tipend *= (length * sl) / tip.length;
    }
    // `scale` moves the painted length, not the pen, so the drawn part loses
    // the pen again after the scaling.
    tip.length = if pen > 0.0 {
        (length * sl - pen).max(0.0)
    } else {
        length * sl
    };
    tip.inset = inset * sl;
    tip.width = width * sw;
    if let Some(line) = o.line {
        tip.line = match line {
            LineWidth::Stroke(size) => size.at(f),
            LineWidth::Length(size) => size.at(f, length),
        };
    }
    if let Some(fill) = o.fill {
        tip.fill = fill;
    }
    if let Some(ink) = o.ink {
        tip.ink = ink;
    }
    if o.reversed {
        tip.reversed = !tip.reversed;
    }
    if let Some(round) = o.cap {
        tip.cap_round = round;
    }
    if let Some(round) = o.join {
        tip.join_round = round;
    }
    tip.harpoon |= o.harpoon;
    tip.swap |= o.swap;
    if let Some(s) = o.slant {
        tip.slant = s;
    }
    if let Some(a) = o.arc {
        tip.arc = a;
    }
    if let Some(mode) = o.mode {
        tip.mode = mode;
    }
    tip
}

/// Reads `key=value, key, colour, …`.
fn options(cs: &[char]) -> Result<Opts, String> {
    let mut o = Opts::default();
    for raw in split_commas(cs) {
        let text: String = raw.iter().collect();
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        let (key, value) = match text.split_once('=') {
            Some((k, v)) => (k.trim(), Some(v.trim())),
            None => (text, None),
        };
        if value.is_some()
            && matches!(
                key,
                "open"
                    | "reversed"
                    | "harpoon"
                    | "left"
                    | "right"
                    | "swap"
                    | "round"
                    | "sharp"
                    | "quick"
                    | "bend"
            )
        {
            return Err(format!(
                "`{key}` in an arrow style is a bare flag and takes no value"
            ));
        }
        let nums = |v: Option<&str>| -> Result<Vec<f32>, String> {
            let v = v.unwrap_or("");
            let mut out = Vec::new();
            for word in v.split_whitespace() {
                match word.parse::<f32>() {
                    Ok(n) => out.push(n),
                    Err(_) => {
                        return Err(format!("`{word}` in `{key}={v}` is not a number"));
                    }
                }
            }
            Ok(out)
        };
        let size = |v: Option<&str>| -> Result<Size, String> {
            let n = nums(v)?;
            Ok(Size {
                dim: n.first().copied().unwrap_or(0.0),
                lwf: n.get(1).copied().unwrap_or(0.0),
                outer: n.get(2).copied().unwrap_or(0.0),
            })
        };
        let of = |v: Option<&str>| -> Result<OfLength, String> {
            let n = nums(v)?;
            Ok(OfLength {
                dim: n.first().copied().unwrap_or(0.0),
                lf: n.get(1).copied().unwrap_or(0.0),
                lwf: n.get(2).copied().unwrap_or(0.0),
            })
        };
        match key {
            "length" => o.length = Some(size(value)?),
            "width" => o.width = Some(size(value)?),
            "width'" => o.width_of = Some(of(value)?),
            "inset" => o.inset = Some(size(value)?),
            "inset'" => o.inset_of = Some(of(value)?),
            "line width" => o.line = Some(LineWidth::Stroke(size(value)?)),
            "line width'" => o.line = Some(LineWidth::Length(of(value)?)),
            "sep" => o.sep = Some(size(value)?),
            "angle" => {
                let Some((deg, rest)) = value.and_then(|v| v.split_once(':')) else {
                    return Err("`angle=` must be written `angle:length`".into());
                };
                let deg: f32 = deg
                    .trim()
                    .parse()
                    .map_err(|_| format!("`{deg}` in `angle={deg}` is not an angle"))?;
                o.angle = Some((deg, size(Some(rest))?));
            }
            "angle'" => {
                let deg: f32 = value
                    .unwrap_or("")
                    .trim()
                    .parse()
                    .map_err(|_| "`angle'=` requires an angle".to_string())?;
                o.angle_of = Some(deg);
            }
            "scale" => {
                let v = nums(value)?;
                let s = v.first().copied().unwrap_or(1.0);
                o.scale_l = Some(s);
                o.scale_w = Some(s);
            }
            "scale length" => {
                o.scale_l = Some(nums(value)?.first().copied().unwrap_or(1.0))
            }
            "scale width" => {
                o.scale_w = Some(nums(value)?.first().copied().unwrap_or(1.0))
            }
            "slant" => o.slant = Some(nums(value)?.first().copied().unwrap_or(0.0)),
            "arc" => o.arc = Some(nums(value)?.first().copied().unwrap_or(180.0)),
            "fill" => {
                o.fill = Some(match value {
                    Some("none") => TipFill::Open,
                    // The one colour that is not in the palette: it stands for
                    // whatever this path is filled with.
                    Some("pgffillcolor") => TipFill::Path,
                    Some(name) => TipFill::Colour(colour(name)?),
                    None => TipFill::Ink,
                })
            }
            "color" => {
                let Some(name) = value else {
                    return Err("`color=` in an arrow style requires a color".into());
                };
                o.ink = Some(Some(colour(name)?));
            }
            "opacity" => {
                return Err(
                    "Arrow tips do not take `opacity` themselves: the statement's `opacity=` already applies to them".into()
                );
            }
            "open" => o.fill = Some(TipFill::Open),
            "reversed" => o.reversed = !o.reversed,
            "harpoon" | "left" => o.harpoon = true,
            "right" => {
                o.harpoon = true;
                o.swap = true;
            }
            "swap" => o.swap = true,
            "round" => {
                o.cap = Some(true);
                o.join = Some(true);
            }
            "sharp" => {
                o.cap = Some(false);
                o.join = Some(false);
            }
            "line cap" => {
                o.cap = Some(match value {
                    Some("butt") => false,
                    Some("round") => true,
                    _ => return Err("`line cap=` requires `butt` or `round`".into()),
                });
            }
            "line join" => {
                o.join = Some(match value {
                    Some("miter") => false,
                    Some("round") => true,
                    _ => return Err("`line join=` requires `miter` or `round`".into()),
                });
            }
            "quick" => o.mode = Some(TipMode::Quick),
            "bend" => o.mode = Some(TipMode::Bend),
            "flex" => o.mode = Some(TipMode::Flex(factor(value)?)),
            "flex'" => o.mode = Some(TipMode::FlexPrime(factor(value)?)),
            other => match colour(other) {
                Ok(c) => {
                    o.ink = Some(Some(c));
                    o.fill = Some(TipFill::Colour(c));
                }
                Err(_) => {
                    return Err(format!("Unknown name `{other}` in an arrow style"));
                }
            },
        }
    }
    Ok(o)
}

/// The rigidity of `flex` / `flex'`: `0` stands the tip on the tangent, `1` on
/// the chord to its own back end, and a value between the two turns it part of
/// the way (`pgfmanual-en-tikz-arrows.tex:1186-1198`).
fn factor(value: Option<&str>) -> Result<f32, String> {
    match value.map(str::trim) {
        None => Ok(1.0),
        Some(v) => v
            .parse()
            .map_err(|_| format!("The `flex` factor `{v}` is not a number")),
    }
}

fn colour(name: &str) -> Result<Rgba, String> {
    if let Some(hex) = name.strip_prefix('#')
        && let Some(c) = crate::parse::parse_hex(hex)
    {
        return Ok(c);
    }
    palette::get(name).ok_or_else(|| format!("No color named `{name}`"))
}

fn split_commas(cs: &[char]) -> Vec<Vec<char>> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    let mut depth = 0;
    for c in cs {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(*c);
    }
    out.push(cur);
    out
}

/// One command of a tip's outline, in the tip's own frame.
///
/// The frame has its origin at the tip, the line running along `−x` behind it
/// and `+y` across to its left. The writer only places it; the shape is here.
#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    /// Start a new piece.
    Move(crate::ir::P),
    /// Straight on.
    Line(crate::ir::P),
    /// Cubic Bézier.
    Curve(crate::ir::P, crate::ir::P, crate::ir::P),
    /// Back to where the piece started.
    Close,
}

/// The strip a cap reaches behind its own body, to cover the stroke's own cap.
///
/// TikZ's drawing code for the three plain caps starts three quarters of a line
/// width behind the body (`\pgfpathmoveto{-0.75\pgflinewidth}`, in
/// `pgflibraryarrows.meta.code.tex:1308`、`:1348`、`:1399`); the fast two have no
/// tail, because their back is scooped rather than covered.
fn tail(t: &Tip) -> f32 {
    match t.kind {
        TipKind::ButtCap | TipKind::RoundCap | TipKind::TriangleCap => {
            0.75 * t.width.max(0.0)
        }
        _ => 0.0,
    }
}

/// How far behind the path's end one tip reaches: the ink in front of its
/// point, its own length, and the tail a cap adds. This is what the next tip in
/// a stack is placed against, and what a line threaded through it gives up.
pub(crate) fn footprint(t: &Tip, width: f32) -> f32 {
    t.lead(width) + t.length + tail(t)
}

/// The five caps, in the tip's own frame.
///
/// A cap's body runs back from the path's end and is one line width thick; the
/// three plain ones add a tail that covers the stroke's cap. The two fast ones
/// are a body set forward by `inset` with the back between its two ends scooped
/// out, which is what lets one nest behind the last
/// (`pgflibraryarrows.meta.code.tex:1346-1355`、`:1466-1488`).
fn cap(t: &Tip) -> Vec<Cmd> {
    use crate::ir::P;
    let l = t.length.max(0.0);
    let h = (t.width * 0.5).max(0.0);
    let back = -l - tail(t);
    let mut cmds = Vec::new();
    match t.kind {
        TipKind::ButtCap => {
            cmds.push(Cmd::Move(P::new(back, h)));
            cmds.push(Cmd::Line(P::new(0.0, h)));
            cmds.push(Cmd::Line(P::new(0.0, -h)));
            cmds.push(Cmd::Line(P::new(back, -h)));
            cmds.push(Cmd::Close);
        }
        TipKind::RoundCap => {
            // A half ellipse of semiaxes `l` and `h` on the end of the tail.
            let k = 0.552_284_8;
            cmds.push(Cmd::Move(P::new(back, h)));
            cmds.push(Cmd::Line(P::new(-l, h)));
            cmds.push(Cmd::Curve(
                P::new(-l + k * l, h),
                P::new(0.0, k * h),
                P::new(0.0, 0.0),
            ));
            cmds.push(Cmd::Curve(
                P::new(0.0, -k * h),
                P::new(-l + k * l, -h),
                P::new(-l, -h),
            ));
            cmds.push(Cmd::Line(P::new(back, -h)));
            cmds.push(Cmd::Close);
        }
        TipKind::TriangleCap => {
            cmds.push(Cmd::Move(P::new(back, h)));
            cmds.push(Cmd::Line(P::new(-l, h)));
            cmds.push(Cmd::Line(P::new(0.0, 0.0)));
            cmds.push(Cmd::Line(P::new(-l, -h)));
            cmds.push(Cmd::Line(P::new(back, -h)));
            cmds.push(Cmd::Close);
        }
        TipKind::FastRound => {
            // The body's round part is `l - inset` long; behind it, the back is
            // scooped by a half ellipse of the same radii.
            let k = 0.552_284_8;
            let ins = t.inset.clamp(0.0, l);
            let m = l - ins;
            cmds.push(Cmd::Move(P::new(-l, h)));
            cmds.push(Cmd::Line(P::new(-m, h)));
            cmds.push(Cmd::Curve(
                P::new(-m + k * m, h),
                P::new(0.0, k * h),
                P::new(0.0, 0.0),
            ));
            cmds.push(Cmd::Curve(
                P::new(0.0, -k * h),
                P::new(-m + k * m, -h),
                P::new(-m, -h),
            ));
            cmds.push(Cmd::Line(P::new(-l, -h)));
            cmds.push(Cmd::Curve(
                P::new(k * m - l, -h),
                P::new(-ins, -k * h),
                P::new(-ins, 0.0),
            ));
            cmds.push(Cmd::Curve(
                P::new(-ins, k * h),
                P::new(k * m - l, h),
                P::new(-l, h),
            ));
            cmds.push(Cmd::Close);
        }
        TipKind::FastTriangle => {
            let ins = t.inset.clamp(0.0, l);
            cmds.push(Cmd::Move(P::new(-l, h)));
            cmds.push(Cmd::Line(P::new(-l + ins, h)));
            cmds.push(Cmd::Line(P::new(0.0, 0.0)));
            cmds.push(Cmd::Line(P::new(-l + ins, -h)));
            cmds.push(Cmd::Line(P::new(-l, -h)));
            cmds.push(Cmd::Line(P::new(-ins, 0.0)));
            cmds.push(Cmd::Close);
        }
        _ => {}
    }
    cmds
}

/// The two stroked heads, in the tip's own frame.
///
/// Both are one open path: two cubics that start at the back's two ends and
/// meet at the point. The library writes them in a frame whose origin is the
/// back of the old one and the point of the newer one, so the coordinates here
/// are its own moved to the drawn point and mirrored — a [`Tip`] keeps `-x`
/// behind the tip (`pgflibraryarrows.meta.code.tex:588-600`、`:709-722`).
///
/// The pen is off the height: a stroked curve's ink is half a pen above and
/// below it, so the curve itself spans `width - pen`. Every fraction is the
/// library's, written against that inner length and inner width.
fn stroked_arrow(t: &Tip) -> Vec<Cmd> {
    use crate::ir::P;
    let l = t.length.max(0.0);
    let pen = t.line.max(0.0);
    let inner = (t.width - pen).max(0.0);
    let h = 0.5 * inner;
    let mut cmds = Vec::new();
    match t.kind {
        TipKind::ClassicalRight => {
            cmds.push(Cmd::Move(P::new(-l, h)));
            cmds.push(Cmd::Curve(
                P::new(-l + 0.066_666 * l, 0.3125 * inner),
                P::new(-l + 0.8 * l, 0.031_25 * inner),
                P::new(0.0, 0.0),
            ));
            if !t.harpoon {
                cmds.push(Cmd::Curve(
                    P::new(-l + 0.8 * l, -0.031_25 * inner),
                    P::new(-l + 0.066_666 * l, -0.3125 * inner),
                    P::new(-l, -h),
                ));
            }
        }
        _ => {
            cmds.push(Cmd::Move(P::new(-l, h)));
            cmds.push(Cmd::Curve(
                P::new(-0.817_31 * l, 0.2 * inner),
                P::new(-0.410_19 * l, 0.058_333_33 * inner),
                P::new(0.0, 0.0),
            ));
            if !t.harpoon {
                cmds.push(Cmd::Curve(
                    P::new(-0.410_19 * l, -0.058_333_33 * inner),
                    P::new(-0.817_31 * l, -0.2 * inner),
                    P::new(-l, -h),
                ));
            }
        }
    }
    cmds
}

/// One elliptical arc, from `from` to `to` radians, as cubics of at most a
/// quarter turn each.
///
/// The controls are the unit circle's `4/3 · tan(Δ/4)` with the two radii
/// scaling x and y apart, which is the shape the library draws: its arc is a
/// unit circle under `\pgftransformxscale{length}` and
/// `\pgftransformyscale{.25 width}`
/// (`libraries/pgflibraryarrows.meta.code.tex:307-312`).
fn arc_between(cmds: &mut Vec<Cmd>, c: P, rx: f32, ry: f32, from: f32, to: f32) {
    let sweep = to - from;
    if sweep.abs() < 1e-5 {
        return;
    }
    let turns = (sweep.abs() / std::f32::consts::FRAC_PI_2).ceil().max(1.0);
    let step = sweep / turns;
    let mut th = from;
    for _ in 0..turns as usize {
        let next = th + step;
        let k = 4.0 / 3.0 * (step / 4.0).tan();
        let (s0, c0) = (th.sin(), th.cos());
        let (s1, c1) = (next.sin(), next.cos());
        let p0 = P::new(c.x + rx * c0, c.y + ry * s0);
        let p1 = P::new(c.x + rx * c1, c.y + ry * s1);
        cmds.push(Cmd::Curve(
            P::new(p0.x - k * rx * s0, p0.y + k * ry * c0),
            P::new(p1.x + k * rx * s1, p1.y - k * ry * c1),
            p1,
        ));
        th = next;
    }
}

/// The outline of one tip, in its own frame.
pub fn outline(t: &Tip) -> Vec<Cmd> {
    use crate::ir::P;
    let l = t.length.max(0.0);
    let h = (t.width * 0.5).max(0.0);
    let ins = t.inset.clamp(0.0, l);
    let half = t.harpoon;
    let mut cmds = Vec::new();
    match t.kind {
        TipKind::Space => {}
        TipKind::ClassicalRight | TipKind::CmRight => {
            cmds = stroked_arrow(t);
        }
        TipKind::To => {
            // Two cubics from the back's two corners to the point, which is
            // the library's own drawing of this barb
            // (`basiclayer/pgfcorearrows.code.tex:1154-1166`): the back is
            // `3.75t` behind the point and `4t` either side of it, and the two
            // curves meet at the point with a round join. Written here as
            // fractions of the length and the half width so that a written
            // `length=` or `width=` still reshapes the head.
            const BACK: f32 = 0.933_333_3; // 3.5t of 3.75t
            const KNEE: f32 = 0.2; // 0.75t of 3.75t
            cmds.push(Cmd::Move(P::new(-l, h)));
            cmds.push(Cmd::Curve(
                P::new(-BACK * l, 0.625 * h),
                P::new(-KNEE * l, 0.0625 * h),
                P::new(0.0, 0.0),
            ));
            if !half {
                cmds.push(Cmd::Curve(
                    P::new(-KNEE * l, -0.0625 * h),
                    P::new(-BACK * l, -0.625 * h),
                    P::new(-l, -h),
                ));
            }
        }
        TipKind::Bar => {
            cmds.push(Cmd::Move(P::new(0.0, h)));
            cmds.push(Cmd::Line(P::new(0.0, if half { 0.0 } else { -h })));
        }
        TipKind::Bracket => {
            // A `]`: the bar across the path's own end and two flanges
            // reaching back over the line, which is where the line stops. TikZ
            // strokes the three as three pieces (`Tee Barb`, the "complete I"
            // shape, `pgflibraryarrows.meta.code.tex:485-500`), which is the
            // same picture as one path with square corners.
            cmds.push(Cmd::Move(P::new(0.0, h)));
            cmds.push(Cmd::Line(P::new(-l, h)));
            if !half {
                cmds.push(Cmd::Move(P::new(-l, -h)));
                cmds.push(Cmd::Line(P::new(0.0, -h)));
            }
            cmds.push(Cmd::Move(P::new(0.0, h)));
            cmds.push(Cmd::Line(P::new(0.0, if half { 0.0 } else { -h })));
        }
        TipKind::Hook => {
            // Two arcs of one ellipse, radii `length` forwards and a quarter of
            // the width sideways, meeting in a cusp a length behind the front:
            // the library draws a unit circle scaled by `(length, .25 width)`,
            // one arc from `arc − 90°` back to the cusp and the other mirrored
            // below it (`libraries/pgflibraryarrows.meta.code.tex:307-312`).
            let (rx, ry) = (l, (0.25 * t.width).max(0.0));
            let cusp = -std::f32::consts::FRAC_PI_2;
            let a = t.arc.to_radians() + cusp;
            let back = -t.hook_reach();
            let upper = P::new(back, ry);
            cmds.push(Cmd::Move(P::new(
                upper.x + rx * a.cos(),
                upper.y + ry * a.sin(),
            )));
            arc_between(&mut cmds, upper, rx, ry, a, cusp);
            // A harpoon keeps the upper arc and drops the one below it
            // (`libraries/pgflibraryarrows.meta.code.tex:311-314`).
            if !half {
                arc_between(&mut cmds, P::new(back, -ry), rx, ry, -cusp, -a);
            }
        }
        TipKind::Circle => {
            // Four quarter curves. What is drawn is the rim of the ink: the
            // library's ellipse is half a pen inside that rim and stroked back
            // out to it, which is why its radii carry the `-.5\pgfarrowlinewidth`
            // (`libraries/pgflibraryarrows.meta.code.tex:1267-1269`). So the
            // radii here are the outer ones, and `length` is the diameter seen.
            // `half` keeps the upper two and closes the diameter, which is the
            // half disc a harpoon asks for.
            let (rx, ry) = (l * 0.5, h);
            let k = 0.552_284_8;
            let c = P::new(-rx, 0.0);
            cmds.push(Cmd::Move(P::new(0.0, 0.0)));
            cmds.push(Cmd::Curve(
                P::new(0.0, k * ry),
                P::new(c.x + k * rx, ry),
                P::new(c.x, ry),
            ));
            if !half {
                cmds.push(Cmd::Curve(
                    P::new(c.x - k * rx, ry),
                    P::new(-l, k * ry),
                    P::new(-l, 0.0),
                ));
                cmds.push(Cmd::Curve(
                    P::new(-l, -k * ry),
                    P::new(c.x - k * rx, -ry),
                    P::new(c.x, -ry),
                ));
                cmds.push(Cmd::Curve(
                    P::new(c.x + k * rx, -ry),
                    P::new(0.0, -k * ry),
                    P::new(0.0, 0.0),
                ));
            } else {
                cmds.push(Cmd::Line(P::new(-l, 0.0)));
            }
            cmds.push(Cmd::Close);
        }
        TipKind::Latex => {
            // Straight back, two flanks curving into the tip.
            cmds.push(Cmd::Move(P::new(-l, h)));
            cmds.push(Cmd::Curve(
                P::new(-l * 0.55, h * 0.62),
                P::new(-l * 0.3, h * 0.2),
                P::new(0.0, 0.0),
            ));
            if half {
                cmds.push(Cmd::Line(P::new(-l, 0.0)));
            } else {
                cmds.push(Cmd::Curve(
                    P::new(-l * 0.3, -h * 0.2),
                    P::new(-l * 0.55, -h * 0.62),
                    P::new(-l, -h),
                ));
            }
            cmds.push(Cmd::Close);
        }
        TipKind::Implies => {
            // Two cubics meeting at the point, which lies past the path's end.
            // Every coordinate is a multiple of `a`, the unit `implies` sized
            // this tip by, so the drawing is fixed as long as the stroke's two
            // widths are (`pgflibraryarrows.meta.code.tex:770-783`).
            let a = l / 1.34;
            cmds.push(Cmd::Move(P::new(-1.34 * a, 2.65 * a)));
            cmds.push(Cmd::Curve(
                P::new(-0.69 * a, 1.25 * a),
                P::new(1.06 * a, 0.05 * a),
                P::new(2.06 * a, 0.0),
            ));
            cmds.push(Cmd::Curve(
                P::new(1.06 * a, -0.05 * a),
                P::new(-0.69 * a, -1.25 * a),
                P::new(-1.34 * a, -2.65 * a),
            ));
        }
        TipKind::Triangle | TipKind::Kite | TipKind::Stealth => {
            // A triangle is a kite with no inset; a kite carries the width to a
            // point behind the back; a stealth cuts the back inwards.
            let w = match t.kind {
                TipKind::Kite => -l + ins,
                _ => -l,
            };
            cmds.push(Cmd::Move(P::new(0.0, 0.0)));
            cmds.push(Cmd::Line(P::new(w, h)));
            match t.kind {
                TipKind::Kite => cmds.push(Cmd::Line(P::new(-l, 0.0))),
                TipKind::Stealth => cmds.push(Cmd::Line(P::new(-l + ins, 0.0))),
                // A half triangle closes along the middle of the back edge. The
                // full one does not need that point: its back is one segment,
                // and closing back to the apex would leave two points and no
                // area (`Triangle[harpoon]` draws nothing).
                _ if half => cmds.push(Cmd::Line(P::new(-l, 0.0))),
                _ => {}
            }
            if !half {
                cmds.push(Cmd::Line(P::new(w, -h)));
            }
            cmds.push(Cmd::Close);
        }
        TipKind::ButtCap
        | TipKind::RoundCap
        | TipKind::TriangleCap
        | TipKind::FastRound
        | TipKind::FastTriangle => {
            cmds = cap(t);
        }
    }
    let slant = t.slant;
    let turn = |p: crate::ir::P| {
        let (mut x, mut y) = (p.x, p.y);
        if t.swap {
            y = -y;
        }
        if t.reversed {
            x = -x;
        }
        crate::ir::P::new(x + slant * y, y)
    };
    cmds.into_iter()
        .map(|c| match c {
            Cmd::Move(p) => Cmd::Move(turn(p)),
            Cmd::Line(p) => Cmd::Line(turn(p)),
            Cmd::Curve(a, b, p) => Cmd::Curve(turn(a), turn(b), turn(p)),
            Cmd::Close => Cmd::Close,
        })
        .collect()
}

/// Where one tip sits on the drawing.
///
/// A tip has a frame of its own — origin at its point, the line running back
/// along `-x` — and the path says where that frame goes: `at` is the point its
/// front sits on, `dir` points out of the path, and `bend` is the curvature of
/// the path taken *inwards* from there, positive where the path turns towards
/// the tip's own left.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    /// The tip's own origin: the point its outline has its front on.
    pub at: P,
    /// Unit vector pointing out of the path.
    pub dir: (f32, f32),
    /// Curvature of the path inwards from `at`.
    pub bend: f32,
}

/// One command of a tip's outline, placed on the drawing.
///
/// [`Cmd`] says the shape in the tip's own frame; this is that frame put down
/// on the page. Two readers need it: the writer draws these, and the picture's
/// box takes their ink — a tip is a shape of its own, not a thickening of the
/// stroke it hangs on.
#[derive(Clone, Copy, Debug)]
pub enum Placed {
    /// Start a new piece.
    Move(P),
    /// Straight on.
    Line(P),
    /// Cubic Bézier, with its two control points.
    Curve(P, P, P),
    /// Back to where the piece started.
    Close,
}

/// Whether a tip is a filled shape rather than an outline drawn with the pen.
///
/// Seven kinds are nothing but an outline (`to`, `Bar`, `Bracket`, `Hooks`,
/// `Implies`, and the two Computer Modern `\rightarrow`s), and `open` asks for
/// the same of any other kind.
pub fn solid(t: &Tip) -> bool {
    !matches!(
        t.kind,
        TipKind::To
            | TipKind::Bar
            | TipKind::Bracket
            | TipKind::Hook
            | TipKind::Implies
            | TipKind::ClassicalRight
            | TipKind::CmRight
    ) && t.fill != TipFill::Open
}

/// The pen a tip's outline is drawn with, or `None` when it is filled and no
/// `line width=` asked for one.
///
/// An open shape has to be drawn by its outline, so it takes the path's own
/// width when it was given none; that is why the ink reaches half a width
/// outside the shape.
pub fn pen(t: &Tip, style: &Style) -> Option<f32> {
    if t.line > 0.0 {
        Some(t.line)
    } else if solid(t) {
        None
    } else {
        Some(style.width)
    }
}

/// Where each tip of one end of a path sits, outermost first.
///
/// `end` is the path's own end, `which` says which end it is, and `cut` is how
/// much of the drawn path the tips took. A tip that asked to be on the curve is
/// put back on the drawn path once the stack reaches past the cut; closer in
/// than that there is no curve left to put it on, and the end's own tangent
/// stands in.
pub fn seats(
    path: &geom::Path,
    end: geom::End,
    which: Arrow,
    cut: f32,
    style: &Style,
) -> Vec<(Tip, Seat)> {
    let (tips, n) = style.heads.list(which, style.width);
    // Travel runs out of the path at the end of it and into the path at the
    // start, so the curvature read along the travel has to be turned round at
    // one of the two. The sign of `bend` is then the one the tip frame wants:
    // positive where the path turns towards the tip's own left.
    //
    // An end cut along its tangent (`quick`) gave its length up in a straight
    // line, so the tips go back out the same way: with no curvature the point
    // below is the plain shift along the tangent, and nothing is turned.
    let bend = if style.heads.cuts_quickly(which) {
        0.0
    } else {
        let k = geom::curvature(path, which == Arrow::End);
        if which == Arrow::End { -k } else { k }
    };
    // The path gave up its end to the tips; the tip end is that far back out
    // along the circle the path was following, not along its tangent.
    let tip_end = arc_point(end.tip, end.dir, -bend, cut);
    let tip_dir = turned(end.dir, -bend * cut);
    let total = geom::length(path);
    let mut back = 0.0;
    let mut out = Vec::with_capacity(n);
    for tip in &tips[..n] {
        // `back` counts from the end of the path to this tip's own ink front;
        // its point sits that far back plus the ink it reaches forward. That
        // is where TikZ puts it too, so a tip's ink front lands on the path's
        // end instead of running past it.
        let lead = tip.lead(style.width);
        let mut seat = Seat {
            at: arc_point(tip_end, (-tip_dir.0, -tip_dir.1), bend, back + lead),
            dir: tip_dir,
            bend,
        };
        if tip.mode.on_the_curve() && back + lead > cut && total > 0.0 {
            let left = back + lead - cut;
            let t = if which == Arrow::End {
                1.0 - left / total
            } else {
                left / total
            };
            if let Some(hit) = geom::at(path, t) {
                let sign = if which == Arrow::End { 1.0 } else { -1.0 };
                seat.at = hit.p;
                seat.dir = (sign * hit.tangent.0, sign * hit.tangent.1);
            }
        }
        out.push((*tip, seat));
        back += footprint(tip, style.width) + tip.sep;
    }
    out
}

/// One tip's outline as it is drawn, in page coordinates.
///
/// The shape is [`outline`]'s; this puts it where [`Seat`] says. A tip that
/// asked to bend keeps its axis and bends the drawing itself, along the circle
/// that matches the end's curvature — a cubic on that circle is not a cubic any
/// more, so its pieces are walked in `BEND_STEPS` steps.
pub fn placed(t: &Tip, seat: Seat, style: &Style) -> Vec<Placed> {
    let cmds = outline(t);
    if cmds.is_empty() {
        return Vec::new();
    }
    let (dir, bend) = match t.mode {
        TipMode::Flex(f) => (turned(seat.dir, f * seat.bend * t.visual() * 0.5), 0.0),
        TipMode::FlexPrime(f) => (
            turned(seat.dir, f * seat.bend * footprint(t, style.width) * 0.5),
            0.0,
        ),
        TipMode::Bend => (seat.dir, seat.bend),
        TipMode::Quick => (seat.dir, 0.0),
    };
    let left = (-dir.1, dir.0);
    let at = |p: P| {
        let (x, y) = if bend == 0.0 {
            (
                seat.at.x + p.x * dir.0 + p.y * left.0,
                seat.at.y + p.x * dir.1 + p.y * left.1,
            )
        } else {
            bent(p, bend, dir, left, seat.at)
        };
        P::new(x, y)
    };
    let mut out = Vec::with_capacity(cmds.len());
    let mut cur = P::new(0.0, 0.0);
    let mut begin = P::new(0.0, 0.0);
    for cmd in &cmds {
        match cmd {
            Cmd::Move(p) => {
                cur = *p;
                begin = *p;
                out.push(Placed::Move(at(*p)));
            }
            Cmd::Line(p) => {
                if bend == 0.0 {
                    out.push(Placed::Line(at(*p)));
                } else {
                    // A straight edge is bent too: on a curved tip it follows
                    // the curve like every other line of the drawing.
                    for i in 1..=BEND_STEPS {
                        let u = i as f32 / BEND_STEPS as f32;
                        out.push(Placed::Line(at(along(cur, *p, u))));
                    }
                }
                cur = *p;
            }
            Cmd::Curve(a, b, p) => {
                if bend == 0.0 {
                    out.push(Placed::Curve(at(*a), at(*b), at(*p)));
                } else {
                    for i in 1..=BEND_STEPS {
                        let u = i as f32 / BEND_STEPS as f32;
                        out.push(Placed::Line(at(bend_cubic(cur, *a, *b, *p, u))));
                    }
                }
                cur = *p;
            }
            Cmd::Close => {
                if bend == 0.0 {
                    out.push(Placed::Close);
                } else {
                    // A closing edge is a line of the drawing like any other.
                    for i in 1..=BEND_STEPS {
                        let u = i as f32 / BEND_STEPS as f32;
                        out.push(Placed::Line(at(along(cur, begin, u))));
                    }
                }
            }
        }
    }
    out
}

/// Steps a bent outline takes over one cubic. A tip is a few pixels long and
/// its curves are shallow; this many segments a curve are already smoother than
/// the stroke that draws them.
const BEND_STEPS: usize = 8;

/// The point `d` along a circle of curvature `k` leaving `at` in direction
/// `dir`.
///
/// A curvature of zero is the straight line, and the expression is written so
/// that it comes out exactly as the shift along the tangent it was before there
/// were curves here: every figure that has no curvature keeps its bytes.
fn arc_point(at: P, dir: (f32, f32), k: f32, d: f32) -> P {
    if k.abs() < 1e-9 {
        return P::new(at.x + dir.0 * d, at.y + dir.1 * d);
    }
    let left = (-dir.1, dir.0);
    let turn = k * d;
    let along = turn.sin() / k;
    let across = (1.0 - turn.cos()) / k;
    P::new(
        at.x + dir.0 * along + left.0 * across,
        at.y + dir.1 * along + left.1 * across,
    )
}

/// `dir` turned by `angle` degrees.
fn turned(dir: (f32, f32), angle: f32) -> (f32, f32) {
    let (s, c) = angle.sin_cos();
    (dir.0 * c - dir.1 * s, dir.0 * s + dir.1 * c)
}

/// The point `u` of the way from `a` to `b`, for a bent edge walked in steps.
fn along(a: P, b: P, u: f32) -> P {
    P::new(a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * u)
}

/// One point of a cubic from `p0` through `c1`, `c2` to `p3`, at `u`.
fn bend_cubic(p0: P, c1: P, c2: P, p3: P, u: f32) -> P {
    let v = 1.0 - u;
    let (w0, w1, w2, w3) = (v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u);
    P::new(
        w0 * p0.x + w1 * c1.x + w2 * c2.x + w3 * p3.x,
        w0 * p0.y + w1 * c1.y + w2 * c2.y + w3 * p3.y,
    )
}

/// A point of the tip's frame laid on the curve under the tip.
///
/// The tip's frame has its origin at the tip end, `+x` out of the path and `+y`
/// to its own left; `bend` is the curvature of the path going *into* the path
/// from there. A point at `-x` therefore belongs `x` along that path, and its
/// `y` rides on the normal there: the frame rolls with the curve, which is what
/// TikZ's nonlinear transform does with the real path
/// (`pgfmanual-en-tikz-arrows.tex:1303-1312`). The circle through the end is
/// the curve here — it agrees to second order, and a tip is short.
fn bent(p: P, bend: f32, dir: (f32, f32), left: (f32, f32), at: P) -> (f32, f32) {
    let phi = -bend * p.x;
    let (s, c) = phi.sin_cos();
    let along = -s / bend - p.y * s;
    let across = -(1.0 - c) / bend + p.y * c;
    (
        at.x + along * dir.0 + across * left.0,
        at.y + along * dir.1 + across * left.1,
    )
}
