//! Figure IR: a flat list of items in absolute, y-up logical pixels.
//!
//! Everything the renderer and the SVG writer see goes through this module.
//! Nothing here knows about a renderer, about the DSL, or about LaTeX — a `Math`
//! item carries the source string only so the writer can ask the typesetter
//! for a second pass.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::font::{Cut, Face, Font};

/// A point in logical pixels, y up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct P {
    /// Horizontal coordinate.
    pub x: f32,
    /// Vertical coordinate, pointing up.
    pub y: f32,
}

impl P {
    /// Builds a point.
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Shifts the point by `(dx, dy)`.
    pub const fn shifted(self, dx: f32, dy: f32) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }
}

/// An sRGB colour with straight alpha, all channels in `0..=1`.
///
/// Colours are plain sRGB values, so the IR carries them resolved: a consumer
/// never has to look a palette name up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgba {
    /// Red.
    pub r: f32,
    /// Green.
    pub g: f32,
    /// Blue.
    pub b: f32,
    /// Alpha, `1.0` for opaque.
    pub a: f32,
}

impl Rgba {
    /// Opaque colour from three channels.
    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// Colour from four channels.
    pub const fn with_alpha(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// `#rrggbb` when opaque, `#rrggbbaa` otherwise.
    pub fn hex(self) -> String {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        if self.a >= 1.0 {
            format!("#{:02x}{:02x}{:02x}", q(self.r), q(self.g), q(self.b))
        } else {
            format!(
                "#{:02x}{:02x}{:02x}{:02x}",
                q(self.r),
                q(self.g),
                q(self.b),
                q(self.a)
            )
        }
    }
}

/// Horizontal anchor of a text or math box. Vertical placement is always the
/// baseline: centring on the box would misalign formulas that have depth.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Anchor {
    /// Left edge sits on the given point.
    West,
    /// Box is centred on the given point.
    Center,
    /// Right edge sits on the given point.
    East,
}

/// Where an arrow head goes on a polyline.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arrow {
    /// No heads.
    No,
    /// Head at the first point.
    Start,
    /// Head at the last point.
    End,
    /// Heads at both ends.
    Both,
}

/// When a path's heads are drawn at all: TikZ's `tips` key.
///
/// It is the one condition on the list that asks about the path itself rather
/// than about the styles: `proper` leaves the heads off a subpath whose points
/// all sit on one spot (`pgfmanual-en-tikz-arrows.tex:145`、`:188-193`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tips {
    /// `true`, `on draw`: heads wherever there is a direction to point in.
    #[default]
    Always,
    /// `proper`, `on proper draw`: not on a path with no length.
    Proper,
    /// `never`, `false`.
    Never,
}

/// How many tips one end of a path may carry.
///
/// TikZ allows any number; the manual's own pictures stack three at most
/// (`<<<->>>`), and a fixed size is what lets [`Tip`] stay `Copy` and travel
/// inside the IR without an allocation.
pub const MAX_TIPS: usize = 4;

/// The shape of one arrow tip, before any of its keys are applied.
///
/// TikZ calls these "arrow tip kinds" and keeps a table of about thirty of them
/// in `arrows.meta`; this is the subset the manual's chapter on arrows actually
/// draws pictures with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TipKind {
    /// A barbed `>`: two strokes meeting at the tip, no fill. TikZ's `to`.
    To,
    /// A filled head whose back is cut inwards: TikZ's `Stealth`.
    Stealth,
    /// A filled head with curved flanks: TikZ's `Latex`.
    Latex,
    /// `Kite` with no inset: a plain triangle.
    Triangle,
    /// Four points, the two back ones joined through a point `inset` forward.
    Kite,
    /// A bar across the line, `|`.
    Bar,
    /// A disc of diameter `length` whose far edge is the tip, `o`.
    Circle,
    /// A square bracket at the end, `[` (or `]` when reversed).
    Bracket,
    /// A single arc, `arc=` degrees of it.
    Hook,
    /// Nothing at all, but the padding its `sep` asks for: TikZ's `_`.
    Space,
    /// An arrowhead drawn as one stroked curve, sized by the stroke it sits
    /// on: TikZ's `Implies`, which turns a doubled line into `⟹`.
    Implies,
    /// The head of an old Computer Modern `\rightarrow`, kept by TikZ as
    /// `Classical TikZ Rightarrow`: two cubics meeting at a point, drawn with
    /// a pen of their own and not filled.
    ClassicalRight,
    /// The `\rightarrow` of the fonts since 1992: TikZ's
    /// `Computer Modern Rightarrow`, two cubics and a pen, as above.
    CmRight,
    /// A flat end as wide as the line: TikZ's `Butt Cap`.
    ButtCap,
    /// A half ellipse at the end: TikZ's `Round Cap`.
    RoundCap,
    /// A wedge at the end: TikZ's `Triangle Cap`.
    TriangleCap,
    /// A round bump whose back is scooped, for stacking behind a `Round Cap`:
    /// TikZ's `Fast Round`.
    FastRound,
    /// The same for a `Triangle Cap`: TikZ's `Fast Triangle`.
    FastTriangle,
}

impl TipKind {
    /// Whether this kind is one of the caps: an end that wears the line's own
    /// width rather than a size of its own.
    pub fn is_cap(self) -> bool {
        matches!(
            self,
            TipKind::ButtCap
                | TipKind::RoundCap
                | TipKind::TriangleCap
                | TipKind::FastRound
                | TipKind::FastTriangle
        )
    }

    /// Whether `length` on this kind counts the whole painted length, the pen's
    /// half width at both ends included, rather than what reaches back from the
    /// drawn point.
    ///
    /// The two heads drawn as stroked curves are the only ones that do: the
    /// library writes their length with the pen's width already in it and takes
    /// the pen off for the drawing itself
    /// (`pgflibraryarrows.meta.code.tex:536-545`、`:671-680`).
    pub fn painted_length(self) -> bool {
        matches!(self, TipKind::ClassicalRight | TipKind::CmRight)
    }
}

/// How a tip is put on a curved end.
///
/// On a straight line every answer is the same one; the difference only shows
/// on a path that turns, which is why TikZ keeps three of them and calls the
/// plain one `quick` (`pgfmanual-en-tikz-arrows.tex:995-1130`).
///
/// The mode is about where the tip sits. Which way the line gave up its last
/// few pixels is a second question with two answers, and `quick` is also the
/// name of the cheap one: see [`Heads::cuts_quickly`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TipMode {
    /// Stand the tip's axis on the end's tangent, and shift along it. TikZ's
    /// default without the `bending` library, and the one TikZ also shortens
    /// the line with when it is written out.
    Quick,
    /// Turn the axis off the tangent so the tip's own back sits on the curve,
    /// the number being how far of the way to go: `flex`, TikZ's `flex=f`.
    Flex(f32),
    /// The same, measured to the tip's backmost point: `flex'`.
    FlexPrime(f32),
    /// Leave the axis alone and bend the drawing itself along the curve:
    /// TikZ's `bend`.
    Bend,
}

impl TipMode {
    /// Whether this mode asks to be placed on the curve rather than on its
    /// tangent at the end. One tip asking is enough for a whole end: TikZ
    /// treats every `quick` beside it as `flex`
    /// (`pgfmanual-en-tikz-arrows.tex:1453-1460`).
    pub fn on_the_curve(self) -> bool {
        !matches!(self, TipMode::Quick)
    }
}

/// What fills one arrow tip.
///
/// Four answers, because "no colour given" is not the same as "no fill": TikZ
/// fills a closed tip with the colour it strokes it in unless `fill=none` says
/// otherwise, `fill=white` is a third thing again, and `fill=pgffillcolor` is
/// the one that follows the shape the tip sits on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TipFill {
    /// Not filled at all: `open`, or `fill=none`.
    Open,
    /// Filled with the tip's own ink, which is the path's stroke colour unless
    /// the tip names one.
    Ink,
    /// Filled with a colour of its own.
    Colour(Rgba),
    /// Filled with the colour the path itself is filled in — TikZ's
    /// `fill=pgffillcolor`. A path with no fill of its own is filled with its
    /// stroke colour there too, which is what `Ink` already does.
    Path,
}

/// One arrow tip, with every size already in pixels.
///
/// TikZ's arrow keys are read at compile time, where the stroke width is known,
/// so the writer only places a shape it is handed. `length` runs from the tip
/// back along the line; `width` is the full span across it; `inset` is how far
/// the back is cut in, along the axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tip {
    /// Which shape.
    pub kind: TipKind,
    /// Distance from the tip to the back, along the line.
    pub length: f32,
    /// How far TikZ's `tip end` lies beyond this frame's origin.
    ///
    /// Zero for every tip drawn with its point at the origin. `Implies` is
    /// drawn with its point `2.06a` forward of the origin and asks for a
    /// further `.5b` (`pgflibraryarrows.meta.code.tex:769`), so its frame is
    /// set that far behind the path's end and the line gives up the same
    /// distance.
    pub tipend: f32,
    /// Full width across the line.
    pub width: f32,
    /// How far the back is cut in, along the axis.
    pub inset: f32,
    /// The tip's own stroke width.
    pub line: f32,
    /// The tip's stroke colour; `None` takes the path's.
    pub ink: Option<Rgba>,
    /// What fills the tip.
    pub fill: TipFill,
    /// A round cap instead of a butt one.
    pub cap_round: bool,
    /// A round join instead of a miter one.
    pub join_round: bool,
    /// The tip points back along the line instead of forward.
    pub reversed: bool,
    /// Only the left half is drawn.
    pub harpoon: bool,
    /// The left half becomes the right one.
    pub swap: bool,
    /// An italic lean, in units of the length.
    pub slant: f32,
    /// Degrees of arc, for [`TipKind::Hook`].
    pub arc: f32,
    /// Space after this tip, before the next one in the stack.
    pub sep: f32,
    /// How the tip is put on a curved end.
    pub mode: TipMode,
}

impl Tip {
    /// The head this language drew before there were tips: a filled triangle
    /// `6 + 2w` long and `0.84` as wide, in the path's own ink.
    ///
    /// It stays the default so that a figure written before tips existed still
    /// draws the same picture. TikZ's `->` is [`TipKind::To`], which is written
    /// `arrow="-to"` here.
    pub fn head(width: f32) -> Self {
        let length = crate::geom::head_len(width);
        Self {
            kind: TipKind::Triangle,
            length,
            tipend: 0.0,
            width: 2.0 * length * crate::geom::ARROW_HEAD_HALF,
            inset: 0.0,
            // Filled and not stroked: stroking the triangle as well would make
            // the head a little fatter than the one drawn before tips existed.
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
            sep: 0.0,
            mode: TipMode::Quick,
        }
    }

    /// A tip with nothing drawn: the `_` of `>_>`.
    pub const SPACE: Self = Self {
        kind: TipKind::Space,
        length: 0.0,
        tipend: 0.0,
        width: 0.0,
        inset: 0.0,
        line: 0.0,
        ink: None,
        fill: TipFill::Open,
        cap_round: false,
        join_round: false,
        reversed: false,
        harpoon: false,
        swap: false,
        slant: 0.0,
        arc: 180.0,
        sep: 0.0,
        mode: TipMode::Quick,
    };

