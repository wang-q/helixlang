//! Resolve arrowhead dimensions against the path, then shorten the stroke,
//! place the heads and trace their outlines. The drawing host reads `tip()`
//! records before the path's final line width is known.

use crate::geom;
use crate::ir::{
    Arrow, Cap, Heads, Join, MAX_TIPS, P, Paint, Rgba, Stroke, Style, Tip, TipFill,
    TipKind, TipMode, Tips,
};
use crate::units::PT;
pub use helixdraw_ir::OutlineCommand as Cmd;

/// The path a spec is read against: how wide its stroke is, and how wide a
/// doubled stroke covers.
#[derive(Clone, Copy)]
struct Frame {
    /// The path's own line width.
    width: f32,
    /// What the stroke covers across: `2 · width + core` for a doubled line.
    total: f32,
}

/// A dimension can depend on the path widths or the unscaled tip length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Size {
    Stroke { dim: f32, lwf: f32, outer: f32 },
    Length { dim: f32, lf: f32, lwf: f32 },
}

impl Size {
    fn at(self, f: Frame, length: f32) -> f32 {
        match self {
            Self::Stroke { dim, lwf, outer } => {
                let w = outer * f.width + (1.0 - outer) * f.total;
                dim + lwf * w
            }
            Self::Length { dim, lf, lwf } => dim + lf * length + lwf * f.total,
        }
    }
}

/// The options of a single head, before applying the path's stroke widths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TipSpec {
    pub kind: TipKind,
    pub length: Option<Size>,
    pub width: Option<Size>,
    pub inset: Option<Size>,
    pub angle: Option<f32>,
    pub side: Option<Size>,
    pub line: Option<Size>,
    pub sep: Option<Size>,
    pub fill: TipFill,
    pub ink: Option<Rgba>,
    pub scale: (f32, f32),
    pub slant: f32,
    pub arc: Option<f32>,
    pub reversed: bool,
    pub harpoon: bool,
    pub swap: bool,
    pub cap: Option<bool>,
    pub join: Option<bool>,
    pub mode: Option<TipMode>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stop {
    Tip,
    Base,
}

/// A validated `arrow` value. Each end lists its outermost tip first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArrowSpec {
    start: Stack,
    end: Stack,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Stack {
    tips: Vec<TipSpec>,
    stop: Option<u8>,
}

impl Stack {
    fn push(&mut self, spec: TipSpec, stop: Option<Stop>) -> Result<(), String> {
        let n = self.tips.len();
        if n == MAX_TIPS {
            return Err(format!("An end can stack at most {MAX_TIPS} arrows"));
        }
        if self.stop == Some(n as u8) {
            return Err(
                "Only the innermost tip at each end can use `stop='base'`".into()
            );
        }
        if let Some(stop) = stop {
            if self.stop.is_some() {
                return Err("Specify only one `stop` per end".into());
            }
            self.stop = Some(n as u8 + u8::from(stop == Stop::Base));
        }
        self.tips.push(spec);
        Ok(())
    }

    // An explicit quick cut is independent of the default tangent placement.
    // A single curved tip moves its whole end onto the curve
    // (pgfmanual-en-tikz-arrows.tex:1453-1460).
    fn resolve(&self, frame: Frame, out: &mut [Tip; MAX_TIPS]) -> Result<bool, String> {
        let curved = self
            .tips
            .iter()
            .any(|t| t.mode.is_some_and(TipMode::on_the_curve));
        let mut quick = false;
        for (spec, slot) in self.tips.iter().zip(out) {
            let mut tip = apply(defaults(spec.kind, frame), *spec, frame)?;
            if curved && tip.mode == TipMode::Quick {
                tip.mode = TipMode::Flex(1.);
            }
            quick |= spec.mode == Some(TipMode::Quick);
            *slot = tip;
        }
        Ok(quick && !curved)
    }
}

/// Add one parsed tip to the requested ends of a path.
pub fn push(
    spec: &mut ArrowSpec,
    at: Arrow,
    tip: TipSpec,
    stop: Option<Stop>,
) -> Result<(), String> {
    if matches!(at, Arrow::Start | Arrow::Both) {
        spec.start.push(tip, stop)?;
    }
    if matches!(at, Arrow::End | Arrow::Both) {
        spec.end.push(tip, stop)?;
    }
    Ok(())
}

