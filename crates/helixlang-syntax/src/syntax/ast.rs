//! Statement AST and shared helpers for the figure DSL.
//!
//! The parser lowers directives and drawing values into these types for the
//! compiler. Shared value printing and spelling suggestions live here too.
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
/// Writing `spacing=60` measures a single distance along the diagonal.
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

/// Choose one isolated intersection in a `meet` statement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Take {
    /// A direction in the statement's local frame, as in [`DIRS`].
    Direction(i8, i8),
    /// One-based order along the first object.
    Index(usize),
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
    /// `0` at the start and `1` at the end (`docs/spec/ir.md`).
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

pub use crate::coordinates::Step;

/// A formula before typesetting. Chemical spans refer to the original input.
#[derive(Clone, Debug, PartialEq)]
pub enum Formula {
    /// Source for the TeX parser in the compiler.
    Tex(String),
    /// Checked notation shared by layout passes.
    Chem(std::sync::Arc<crate::chem::Formula>),
}

impl Formula {
    pub fn source(&self) -> &str {
        match self {
            Self::Tex(text) => text,
            Self::Chem(chemical) => chemical.source(),
        }
    }
}

/// A drawing option lowered from a HelixExpr value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// An explicit false that suppresses inherited defaults.
    Disabled,
    /// A numeric argument before geometry is narrowed to `f32`.
    ///
    /// `f64`, because a number is not only a length: `text` prints one, and a
    /// value narrowed on the way in would round a second time on the way out —
    /// `0.045` at two places prints `0.04`, and the same reading as an `f32`
    /// prints `0.05`. Geometry narrows to `f32` where the IR needs it, once, per
    /// number, which is the only place the narrowing is visible.
    Num(f64),
    /// A string interpreted as a name or mode.
    Ident(String),
    /// A string used as text.
    Str(String),
    /// A formula in a shape, annotation or split.
    Formula(Formula),
    /// A parsed mixed text fragment in an annotation or split.
    Latex(std::sync::Arc<crate::latex::Fragment>),
    /// The numeric components of an array-valued parameter.
    List(Vec<f32>),
    /// A chart table or column kept at expression precision until axis mapping.
    Array(crate::expr::SharedList),
    /// Selected custom scatter mark, checked after series data during layout.
    Symbol(Result<std::sync::Arc<[Stmt]>, String>),
    /// Named arrowheads with dimensions relative to the receiving path.
    Tips(Box<crate::tips::ArrowSpec>),
    /// Ordered, reusable path marks. An empty array cancels inherited marks.
    Marks(std::sync::Arc<[crate::mark::Spec]>),
    /// A coordinate.
    Coord(Coord),
    /// A group default for omitted `beside` distances.
    Walk(Walk),
    /// The two absolute positions passed to `bbox`.
    Corners(Box<[Coord; 2]>),
    /// An evaluated color, e.g. `"#rrggbb"` or `"#rrggbbaa"`.
    Color(Rgba),
    /// Two components of an option such as `pattern=["dots","warm"]`.
    /// They travel together when a local key overrides an inherited one.
    Args(Box<Value>, Box<Value>),
    /// The two color stops of a gradient.
    Range(Box<Value>, Box<Value>),
    /// The two components of a positional label or pin.
    Beside(Box<Value>, Box<Value>),
    /// Nested options, e.g. `pinedge=options(stroke="warm", width=2)`.
    Keys(Vec<Key>),
}

/// One drawing option, e.g. `width=2` or `close=true`.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    /// Option name as written in the drawing.
    pub name: String,
    /// Option value, or `None` for an enabled flag.
    pub value: Option<Value>,
    /// 1-based line of the key.
    pub line: u32,
    /// 1-based column of the key.
    pub col: u32,
}

impl Key {
    #[doc(hidden)]
    pub fn enabled(&self) -> bool {
        !matches!(self.value, Some(Value::Disabled))
    }