    /// How far behind its front the line meets this tip.
    ///
    /// TikZ calls this point the *visual end*: for an open tip it is where the
    /// paint stops, for a filled one it is the notch in its back, and either
    /// way it is the point a `flex` tip turns about
    /// (`pgfmanual-en-tikz-arrows.tex:1010-1020`).
    pub fn visual(&self) -> f32 {
        // The library records both visual ends of these two heads as their own
        // tip end, so `flex` has no chord to turn and leaves them on the
        // tangent — the manual says as much about them
        // (`pgflibraryarrows.meta.code.tex:561`、`:698`、
        // `pgfmanual-en-tikz-arrows.tex:1270-1275`).
        if self.kind.painted_length() {
            return 0.0;
        }
        (self.length - self.inset).max(0.0)
    }

    /// Whether the line under this tip would show through it.
    ///
    /// A filled tip covers the end of the line, so the path is left alone and
    /// the picture is the same; an open one leaves it visible, and the path has
    /// to stop where the tip's own back is.
    pub fn is_open(&self) -> bool {
        match self.kind {
            // These seven are outlines and nothing else, whatever `fill` says.
            TipKind::To
            | TipKind::Bar
            | TipKind::Bracket
            | TipKind::Hook
            | TipKind::Implies
            | TipKind::ClassicalRight
            | TipKind::CmRight => true,
            TipKind::Space => false,
            _ => self.fill == TipFill::Open,
        }
    }

    /// Whether this tip is one of the caps: an end that wears the line's own
    /// width rather than a size of its own.
    pub fn is_cap(&self) -> bool {
        self.kind.is_cap()
    }

    /// The pen this tip is drawn with.
    ///
    /// A tip may bring its own (`line width=`), and an open one that brings
    /// none is drawn with the path's — that is what the writer hands it
    /// (`svg::tip_at`). A closed tip with no pen of its own is filled and not
    /// stroked, so it has none.
    pub(crate) fn pen(&self, width: f32) -> f32 {
        if self.line > 0.0 {
            self.line
        } else if self.is_open() {
            width
        } else {
            0.0
        }
    }

    /// How far this tip's point is pulled back from the path's end: TikZ's
    /// `\pgfarrowssettipend`, less the length the outline is drawn over.
    ///
    /// TikZ hangs a tip by its *painted* front on the end of the path, so a tip
    /// whose ink runs past its own point has to be pulled back by that much.
    /// Three kinds do: the barb, whose two strokes meet in a miter
    /// (`pgflibraryarrows.meta.code.tex:150-153`, the `xc` it computes); and
    /// the bar, the bracket and the hook, which are strokes laid across the
    /// point, so half a pen of them lies in front (`:265-283`).
    ///
    /// `Implies` carries the whole distance TikZ records beyond the end
    /// (`2.06a + .5b`, `:769`): its outline already puts the point `2.06a`
    /// ahead of the frame, and the extra half of `b` is where TikZ hangs it.
    /// The line gives up that much too, so the two still meet at the head.
    ///
    /// Every other kind's front *is* its point — `Stealth` and `Kite` ask for
    /// no more than their length there (`:987`、`:1119`), and `Latex` and a
    /// closed round end are even pulled back a pen width (`:850-852`、
    /// `:1234`), which this language leaves at the point so that a figure with
    /// a filled tip keeps the bytes it had.
    pub fn lead(&self, width: f32) -> f32 {
        if self.kind == TipKind::Implies {
            return self.tipend;
        }
        let pen = self.pen(width);
        if pen <= 0.0 {
            return 0.0;
        }
        let h = 0.5 * self.width;
        match self.kind {
            // A round join has no miter to reach out with; TikZ asks for half a
            // pen there instead (`pgflibraryarrows.meta.code.tex:150-153`).
            TipKind::To if self.join_round => 0.5 * pen,
            TipKind::To => miter(self.length, h, pen),
            TipKind::Bar | TipKind::Bracket | TipKind::Hook => 0.5 * pen,
            // The two stroked heads are the same story: a round join at their
            // point reaches out half a pen, a miter reaches out as far as their
            // flanks' own angle says (`:543-553`、`:683-693`).
            TipKind::ClassicalRight | TipKind::CmRight if self.join_round => 0.5 * pen,
            TipKind::ClassicalRight => {
                flank_miter(6.4, self.length, self.width - pen, pen)
            }
            TipKind::CmRight => flank_miter(7.0312, self.length, self.width - pen, pen),
            _ => 0.0,
        }
    }

    /// How much of the line this tip swallows, from its own point backwards.
    ///
    /// TikZ gives each kind its own line end: the place a line has to stop so
    /// that the tip's own ink covers it (`basiclayer/pgfcorearrows.code.tex:77-78`).
    /// There is no one formula. A barb's line runs into the V and stops half a
    /// pen width behind the point (`pgflibraryarrows.meta.code.tex:158-160`); a
    /// bar and a bracket stop a quarter width behind theirs, under the stroke
    /// (`:462`); a notched tip stops behind the notch by the miter its reentrant
    /// corner leaves there, less a quarter width (`:975`); the kite stops at its
    /// tail point, which the same kind of miter puts `yc` forward of the back
    /// (`:1112-1114`); a closed round end keeps half a width of its rim
    /// (`:1230-1232`); `Latex`'s back edge is a pen width forward of its length
    /// (`:842-847`); the hook's arc keeps a quarter width (`:283-289`); and
    /// `Implies` gives up the tip end `2.06a + .5b` through [`Tip::lead`] and
    /// cuts nothing beyond it (`:757-790`).
    ///
    /// A tip that is filled and not stroked by this language covers the end
    /// either way, so nothing is asked of the line there.
    ///
    /// A cap's body is filled too, but the stroke's own round cap would still
    /// poke out of it: the three plain caps pull the stroke half a line width
    /// past their back, where their tail hides it, and the two fast ones stop it
    /// at their back (`:1296`、`:1341`、`:1387`、`:1460`).
    ///
    /// What comes back is the whole distance from the path's end: the tip's
    /// point is [`Tip::lead`] behind it, so that much is added to the cut. The
    /// table of all of them is in `docs/DESIGN.md`.
    pub fn shorten(&self, width: f32) -> f32 {
        let pen = self.pen(width);
        let h = 0.5 * self.width;
        // The miter a reentrant corner leaves in front of it: the notch of a
        // `Stealth`, the tail of a kite (`pgflibraryarrows.meta.code.tex:938-971`).
        let yc = miter(self.inset, h, pen);
        let cut = match self.kind {
            TipKind::ButtCap | TipKind::RoundCap | TipKind::TriangleCap => {
                self.length + 0.5 * width
            }
            TipKind::FastRound | TipKind::FastTriangle => self.length,
            // The line stops where TikZ's tip end sits, which `lead` already
            // counted; the ink of this head straddles that point
            // (`pgflibraryarrows.meta.code.tex:757-790`).
            TipKind::Implies => 0.0,
            // Two strokes converge on the point; the line runs between them
            // and stops half a pen width in, where their ink meets.
            TipKind::To => 0.5 * pen,
            // The bar is drawn across the path's own end and the line stops
            // just behind it, under the stroke (`:462`).
            TipKind::Bar | TipKind::Bracket => 0.25 * pen,
            // The hook's arc keeps a quarter width of itself in front of the
            // line, its two round caps sitting there (`:283-289`).
            TipKind::Hook => self.length - 0.25 * pen,
            // TikZ's line end for the two stroked heads is a fixed fraction of
            // a pen behind their drawn point — `.6` for the older one, `.5` for
            // the newer — whatever the join is (`:555-559`、`:695-701`).
            TipKind::ClassicalRight => 0.6 * pen,
            TipKind::CmRight => 0.5 * pen,
            _ if !self.is_open() => 0.0,
            // The far rim of a round end, half a stroke inside it.
            TipKind::Circle => self.length - 0.5 * pen,
            // `Latex` is drawn with its back edge a pen width forward of its
            // length, so its own point is that much closer than `length`.
            TipKind::Latex => self.length - 0.5 * pen,
            // A kite's back is its tail point, which the miter at the two back
            // corners pushes forward by `yc`.
            TipKind::Kite => self.length - yc,
            // A cut-in back: the stroke's miter fills the notch from the vertex
            // forward, and the line ends a quarter width inside that band. With
            // no notch the same arithmetic gives the flat back its quarter
            // width, because `yc` is then half a pen.
            TipKind::Stealth | TipKind::Triangle => {
                self.length - self.inset - yc + 0.25 * pen
            }
            _ => self.length,
        };
        self.lead(width) + cut.max(0.0)
    }
}

/// How far a stroke of width `pen` runs past the point where two edges meet:
/// half the pen over the sine of the half angle, which for flanks `length`
/// long and `h` off the axis is TikZ's `0.5·line width·√(1 + 4·(length/width)²)`.
fn miter(length: f32, h: f32, pen: f32) -> f32 {
    if h <= 0.0 {
        return 0.0;
    }
    0.5 * pen * (length * length + h * h).sqrt() / h
}

/// The same for a head whose flanks are fixed cubics: the tangent at the point
/// is the segment from the last control point, so `cot` — the ratio a head
/// carries in its own drawing — times `length / inner` is the cotangent of the
/// half angle the two flanks make.
fn flank_miter(cot: f32, length: f32, inner: f32, pen: f32) -> f32 {
    if inner <= 0.0 {
        return 0.5 * pen;
    }
    0.5 * pen * (1.0 + (cot * length / inner).powi(2)).sqrt()
}

/// The tips at the two ends of a path, in the order they are stacked.
///
/// Empty means "the default head" — [`Tip::head`] — so a style that never
/// mentions a tip keeps drawing what it drew before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heads {
    /// Tips at the start, the first one nearest the path's own start.
    pub start: [Tip; MAX_TIPS],
    /// How many of `start` are used.
    pub nstart: usize,
    /// Tips at the end, the first one nearest the path's own end.
    pub end: [Tip; MAX_TIPS],
    /// How many of `end` are used.
    pub nend: usize,
    /// The tip the stroke stops at, counted from the start and outwards.
    ///
    /// `0` is the outermost tip, which is where a line ends when the
    /// specification writes no `.`; the count is the tip the dot names
    /// (`pgfmanual-en-tikz-arrows.tex:1537-1560`). A count of `n` says the dot
    /// left the line no tip to reach, so it stops behind all of them.
    pub stop_start: u8,
    /// The same for the end. The tips there are listed inwards, so the count
    /// runs from the path's own end.
    pub stop_end: u8,
    /// Whether the start gave its length up along the tangent: a `quick` was
    /// written on that side of the specification.
    ///
    /// TikZ shortens a curve the same way either way unless the `bending`
    /// library is loaded, and then `quick` is what it did before
    /// (`pgfmanual-en-tikz-arrows.tex:1147-1160`, the switch is
    /// `basiclayer/pgfcorearrows.code.tex:801`). Here the curve-following cut
    /// is the one nobody has to ask for, so this is a fact about what was
    /// *written*, not about what the tips do.
    pub quick_start: bool,
    /// The same for the end.
    pub quick_end: bool,
}

