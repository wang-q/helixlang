//! Statement AST and shared helpers for the figure DSL.
//!
//! The compiler parses with `parse_next.rs`; this module holds the `Stmt` and
//! coordinate types, shared value printing, and the earlier recursive-descent
//! parser kept as a test reference. See `docs/HELIXLANG.md` §2.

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

/// One thing on a `row`: prose, or a formula.
///
/// A row is a line of boxes laid side by side, so a piece carries only what it
/// says; the row's keys give all of them their size, colour and gap. A formula
/// takes no keys of its own for the same reason: two formulas on one line are
/// set the same way, and a display formula in the middle of a sentence is not
/// what the statement is for.
#[derive(Clone, Debug, PartialEq)]
pub enum RowPiece {
    /// Prose, as written between the quotes.
    Text(String),
    /// A formula, handed to the math engine verbatim.
    Math(String),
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
            | Stmt::Paths { line, .. }
            | Stmt::Trim { line, .. } => *line,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Num(f64),
    Str(String),
    Color(Rgba),
    LParen,
    RParen,
    LBrace,
    RBrace,
    /// `[`, only before a coordinate, for `([shift=(10, 0)] 1, 1)`.
    LBracket,
    /// `]`, closing those options.
    RBracket,
    Comma,
    Semi,
    Eq,
    /// `-|`: across from the left, down from the right.
    Across,
    /// `|-`: down from the left, across from the right.
    Down,
    /// `+`, only inside a coordinate and only before a literal pair.
    Plus,
    /// `!`, twice around the `t` of `a ! t ! b`.
    Bang,
    /// `..`, between the two ends of a shade: `fill=paper..mist`.
    Range,
    /// `:`, between the angle and the radius of a polar coordinate: `(30:60)`.
    Colon,
}

#[derive(Clone, Debug)]
struct Token {
    tok: Tok,
    line: u32,
    col: u32,
}

/// Legacy recursive-descent parser, kept as a test reference for `parse_next`.
pub fn parse(src: &str) -> Result<Vec<Stmt>, Vec<Diag>> {
    let mut diags = Vec::new();
    let tokens = tokenize(src, &mut diags);
    let mut parser = Parser {
        tokens,
        at: 0,
        diags,
        last_line: 1,
        spacing: Walk::Axes(ASIDE, ASIDE),
    };
    let mut out = Vec::new();
    loop {
        parser.skip_semi();
        match parser.peek() {
            None => break,
            Some(Token {
                tok: Tok::RBrace, ..
            }) => {
                let t = parser.bump().expect("peeked");
                parser.error(t.line, t.col, "Unexpected extra `}`");
                break;
            }
            Some(_) => match parser.more() {
                Ok(mut stmts) => out.append(&mut stmts),
                Err(diag) => {
                    parser.diags.push(diag);
                    parser.recover();
                }
            },
        }
    }
    if parser.diags.is_empty() {
        Ok(out)
    } else {
        Err(parser.diags)
    }
}

fn tokenize(src: &str, diags: &mut Vec<Diag>) -> Vec<Token> {
    let chars: Vec<char> = src.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1u32;
    let mut col = 1u32;
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' {
            i += 1;
            line += 1;
            col = 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            col += 1;
            continue;
        }
        // `//` starts a comment. `#` is reserved for `#rrggbb` colours, so the
        // two can never be confused.
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
                col += 1;
            }
            continue;
        }
        let start = (line, col);
        let tok = match c {
            '(' => {
                i += 1;
                col += 1;
                Tok::LParen
            }
            ')' => {
                i += 1;
                col += 1;
                Tok::RParen
            }
            '{' => {
                i += 1;
                col += 1;
                Tok::LBrace
            }
            '}' => {
                i += 1;
                col += 1;
                Tok::RBrace
            }
            '[' => {
                i += 1;
                col += 1;
                Tok::LBracket
            }
            ']' => {
                i += 1;
                col += 1;
                Tok::RBracket
            }
            ',' => {
                i += 1;
                col += 1;
                Tok::Comma
            }
            // `(30:60)`: one token, because a colon has no other job in a
            // figure — the palette does not name colours with one, and a label
            // is inside quotes.
            ':' => {
                i += 1;
                col += 1;
                Tok::Colon
            }
            ';' => {
                i += 1;
                col += 1;
                Tok::Semi
            }
            '=' => {
                i += 1;
                col += 1;
                Tok::Eq
            }
            '"' => {
                i += 1;
                col += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < chars.len() {
                    let ch = chars[i];
                    if ch == '"' {
                        i += 1;
                        col += 1;
                        closed = true;
                        break;
                    }
                    if ch == '\n' {
                        line += 1;
                        col = 1;
                    } else {
                        col += 1;
                    }
                    s.push(ch);
                    i += 1;
                }
                if !closed {
                    diags.push(Diag {
                        line: start.0,
                        col: start.1,
                        msg: "Unterminated string: missing closing `\"`".to_string(),
                    });
                }
                out.push(Token {
                    tok: Tok::Str(s),
                    line: start.0,
                    col: start.1,
                });
                continue;
            }
            '#' => {
                i += 1;
                col += 1;
                let mut digits = String::new();
                while i < chars.len() && chars[i].is_ascii_hexdigit() && digits.len() < 8
                {
                    digits.push(chars[i]);
                    i += 1;
                    col += 1;
                }
                match parse_hex(&digits) {
                    Some(color) => Tok::Color(color),
                    None => {
                        diags.push(Diag {
                            line: start.0,
                            col: start.1,
                            msg: "A color is written `#rrggbb` or `#rrggbbaa`"
                                .to_string(),
                        });
                        continue;
                    }
                }
            }
            // `-|` and `|-` are one token each, read before the `-` that starts a
            // negative number: the two never overlap, because a digit follows a
            // sign and a bar follows the operator.
            '-' if chars.get(i + 1) == Some(&'|') => {
                i += 2;
                col += 2;
                Tok::Across
            }
            '|' if chars.get(i + 1) == Some(&'-') => {
                i += 2;
                col += 2;
                Tok::Down
            }
            '|' => {
                diags.push(Diag {
                    line: start.0,
                    col: start.1,
                    msg: "`|` is written `-|` or `|-`".to_string(),
                });
                i += 1;
                col += 1;
                continue;
            }
            '+' => {
                i += 1;
                col += 1;
                Tok::Plus
            }
            // `..` joins the two ends of a shade. It is read before a number,
            // where a single dot is a decimal point; the two never compete,
            // because a number starts with a sign or a digit.
            '.' if chars.get(i + 1) == Some(&'.') => {
                i += 2;
                col += 2;
                Tok::Range
            }
            '!' => {
                i += 1;
                col += 1;
                Tok::Bang
            }
            // 一个 `-` 后面跟数字就是负号的开头；跟字母则并进那个词，见下面的
            // 标识符分支。
            '-' | '0'..='9' => {
                let mut text = String::new();
                if c == '-' {
                    text.push('-');
                    i += 1;
                    col += 1;
                }
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    text.push(chars[i]);
                    i += 1;
                    col += 1;
                }
                if text.starts_with("-.") {
                    diags.push(Diag {
                        line: start.0,
                        col: start.1,
                        msg: format!(
                            "`{text}` needs an integer part; write `-0{}`",
                            &text[1..]
                        ),
                    });
                    continue;
                }
                match text.parse::<f64>() {
                    // Every number ends up in a `f32` coordinate, so a literal
                    // that only fits a `f64` is one nothing can draw.
                    Ok(n) if n.is_finite() && (n as f32).is_finite() => Tok::Num(n),
                    Ok(_) => {
                        diags.push(Diag {
                            line: start.0,
                            col: start.1,
                            msg: format!("`{text}` is too large to draw"),
                        });
                        continue;
                    }
                    Err(_) => {
                        diags.push(Diag {
                            line: start.0,
                            col: start.1,
                            msg: format!("`{text}` is not a number"),
                        });
                        continue;
                    }
                }
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut text = String::new();
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_')
                {
                    text.push(chars[i]);
                    i += 1;
                    col += 1;
                }
                // `bold-italic`: two words naming one value. pgfkeys never has
                // to decide this — a value there is whatever lies between `=`
                // and the comma, so a hyphen is just a character in it — and
                // cetz gets it from Typst, whose identifiers may hold a hyphen.
                // Here it joins only when a letter stands on both sides, so
                // `(a)-(b)` still subtracts and `x-1` still reads as the name
                // `x` and the number `-1`.
                while chars.get(i) == Some(&'-')
                    && chars.get(i + 1).is_some_and(|c| c.is_alphabetic())
                {
                    text.push('-');
                    i += 1;
                    col += 1;
                    while i < chars.len()
                        && (chars[i].is_alphanumeric() || chars[i] == '_')
                    {
                        text.push(chars[i]);
                        i += 1;
                        col += 1;
                    }
                }
                // `gap@0.55`: a palette name and an opacity, one word. A colour
                // that is only named cannot say "the same ink, fainter", and the
                // figure language does no arithmetic on colours, so the opacity
                // rides along as part of the literal. The `@` joins the word
                // only when a digit follows, so a stray `@` still reports as an
                // unknown character.
                if chars.get(i) == Some(&'@')
                    && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit())
                {
                    text.push('@');
                    i += 1;
                    col += 1;
                    while i < chars.len()
                        && (chars[i].is_ascii_digit()
                            || (chars[i] == '.' && chars.get(i + 1) != Some(&'.')))
                    {
                        text.push(chars[i]);
                        i += 1;
                        col += 1;
                    }
                }
                // `frame.west`, `p.30`: a name and one of its anchors, one word.
                // The dot joins them only when a name can follow — a letter for
                // a compass point, a digit for an angle — so a stray `.` outside
                // a number still reports as an unknown character.
                if chars.get(i) == Some(&'.')
                    && chars
                        .get(i + 1)
                        .is_some_and(|c| c.is_alphanumeric() || *c == '_')
                {
                    text.push('.');
                    i += 1;
                    col += 1;
                    while i < chars.len()
                        && (chars[i].is_alphanumeric() || chars[i] == '_')
                    {
                        text.push(chars[i]);
                        i += 1;
                        col += 1;
                    }
                }
                Tok::Ident(text)
            }
            other => {
                diags.push(Diag {
                    line: start.0,
                    col: start.1,
                    msg: format!("Unknown character `{other}`"),
                });
                i += 1;
                col += 1;
                continue;
            }
        };
        out.push(Token {
            tok,
            line: start.0,
            col: start.1,
        });
    }
    out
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