    /// Local options precede the defaults captured by `style`, as in `Keys::take`.
    #[doc(hidden)]
    pub fn find<'a>(mut keys: &'a [Key], name: &str) -> Option<&'a Key> {
        loop {
            if let Some(k) = keys.iter().find(|k| k.name == name) {
                return k.enabled().then_some(k);
            }
            let style = keys.iter().find(|key| key.name == "style")?;
            let Some(Value::Keys(defaults)) = &style.value else {
                unreachable!("validated style options")
            };
            keys = defaults;
        }
    }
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
    Math(Formula, Vec<Key>),
    /// A fragment occupying one cell, even when it spans multiple lines.
    Latex(std::sync::Arc<crate::latex::Fragment>, Vec<Key>),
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
    /// `draw line([0,0],hv([10,12]),sine([20,18]));`
    Line {
        /// Vertices.
        pts: Vec<Coord>,
        /// How each vertex is reached from the one before it; one shorter than
        /// `pts`, and empty for a single point.
        steps: Vec<Leg>,
        /// `close=true` flag.
        closed: bool,
        /// Remaining options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `draw curve(@p0,@c1,@c2,@p3);`
    Curve {
        /// The start, then three points per cubic: two controls and an end.
        pts: Vec<Coord>,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `draw spline(@points);` — one cubic between each pair of points, the points
    /// themselves the curve runs through.
    Spline {
        /// The points it passes through, at least two.
        pts: Vec<Coord>,
        /// `close=true` flag: the last point joins the first by one more cubic.
        closed: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `draw bend("a","b", angle=30);`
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
    /// `draw parabola([0,0],[10,0], apex=[5,3]);`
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
    /// `draw row(@p,["A",math("x")]);`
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
    /// `draw brace("a","b", amplitude=8);`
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
    /// `draw arc(@p, r=10, angle=[0,60]);`. With `arc()` the arc
    /// starts at the end of the previous stroke.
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
    /// `draw wedge(@p, r=[5,10], angle=[0,60]);`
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
    /// `draw rect([0,0],[10,5]);`, `draw rect("p", size=[10,5]);`
    /// or `draw rect(["a","b"], fit=true);`
    ///
    /// The compiler checks which form applies after merging the defaults
    /// from `style`, which can supply `size`.
    Rect {
        /// Two corners, the one point a sized box hangs by, or the things a
        /// fitted box wraps.
        pts: Vec<Coord>,
        /// `fit=true`: the coordinates name things to wrap, not corners.
        fit: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `draw ellipse("center", size=[40,20]);`
    ///
    /// One centre, and the box it is inscribed in: `size` plus `anchor`, the
    /// words inside (`text` / `math`) to grow around, or a list of things to
    /// wrap. Two opposite corners are a `rect`'s way of saying it; an ellipse
    /// has no corners, so it asks for the box instead.
    Ellipse {
        /// The centre, or the things a fitted ellipse wraps.
        pts: Vec<Coord>,
        /// `fit=true`: the coordinates name things to wrap, not a centre.
        fit: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `draw chart(@a,@b) | line(x=@xs, y=@ys);`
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
    /// `draw grid(@a,@b,10);`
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
    /// `draw circle("a",10);`, `draw circle("a", through="b");`
    /// or `draw circle(["a","b"], fit=true);`
    Circle {
        /// The centre, or the things a fitted circle wraps.
        pts: Vec<Coord>,
        /// Radius; absent when `fit` or `through` computes one.
        r: Option<f32>,
        /// `through`: the radius is the distance to this name — TikZ's
        /// `circle through=(B)`, the `through` library. A length cannot be
        /// written as a number here because it is not one yet: the two points
        /// are named, and the distance between them is the circle.
        through: Option<String>,
        /// `fit=true`: the coordinates name things to wrap, and the radius comes
        /// from their bounding box.
        fit: bool,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `draw text(@p,"A");`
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
    /// A LaTeX label with mixed text and inline mathematics.
    Latex {
        at: Coord,
        fragment: std::sync::Arc<crate::latex::Fragment>,
        keys: Vec<Key>,
        line: u32,
    },
    /// `draw math(@p,"x");` or a chemical formula lowered by `chem`.
    Math {
        /// Baseline point.
        at: Coord,
        /// Formula input in its original notation.
        formula: Formula,
        /// Options.
        keys: Vec<Key>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `draw point(@p,"a", dot=true);`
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
    /// `draw meet("D","E", take="above", name="C");`
    ///
    /// Intersect two named objects and select a point by direction or order.
    Meet {
        /// The first named object.
        a: Coord,
        /// The second named object.
        b: Coord,
        /// Omit the selector only for a unique crossing.
        take: Option<Take>,
        /// The name the crossing takes.
        name: String,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `draw tree(@p,"(A,B);", depth=40);`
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
    /// `draw group(at=[10,20], rotate=30) { draw @shape; }`
    Group {
        /// Options.
        keys: Vec<Key>,
        /// Body.
        body: Vec<Stmt>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `layer 1;`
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
    /// `page options(bbox=[[0,0],[120,80]], left=5);`
    ///
    /// With `bbox` the frame is the union of two corners and all prior ink.
    /// Horizontal limits apply to the final page and leave the ink unchanged.
    Page {
        /// The two corners, if this statement fixes the frame.
        bbox: Option<[Coord; 2]>,
        /// Where the left edge stops, as an x coordinate.
        left: Option<f32>,
        /// Where the right edge stops.
        right: Option<f32>,
        /// Line the statement starts on, for diagnostics.
        line: u32,
    },
    /// `draw svg("M0 0 L40 30");` in the local SVG coordinate system.
    SvgPath {
        /// Absolute segments before the vertical flip and group transform.
        subpaths: Vec<crate::ir::Subpath>,
        /// Compound path style and region name.
        keys: Vec<Key>,
        /// Source line.
        line: u32,
    },
    /// `draw boolean("union","a","b");` combines two named regions.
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
    /// `draw paths() { draw @a; draw @b; }` — one path built out of several.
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
    /// read off its keys: a statement may have no keys at all (`draw text("p","x");`)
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
            | Stmt::Latex { line, .. }
            | Stmt::Math { line, .. }
            | Stmt::Point { line, .. }
            | Stmt::Meet { line, .. }
            | Stmt::Tree { line, .. }
            | Stmt::Group { line, .. }
            | Stmt::Layer { line, .. }
            | Stmt::SvgPath { line, .. }
            | Stmt::Boolean { line, .. }
            | Stmt::Paths { line, .. }
            | Stmt::Page { line, .. } => *line,
        }
    }
}

/// Evaluate membership in a boolean result from membership in its two inputs.
#[doc(hidden)]
pub fn boolean_operation(op: &str) -> Result<fn(bool, bool) -> bool, String> {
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
                        "`decimals` allows at most {MOST_PLACES} decimal places; here it is `{n}`"
                    ));
                }
                digits = n.max(0.0) as usize;
                written = true;
            }
            ("fixed", Some(Value::Num(n))) => {
                if *n > MOST_PLACES {
                    return Err(format!(
                        "`fixed` allows at most {MOST_PLACES} decimal places; here it is `{n}`"
                    ));
                }
                fixed = Some(n.max(0.0) as usize);
            }
            ("pad", Some(Value::Num(n))) => {
                if *n > MOST_PADDING {
                    return Err(format!(
                        "`pad` allows at most {MOST_PADDING} digits; here it is `{n}`"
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
                "No format named `{name}`; available formats are {} (passed to `format`)",
                crate::vars::FORMATS
            ));
        }
        if written || fixed.is_some() {
            return Err(
                "`format` sets the decimal places itself; `decimals` / `fixed` cannot also be given".to_owned()
            );
        }
    }
    if written && fixed.is_some() {
        return Err(
            "`decimals` and `fixed` mean the same thing; write only one".to_owned()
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
#[doc(hidden)]
pub const ANCHORS_TEXT: [&str; 15] = [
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

/// Reserved drawing directives. Function calls are expressions.
pub const STATEMENTS: [&str; 4] = ["draw", "each", "layer", "page"];

/// Constructors that can produce a complete drawing.
pub(crate) const CONSTRUCTORS: [&str; 28] = [
    "line", "curve", "spline", "bend", "parabola", "brace", "row", "arc", "wedge",
    "rect", "circle", "ellipse", "chart", "grid", "text", "math", "chem", "latex",
    "point", "meet", "tree", "group", "edges", "paths", "svg", "usepic", "project",
    "boolean",
];

/// Closest candidate within edit distance 2.
pub fn nearest<'a>(word: &str, candidates: &[&'a str]) -> Option<&'a str> {
    nearest_within(word, candidates.iter().copied(), 2)
}

pub(super) fn nearest_within<'a>(
    word: &str,
    candidates: impl Iterator<Item = &'a str>,
    limit: usize,
) -> Option<&'a str> {
    candidates
        .map(|name| (edit_distance(word, name), name))
        .filter(|(d, _)| *d <= limit)
        .min_by_key(|(d, _)| *d)
        .map(|(_, name)| name)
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