impl Heads {
    /// No tips named: the default head at whichever ends `arrow` asks for.
    pub const NONE: Self = Self {
        start: [Tip::SPACE; MAX_TIPS],
        nstart: 0,
        end: [Tip::SPACE; MAX_TIPS],
        nend: 0,
        stop_start: 0,
        stop_end: 0,
        quick_start: false,
        quick_end: false,
    };

    /// Whether this end cuts along its tangent instead of the curve.
    ///
    /// False for an end that wrote no `quick`, and false as well where a tip
    /// asked for the curve: `quick` beside `flex` is read as `flex` there
    /// (`pgfmanual-en-tikz-arrows.tex:1453-1460`), which `tips::read` does
    /// before this is ever asked.
    pub fn cuts_quickly(&self, end: Arrow) -> bool {
        match end {
            Arrow::Start => self.quick_start,
            Arrow::End => self.quick_end,
            _ => false,
        }
    }

    /// The tips at one end, as a slice.
    pub fn at(&self, end: Arrow) -> &[Tip] {
        match end {
            Arrow::Start => &self.start[..self.nstart],
            Arrow::End => &self.end[..self.nend],
            _ => &[],
        }
    }

    /// The tips at one end, with the default head standing in for "none named".
    pub fn list(&self, end: Arrow, width: f32) -> ([Tip; MAX_TIPS], usize) {
        match end {
            Arrow::Start if self.nstart > 0 => (self.start, self.nstart),
            Arrow::End if self.nend > 0 => (self.end, self.nend),
            Arrow::Start | Arrow::End => ([Tip::head(width); MAX_TIPS], 1),
            _ => ([Tip::SPACE; MAX_TIPS], 0),
        }
    }

    /// Whether either end named a tip.
    pub fn is_none(&self) -> bool {
        self.nstart == 0 && self.nend == 0
    }
}

impl Default for Heads {
    fn default() -> Self {
        Self::NONE
    }
}

/// How the open ends of a stroke are closed off.
///
/// TikZ's `line cap`, three answers: stop at the point, stop half a width past
/// it with a square, or close it off with a half disc. The middle one is called
/// `rect` there — the same word SVG spells `square` — and it is what makes two
/// abutting strokes look like one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cap {
    /// Square end, stops exactly at the point.
    Butt,
    /// Half disc past the point.
    Round,
    /// Square end, half a width past the point.
    Rect,
}

/// How a stroke turns a corner.
///
/// The three answers are TikZ's `line join`. `Miter` extends the two outer
/// edges until they meet, which makes a sharp angle stick out; the other two
/// cut it off, one with a flat edge from outer corner to outer corner, the other
/// with a disc centred on the vertex. A corner whose spike would run past ten
/// times the line width is bevelled even under `Miter` — that ceiling is what
/// keeps a hairline spike from reaching across the page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Join {
    /// Edges extended to a point: the default, and the sharpest.
    Miter,
    /// A disc at the vertex.
    Round,
    /// A flat edge across the tip.
    Bevel,
}

/// How a fill counts the boundary of a path that crosses itself.
///
/// TikZ's `even odd rule`. `NonZero` is SVG's default and TikZ's: a point is
/// inside when the number of crossings either way does not cancel. `EvenOdd`
/// counts them regardless of direction, so the second time a path wraps
/// around a region that region falls out — a pentagram filled this way leaves
/// the small pentagon in the middle empty.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FillRule {
    /// Worth winding: the default.
    #[default]
    NonZero,
    /// Alternate in and out with every boundary crossed.
    EvenOdd,
}

/// Which tile a `pattern=` paves a shape with.
///
/// TikZ declares these as a bounding box, a step and a little picture
/// (`pgflibrarypatterns.code.tex`); the geometry is the writer's business, so
/// the IR carries the name only. Five of the library's tiles are here because
/// five are what the manual's own examples use (`docs/DESIGN.md`「图案」); a
/// tile nobody has drawn against would be a shape made up here rather than
/// read.
///
/// The last two bring their own colours — the library declares them with
/// `\pgfdeclarepatterninherentlycolored`, and the picture inside them paints a
/// backdrop as well as its marks. `patterncolor=` has nothing to recolour on
/// those, and the compiler says so rather than quietly ignoring it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    /// A dot at every lattice point, three points apart: `pattern=dots`.
    Dots,
    /// A five-pointed star on a three-millimetre square:
    /// `pattern=fivepointed-stars`.
    Stars,
    /// Two rows of bricks on a four-millimetre square: `pattern=bricks`.
    Bricks,
    /// Two pale blue bands across a tile a hundred points wide and four high:
    /// `pattern=horizontal-lines-light-blue`.
    LinesLightBlue,
    /// Light steel blue with a pair of embossed dots on an eight-point square:
    /// `pattern=crosshatch-dots-light-steel-blue`.
    DotsLightSteelBlue,
}

impl Tile {
    /// The tone this tile lays over the whole face, for the tiles that bring
    /// their own colours; `None` for the ones whose ink is given.
    ///
    /// It is the backdrop, not the marks: the places that need one colour for a
    /// pattern (`Paint::at`, and a tip taking the path's fill) are answered with
    /// what the face mostly looks like.
    pub fn backdrop(self) -> Option<Rgba> {
        match self {
            Tile::LinesLightBlue => Some(Rgba::rgb(0.90, 0.90, 1.00)),
            Tile::DotsLightSteelBlue => Some(Rgba::rgb(0.6875, 0.765625, 0.8671875)),
            _ => None,
        }
    }
}

/// What fills a shape: one flat colour, a shade from its top down to its
/// bottom, the same shade swept out from the middle, a tile repeated across it,
/// or a colour that thins out towards its edge.
///
/// The second is TikZ's `top color=` / `bottom color=` pair, which is how a
/// manual from 1990 draws a box that is meant to look raised. It is a paint and
/// not a colour because the two ends are not interchangeable, and because a
/// shade is not "a colour at 0.5": every renderer interpolates it in its own
/// space, and a figure that measured it as one ink would be measuring the wrong
/// thing. The third and fourth are the same argument with the ramp running
/// outwards, which is what makes a disc look like a sphere. The fifth is that
/// argument once more: a pattern is a little picture repeated, not a colour at
/// all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    /// One colour, all over.
    Solid(Rgba),
    /// A gradient from `top` to `bottom`, running the way `angle` says: zero is
    /// straight down, the shape's upper edge `top` and its lower edge `bottom`.
    Shade {
        /// First colour.
        top: Rgba,
        /// Second colour.
        bottom: Rgba,
        /// Which way the gradient runs, in degrees clockwise from straight
        /// down — TikZ's `shading angle`, whose 90 is left to right.
        angle: f32,
    },
    /// A ramp that runs outwards from the middle of the shape's box: TikZ's
    /// `shading=radial`. `center` sits at the middle of the box and `edge` at
    /// its edge, so a box that is not square stretches the circle into an
    /// ellipse — the same stretch PGF's own fit puts on it
    /// (`pgfcoreshade.code.tex:886-900`: the path's box lands on the middle
    /// half of the shading, so a stop at 25bp is the halfway line).
    ///
    /// No angle travels with it: a ramp with no direction has nothing for
    /// `shadeangle=` to turn, and the compiler says so rather than dropping it.
    Radial {
        /// The colour at the middle.
        center: Rgba,
        /// The colour at the edge of the box.
        edge: Rgba,
    },
    /// The same ramp, lit from one corner: TikZ's `shading=ball`. One colour
    /// mixed towards white where the light hits and towards black at the far
    /// rim, at the five radii PGF declares, with the light up and to the left
    /// of the middle (`tikz.code.tex:639-645`).
    Ball(Rgba),
    /// A tile repeated over the shape, drawn in one colour: TikZ's
    /// `pattern=` with `pattern color=`. A form-only tile's own background is
    /// empty, which is what lets a shape be filled with a colour and paved over
    /// in a second statement. The two tiles that bring their own colours ignore
    /// `color`, except for its alpha.
    Pattern {
        /// Which tile.
        tile: Tile,
        /// The colour its ink is drawn in.
        color: Rgba,
    },
    /// A colour that is solid over the middle of the shape and gone at its
    /// edge: PGF's `path fading`, as far as a drop shadow needs it.
    ///
    /// Measured out from the middle of the shape's box, along its own two
    /// half-axes rather than in a circle, so a box twice as wide as it is high
    /// fades twice as far to the left as it does upwards — the fading picture is
    /// stretched over the box, which is what `pgfsetfading` does with it. Solid
    /// to 85% of the way out, linear from there to nothing at the edge: the two
    /// stops of `circle with fuzzy edge 15 percent`, at 21.25bp and 25bp of a
    /// 25bp radius (`libraries/pgflibraryfadings.code.tex:44-47`).
    Fade(Rgba),
}

impl Paint {
    /// The colour this paint shows at `t` of the way down, 0 at the top edge
    /// and 1 at the bottom, in the same straight-line space SVG interpolates in.
    ///
    /// A renderer keeps the gradient; this is for the few places that need one
    /// colour — a point's dot, a legend swatch, a raster fallback.
    pub fn at(self, t: f32) -> Rgba {
        match self {
            Paint::Solid(c) => c,
            Paint::Shade { top, bottom, .. } => {
                let t = t.clamp(0.0, 1.0);
                Rgba::with_alpha(
                    top.r + (bottom.r - top.r) * t,
                    top.g + (bottom.g - top.g) * t,
                    top.b + (bottom.b - top.b) * t,
                    top.a + (bottom.a - top.a) * t,
                )
            }
            // A radial ramp is the same straight line of colour, measured out
            // from the middle instead of down from the top.
            Paint::Radial { center, edge } => {
                let t = t.clamp(0.0, 1.0);
                Rgba::with_alpha(
                    center.r + (edge.r - center.r) * t,
                    center.g + (edge.g - center.g) * t,
                    center.b + (edge.b - center.b) * t,
                    center.a + (edge.a - center.a) * t,
                )
            }
            // A ball is one colour gone dark at the rim; the colour it is made
            // of is the closest single answer.
            Paint::Ball(c) => c,
            // A pattern is no one colour either; the ink its lines are drawn in
            // is the closest answer, and the one a tip taking the path's fill
            // needs (`fill=pgffillcolor`). A tile that brings its own colours
            // answers with the backdrop it lays down.
            Paint::Pattern { tile, color } => tile.backdrop().unwrap_or(color),
            // A fade is one colour thinning out, so the colour is the whole
            // answer; a single dot has no room to thin across.
            Paint::Fade(c) => c,
        }
    }

    /// The same paint, `a` times as opaque. `opacity=` is one number for the
    /// whole shape, so both ends of a shade take it.
    pub fn fade(self, a: f32) -> Paint {
        let fade = |c: Rgba| Rgba::with_alpha(c.r, c.g, c.b, c.a * a);
        match self {
            Paint::Solid(c) => Paint::Solid(fade(c)),
            Paint::Shade { top, bottom, angle } => Paint::Shade {
                top: fade(top),
                bottom: fade(bottom),
                angle,
            },
            Paint::Radial { center, edge } => Paint::Radial {
                center: fade(center),
                edge: fade(edge),
            },
            Paint::Ball(c) => Paint::Ball(fade(c)),
            // The tile's background is empty for a form-only tile, so fading
            // its ink is fading the whole pavement: nothing underneath shows
            // through less. A tile that paints its own backdrop takes the same
            // alpha on every colour it uses.
            Paint::Pattern { tile, color } => Paint::Pattern {
                tile,
                color: fade(color),
            },
            Paint::Fade(c) => Paint::Fade(fade(c)),
        }
    }
}

