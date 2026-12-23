//! Statement AST and shared helpers for the figure DSL.
//!
//! The Chumsky grammar in `parse/grammar.rs` builds these types and the compiler
//! consumes them. Shared value printing and spelling suggestions live here too.
//! See `docs/HELIXLANG.md` §2.

use crate::ir::Rgba;

/// One diagnostic, pointing at a line and column of the source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diag {
    /// 1-based line.
    pub line: u32,
    /// 1-based column, in characters.
    pub col: u32,
    /// What went wrong, and what to write instead when that is knowable.
    pub msg: String,
}

impl std::error::Error for Diag {}

impl std::fmt::Display for Diag {
    /// `line:col  message`, with no file name — the caller knows which source it
    /// compiled and prefixes it, which keeps this usable for a string that never
    /// came from a file.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}  {}", self.line, self.col, self.msg)
    }
}

/// How far `(名字 below)` walks when no distance is written: one centimetre at
/// the figure's scale (`1cm = 60`, the same 60 that makes TikZ's
/// `node distance=1cm` a twentieth of a page).
///
/// A pair, as TikZ's initial `node distance` is `1cm and 1cm`, so a corner
/// walks a centimetre each way. Only a written `spacing 60` makes the default
/// one number along the way.
pub const ASIDE: f32 = 60.0;

/// The four words a relative placement is spelled with, and the sign pair each
/// one stands for. Two of them may be written together, in either order, to
/// mean a corner.
pub const DIRS: [(&str, (i8, i8)); 4] = [
    ("above", (0, 1)),
    ("below", (0, -1)),
    ("left", (-1, 0)),
    ("right", (1, 0)),
];

/// The same four words, spelled out for an error message.
pub const DIR_WORDS: &str = "`above` `below` `left` `right`";

/// What one direction word stands for, or `None` for any other word.
pub fn dir_of(word: &str) -> Option<(i8, i8)> {
    DIRS.iter()
        .find(|(name, _)| *name == word)
        .map(|(_, dir)| *dir)
}

/// How far a relative placement walks past its start, as written.
///
/// TikZ reads one number and a written pair differently. One number is a
/// distance *along the way*: at a corner each axis takes `1/√2` of it, so the
/// walk stays that long on the diagonal — the manual calls it the Euclidean
/// distance and not the `L1` one (`pgfmanual-en-tikz-shapes.tex:1330-1334`),
/// and the factor sits in the last argument of each key
/// (`tikzlibrarypositioning.code.tex:14-20`). A written pair is one number per
/// axis and is not split (`:59-91`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Walk {
    /// `30`: that far along the way.
    Along(f32),
    /// `30, 20`: that far along x, then that far along y.
    Axes(f32, f32),
}

impl Walk {
    /// How far this walks on each axis, before the direction's sign. A side
    /// reads one axis, a corner both, so the unsplit branch wastes nothing.
    pub fn axes(self, dir: (i8, i8)) -> (f32, f32) {
        match self {
            Walk::Along(d) if dir.0 != 0 && dir.1 != 0 => {
                let each = d * std::f32::consts::FRAC_1_SQRT_2;
                (each, each)
            }
            Walk::Along(d) => (d, d),
            Walk::Axes(x, y) => (x, y),
        }
    }

    /// The two numbers this walks, for a message that has to name them.
    pub fn pair(self) -> (f32, f32) {
        match self {
            Walk::Along(d) => (d, d),
            Walk::Axes(x, y) => (x, y),
        }
    }
}

