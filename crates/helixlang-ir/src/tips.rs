//! Arrowhead shapes, dimensions and endpoint decorations.

use super::Rgba;
use std::sync::Arc;
/// Half the width of the default head, as a fraction of its length.
///
/// A head shape has two numbers, this one and [`head_len`], and since every
/// named tip is sized by its library declaration they now belong to the one
/// head that has no name: `arrow="end"`, made by [`crate::Tip::head`]. The
/// `0.42` was chosen when the first renderer was written — the one looked at
/// most often — not a number a spec dictates.
pub const ARROW_HEAD_HALF: f32 = 0.42;

/// How long the default head is on a stroke of this width: `6 + 2·width`, a
/// little longer than the stroke is wide so the head still reads on a thick
/// line.
pub fn head_len(width: f32) -> f32 {
    6.0 + 2.0 * width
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
/// (`<<<->>>`). Each populated end stores one fixed-size array.
pub const MAX_TIPS: usize = 4;

/// The shape of one arrow tip, before any of its keys are applied.
///
/// TikZ calls these "arrow tip kinds" and keeps a table of about thirty of them
/// in `arrows.meta`; this is the subset the manual's chapter on arrows actually
/// draws pictures with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TipKind {
    /// A barbed `>`: two curved strokes meeting at the tip, no fill. TikZ's
    /// `to`, drawn as the library's own declaration does.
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
    /// Two arcs that meet in a cusp behind the line's end, `arc=` degrees of
    /// each: TikZ's `Hooks`.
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
    /// Measure to the backmost point with `mode="flex_full"` (TikZ's `flex'`).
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
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TipFill {
    /// Draw only the outline with `fill="none"`.
    Open,
    /// Use the tip's ink, the default `fill="stroke"`.
    Ink,
    /// Filled with a colour of its own.
    Colour(Rgba),
    /// Use the path fill with `fill="path"` (TikZ's `fill=pgffillcolor`).
    /// A path with no fill supplies the tip's ink instead.
    Path,
}

/// One arrow tip, with every size already in pixels.
///
/// Arrow dimensions are resolved at compile time, where the stroke width is known,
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
    /// The multiple of [`Tip::length`] that width is made of: TikZ's `width'`
    /// as the tip's defaults write it (`Stealth` is `+0pt .75`).
    ///
    /// Zero when the width does not follow the length — a barb's, a cap's,
    /// which are the line's own width — so a `length=` leaves those alone.
    /// `tips.rs` reads it in `apply` to give a new length its width
    /// (`pgfmanual-en-tikz-arrows.tex:450-458`).
    pub width_of: f32,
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
    /// `arrow=tip("to")` here.
    ///
    /// It shares [`TipKind::Triangle`]'s outline and nothing else: its apex is
    /// `2·atan(0.42)`, about 45.6°, where the tip the library names is 60°, and
    /// its width follows its length (`width_of` is `0.84`) where that one's is
    /// set by its `angle` walk. The two are not spellings of one tip; the
    /// reason is in `docs/DESIGN.md`, under「默认那一支」.
    pub fn head(width: f32) -> Self {
        let length = head_len(width);
        Self {
            kind: TipKind::Triangle,
            length,
            tipend: 0.0,
            width: 2.0 * length * ARROW_HEAD_HALF,
            width_of: 2.0 * ARROW_HEAD_HALF,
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

    pub fn geometry_is_finite(&self) -> bool {
        [
            self.length,
            self.tipend,
            self.width,
            self.width_of,
            self.inset,
            self.line,
            self.slant,
            self.arc,
            self.sep,
        ]
        .iter()
        .all(|value| value.is_finite())
            && match self.mode {
                TipMode::Quick | TipMode::Bend => true,
                TipMode::Flex(amount) | TipMode::FlexPrime(amount) => amount.is_finite(),
            }
    }

    /// An invisible spacer in a stack of tips.
    pub const SPACE: Self = Self {
        kind: TipKind::Space,
        length: 0.0,
        tipend: 0.0,
        width: 0.0,
        width_of: 0.0,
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
    /// A tip may bring its own (`line_width` or `line_ratio`), and an open one that brings
    /// none is drawn with the path's width. A closed tip with no pen of its
    /// own is filled without a stroke.
    pub fn pen(&self, width: f32) -> f32 {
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
    /// Three kinds do: the old barb, whose round join reaches half a pen past
    /// its point; the bar, the bracket and the hook, which are strokes laid
    /// across the point, so half a pen of them lies in front (`:265-283`); and
    /// the two heads drawn as a stroked curve, which reach out the same way.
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
            // A round join has no miter to reach out with; TikZ's barb asks for
            // half a pen there (`basiclayer/pgfcorearrows.code.tex:1157-1158`),
            // and `join="miter"` turns the cusp into a miter.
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

    /// How far a hook reaches in front of its cusp.
    ///
    /// The whole length for every arc the manual draws pictures of; a shallower
    /// one does not reach the ellipse's widest point, and the library pulls its
    /// tip end back to `sin(arc)` of the length there
    /// (`libraries/pgflibraryarrows.meta.code.tex:262-267`).
    pub fn hook_reach(&self) -> f32 {
        if self.arc < 90.0 {
            (self.length * self.arc.to_radians().sin()).max(0.0)
        } else {
            self.length
        }
    }

    /// How much of the line this tip swallows, from its own point backwards.
    ///
    /// TikZ gives each kind its own line end: the place a line has to stop so
    /// that the tip's own ink covers it (`basiclayer/pgfcorearrows.code.tex:77-78`).
    /// There is no one formula. The old barb's line stops a fifth of the head
    /// behind its point, at the frame the library draws it in
    /// (`basiclayer/pgfcorearrows.code.tex:1143-1169`); a bar and a bracket
    /// stop a quarter width behind theirs, under the stroke (`:462`); a
    /// notched tip stops behind the notch by the miter its reentrant
    /// corner leaves there, less a quarter width (`:975`); the kite stops at its
    /// tail point, which the same kind of miter puts `yc` forward of the back
    /// (`:1112-1114`); a closed round end keeps half a width of its rim
    /// (`:1230-1232`); `Latex`'s back edge is a pen width forward of its length
    /// (`:842-847`); the hook's cusp keeps a quarter width, and nothing at all
    /// when there is only one arc to meet (`:285-289`); and
    /// `Implies` gives up the tip end `2.06a + .5b` through [`Tip::lead`] and
    /// cuts nothing beyond it (`:757-790`).
    ///
    /// Every kind answers, filled or open. A filled tip covers the line's end
    /// where the outline is wider than the stroke, but not at its own point,
    /// where the outline is nought wide: a line drawn up to that point is a
    /// square end standing in the tip's notch, whichever colour the two are.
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
            // The old barb is drawn around the line's end: its ink front lands
            // on the end and its point sits half a pen inside, while the line
            // stops at the frame the library draws the barb in — a fifth of
            // the length back from the point (`0.75t` of `3.75t`,
            // `basiclayer/pgfcorearrows.code.tex:1143-1169`).
            TipKind::To => 0.2 * self.length,
            // The bar is drawn across the path's own end and the line stops
            // just behind it, under the stroke (`:462`).
            TipKind::Bar | TipKind::Bracket => 0.25 * pen,
            // The hook's cusp keeps a quarter width of itself in front of the
            // line, its round caps sitting there; a harpoon draws no cusp and
            // keeps nothing (`:285-289`).
            TipKind::Hook => {
                self.hook_reach() - if self.harpoon { 0.0 } else { 0.25 * pen }
            }
            // TikZ's line end for the two stroked heads is a fixed fraction of
            // a pen behind their drawn point — `.6` for the older one, `.5` for
            // the newer — whatever the join is (`:555-559`、`:695-701`).
            TipKind::ClassicalRight => 0.6 * pen,
            TipKind::CmRight => 0.5 * pen,
            // A filled tip hides the line under its own ink, so the line stops
            // where the tip is one line width across and no further. TikZ goes
            // further — a quarter width inside the tip's back (`:975`) — and
            // that is hidden just the same, but a tip is placed by walking back
            // from the end of the line (`tips::seats`), and the longer the walk
            // on a curve the less the walk and the curve agree.
            _ if !self.is_open() => covered(width, self.length, self.width),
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

/// How far behind its point a filled tip is one line width across.
///
/// The flanks of the heads drawn as filled outlines open at `across / length`
/// per unit, so a stroke of `width` is inside the outline once it is
/// `width · length / across` behind the point. A tip with no width or no length
/// has nothing to hide under, and a tip narrower than the line it ends has no
/// such place at all: both stop at the tip's own back.
fn covered(width: f32, length: f32, across: f32) -> f32 {
    if width <= 0.0 || length <= 0.0 || across <= 0.0 {
        return 0.0;
    }
    (width * length / across).min(length)
}

/// How far a stroke of width `pen` runs past the point where two edges meet:
/// half the pen over the sine of the half angle, which for flanks `length`
/// long and `h` off the axis is TikZ's `0.5·line width·√(1 + 4·(length/width)²)`.
pub(super) fn miter(length: f32, h: f32, pen: f32) -> f32 {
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

/// Storage for one end. Empty stacks borrow the default array until written.
#[derive(Clone, Debug, Default)]
pub struct TipStack(Option<Arc<[Tip; MAX_TIPS]>>);

impl std::ops::Deref for TipStack {
    type Target = [Tip; MAX_TIPS];

    fn deref(&self) -> &Self::Target {
        self.0.as_deref().unwrap_or(&[Tip::SPACE; MAX_TIPS])
    }
}

impl std::ops::DerefMut for TipStack {
    fn deref_mut(&mut self) -> &mut Self::Target {
        Arc::make_mut(
            self.0
                .get_or_insert_with(|| Arc::new([Tip::SPACE; MAX_TIPS])),
        )
    }
}

impl PartialEq for TipStack {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl From<[Tip; MAX_TIPS]> for TipStack {
    fn from(tips: [Tip; MAX_TIPS]) -> Self {
        Self(Some(Arc::new(tips)))
    }
}

/// The tips at the two ends of a path, in the order they are stacked.
///
/// Empty means "the default head" — [`Tip::head`] — so a style that never
/// mentions a tip keeps drawing what it drew before.
#[derive(Clone, Debug, PartialEq)]
pub struct Heads {
    /// Tips at the start, the first one nearest the path's own start.
    pub start: TipStack,
    /// How many of `start` are used.
    pub nstart: usize,
    /// Tips at the end, the first one nearest the path's own end.
    pub end: TipStack,
    /// How many of `end` are used.
    pub nend: usize,
    /// Zero-based index from the outside in. The default is the outermost
    /// tip. A count of `nstart` stops the stroke behind the whole stack.
    pub stop_start: u8,
    /// The same index at the end, also counted from the outside in.
    pub stop_end: u8,
    /// Whether the start is shortened along its tangent. A curve needs an
    /// explicit `quick`, while a sampled wave uses its chord by default.
    ///
    /// TikZ shortens a curve the same way either way unless the `bending`
    /// library is loaded, and then `quick` is what it did before
    /// (`pgfmanual-en-tikz-arrows.tex:1147-1160`, the switch is
    /// `basiclayer/pgfcorearrows.code.tex:801`).
    pub quick_start: bool,
    /// The same for the end.
    pub quick_end: bool,
}

impl Heads {
    /// No tips named: the default head at whichever ends `arrow` asks for.
    pub const NONE: Self = Self {
        start: TipStack(None),
        nstart: 0,
        end: TipStack(None),
        nend: 0,
        stop_start: 0,
        stop_end: 0,
        quick_start: false,
        quick_end: false,
    };

    /// Whether this end cuts along its tangent instead of the curve.
    ///
    /// A tip that follows the curve takes precedence at its end. In particular,
    /// `ArrowSpec::resolve` reads `quick` beside `flex` as `flex`
    /// (`pgfmanual-en-tikz-arrows.tex:1453-1460`).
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
            Arrow::Start if self.nstart > 0 => (*self.start, self.nstart),
            Arrow::End if self.nend > 0 => (*self.end, self.nend),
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
