//! Stroke, fill and compositing attributes.

use super::{Arrow, Heads, Tip, Tips};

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

/// Straight-channel interpolation for drawing expressions and chart scales.
pub fn mix(color: Rgba, other: Rgba, t: f32) -> Rgba {
    if t == 1. {
        return other;
    }
    let at = |a: f32, b: f32| a + (b - a) * t;
    Rgba::with_alpha(
        at(color.r, other.r),
        at(color.g, other.g),
        at(color.b, other.b),
        at(color.a, other.a),
    )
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

/// Horizontal extent of a run of width `w` anchored at `x`.
pub fn anchor_span(x: f32, w: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + w),
        Anchor::Center => (x - w * 0.5, x + w * 0.5),
        Anchor::East => (x - w, x),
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

/// Which tile a `pattern` paves a shape with.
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
/// backdrop as well as its marks. These tiles reject a second argument to `pattern`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    /// A dot at every lattice point, three points apart: `pattern="dots"`.
    Dots,
    /// A five-pointed star on a three-millimetre square:
    /// `pattern="fivepointed-stars"`.
    Stars,
    /// Two rows of bricks on a four-millimetre square: `pattern="bricks"`.
    Bricks,
    /// Two pale blue bands across a tile a hundred points wide and four high:
    /// `pattern="horizontal-lines-light-blue"`.
    LinesLightBlue,
    /// Light steel blue with a pair of embossed dots on an eight-point square:
    /// `pattern="crosshatch-dots-light-steel-blue"`.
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
    /// `shading="radial"`. `center` sits at the middle of the box and `edge` at
    /// its edge, so a box that is not square stretches the circle into an
    /// ellipse — the same stretch PGF's own fit puts on it
    /// (`pgfcoreshade.code.tex:886-900`: the path's box lands on the middle
    /// half of the shading, so a stop at 25bp is the halfway line).
    ///
    /// A radial ramp has no direction and rejects a rotation angle.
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
    /// A tile repeated over the shape with `pattern=[name,color]`.
    /// A form-only tile's own background is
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
            // needs (`fill="path"`). A tile that brings its own colours
            // answers with the backdrop it lays down.
            Paint::Pattern { tile, color } => tile.backdrop().unwrap_or(color),
            // A fade is one colour thinning out, so the colour is the whole
            // answer; a single dot has no room to thin across.
            Paint::Fade(c) => c,
        }
    }

    /// The same paint, `a` times as opaque. `opacity` is one number for the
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
    /// The word, as TikZ spells it and as `fading` takes it.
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

/// One resolved pen in logical pixels. It has no decorations or inner stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub color: Rgba,
    pub width: f32,
    pub cap: Cap,
    pub join: Join,
    pub miterlimit: f32,
    pub dash: Option<Dash>,
    pub dashphase: f32,
}

/// Paint the same path once, filling before stroking.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaintPass {
    pub fill: Option<Paint>,
    pub fillrule: FillRule,
    pub stroke: Option<Stroke>,
}

/// Style of a stroked or filled shape.
///
/// The default has neither stroke nor fill. The source compiler supplies its
/// own default ink and resolves `zigzag`, `shadow` and `dashexpand`; writers do
/// not expand those flags on caller-built IR.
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
    /// The compiler resolves this into `dash` and `dashphase` before writing.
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
    /// applied once, where every drawn item passes (`compile/mod.rs::push`).
    pub zigzag: bool,
    /// How much bigger than the shape the copy drawn under it is, or `None` for
    /// no copy: TikZ's `circular drop shadow`, whose `shadow scale` this is.
    ///
    /// The copy is the same geometry grown about the middle of its own box and
    /// nudged down and right, filled with a [`Paint::Fade`] of half grey. That
    /// it is a copy of the *path* and not of the shape is TikZ's own reading:
    /// the shadow is a preaction, so a zigzagged path casts a zigzagged shadow
    /// (`libraries/tikzlibraryshadows.code.tex:13-24`).
    /// The compiler emits that copy as a separate item; writers ignore this flag.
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
    /// The outer pen, if the path has stroke ink and a nonzero width.
    pub fn outer_stroke(&self) -> Option<Stroke> {
        let width = self.outer_width();
        self.stroke.filter(|_| width != 0.).map(|color| Stroke {
            color,
            width,
            cap: self.cap,
            join: self.join,
            miterlimit: self.miterlimit,
            dash: self.dash,
            dashphase: self.dashphase,
        })
    }

    /// Paint the body of a path in order. Only the outer pass has a fill.
    /// The first pass also represents an unpainted shape, e.g. a clip region.
    /// Zero widths carry no ink, including the core of a double stroke.
    pub fn paint_passes(&self) -> impl Iterator<Item = PaintPass> + use<> {
        let stroke = self.outer_stroke();
        let outer = PaintPass {
            fill: self.fill,
            fillrule: self.fillrule,
            stroke,
        };
        let width = self.core.unwrap_or(self.width);
        let core =
            stroke
                .zip(self.double)
                .filter(|_| width != 0.)
                .map(|(pen, color)| PaintPass {
                    fill: None,
                    fillrule: self.fillrule,
                    stroke: Some(Stroke {
                        color,
                        width,
                        ..pen
                    }),
                });
        std::iter::once(outer).chain(core)
    }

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
        self.outer_stroke().map_or(0., |stroke| stroke.width * 0.5)
    }

    /// Width of the outer pass. Arrow dimensions still use this width when
    /// the path has no stroke ink.
    pub fn outer_width(&self) -> f32 {
        match self.double {
            None => self.width,
            Some(_) => 2.0 * self.width + self.core.unwrap_or(self.width),
        }
    }

    pub(super) fn geometry_is_finite(&self) -> bool {
        [self.width, self.dashphase, self.miterlimit, self.edge()]
            .iter()
            .all(|value| value.is_finite())
            && self.core.is_none_or(f32::is_finite)
            && self.shadow.is_none_or(f32::is_finite)
            && self.heads.start.iter().all(Tip::geometry_is_finite)
            && self.heads.end.iter().all(Tip::geometry_is_finite)
            && (self.arrow == Arrow::No || Tip::head(self.width).geometry_is_finite())
    }
}