/// A coordinate as written in the source.
#[derive(Clone, Debug, PartialEq)]
pub enum Coord {
    /// Literal `(x, y)`.
    Abs(f32, f32),
    /// `(30:60)`: `60` logical pixels from the origin, at `30` degrees
    /// counterclockwise from `+x`. Degrees, because a figure says `rotate=30`
    /// and not `rotate=0.5236`; pixels, because every other length is pixels and
    /// there is no second unit for it to disagree with.
    Polar {
        /// Degrees counterclockwise from the positive x axis.
        angle: f32,
        /// How far along that ray, never negative.
        radius: f32,
    },
    /// `(name)`, resolved once every `point` is known.
    Named(String),
    /// `(name, t)`, a point on a named path: `t` is the arc-length parameter,
    /// `0` at the start and `1` at the end (`docs/HELIXLANG.md` §3.1).
    OnPath { name: String, t: f32 },
    /// `(frame.west)` or `(frame.30)`: an anchor or angle on a named shape.
    Anchor { name: String, anchor: String },
    /// `(w1 below 42)`: from the edge of the shape called `w1`, `42` further
    /// that way — TikZ's `below=of w1` with `on grid` off, which measures from
    /// border to border so the gap does not change when a shape grows.
    ///
    /// `dir` is a pair of signs (see [`DIRS`]); `dist` is what the statement
    /// wrote, or the `spacing` in force when it wrote nothing.
    Aside {
        /// The thing this starts from.
        base: String,
        /// Which of that shape's anchors the step starts on, when one is
        /// written: `(w1.center below 42)` starts at the middle instead of the
        /// edge, which is what TikZ's `on grid` does
        /// (`tikzlibrarypositioning.code.tex:98-110`). `None` is the edge in
        /// the direction of `dir`.
        anchor: Option<String>,
        /// Which way, as `(±1, ±1)`.
        dir: (i8, i8),
        /// How far past that start point. Before `resolve_spacing` fills an
        /// unwritten distance from the active `spacing`, `inherited` marks it.
        dist: Walk,
        /// True while `dist` still stands for an unwritten distance waiting
        /// for the `spacing` in force; the parser clears it after filling.
        inherited: bool,
    },
    /// `(o -| p)`, `(o + (0, 6))`, `(a ! 0.5 ! b)`: a coordinate computed from
    /// others. The operators read left to right, and each one sees the result so
    /// far, so `(a -| b -| c)` is `((a -| b) -| c)`.
    Derived {
        /// Where the chain starts.
        base: Box<Coord>,
        /// What is done to it, in order.
        ops: Vec<Op>,
    },
    /// `(turn -45: 60)`, `(turn 1, 1)`: a step taken in the frame of the piece
    /// that just arrived — TikZ's `([turn]…:…)`.
    ///
    /// The step is written the way a step is written, `1, 1` or `-45: 60`, but
    /// its x axis is the direction the path came in on. A run of turns then
    /// reads as "left a little, then right a little", which is how one draws a
    /// zigzag or a spiral by angles instead of by absolute points.
    ///
    /// Written as the first point of a `line`, it reads the piece the previous
    /// statement walked; after that, it needs the two points before it inside
    /// the same `line`.
    Turn {
        /// The step, in the turned frame: a pair or a polar, as `++` takes.
        step: Box<Coord>,
    },
    /// `([shift=(10, 0)] 1, 1)`: a coordinate moved by a step of its own.
    ///
    /// TikZ lets a coordinate carry options that apply to it alone, and `shift`
    /// is the one of those that moves a point without changing what a number
    /// means: `(5, 5)` is still five right and five up, just elsewhere
    /// (`pgfmanual-en-tikz-coordinates.tex:66-76`). `xshift=` and `yshift=` are
    /// the two one-axis spellings of the same thing.
    Shift {
        /// How far the coordinate moves: a pair or a polar step.
        by: Box<Coord>,
        /// What is being moved.
        at: Box<Coord>,
    },
    /// `++(1, 0)` or `+(1, 0)`: a step from the point written before it.
    ///
    /// TikZ's two prefixes, and the reason there are two. `++` makes the step
    /// the place later steps measure from; `+` does not, so a run of `+` all
    /// measure from the same point (`pgfmanual-en-tikz-coordinates.tex:919`).
    /// Both need a point in front of them, so neither can open a path.
    Rel {
        /// The step itself: `(1, 0)`, `(30:60)`, `(-1, 0)`. A step is a
        /// displacement, so a name would be a place, not a length.
        step: Box<Coord>,
        /// `true` for `++`, `false` for `+`.
        advance: bool,
    },
}