/// The side of its box a fading thins a shape out towards.
///
/// The word names the side that *disappears*: `South` is opaque along the top
/// edge and gone along the bottom one, which is how PGF declares the four
/// (`libraries/pgflibraryfadings.code.tex:18-38`: the vertical ones run from
/// `pgftransparent!0` at 0bp to `!100` at 100bp, and the bottom of a fading
/// picture is 0bp).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    /// Gone at the top edge: TikZ's `path fading=north`.
    North,
    /// Gone at the bottom edge: `path fading=south`.
    South,
    /// Gone at the right edge: `path fading=east`.
    East,
    /// Gone at the left edge: `path fading=west`.
    West,
}

impl Side {
    /// The word, as TikZ spells it and as `fading=` takes it.
    pub fn word(self) -> &'static str {
        match self {
            Side::North => "north",
            Side::South => "south",
            Side::East => "east",
            Side::West => "west",
        }
    }

    /// Which way the ink thins out, in the figure's own frame: `(1, 0)` for
    /// `east`, `(0, -1)` for `south`.
    pub fn toward(self) -> (f32, f32) {
        match self {
            Side::North => (0.0, 1.0),
            Side::South => (0.0, -1.0),
            Side::East => (1.0, 0.0),
            Side::West => (-1.0, 0.0),
        }
    }

    /// The side this word names, or `None` for a word that names none.
    pub fn of(word: &str) -> Option<Self> {
        match word {
            "north" => Some(Side::North),
            "south" => Some(Side::South),
            "east" => Some(Side::East),
            "west" => Some(Side::West),
            _ => None,
        }
    }
}

/// A fading over the shape's box: TikZ's `path fading`.
///
/// Three ramps, all of them read off the fadings library. The straight one runs
/// the whole way across the box — opaque at the far edge, gone at the near one —
/// and the middle of the box is half faded. That is what the library's stops
/// come to once PGF has stretched them over the path: the declared 0bp..100bp
/// picture is fitted so that the path's box lands on 25bp..75bp, the flat
/// quarters of the declaration fall outside it, and what is left over the box is
/// `alpha = 1/2 + u` for `u` the fraction of the way across
/// (`pgfcoretransparency.code.tex:176-206`; the reading is worked out in
/// `docs/DESIGN.md`「淡出」).
///
/// The other two are the circular ones. PGF fits the same 100bp picture over the
/// box, so a stop at 25bp of the declaration's 50bp radius lands on the box's
/// edge: the disc is the box's inscribed ellipse, and the two numbers below are
/// the declared stops over that radius.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fading {
    /// A straight ramp across the box, a side name of the fadings library turned
    /// by `fading angle`.
    Side {
        /// Which side goes.
        side: Side,
        /// TikZ's `fading angle`, in degrees counter-clockwise: the whole ramp
        /// turns with it, and the box it is fitted over stays put.
        angle: f32,
    },
    /// A disc inside the box, solid out to `solid` of the way and linear from
    /// there to the edge: `circle with fuzzy edge … percent`.
    Circle {
        /// Where the ramp starts, as a fraction of the box's half-width.
        solid: f32,
    },
    /// A thin ring near the box's edge, gone inside and again outside:
    /// `fuzzy ring 15 percent`. The three stops are `solid`, the middle of the
    /// ramp inwards from it, and the edge.
    Ring {
        /// Where the ring becomes opaque, as a fraction of the box's half-width.
        solid: f32,
    },
}

/// A dash pattern: lengths in pixels, alternating on and off, starting with on.
///
/// TikZ spells one as `on 2pt off 3pt on 4pt off 4pt`. The words carry no
/// information the commas do not, so here it is the numbers alone; what the
/// words do say is which of them are "on", and that is the parity of the index.
///
/// The parts live in a fixed array so that `Style` stays `Copy`: a pattern
/// travels by value through half a dozen signatures, and a `Vec` would turn
/// each of them into a clone. Four pairs are more than any pattern in PGF's
/// own table needs (`tikz.code.tex:1584-1601`); a fifth is refused rather than
/// silently dropped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dash {
    parts: [f32; 8],
    len: u8,
}

impl Dash {
    /// The pattern made of these lengths, or `None` if there are not an even
    /// number of them, or too many, or one is negative.
    pub fn of(parts: &[f32]) -> Option<Self> {
        if parts.is_empty() || !parts.len().is_multiple_of(2) || parts.len() > 8 {
            return None;
        }
        if parts.iter().any(|p| !p.is_finite() || *p < 0.0) {
            return None;
        }
        // An all-zero pattern repeats at zero distance: nothing is ever drawn,
        // and a renderer that steps by the period would not terminate. A
        // pattern whose on-lengths are all zero is a pattern of nothing.
        if (0..parts.len()).step_by(2).all(|i| parts[i] == 0.0) {
            return None;
        }
        let mut buf = [0.0; 8];
        buf[..parts.len()].copy_from_slice(parts);
        Some(Self {
            parts: buf,
            len: parts.len() as u8,
        })
    }

    /// The lengths, on and off in turn.
    pub fn parts(&self) -> &[f32] {
        &self.parts[..self.len as usize]
    }

    /// This pattern with its gap widened so that it fills a path of `len`, and
    /// the phase that goes with it.
    ///
    /// TikZ's `dash expand off` (`tikz.code.tex:154-186`): the dashes keep the
    /// length they were written with and the gaps take up the slack, so no dash
    /// is cut short by the end of the path. The phase moves one whole dash in,
    /// which starts the path inside the first gap and ends it inside the last.
    ///
    /// `None` for a pattern that is not one on and one off: the arithmetic
    /// needs exactly those two numbers, and TikZ's key says the same.
    pub fn stretched(self, len: f32, phase: f32) -> Option<(Self, f32)> {
        let parts = self.parts();
        if parts.len() != 2 {
            return None;
        }
        let (on, off) = (parts[0], parts[1]);
        let phase = (on - phase).max(0.0);
        // What is left once the path has started inside the pattern and given
        // up its last whole dash: the gaps divide this into whole periods.
        let rest = len - on + 2.0 * phase;
        let period = on + off;
        let n = (rest / period).floor().max(1.0);
        let off = (rest / n - on).max(off);
        Some((Self::of(&[on, off])?, phase))
    }
}

/// Style of a stroked or filled shape.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Stroke colour, `None` for no outline.
    pub stroke: Option<Rgba>,
    /// What fills the shape, `None` for an open one.
    pub fill: Option<Paint>,
    /// Stroke width in logical pixels.
    pub width: f32,
    /// The dash pattern, `None` for a solid line.
    pub dash: Option<Dash>,
    /// How far into the dash pattern the path starts: PGF's `dash phase`.
    pub dashphase: f32,
    /// Whether the gaps of the pattern stretch so that it fills the path:
    /// TikZ's `dash expand off`.
    pub dashexpand: bool,
    /// Arrow heads.
    pub arrow: Arrow,
    /// Which shapes those heads are; empty means the default triangle.
    pub heads: Heads,
    /// Whether those heads are drawn at all: TikZ's `tips` key.
    pub tips: Tips,
    /// End caps.
    pub cap: Cap,
    /// Corner joins.
    pub join: Join,
    /// How far a miter may run past the vertex, in multiples of the line width,
    /// before the corner turns into a bevel. TikZ's `miter limit`, initially 10;
    /// SVG measures the same ratio but stops at 4 by default.
    pub miterlimit: f32,
    /// The core of a doubled stroke, `None` for a single one. The stroke itself
    /// is the border: with a `bg` core a light line reads as two parallel ones,
    /// with a `bg` border and a coloured core it reads as one line with a gap
    /// around it, which is how a line is made to pass over another.
    pub double: Option<Rgba>,
    /// How thick the core of a doubled stroke is, `None` for the line width.
    ///
    /// TikZ's `double distance`, which sets the thickness of the second pass
    /// rather than the gap between the two lines: the first pass is
    /// `2 * width + core` across, so each border stays one line width however
    /// wide the core gets (`pgfmanual-en-tikz-actions.tex:552`).
    pub core: Option<f32>,
    /// How the fill counts a path that crosses itself.
    pub fillrule: FillRule,
    /// Whether the path is replaced by the saw-tooth TikZ's `decoration=zigzag`
    /// draws along it. The geometry of that walk is `geom::zigzag`, and it is
    /// applied once, where every drawn item passes (`compile.rs::push`).
    pub zigzag: bool,
    /// How much bigger than the shape the copy drawn under it is, or `None` for
    /// no copy: TikZ's `circular drop shadow`, whose `shadow scale` this is.
    ///
    /// The copy is the same geometry grown about the middle of its own box and
    /// nudged down and right, filled with a [`Paint::Fade`] of half grey. That
    /// it is a copy of the *path* and not of the shape is TikZ's own reading:
    /// the shadow is a preaction, so a zigzagged path casts a zigzagged shadow
    /// (`libraries/tikzlibraryshadows.code.tex:13-24`).
    pub shadow: Option<f32>,
    /// A ramp the shape fades out along, `None` for full ink: TikZ's `path
    /// fading`. It reaches the stroke as well as the fill, which is why the
    /// writer puts the item behind a mask instead of tinting one paint.
    pub fading: Option<Fading>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            stroke: None,
            fill: None,
            width: 1.0,
            dash: None,
            dashphase: 0.0,
            dashexpand: false,
            arrow: Arrow::No,
            heads: Heads::NONE,
            tips: Tips::Always,
            cap: Cap::Butt,
            join: Join::Miter,
            miterlimit: 10.0,
            double: None,
            core: None,
            fillrule: FillRule::NonZero,
            zigzag: false,
            shadow: None,
            fading: None,
        }
    }
}

impl Style {
    /// Whether a path of this length may wear heads.
    ///
    /// `length` is only read by `proper`; a path whose points all sit on one
    /// spot has none, and that is the case `proper` exists to silence.
    pub fn heads_drawn(&self, length: f32) -> bool {
        match self.tips {
            Tips::Always => true,
            Tips::Proper => length > 0.0,
            Tips::Never => false,
        }
    }

    /// How far the ink reaches outside the geometry: half the outermost pass,
    /// and nought when nothing is stroked.
    ///
    /// A fill stops at the path, so it asks for no room; a stroke straddles the
    /// path and asks for half its width on each side. PGF counts the same thing
    /// when a stroked path is added to the picture's box
    /// (`pgfcorepathusage.code.tex:121-127`), and by then a doubled line has
    /// already taken `2 * width + core` as its width (`tikz.code.tex:214-219`),
    /// so the outer pass is what the number comes from either way.
    pub fn edge(&self) -> f32 {
        if self.stroke.is_none() {
            return 0.0;
        }
        let outer = match self.double {
            None => self.width,
            Some(_) => 2.0 * self.width + self.core.unwrap_or(self.width),
        };
        outer * 0.5
    }
}