/// Which shape the head of a coordinate had. Only used to pick the sentence when
/// the closing `)` is missing: `(o x)` and `(10, 20 x)` are different mistakes.
#[derive(Clone, Copy)]
enum AtomKind {
    /// `10, 20`
    Pair,
    /// `o`
    Name,
    /// `o, 0.5`
    PathPoint,
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
    diags: Vec<Diag>,
    last_line: u32,
    /// What `(名字 below)` walks when no distance is written. `spacing` moves
    /// it, and a group puts it back, because a setting a block makes is a
    /// setting for that block.
    ///
    /// A pair to begin with, as TikZ's `node distance` starts at
    /// `1cm and 1cm`: a corner walks one centimetre each way until someone
    /// writes `spacing 60`, which is one number along the way.
    spacing: Walk,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn bump(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.at).cloned();
        if t.is_some() {
            self.at += 1;
        }
        t
    }

    fn eat(&mut self, want: &Tok) -> bool {
        if self.peek().map(|t| &t.tok) == Some(want) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn skip_semi(&mut self) {
        while self.eat(&Tok::Semi) {}
    }

    fn error(&mut self, line: u32, col: u32, msg: impl Into<String>) {
        self.diags.push(Diag {
            line,
            col,
            msg: msg.into(),
        });
    }

    /// Skips to the end of the broken statement so the rest of the file still
    /// gets parsed.
    fn recover(&mut self) {
        let mut depth = 0i32;
        while let Some(t) = self.bump() {
            match t.tok {
                Tok::Semi if depth == 0 => return,
                Tok::LBrace => depth += 1,
                Tok::RBrace => {
                    depth -= 1;
                    if depth <= 0 {
                        return;
                    }
                }
                _ => {}
            }
        }
    }

    fn here(&self) -> (u32, u32) {
        self.peek()
            .map(|t| (t.line, t.col))
            .unwrap_or((self.last_line, 1))
    }

    /// The pieces of a `row`, between its braces.
    ///
    /// A bare string is prose; `math "…"` is a formula. There is nothing else
    /// a cell can be: a row is one line of a table, and a line of a table is
    /// words, formulas, and the `;` that tells them apart.
    fn row_body(&mut self) -> Result<Vec<RowPiece>, Diag> {
        let mut pieces = Vec::new();
        loop {
            self.skip_semi();
            let Some(tok) = self.peek().cloned() else {
                return Err(Diag {
                    line: self.last_line,
                    col: 1,
                    msg: "`row` is missing a closing `}`".to_string(),
                });
            };
            match tok.tok {
                Tok::RBrace => {
                    self.at += 1;
                    return Ok(pieces);
                }
                Tok::Str(s) => {
                    self.at += 1;
                    pieces.push(RowPiece::Text(s));
                }
                Tok::Ident(word) if word == "math" => {
                    self.at += 1;
                    let Some(next) = self.bump() else {
                        return Err(Diag {
                            line: tok.line,
                            col: tok.col,
                            msg: "`math` must be followed by a \"…\" string holding the cell's formula".to_string(),
                        });
                    };
                    let Tok::Str(s) = next.tok else {
                        return Err(Diag {
                            line: next.line,
                            col: next.col,
                            msg: "`math` must be followed by a \"…\" string holding the cell's formula".to_string(),
                        });
                    };
                    pieces.push(RowPiece::Math(s));
                }
                _ => {
                    return Err(Diag {
                        line: tok.line,
                        col: tok.col,
                        msg: "`row`'s `{ }` accepts only \"…\" and math \"…\", separated by `;`"
                            .to_string(),
                    });
                }
            }
        }
    }

    fn statement(&mut self) -> Result<Stmt, Diag> {
        let (line, col) = self.here();
        let Some(tok) = self.bump() else {
            return Err(Diag {
                line,
                col,
                msg: "Incomplete statement".to_string(),
            });
        };
        self.last_line = tok.line;
        let Tok::Ident(word) = tok.tok else {
            return Err(Diag {
                line: tok.line,
                col: tok.col,
                msg: "A statement must begin with a statement word, such as `line` or `text`".to_string(),
            });
        };
        if word == "style" {
            let Some(t) = self.bump() else {
                return Err(Diag {
                    line: tok.line,
                    col: tok.col,
                    msg: "`style` must be followed by a name".to_string(),
                });
            };
            let Tok::Ident(name) = t.tok else {
                return Err(Diag {
                    line: t.line,
                    col: t.col,
                    msg: "`style` must be followed by a name".to_string(),
                });
            };
            if !self.eat(&Tok::Eq) {
                let (line, col) = self.here();
                return Err(Diag {
                    line,
                    col,
                    msg: "`style` is written `style name = keys…;`".to_string(),
                });
            }
            let mut keys = Vec::new();
            for atom in self.atoms()? {
                match atom {
                    Atom::Key(k) => keys.push(k),
                    _ => {
                        return Err(Diag {
                            line: tok.line,
                            col: tok.col,
                            msg: "`style` is written `style name = keys…;`".to_string(),
                        });
                    }
                }
            }
            return Ok(Stmt::Style { name, keys, line });
        }
        if word == "layer" {
            let Some(t) = self.bump() else {
                let (line, col) = self.here();
                return Err(Diag {
                    line,
                    col,
                    msg: "`layer` must be followed by a layer number, starting from 0 and increasing by one".to_string(),
                });
            };
            let Tok::Num(n) = t.tok else {
                return Err(Diag {
                    line: t.line,
                    col: t.col,
                    msg: "`layer` must be followed by an integer layer number, for example `layer 1;`".to_string(),
                });
            };
            if n < 0.0 || n.fract() != 0.0 {
                return Err(Diag {
                    line: t.line,
                    col: t.col,
                    msg:
                        "A layer number is a nonnegative integer: `layer 0;`, `layer 1;`"
                            .to_string(),
                });
            }
            return Ok(Stmt::Layer {
                n: n as u32,
                line: tok.line,
            });
        }
        if word == "spacing" {
            let x = self.number()?;
            let walk = if self.eat(&Tok::Comma) {
                Walk::Axes(x, self.number()?)
            } else {
                Walk::Along(x)
            };
            let (x, y) = walk.pair();
            if x < 0.0 || y < 0.0 {
                return Err(Diag {
                    line: tok.line,
                    col: tok.col,
                    msg: format!(
                        "`spacing` measures how far outside the edge to go and cannot be negative; here {x}, {y}"
                    ),
                });
            }
            self.spacing = walk;
            return Ok(Stmt::Spacing {
                walk,
                line: tok.line,
            });
        }
        let atoms = self.atoms()?;
        if word == "row" {
            let mut at = None;
            let mut keys = Vec::new();
            for atom in atoms {
                match atom {
                    Atom::Coord(c) => {
                        if at.is_some() {
                            return Err(Diag {
                                line: tok.line,
                                col: tok.col,
                                msg: "`row` accepts only one start point: a row has only one left end"
                                    .to_string(),
                            });
                        }
                        at = Some(c);
                    }
                    Atom::Key(k) => keys.push(k),
                    Atom::Str(_) | Atom::Ident(_) => {
                        return Err(Diag {
                            line: tok.line,
                            col: tok.col,
                            msg: "`row` is written `row <left end> keys… { \"…\"; math \"…\"; … }`"
                                .to_string(),
                        });
                    }
                    Atom::Leg(leg) => {
                        return Err(Diag {
                            line: tok.line,
                            col: tok.col,
                            msg: format!(
                                "`{}` describes how to walk between two points in `line`",
                                leg_word(leg)
                            ),
                        });
                    }
                }
            }
            let Some(at) = at else {
                return Err(Diag {
                    line: tok.line,
                    col: tok.col,
                    msg: "`row` needs a start point: where the row's left end sits"
                        .to_string(),
                });
            };
            if !self.eat(&Tok::LBrace) {
                let (line, col) = self.here();
                return Err(Diag {
                    line,
                    col,
                    msg: "`row` must be followed by `{ … }`".to_string(),
                });
            }
            let pieces = self.row_body()?;
            if pieces.is_empty() {
                return Err(Diag {
                    line: tok.line,
                    col: tok.col,
                    msg: "`row`'s `{ }` is empty: a row needs at least one piece"
                        .to_string(),
                });
            }
            return Ok(Stmt::Row {
                at,
                pieces,
                keys,
                line: tok.line,
            });
        }
        if word == "paths" {
            let mut keys = Vec::new();
            for atom in atoms {
                match atom {
                    Atom::Key(k) => keys.push(k),
                    _ => {
                        return Err(Diag {
                            line: tok.line,
                            col: tok.col,
                            msg: "`paths` accepts only keys and `{ … }`: shapes go inside the braces"
                                .to_string(),
                        });
                    }
                }
            }
            if !self.eat(&Tok::LBrace) {
                let (line, col) = self.here();
                return Err(Diag {
                    line,
                    col,
                    msg: "`paths` must be followed by `{ … }` with one shape per statement inside".to_string(),
                });
            }
            let body = self.block()?;
            if body.is_empty() {
                return Err(Diag {
                    line: tok.line,
                    col: tok.col,
                    msg: "`paths`'s `{ }` is empty: a path needs at least one shape"
                        .to_string(),
                });
            }
            return Ok(Stmt::Paths {
                body,
                keys,
                line: tok.line,
            });
        }
        if word == "group" {
            let mut keys = Vec::new();
            for atom in atoms {
                match atom {
                    Atom::Key(k) => keys.push(k),
                    _ => {
                        return Err(Diag {
                            line: tok.line,
                            col: tok.col,
                            msg: "`group` accepts only `style=` `at=` `rotate=` `scale=` `clip=` `name=`, and `{`"
                                .to_string(),
                        });
                    }
                }
            }
            if !self.eat(&Tok::LBrace) {
                let (line, col) = self.here();
                return Err(Diag {
                    line,
                    col,
                    msg: "`group` must be followed by `{ … }`".to_string(),
                });
            }
            let saved = self.spacing;
            let body = self.block()?;
            // A `spacing` inside the block was for the block: the settings a
            // group makes are the settings the group keeps.
            self.spacing = saved;
            return Ok(Stmt::Group { keys, body, line });
        }
        build_stmt(&word, atoms, tok.line, tok.col)
    }

    /// Parses statements until the matching `}`, consuming it.
    fn block(&mut self) -> Result<Vec<Stmt>, Diag> {
        let mut out = Vec::new();
        loop {
            self.skip_semi();
            match self.peek().map(|t| t.tok.clone()) {
                None => {
                    return Err(Diag {
                        line: self.last_line,
                        col: 1,
                        msg: "`{` has no closing `}`".to_string(),
                    });
                }
                Some(Tok::RBrace) => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(_) => match self.more() {
                    Ok(mut stmts) => out.append(&mut stmts),
                    Err(diag) => {
                        self.diags.push(diag);
                        self.recover();
                    }
                },
            }
        }
    }

    /// What one statement draws — one statement, except `edges`, which is
    /// several that share a start point. The parser hands back a list here so
    /// the IR never learns a second way to say `line`.
    fn more(&mut self) -> Result<Vec<Stmt>, Diag> {
        if self.peek_word("edges") {
            return self.edges();
        }
        self.statement().map(|stmt| vec![stmt])
    }

    /// `edges (起点) { (终点) [angle=…] 键…; … }`
    ///
    /// TikZ's `edge`: one node, several edges out of it. Each arm is the `line`
    /// or `bend` it spells — `angle=` present makes it the arc — so the writer
    /// and the path table see what an author would have written by hand.
    fn edges(&mut self) -> Result<Vec<Stmt>, Diag> {
        let (line, col) = self.here();
        self.at += 1;
        if !matches!(self.peek().map(|t| &t.tok), Some(Tok::LParen)) {
            return Err(Diag {
                line,
                col,
                msg: "`edges` must be followed by a start coordinate, written `edges (name) { … }`".to_string(),
            });
        }
        let from = self.coord()?;
        // Keys on the header reach every arm: `edges (e1) style=edge { … }`.
        // Arms keep their own keys, written first so they win — `key_in` takes
        // the first match, and an arm's `angle=` must not be overridden here.
        let mut shared = Vec::new();
        for atom in self.atoms()? {
            match atom {
                Atom::Key(k) if k.name == "name" => {
                    return Err(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "An `edges` header cannot give all edges one shared `name=`: write the path name on each arm separately"
                            .to_string(),
                    });
                }
                Atom::Key(k) => shared.push(k),
                _ => {
                    let (line, col) = self.here();
                    return Err(Diag {
                        line,
                        col,
                        msg: "`edges` takes only shared keys: `edges (start) style=edge { … }`"
                            .to_string(),
                    });
                }
            }
        }
        if !self.eat(&Tok::LBrace) {
            let (line, col) = self.here();
            return Err(Diag {
                line,
                col,
                msg: "`edges` arms must be placed inside `{ … }`".to_string(),
            });
        }
        let mut out = Vec::new();
        loop {
            self.skip_semi();
            match self.peek().map(|t| t.tok.clone()) {
                None => {
                    return Err(Diag {
                        line: self.last_line,
                        col: 1,
                        msg: "`edges`'s `{` has no closing `}`".to_string(),
                    });
                }
                Some(Tok::RBrace) => {
                    self.at += 1;
                    if out.is_empty() {
                        return Err(Diag {
                            line,
                            col,
                            msg: "`edges` needs at least one arm: write `(end) keys…;` inside the block".into(),
                        });
                    }
                    return Ok(out);
                }
                Some(Tok::LParen | Tok::Plus) => {
                    let (arm_line, arm_col) = self.here();
                    // An arm's end may be a step from the start it hangs on,
                    // which is the one point an arm has behind it.
                    let to = if matches!(self.peek().map(|t| &t.tok), Some(Tok::Plus)) {
                        self.relative()?
                    } else {
                        self.coord()?
                    };
                    let mut keys = Vec::new();
                    for atom in self.atoms()? {
                        match atom {
                            Atom::Key(k) => keys.push(k),
                            _ => {
                                return Err(Diag {
                                    line: arm_line,
                                    col: arm_col,
                                    msg: "An edge takes only keys: `(end) angle=45 arrow=start;`"
                                        .to_string(),
                                });
                            }
                        }
                    }
                    let mut angle = None;
                    let mut bad_angle = false;
                    keys.retain(|k| {
                        if k.name != "angle" {
                            return true;
                        }
                        if angle.is_some() {
                            return false;
                        }
                        match k.value {
                            Some(Value::Num(n)) => angle = Some(n as f32),
                            _ => bad_angle = true,
                        }
                        false
                    });
                    if bad_angle {
                        return Err(Diag {
                            line: arm_line,
                            col: arm_col,
                            msg: "`angle=` on an edge must be a number (in degrees)"
                                .to_string(),
                        });
                    }
                    keys.extend(shared.iter().cloned());
                    out.push(match angle {
                        Some(angle) => Stmt::Bend {
                            from: from.clone(),
                            to,
                            out_deg: angle,
                            in_deg: 180.0 - angle,
                            loose_out: 1.0,
                            loose_in: 1.0,
                            min_dist: 0.0,
                            keys,
                            line: arm_line,
                        },
                        None => Stmt::Line {
                            pts: vec![from.clone(), to],
                            steps: vec![Leg::Line],
                            closed: false,
                            keys,
                            line: arm_line,
                        },
                    });
                }
                Some(_) => {
                    let (line, col) = self.here();
                    return Err(Diag {
                        line,
                        col,
                        msg: "Each `edges` arm starts with `(end)`".to_string(),
                    });
                }
            }
        }
    }

    /// Whether the next token is this word.
    fn peek_word(&self, word: &str) -> bool {
        matches!(
            self.peek().map(|t| &t.tok),
            Some(Tok::Ident(w)) if w == word
        )
    }

    /// Collects atoms until `;` (consumed) or `{` (not consumed).
    fn atoms(&mut self) -> Result<Vec<Atom>, Diag> {
        let mut out = Vec::new();
        loop {
            let Some(here) = self.peek().map(|t| (t.tok.clone(), t.line, t.col)) else {
                return Err(Diag {
                    line: self.last_line,
                    col: 1,
                    msg: "Statement is missing a `;`".to_string(),
                });
            };
            let (tok, line, col) = here;
            match tok {
                Tok::Semi => {
                    self.at += 1;
                    return Ok(out);
                }
                Tok::LBrace => return Ok(out),
                Tok::RBrace => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "Statement is missing a `;`".to_string(),
                    });
                }
                Tok::LBracket | Tok::RBracket => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "`[…]` is used in only two places: options before a coordinate (`([shift=(10, 0)] 1, 1)`) and options before a label value (`label=[red]north:\"X\"`)"
                            .to_string(),
                    });
                }
                Tok::LParen => out.push(Atom::Coord(self.coord()?)),
                Tok::Plus => out.push(Atom::Coord(self.relative()?)),
                Tok::Str(s) => {
                    self.at += 1;
                    out.push(Atom::Str(s));
                }
                Tok::Color(c) => {
                    self.at += 1;
                    out.push(Atom::Key(Key {
                        name: "__color".to_string(),
                        value: Some(Value::Color(c)),
                        line,
                        col,
                    }));
                }
                Tok::Num(n) => {
                    self.at += 1;
                    out.push(Atom::Key(Key {
                        name: "__num".to_string(),
                        value: Some(Value::Num(n)),
                        line,
                        col,
                    }));
                }
                Tok::Eq => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "Unexpected `=` here".to_string(),
                    });
                }
                Tok::Ident(name) => {
                    self.at += 1;
                    if self.eat(&Tok::Eq) {
                        let value = self.value()?;
                        out.push(Atom::Key(Key {
                            name,
                            value: Some(value),
                            line,
                            col,
                        }));
                    } else {
                        // A bare flag, even when a block follows: the key is
                        // the key whether or not the next token is `{`.
                        out.push(Atom::Key(Key {
                            name,
                            value: None,
                            line,
                            col,
                        }));
                    }
                }
                Tok::Comma => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "Keys in a statement are separated by spaces, not commas"
                            .to_string(),
                    });
                }
                Tok::RParen => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "Unexpected `)`".to_string(),
                    });
                }
                // Between two coordinates these say how the step is walked;
                // inside one they are operators on a point. The two readings
                // never meet: a step word stands alone, an operator follows a
                // coordinate's `(`.
                Tok::Across => {
                    self.at += 1;
                    out.push(Atom::Leg(Leg::Across));
                }
                Tok::Down => {
                    self.at += 1;
                    out.push(Atom::Leg(Leg::Down));
                }
                Tok::Bang => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "`!` can appear only inside a coordinate, for example `(a ! 0.5 ! b)`".to_string(),
                    });
                }
                Tok::Range => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "`..` is used only in `fill=`: `fill=upper..lower`"
                            .to_string(),
                    });
                }
                Tok::Colon => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "`:` is used only in polar coordinates, written `(30:60)`: angle first, radius second"
                            .to_string(),
                    });
                }
            }
        }
    }

    /// `(…)`: an atom, then any number of operators.
    ///
    /// The operators are read left to right and each one sees the result so far,
    /// so `(a -| b -| c)` needs no brackets and means `((a -| b) -| c)`. Every
    /// right-hand side is an atom, never a chain: `-|` asks for one place, and a
    /// second chain there would be a second thing to read.
    /// `++(1, 0)` or `+(1, 0)`: a step from the point written before it. Both
    /// are TikZ's, and they differ in one thing: `++` moves the point that
    /// later steps measure from, `+` leaves it where it was.
    fn relative(&mut self) -> Result<Coord, Diag> {
        let (line, col) = self.here();
        self.at += 1;
        let advance = self.eat(&Tok::Plus);
        if !matches!(self.peek().map(|t| &t.tok), Some(Tok::LParen)) {
            return Err(Diag {
                line,
                col,
                msg: if advance {
                    "`++` must be followed by a coordinate, written `++(1, 0)`"
                        .to_string()
                } else {
                    "`+` must be followed by a coordinate, written `+(1, 0)`".to_string()
                },
            });
        }
        let step = self.coord()?;
        Ok(Coord::Rel {
            step: Box::new(step),
            advance,
        })
    }

    fn coord(&mut self) -> Result<Coord, Diag> {
        let Some(open) = self.bump() else {
            return Err(Diag {
                line: self.last_line,
                col: 1,
                msg: "Missing a coordinate".to_string(),
            });
        };
        if open.tok != Tok::LParen {
            return Err(Diag {
                line: open.line,
                col: open.col,
                msg: "Expected a coordinate `(x, y)` here".to_string(),
            });
        }
        // `([shift=(10, 0)] 1, 1)`: options for this one coordinate. TikZ calls
        // them transformations, and `shift` is the only one that moves a point
        // without changing what a number means.
        let moved = if matches!(self.peek().map(|t| t.tok.clone()), Some(Tok::LBracket))
        {
            Some(self.coord_options()?)
        } else {
            None
        };
        let (base, kind) = self.coord_atom()?;
        let base = match moved {
            Some(by) => Coord::Shift {
                by: Box::new(by),
                at: Box::new(base),
            },
            None => base,
        };
        let mut ops = Vec::new();
        loop {
            let (line, col) = self.here();
            match self.peek().map(|t| t.tok.clone()) {
                Some(Tok::Across) => {
                    self.at += 1;
                    ops.push(Op::Across(self.coord_operand("-|")?));
                }
                Some(Tok::Down) => {
                    self.at += 1;
                    ops.push(Op::Down(self.coord_operand("|-")?));
                }
                Some(Tok::Plus) => {
                    self.at += 1;
                    ops.push(self.offset()?);
                }
                Some(Tok::Bang) => {
                    self.at += 1;
                    // `(b ! (a) ! (c))`: a coordinate between the bangs is a
                    // foot of a perpendicular, TikZ's `($(b)!(a)!(c)$)`. A
                    // number there would be a share or a length instead, and
                    // the two never compete — an operand always starts with
                    // `(`, and a share always starts with a digit.
                    if matches!(self.peek().map(|t| t.tok.clone()), Some(Tok::LParen)) {
                        let through = self.coord()?;
                        if !self.eat(&Tok::Bang) {
                            let (line, col) = self.here();
                            return Err(Diag {
                                line,
                                col,
                                msg: "A projection takes three points: `(b ! (a) ! (c))`, with one `!` on each side of `(a)`"
                                    .to_string(),
                            });
                        }
                        let onto = self.coord()?;
                        ops.push(Op::Foot { through, onto });
                        continue;
                    }
                    let n = self.number()?;
                    if !n.is_finite() {
                        return Err(Diag {
                            line,
                            col,
                            msg: "Numbers inside `!…!` must be finite".to_string(),
                        });
                    }
                    // `1cm`: the word says this is a length, not a share. Any
                    // other word here is a unit we do not have, and guessing
                    // which one was meant would be a silent conversion.
                    let step = match self.peek().map(|t| t.tok.clone()) {
                        Some(Tok::Ident(w)) if w == "cm" => {
                            self.at += 1;
                            Step::Length(n * 60.0)
                        }
                        Some(Tok::Ident(w)) => {
                            return Err(Diag {
                                line,
                                col,
                                msg: format!(
                                    "`!{n}{w}!` uses an unknown unit. `!…!` has only two forms: a fraction `!0.5!`, or a length `!1cm!` (1cm = 60px)"
                                ),
                            });
                        }
                        _ => Step::Part(n),
                    };
                    if !self.eat(&Tok::Bang) {
                        let (line, col) = self.here();
                        return Err(Diag {
                            line,
                            col,
                            msg: "`!t!` is written `(a ! t ! b)`: one `!` on each side of `t`"
                                .to_string(),
                        });
                    }
                    // `!1cm!90:`: the ray turned before the step is taken. The
                    // angle is told from a literal pair by the colon that must
                    // follow it — `! 10, 4` is a point, `! 90: 10, 4` is a turn.
                    let turned = matches!(
                        (
                            self.peek().map(|t| t.tok.clone()),
                            self.tokens.get(self.at + 1).map(|t| t.tok.clone())
                        ),
                        (Some(Tok::Num(_)), Some(Tok::Colon))
                    );
                    let turn = if turned {
                        let angle = self.number()?;
                        self.eat(&Tok::Colon);
                        Some(angle)
                    } else {
                        None
                    };
                    ops.push(Op::Along {
                        step,
                        turn,
                        to: self.coord_operand("!t!")?,
                    });
                }
                _ => break,
            }
        }
        if !self.eat(&Tok::RParen) {
            let (line, col) = self.here();
            let msg = match kind {
                AtomKind::Name if ops.is_empty() => {
                    "A named coordinate is written `(name)`; a point on a path is written `(name, t)`"
                }
                AtomKind::PathPoint => {
                    "A point on a path is written `(name, t)`, where `t` is between 0 and 1"
                }
                AtomKind::Pair | AtomKind::Name => {
                    "Coordinate is missing its closing `)`"
                }
            };
            return Err(Diag {
                line,
                col,
                msg: msg.to_string(),
            });
        }
        if ops.is_empty() {
            Ok(base)
        } else {
            Ok(Coord::Derived {
                base: Box::new(base),
                ops,
            })
        }
    }

    /// The options before a coordinate, `[shift=(10, 0)]` or
    /// `[xshift=20]`. Only `shift` and its two one-axis spellings are read: the
    /// rest of what TikZ accepts in those brackets are styles and colours, which
    /// a coordinate has no use for here.
    fn coord_options(&mut self) -> Result<Coord, Diag> {
        self.at += 1; // `[`
        let mut moved: Option<Coord> = None;
        loop {
            let (line, col) = self.here();
            let Some(Token {
                tok: Tok::Ident(name),
                ..
            }) = self.peek()
            else {
                return Err(Diag {
                    line,
                    col,
                    msg: "Options before a coordinate are written `[shift=(10, 0)]`; expected a key".to_string(),
                });
            };
            let name = name.clone();
            self.at += 1;
            if !self.eat(&Tok::Eq) {
                return Err(Diag {
                    line,
                    col,
                    msg: format!(
                        "`{name}` is a coordinate option key; write `{name}=…`"
                    ),
                });
            }
            let value = match name.as_str() {
                "shift" => self.coord()?,
                "xshift" | "yshift" => {
                    let n = self.number()?;
                    if name == "xshift" {
                        Coord::Abs(n, 0.0)
                    } else {
                        Coord::Abs(0.0, n)
                    }
                }
                other => {
                    return Err(Diag {
                        line,
                        col,
                        msg: format!(
                            "Options before a coordinate accept only `shift=` / `xshift=` / `yshift=`, not `{other}=`"
                        ),
                    });
                }
            };
            if moved.is_some() {
                return Err(Diag {
                    line,
                    col,
                    msg:
                        "Write one shift: `shift=` and `xshift=` cannot be stacked on the same coordinate"
                            .to_string(),
                });
            }
            moved = Some(value);
            if !self.eat(&Tok::Comma) {
                break;
            }
        }
        if !self.eat(&Tok::RBracket) {
            let (line, col) = self.here();
            return Err(Diag {
                line,
                col,
                msg: "Options before a coordinate are missing the closing `]`"
                    .to_string(),
            });
        }
        Ok(moved.expect("checked"))
    }

    /// The atom at the head of a coordinate: `(10, 20)`, `(o)`, `(o, 0.5)`.
    fn coord_atom(&mut self) -> Result<(Coord, AtomKind), Diag> {
        // `(turn -45: 60)`: the word, then a step written bare — no brackets of
        // its own, because the brackets here belong to the coordinate. A point
        // may still be called `turn`; the word only means this when a number
        // follows it, since a named place is written `(turn)` or `(turn, 0.5)`.
        if let Some(Token {
            tok: Tok::Ident(word),
            ..
        }) = self.peek()
            && word == "turn"
            && matches!(
                self.tokens.get(self.at + 1).map(|t| &t.tok),
                Some(Tok::Num(_))
            )
        {
            self.at += 1;
            let step = self.step_pair().map_err(|d| Diag {
                line: d.line,
                col: d.col,
                msg: "`turn` must be followed by a step, like `++`: `(turn -45: 60)` or `(turn 1, 1)`"
                    .to_string(),
            })?;
            return Ok((
                Coord::Turn {
                    step: Box::new(step),
                },
                AtomKind::Pair,
            ));
        }
        match self.peek().map(|t| t.tok.clone()) {
            Some(Tok::Ident(name)) => {
                self.at += 1;
                if self.eat(&Tok::Comma) {
                    if name.contains('.') {
                        let (line, col) = self.here();
                        return Err(Diag {
                            line,
                            col,
                            msg: "A direction takes no `t`: `(name.direction)` is already a point".to_string(),
                        });
                    }
                    let t = self.number()?;
                    return Ok((Coord::OnPath { name, t }, AtomKind::PathPoint));
                }
                if let Some(dir) = self.aside_dir() {
                    let (line, col) = self.here();
                    let dist = match self.peek().map(|t| t.tok.clone()) {
                        Some(Tok::Num(n)) => {
                            self.at += 1;
                            if self.eat(&Tok::Comma) {
                                // A pair is one number per axis, so it needs
                                // both axes to walk on: `below 30, 20` would
                                // leave the first number with nowhere to go.
                                if dir.0 == 0 || dir.1 == 0 {
                                    let (line, col) = self.here();
                                    return Err(Diag {
                                        line,
                                        col,
                                        msg: "This direction has only one axis, so the second number of a pair has nowhere to go; for a pair, combine two direction words"
                                            .to_string(),
                                    });
                                }
                                Walk::Axes(n as f32, self.number()?)
                            } else {
                                Walk::Along(n as f32)
                            }
                        }
                        // No distance written: what `spacing` last said. TikZ
                        // falls back to `node distance`, which begins as a
                        // pair and may since have been written as one number.
                        _ => self.spacing,
                    };
                    let (x, y) = dist.pair();
                    if x < 0.0 || y < 0.0 {
                        return Err(Diag {
                            line,
                            col,
                            msg: "A relative placement distance cannot be negative"
                                .to_string(),
                        });
                    }
                    // `(w1.center below 42)`: a dot before the direction word
                    // says which anchor the step starts on. Without one it is
                    // the edge in that direction, which is the same table read
                    // with `dir` instead of a word.
                    let (base, anchor) = match name.split_once('.') {
                        Some((base, anchor)) => {
                            (base.to_string(), Some(anchor.to_string()))
                        }
                        None => (name, None),
                    };
                    return Ok((
                        Coord::Aside {
                            base,
                            anchor,
                            dir,
                            dist,
                            inherited: false,
                        },
                        AtomKind::Name,
                    ));
                }
                if let Some((base, anchor)) = name.split_once('.') {
                    return Ok((
                        Coord::Anchor {
                            name: base.to_string(),
                            anchor: anchor.to_string(),
                        },
                        AtomKind::Name,
                    ));
                }
                Ok((Coord::Named(name), AtomKind::Name))
            }
            _ => Ok((self.step_pair()?, AtomKind::Pair)),
        }
    }

    /// The two shapes a step takes: `1, 1` and `-45: 60`.
    ///
    /// `++` writes them inside brackets of their own, `turn` writes them right
    /// after the word, so the brackets are the caller's and this reads only what
    /// is between them.
    fn step_pair(&mut self) -> Result<Coord, Diag> {
        let x = self.number()?;
        // `30:60`: degrees, then a length. Written before the comma is asked
        // for, because the two forms share their first number and only the next
        // token says which one this is.
        if self.eat(&Tok::Colon) {
            let (line, col) = self.here();
            let radius = self.number()?;
            if radius < 0.0 {
                return Err(Diag {
                    line,
                    col,
                    msg: format!(
                        "Polar radius cannot be negative: `({x}:{radius})`. To go the other way, change the angle: `({}:{})`",
                        x + 180.0,
                        -radius
                    ),
                });
            }
            return Ok(Coord::Polar { angle: x, radius });
        }
        if !self.eat(&Tok::Comma) {
            let (line, col) = self.here();
            return Err(Diag {
                line,
                col,
                msg: "A coordinate is written `(x, y)`; the two numbers need a comma between them".to_string(),
            });
        }
        let y = self.number()?;
        Ok(Coord::Abs(x, y))
    }

    /// One or two of the four direction words, if they are next. Two must lie on
    /// different axes — `above left` and `left above` are the same corner, and
    /// `above below` is not a place, so the second word is left for the parser
    /// to complain about.
    fn aside_dir(&mut self) -> Option<(i8, i8)> {
        let first = self.peek_dir()?;
        self.at += 1;
        let Some(second) = self.peek_dir() else {
            return Some(first);
        };
        // One word names a side, two name a corner: a horizontal and a vertical.
        if (first.0 != 0) == (second.0 != 0) {
            return Some(first);
        }
        self.at += 1;
        Some((first.0 + second.0, first.1 + second.1))
    }

    /// The direction word at the cursor, without taking it.
    fn peek_dir(&self) -> Option<(i8, i8)> {
        let Some(Token {
            tok: Tok::Ident(word),
            ..
        }) = self.peek()
        else {
            return None;
        };
        DIRS.iter()
            .find(|(name, _)| name == word)
            .map(|(_, dir)| *dir)
    }

    /// The right-hand side of `-|`, `|-` or `!t!`: one atom, written without its
    /// own brackets — `(o -| p)`, `(a -| 10, 20)`.
    fn coord_operand(&mut self, op: &str) -> Result<Coord, Diag> {
        let hint = |d: Diag| Diag {
            line: d.line,
            col: d.col,
            msg: format!(
                "`{op}` must be followed by a coordinate, such as `p` or `10, 20`"
            ),
        };
        match self.peek().map(|t| t.tok.clone()) {
            Some(Tok::Ident(_)) => self.coord_atom().map(|(c, _)| c),
            Some(Tok::Num(_)) => self.coord_atom().map(|(c, _)| c).map_err(hint),
            _ => {
                let (line, col) = self.here();
                Err(hint(Diag {
                    line,
                    col,
                    msg: String::new(),
                }))
            }
        }
    }

    /// The pair after `+`: `(0, 6)`, brackets and all, because a bare `0, 6`
    /// there would read as the second half of the coordinate itself.
    fn offset(&mut self) -> Result<Op, Diag> {
        let (line, col) = self.here();
        if !self.eat(&Tok::LParen) {
            return Err(Diag {
                line,
                col,
                msg: "`+` must be followed by a pair of numbers, written `(0, 6)`"
                    .to_string(),
            });
        }
        let dx = self.number()?;
        if !self.eat(&Tok::Comma) {
            let (line, col) = self.here();
            return Err(Diag {
                line,
                col,
                msg: "`+` must be followed by a pair of numbers, written `(0, 6)`"
                    .to_string(),
            });
        }
        let dy = self.number()?;
        if !self.eat(&Tok::RParen) {
            let (line, col) = self.here();
            return Err(Diag {
                line,
                col,
                msg: "`+` must be followed by a pair of numbers, written `(0, 6)`"
                    .to_string(),
            });
        }
        Ok(Op::Offset(dx, dy))
    }

    /// A number where the drawing wants one: a length or a coordinate, which the
    /// IR holds as `f32`.
    fn number(&mut self) -> Result<f32, Diag> {
        match self.peek().map(|t| t.tok.clone()) {
            Some(Tok::Num(n)) => {
                self.at += 1;
                Ok(n as f32)
            }
            _ => {
                let (line, col) = self.here();
                Err(Diag {
                    line,
                    col,
                    msg: "Expected a number here".to_string(),
                })
            }
        }
    }

    /// One value after `=`: a scalar, or two scalars joined by `..`.
    ///
    /// Only `fill=` has a use for the range form — a shade between two ends —
    /// and whether the ends are colours is settled where colours are read, not
    /// here. Keeping the shape generic means the parser does not have to know
    /// which keys are paints.
    fn value(&mut self) -> Result<Value, Diag> {
        // `[red]north:"X"` and `{stroke=blue}` both stand in front of, or in
        // place of, a value: the first is a mark's options, the second a key's
        // own group of keys.
        if self.eat(&Tok::LBracket) {
            let opts = self.bracket_keys(Tok::RBracket, "The mark's option list")?;
            let rest = self.value()?;
            return Ok(Value::Opts(opts, Box::new(rest)));
        }
        if self.eat(&Tok::LBrace) {
            let keys = self.bracket_keys(Tok::RBrace, "This key group")?;
            return Ok(Value::Keys(keys));
        }
        let first = self.scalar_value()?;
        if self.eat(&Tok::Range) {
            let second = self.scalar_value()?;
            return Ok(Value::Range(Box::new(first), Box::new(second)));
        }
        if self.eat(&Tok::Colon) {
            let second = self.scalar_value()?;
            return Ok(Value::Beside(Box::new(first), Box::new(second)));
        }
        Ok(first)
    }

    /// The keys between a pair of brackets, in the shape a statement's keys
    /// have: space-separated, `键` or `键=值`, and a value may again be a list.
    ///
    /// `close` is `]` for a mark's options and `}` for a group of keys; `what`
    /// names the list in the sentence a mistake earns.
    fn bracket_keys(&mut self, close: Tok, what: &str) -> Result<Vec<Key>, Diag> {
        let mut out = Vec::new();
        loop {
            let Some((tok, line, col)) =
                self.peek().map(|t| (t.tok.clone(), t.line, t.col))
            else {
                return Err(Diag {
                    line: self.last_line,
                    col: 1,
                    msg: format!("{what} is missing its closing delimiter"),
                });
            };
            match tok {
                Tok::RBracket if close == Tok::RBracket => {
                    self.at += 1;
                    return Ok(out);
                }
                Tok::RBrace if close == Tok::RBrace => {
                    self.at += 1;
                    return Ok(out);
                }
                Tok::Ident(name) => {
                    self.at += 1;
                    let value = if self.eat(&Tok::Eq) {
                        Some(self.value()?)
                    } else {
                        None
                    };
                    out.push(Key {
                        name,
                        value,
                        line,
                        col,
                    });
                }
                // A colour literal stands where a colour word does:
                // `label=[#ff0000]north:"X"` is TikZ's `label={[red]…}` with
                // the ink written out.
                Tok::Color(c) => {
                    self.at += 1;
                    out.push(Key {
                        name: "color".to_string(),
                        value: Some(Value::Color(c)),
                        line,
                        col,
                    });
                }
                // The manual writes the options inside braces, because TeX
                // needs them for the commas: `label={[red]above:X}`. A value
                // here is not a comma-separated argument, so the braces are
                // one level too many.
                Tok::LBracket if close == Tok::RBrace => {
                    return Err(Diag {
                        line,
                        col,
                        msg: "TikZ's `label={[red]above:X}` drops the braces here: `label=[red]north:\"X\"`"
                            .to_string(),
                    });
                }
                _ => {
                    return Err(Diag {
                        line,
                        col,
                        msg: format!(
                            "{what}: write `key` or `key=value`, separated by spaces"
                        ),
                    });
                }
            }
        }
    }

    /// Three or more plain numbers in brackets, or nothing taken at all.
    ///
    /// Tried on every bracket, and given back when what follows is not a list:
    /// `(名字)` and `(名字, 0.5)` open with the same token, and two numbers in
    /// brackets are a `Pair` — a coordinate, which is what they were.
    fn number_list(&mut self) -> Option<Vec<f32>> {
        let save = self.at;
        if !self.eat(&Tok::LParen) {
            return None;
        }
        let mut nums = Vec::new();
        loop {
            let Some(Tok::Num(n)) = self.peek().map(|t| t.tok.clone()) else {
                self.at = save;
                return None;
            };
            self.at += 1;
            nums.push(n as f32);
            match self.peek().map(|t| t.tok.clone()) {
                Some(Tok::Comma) => self.at += 1,
                Some(Tok::RParen) => {
                    self.at += 1;
                    break;
                }
                _ => {
                    self.at = save;
                    return None;
                }
            }
        }
        if nums.len() >= 3 {
            Some(nums)
        } else {
            self.at = save;
            None
        }
    }

    fn scalar_value(&mut self) -> Result<Value, Diag> {
        match self.peek().map(|t| t.tok.clone()) {
            Some(Tok::LParen) => {
                if let Some(list) = self.number_list() {
                    return Ok(Value::List(list));
                }
                Ok(Value::Coord(self.coord()?))
            }
            Some(Tok::Color(c)) => {
                self.at += 1;
                Ok(Value::Color(c))
            }
            Some(Tok::Str(s)) => {
                self.at += 1;
                Ok(Value::Str(s))
            }
            Some(Tok::Num(n)) => {
                self.at += 1;
                if self.eat(&Tok::Comma) {
                    let m = self.number()?;
                    Ok(Value::Pair(n as f32, m))
                } else {
                    Ok(Value::Num(n))
                }
            }
            Some(Tok::Ident(name)) => {
                self.at += 1;
                Ok(Value::Ident(name))
            }
            _ => {
                let (line, col) = self.here();
                Err(Diag {
                    line,
                    col,
                    msg: "`=` must be followed by a value".to_string(),
                })
            }
        }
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

/// Removes a bare flag from a key list and says whether it was there.
///
/// `fit` and `close` are said with a word and no value, and both are part of
/// what the statement *is* rather than something a style can hand it. Taking it
/// out here also keeps it from being reported later as an unknown key.
fn take_flag(keys: &mut Vec<Key>, name: &str) -> bool {
    let mut found = false;
    keys.retain(|k| {
        let hit = k.name == name && k.value.is_none();
        found |= hit;
        !hit
    });
    found
}

/// Reads the atoms of a `line`: points, with `sin`, `cos`, `-|` or `|-`
/// optionally said between two of them to say how that step is walked instead
/// of a straight segment.
fn build_line(atoms: Vec<Atom>, line: u32, col: u32) -> Result<Stmt, Diag> {
    let mut pts: Vec<Coord> = Vec::new();
    let mut steps: Vec<Leg> = Vec::new();
    let mut next = Leg::Line;
    let mut said = false;
    let mut keys = Vec::new();
    for atom in atoms {
        // A bare word is lexed as a flag, so `sin` and `cos` arrive as keys with
        // no value. They are not options: they say what the next step is.
        let atom = match atom {
            Atom::Key(k)
                if k.value.is_none() && (k.name == "sin" || k.name == "cos") =>
            {
                Atom::Leg(if k.name == "sin" { Leg::Sin } else { Leg::Cos })
            }
            other => other,
        };
        match atom {
            Atom::Coord(c) => {
                if !pts.is_empty() {
                    steps.push(next);
                }
                pts.push(c);
                next = Leg::Line;
                said = false;
            }
            Atom::Leg(leg) => {
                if pts.is_empty() {
                    return Err(Diag {
                        line,
                        col,
                        msg: format!(
                            "`{}` describes the segment between two points, but there is no previous point yet",
                            leg_word(leg)
                        ),
                    });
                }
                if said {
                    return Err(Diag {
                        line,
                        col,
                        msg: format!(
                            "A segment takes only one way of walking: `{}` and `{}` cannot describe the same step",
                            leg_word(next),
                            leg_word(leg)
                        ),
                    });
                }
                said = true;
                next = leg;
            }
            Atom::Key(k) => keys.push(k),
            // A string on a `line` has never meant anything; keep it that way.
            Atom::Str(_) | Atom::Ident(_) => {
                return Err(Diag {
                    line,
                    col,
                    msg: "`line` accepts only coordinates, path steps, and keys, not a standalone string or name".into(),
                });
            }
        }
    }
    if said {
        return Err(Diag {
            line,
            col,
            msg: format!(
                "`{}` must be followed by a point for that segment to be drawn",
                leg_word(next)
            ),
        });
    }
    // A single `turn` is a line of its own: it starts at the end of the
    // previous stroke, so the compiled path has two points even though the file
    // wrote one. Every other single coordinate has nothing to walk to.
    if pts.len() < 2 && !matches!(pts.first(), Some(Coord::Turn { .. })) {
        return Err(Diag {
            line,
            col,
            msg: format!(
                "`line` needs at least two coordinates; here there is only {}",
                pts.len()
            ),
        });
    }
    let closed = keys.iter().any(|k| k.name == "close" && k.value.is_none());
    keys.retain(|k| !(k.name == "close" && k.value.is_none()));
    Ok(Stmt::Line {
        pts,
        steps,
        closed,
        keys,
        line,
    })
}

/// How a step is written, for the messages that name one.
fn leg_word(leg: Leg) -> &'static str {
    match leg {
        Leg::Line => "straight",
        Leg::Sin => "sin",
        Leg::Cos => "cos",
        Leg::Across => "-|",
        Leg::Down => "|-",
    }
}