/// One operator in a derived coordinate.
///
/// The right-hand side of `-|`, `|-` and `!…!` is a coordinate *atom* — a
/// literal pair, a name, or a point on a path — because the operator asks for
/// one place, not for another expression. Only a chain is an expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// `a -| b` = `(b.x, a.y)`: across from `a`, down from `b`.
    Across(Coord),
    /// `a |- b` = `(a.x, b.y)`.
    Down(Coord),
    /// `a + (dx, dy)`: a literal displacement, positive or negative.
    Offset(f32, f32),
    /// `a ! t ! b`, `a ! 1cm ! b`, `a ! 1cm ! 90: b`: step out from `a` along
    /// the ray to `b`, by a share of that ray or by a length.
    Along {
        /// How far to go.
        step: Step,
        /// Degrees to turn the ray before stepping, counterclockwise.
        turn: Option<f32>,
        /// The point the ray aims at.
        to: Coord,
    },
    /// `(b ! (a) ! (c))`: the foot of the perpendicular from `a` on the line
    /// through `b` and `c` — TikZ's `($(b)!(a)!(c)$)`. The line is the infinite
    /// one, so the foot may land outside the segment.
    Foot {
        /// The point the perpendicular comes from.
        through: Coord,
        /// The other end of the line it is dropped on.
        onto: Coord,
    },
}

/// How far `!…!` goes: a share of the ray, or a length along it.
///
/// TikZ tells the two apart by the unit — `!0.5!` is a share, `!1cm!` is a
/// length — and so do we; `cm` here is the word "this is a length", not a unit
/// the rest of the language knows about. One centimetre is 60 pixels, the same
/// sixty that a figure already writes for a gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// `!t!`: `t` of the way from the start to `b`, `t` outside `0..=1` welcome.
    Part(f32),
    /// `!1cm!`: that many pixels from the start, along the same ray.
    Length(f32),
}

/// Value on the right-hand side of `key=`.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A number, as it was written.
    ///
    /// `f64`, because a number is not only a length: `text` prints one, and a
    /// value narrowed on the way in would round a second time on the way out —
    /// `0.045` at two places prints `0.04`, and the same reading as an `f32`
    /// prints `0.05`. Geometry narrows to `f32` where the IR needs it, once, per
    /// number, which is the only place the narrowing is visible.
    Num(f64),
    /// A bare word: colour name, key mode, style reference.
    Ident(String),
    /// A quoted string.
    Str(String),
    /// Two numbers separated by a comma.
    Pair(f32, f32),
    /// Three or more numbers separated by commas, in brackets.
    ///
    /// A list is not a coordinate: a coordinate has two numbers or a name, and
    /// two numbers in brackets are already `Pair`. What wants three or more is
    /// a key whose value is a fact about each corner of a path (`corner=`), and
    /// there the count has a meaning that only the statement knows.
    List(Vec<f32>),
    /// A chart table or column kept at expression precision until axis mapping.
    Array(crate::expr::SharedList),
    /// A coordinate.
    Coord(Coord),
    /// `#rrggbb` or `#rrggbbaa`.
    Color(Rgba),
    /// Two ends of a shade, `a..b`, as written. Resolving the words to colours
    /// is the compiler's business: the two ends may be palette names, and this
    /// layer has no palette.
    Range(Box<Value>, Box<Value>),
    /// A place and a text, `north:"abc"` or `60:"abc"`: the value of `label=`
    /// and `pin=`.
    ///
    /// The colon is what TikZ writes between the two (`label=60:$q_0$`), and
    /// nowhere else in this language does a value carry one: a coordinate's
    /// `(a: 30)` is inside brackets, which the coordinate reader owns. So the
    /// two halves are read here, and no other key can accidentally mean this.
    Beside(Box<Value>, Box<Value>),
    /// A list of options in front of a value, `[red]north:"X"`: the look of a
    /// `label=` / `pin=`.
    ///
    /// TikZ puts the same list between `[` and `]` inside the braces of the
    /// key (`label={[red]above:X}`); here nothing needs the outer braces,
    /// because a value here is not a comma-separated argument.
    Opts(Vec<Key>, Box<Value>),
    /// A group of keys as a value, `{stroke=blue width=thick}`.
    ///
    /// One key takes a whole option list of its own — a `pin=`'s edge is a
    /// line, and a line's look is a statement's keys — so the group is read
    /// where a value is read, and the key that takes it reads it like a
    /// statement's keys.
    Keys(Vec<Key>),
}

