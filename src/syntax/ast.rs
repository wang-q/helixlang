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

/// Default distance per axis for `beside("a","below")` in logical pixels.
/// The initial `[60,60]` matches TikZ's `node distance=1cm and 1cm`.
/// Writing `spacing 60;` measures a single distance along the diagonal.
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
    /// `[30,20]` gives separate distances along the two axes.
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

/// A coordinate ready for layout, after evaluating the drawing argument.
#[derive(Clone, Debug, PartialEq)]
pub enum Coord {
    /// An evaluated point such as `[12,34]` or `polar(30,60)`.
    Abs(f32, f32),
    /// Polar input from a programmatically constructed coordinate.
    /// The `polar` expression computes its two components before layout.
    Polar {
        /// Degrees counterclockwise from the positive x axis.
        angle: f32,
        /// How far along that ray, never negative.
        radius: f32,
    },
    /// `"name"`, resolved after collecting the named objects.
    Named(String),
    /// `on_path("name",t)` takes a point by arc length, with
    /// `0` at the start and `1` at the end (`docs/HELIXLANG.md` §3.1).
    OnPath { name: String, t: f32 },
    /// `anchor("frame","west")` or `anchor("frame",30)` on a named shape.
    Anchor { name: String, anchor: String },
    /// `beside("w1","below",42)` places a point 42 pixels below the lower
    /// edge of `w1`. A circle at that point has its center there.
    ///
    /// `dir` is a pair of signs (see [`DIRS`]). When the distance is omitted,
    /// the active `spacing` supplies it.
    Aside {
        /// The thing this starts from.
        base: String,
        /// An explicit start anchor. For example,
        /// `anchor("w1","center") | beside("below",42)` measures from the center
        /// as in TikZ's `on grid` (`tikzlibrarypositioning.code.tex:98-110`).
        /// With `None` the starting point lies on the edge in direction `dir`.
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
    /// A coordinate operation that needs layout. For example,
    /// `xy("a","b") | offset([0,6])` shifts a point with a's x and b's y.
    /// The parser folds operations on purely numeric points before layout.
    Derived {
        /// Where the chain starts.
        base: Box<Coord>,
        /// What is done to it, in order.
        ops: Vec<Op>,
    },
    /// `polar(-45,60) | turn()` or `turn([1,1])` uses the incoming tangent
    /// as the positive x axis (TikZ's `([turn]…:…)`).
    ///
    /// At the start of a `line`, use the previous path's endpoint and
    /// tangent. Inside the line, use the direction of the incoming segment.
    Turn {
        /// The displacement in the turned frame.
        step: Box<Coord>,
    },
    /// A translated position supplied by the Rust caller. The drawing
    /// expression `offset([1,1],[10,0])` evaluates directly to `[11,1]`.
    /// A shift of a named object is represented by [`Op::Offset`].
    Shift {
        /// How far the coordinate moves: a pair or a polar step.
        by: Box<Coord>,
        /// What is being moved.
        at: Box<Coord>,
    },
    /// `advance([1,0])` and `relative([1,0])` step from the path's
    /// reference point. Only `advance` updates that reference. These
    /// correspond to TikZ's `++` and `+`, respectively
    /// (`pgfmanual-en-tikz-coordinates.tex:919,945`).
    /// Both require a point earlier in the path.
    Rel {
        /// A displacement such as `[1,0]`, `polar(30,60)` or `[-1,0]`.
        step: Box<Coord>,
        /// `true` for `advance`, `false` for `relative`.
        advance: bool,
    },
}

/// An operation in a derived coordinate. Each point operand can itself
/// depend on other points, including named shapes and paths.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Take x from the operand and y from the base, as in `xy("b","a")` for base a.
    Across(Coord),
    /// Take x from the base and y from the operand, as in `xy("a","b")` for base a.
    Down(Coord),
    /// Displace the base by the two components of `offset("a",[dx,dy])`.
    Offset(f32, f32),
    /// `lerp("a","b",0.5)` or `toward("a","b",60,90)`. Travel from a
    /// towards b by a fraction or a length, optionally rotating the ray first.
    Along {
        /// How far to go.
        step: Step,
        /// Degrees to turn the ray before stepping, counterclockwise.
        turn: Option<f32>,
        /// The point the ray aims at.
        to: Coord,
    },
    /// `foot("a","b","c")` projects a onto the infinite line through b and c.
    /// The foot may lie outside the segment, as in TikZ's `($(b)!(a)!(c)$)`.
    Foot {
        /// The point the perpendicular comes from.
        through: Coord,
        /// The other end of the line it is dropped on.
        onto: Coord,
    },
}