fn build_stmt(word: &str, atoms: Vec<Atom>, line: u32, col: u32) -> Result<Stmt, Diag> {
    // A `line` reads its atoms in order, because `sin` and `cos` say what the
    // step to the next point is; every other statement just collects them.
    if word == "line" {
        return build_line(atoms, line, col);
    }
    let mut coords = Vec::new();
    let mut strings = Vec::new();
    let mut keys = Vec::new();
    for atom in atoms {
        match atom {
            Atom::Coord(c) => coords.push(c),
            Atom::Str(s) => strings.push(s),
            Atom::Key(k) => keys.push(k),
            Atom::Leg(leg) => {
                return Err(Diag {
                    line,
                    col,
                    msg: format!(
                        "`{}` describes how to walk between two points in `line`; `{word}` has no such step",
                        leg_word(leg)
                    ),
                });
            }
            Atom::Ident(_) => {}
        }
    }
    // Only deduplicate keys consumed here; repeatable marks stay in order.
    let single: &[&str] = match word {
        "bend" => &[
            "angle",
            "out",
            "in",
            "looseness",
            "outloose",
            "inloose",
            "mindist",
        ],
        "parabola" => &["apex", "bendpos", "height"],
        "brace" => &["amp", "aspect"],
        "arc" => &["center", "r", "from", "to"],
        "wedge" => &["center", "inner", "outer", "from", "to"],
        "trim" => &["left", "right"],
        "grid" => &["step"],
        "circle" => &["r", "through"],
        "point" => &["name"],
        "meet" => &["name", "take"],
        _ => &[],
    };
    let mut seen = Vec::new();
    keys.retain(|key| {
        if !single.contains(&key.name.as_str()) {
            return true;
        }
        if seen.contains(&key.name) {
            return false;
        }
        seen.push(key.name.clone());
        true
    });
    let bad = |msg: String| Diag { line, col, msg };
    if !matches!(word, "text" | "math" | "tree" | "clip" | "bbox" | "trim")
        && !strings.is_empty()
    {
        return Err(bad(format!(
            "`{word}` does not accept standalone strings: write text in the corresponding key or text statement"
        )));
    }
    if matches!(word, "arc" | "wedge") && !coords.is_empty() {
        return Err(bad(format!(
            "`{word}` takes its center in `center=`, not as a standalone coordinate"
        )));
    }
    match word {
        "curve" => {
            if coords.len() < 4 || (coords.len() - 4) % 3 != 0 {
                return Err(bad(format!(
                    "`curve` needs four coordinates (start, two control points, end), and three more for each additional cubic segment; here it got {}",
                    coords.len()
                )));
            }
            Ok(Stmt::Curve {
                pts: coords,
                keys,
                line,
            })
        }
        "spline" => {
            if coords.len() < 2 {
                return Err(bad(format!(
                    "`spline` needs at least two coordinates (one curve segment between adjacent points); here it got {}",
                    coords.len()
                )));
            }
            // A spline has no vertex to round and no chord to wave along, so
            // neither key has anything to work on. Said here rather than left
            // for the key reader, which would report an unused key instead of
            // the reason.
            if let Some(k) = keys.iter().find(|k| k.name == "corner" || k.name == "wave")
            {
                let why = match k.name.as_str() {
                    "corner" => {
                        "`spline` has no corners: a corner is formed by two straight edges, and a spline is a chain of curves"
                    }
                    _ => {
                        "`wave=` waves along the straight chord between two points, and `spline` has no chord"
                    }
                };
                return Err(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("`{}` cannot be combined with `spline`: {why}", k.name),
                });
            }
            // `close` is a flag rather than a key, read the way `line` reads it.
            let closed = keys.iter().any(|k| k.name == "close" && k.value.is_none());
            keys.retain(|k| !(k.name == "close" && k.value.is_none()));
            Ok(Stmt::Spline {
                pts: coords,
                closed,
                keys,
                line,
            })
        }
        "bend" => {
            if coords.len() != 2 {
                return Err(bad(format!(
                    "`bend` needs two coordinates (start and end); here it got {}",
                    coords.len()
                )));
            }
            let mut it = coords.into_iter();
            let from = it.next().expect("two");
            let to = it.next().expect("two");
            // PGF's defaults: `bend angle` is 30 (`tikzlibrarytopaths.code.tex:25`),
            // and `bend left` sets the far end to `180 − out` (`:36-39`). The
            // three keys are TikZ's `out`, `in` and `looseness`; `out` and `in`
            // are measured off the chord here, which TikZ writes `relative`.
            let mut angle = None;
            let mut out = None;
            let mut far = None;
            let mut loose = None;
            let mut loose_out = None;
            let mut loose_in = None;
            let mut mindist = None;
            let mut bad = None;
            keys.retain(|k| {
                let slot = match k.name.as_str() {
                    "angle" => &mut angle,
                    "out" => &mut out,
                    "in" => &mut far,
                    "looseness" => &mut loose,
                    "outloose" => &mut loose_out,
                    "inloose" => &mut loose_in,
                    "mindist" => &mut mindist,
                    _ => return true,
                };
                match k.value {
                    Some(Value::Num(n)) => *slot = Some(n as f32),
                    _ => bad = Some((k.line, k.col, k.name.clone())),
                }
                false
            });
            if let Some((line, col, name)) = bad {
                return Err(Diag {
                    line,
                    col,
                    msg: format!("`bend`'s `{name}=` must be a number"),
                });
            }
            if angle.is_some() && (out.is_some() || far.is_some()) {
                return Err(Diag {
                    line,
                    col: 1,
                    msg: "`bend` can take either `angle=` or `out=` / `in=`, not both"
                        .to_string(),
                });
            }
            let out = out.or(angle).unwrap_or(30.0);
            let far = far.unwrap_or(180.0 - out);
            // `looseness=` sets both ends; `outloose=` / `inloose=` then speak
            // for one end each, the way PGF's `out looseness` overrides the
            // shared `looseness` (`tikzlibrarytopaths.code.tex:62-64`).
            let loose = loose.unwrap_or(1.0);
            let loose_out = loose_out.unwrap_or(loose);
            let loose_in = loose_in.unwrap_or(loose);
            let min_dist = mindist.unwrap_or(0.0);
            for (n, name) in [
                (loose, "looseness"),
                (loose_out, "outloose"),
                (loose_in, "inloose"),
                (min_dist, "mindist"),
            ] {
                if n < 0.0 {
                    return Err(Diag {
                        line,
                        col: 1,
                        msg: format!("`bend`'s `{name}=` cannot be negative"),
                    });
                }
            }
            Ok(Stmt::Bend {
                from,
                to,
                out_deg: out,
                in_deg: far,
                loose_out,
                loose_in,
                min_dist,
                keys,
                line,
            })
        }
        "parabola" => {
            if coords.len() != 2 {
                return Err(bad(format!(
                    "`parabola` needs two coordinates (start and end); here it got {}",
                    coords.len()
                )));
            }
            let mut it = coords.into_iter();
            let from = it.next().expect("two");
            let to = it.next().expect("two");
            // Three ways to say where the curve turns: a point (`apex=`), a
            // place on the chord (`bendpos=`), and the height above that place
            // (`height=`). TikZ spells the point `bend` and the height
            // `parabola height`; the place is its `bend pos`.
            let mut apex = None;
            let mut at = None;
            let mut height = None;
            let mut bad_key = None;
            keys.retain(|k| match (k.name.as_str(), &k.value) {
                ("apex", Some(Value::Coord(c))) => {
                    apex = Some(c.clone());
                    false
                }
                ("bendpos", Some(Value::Num(n))) => {
                    at = Some(*n as f32);
                    false
                }
                ("height", Some(Value::Num(n))) => {
                    height = Some(*n as f32);
                    false
                }
                ("apex" | "bendpos" | "height", _) => {
                    bad_key = Some((k.line, k.col, k.name.clone()));
                    false
                }
                _ => true,
            });
            if let Some((line, col, name)) = bad_key {
                return Err(Diag {
                    line,
                    col,
                    msg: format!(
                        "`parabola`'s `{name}=` must be {}",
                        match name.as_str() {
                            "apex" => "a coordinate",
                            _ => "a number",
                        }
                    ),
                });
            }
            if apex.is_some() && (at.is_some() || height.is_some()) {
                return Err(bad(
                    "`parabola`'s `apex=` already places the vertex; `bendpos=` / `height=` cannot also be given"
                        .to_string(),
                ));
            }
            // `parabola height=` on its own is TikZ's shortcut for a bend at the
            // middle of the chord, lifted by that height (`bend pos=.5,
            // bend={+(0,h)}`), so the middle is the default when a height is
            // given and the start is the default otherwise.
            let at = at.unwrap_or(if height.is_some() { 0.5 } else { 0.0 });
            if !(0.0..=1.0).contains(&at) {
                return Err(bad(format!(
                    "`parabola`'s `bendpos=` says where the vertex lies along the chord, within `0..=1`; here {at}"
                )));
            }
            Ok(Stmt::Parabola {
                from,
                to,
                apex,
                at,
                height: height.unwrap_or(0.0),
                keys,
                line,
            })
        }
        "brace" => {
            if coords.len() != 2 {
                return Err(bad(format!(
                    "`brace` needs two coordinates (the two ends of the interval); here it got {}",
                    coords.len()
                )));
            }
            let mut it = coords.into_iter();
            let from = it.next().expect("two");
            let to = it.next().expect("two");
            // `mirror` is a bare key like `close`: it says which side.
            let mirror = keys.iter().any(|k| k.name == "mirror" && k.value.is_none());
            keys.retain(|k| !(k.name == "mirror" && k.value.is_none()));
            let mut amp = None;
            let mut aspect = None;
            let mut bad_key = None;
            keys.retain(|k| {
                let slot = match k.name.as_str() {
                    "amp" => &mut amp,
                    "aspect" => &mut aspect,
                    _ => return true,
                };
                match k.value {
                    Some(Value::Num(n)) => *slot = Some(n as f32),
                    _ => bad_key = Some((k.line, k.col, k.name.clone())),
                }
                false
            });
            if let Some((line, col, name)) = bad_key {
                return Err(Diag {
                    line,
                    col,
                    msg: format!("`brace`'s `{name}=` must be a number"),
                });
            }
            let amp = amp.unwrap_or(10.0);
            let aspect = aspect.unwrap_or(0.5);
            if amp <= 0.0 {
                return Err(bad(format!(
                    "`brace`'s `amp=` is how far the tip rises from the chord and must be greater than 0; here {}",
                    amp
                )));
            }
            if !(0.0..=1.0).contains(&aspect) {
                return Err(bad(format!(
                    "`brace`'s `aspect=` says where the tip lies along the chord, within `0..=1`; here {}",
                    aspect
                )));
            }
            Ok(Stmt::Brace {
                from,
                to,
                amp,
                aspect,
                mirror,
                keys,
                line,
            })
        }
        "arc" => {
            let mut center = None;
            let mut r = None;
            let mut from = None;
            let mut to = None;
            keys.retain(|k| match (k.name.as_str(), &k.value) {
                ("center", Some(Value::Coord(c))) => {
                    center = Some(c.clone());
                    false
                }
                ("r", Some(Value::Num(n))) => {
                    r = Some(*n as f32);
                    false
                }
                ("from", Some(Value::Num(n))) => {
                    from = Some(*n as f32);
                    false
                }
                ("to", Some(Value::Num(n))) => {
                    to = Some(*n as f32);
                    false
                }
                _ => true,
            });
            let (Some(r), Some(from), Some(to)) = (r, from, to) else {
                return Err(bad(
                    "`arc` requires all three of `r=`, `from=`, and `to=` (`center=` is optional; without it the arc starts at the end of the previous stroke)"
                        .to_string(),
                ));
            };
            // SVG reads a zero radius as a straight line and a negative one as
            // its absolute value, so neither is a drawing of an arc.
            if !(r > 0.0 && r.is_finite()) {
                return Err(bad(format!(
                    "`arc`'s `r=` must be positive; here it is `{r}`"
                )));
            }
            Ok(Stmt::Arc {
                center,
                r,
                from,
                to,
                keys,
                line,
            })
        }
        "wedge" => {
            let mut center = None;
            let mut inner = None;
            let mut outer = None;
            let mut from = None;
            let mut to = None;
            keys.retain(|k| match (k.name.as_str(), &k.value) {
                ("center", Some(Value::Coord(c))) => {
                    center = Some(c.clone());
                    false
                }
                ("inner", Some(Value::Num(n))) => {
                    inner = Some(*n as f32);
                    false
                }
                ("outer", Some(Value::Num(n))) => {
                    outer = Some(*n as f32);
                    false
                }
                ("from", Some(Value::Num(n))) => {
                    from = Some(*n as f32);
                    false
                }
                ("to", Some(Value::Num(n))) => {
                    to = Some(*n as f32);
                    false
                }
                _ => true,
            });
            let (Some(center), Some(inner), Some(outer), Some(from), Some(to)) =
                (center, inner, outer, from, to)
            else {
                return Err(bad(
                    "`wedge` requires all five of `center=`, `inner=`, `outer=`, `from=`, and `to=`"
                        .to_string(),
                ));
            };
            if inner < 0.0 {
                return Err(bad(format!(
                    "`wedge`'s `inner=` cannot be negative; here it is `{inner}`"
                )));
            }
            if inner >= outer {
                return Err(bad(format!(
                    "`wedge`'s `inner=` must be less than `outer=`; here {inner} ≥ {outer}"
                )));
            }
            Ok(Stmt::Wedge {
                center,
                inner,
                outer,
                from,
                to,
                keys,
                line,
            })
        }
        // `bbox (0, 0) (120, 80);` — the frame is written down, not measured.
        // Two corners like the two-corner `rect`, and nothing else: a key here
        // would have nothing to say, because this statement draws no shape.
        "bbox" => {
            if !keys.is_empty() || !strings.is_empty() {
                return Err(bad(
                    "`bbox` takes only two corners: `bbox (0, 0) (120, 80);`"
                        .to_string(),
                ));
            }
            if coords.len() != 2 {
                return Err(bad(format!(
                    "`bbox` needs two corner coordinates (the figure's frame); here it got {}",
                    coords.len()
                )));
            }
            let mut it = coords.into_iter();
            Ok(Stmt::Bbox {
                a: it.next().expect("two"),
                b: it.next().expect("two"),
                line,
            })
        }
        // `clip (hole);` — the rest of the picture shows only inside that face.
        // One name, no keys: what a window shows is not a thing to style, and
        // its outline is read off the shape the name already stands for.
        "clip" => {
            if !keys.is_empty() || !strings.is_empty() {
                return Err(bad(
                    "`clip` takes only one name: `clip (hole);`".to_string()
                ));
            }
            if coords.len() != 1 {
                return Err(bad(format!(
                    "`clip` needs a name (a named shape or path); here it got {} coordinates",
                    coords.len()
                )));
            }
            let Coord::Named(name) = coords.into_iter().next().expect("one") else {
                return Err(bad(
                    "`clip` needs a name: `clip (hole);`, where `hole` is a named shape or path"
                        .to_string(),
                ));
            };
            Ok(Stmt::Clip { name, line })
        }
        // `trim left=0 right=120;` — one statement for TikZ's two picture
        // options, because both cut the same column and an author who writes
        // one usually writes the other.
        "trim" => {
            if !coords.is_empty() || !strings.is_empty() {
                return Err(bad(
                    "`trim` takes only `left=` / `right=`: `trim left=0;`".to_string()
                ));
            }
            let (mut left, mut right) = (None, None);
            let mut wrong = None;
            keys.retain(|k| {
                let slot = match k.name.as_str() {
                    "left" => &mut left,
                    "right" => &mut right,
                    _ => return true,
                };
                match k.value {
                    Some(Value::Num(n)) => *slot = Some(n as f32),
                    _ => wrong = Some((k.line, k.col, k.name.clone())),
                }
                false
            });
            if let Some((line, col, name)) = wrong {
                return Err(Diag {
                    line,
                    col,
                    msg: format!(
                        "`trim`'s `{name}=` must be an x coordinate (a number, in logical pixels)"
                    ),
                });
            }
            if let Some(k) = keys.first() {
                return Err(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`trim` accepts only `left=` and `right=`, not `{}`",
                        k.name
                    ),
                });
            }
            if left.is_none() && right.is_none() {
                return Err(bad(
                    "`trim` needs `left=` or `right=`: `trim left=0;`".to_string()
                ));
            }
            Ok(Stmt::Trim { left, right, line })
        }
        "rect" => {
            // How many coordinates a `rect` takes depends on whether it is
            // sized or fitted, and `size=` may come from a style. Parse takes
            // any number and the compiler says which form was meant, so one
            // question has one answer (`docs/DESIGN.md`).
            let fit = take_flag(&mut keys, "fit");
            if coords.is_empty() {
                return Err(bad(
                    "`rect` needs coordinates: two corners, `size=` plus one point, or `fit` around a group of things"
                        .to_string(),
                ));
            }
            Ok(Stmt::Rect {
                pts: coords,
                fit,
                keys,
                line,
            })
        }
        "ellipse" => {
            // Same division as `rect`: how many coordinates are meant depends
            // on `size=` / `fit` / `text=`, and `size=` may arrive through a
            // style, so the parser takes any number and the compiler decides.
            let fit = take_flag(&mut keys, "fit");
            if coords.is_empty() {
                return Err(bad(
                    "`ellipse` needs a center coordinate, or `fit` around a group of things".to_string(),
                ));
            }
            Ok(Stmt::Ellipse {
                pts: coords,
                fit,
                keys,
                line,
            })
        }
        "grid" => {
            if coords.len() != 2 {
                return Err(bad(format!(
                    "`grid` needs two corner coordinates; here it got {}",
                    coords.len()
                )));
            }
            // One number for both axes, or one coordinate for the two: `step=40`
            // and `step=(40, 60)`. A bare `40,60` is the pair spelling and means
            // the same thing, because every other key writes a pair that way.
            let mut step = None;
            let mut wrong = None;
            keys.retain(|k| {
                if k.name != "step" {
                    return true;
                }
                step = match k.value {
                    Some(Value::Num(n)) => Some((n as f32, n as f32)),
                    Some(Value::Pair(a, b)) => Some((a, b)),
                    Some(Value::Coord(Coord::Abs(a, b))) => Some((a, b)),
                    _ => {
                        wrong = Some((k.line, k.col));
                        None
                    }
                };
                false
            });
            if let Some((line, col)) = wrong {
                return Err(Diag {
                    line,
                    col,
                    msg: "`step=` must be a number or a pair of numbers: `step=40`, `step=40,60`, or `step=(40,60)`"
                        .to_string(),
                });
            }
            let Some(step) = step else {
                return Err(bad(
                    "`grid` needs a `step=`: `step=40`, `step=40,60`, or `step=(40,60)`"
                        .to_string(),
                ));
            };
            let mut it = coords.into_iter();
            Ok(Stmt::Grid {
                a: it.next().expect("two"),
                b: it.next().expect("two"),
                step,
                keys,
                line,
            })
        }
        "circle" => {
            let fit = take_flag(&mut keys, "fit");
            if coords.is_empty() {
                return Err(bad(
                    "`circle` needs a center coordinate, or `fit` around a group of things".to_string()
                ));
            }
            let mut r = None;
            let mut through = None;
            let mut bad_through = false;
            let mut bad_radius = None;
            keys.retain(|k| {
                if k.name == "r" {
                    if let Some(Value::Num(n)) = k.value {
                        r = Some(n);
                    } else {
                        bad_radius = Some((k.line, k.col));
                    }
                    false
                } else if k.name == "through" {
                    match &k.value {
                        Some(Value::Ident(n)) => through = Some(n.clone()),
                        _ => bad_through = true,
                    }
                    false
                } else {
                    true
                }
            });
            if let Some((line, col)) = bad_radius {
                return Err(Diag {
                    line,
                    col,
                    msg: "`circle`'s `r=` must be a number".into(),
                });
            }
            if bad_through {
                return Err(bad(
                    "`through=` takes a name: `circle (A) through=B`, and the radius is the distance between the two points"
                        .to_string(),
                ));
            }
            if r.is_some() && through.is_some() {
                return Err(bad(
                    "`r=` and `through=` are mutually exclusive: the radius is either written out or the distance to the other point"
                        .to_string(),
                ));
            }
            // A circle that holds words takes its radius from them, the way a
            // node's shape does; `r=` is then the written-down form of the same
            // thing, and the two are refused together farther in.
            let words = keys.iter().any(|k| k.name == "text" || k.name == "math");
            if !fit && r.is_none() && through.is_none() && !words {
                return Err(bad(
                    "`circle` needs an `r=` / `through=`, or a `text=` / `math=` to size it from its content"
                        .to_string(),
                ));
            }
            Ok(Stmt::Circle {
                pts: coords,
                r: r.map(|n| n as f32),
                through,
                fit,
                keys,
                line,
            })
        }
        "text" | "math" => {
            // A label is often a measurement rather than a sentence, and a row
            // can be one on this tick and the other on the next: `text` takes a
            // number as well as a string, and this statement says how the number
            // is written. A string prints as it stands.
            let body = match (strings.len(), printed_number(&mut keys)) {
                (_, Err(msg)) => return Err(bad(msg)),
                (1, Ok(None)) => strings.remove(0),
                (0, Ok(Some(number))) => number,
                _ => {
                    return Err(bad(format!(
                        "`{word}` is written `{word} (x, y) \"…\" keys…;`"
                    )));
                }
            };
            if coords.len() != 1 {
                return Err(bad(format!(
                    "`{word}` is written `{word} (x, y) \"…\" keys…;`"
                )));
            }
            let at = coords.remove(0);
            // A run has no `opacity`. It would be accepted as a style key and
            // then dropped — the sentence compiles, the picture does not change,
            // and the author is left looking at a line that should be gone. Two
            // things already say what this was meant to say: a faint line puts
            // the alpha on its colour (`text_dim@0.4`), and a line that should
            // not be there at all is an empty string (zero wide).
            if keys.iter().any(|key| key.name == "opacity") {
                return Err(bad(
                    "Text has no `opacity=`: put the fade on the color (`color=text_dim@0.4`), or supply an empty string to hide it"
                        .to_string(),
                ));
            }
            if word == "text" {
                Ok(Stmt::Text {
                    at,
                    text: body,
                    keys,
                    line,
                })
            } else {
                Ok(Stmt::Math {
                    at,
                    latex: body,
                    keys,
                    line,
                })
            }
        }
        "tree" => {
            if coords.len() != 1 || strings.len() != 1 {
                return Err(bad(
                    "`tree` is written `tree (x, y) \"((A,B),C);\" keys…;`".to_string(),
                ));
            }
            Ok(Stmt::Tree {
                at: coords.remove(0),
                newick: strings.remove(0),
                keys,
                line,
            })
        }
        "point" => {
            if coords.len() != 1 {
                return Err(bad("`point` needs one coordinate".to_string()));
            }
            let mut name = None;
            let mut dot = false;
            keys.retain(|k| match (k.name.as_str(), &k.value) {
                ("name", Some(Value::Ident(n))) => {
                    name = Some(n.clone());
                    false
                }
                ("dot", None) => {
                    dot = true;
                    false
                }
                _ => true,
            });
            let Some(name) = name else {
                return Err(bad("`point` needs a `name=`".to_string()));
            };
            Ok(Stmt::Point {
                at: coords.remove(0),
                name,
                dot,
                keys,
                line,
            })
        }
        "meet" => {
            if coords.len() != 2 {
                return Err(bad(
                    "`meet` needs two names of intersectable objects: `meet (D) (E) take=above name=C;`"
                        .to_string(),
                ));
            }
            let mut name = None;
            let mut take = None;
            for k in &keys {
                match (k.name.as_str(), &k.value) {
                    ("name", Some(Value::Ident(n))) => name = Some(n.clone()),
                    ("take", Some(Value::Ident(word))) => match dir_of(word) {
                        Some(d) => take = Some(d),
                        None => {
                            return Err(Diag {
                                line: k.line,
                                col: k.col,
                                msg: format!(
                                    "`take=` must be a direction word ({}); here it is `{word}`",
                                    DIR_WORDS
                                ),
                            });
                        }
                    },
                    ("take", None) => {
                        return Err(Diag {
                            line: k.line,
                            col: k.col,
                            msg: format!(
                                "`take=` must be a direction word ({})",
                                DIR_WORDS
                            ),
                        });
                    }
                    ("name", _) => {
                        return Err(Diag {
                            line: k.line,
                            col: k.col,
                            msg: "`name=` takes a name: `name=C`".to_string(),
                        });
                    }
                    _ => {
                        return Err(Diag {
                            line: k.line,
                            col: k.col,
                            msg: format!(
                                "`meet` accepts only keys `take=` and `name=`, not `{}`",
                                k.name
                            ),
                        });
                    }
                }
            }
            let Some(name) = name else {
                return Err(bad(
                    "`meet` needs a `name=`: the intersection point must have a name"
                        .to_string(),
                ));
            };
            let mut it = coords.into_iter();
            Ok(Stmt::Meet {
                a: it.next().expect("two"),
                b: it.next().expect("two"),
                take,
                name,
                line,
            })
        }
        "group" => Ok(Stmt::Group {
            keys,
            body: Vec::new(),
            line,
        }),
        other => Err(bad(format!(
            "Unknown statement `{other}`{}",
            nearest_suffix(other, &STATEMENTS)
        ))),
    }
}

/// Statement names, for the "did you mean" hint.
pub const STATEMENTS: [&str; 27] = [
    "line", "curve", "spline", "bend", "parabola", "brace", "row", "arc", "wedge",
    "rect", "circle", "ellipse", "grid", "text", "math", "point", "meet", "tree",
    "group", "style", "layer", "spacing", "edges", "bbox", "trim", "clip", "paths",
];

fn nearest_suffix(word: &str, candidates: &[&str]) -> String {
    nearest(word, candidates)
        .map(|c| format!(", did you mean `{c}`?"))
        .unwrap_or_default()
}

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