/// A `key=value` pair, or a bare flag such as `close`.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    /// Key name.
    pub name: String,
    /// Key value; `None` for a bare flag.
    pub value: Option<Value>,
    /// 1-based line of the key.
    pub line: u32,
    /// 1-based column of the key.
    pub col: u32,
}

/// One atom inside a statement: things are collected first, then interpreted by
/// the statement, which is what lets `line` take a variable number of points.
#[derive(Clone, Debug, PartialEq)]
pub enum Atom {
    /// A coordinate.
    Coord(Coord),
    /// A quoted string.
    Str(String),
    /// A `key=value` pair or a bare flag.
    Key(Key),
    /// A bare identifier that is not a key, such as the name in `style leaf = …`.
    Ident(String),
    /// A bare `-|` or `|-` between two coordinates: how the step is walked.
    Leg(Leg),
}

/// One piece of a mixed text block.
///
/// Local keys override the row defaults for this piece only.
#[derive(Clone, Debug, PartialEq)]
pub enum RowPiece {
    /// Explicit baseline break between pieces.
    Break,
    /// Prose, as written between the quotes.
    Text(String, Vec<Key>),
    /// An inline formula.
    Math(String, Vec<Key>),
}

/// How one step of a `line` reaches the next point.
///
/// A `line` is a list of points; between two of them the path may be straight, a
/// quarter turn of a sine, or two straight pieces meeting at a right angle. TikZ
/// writes the same things as path operations — `--`, `sin`, `cos`, `-|`, `|-` —
/// and alternates `sin` and `cos` to make a whole wave
/// (`pgfmanual-en-tikz-paths.tex:788-819`). `-|` and `|-` are one token each in
/// TikZ, and they say which way the corner goes: `-|` is "first horizontal, then
/// vertical" (`:282`), `|-` the other way round (`:305`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leg {
    /// Straight on to the next point.
    Line,
    /// The quarter sine from this point to the next.
    Sin,
    /// The quarter cosine from this point to the next.
    Cos,
    /// First horizontal, then vertical: through `(b.x, a.y)`.
    Across,
    /// First vertical, then horizontal: through `(a.x, b.y)`.
    Down,
}