/// Which of TeX's two formula styles a formula is set in.
///
/// The symbols are the same size either way; what changes is the inside. In
/// `Inline`, a fraction's numerator and denominator drop a script level and a
/// `\sum`'s limits sit to the right of it — that is what keeps a formula from
/// growing sideways and vertically when it shares a line with prose. In
/// `Display`, they get the room TeX gives a formula that stands alone.
///
/// The default is `Display`, which is the opposite of TeX's own default and
/// deliberate: a figure has no lines of prose to sit inside, so a formula here
/// is almost always a thing standing on its own. `Inline` is for the case that
/// does look like a line — a label set beside a value, where the formula has to
/// keep the height of the text next to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MathStyle {
    /// TeX's display style: full-size fractions, limits stacked over and under.
    #[default]
    Display,
    /// TeX's text style: smaller fractions, limits pushed to the side.
    Inline,
}

/// Metrics of a typeset formula, in logical pixels.
#[derive(Clone, Copy, Debug, Default)]
pub struct MathBox {
    /// Advance width from the left edge of the box.
    pub width: f32,
    /// Height above the baseline.
    pub ascent: f32,
    /// Depth below the baseline.
    pub descent: f32,
}

/// One segment of an outline, in the formula's own frame.
#[derive(Clone, Copy, Debug)]
pub enum PathCmd {
    /// Start a new contour.
    Move(P),
    /// Straight to.
    Line(P),
    /// Quadratic with the given control point.
    Quad(P, P),
    /// Cubic with two control points.
    Cubic(P, P, P),
    /// Close the contour back to its start.
    Close,
}

/// One drawing instruction of a typeset formula, relative to its baseline
/// origin (y up, logical pixels).
///
/// This is deliberately **not** a general path type: it is the closed set of
/// things a formula is made of. Anything else the typesetter produces is a
/// reason to extend this enum, not to widen [`Item`].
#[derive(Clone, Debug)]
pub enum MathPart {
    /// One glyph, placed by its own baseline origin.
    Glyph {
        /// Baseline origin of the glyph.
        at: P,
        /// Em size of the glyph: the formula's size times the script scale.
        size: f32,
        /// Face, as the typesetter names it (`Main-Regular`, `Math-Italic`, …).
        face: String,
        /// The character to draw from that face.
        ch: char,
        /// Colour.
        color: Rgba,
    },
    /// A horizontal rule (fraction bar, `\bar`), centred on `at.y`.
    Rule {
        /// Left end, on the rule's centre line.
        at: P,
        /// Length.
        width: f32,
        /// Thickness.
        thickness: f32,
        /// Colour.
        color: Rgba,
    },
    /// A filled box.
    Rect {
        /// Bottom-left corner.
        at: P,
        /// Width and height.
        size: P,
        /// Colour.
        color: Rgba,
    },
    /// An outline: radicals and stretchy delimiters.
    Path {
        /// Contours, in the formula's frame.
        cmds: Vec<PathCmd>,
        /// Fill the outline, or stroke it.
        fill: bool,
        /// Stroke width, used when `fill` is false.
        width: f32,
        /// Colour.
        color: Rgba,
    },
}

/// One drawing instruction.
#[derive(Clone, Debug)]
pub enum Item {
    /// Open or closed polyline.
    Line {
        /// Vertices in order.
        pts: Vec<P>,
        /// Whether the last point joins the first.
        closed: bool,
        /// Stroke and fill.
        style: Style,
    },
    /// Cubic Bézier from `p0` to `p3`.
    Curve {
        /// Start point.
        p0: P,
        /// First control point.
        c1: P,
        /// Second control point.
        c2: P,
        /// End point.
        p3: P,
        /// Stroke and fill.
        style: Style,
    },
    /// Circular arc, from `from` to `to`, turning the way the sign of
    /// `to - from` says: counter-clockwise when it is positive.
    Arc {
        /// Centre.
        center: P,
        /// Radius.
        r: f32,
        /// Start angle in degrees.
        from: f32,
        /// End angle in degrees, folded to `from + span` with `span` signed in
        /// `-360..360` — an arc never turns a full circle (see the compiler's
        /// `arc_span`), so one span describes it for every backend.
        to: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// Annular sector: the ring between two radii, one arc to the other.
    ///
    /// Its own item rather than a closed `Line`, because the shape is **not**
    /// convex: a fan from one vertex fills the space between the two arcs,
    /// which is exactly the part that must stay empty. A wheel, a donut chart
    /// and a progress ring are all this shape.
    Wedge {
        /// Centre of both arcs.
        center: P,
        /// Inner radius.
        inner: f32,
        /// Outer radius.
        outer: f32,
        /// Start angle in degrees.
        from: f32,
        /// End angle in degrees, turning the way the sign of `to - from` says
        /// (the same reading `arc` has), folded to `from + span` with `span`
        /// signed in `-360..360`.
        to: f32,
        /// Stroke and fill. `fill` paints the ring, `stroke` its outline.
        style: Style,
    },
    /// Axis-aligned rectangle with an optional corner radius.
    Rect {
        /// Lower-left corner.
        min: P,
        /// Upper-right corner.
        max: P,
        /// Corner radius, `0.0` for square corners.
        radius: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// A path built out of segments: what a rounded corner needs.
    ///
    /// The three simple variants stay for the shapes that are one thing —
    /// a polyline, one cubic, one arc. This one is "several of those joined",
    /// which is the only form a corner can be drawn in: four sides and four
    /// arcs is not four statements, it is one stroke with eight pieces.
    ///
    /// More than one subpath is what `paths` asks for: TikZ's one path with a
    /// move-to in the middle. It is the only way to fill a union of pieces
    /// once — two fills of two touching shapes leave a second layer of ink
    /// where they overlap.
    Path {
        /// The subpaths, in the order they are travelled.
        subpaths: Vec<Subpath>,
        /// Stroke and fill.
        style: Style,
    },
    /// Circle.
    Circle {
        /// Centre.
        center: P,
        /// Radius.
        r: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// Ellipse, with its own two half axes.
    ///
    /// Its own variant rather than a `Circle` with two radii: a circle has one
    /// number, and every consumer that asks for it (`meet`, the radius in a
    /// diagnostic) would have to decide which of the two it meant.
    Ellipse {
        /// Centre.
        center: P,
        /// Half the width.
        rx: f32,
        /// Half the height.
        ry: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// Run of text, set on its baseline.
    Text {
        /// Baseline point, on the anchor edge.
        pos: P,
        /// Which horizontal edge `pos` refers to.
        anchor: Anchor,
        /// The string.
        text: String,
        /// Font size in logical pixels.
        size: f32,
        /// Colour.
        color: Rgba,
        /// Which face the run is set in: prose, or the monospaced one for
        /// numbers and residues.
        face: Face,
        /// Which cut of that face: upright, bold, leaning, or both.
        ///
        /// This is what the words were *measured* in, not only what they look
        /// like: a bold run is wider, and a viewer that draws it in a face of
        /// its own still gets the positions the layout gave it.
        cut: Cut,
        /// How far the run is turned, in degrees counter-clockwise, about the
        /// middle of its own box. `0.0` for an upright run, which is almost
        /// every run: this is for labels that read along a radius.
        rotate: f32,
        /// The width this run was measured at, when another colour follows it
        /// on the same line.
        ///
        /// A line of several inks is laid out by adding up measured widths, so
        /// the position of the second colour is a claim about how wide the
        /// first one is. A viewer whose font is not the one those numbers came
        /// from draws the second word inside the first; SVG can be told the
        /// width instead (`textLength`), so the number travels with the run.
        /// `None` for a run that stands alone: its own width is nobody's move.
        text_length: Option<f32>,
    },
    /// Formula set by the math engine.
    ///
    /// `latex` is kept so the writer can ask the engine for the same box a
    /// second time; `metrics` is what the layout pass already measured, so
    /// nothing downstream has to typeset anything to place the box; `parts`
    /// is the same formula broken into drawable pieces, for renderers that
    /// position each glyph themselves (and for lighting one of them up).
    Math {
        /// Baseline point, on the anchor edge.
        pos: P,
        /// Which horizontal edge `pos` refers to.
        anchor: Anchor,
        /// LaTeX source, handed over verbatim.
        latex: String,
        /// Font size in logical pixels.
        size: f32,
        /// Colour.
        color: Rgba,
        /// Display or inline.
        style: MathStyle,
        /// Measured box.
        metrics: MathBox,
        /// Drawable pieces, in the formula's own frame.
        parts: Vec<MathPart>,
    },
    /// Named position. Draws nothing unless `dot` is set.
    Point {
        /// Location.
        pos: P,
        /// Name, for later references.
        name: String,
        /// Draw a small disc at the point.
        dot: bool,
        /// Stroke and fill, used only when `dot` is set.
        style: Style,
    },
    /// Items shown only inside a region: a `group clip=<名字>`.
    ///
    /// The region is geometry, in an item of its own, because the five kinds a
    /// region may take — a box, a circle, an ellipse, a polyline, a path — are
    /// already five items, and a second set of shapes to say the same thing
    /// would be a second thing to keep in step. Its ink is not drawn: only the
    /// outline is read, as the mask.
    Clip {
        /// The region. Only its geometry is used.
        region: Box<Item>,
        /// What is shown through it.
        items: Vec<Item>,
    },
}

/// Axis-aligned bounds of everything visible.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    /// Lower-left corner.
    pub min: P,
    /// Upper-right corner.
    pub max: P,
}

impl Default for Bounds {
    fn default() -> Self {
        Self::ORIGIN
    }
}

impl Bounds {
    /// Bounds of a single point.
    pub const fn point(p: P) -> Self {
        Self { min: p, max: p }
    }

    /// Where two bounds overlap, or `None` when they do not.
    ///
    /// A clip reports the overlap of what it holds and the region it is held
    /// in: a figure is as big as what it shows, not as big as what it hides.
    pub fn and(self, other: Bounds) -> Option<Self> {
        let min = P::new(self.min.x.max(other.min.x), self.min.y.max(other.min.y));
        let max = P::new(self.max.x.min(other.max.x), self.max.y.min(other.max.y));
        (min.x <= max.x && min.y <= max.y).then_some(Self { min, max })
    }

    /// Degenerate bounds at the origin, for `Figure::default`.
    pub const ORIGIN: Self = Self {
        min: P::new(0.0, 0.0),
        max: P::new(0.0, 0.0),
    };

    /// Grows the bounds so they contain `p`.
    pub fn include(&mut self, p: P) {
        self.min.x = self.min.x.min(p.x);
        self.min.y = self.min.y.min(p.y);
        self.max.x = self.max.x.max(p.x);
        self.max.y = self.max.y.max(p.y);
    }

    /// Width and height.
    pub fn size(&self) -> (f32, f32) {
        (self.max.x - self.min.x, self.max.y - self.min.y)
    }

    /// Grows the bounds by `pad` on every side: how far a stroke's ink reaches
    /// outside the geometry it was drawn on.
    pub fn grow(self, pad: f32) -> Self {
        Self {
            min: P::new(self.min.x - pad, self.min.y - pad),
            max: P::new(self.max.x + pad, self.max.y + pad),
        }
    }
}

/// What one name in a figure stands for.
///
/// A name is a place, and a closed shape is a place with eight more around it.
/// Keeping both in one table is the point: `(frame)` has one interpretation, and
/// two statements cannot quietly claim the same word
/// (`docs/HELIXLANG.md` §2.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// A `point`, or the center of a shape asked for by its bare name.
    Point(P),
    /// A named `rect` or `circle`, reduced to what its anchors need.
    Shape(Shape),
}

/// A named closed shape, as the nine anchors see it.
///
/// The frame is carried by vectors rather than by an angle, so a shape drawn
/// inside a turned, scaled `group` reports the anchors it actually has: `u` is
/// half of its own east edge, already in world space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// Middle of the shape, in world space.
    pub center: P,
    /// Half the shape's own width, as a world vector.
    pub u: (f32, f32),
    /// Half the shape's own height, as a world vector.
    pub v: (f32, f32),
    /// Which curve the border follows.
    pub kind: ShapeKind,
    /// Where the shape's baseline sits, as a fraction of `v` along it: `0.0` is
    /// the middle, negative is below.
    ///
    /// A fraction rather than a distance so a turned or scaled `group` carries
    /// it the way it carries `v`. A shape with no words has no baseline of its
    /// own, and answers `0.0` — its `base` is its middle, which is what PGF's
    /// `coordinate` shape does (`pgfmoduleshapes.code.tex:866`).
    pub base: f32,
    /// Where `mid` sits, in the same fraction: half a lower-case `x` above the
    /// baseline (`pgfmoduleshapes.code.tex:1025`).
    ///
    /// Its own field rather than a fixed shift from `base`: the `x` belongs to
    /// the face the words were set in, and the shape is not told which one that
    /// was. Equal to `base` when there are no words.
    pub mid: f32,
    /// The border's own angle, in degrees, read in the shape's frame and turned
    /// about the middle. TikZ's `shape border rotate`, which moves the border
    /// and leaves the words where they are
    /// (`pgfmanual-en-tikz-shapes.tex:690-700`). Zero for every border that is
    /// not a polygon, and for a polygon nobody turned.
    pub tilt: f32,
}

/// The borders a named shape can have.
///
/// A box and an ellipse are both `|u|` by `|v|` around the centre, but the ray
/// leaves them at different places: a box at `max(|α|, |β|) = 1`, an ellipse at
/// `α² + β² = 1`. A circle is the ellipse with `|u| = |v|`; it stays its own
/// arm because a circle has one radius, which `meet` and the diagnostics ask
/// for and an ellipse cannot answer.
///
/// A diamond, a triangle, a dart and a trapezium are polygons, and are told
/// apart only by [`ShapeKind::polygon`]. The first three are inscribed in the
/// box; the trapezium's bottom edge is wider than it (see [`poly`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShapeKind {
    /// Four straight sides.
    Box,
    /// Round, with a single radius.
    Circle,
    /// Round, with two half axes.
    Ellipse,
    /// Four sides through the middle of each side of the box: a rhombus.
    Diamond,
    /// Three sides: the middle of the top side, and both lower corners.
    Triangle,
    /// Four sides with one of them folded in: the point east, the two tails
    /// west, and a notch between them.
    Dart,
    /// Four sides, the top one the box's width and the bottom one wider: both
    /// sides lean out at 60°.
    Trapezium,
}