/// Distance along a ray, selected by `lerp` or `toward`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// The fraction in `lerp`. Values outside `0..=1` extend the segment.
    Part(f32),
    /// The distance in logical pixels in `toward`.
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
    /// The numeric components of an array-valued parameter.
    List(Vec<f32>),
    /// A chart table or column kept at expression precision until axis mapping.
    Array(crate::expr::SharedList),
    /// A coordinate.
    Coord(Coord),
    /// `#rrggbb` or `#rrggbbaa`.
    Color(Rgba),
    /// The two color stops of a gradient.
    Range(Box<Value>, Box<Value>),
    /// The two components of a positional label or pin.
    Beside(Box<Value>, Box<Value>),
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

// Modifier names keep expression built-ins and non-identifier keys distinct.
pub(crate) const MODIFIER_NAMES: &[(&str, &str)] = &[
    ("line_join", "join"),
    ("split_node", "split"),
    ("minimum", "min"),
    ("maximum", "max"),
    ("lower_text", "lower"),
    ("upper_data", "upper"),
    ("take_side", "take"),
    ("outline", "draw"),
    ("x_axis", "x-axis"),
    ("y_axis", "y-axis"),
    ("segment_length", "segment-length"),
];

pub(crate) fn modifier_name(key: &str) -> &str {
    MODIFIER_NAMES
        .iter()
        .find_map(|&(name, k)| (key == k).then_some(name))
        .unwrap_or(key)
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
    /// A path operation between points, such as `hv` or `sine`.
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
/// The default segment is straight. `sine` and `cosine` draw quarter waves
/// (TikZ `sin` and `cos`, `pgfmanual-en-tikz-paths.tex:788-819`).
/// The orthogonal paths `hv` and `vh` correspond to TikZ's `-|` and `|-`
/// (`:282` and `:305`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leg {
    /// Straight on to the next point.
    Line,
    /// The quarter sine from this point to the next.
    Sin,
    /// The quarter cosine from this point to the next.
    Cos,
    /// `hv` goes horizontally then vertically, through `[b.x,a.y]`.
    Across,
    /// `vh` goes vertically then horizontally, through `[a.x,b.y]`.
    Down,
}

/// Statement kinds the parser produces.
#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    /// `line [0,0] hv [10,12] sine [20,18];`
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
    /// `parabola [0,0] [10,0] apex=[5,3];`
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
    /// `rect [0,0] [10,5];`, `rect "p" size=[10,5];` or `rect fit "a" "b";`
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
    /// `ellipse "center" size=[40,20];`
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
    /// `circle "a" r=10;`, `circle "a" through=b;` or `circle fit "a" "b";`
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
    /// `meet "D" "E" take=above name=C;`
    ///
    /// Intersect two named objects. The `take` selector uses the four
    /// directions of `beside` to distinguish multiple intersections.
    Meet {
        /// The first named object.
        a: Coord,
        /// The second named object.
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
    /// `spacing 30;` or `spacing [90,30];`
    ///
    /// Default distance for later `beside` calls. A scalar measures the
    /// distance in the chosen direction, a pair sets each axis separately.
    Spacing {
        /// What a bare step walks.
        walk: Walk,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `bbox [0,0] [120,80];`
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
    /// `clip "hole";`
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
    /// read off its keys: a statement may have no keys at all (`text "p" "x";`)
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

/// Evaluate membership in a boolean result from membership in its two inputs.
pub(crate) fn boolean_operation(op: &str) -> Result<fn(bool, bool) -> bool, String> {
    match op {
        "union" => Ok(|a, b| a || b),
        "intersection" => Ok(|a, b| a && b),
        "difference" => Ok(|a, b| a && !b),
        "xor" => Ok(|a, b| a != b),
        _ => Err(format!("Unknown boolean operation `{op}`")),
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

/// Consume formatting keys for both numbers and strings. A column can have
/// blank labels, and they must stay blank even when a prefix is specified.
pub(crate) fn printed_label(
    body: crate::expr::Value,
    keys: &mut Vec<Key>,
) -> Result<String, String> {
    use crate::{expr::Value as Input, vars::Spec};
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
    let spec = match (form.as_deref(), fixed) {
        (Some(name), _) => Spec::Form(name),
        (None, Some(n)) => Spec::Fixed(n),
        (None, None) => Spec::Digits(digits),
    };
    let mut text = match body {
        Input::Text(text) => return Ok(text.to_string()),
        Input::Int(i) => spec.integer(i),
        Input::Float(n) => spec.float(n),
        _ => return Err("A label requires text or a finite number".into()),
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
    Ok(format!("{prefix}{text}"))
}

/// Text anchor names shared by expression validation and layout diagnostics.
pub(crate) const ANCHORS_TEXT: [&str; 15] = [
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

/// Statement names, for the "did you mean" hint.
pub const STATEMENTS: [&str; 34] = [
    "line", "curve", "spline", "bend", "parabola", "brace", "row", "arc", "wedge",
    "rect", "circle", "ellipse", "chart", "grid", "text", "math", "point", "meet",
    "tree", "group", "style", "layer", "spacing", "edges", "bbox", "trim", "clip",
    "paths", "svg", "pic", "usepic", "project", "boolean", "draw",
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