/// Resolve a parsed specification against the actual stroke width.
pub fn resolve(spec: &ArrowSpec, style: &Style) -> Result<(Arrow, Heads), String> {
    let frame = Frame {
        width: style.width,
        total: style.outer_width(),
    };
    let arrow = match (spec.start.tips.is_empty(), spec.end.tips.is_empty()) {
        (true, true) => Arrow::No,
        (false, true) => Arrow::Start,
        (true, false) => Arrow::End,
        (false, false) => Arrow::Both,
    };
    let mut heads = Heads {
        nstart: spec.start.tips.len(),
        nend: spec.end.tips.len(),
        stop_start: spec.start.stop.unwrap_or(0),
        stop_end: spec.end.stop.unwrap_or(0),
        ..Heads::NONE
    };
    if heads.nstart != 0 {
        heads.quick_start = spec.start.resolve(frame, &mut heads.start)?;
    }
    if heads.nend != 0 {
        heads.quick_end = spec.end.resolve(frame, &mut heads.end)?;
    }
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
/// The line reaches the outermost tip unless `stop` says otherwise.
/// The stop index counts from the outside in. An index equal to the number
/// of tips stops the line behind the whole stack.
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

/// What the table in [`defaults`] was fitted at, as a factor: a TikZ point
/// counted as `4/3` pixels, which is what a 96 dpi screen makes of it. The
/// paper here is 152.4 dpi, so those dimensions are 1.5875 short of `PT` and
/// are multiplied by this on the way into a [`Tip`].
const FROM_96: f32 = PT / (4.0 / 3.0);

/// The gap between two tips at the same end, in pixels: 1.173 at the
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
    // gives it, which is where the gap between stacked tips comes from.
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
/// The declared length includes half a pen at both ends. Keep that length
/// until [`apply`] has resolved the actual pen width.
fn stroked(kind: TipKind, f: Frame) -> Tip {
    let w = f.width.max(0.0);
    let (dim, lwf, ratio, pen) = match kind {
        TipKind::ClassicalRight => (1.05 * PT, 1.925, 1.9237, 0.8 * w),
        _ => (1.6 * PT, 2.2, 2.096_774, w),
    };
    let painted = dim + lwf * w;
    Tip {
        kind,
        length: painted,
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

/// Resolve one specification after all named options have been collected.
fn apply(mut tip: Tip, o: TipSpec, f: Frame) -> Result<Tip, String> {
    let mut length = tip.length;
    let mut width = tip.width;
    if let Some(s) = o.length {
        length = s.at(f, 0.);
    }
    if let Some(deg) = o.angle {
        let half = deg.to_radians() / 2.0;
        if let Some(side) = o.side {
            // The side runs half the apex angle off the axis
            // (basiclayer/pgfcorearrows.code.tex:568-577).
            let d = side.at(f, 0.);
            length = half.cos() * d;
            width = 2.0 * half.sin() * d;
        } else {
            width = 2.0 * half.tan() * length;
        }
    } else if let Some(s) = o.width {
        width = s.at(f, length);
    } else if tip.width_of > 0.0 {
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
        inset = s.at(f, length);
    }
    if let Some(s) = o.sep {
        tip.sep = s.at(f, 0.);
    }
    let (sl, sw) = o.scale;
    // `Implies` has no size of its own; writing `length=` scales the head
    // drawn from the stroke, so the tip end TikZ records scales with it.
    if tip.kind == TipKind::Implies && tip.length > 0.0 {
        tip.tipend *= (length * sl) / tip.length;
    }
    if let Some(line) = o.line {
        tip.line = line.at(f, length);
    }
    // The two Rightarrow shapes include their pen in the painted length.
    // Subtract the resolved pen after scaling the length (PGF arrows.meta,
    // lines 539-542 and 673-676).
    tip.length = if tip.kind.painted_length() {
        (length * sl - tip.pen(f.width)).max(0.0)
    } else {
        length * sl
    };
    tip.inset = inset * sl;
    tip.width = width * sw;
    tip.fill = o.fill;
    tip.ink = o.ink;
    tip.reversed = o.reversed;
    tip.cap_round = o.cap.unwrap_or(tip.cap_round);
    tip.join_round = o.join.unwrap_or(tip.join_round);
    tip.harpoon = o.harpoon;
    tip.swap = o.swap;
    tip.slant = o.slant;
    tip.arc = o.arc.unwrap_or(tip.arc);
    tip.mode = o.mode.unwrap_or(tip.mode);
    // A stroked head clamps the length behind its pen to zero. Check the
    // requested painted length too, so that clamp cannot hide an invalid size.
    if !length.is_finite() || !tip.geometry_is_finite() {
        return Err("Arrow dimensions must resolve to finite numbers".into());
    }
    if length < 0. || tip.width < 0. || tip.line < 0. {
        return Err("Arrow length, width and line width cannot be negative".into());
    }
    Ok(tip)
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
                // area (a halved triangle would draw nothing).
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
#[derive(Clone, Copy, Debug, PartialEq)]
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
/// `Implies`, and the two Computer Modern `\rightarrow`s), and `fill="none"` asks for
/// the same of any other kind.
pub fn solid(t: &Tip) -> bool {
    // A spacer has no outline, but the low-level query still reports its fill.
    if t.kind == TipKind::Space {
        t.fill != TipFill::Open
    } else {
        !t.is_open()
    }
}

/// The pen a tip's outline is drawn with, or `None` when it is filled and no
/// `line_width` or `line_ratio` asked for one.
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

/// One visible arrowhead in drawing coordinates, with its final paints.
#[derive(Debug)]
pub struct Arrowhead {
    pub commands: Vec<Placed>,
    pub fill: Option<Rgba>,
    pub stroke: Option<Stroke>,
}

/// Arrowheads in paint order on an already shortened path. The end precedes
/// the start, outermost tip first. Spacers affect placement but leave no ink.
pub fn arrowheads(path: &geom::Path, style: &Style) -> impl Iterator<Item = Arrowhead> {
    measured_arrowheads(path, style).1
}

/// Return the sampled length when placement needed it. A caller validating
/// hidden tips can still measure the length without allocating a table.
pub(crate) fn measured_arrowheads(
    path: &geom::Path,
    style: &Style,
) -> (Option<f32>, impl Iterator<Item = Arrowhead>) {
    let sampler =
        (style.arrow != Arrow::No && !path.closed && style.tips != Tips::Never)
            .then(|| geom::PathSampler::new(path));
    let total = sampler.as_ref().map(|s| s.total);
    let heads = sampler
        .as_ref()
        .map_or_else(Vec::new, |s| positions(s, style))
        .into_iter()
        .filter_map(move |(tip, seat)| {
            let commands = placed(&tip, seat, style);
            if commands.is_empty() {
                return None;
            }
            // Removing the shaft does not remove its default pen colour.
            let ink = tip
                .ink
                .or(style.stroke)
                .unwrap_or_else(crate::palette::text);
            let fill = solid(&tip).then_some(match tip.fill {
                TipFill::Colour(c) => c,
                TipFill::Path => match style.fill {
                    Some(
                        Paint::Solid(c)
                        | Paint::Fade(c)
                        | Paint::Pattern { color: c, .. },
                    ) => c,
                    // The compiler rejects gradients as a single tip colour.
                    _ => ink,
                },
                TipFill::Ink | TipFill::Open => ink,
            });
            let stroke = pen(&tip, style).filter(|&w| w != 0.).map(|width| Stroke {
                color: ink,
                width,
                cap: if tip.cap_round { Cap::Round } else { Cap::Butt },
                join: if tip.join_round {
                    Join::Round
                } else {
                    Join::Miter
                },
                miterlimit: style.miterlimit,
                dash: None,
                dashphase: 0.,
            });
            (fill.is_some() || stroke.is_some()).then_some(Arrowhead {
                commands,
                fill,
                stroke,
            })
        });
    (total, heads)
}

fn positions(sampler: &geom::PathSampler<'_>, style: &Style) -> Vec<(Tip, Seat)> {
    let mut out = Vec::new();
    if !style.heads_drawn(sampler.total) {
        return out;
    }
    let Some(ends) = sampler.arrow_ends() else {
        return out;
    };
    // A path with no length gave up nothing. Its tips sit on the spot itself.
    let (start, end) = if sampler.total > 0.0 {
        shortening(&style.heads, style.arrow, style.width)
    } else {
        (0.0, 0.0)
    };
    if matches!(style.arrow, Arrow::End | Arrow::Both) {
        append_seats(&mut out, sampler, ends.end, Arrow::End, end, style);
    }
    if matches!(style.arrow, Arrow::Start | Arrow::Both) {
        append_seats(&mut out, sampler, ends.start, Arrow::Start, start, style);
    }
    out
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
    let mut out = Vec::new();
    append_seats(
        &mut out,
        &geom::PathSampler::new(path),
        end,
        which,
        cut,
        style,
    );
    out
}

fn append_seats(
    out: &mut Vec<(Tip, Seat)>,
    sampler: &geom::PathSampler<'_>,
    end: geom::End,
    which: Arrow,
    cut: f32,
    style: &Style,
) {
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
        let k = sampler.curvature(which == Arrow::End);
        if which == Arrow::End { -k } else { k }
    };
    // The path gave up its end to the tips; the tip end is that far back out
    // along the circle the path was following, not along its tangent.
    let tip_end = arc_point(end.tip, end.dir, -bend, cut);
    let tip_dir = turned(end.dir, -bend * cut);
    let total = sampler.total;
    let mut back = 0.0;
    out.reserve(n);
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
            if let Some(hit) = sampler.at_fraction(t) {
                let sign = if which == Arrow::End { 1.0 } else { -1.0 };
                seat.at = hit.p;
                seat.dir = (sign * hit.tangent.0, sign * hit.tangent.1);
            }
        }
        out.push((*tip, seat));
        back += footprint(tip, style.width) + tip.sep;
    }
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