/// Half of PGF's `dart tail angle`, which is 135° (`pgflibraryshapes.geometric.code.tex:3001`).
pub const DART_TAIL_HALF: f32 = 67.5;

/// PGF's `trapezium left angle` and `trapezium right angle`, both 60° by default
/// (`pgflibraryshapes.geometric.code.tex:930-936`).
pub const TRAPEZIUM_ANGLE: f32 = 60.0;

/// The polygon a border follows, as multiples of the two half-axes.
///
/// Clockwise from the top, and every vertex inscribed in the box: the diamond's
/// are its four side midpoints, the triangle's are the middle of the top side
/// and the two lower corners, the dart's are the middle of the east side, the
/// two west corners, and a notch between them. A triangle's apex angle is
/// therefore `2·atan(width / (2·height))`, which a box grown around words
/// fixes at 60° — the angle TikZ's `isosceles triangle` opens at by default.
/// Empty for the borders that are not polygons.
///
/// The trapezium is the one border wider than its box: its top edge is the
/// box's width and its two sides lean out at [`TRAPEZIUM_ANGLE`], so the bottom
/// runs from `-1 - ext` to `1 + ext`. TikZ builds the shape the same way —
/// `leftextension` is `2·half height·cot(angle)`, added to the lower corners
/// and not to the upper ones (`:1008-1012`, `:1120-1146`) — and the words' box
/// is the top edge, which is why its bottom hangs outside it.
///
/// `ratio` is the box's half-height over its half-width. The dart reads it
/// for its notch, which is a fraction of the **height**, so the same tail angle
/// cuts deeper into a tall box than into a wide one; the trapezium reads it for
/// the same reason, its extensions being fractions of the height too. `tilt` is
/// the border's own angle (degrees), turned in the shape's frame about the
/// middle — which is a rotation of (multiples × the two axis lengths), not of
/// the multiples themselves, and turned back afterwards.
pub fn poly(kind: ShapeKind, half: (f32, f32), tilt: f32) -> ([(f32, f32); 4], usize) {
    let ratio = if half.0 != 0.0 && half.1 != 0.0 {
        half.1 / half.0
    } else {
        1.0
    };
    let (mut pts, n) = kind.polygon(ratio);
    if tilt == 0.0 || half.0 == 0.0 || half.1 == 0.0 {
        return (pts, n);
    }
    let (sin, cos) = tilt.to_radians().sin_cos();
    for p in &mut pts[..n] {
        let (x, y) = (p.0 * half.0, p.1 * half.1);
        *p = ((x * cos - y * sin) / half.0, (x * sin + y * cos) / half.1);
    }
    (pts, n)
}

impl ShapeKind {
    /// Whether the border is a polygon rather than a box or a curve.
    pub fn is_polygon(self) -> bool {
        matches!(
            self,
            Self::Diamond | Self::Triangle | Self::Dart | Self::Trapezium
        )
    }

    /// The polygon this border follows, before any border turn.
    pub fn polygon(self, ratio: f32) -> ([(f32, f32); 4], usize) {
        match self {
            Self::Diamond => ([(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)], 4),
            Self::Triangle => ([(0.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (0.0, 0.0)], 3),
            Self::Dart => {
                // PGF's dart points east: the point is the middle of the east
                // side, the two tails are the west corners, and the notch is
                // `cot(tail angle / 2)` half-heights in from the west side
                // (`libraries/shapes/pgflibraryshapes.geometric.code.tex:3108-3126`,
                // `:3168-3178`). TikZ builds the shape around the words' frame,
                // where the tail angle also fixes the length; here the box is
                // written, so it fixes only the notch and the point's angle
                // follows from the box.
                let notch = ratio / DART_TAIL_HALF.to_radians().tan();
                (
                    [(1.0, 0.0), (-1.0, -1.0), (-1.0 + notch, 0.0), (-1.0, 1.0)],
                    4,
                )
            }
            Self::Trapezium => {
                // `left extension` is `2·half height·cot(angle)`, so in half
                // widths it is `2·ratio·cot`: the same 60° side cuts a wider
                // base out of a tall box than out of a short one.
                let ext = 2.0 * ratio / TRAPEZIUM_ANGLE.to_radians().tan();
                (
                    [
                        (-1.0, 1.0),
                        (1.0, 1.0),
                        (1.0 + ext, -1.0),
                        (-1.0 - ext, -1.0),
                    ],
                    4,
                )
            }
            _ => ([(0.0, 0.0); 4], 0),
        }
    }

    /// Where a ray through the centre leaves the polygon, as multiples of the
    /// two half-axes.
    ///
    /// The ray is a direction in the same multiples: `(1, 0)` is the box's east
    /// edge, `(1, 1)` its north-east corner. A box answers `(1, 1)` with the
    /// corner itself; a diamond answers with the middle of its north-east side
    /// — the same place PGF's `north east` anchor names
    /// (`pgflibraryshapes.geometric.code.tex:298-302`) — and a triangle with
    /// wherever its slant happens to be. A ray that hits nothing answers the
    /// centre, which is what a ray of no length asks for.
    pub fn reach(pts: &[(f32, f32)], dir: (f32, f32)) -> (f32, f32) {
        Self::leave(pts, (0.0, 0.0), dir).unwrap_or((0.0, 0.0))
    }

    /// Where a ray from `from` in `dir` leaves the polygon, or `None` for one
    /// that meets no edge.
    ///
    /// The first edge it crosses, so a ray that starts inside a notched border
    /// leaves through the notch's side and not through the far one. Used by
    /// [`ShapeKind::reach`] for a ray from the middle, and by a shape's baseline
    /// words, which travel sideways from a point on the baseline rather than
    /// from the middle (PGF's `base east` on a trapezium is the border point
    /// reached from the basepoint, `pgflibraryshapes.geometric.code.tex:1337`).
    pub fn leave(
        pts: &[(f32, f32)],
        from: (f32, f32),
        dir: (f32, f32),
    ) -> Option<(f32, f32)> {
        let (dx, dy) = dir;
        let mut best = f32::INFINITY;
        for (i, p) in pts.iter().enumerate() {
            let q = pts[(i + 1) % pts.len()];
            let (ex, ey) = (q.0 - p.0, q.1 - p.1);
            // `from + t·dir = p + s·e`, solved for `t` first by crossing both
            // sides with the edge, then for `s` by crossing with the ray.
            let den = dx * ey - dy * ex;
            if den.abs() < 1e-9 {
                continue;
            }
            let (fx, fy) = (p.0 - from.0, p.1 - from.1);
            let t = (fx * ey - fy * ex) / den;
            if t <= 0.0 {
                continue;
            }
            let s = if ex.abs() > ey.abs() {
                (from.0 + t * dx - p.0) / ex
            } else {
                (from.1 + t * dy - p.1) / ey
            };
            if !(-1e-6..=1.0 + 1e-6).contains(&s) {
                continue;
            }
            best = best.min(t);
        }
        if best.is_finite() {
            Some((from.0 + best * dx, from.1 + best * dy))
        } else {
            None
        }
    }

    /// Whether a point given in the same multiples is inside the polygon.
    ///
    /// The crossing number, not a sign test: a dart would need the one and the
    /// other kinds are convex only by accident. Used to ask whether words fit.
    pub fn holds(pts: &[(f32, f32)], p: (f32, f32)) -> bool {
        if pts.is_empty() {
            return false;
        }
        let mut inside = false;
        for (i, a) in pts.iter().enumerate() {
            let b = pts[(i + 1) % pts.len()];
            if (a.1 > p.1) != (b.1 > p.1) {
                let x = a.0 + (p.1 - a.1) * (b.0 - a.0) / (b.1 - a.1);
                if p.0 < x {
                    inside = !inside;
                }
            }
        }
        inside
    }
}

impl Shape {
    /// The point one anchor names, or `None` for a word that is not an anchor.
    ///
    /// The nine words are the compass points and `center`, spelled with
    /// underscores because a coordinate may not contain a space.
    /// Where a ray from the centre along `dir` leaves the shape.
    ///
    /// TikZ trims every path that names a node to that node's border
    /// (`\pgfpointshapeborder`), which is what makes `(a) -- (b)` look like two
    /// boxes joined instead of two centres joined. A box is met where the ray
    /// crosses one of its sides; a circle where it crosses the rim.
    ///
    /// The direction is the path's **own** — the way it is travelling when it
    /// arrives — not the way to the other end. For a straight line the two are
    /// the same thing; for a bent one they are not, and using the chord leaves
    /// the arrow stabbing the shape at 45° when it should graze it
    /// (`tikzlibrarytopaths.code.tex:252-345`).
    pub fn border_dir(&self, dir: (f32, f32)) -> P {
        let (dx, dy) = dir;
        let len = (dx * dx + dy * dy).sqrt();
        if len == 0.0 {
            return self.center;
        }
        match self.kind {
            ShapeKind::Circle => {
                let r = (self.u.0 * self.u.0 + self.u.1 * self.u.1).sqrt();
                return P::new(
                    self.center.x + dx / len * r,
                    self.center.y + dy / len * r,
                );
            }
            ShapeKind::Ellipse => {
                // `d = α·u + β·v`, and the border is `α² + β² = 1`: the ray
                // `t·d` leaves at `t = 1 / hypot(α, β)`. With `|u| = |v| = r`
                // this is the circle formula, but the circle keeps its own arm
                // so its bytes do not move.
                let det = self.u.0 * self.v.1 - self.u.1 * self.v.0;
                if det.abs() < 1e-9 {
                    return self.center;
                }
                let a = (dx * self.v.1 - dy * self.v.0) / det;
                let b = (self.u.0 * dy - self.u.1 * dx) / det;
                let t = 1.0 / (a * a + b * b).sqrt();
                return P::new(self.center.x + dx * t, self.center.y + dy * t);
            }
            ShapeKind::Diamond
            | ShapeKind::Triangle
            | ShapeKind::Dart
            | ShapeKind::Trapezium => {
                // The ray, read in the shape's own frame: `a` and `b` are the
                // multiples of the two half-axes it is made of.
                let uu = self.u.0 * self.u.0 + self.u.1 * self.u.1;
                let vv = self.v.0 * self.v.0 + self.v.1 * self.v.1;
                if uu < 1e-12 || vv < 1e-12 {
                    return self.center;
                }
                let a = (dx * self.u.0 + dy * self.u.1) / uu;
                let b = (dx * self.v.0 + dy * self.v.1) / vv;
                let (pts, n) = self.poly();
                let (fx, fy) = ShapeKind::reach(&pts[..n], (a, b));
                return self.own(fx, fy);
            }
            ShapeKind::Box => {}
        }
        // In the shape's own frame the box is |α|, |β| ≤ 1 around the centre, so
        // the ray reaches a side when max(|α|, |β|) = 1: dividing the offset by
        // that factor puts it on the border.
        let det = self.u.0 * self.v.1 - self.u.1 * self.v.0;
        if det.abs() < 1e-9 {
            return self.center;
        }
        let a = (dx * self.v.1 - dy * self.v.0) / det;
        let b = (self.u.0 * dy - self.u.1 * dx) / det;
        let reach = a.abs().max(b.abs());
        if reach == 0.0 {
            return self.center;
        }
        P::new(self.center.x + dx / reach, self.center.y + dy / reach)
    }