/// Statement kinds the parser produces.
#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    /// `line p… [sin|cos] [close] keys;`
    Line {
        /// Vertices.
        pts: Vec<Coord>,
        /// How each vertex is reached from the one before it; one shorter than
        /// `pts`, and empty for a single point.
        steps: Vec<Leg>,
        /// `close` flag.
        closed: bool,
        /// Remaining options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `curve p0 c1 c2 p3 [c1 c2 p3 …] keys;`
    Curve {
        /// The start, then three points per cubic: two controls and an end.
        pts: Vec<Coord>,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `spline p… keys;` — one cubic between each pair of points, the points
    /// themselves the curve runs through.
    Spline {
        /// The points it passes through, at least two.
        pts: Vec<Coord>,
        /// `close` flag: the last point joins the first by one more cubic.
        closed: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `bend a b angle=n keys;`
    Bend {
        /// Endpoints.
        from: Coord,
        /// Endpoints.
        to: Coord,
        /// Which way the path leaves its first end, in degrees off the chord:
        /// PGF's `out` in `to[out=…,in=…]`.
        out_deg: f32,
        /// Which way the control point at the second end sits, in degrees off
        /// the chord: PGF's `in`. `bend left=a` sets it to `180 − a`.
        in_deg: f32,
        /// Multiple of the 0.3915 reach at the near end: PGF's `out looseness`,
        /// which plain `looseness` sets for both ends.
        loose_out: f32,
        /// The same multiple at the far end: `in looseness`.
        loose_in: f32,
        /// The least either reach may be, however tight the looseness: PGF's
        /// `min distance`, zero when nothing asks for a floor.
        min_dist: f32,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `parabola a b [apex=(x, y)] [bendpos=n] [height=n] keys;`
    ///
    /// TikZ's `parabola`: a shifted and scaled `y = x²`. The bend — the point
    /// where the curve turns and its tangent is horizontal — sits at the start
    /// unless a key moves it, which is TikZ's default too (`bend` is the old
    /// current point, `bend pos` is 0).
    Parabola {
        /// Where the curve starts.
        from: Coord,
        /// Where it ends.
        to: Coord,
        /// The bend itself, when it is written as a point: TikZ's `bend`.
        apex: Option<Coord>,
        /// Where along the chord the bend sits when it is not a point, 0 at
        /// the start: TikZ's `bend pos`.
        at: f32,
        /// How far above that point the bend sits: TikZ's `parabola height`,
        /// which also sets `bend pos` to `.5` unless the file says where.
        height: f32,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `row p { "…"; math "…"; … };`
    Row {
        /// Where the row's baseline starts, at its left end.
        at: Coord,
        /// The boxes, in the order they are laid.
        pieces: Vec<RowPiece>,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `brace a b amp=n keys;`
    Brace {
        /// Endpoints.
        from: Coord,
        /// Endpoints.
        to: Coord,
        /// How far the tip stands off the chord.
        amp: f32,
        /// Where along the chord the tip sits, as a fraction of its length.
        aspect: f32,
        /// Which side the tip rises on: PGF's `mirror`.
        mirror: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `arc center=… r=… from=… to=… keys;`, or the same without `center=`,
    /// where the arc begins at the far end of the stroke before it.
    Arc {
        /// Centre, or `None` to take it from where the last stroke stopped.
        center: Option<Coord>,
        /// Radius.
        r: f32,
        /// Start angle in degrees, counter-clockwise.
        from: f32,
        /// End angle in degrees, counter-clockwise.
        to: f32,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `wedge center=… inner=… outer=… from=… to=… keys;`
    Wedge {
        /// Centre of both arcs.
        center: Coord,
        /// Inner radius.
        inner: f32,
        /// Outer radius.
        outer: f32,
        /// Start angle in degrees, counter-clockwise.
        from: f32,
        /// End angle in degrees, counter-clockwise.
        to: f32,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `rect (角) (角) keys;`, or `rect (点) size=… keys;`, or `rect fit (…) keys;`
    ///
    /// Which of the three a statement is, is decided where the keys are read:
    /// `size=` may arrive through a `style=`, and a statement cannot be parsed
    /// against a style it has not looked up yet (`docs/DESIGN.md`).
    Rect {
        /// Two corners, the one point a sized box hangs by, or the things a
        /// fitted box wraps.
        pts: Vec<Coord>,
        /// `fit`: the coordinates name things to wrap, not corners.
        fit: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `ellipse (centre) size=… keys;`
    ///
    /// One centre, and the box it is inscribed in: `size=` plus `anchor=`, the
    /// words inside (`text=` / `math=`) to grow around, or a list of things to
    /// wrap. Two opposite corners are a `rect`'s way of saying it; an ellipse
    /// has no corners, so it asks for the box instead.
    Ellipse {
        /// The centre, or the things a fitted ellipse wraps.
        pts: Vec<Coord>,
        /// `fit`: the coordinates name things to wrap, not a centre.
        fit: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// Linear axes and sampled series in a local rectangle.
    Chart {
        /// First corner.
        a: Coord,
        /// Opposite corner.
        b: Coord,
        /// Axis and series descriptions.
        keys: Vec<Key>,
        /// Source line.
        line: u32,
    },
    /// `grid a b step=… keys;`
    ///
    /// Two corners and a step: every line of the lattice they span, phased on
    /// the lower corner. One statement instead of twelve, while the twelve stay
    /// twelve `Item::Line`s — the IR gains no "grid" for a renderer to learn.
    Grid {
        /// Opposite corners.
        a: Coord,
        /// Opposite corners.
        b: Coord,
        /// Step along each axis, in the statement's own space.
        step: (f32, f32),
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `circle (圆心) r=… keys;`, `circle (圆心) through=名字 keys;`, or
    /// `circle fit (…) keys;`
    Circle {
        /// The centre, or the things a fitted circle wraps.
        pts: Vec<Coord>,
        /// Radius; absent when `fit` or `through=` computes one.
        r: Option<f32>,
        /// `through=`: the radius is the distance to this name — TikZ's
        /// `circle through=(B)`, the `through` library. A length cannot be
        /// written as a number here because it is not one yet: the two points
        /// are named, and the distance between them is the circle.
        through: Option<String>,
        /// `fit`: the coordinates name things to wrap, and the radius comes
        /// from their bounding box.
        fit: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `text at "…" keys;`
    Text {
        /// Baseline point.
        at: Coord,
        /// The string.
        text: String,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `math at "…" keys;`
    Math {
        /// Baseline point.
        at: Coord,
        /// LaTeX source.
        latex: String,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `point at name=… [dot] keys;`
    Point {
        /// Location.
        at: Coord,
        /// Name.
        name: String,
        /// Draw a disc there.
        dot: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `meet (D) (E) take=above name=C;`
    ///
    /// Where two named geometric objects cross: TikZ's `intersections` library,
    /// cut down to the one case a construction needs. `take=` names a direction — the same four
    /// words `(名字 below 42)` takes — and the crossing further that way wins, so
    /// "the upper one" is written rather than counted.
    Meet {
        /// The two circles, by name.
        a: Coord,
        /// The two circles, by name.
        b: Coord,
        /// Which of the two crossings: signs, as in [`DIRS`].
        take: Option<(i8, i8)>,
        /// The name the crossing takes.
        name: String,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `tree at "newick" keys;`
    Tree {
        /// Where the root sits, vertically at the middle of the tips.
        at: Coord,
        /// The tree, in Newick.
        newick: String,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `group [style=… at=… rotate=… scale=… clip=… name=…] { … }`
    Group {
        /// Options.
        keys: Vec<Key>,
        /// Body.
        body: Vec<Stmt>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `style name = keys;`
    Style {
        /// Style name.
        name: String,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `layer n;`
    ///
    /// Switches the layer every following statement is drawn in. Naming a stack
    /// of marks is not the same as naming a depth: the file says *what belongs
    /// together* (the grid, the bars, the rules) and the caller says *what sits
    /// in front of what* (0.2, 0.4, 0.6), because only the caller knows what
    /// else shares the figure.
    Layer {
        /// Layer number, starting at 0 and going up by one.
        n: u32,
        /// Line the `layer` word is on, for diagnostics about it.
        line: u32,
    },
    /// `spacing 30;` / `spacing 90, 30;`
    ///
    /// How far `(名字 below)` walks when no distance is written — TikZ's
    /// `node distance`. One number walks that far along the way, a pair walks
    /// one number per axis, so the two forms are not the same setting. The
    /// figure is not changed by this statement, only what later ones measure.
    Spacing {
        /// What a bare step walks.
        walk: Walk,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `bbox (0, 0) (120, 80);`
    ///
    /// The picture's frame, written down instead of measured: TikZ's
    /// `\useasboundingbox`. Nothing is drawn and nothing after it is counted,
    /// so a line that runs off the box is shown cut at the edge of the page.
    Bbox {
        /// One corner.
        a: Coord,
        /// The other corner.
        b: Coord,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `trim left=0;` / `trim left=0 right=120;`
    ///
    /// Where the frame stops on the page: TikZ's `trim left` and `trim right`,
    /// which cut the picture down to a column whichever side is written.
    Trim {
        /// Where the left edge stops, as an x coordinate.
        left: Option<f32>,
        /// Where the right edge stops.
        right: Option<f32>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `clip (hole);`
    ///
    /// The rest of the picture is shown only inside the face `hole` stands for:
    /// TikZ's `\clip`, which is a path in the state and cuts every later
    /// statement of the scope. The name is a shape or a path the figure already
    /// has, the same two tables `group clip=` reads.
    Clip {
        /// The shape or path that is the window.
        name: String,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// SVG path data, resolved in the local SVG coordinate system.
    SvgPath {
        /// Absolute segments before the vertical flip and group transform.
        subpaths: Vec<crate::ir::Subpath>,
        /// Compound path style and region name.
        keys: Vec<Key>,
        /// Source line.
        line: u32,
    },
    /// Boolean combination of two named regions.
    Boolean {
        /// Set operation.
        op: String,
        /// First operand.
        a: String,
        /// Second operand.
        b: String,
        /// Result style and optional region name.
        keys: Vec<Key>,
        /// Source line.
        line: u32,
    },
    /// `paths 键… { 形状; 形状; … }` — one path built out of several.
    ///
    /// TikZ's one `\draw` with a move-to in the middle. The pieces are shapes
    /// without keys of their own: the style on the braces covers the whole
    /// path, which is what makes the fill one face instead of two.
    Paths {
        /// The shapes it is made of, in drawing order.
        body: Vec<Stmt>,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
}

impl Stmt {
    /// The line the statement starts on. Carried by the statement itself, not
    /// read off its keys: a statement may have no keys at all (`text (p) "x";`)
    /// and a coordinate can still be wrong on it.
    pub fn line(&self) -> u32 {
        match self {
            Stmt::Line { line, .. }
            | Stmt::Curve { line, .. }
            | Stmt::Spline { line, .. }
            | Stmt::Bend { line, .. }
            | Stmt::Parabola { line, .. }
            | Stmt::Brace { line, .. }
            | Stmt::Row { line, .. }
            | Stmt::Arc { line, .. }
            | Stmt::Wedge { line, .. }
            | Stmt::Rect { line, .. }
            | Stmt::Ellipse { line, .. }
            | Stmt::Chart { line, .. }
            | Stmt::Grid { line, .. }
            | Stmt::Circle { line, .. }
            | Stmt::Text { line, .. }
            | Stmt::Math { line, .. }
            | Stmt::Point { line, .. }
            | Stmt::Meet { line, .. }
            | Stmt::Tree { line, .. }
            | Stmt::Group { line, .. }
            | Stmt::Style { line, .. }
            | Stmt::Layer { line, .. }
            | Stmt::Spacing { line, .. }
            | Stmt::Bbox { line, .. }
            | Stmt::Clip { line, .. }
            | Stmt::SvgPath { line, .. }
            | Stmt::Boolean { line, .. }
            | Stmt::Paths { line, .. }
            | Stmt::Trim { line, .. } => *line,
        }
    }
}

pub(crate) fn parse_hex(digits: &str) -> Option<Rgba> {
    // Below the length test: `digits[0..2]` would split a multi-byte character
    // in half, and a name after `#` is whatever the caller typed.
    if !digits.is_ascii() {
        return None;
    }
    let q = |s: &str| u8::from_str_radix(s, 16).ok();
    match digits.len() {
        6 => Some(Rgba::rgb(
            f32::from(q(&digits[0..2])?) / 255.0,
            f32::from(q(&digits[2..4])?) / 255.0,
            f32::from(q(&digits[4..6])?) / 255.0,
        )),
        8 => Some(Rgba::with_alpha(
            f32::from(q(&digits[0..2])?) / 255.0,
            f32::from(q(&digits[2..4])?) / 255.0,
            f32::from(q(&digits[4..6])?) / 255.0,
            f32::from(q(&digits[6..8])?) / 255.0,
        )),
        _ => None,
    }
}

/// The number a `text` statement prints, already written the way it says.
///
/// A label is often a measurement or an index — a measured number, a signed
/// contribution, a row named `L01` — and spelling it into a string first would
/// make the *caller* the one that knows how many places the drawing shows. So the
/// text slot takes a bare number and the statement states its form, all five
/// keys consumed here:
///
/// - `decimals=` places after the point, two by default — the same default a
///   sentence's `{name}` has, so a label and the prose beside it agree; trailing
///   zeros go, because a width is what the number meant (`0.40` is `0.4`);
/// - `fixed=` the same, except the places stay. A dial reads `0.00` and not `0.0`
///   — a column of readings that drop a zero per row is a column of different
///   widths — so the statement says so instead of the caller printing it. It is
///   also a sentence's `{name:.2}`;
/// - `pad=` digits in front, so `decimals=0 pad=2` writes `01`;
/// - `prefix=` what goes before the number, such as `"+"` or a row's letter;
/// - `format=` one of `p` / `sci` / `si` / `bases` / `plain` / `num` / `signed` /
///   `bits` / `score` / `tally` (`vars::FORMATS`), for a number that belongs to a
///   quantity rather than to a width. It decides the places itself, so
///   `decimals=` beside it is an error rather than a tie.
///
/// The five keys are consumed even when the value turns out to be a string: one
/// row can be blank until its number is known, and the statement that prints it
/// is the same statement every row.
pub(crate) fn printed_number(keys: &mut Vec<Key>) -> Result<Option<String>, String> {
    // A label with a billion zeros to its left is a typo, not a drawing, and
    // `format!` would allocate the zeros anyway.
    const MOST_PLACES: f64 = 20.0;
    const MOST_PADDING: f64 = 32.0;
    let mut digits = 2;
    let mut written = false;
    let mut fixed: Option<usize> = None;
    let mut pad = 0;
    let mut prefix = String::new();
    let mut form: Option<String> = None;
    let mut kept = Vec::with_capacity(keys.len());
    let mut seen = Vec::new();
    for key in keys.drain(..) {
        if matches!(
            key.name.as_str(),
            "decimals" | "fixed" | "pad" | "prefix" | "format"
        ) {
            if seen.contains(&key.name) {
                continue;
            }
            seen.push(key.name.clone());
        }
        match (&key.name[..], &key.value) {
            ("decimals", Some(Value::Num(n))) => {
                if *n > MOST_PLACES {
                    return Err(format!(
                        "`decimals=` allows at most {MOST_PLACES} decimal places; here it is `{n}`"
                    ));
                }
                digits = n.max(0.0) as usize;
                written = true;
            }
            ("fixed", Some(Value::Num(n))) => {
                if *n > MOST_PLACES {
                    return Err(format!(
                        "`fixed=` allows at most {MOST_PLACES} decimal places; here it is `{n}`"
                    ));
                }
                fixed = Some(n.max(0.0) as usize);
            }
            ("pad", Some(Value::Num(n))) => {
                if *n > MOST_PADDING {
                    return Err(format!(
                        "`pad=` allows at most {MOST_PADDING} digits; here it is `{n}`"
                    ));
                }
                pad = n.max(0.0) as usize;
            }
            ("prefix", Some(Value::Str(s))) => prefix.clone_from(s),
            ("format", Some(Value::Ident(name))) => form = Some(name.clone()),
            _ => kept.push(key),
        }
    }
    *keys = kept;
    if let Some(name) = &form {
        if !crate::vars::FORMATS.split('/').any(|known| known == name) {
            return Err(format!(
                "No format named `{name}`; available formats are {} (written after `format=`)",
                crate::vars::FORMATS
            ));
        }
        if written || fixed.is_some() {
            return Err(
                "`format=` sets the decimal places itself; `decimals=` / `fixed=` cannot also be given".to_owned()
            );
        }
    }
    if written && fixed.is_some() {
        return Err(
            "`decimals=` and `fixed=` mean the same thing; write only one".to_owned(),
        );
    }
    let Some(at) = keys.iter().position(|k| k.name == "__num") else {
        return Ok(None);
    };
    let Some(Value::Num(value)) = keys.remove(at).value else {
        return Ok(None);
    };
    let mut text = match (&form, fixed) {
        (Some(name), _) => crate::vars::printed(value, name),
        (None, Some(digits)) => crate::vars::placed(value, digits),
        (None, None) => crate::vars::spell(value, digits),
    };
    if pad > 0 {
        let (whole, tail) = match text.split_once('.') {
            Some((whole, tail)) => (whole.to_owned(), format!(".{tail}")),
            None => (text.clone(), String::new()),
        };
        // The zeros go inside the sign: `-1` at `pad=3` is `-001`, not `00-1`.
        let (sign, body) = match whole.strip_prefix(['-', '+']) {
            Some(body) => (&whole[..1], body),
            None => ("", whole.as_str()),
        };
        let zeros = pad.saturating_sub(body.chars().count());
        text = format!("{sign}{}{body}{tail}", "0".repeat(zeros));
    }
    Ok(Some(format!("{prefix}{text}")))
}

/// Statement names, for the "did you mean" hint.
pub const STATEMENTS: [&str; 33] = [
    "line", "curve", "spline", "bend", "parabola", "brace", "row", "arc", "wedge",
    "rect", "circle", "ellipse", "chart", "grid", "text", "math", "point", "meet",
    "tree", "group", "style", "layer", "spacing", "edges", "bbox", "trim", "clip",
    "paths", "svg", "pic", "usepic", "project", "boolean",
];

/// Closest candidate within edit distance 2.
pub fn nearest<'a>(word: &str, candidates: &[&'a str]) -> Option<&'a str> {
    let mut best: Option<(usize, &str)> = None;
    for c in candidates {
        let d = edit_distance(word, c);
        if d <= 2 && best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, c));
        }
    }
    best.map(|(_, c)| c)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}