    /// The same, for a ray aimed at a point: `border(at + dir)`.
    pub fn border(&self, toward: P) -> P {
        self.border_dir((toward.x - self.center.x, toward.y - self.center.y))
    }

    /// Where a step written with direction words starts: `(r right 90)`.
    ///
    /// One word names a side, and a side is answered like any other ray, so
    /// `(r left 0)` is `(r.west)`. Two words name a **corner**, and on a box a
    /// corner is a place, not where the diagonal ray happens to cross a side:
    /// PGF's rectangle anchors are the corners themselves
    /// (`tex/generic/pgf/modules/pgfmoduleshapes.code.tex:1065`), so
    /// `(r right above 0)` and `(r.north_east)` have to be one point. A 70×50
    /// box is the case that shows it — the 45° ray leaves the top side 10 pixels
    /// left of the corner. A round shape has no corner to stand on, so there the
    /// ray leaves the curve, which is what `(c.north_east)` does too.
    pub fn step_edge(&self, dir: (f32, f32)) -> P {
        if self.kind == ShapeKind::Box {
            // Cosines, not dot products: a box turned a quarter turn has its
            // axis vector a hair off zero, and `right` must still be a side.
            let (ux, uy) = unit(self.u);
            let (vx, vy) = unit(self.v);
            let a = dir.0 * ux + dir.1 * uy;
            let b = dir.0 * vx + dir.1 * vy;
            if a.abs() > 1e-4 && b.abs() > 1e-4 {
                return P::new(
                    self.center.x + a.signum() * self.u.0 + b.signum() * self.v.0,
                    self.center.y + a.signum() * self.u.1 + b.signum() * self.v.1,
                );
            }
        }
        self.border_dir(dir)
    }

    /// The direction a ray at `deg` travels, in world space.
    ///
    /// The angle is read in the shape's **own** frame: `90` is toward the top of
    /// the shape however the shape is turned, so a box in a turned `group`
    /// answers `30` where its `east` side has turned to.
    pub fn dir_at(&self, deg: f32) -> (f32, f32) {
        let (sin, cos) = deg.to_radians().sin_cos();
        let (ux, uy) = unit(self.u);
        let (vx, vy) = unit(self.v);
        let (dx, dy) = (cos * ux + sin * vx, cos * uy + sin * vy);
        let len = (dx * dx + dy * dy).sqrt();
        if len == 0.0 {
            (1.0, 0.0)
        } else {
            (dx / len, dy / len)
        }
    }

    /// Where a ray at `deg` (in the shape's own frame) leaves the border.
    pub fn border_at(&self, deg: f32) -> P {
        let (dx, dy) = self.dir_at(deg);
        self.border_dir((dx, dy))
    }

    /// One of the nine anchor words, or an angle: `(a.north)`, `(a.30)`.
    ///
    /// An angle means the place a ray at that angle leaves the border, which is
    /// TikZ's unnamed node anchor (`\pgfpointborderrectangle`). The ray is read
    /// in the shape's **own** frame — `u` and `v` are its half-axes — so a box
    /// inside a turned `group` has `a.30` turned with it, exactly as `a.north`
    /// is.
    pub fn anchor(&self, word: &str) -> Option<P> {
        if let Ok(deg) = word.parse::<f32>() {
            return Some(self.border_at(deg));
        }
        // The words that name a corner or a side of a trapezium: its own eight,
        // which name edges rather than rays, so neither `sign` nor the ray
        // table can hold them.
        if self.kind == ShapeKind::Trapezium
            && let Some((edge, corner)) = Shape::trapezium_word(word)
        {
            let (pts, n) = self.poly();
            let a = pts[edge % n];
            let p = if corner {
                a
            } else {
                let b = pts[(edge + 1) % n];
                ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
            };
            return Some(self.own(p.0, p.1));
        }
        // The words that name a line come next: their height in the shape's
        // own frame is a fraction, not a sign, so `Shape::sign` cannot hold
        // them.
        if let Some(sx) = Shape::base_sign(word) {
            return Some(self.line_end(sx, self.base));
        }
        if let Some(sx) = Shape::mid_sign(word) {
            return Some(self.line_end(sx, self.mid));
        }
        let (sx, sy) = Shape::sign(word)?;
        // A polygon's compass words are all on its slanted border, so each of
        // them is the ray it names: a triangle's `east` is where the horizontal
        // ray leaves the slant, not the right edge of the box. PGF spells those
        // anchors that way too (`pgf@anchor@isosceles triangle@border`).
        if self.kind.is_polygon() {
            return Some(self.border_dir((
                sx * self.u.0 + sy * self.v.0,
                sx * self.u.1 + sy * self.v.1,
            )));
        }
        if sx == 0.0 || sy == 0.0 {
            return Some(self.own(sx, sy));
        }
        // A diagonal word is the box's corner, and on a round shape the corner
        // is outside the curve: what it names there is the place the ray toward
        // that corner leaves the border. PGF writes the same anchor as
        // `0.707107 · (half axis, half axis)` for both its circle and its
        // ellipse (`pgfmoduleshapes.code.tex:1286`,
        // `pgflibraryshapes.geometric.code.tex:148`), which is this point.
        if self.kind == ShapeKind::Box {
            return Some(self.own(sx, sy));
        }
        Some(
            self.border_dir((
                sx * self.u.0 + sy * self.v.0,
                sx * self.u.1 + sy * self.v.1,
            )),
        )
    }

    /// A point of the shape's own frame, `(sx, sy)` being the multiples of the
    /// two half-axes that reach it. Both half-axes are world vectors, so a
    /// turned shape answers with turned points.
    fn own(&self, sx: f32, sy: f32) -> P {
        P::new(
            self.center.x + sx * self.u.0 + sy * self.v.0,
            self.center.y + sx * self.u.1 + sy * self.v.1,
        )
    }

    /// The end of a word that names the baseline or the midline: `base`,
    /// `base_east`, `mid_east` and the rest.
    ///
    /// On a polygon the end is where a horizontal ray from that line leaves the
    /// border, which is what PGF's `base east` is on an isosceles triangle, a
    /// dart and a trapezium (`pgflibraryshapes.geometric.code.tex:2225`,
    /// `:3377`, `:1337`); on a box, a circle and an ellipse it is the
    /// box's own edge at that height, as PGF's rectangle and circle write it
    /// (`pgfmoduleshapes.code.tex:1064`, `:1273`).
    fn line_end(&self, sx: f32, h: f32) -> P {
        if sx != 0.0 && self.kind.is_polygon() {
            let (pts, n) = self.poly();
            if let Some((x, y)) = ShapeKind::leave(&pts[..n], (0.0, h), (sx, 0.0)) {
                return self.own(x, y);
            }
        }
        self.own(sx, h)
    }

    /// The eight words only a trapezium answers with, as an edge of its border:
    /// `true` for a corner, `false` for the middle of the side leaving that
    /// corner. The order is the border's own, clockwise from the top-left
    /// (`ShapeKind::polygon`).
    fn trapezium_word(word: &str) -> Option<(usize, bool)> {
        Some(match word {
            "top_left_corner" => (0, true),
            "top_right_corner" => (1, true),
            "bottom_right_corner" => (2, true),
            "bottom_left_corner" => (3, true),
            "top_side" => (0, false),
            "right_side" => (1, false),
            "bottom_side" => (2, false),
            "left_side" => (3, false),
            _ => return None,
        })
    }

    /// The border's polygon, in the same multiples, with the border's own angle
    /// folded in.
    ///
    /// The two half-axes are its two lengths; [`poly`] needs the box's, not the
    /// turned ones, because a turn does not change how tall the box is.
    fn poly(&self) -> ([(f32, f32); 4], usize) {
        let half = (
            (self.u.0 * self.u.0 + self.u.1 * self.u.1).sqrt(),
            (self.v.0 * self.v.0 + self.v.1 * self.v.1).sqrt(),
        );
        poly(self.kind, half, self.tilt)
    }

    /// The baseline words, as the multiple of the width they sit at: `base` is
    /// `0`, `base_west` is `-1`, `base_east` is `1`. Their height is the
    /// shape's own [`Shape::base`].
    pub fn base_sign(word: &str) -> Option<f32> {
        Some(match word {
            "base" => 0.0,
            "base_west" => -1.0,
            "base_east" => 1.0,
            _ => return None,
        })
    }

    /// The `mid` words, the same way: `mid` is `0`, `mid_west` is `-1`,
    /// `mid_east` is `1`. Their height is [`Shape::mid`].
    pub fn mid_sign(word: &str) -> Option<f32> {
        Some(match word {
            "mid" => 0.0,
            "mid_west" => -1.0,
            "mid_east" => 1.0,
            _ => return None,
        })
    }

    /// Where a word sits on the shape, as a multiple of each half-axis:
    /// `west` is `(-1, 0)`, `north_east` is `(1, 1)`, `center` is `(0, 0)`.
    ///
    /// The same table serves both readers of an anchor — a coordinate asking for
    /// a point, and a `rect` asking which of its corners is the one it is hung
    /// by (`docs/DESIGN.md`) — so the two can never disagree.
    pub fn sign(word: &str) -> Option<(f32, f32)> {
        Some(match word {
            "center" => (0.0, 0.0),
            "north" => (0.0, 1.0),
            "south" => (0.0, -1.0),
            "east" => (1.0, 0.0),
            "west" => (-1.0, 0.0),
            "north_east" => (1.0, 1.0),
            "north_west" => (-1.0, 1.0),
            "south_east" => (1.0, -1.0),
            "south_west" => (-1.0, -1.0),
            _ => return None,
        })
    }

    /// The box that contains every corner of the shape.
    ///
    /// Four corners rather than the four compass anchors: a shape that a
    /// `group` has turned has its anchors on the middle of its edges, and the
    /// box through those cuts its corners off. A `fit` frame has to cover, so
    /// it takes the corners and accepts the extra room (`docs/DESIGN.md`).
    ///
    /// A polygon's vertices are its box's edges, so the same four corners hold
    /// it, with room to spare at the two that the polygon cuts off — until a
    /// turned border leaves them behind, or a trapezium's bottom hangs outside
    /// the box, and then the border itself is what has to be covered.
    pub fn extent(&self) -> Bounds {
        if self.kind.is_polygon()
            && (self.tilt != 0.0 || self.kind == ShapeKind::Trapezium)
        {
            let pts = self.outline();
            let mut b = Bounds {
                min: pts[0],
                max: pts[0],
            };
            for p in &pts[1..] {
                b.min.x = b.min.x.min(p.x);
                b.min.y = b.min.y.min(p.y);
                b.max.x = b.max.x.max(p.x);
                b.max.y = b.max.y.max(p.y);
            }
            return b;
        }
        let dx = self.u.0.abs() + self.v.0.abs();
        let dy = self.u.1.abs() + self.v.1.abs();
        Bounds {
            min: P::new(self.center.x - dx, self.center.y - dy),
            max: P::new(self.center.x + dx, self.center.y + dy),
        }
    }

    /// The polygon a named shape's border follows, as world points.
    ///
    /// Empty for a border that is not a polygon. The points are at the size the
    /// anchors answer with, which is where a clip cuts (`region_of_shape`); the
    /// ink a `rect` draws is at the written size, which `docs/DESIGN.md` keeps
    /// apart from the anchors' one.
    pub fn outline(&self) -> Vec<P> {
        let (pts, n) = self.poly();
        pts[..n].iter().map(|&(sx, sy)| self.own(sx, sy)).collect()
    }
}

/// A half-axis as a direction: the shape's own x or y, with the length dropped.
///
/// A shape squeezed flat on that axis has no direction there, and says so with
/// `(0, 0)` — a zero vector contributes nothing to the sum, which is the
/// honest answer for a box of no height asked for `a.90`.
fn unit(v: (f32, f32)) -> (f32, f32) {
    let len = (v.0 * v.0 + v.1 * v.1).sqrt();
    if len == 0.0 {
        (0.0, 0.0)
    } else {
        (v.0 / len, v.1 / len)
    }
}

/// The words an anchor may be, for the "did you mean" hint.
pub const ANCHORS: [&str; 15] = [
    "center",
    "north",
    "south",
    "east",
    "west",
    "north_east",
    "north_west",
    "south_east",
    "south_west",
    "base",
    "base_west",
    "base_east",
    "mid",
    "mid_west",
    "mid_east",
];

impl Place {
    /// Where the name sits when no anchor is named: a point's position, or a
    /// shape's middle. `(frame)` therefore means `(frame.center)`.
    pub fn at(&self) -> P {
        match self {
            Place::Point(p) => *p,
            Place::Shape(s) => s.center,
        }
    }
}

/// One piece of an [`Item::Path`], after its start point.
///
/// Deliberately two kinds and no arc: a rounded corner is a cubic with the
/// classic handle (`κ = 4/3·tan π/8`), which is what TikZ draws too, and an arc
/// here would need a second spelling of the same curve. A path that truly needs
/// an arc waits for a figure that asks for one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    /// Straight on to this point.
    Line(P),
    /// Cubic Bézier to `to`.
    Curve {
        /// First control point.
        c1: P,
        /// Second control point.
        c2: P,
        /// End point.
        to: P,
    },
}

/// One continuous run of an [`Item::Path`].
///
/// A path of one subpath is a stroke from its start to its last point. Two or
/// more are the pieces of one stroke that do not touch: the pen lifts between
/// them, and the fill still counts the whole as one face, which is the point.
#[derive(Clone, Debug, PartialEq)]
pub struct Subpath {
    /// Where this run starts.
    pub start: P,
    /// The segments after it.
    pub segs: Vec<Seg>,
    /// Whether the last point joins `start`.
    pub closed: bool,
}

impl Subpath {
    /// A run from its start, its segments and whether it closes.
    pub fn new(start: P, segs: Vec<Seg>, closed: bool) -> Self {
        Self {
            start,
            segs,
            closed,
        }
    }
}

impl Item {
    /// A path of one subpath, which is what every statement but `paths` draws.
    pub fn path(start: P, segs: Vec<Seg>, closed: bool, style: Style) -> Self {
        Item::Path {
            subpaths: vec![Subpath::new(start, segs, closed)],
            style,
        }
    }

    /// The style this item is drawn with, for the items that have one.
    ///
    /// One table, two readers: the compiler asks it which paths an arrow or a
    /// shadow belongs to, and the writer asks it whether the item hides behind
    /// a fading's mask.
    pub fn style(&self) -> Option<&Style> {
        match self {
            Item::Line { style, .. }
            | Item::Curve { style, .. }
            | Item::Arc { style, .. }
            | Item::Wedge { style, .. }
            | Item::Rect { style, .. }
            | Item::Path { style, .. }
            | Item::Circle { style, .. }
            | Item::Ellipse { style, .. } => Some(style),
            _ => None,
        }
    }

    /// [`Item::style`], to write through.
    pub fn style_mut(&mut self) -> Option<&mut Style> {
        match self {
            Item::Line { style, .. }
            | Item::Curve { style, .. }
            | Item::Arc { style, .. }
            | Item::Wedge { style, .. }
            | Item::Rect { style, .. }
            | Item::Path { style, .. }
            | Item::Circle { style, .. }
            | Item::Ellipse { style, .. } => Some(style),
            _ => None,
        }
    }
}

/// A compiled figure.
#[derive(Clone, Debug)]
pub struct Figure {
    /// Drawing order: later items sit on top.
    pub items: Vec<Item>,
    /// Named places — points and the shapes that carry anchors — kept for tests
    /// and for callers that need to line things up.
    pub names: BTreeMap<String, Place>,
    /// The picture's frame: the bounds of every visible item, or the box a
    /// `bbox` statement wrote down, cut on the sides a `trim` statement names.
    ///
    /// Usually just the ink. The two exceptions are the author's, so this is
    /// the field the SVG `viewBox` and `Figure::size()` both read.
    pub bounds: Bounds,
    /// Where a new layer begins, as indices into `items`. Ascending, never 0.
    ///
    /// A layer is a stack of items that has to be drawn as a unit against
    /// everything outside it — a grid under the bars, a rule over them. The
    /// figure does not say at what depth each layer sits: that is the caller's
    /// knowledge, because only the caller knows what shares the figure with the
    /// drawing. Empty for a file that never says `layer`, which is
    /// almost every file.
    pub splits: Vec<usize>,
    /// The numbers the file defined for itself, by the name it gave them.
    ///
    /// `let ring0_in = $( 0.100 * $radius );` is a decision the *drawing* made:
    /// where a band starts, how tall a row is. A caller that has to agree with
    /// the picture — a hit test on a wheel, say — should ask the picture rather
    /// than keep a second copy of the number, so the table comes back with the
    /// figure. Only this file's own `let`s are here: the font's metrics and the
    /// caller's bag are not the page's, and a caller reading one back would be
    /// reading its own handwriting.
    pub lets: BTreeMap<String, crate::vars::Var>,
    /// The face every run in this figure was measured in.
    ///
    /// The bounds and any later width are read in it, so the drawing and its
    /// measurements never disagree about how wide a word is.
    pub font: Arc<Font>,
}

impl Default for Figure {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            names: BTreeMap::new(),
            bounds: Bounds::default(),
            splits: Vec::new(),
            lets: BTreeMap::new(),
            font: Font::builtin_arc(),
        }
    }
}

impl Figure {
    /// Wide and tall the figure is, in logical pixels.
    pub fn size(&self) -> (f32, f32) {
        self.bounds.size()
    }

    /// The number the file bound to `name` for itself, if it bound one.
    ///
    /// A caller that asks for a name the file never defined — or defined as a
    /// run of them, or as a word — gets `None` and has to decide what that
    /// means. It is deliberately not a panic and not a zero: a missing number
    /// is the caller's assumption being wrong, and only the caller can say
    /// whether that is a build bug or a state the figure may be in.
    pub fn number(&self, name: &str) -> Option<f64> {
        match self.lets.get(name) {
            Some(crate::vars::Var::Num(n)) => Some(*n),
            _ => None,
        }
    }

    /// The drawing cut into layers, back to front.
    ///
    /// One slice for a file with no `layer` statements, so a caller that does
    /// not care about layers can keep treating the figure as one stack.
    pub fn layers(&self) -> Vec<&[Item]> {
        let mut out = Vec::with_capacity(self.splits.len() + 1);
        let mut from = 0;
        for &at in &self.splits {
            out.push(&self.items[from..at]);
            from = at;
        }
        out.push(&self.items[from..]);
        out
    }
}
