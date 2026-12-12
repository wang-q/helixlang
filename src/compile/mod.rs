//! AST → IR: style resolution, group transforms, named points.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::font::{Cut, Face, Font};
use crate::ir::{
    ANCHORS, Anchor, Arrow, Bounds, Cap, Dash, Fading, Figure, FillRule, Heads, Item,
    Join, MathStyle, P, Paint, Place, Rgba, Seg, Shape, ShapeKind, Side, Style, Subpath,
    Tile, Tip, TipFill, Tips, poly,
};
use crate::{geom, math, palette, parse, runs, tips, vars};
use parse::{Coord, Diag, Key, Leg, Stmt, Value, nearest};

/// A grid line that lands within this of the far corner counts as on it: the
/// last line is eleven additions of `step`, not exactly the corner.
const GRID_TOL: f32 = 1e-3;

/// Past this many lines on one axis the lattice is shot noise, not a figure.
const GRID_MAX: i32 = 2048;

/// Where a `grid`'s lines are measured from: see [`Stmt::Grid`]'s `phase=`.
#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Multiples of the step in the statement's own frame, as PGF has it.
    Origin,
    /// The near corner, so that the box's left and bottom edges have a line.
    Corner,
}

/// How much bigger an ellipse is than the words it holds: PGF multiplies each
/// half-axis by `1.4142136`, which puts the four corners of the words' frame on
/// the curve (`pgflibraryshapes.geometric.code.tex:39-40`). A circle needs the
/// half diagonal instead, which is why the two shapes have two rules.
const OVAL_GROW: f32 = std::f32::consts::SQRT_2;

/// Where the ray toward a box's corner leaves a round shape: the same number
/// PGF uses for its diagonal anchors (`pgfmoduleshapes.code.tex:1286`).
const CORNER_RAY: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Compiles a figure source into the IR. Reports every error it finds.
///
/// A figure with no variables is compiled as it stands; one that names values
/// the caller has to supply goes through [`compile_with`].
pub fn compile(src: &str) -> Result<Figure, Vec<Diag>> {
    compile_with(src, &vars::Vars::new())
}

/// Compiles a figure source with every `$name` filled in from `vars`.
///
/// The binding happens on the source, before the parser sees it — a variable
/// is a name for a literal, not an expression (see [`crate::vars`]). Line
/// numbers survive it, so a diagnostic still points where the author was
/// looking.
pub fn compile_with(src: &str, vars: &vars::Vars) -> Result<Figure, Vec<Diag>> {
    compile_with_font(src, vars, Font::builtin())
}

/// Compiles a figure source with `vars`, measuring every run in `font`.
///
/// This is the entry a view uses: it hands in the face it actually draws with,
/// so the bounds the figure reports are the bounds on screen.
pub fn compile_with_font(
    src: &str,
    vars: &vars::Vars,
    font: &Font,
) -> Result<Figure, Vec<Diag>> {
    let (src, lets, map) = crate::vars::substitute_lets_mapped(src, vars, font)?;
    let stmts = parse::parse(&src).map_err(|diags| remap(diags, &map))?;
    // A figure that never writes `ink` has no reason to pay for measuring it,
    // and the word is written nowhere else in the language. The test is on the
    // text rather than on the parse tree because a coordinate may arrive through
    // a `let` or a style, and both are in the text by then.
    let mut compiler = Compiler {
        ink_wanted: src.contains(INK),
        ..Compiler::default()
    };
    compiler.declare(&stmts);
    compiler.collect(&stmts, Xf::IDENTITY, font);
    compiler.emit_all(&stmts, Xf::IDENTITY, font);
    compiler.close_clips();
    let bounds = compiler.frame_bounds(font);
    if !compiler.diags.is_empty() {
        return Err(remap(compiler.diags, &map));
    }
    Ok(Figure {
        items: compiler.items,
        names: compiler.names,
        bounds,
        splits: compiler.splits,
        lets,
        font: Arc::new(font.clone()),
    })
}

/// Puts diagnostics back on the lines the author wrote.
///
/// `each` copies a body, so the text the parser sees is longer than the file.
/// The expansion pass keeps a line table; this walks the diagnostics through it.
/// An empty table means nothing was copied, and the numbers are already right.
fn remap(diags: Vec<Diag>, map: &[u32]) -> Vec<Diag> {
    if map.is_empty() {
        return diags;
    }
    diags
        .into_iter()
        .map(|d| {
            let at = (d.line as usize).checked_sub(1);
            let line = at.and_then(|i| map.get(i)).copied().unwrap_or(d.line);
            Diag { line, ..d }
        })
        .collect()
}

/// A figure from items a caller built itself, bounded the way the parser bounds
/// a file's.
///
/// The bounds are not decoration: the SVG writer makes its `viewBox` from them,
/// and a reader that fits the figure into a slot needs them too. Going through
/// the same pass means a drawn figure and a parsed one are the same kind of
/// object, which is the point of having the IR in the first place.
pub fn figure_of(items: Vec<Item>) -> Figure {
    figure_of_with(items, Font::builtin())
}

/// [`figure_of`] measuring every run in `font`.
pub fn figure_of_with(items: Vec<Item>, font: &Font) -> Figure {
    let bounds = bounds_of(&items, font).unwrap_or(Bounds::point(P::new(0.0, 0.0)));
    Figure {
        items,
        names: BTreeMap::new(),
        bounds,
        splits: Vec::new(),
        // Items a caller built itself have no page behind them, so there is
        // nothing to read back.
        lets: BTreeMap::new(),
        font: Arc::new(font.clone()),
    }
}

/// The union of every item's bounds, measured in `font`.
fn bounds_of(items: &[Item], font: &Font) -> Option<Bounds> {
    let mut bounds: Option<Bounds> = None;
    for item in items {
        if let Some(b) = item_bounds(item, font) {
            match &mut bounds {
                Some(acc) => {
                    acc.include(b.min);
                    acc.include(b.max);
                }
                None => bounds = Some(b),
            }
        }
    }
    bounds
}

/// Translate, rotate and uniformly scale. Groups compose these; nothing else
/// does, so a `circle` stays a circle.
#[derive(Clone, Copy)]
struct Xf {
    tx: f32,
    ty: f32,
    cos: f32,
    sin: f32,
    s: f32,
}

impl Xf {
    const IDENTITY: Xf = Xf {
        tx: 0.0,
        ty: 0.0,
        cos: 1.0,
        sin: 0.0,
        s: 1.0,
    };

    fn apply(self, p: P) -> P {
        let x = p.x * self.s;
        let y = p.y * self.s;
        P::new(
            self.tx + x * self.cos - y * self.sin,
            self.ty + x * self.sin + y * self.cos,
        )
    }

    /// The point in the frame `self` maps from: coordinates that names live in
    /// are world coordinates, and an operator such as `-|` works on the numbers
    /// the author wrote, which are the ones before this transform.
    fn unapply(self, p: P) -> P {
        let x = p.x - self.tx;
        let y = p.y - self.ty;
        P::new(
            (x * self.cos + y * self.sin) / self.s,
            (-x * self.sin + y * self.cos) / self.s,
        )
    }

    /// The same transform without its translation: what a displacement becomes.
    ///
    /// A step written `++(1, 0)` is a length in the statement's own frame, and
    /// the point it is added to is a world point, so only the turning and the
    /// scale may touch it. A group turned 90° turns the step, and does not move
    /// it somewhere else.
    fn vector(self, p: P) -> P {
        let x = p.x * self.s;
        let y = p.y * self.s;
        P::new(x * self.cos - y * self.sin, x * self.sin + y * self.cos)
    }

    /// A turn in place: rotate by `deg` about `pivot`, then apply `self`.
    ///
    /// A shape's own `rotate=` spins it where it stands, so what it needs is the
    /// statement's transform with a turn in front of it. The pivot is read in
    /// the statement's own frame, and a group's turn still composes on the
    /// outside — the shape turns inside the group, as `rotate=` on a node does.
    fn about(self, pivot: P, deg: f32) -> Xf {
        let (sin, cos) = deg.to_radians().sin_cos();
        let spin = Xf {
            tx: pivot.x - (pivot.x * cos - pivot.y * sin),
            ty: pivot.y - (pivot.x * sin + pivot.y * cos),
            cos,
            sin,
            s: 1.0,
        };
        spin.then(self)
    }

    /// `self` first, then `outer`.
    fn then(self, outer: Xf) -> Xf {
        let t = outer.apply(P::new(self.tx, self.ty));
        Xf {
            tx: t.x,
            ty: t.y,
            cos: outer.cos * self.cos - outer.sin * self.sin,
            sin: outer.sin * self.cos + outer.cos * self.sin,
            s: outer.s * self.s,
        }
    }

    fn degrees(self) -> f32 {
        self.sin.atan2(self.cos).to_degrees()
    }
}

/// `xf` with a turn about `pivot` in front of it — and the very same `xf` when
/// there is no turn, so that a statement without `rotate=` moves no digit.
fn spun(xf: Xf, pivot: P, deg: f32) -> Xf {
    if deg == 0.0 { xf } else { xf.about(pivot, deg) }
}

/// The two lines a shape's words give it, as distances above the middle of the
/// ink: the baseline, and the middle of a lower-case `x`.
///
/// Kept together because one place measures both — a run put at
/// `+(down - up)/2` — and both become fractions of the half-height in the same
/// step (`Lines::over`), so a shape never carries one as a distance and the
/// other as a fraction.
#[derive(Clone, Copy, Default)]
struct Lines {
    /// The baseline. `0.0` for a shape with no words.
    base: f32,
    /// Half an x above the baseline, which is what `mid` names. Equal to `base`
    /// when there are no words: a box with no type has no `x` to measure.
    mid: f32,
}

impl Lines {
    /// The same two lines as fractions of the half-height, which is how a shape
    /// carries them: as fractions they ride the transforms `v` rides.
    fn over(self, half_height: f32) -> Self {
        if half_height > 0.0 {
            Self {
                base: self.base / half_height,
                mid: self.mid / half_height,
            }
        } else {
            Self::default()
        }
    }
}

/// Half a lower-case `x` at this size, in pixels: how far `mid` sits above the
/// baseline.
///
/// One expression for both readers — a line of type and a shape's box — so the
/// two cannot disagree about what `mid` means.
fn half_ex(face: Face, font: &Font, size: f32) -> f32 {
    0.5 * face.x_height(font) * size
}

/// Where a shape's words put their two lines.
///
/// The answer is `Node::lines`, which knows whether the words are one part or
/// two; this is the `None` arm for a shape with no words at all. A formula
/// answers with the type size of the box it sits in — `ex` is the surrounding
/// font's, not the formula's, which is what TeX does too.
fn word_lines(node: Option<&Node>, font: &Font) -> Lines {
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
fn span_shape(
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
fn box_shape(b: Bounds) -> Shape {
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
fn sep(xf: Xf, k: &BoxKeys) -> f32 {
    k.outer.unwrap_or(0.0) / xf.s.abs()
}

/// `outersep=`, read where the shape is written.
///
/// A negative one would pull the border inside the shape, and then the anchors
/// would answer with points the path does not have: refused. `auto` is TikZ's
/// way of compensating for a node that was scaled — half the line width, divided
/// back by the scale — and this language writes the separation it wants, so the
/// word says so instead of standing in for a number nobody can see.
fn outer_sep(keys: &mut Keys, diags: &mut Vec<Diag>) -> Option<f32> {
    let k = keys.take("outersep")?;
    match k.value {
        Some(Value::Num(n)) if n >= 0.0 => Some(n as f32),
        Some(Value::Num(_)) => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`outersep=` 不能是负数：锚点要落在边框外面".to_string(),
            });
            None
        }
        Some(Value::Ident(ref s)) if s == "auto" => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`outersep=auto` 还不收：它是半个线宽再按缩放除回去，这里要把那个数写出来"
                    .to_string(),
            });
            None
        }
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`outersep=` 要一个数（像素）：锚点落在边框外面多远".to_string(),
            });
            None
        }
    }
}

/// `shape=`: which border a `rect` draws inside its box.
///
/// The box is the shape's bounding box in every case but the trapezium: a
/// diamond's four vertices are the middle of its four sides, a triangle's are
/// the middle of the top side and the two lower corners, a dart's are the middle
/// of the east side, the two west corners and a notch between them, a trapezium's
/// top edge is the box's width and its bottom hangs wider. TikZ's `diamond`,
/// `isosceles triangle`, `dart` and `trapezium` are node shapes whose **size**
/// is built from the words and an angle (`pgflibraryshapes.geometric.code.tex:234`,
/// `:1992`, `:3006`, `:947`); a box here is something the author writes, so the
/// same four borders are one word each and the angles follow from the box
/// (`docs/DESIGN.md`). `shape aspect` and `shape border uses incircle` change
/// that size in TikZ, so here they are written into `size=`.
fn shape_of(keys: &mut Keys, diags: &mut Vec<Diag>) -> Option<ShapeKind> {
    let Some(k) = keys.take("shape") else {
        return Some(ShapeKind::Box);
    };
    let word = match k.value {
        Some(Value::Ident(ref s)) => s.as_str(),
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`shape=` 后面要一个词：`box` / `diamond` / `triangle` / `dart` / \
                      `trapezium`"
                    .to_string(),
            });
            return None;
        }
    };
    match kind_word(word) {
        Some(kind) => Some(kind),
        None => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "`shape=` 收 `box` / `diamond` / `triangle` / `dart` / `trapezium`：`{word}` \
                     不在里面"
                ),
            });
            None
        }
    }
}

/// The border a word of `shape=` names, or `None` for a word that names none.
fn kind_word(word: &str) -> Option<ShapeKind> {
    Some(match word {
        "box" => ShapeKind::Box,
        "diamond" => ShapeKind::Diamond,
        "triangle" => ShapeKind::Triangle,
        "dart" => ShapeKind::Dart,
        "trapezium" => ShapeKind::Trapezium,
        _ => return None,
    })
}

/// The words a diagnostic calls a border by.
fn shape_word(kind: ShapeKind) -> &'static str {
    match kind {
        ShapeKind::Box => "盒子",
        ShapeKind::Circle => "圆",
        ShapeKind::Ellipse => "椭圆",
        ShapeKind::Diamond => "菱形",
        ShapeKind::Triangle => "三角形",
        ShapeKind::Dart => "飞镖",
        ShapeKind::Trapezium => "梯形",
    }
}

/// The box a polygon grows to around a `w × h` frame of words.
///
/// PGF builds a diamond's two half-diagonals from the words' half frame and an
/// aspect ratio — `w/2 + aspect·h/2` and `w/2/aspect + h/2`
/// (`pgflibraryshapes.geometric.code.tex:250-253`) — which at aspect 1 is
/// `(w+h)/2` each: the smallest square whose four sides touch the words'
/// corners. A triangle takes its apex angle as a key (60° by default, `:1994`)
/// where this language takes it from the box: an apex of `2·atan(u/2v)` at
/// half-height `v` has half-base `2v·tan30`, and the words' top corners need
/// `v ≥ (w/2)/tan30 + h/2`. Both are the smallest box the polygon holds them in.
///
/// A dart's tail angle is 135° whatever the box is, so its notch is fixed as a
/// fraction of the height; its tip angle is 45° in TikZ (`:3000`) and that is
/// the ratio the grown box keeps: half-length over half-height is
/// `cot 22.5° / 2`. The words' east corners then sit on the two edges running
/// to the point, which is where the arm below comes from.
///
/// A trapezium grows by nothing: its top edge is the words' width and its
/// height theirs, so the two upper corners land on its two upper corners and
/// the bottom, which hangs wider, has room to spare. PGF's
/// `trapezium stretches` keys exist because a *minimum width* on that shape
/// widens the top and the bottom together; here a floor is the author's
/// business (`minw=`), and the shape simply takes what is written.
fn poly_grow(kind: ShapeKind, w: f32, h: f32) -> (f32, f32) {
    match kind {
        ShapeKind::Diamond => (w + h, w + h),
        ShapeKind::Triangle => {
            let t = (30.0_f32).to_radians().tan();
            (2.0 * w + 2.0 * t * h, w / t + h)
        }
        ShapeKind::Dart => {
            let k = 22.5_f32.to_radians().tan().recip() / 2.0;
            let b = ((w / 2.0 + h) / k).max(h / 2.0);
            (2.0 * k * b, 2.0 * b)
        }
        _ => (w, h),
    }
}

/// The ink a polygon draws: the border itself, at the size written.
///
/// `gx` carries the statement's own space to the page, `half` is half the
/// written box — not the [`Shape`]'s, which `outersep=` has already pushed out —
/// and `tilt` is `borderrotate=`: the border turns about the middle, in the
/// statement's frame, so a `group` turns it further.
fn poly_ink(
    kind: ShapeKind,
    center: P,
    half: (f32, f32),
    gx: Xf,
    tilt: f32,
    style: Style,
) -> Item {
    let (pts, n) = poly(kind, half, tilt);
    let pts = pts[..n]
        .iter()
        .map(|&(sx, sy)| {
            gx.apply(P::new(center.x + sx * half.0, center.y + sy * half.1))
        })
        .collect();
    Item::Line {
        pts,
        closed: true,
        style,
    }
}

/// The one word a coordinate may use that the file did not name: `(ink.north)`
/// is the picture's box as it stands when that statement is read.
///
/// TikZ spells it `current bounding box` — a node, so it has a `rectangle`'s
/// anchors and a size that is always the picture's own
/// (`modules/pgfmoduleshapes.code.tex:1116-1123`). A coordinate here cannot
/// hold a space, and the word is a box of ink rather than a page, so it is
/// `ink`.
const INK: &str = "ink";

/// Whether later steps measure from this coordinate's point. Every place does,
/// except `+`, which leaves the point where it was.
fn advances(c: &Coord) -> bool {
    match c {
        Coord::Rel { advance, .. } => *advance,
        _ => true,
    }
}

#[derive(Default)]
struct Compiler {
    names: BTreeMap<String, Place>,
    /// Named paths, in world space, for `(name, t)` coordinates. A second table
    /// on purpose: a path is a shape, a point is a place, and one name may not
    /// stand for both.
    paths: BTreeMap<String, geom::Path>,
    styles: Vec<BTreeMap<String, Vec<Key>>>,
    items: Vec<Item>,
    diags: Vec<Diag>,
    /// The layer being filled, where it started, and where the ones before it
    /// ended.
    layer: u32,
    layer_start: usize,
    splits: Vec<usize>,
    /// How deep in `group { … }` the compiler is; `layer` is only legal at 1.
    depth: u32,
    /// Every word a name was given to, with the line and the statement that
    /// claimed it. One table for points and shapes: a name is one thing.
    declared: BTreeMap<String, (u32, &'static str)>,
    /// Where the last stroke statement ended and which way it was going, in
    /// world space, for a `turn` that opens the next `line`. `None` after a
    /// statement with no end, so a `turn` cannot reach past it.
    carry: Option<Carry>,
    /// The frame the picture was given by a `bbox` statement: what had been
    /// drawn when it was read, plus its own two corners. `None` — the usual
    /// case — means the frame is simply the ink.
    frame: Option<Bounds>,
    /// The ink of every item written above the statement being read, for
    /// `(ink.方位)`. Grown one statement at a time by [`Compiler::grow_ink`],
    /// because a figure's box at a point in the file is only known once the
    /// statements above it have been written.
    ink: Option<Bounds>,
    /// How many items [`Compiler::ink`] has taken in; the rest arrived during
    /// the statement now being read and are not part of its answer.
    ink_upto: usize,
    /// Whether the file says `ink` anywhere. Measuring every item twice is the
    /// price of `(ink.…)`, and a figure that never asks does not pay it.
    ink_wanted: bool,
    /// Where `trim left=` / `trim right=` cut that frame.
    trim: Trim,
    /// Every `clip (名字)` still open: the item to fold everything written after
    /// it into, and how many items had been written when it was read. Closed
    /// once the last statement is in, because what a window holds is not known
    /// until then.
    clips: Vec<(usize, Item)>,
    /// Where the pieces of a `paths` block collect while the block is being
    /// built. Set exactly while a statement inside one is being read: those
    /// statements draw into here instead of onto the page, and their own keys
    /// are refused (`Compiler::keys`), because the block's style is the path's.
    held: Option<Vec<Item>>,
}

/// The end of a stroke statement: where it stopped, and the unit heading of its
/// last segment. Both are world space, so a group's turn does not have to be
/// applied twice: the reader pulls them back into its own frame first.
#[derive(Clone, Copy, Debug)]
struct Carry {
    end: P,
    dir: (f32, f32),
}

/// Where a `trim` statement cuts the frame, and where it was written.
///
/// One side at a time, later statements over earlier ones: the two sides are
/// independent, and a file that says `trim left=0;` after `trim left=40;` means
/// the zero. `line` is carried so a cut that leaves nothing can point at the
/// statement that made it.
#[derive(Clone, Copy, Debug, Default)]
struct Trim {
    left: Option<f32>,
    right: Option<f32>,
    line: u32,
}

impl Compiler {
    /// Pass zero: who claimed which word.
    ///
    /// TikZ lets a later `\xdef` overwrite an earlier name, and the figure goes
    /// on drawing — with one shape where the author meant two. A word that is
    /// already taken is reported where the second one is written, which is the
    /// only place the mistake can be seen.
    fn declare(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            let (name, what) = match stmt {
                Stmt::Point { name, .. } => (Some(name.as_str()), "point"),
                Stmt::Meet { name, .. } => (Some(name.as_str()), "meet"),
                Stmt::Rect { keys, .. } => (keyed_name(keys), "rect"),
                Stmt::Ellipse { keys, .. } => (keyed_name(keys), "ellipse"),
                Stmt::Circle { keys, .. } => (keyed_name(keys), "circle"),
                Stmt::Group { keys, .. } => (keyed_name(keys), "group"),
                _ => (None, ""),
            };
            if let Some(name) = name {
                if name == INK {
                    self.diags.push(Diag {
                        line: stmt.line(),
                        col: 1,
                        msg: format!(
                            "`{INK}` 是留给「到这一句为止的框」的名字（§2.4）：换一个"
                        ),
                    });
                }
                match self.declared.get(name) {
                    Some((line, first)) => self.diags.push(Diag {
                        line: stmt.line(),
                        col: 1,
                        msg: format!(
                            "名字 `{name}` 已经有主：第 {line} 行的 `{first}` 用了它"
                        ),
                    }),
                    None => {
                        self.declared.insert(name.to_string(), (stmt.line(), what));
                    }
                }
            }
            // A group's own name is claimed before its body, so an outer group
            // and an inner one that want the same word report the outer first.
            if let Stmt::Group { body, .. } = stmt {
                self.declare(body);
            }
        }
    }

    /// Pass one: every `point` and every named path, in world space. Names are
    /// usable before they are written, which is what makes a figure read
    /// top-down; a point may sit on a path and a path may end on a point, so one
    /// sweep resolves one link of either chain — sweep until neither table moves.
    ///
    /// The number of `point` and named-path statements bounds the rounds: a chain
    /// can be no longer than the things it runs through.
    fn collect(&mut self, stmts: &[Stmt], xf: Xf, font: &Font) {
        for _ in 0..=point_count(stmts) + path_count(stmts) {
            let before = (self.names.clone(), self.paths.clone());
            self.collect_pass(stmts, xf, font);
            let mut carry = None;
            self.collect_paths(stmts, xf, &mut carry);
            if self.names == before.0 && self.paths == before.1 {
                return;
            }
        }
    }

    fn collect_pass(&mut self, stmts: &[Stmt], xf: Xf, font: &Font) {
        // A place may depend on a style: `size=` and `pad=` can arrive through
        // `style=`, and a `line`'s `corner=` decides where `(名字, t)` lands. So
        // this pass walks the same scopes the writer will, or a named box would
        // be measured with a size the figure never draws.
        self.styles.push(BTreeMap::new());
        for stmt in stmts {
            match stmt {
                Stmt::Style { name, keys, .. } => {
                    self.styles
                        .last_mut()
                        .expect("scope")
                        .insert(name.clone(), keys.clone());
                }
                Stmt::Point { at, name, .. } => {
                    let Some(p) = self.silent_point(at, xf) else {
                        continue;
                    };
                    self.names.insert(name.clone(), Place::Point(p));
                }
                Stmt::Rect { pts, fit, keys, .. } => {
                    let Some(name) = keyed_name(keys) else {
                        continue;
                    };
                    let k = self.box_keys(keys, font);
                    // `shape=` is read here as well as in the writer: a border
                    // that is not the box changes the size a name answers with,
                    // so a name read before the writer runs has to know which.
                    let kind = self
                        .ident_in(keys, "shape", 0)
                        .as_deref()
                        .and_then(kind_word)
                        .unwrap_or(ShapeKind::Box);
                    let corners = if kind.is_polygon() {
                        self.poly_corners(pts, *fit, &k, kind, At::collecting(xf))
                    } else {
                        self.rect_corners(pts, *fit, &k, At::collecting(xf))
                    };
                    let Some((pa, pb)) = corners else {
                        continue;
                    };
                    // Two opposite corners hold everything the anchors need: the
                    // middle, and half of each edge as a world vector. Reading
                    // them in local space is what makes a turned group turn the
                    // anchors with the shape.
                    let center = P::new((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0);
                    // The shape's own `rotate=` turns the box where it stands,
                    // about the point it was placed at (two loose corners and
                    // `fit` have none: they turn about their middle).
                    let spin = self.num_in(keys, "rotate", 0).unwrap_or(0.0);
                    let gx = spun(xf, self.pivot_of(pts, *fit, xf, center), spin);
                    let half = ((pb.x - pa.x).abs() / 2.0, (pb.y - pa.y).abs() / 2.0);
                    let shape = span_shape(
                        center,
                        half,
                        gx,
                        kind,
                        k.lines,
                        sep(xf, &k),
                        k.border.unwrap_or(0.0),
                    );
                    self.names.insert(name.to_string(), Place::Shape(shape));
                }
                Stmt::Ellipse { pts, fit, keys, .. } => {
                    let Some(name) = keyed_name(keys) else {
                        continue;
                    };
                    let k = self.box_keys(keys, font);
                    // Two opposite corners are a box's way of saying where it
                    // is; an ellipse has no corners to name, and the writer
                    // refuses that form. Nothing to register here then.
                    if !*fit
                        && k.size.is_none()
                        && k.node.is_none()
                        && !k.has_floor()
                        && pts.len() == 2
                    {
                        continue;
                    }
                    let Some((pa, pb)) =
                        self.oval_corners(pts, *fit, &k, At::collecting(xf))
                    else {
                        continue;
                    };
                    let center = P::new((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0);
                    let spin = self.num_in(keys, "rotate", 0).unwrap_or(0.0);
                    let gx = spun(xf, self.pivot_of(pts, *fit, xf, center), spin);
                    let half = ((pb.x - pa.x).abs() / 2.0, (pb.y - pa.y).abs() / 2.0);
                    let shape = span_shape(
                        center,
                        half,
                        gx,
                        ShapeKind::Ellipse,
                        k.lines,
                        sep(xf, &k),
                        0.0,
                    );
                    self.names.insert(name.to_string(), Place::Shape(shape));
                }
                Stmt::Circle {
                    pts,
                    r,
                    through,
                    fit,
                    keys,
                    ..
                } => {
                    let Some(name) = keyed_name(keys) else {
                        continue;
                    };
                    let k = self.box_keys(keys, font);
                    let Some((c, r)) = self.circle_at(
                        pts,
                        *r,
                        through.as_deref(),
                        *fit,
                        &k,
                        At::collecting(xf),
                    ) else {
                        continue;
                    };
                    // A circle has no width and height apart: both vectors are
                    // the radius, so `east` lands on the rim and not on the
                    // corner of a box that contains it. Both are read in local
                    // space and mapped, the same way the corners above are.
                    let shape = span_shape(
                        c,
                        (r, r),
                        xf,
                        ShapeKind::Circle,
                        k.lines,
                        sep(xf, &k),
                        0.0,
                    );
                    self.names.insert(name.to_string(), Place::Shape(shape));
                }
                Stmt::Meet {
                    a, b, take, name, ..
                } => {
                    if let Some(p) = self.meet_at(a, b, *take, At::collecting(xf)) {
                        self.names.insert(name.clone(), Place::Point(p));
                    }
                }
                Stmt::Group { keys, body, .. } => {
                    let inner = self.group_xf(keys, xf);
                    self.collect_pass(body, inner, font);
                }
                _ => {}
            }
        }
        self.styles.pop();
    }

    /// Every stroke that carries `name=`: a name is a start, a direction and a
    /// length to walk, which a closed stroke has as much as an open one — the
    /// walk simply comes back to where it began.
    ///
    /// `carry` is the end the previous stroke left, in writing order. Unnamed
    /// strokes have to set it too, or a named `line` opening with `turn` would
    /// be measured from the wrong place; only its registration depends on the
    /// name.
    fn collect_paths(&mut self, stmts: &[Stmt], xf: Xf, carry: &mut Option<Carry>) {
        self.styles.push(BTreeMap::new());
        for stmt in stmts {
            if let Stmt::Style { name, keys, .. } = stmt {
                self.styles
                    .last_mut()
                    .expect("scope")
                    .insert(name.clone(), keys.clone());
                continue;
            }
            if let Stmt::Group { keys, body, .. } = stmt {
                let clipped = keys.iter().any(|k| k.name == "clip");
                if clipped {
                    *carry = None;
                }
                self.collect_paths(body, self.group_xf(keys, xf), carry);
                if clipped {
                    *carry = None;
                }
                continue;
            }
            match stmt {
                Stmt::Line { .. }
                | Stmt::Curve { .. }
                | Stmt::Spline { .. }
                | Stmt::Bend { .. }
                | Stmt::Parabola { .. }
                | Stmt::Brace { .. }
                | Stmt::Arc { .. } => {}
                // These leave no end but draw nothing either: reading one of
                // them must not cut the chain a `turn` follows.
                Stmt::Point { dot: false, .. }
                | Stmt::Meet { .. }
                | Stmt::Spacing { .. }
                | Stmt::Layer { .. } => continue,
                // Everything else draws, and draws something closed (a shape,
                // a grid, a tree) or without a direction (text, math).
                _ => {
                    *carry = None;
                    continue;
                }
            }
            let item = self.stroke_item(stmt, xf, *carry);
            if let Some(item) = &item {
                if let Some(name) = path_name(stmt)
                    && let Some(path) = geom::resolve(item)
                {
                    self.paths.insert(name.to_string(), path);
                }
                *carry = carry_of(item);
            } else {
                *carry = None;
            }
        }
        self.styles.pop();
    }

    /// The transform a `group` adds. Keys that cannot be read yet count as zero
    /// here: this pass only needs a number to place later statements, and the
    /// emit pass reports what is actually wrong.
    fn group_xf(&self, keys: &[Key], xf: Xf) -> Xf {
        let mut sink = Vec::new();
        let mut k = Keys::new(keys.to_vec());
        let at = k.coord("at", &mut sink);
        let rotate = k.num("rotate", &mut sink).unwrap_or(0.0);
        let scale = k.num("scale", &mut sink).unwrap_or(1.0);
        let origin = at
            .as_ref()
            .and_then(|c| self.silent_point(c, xf))
            .unwrap_or(P::new(0.0, 0.0));
        let inner = Xf {
            tx: origin.x,
            ty: origin.y,
            cos: rotate.to_radians().cos(),
            sin: rotate.to_radians().sin(),
            s: scale,
        };
        inner.then(xf)
    }

    /// The `corner=` a stroke statement will be drawn with, read without
    /// reporting anything: the collect pass runs before diagnostics are worth
    /// raising, and the emit pass repeats the reading with a voice.
    ///
    /// A corner may come from a `style=`, so the style chain is followed here as
    /// well — first match wins, the same order `Keys::take` uses, or a label on
    /// the path would sit on a line the figure does not draw.
    fn silent_corner(&self, keys: &[Key]) -> Corners {
        let Some(k) = self.key_in(keys, "corner", 0) else {
            return Corners::All(0.0);
        };
        match k.value.as_ref().and_then(numbers_of) {
            Some(nums) if nums.len() == 1 => Corners::All(nums[0].max(0.0)),
            Some(nums) => Corners::Each(nums.into_iter().map(|d| d.max(0.0)).collect()),
            None => Corners::All(0.0),
        }
    }

    /// One key, read through `style=` chains, without a word about a bad value.
    fn num_in(&self, keys: &[Key], name: &str, depth: usize) -> Option<f32> {
        self.key_in(keys, name, depth).and_then(|k| match k.value {
            Some(Value::Num(n)) => Some(n as f32),
            _ => None,
        })
    }

    fn pair_in(&self, keys: &[Key], name: &str, depth: usize) -> Option<(f32, f32)> {
        self.key_in(keys, name, depth).and_then(|k| match k.value {
            Some(Value::Num(n)) => Some((n as f32, n as f32)),
            Some(Value::Pair(a, b)) => Some((a, b)),
            Some(Value::Coord(Coord::Abs(a, b))) => Some((a, b)),
            _ => None,
        })
    }

    fn ident_in(&self, keys: &[Key], name: &str, depth: usize) -> Option<String> {
        self.key_in(keys, name, depth).and_then(|k| match k.value {
            Some(Value::Ident(word)) => Some(word),
            _ => None,
        })
    }

    /// The first key of this name, here or inside a referenced style.
    ///
    /// A style is spliced in *after* the statement's own keys, so first match
    /// wins in both readers — this one and `Keys::take` — and a statement key
    /// therefore overrides a style's.
    fn key_in(&self, keys: &[Key], name: &str, depth: usize) -> Option<Key> {
        if let Some(k) = keys.iter().find(|k| k.name == name) {
            return Some(k.clone());
        }
        if depth > 8 {
            return None;
        }
        keys.iter().find_map(|k| match (k.name.as_str(), &k.value) {
            ("style", Some(Value::Ident(style))) => self
                .lookup_style(style)
                .and_then(|def| self.key_in(def, name, depth + 1)),
            _ => None,
        })
    }

    /// What a name in a coordinate stands for: one the file wrote, or the word
    /// the picture keeps for itself.
    ///
    /// `ink` is not in `names`: it moves with every statement, so it is answered
    /// from the compiler's own box instead of being stored where a name the
    /// author wrote lives. `bbox` freezes it — PGF stops counting at the end of
    /// the path that says so (`basiclayer/pgfcorepathusage.code.tex:78`), so from
    /// then on the box is the frame that was written down.
    ///
    /// `None` also during the collect pass, which runs before anything is
    /// drawn: a shape whose corners want the box gets measured by the writer,
    /// and its name — if it carries one — is registered there.
    fn place_of(&self, name: &str) -> Option<Place> {
        if name == INK {
            return self.frame.or(self.ink).map(|b| Place::Shape(box_shape(b)));
        }
        self.names.get(name).copied()
    }

    /// Takes in the items written since the last statement, so `(ink.方位)` has
    /// a box to answer with.
    ///
    /// A statement at a time rather than a scan per coordinate: every item is
    /// measured once, and a figure that never says `ink` pays only for a walk
    /// through the items it was already holding. What a statement draws itself
    /// is not part of its own answer, which is why this runs before the
    /// statement rather than after it.
    fn grow_ink(&mut self, font: &Font) {
        if !self.ink_wanted {
            return;
        }
        // A `group clip=` folds what its body drew into a single item, so the
        // list can get shorter and the ink measured so far can hold what the
        // region now hides. Clipped ink does not count (`docs/DESIGN.md`), so
        // that is a reason to start the measurement over rather than to patch
        // it.
        if self.items.len() < self.ink_upto {
            self.ink = None;
            self.ink_upto = 0;
        }
        if self.ink_upto == self.items.len() {
            return;
        }
        for item in &self.items[self.ink_upto..] {
            let Some(b) = item_bounds(item, font) else {
                continue;
            };
            match &mut self.ink {
                Some(ink) => {
                    ink.include(b.min);
                    ink.include(b.max);
                }
                None => self.ink = Some(b),
            }
        }
        self.ink_upto = self.items.len();
    }

    /// A coordinate, or `None` when it names something not collected yet. Silent:
    /// this pass runs before the tables are complete, so a miss is either a later
    /// round's job or the emit pass's error to report.
    fn silent_point(&self, c: &Coord, xf: Xf) -> Option<P> {
        match c {
            Coord::Abs(x, y) => Some(xf.apply(P::new(*x, *y))),
            Coord::Polar { angle, radius } => Some(xf.apply(polar(*angle, *radius))),
            Coord::Named(n) => self.names.get(n).map(Place::at),
            Coord::Anchor { name, anchor } => {
                self.names.get(name).and_then(|place| match place {
                    Place::Shape(s) => s.anchor(anchor),
                    Place::Point(_) => None,
                })
            }
            Coord::OnPath { name, t } => self
                .paths
                .get(name)
                .and_then(|p| geom::at(p, *t))
                .map(|h| h.p),
            Coord::Derived { .. } => Some(xf.apply(self.silent_local(c, xf)?)),
            Coord::Aside { .. } => Some(xf.apply(self.silent_local(c, xf)?)),
            Coord::Shift { .. } => Some(xf.apply(self.silent_local(c, xf)?)),
            // A step is measured from the point before it, which only a path
            // knows. The emit pass says so; here it is simply not a place yet.
            Coord::Rel { .. } => None,
            Coord::Turn { .. } => None,
        }
    }

    /// Where a relative placement starts, in world space: one of the named
    /// shape's anchors when the coordinate names one, otherwise the edge in
    /// that direction, or the named point itself when it is not a shape.
    /// Callers pull the result back into their own frame before stepping along
    /// `dir`, so a turned group turns the step with it.
    ///
    /// The direction has to be turned first: `dir` is written in the
    /// statement's frame, and the shape's border is a question about the world.
    /// An anchor needs no turning — it is already a place on the page.
    fn aside_edge(
        &self,
        base: &str,
        anchor: Option<&str>,
        dir: (i8, i8),
        xf: Xf,
    ) -> Option<P> {
        let place = self.place_of(base)?;
        if let Some(word) = anchor {
            return match place {
                Place::Shape(s) => s.anchor(word),
                Place::Point(_) => None,
            };
        }
        let (dx, dy) = {
            let here = xf.apply(P::new(0.0, 0.0));
            let step = xf.apply(P::new(f32::from(dir.0), f32::from(dir.1)));
            (step.x - here.x, step.y - here.y)
        };
        match place {
            Place::Shape(s) => Some(s.step_edge((dx, dy))),
            Place::Point(p) => Some(p),
        }
    }

    /// A step taken as a displacement. `(1, 0)` is one pixel along this frame's
    /// own x, and `(30:60)` is sixty along its ray at 30°, so a group that is
    /// turned turns the step with it.
    fn silent_step(&self, c: &Coord, xf: Xf) -> Option<P> {
        match c {
            Coord::Abs(x, y) => Some(xf.vector(P::new(*x, *y))),
            Coord::Polar { angle, radius } => Some(xf.vector(polar(*angle, *radius))),
            // A moved coordinate is still a step, so `++([shift=…] 1, 0)` works.
            Coord::Shift { by, at } => {
                let a = self.silent_step(at, xf)?;
                let b = self.silent_step(by, xf)?;
                Some(P::new(a.x + b.x, a.y + b.y))
            }
            _ => None,
        }
    }

    /// The same step before the frame is applied: the two parts of `shift=`
    /// add up in the statement's own axes.
    fn silent_step_local(&self, c: &Coord) -> Option<P> {
        match c {
            Coord::Abs(x, y) => Some(P::new(*x, *y)),
            Coord::Polar { angle, radius } => Some(polar(*angle, *radius)),
            Coord::Shift { by, at } => {
                let a = self.silent_step_local(at)?;
                let b = self.silent_step_local(by)?;
                Some(P::new(a.x + b.x, a.y + b.y))
            }
            _ => None,
        }
    }

    /// A coordinate, with `++` and `+` measured from the point before it.
    fn silent_follow(&self, c: &Coord, xf: Xf, base: P) -> Option<P> {
        match c {
            Coord::Rel { step, .. } => {
                let off = self.silent_step(step, xf)?;
                Some(P::new(base.x + off.x, base.y + off.y))
            }
            _ => self.silent_point(c, xf),
        }
    }

    /// A `line`'s points in order. A step needs a point in front of it, so the
    /// first point of a path has to be a place — or a `turn`, which starts at
    /// the end of the previous stroke and steps on from there.
    ///
    /// The second half of the answer says whether that opening point was
    /// prepended: the previous end is where the line begins, so the first
    /// written `turn` is its second vertex, not its first.
    fn silent_run(
        &self,
        pts: &[Coord],
        xf: Xf,
        carry: Option<Carry>,
    ) -> Option<(Vec<P>, bool)> {
        let opening = matches!(pts.first(), Some(Coord::Turn { .. })) && carry.is_some();
        let mut out = Vec::with_capacity(pts.len() + usize::from(opening));
        if let Some(carry) = carry.filter(|_| opening) {
            out.push(carry.end);
        }
        let mut base: Option<P> = None;
        let mut first = true;
        for c in pts {
            let p = match c {
                Coord::Turn { step } if first => turned_from(step, xf, carry).ok()?,
                Coord::Turn { step } => turned_at(step, xf, &out).ok()?,
                _ => match base {
                    Some(b) => self.silent_follow(c, xf, b)?,
                    None if matches!(c, Coord::Rel { .. }) => return None,
                    None => self.silent_point(c, xf)?,
                },
            };
            out.push(p);
            if advances(c) {
                base = Some(p);
            }
            first = false;
        }
        Some((out, opening))
    }

    /// A `curve`'s points, four for the first cubic and three per later one.
    /// The rules are TikZ's, and they are not the path's: a relative first
    /// control point measures from that cubic's start, a relative second
    /// control point from its end, and a relative end from its start
    /// (`pgfmanual-en-tikz-coordinates.tex:945`). Each later cubic starts where
    /// the previous one ended, so it adds only its two controls and its end.
    ///
    /// A `turn` in one of those three positions reads the piece arriving at the
    /// cubic's start, and all three of them read the same one.
    fn silent_curve(
        &self,
        pts: &[Coord],
        xf: Xf,
        carry: Option<Carry>,
    ) -> Option<Vec<P>> {
        let p0 = match &pts[0] {
            Coord::Rel { .. } | Coord::Turn { .. } => return None,
            c => self.silent_point(c, xf)?,
        };
        let mut out = vec![p0];
        let mut from = p0;
        for seg in pts[1..].chunks_exact(3) {
            let dir = turn_dir(&out, carry);
            let p3 = self.cubic_point(&seg[2], xf, from, from, dir)?;
            let c1 = self.cubic_point(&seg[0], xf, from, from, dir)?;
            let c2 = self.cubic_point(&seg[1], xf, from, p3, dir)?;
            out.extend([c1, c2, p3]);
            from = p3;
        }
        Some(out)
    }

    /// One coordinate of a cubic, silently. `start` is where the cubic begins,
    /// which is what a `turn` steps out from; `base` is what a `+` or `++`
    /// measures from, and the second control point measures from the cubic's
    /// end instead. A `turn` with `dir` of `None` has nothing to turn against.
    fn cubic_point(
        &self,
        c: &Coord,
        xf: Xf,
        start: P,
        base: P,
        dir: Option<(f32, f32)>,
    ) -> Option<P> {
        match c {
            Coord::Turn { step } => turned_along(step, xf, dir?, start).ok(),
            _ => self.silent_follow(c, xf, base),
        }
    }

    /// A `spline`'s points in order. The first is a place; every later one may
    /// be a step from the one before it, the `+` / `++` a `line` also reads.
    fn silent_spline(&self, pts: &[Coord], xf: Xf) -> Option<Vec<P>> {
        let first = match &pts[0] {
            Coord::Rel { .. } => return None,
            c => self.silent_point(c, xf)?,
        };
        let mut out = Vec::with_capacity(pts.len());
        out.push(first);
        for c in &pts[1..] {
            let before = *out.last().expect("the first point");
            out.push(self.silent_follow(c, xf, before)?);
        }
        Some(out)
    }

    /// Where a shape's own `rotate=` turns it: the coordinate written after its
    /// name — the point `anchor=` hangs the frame from — or the middle of the
    /// frame when the statement wrote no single point.
    ///
    /// Two loose corners and a `fit` box have no such point, so they turn about
    /// their own middle. TikZ's `rotate` is a path option and turns about the
    /// coordinate origin; a statement here has no origin to turn about, and a
    /// box that flew across the page would not be what an author wrote it for
    /// (`docs/DESIGN.md`).
    ///
    /// The point is read silently: the shape's own reader will say what is wrong
    /// with a coordinate it cannot resolve, and saying it twice would be two
    /// diagnostics for one mistake.
    fn pivot_of(&self, pts: &[Coord], fit: bool, xf: Xf, mid: P) -> P {
        match pts {
            [one] if !fit => self.silent_local(one, xf).unwrap_or(mid),
            _ => mid,
        }
    }

    /// The same coordinate, in the frame the operators work in. A name holds a
    /// world point, so it is pulled back through `xf` before its x or its y is
    /// borrowed; a literal pair was written in this frame already.
    fn silent_local(&self, c: &Coord, xf: Xf) -> Option<P> {
        match c {
            Coord::Abs(x, y) => Some(P::new(*x, *y)),
            Coord::Polar { angle, radius } => Some(polar(*angle, *radius)),
            Coord::Named(n) => self.names.get(n).map(|p| xf.unapply(p.at())),
            Coord::Anchor { name, anchor } => self
                .names
                .get(name)
                .and_then(|place| match place {
                    Place::Shape(s) => s.anchor(anchor),
                    Place::Point(_) => None,
                })
                .map(|p| xf.unapply(p)),
            Coord::OnPath { name, t } => self
                .paths
                .get(name)
                .and_then(|p| geom::at(p, *t))
                .map(|h| xf.unapply(h.p)),
            // Off the shape's edge, then `dist` further in this frame's own
            // axes — which is what makes `(w1 below 42)` follow a turned group.
            // A written pair keeps one number per axis; a single number is a
            // distance along the way, so a corner splits it (`Walk::axes`).
            Coord::Aside {
                base,
                anchor,
                dir,
                dist,
            } => {
                let edge =
                    xf.unapply(self.aside_edge(base, anchor.as_deref(), *dir, xf)?);
                let (dx, dy) = dist.axes(*dir);
                Some(P::new(
                    edge.x + f32::from(dir.0) * dx,
                    edge.y + f32::from(dir.1) * dy,
                ))
            }
            Coord::Rel { .. } => None,
            Coord::Turn { .. } => None,
            Coord::Shift { by, at } => {
                let p = self.silent_local(at, xf)?;
                let off = self.silent_step_local(by)?;
                Some(P::new(p.x + off.x, p.y + off.y))
            }
            Coord::Derived { base, ops } => {
                let mut p = self.silent_local(base, xf)?;
                for op in ops {
                    p = self.silent_op(op, p, xf)?;
                }
                Some(p)
            }
        }
    }

    fn silent_op(&self, op: &parse::Op, p: P, xf: Xf) -> Option<P> {
        Some(match op {
            parse::Op::Across(c) => {
                let o = self.silent_local(c, xf)?;
                P::new(o.x, p.y)
            }
            parse::Op::Down(c) => {
                let o = self.silent_local(c, xf)?;
                P::new(p.x, o.y)
            }
            parse::Op::Offset(dx, dy) => P::new(p.x + dx, p.y + dy),
            parse::Op::Along { step, turn, to } => {
                along(p, self.silent_local(to, xf)?, *step, *turn)?
            }
            parse::Op::Foot { through, onto } => {
                let a = self.silent_local(through, xf)?;
                let c = self.silent_local(onto, xf)?;
                foot(p, a, c)?
            }
        })
    }

    /// The shape a stroke statement draws, with a thrown-away style: geometry
    /// only, for the path table.
    fn stroke_item(&self, stmt: &Stmt, xf: Xf, carry: Option<Carry>) -> Option<Item> {
        let style = Style::default();
        match stmt {
            Stmt::Line {
                pts,
                steps,
                closed,
                keys,
                ..
            } => {
                let written = pts;
                let (pts, opened) = self.silent_run(written, xf, carry)?;
                // The opening turn begins where the last stroke stopped, so the
                // previous end is a written vertex and its step is a straight
                // one. Both lists grow at the front to keep the pairing.
                let mut grown = Vec::new();
                let written = if opened {
                    grown.push(Coord::Abs(0.0, 0.0));
                    grown.extend_from_slice(written);
                    grown.as_slice()
                } else {
                    written
                };
                let mut grown_steps = Vec::new();
                let steps = if opened {
                    grown_steps.push(Leg::Line);
                    grown_steps.extend_from_slice(steps);
                    grown_steps.as_slice()
                } else {
                    steps
                };
                let pts = self.trim_ends(&pts, written, steps);
                // A step that says how it is walked — `sin`, `cos`, `-|`, `|-` —
                // is the geometry, so the path table reports it as it is; the
                // corner and the wave below both make the path out of points
                // instead.
                if steps.iter().any(|step| *step != Leg::Line) {
                    return Some(self.curved(pts, steps, *closed, style));
                }
                // A wave changes the geometry the path table reports for the
                // same reason a corner does: a label at `(name, 0.5)` belongs on
                // the line the figure draws, not on the chord under it.
                let pts = match (pts.len(), self.pair_in(keys, "wave", 0)) {
                    (2, Some((amp, len))) if !*closed => {
                        geom::wave(pts[0], pts[1], amp, len).unwrap_or(pts)
                    }
                    _ => pts,
                };
                // A corner changes the geometry the path table reports, so it
                // has to be read here too — otherwise a label at `(name, 0.5)`
                // would sit on the sharp polyline the figure does not draw.
                // A corner that does not fit is left sharp: the emit pass is
                // where it becomes a diagnostic. A line opening with `turn`
                // has one vertex more than it wrote, so its corner list would
                // be numbered off by one; the emit pass refuses that pairing.
                let corner = self.silent_corner(keys);
                if !opened
                    && corner.asked()
                    && let Some(insets) = corner.per_vertex(pts.len(), *closed)
                    && let Ok((start, segs)) = geom::rounded(&pts, *closed, &insets)
                {
                    return Some(Item::path(start, segs, *closed, style));
                }
                Some(Item::Line {
                    pts,
                    closed: *closed,
                    style,
                })
            }
            Stmt::Brace {
                from,
                to,
                amp,
                aspect,
                mirror,
                ..
            } => {
                let a = self.silent_point(from, xf)?;
                let b = self.silent_follow(to, xf, a)?;
                let (start, segs) = geom::brace(a, b, *amp, *aspect, *mirror);
                Some(Item::path(start, segs, false, style))
            }
            Stmt::Curve { pts, .. } => {
                let p = self.silent_curve(pts, xf, carry)?;
                Some(self.curve_item(pts, &p, style))
            }
            Stmt::Spline { pts, closed, .. } => {
                let points = self.silent_spline(pts, xf)?;
                Some(self.spline_item(pts, &points, *closed, style))
            }
            Stmt::Bend {
                from,
                to,
                out_deg,
                in_deg,
                loose_out,
                loose_in,
                min_dist,
                ..
            } => {
                let a = self.silent_point(from, xf)?;
                let b = self.silent_follow(to, xf, a)?;
                let shape_a = self.shape_named(from);
                let shape_b = self.shape_named(to);
                // Two ends on one spot with the same angle at both: the two
                // border points are one point, so there is neither a chord nor
                // a loop to draw. The emit pass is where that speaks; here the
                // path table only has to leave the statement out.
                if a == b && *out_deg == *in_deg {
                    return None;
                }
                let (p0, c1, c2, p3) = bend_curve(
                    a,
                    b,
                    shape_a.as_ref(),
                    shape_b.as_ref(),
                    *out_deg,
                    *in_deg,
                    Reach {
                        near: *loose_out,
                        far: *loose_in,
                        min: *min_dist,
                    },
                );
                Some(Item::Curve {
                    p0,
                    c1,
                    c2,
                    p3,
                    style,
                })
            }
            Stmt::Parabola {
                from,
                to,
                apex,
                at,
                height,
                ..
            } => {
                let a = self.silent_point(from, xf)?;
                let b = self.silent_follow(to, xf, a)?;
                let apex = match apex {
                    Some(c) => self.silent_point(c, xf)?,
                    None => bend_on(a, b, *at, *height, xf.vector(P::new(0.0, 1.0))),
                };
                let a = self.border_of(from, a, half_way(a, apex));
                let b = self.border_of(to, b, half_way(b, apex));
                let (start, segs) = geom::parabola(a, b, apex);
                Some(Item::path(start, segs, false, style))
            }
            Stmt::Arc {
                center,
                r,
                from,
                to,
                ..
            } => {
                let start = *from + xf.degrees();
                let radius = *r * xf.s;
                let c = match center {
                    Some(c) => self.silent_point(c, xf)?,
                    None => arc_center(carry?.end, radius, start),
                };
                Some(Item::Arc {
                    center: c,
                    r: radius,
                    from: start,
                    to: *to + xf.degrees(),
                    style,
                })
            }
            _ => None,
        }
    }

    fn emit_all(&mut self, stmts: &[Stmt], xf: Xf, font: &Font) {
        self.styles.push(BTreeMap::new());
        self.depth += 1;
        for stmt in stmts {
            self.emit(stmt, xf, font);
        }
        self.depth -= 1;
        self.styles.pop();
    }

    /// `group clip=<名字>`: the region a group is shown through.
    ///
    /// The name is read from the same two tables coordinates read from — a named
    /// shape, or a named path — because a region is something the figure already
    /// has, not a second way of saying what it has.
    fn clip_key(&mut self, keys: &mut Keys, line: u32) -> Option<Item> {
        let key = keys.take("clip")?;
        let name = match key.value {
            Some(Value::Ident(name)) => name,
            _ => {
                self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "`clip=` 要一个名字：`group clip=洞 { … }`，`洞` 是一个起了名字的\
                          形状或路径"
                        .to_string(),
                });
                return None;
            }
        };
        let start = key.line.max(line);
        self.region_named(&name, start)
    }

    /// A name as a face: the shape or the path it stands for.
    ///
    /// One lookup for the two ways a window is written — `group clip=名字` and
    /// `clip (名字)` — because both name the same two tables and a difference
    /// between them would be a second answer to one question.
    fn region_named(&mut self, name: &str, line: u32) -> Option<Item> {
        match self.place_of(name) {
            Some(Place::Shape(shape)) => match region_of_shape(&shape) {
                Ok(region) => Some(region),
                Err(why) => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!("`{name}` 当不了裁切区域：{why}"),
                    });
                    None
                }
            },
            Some(Place::Point(_)) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!("`{name}` 是一个点，裁不出一块面"),
                });
                None
            }
            None => match self.paths.get(name) {
                Some(path) => match region_of_path(path) {
                    Ok(region) => Some(region),
                    Err(why) => {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!("`{name}` 当不了裁切区域：{why}"),
                        });
                        None
                    }
                },
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!("没有叫 `{name}` 的形状或路径，`clip=` 裁不出来"),
                    });
                    None
                }
            },
        }
    }

    /// `group name=panel`: the box the group's ink covers, as one more entry in
    /// the shape table.
    ///
    /// Measured once the body is written, from the items it left behind, and the
    /// box is the page's own: PGF's `local bounding box` collects the canvas
    /// coordinates of a scope (`pgfmoduleshapes.code.tex:1147`) and makes a
    /// `rectangle` of them with an identity transform, so the node is never
    /// turned by the scope's. `panel.north` is therefore the top of the box on
    /// the page even when the group is turned; a direction in the group's own
    /// frame comes from a shape the group drew.
    fn name_group(&mut self, name: &str, start: usize, line: u32, font: &Font) {
        let Some(ink) = bounds_of(&self.items[start..], font) else {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "组里没有能围的东西：`{name}` 的包围盒是空的（不 `dot` 的 `point` 与\
                     没画出来的 `meet` 都不占地方）"
                ),
            });
            return;
        };
        let shape = box_shape(ink);
        self.names.insert(name.to_string(), Place::Shape(shape));
    }

    /// Registers a shape's name when the collect pass could not.
    ///
    /// A box whose corners read `(ink.…)` is only measurable while it is being
    /// written, so its name reaches the table at the end of its own statement —
    /// the rule `group name=` already follows. A statement *above* it still
    /// cannot see the name, and that is the honest answer: the box did not
    /// exist yet. Everything else was already registered by `collect_pass`, and
    /// this leaves it alone.
    fn name_late(&mut self, name: Option<&str>, shape: Shape) {
        let Some(name) = name else {
            return;
        };
        if name != INK && !self.names.contains_key(name) {
            self.names.insert(name.to_string(), Place::Shape(shape));
        }
    }

    /// `clip (hole);`: the rest of the picture is shown only inside `hole`.
    ///
    /// PGF's clip is a path written into the state, and everything after it in
    /// the scope is cut by it (`pgfmanual-en-tikz-actions.tex:1195-1256`). A
    /// state that lives between statements is the one thing this language does
    /// not have, so the cut is said at a boundary a statement can point at: the
    /// top of the picture, where "everything after" is the rest of the file.
    /// Inside a group the same thought is `group clip=` — the group's body is
    /// the rest of *that* scope.
    ///
    /// The folding happens in [`Compiler::close_clips`], once the statements it
    /// holds have been written.
    fn place_clip(&mut self, name: &str, line: u32) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`clip` 只能在顶层用：组里要裁，写 `group clip=名字 { … }`"
                    .to_string(),
            });
            return;
        }
        if !self.splits.is_empty() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg:
                    "`layer` 之后不能再写 `clip`：裁切罩的是整幅画剩下的部分，图层会把它\
                      切成几摞"
                        .to_string(),
            });
            return;
        }
        let Some(region) = self.region_named(name, line) else {
            return;
        };
        self.clips.push((self.items.len(), region));
        // What the region hides cannot be walked to: the end of a stroke inside
        // it may be outside the window.
        self.carry = None;
    }

    /// Folds everything written after each `clip` into that clip.
    ///
    /// From the last one back, so a second `clip` lands inside the first: two
    /// windows intersect, which is what PGF's accumulated clipping does
    /// (`pgfmanual-en-tikz-actions.tex:1202-1206`).
    fn close_clips(&mut self) {
        while let Some((at, region)) = self.clips.pop() {
            let held = self.items.split_off(at);
            self.items.push(Item::Clip {
                region: Box::new(region),
                items: held,
            });
        }
    }

    fn emit(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        // `(ink.…)` answers with what was drawn *above* this statement, so the
        // box is brought up to date before the statement adds anything.
        self.grow_ink(font);
        match stmt {
            Stmt::Style { name, keys, .. } => {
                self.styles
                    .last_mut()
                    .expect("scope")
                    .insert(name.clone(), keys.clone());
            }
            Stmt::Layer { n, line, .. } => self.switch_layer(*n, *line),
            Stmt::Bbox { a, b, line } => self.set_frame(a, b, xf, *line, font),
            Stmt::Clip { name, line } => self.place_clip(name, *line),
            Stmt::Trim { left, right, line } => self.cut_frame(*left, *right, *line),
            Stmt::Group { keys, body, .. } => {
                let line = stmt.line();
                let mut keys = self.keys(keys.clone());
                let at = keys.coord("at", &mut self.diags);
                let rotate = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
                let scale = keys.num("scale", &mut self.diags).unwrap_or(1.0);
                let name = match keys.take("name").map(|k| (k.value, k.line, k.col)) {
                    None => None,
                    Some((Some(Value::Ident(word)), _, _)) => Some(word),
                    Some((_, at_line, col)) => {
                        self.diags.push(Diag {
                            line: at_line,
                            col,
                            msg:
                                "`name=` 后面要一个标识：组的名字只用来写 `(名字.方位)`"
                                    .into(),
                        });
                        None
                    }
                };
                let clip = self.clip_key(&mut keys, line);
                self.report_leftovers(&keys);
                if scale.abs() < 1e-6 {
                    // Everything inside would collapse onto one point, and a
                    // named point could not be pulled back through the frame:
                    // `fit` divides by the scale. A figure that draws nothing is
                    // a figure with a mistake in it, so say so.
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`scale=0` 把图缩成一个点：缩放要一个非零的数".into(),
                    });
                    return;
                }
                let origin = at.map_or(P::new(0.0, 0.0), |c| self.point(&c, xf, line));
                let inner = Xf {
                    tx: origin.x,
                    ty: origin.y,
                    cos: rotate.to_radians().cos(),
                    sin: rotate.to_radians().sin(),
                    s: scale,
                };
                let start = self.items.len();
                if clip.is_some() {
                    // What the region hides cannot be walked to: the end of a
                    // path inside it may be outside the hole.
                    self.carry = None;
                }
                self.emit_all(body, inner.then(xf), font);
                if let Some(region) = clip {
                    let held = self.items.split_off(start);
                    self.items.push(Item::Clip {
                        region: Box::new(region),
                        items: held,
                    });
                    self.carry = None;
                }
                if let Some(name) = name {
                    self.name_group(&name, start, line, font);
                }
            }
            Stmt::Point {
                at,
                name,
                dot,
                keys,
                ..
            } => {
                let line = stmt.line();
                let p = self.point(at, xf, line);
                let mut keys = self.keys(keys.clone());
                self.no_shadow(&mut keys, "`point`");
                self.no_fading(&mut keys, "`point`");
                self.no_zigzag(&mut keys, "`point`");
                let written = keys.items.clone();
                let quiet = self.diags.len();
                let style = self.resolve_ink(&mut keys, Ink::Fill);
                // A key that complained about its own value has already said
                // what is wrong with this statement; naming it again here would
                // report the same mistake twice.
                let named = self.diags.len() == quiet
                    && self.only_colour(&written, &keys, "`point`");
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`point`");
                if *dot && !named && style.fill.is_none() && style.stroke.is_none() {
                    // `dot` asks for ink and the two keys that could give it
                    // were both said to be nothing: the author wrote a mark and
                    // the picture would have none.
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg:
                            "`point` 写了 `dot`，这一句却一种墨也没有：`stroke=none` / \
                              `fill=none` 拿掉的就是那颗点"
                                .into(),
                    });
                }
                self.names.insert(name.clone(), Place::Point(p));
                if *dot {
                    // A dot marks a place, not a direction, so nothing can be
                    // walked on from it.
                    self.carry = None;
                    self.push(Item::Point {
                        pos: p,
                        name: name.clone(),
                        dot: true,
                        style,
                    });
                }
            }
            _ => self.emit_shape(stmt, xf, font),
        }
    }

    fn emit_shape(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        // A `line` or a `curve` reads the end the statement before it left, so
        // its pair is not cleared until after its points are read — and an `arc`
        // written without `center=` reads it too, since that is where it starts.
        // Everything else either hands on its own end or cuts the chain; a
        // statement that draws nothing leaves the pair alone.
        let reads_it = matches!(stmt, Stmt::Line { .. } | Stmt::Curve { .. })
            || matches!(stmt, Stmt::Arc { center: None, .. });
        if !reads_it && !matches!(stmt, Stmt::Meet { .. } | Stmt::Spacing { .. }) {
            self.carry = None;
        }
        match stmt {
            Stmt::Line {
                pts,
                steps,
                closed,
                keys,
                ..
            } => {
                let line = stmt.line();
                let written = pts;
                let (pts, opened) = self.run(written, xf, line);
                // The turn has been read; from here on this statement is the
                // one that must hand on an end, or leave none.
                self.carry = None;
                // An opening `turn` makes the previous end the first vertex and
                // its step the second: both lists grow at the front, or the
                // points and the legs stop lining up.
                let mut grown = Vec::new();
                let written = if opened {
                    grown.push(Coord::Abs(0.0, 0.0));
                    grown.extend_from_slice(written);
                    grown.as_slice()
                } else {
                    written
                };
                let mut grown_steps = Vec::new();
                let steps = if opened {
                    grown_steps.push(Leg::Line);
                    grown_steps.extend_from_slice(steps);
                    grown_steps.as_slice()
                } else {
                    steps
                };
                let pts = self.trim_ends(&pts, written, steps);
                let mut keys = self.keys(keys.clone());
                // The name was read in the collect pass; take it so it is not
                // reported as a key this statement cannot use.
                let _ = keys.take("name");
                let wave = keys.pair("wave", &mut self.diags);
                let mut corner = self.corner(&mut keys);
                if opened && corner.asked() {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`corner=` 一个数对一个写下的顶点：这一句以 `turn` 开头，\
                              接上的那一段没有写下的顶点，数不进去"
                            .to_string(),
                    });
                    corner = Corners::All(0.0);
                }
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                let stepped = steps.iter().any(|step| *step != Leg::Line);
                // Both of these rebuild the path out of straight pieces they
                // count themselves, so a step that was told how to walk is not
                // theirs to walk.
                if stepped {
                    let legs = legs_said(steps);
                    if wave.is_some() {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!(
                                "`wave=` 与 {legs} 不能写在同一句 `line` 里：蛇形沿两个点连的\
                                 直弦撒，这一段已经拐了弯"
                            ),
                        });
                    }
                    if corner.asked() {
                        let why = if steps
                            .iter()
                            .any(|s| matches!(s, Leg::Sin | Leg::Cos))
                        {
                            "圆角磨的是两条直边的夹角，`sin` / `cos` 的段没有夹角"
                        } else {
                            "`corner=` 一个数对一个写下的顶点，`-|` / `|-` 的拐点不在坐标里"
                        };
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!(
                                "`corner=` 与 {legs} 不能写在同一句 `line` 里：{why}"
                            ),
                        });
                    }
                }
                let pts = match wave {
                    Some((amp, len)) if !stepped => {
                        self.waved(pts, amp, len, *closed, &corner, line)
                    }
                    _ => pts,
                };
                let item = if stepped {
                    self.curved(pts, steps, *closed, style)
                } else {
                    self.stroked(pts, *closed, corner, style, line)
                };
                if *closed {
                    self.no_ends(&style, line, "闭合的 `line`");
                }
                self.carry = carry_of(&item);
                self.push(item);
            }
            Stmt::Curve { pts, keys, .. } => {
                let line = stmt.line();
                let p = self.curve_points(pts, xf, line);
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                let item = self.curve_item(pts, &p, style);
                self.carry = carry_of(&item);
                self.push(item);
            }
            Stmt::Spline {
                pts, keys, closed, ..
            } => {
                let line = stmt.line();
                let Some(points) = self.spline_points(pts, xf, *closed, line) else {
                    return;
                };
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                let item = self.spline_item(pts, &points, *closed, style);
                if *closed {
                    self.no_ends(&style, line, "闭合的 `spline`");
                }
                self.carry = carry_of(&item);
                self.push(item);
            }
            Stmt::Bend {
                from,
                to,
                out_deg,
                in_deg,
                loose_out,
                loose_in,
                min_dist,
                keys,
                ..
            } => {
                let line = stmt.line();
                let a = self.point(from, xf, line);
                let b = self.follow(to, xf, a, line);
                let shape_a = self.shape_named(from);
                let shape_b = self.shape_named(to);
                // Two ends on one spot with the same angle at both: the two
                // border points are one point, so there is neither a chord nor
                // a loop to draw. A loop leaves by one direction and comes back
                // by another.
                if a == b && *out_deg == *in_deg {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`bend` 的两端在一处时 `out=` 与 `in=` 要写两个不同的角：一端出去、一端回来"
                            .to_string(),
                    });
                    return;
                }
                let (p0, c1, c2, p3) = bend_curve(
                    a,
                    b,
                    shape_a.as_ref(),
                    shape_b.as_ref(),
                    *out_deg,
                    *in_deg,
                    Reach {
                        near: *loose_out,
                        far: *loose_in,
                        min: *min_dist,
                    },
                );
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                let item = Item::Curve {
                    p0,
                    c1,
                    c2,
                    p3,
                    style,
                };
                self.carry = carry_of(&item);
                self.push(item);
            }
            Stmt::Parabola {
                from,
                to,
                apex,
                at,
                height,
                keys,
                ..
            } => {
                let line = stmt.line();
                let a = self.point(from, xf, line);
                let b = self.follow(to, xf, a, line);
                // The bend is a point of its own, or a place on the chord
                // lifted by `height` in the statement's own frame: a group's
                // turn lifts it the same way `++` lifts a step.
                let apex = match apex {
                    Some(c) => self.point(c, xf, line),
                    None => bend_on(a, b, *at, *height, xf.vector(P::new(0.0, 1.0))),
                };
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                // The two ends keep their tangent when a shape's border pulls
                // them in: the control point beside each is the direction the
                // curve leaves it by.
                let a = self.border_of(from, a, half_way(a, apex));
                let b = self.border_of(to, b, half_way(b, apex));
                let (start, segs) = geom::parabola(a, b, apex);
                let item = Item::path(start, segs, false, style);
                self.carry = carry_of(&item);
                self.push(item);
            }
            Stmt::Brace {
                from,
                to,
                amp,
                aspect,
                mirror,
                keys,
                ..
            } => {
                let line = stmt.line();
                let a = self.point(from, xf, line);
                let b = self.follow(to, xf, a, line);
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                let (start, segs) = geom::brace(a, b, *amp, *aspect, *mirror);
                let item = Item::path(start, segs, false, style);
                self.carry = carry_of(&item);
                self.push(item);
            }
            Stmt::Arc {
                center,
                r,
                from,
                to,
                keys,
                ..
            } => {
                let line = stmt.line();
                let start = from + xf.degrees();
                let radius = r * xf.s;
                let c = match center {
                    Some(c) => self.point(c, xf, line),
                    None => match self.carry {
                        Some(carry) => arc_center(carry.end, radius, start),
                        None => {
                            self.diags.push(Diag {
                                line,
                                col: 1,
                                msg: "不写 `center=` 的 `arc` 从上一笔的末端起笔，这里前面没有\
                                      一笔：它要么写在一条留下端点的路径之后（`line`、`curve`、\
                                      `bend`、`arc`、`parabola`），要么把 `center=` 写出来"
                                    .into(),
                            });
                            return;
                        }
                    },
                };
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                let Some(span) = self.arc_span(*from, *to, line) else {
                    return;
                };
                if style.fill.is_some() && !matches!(style.arrow, Arrow::No) {
                    // Filling closes the two ends with the chord, and a closed
                    // shape has no ends to aim an arrow at (the same line as
                    // "a closed shape cannot take an arrow", §3.1).
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`arc` 不能同时写 `fill` 与 `arrow`：填充用弦收口，收口后没有端点；\
                              要箭头就只描边，要扇形就另写一条 `wedge`"
                            .into(),
                    });
                    return;
                }
                let from = start;
                let item = Item::Arc {
                    center: c,
                    r: radius,
                    from,
                    to: from + span,
                    style,
                };
                self.carry = carry_of(&item);
                self.push(item);
            }
            Stmt::Wedge {
                center,
                inner,
                outer,
                from,
                to,
                keys,
                ..
            } => {
                let line = stmt.line();
                let c = self.point(center, xf, line);
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`wedge`");
                if (to - from).abs() > 360.0 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "一条 `wedge` 只画不足一圈，拆成多条".into(),
                    });
                    return;
                }
                // A wedge that closes on itself is a ring, and one arc cannot
                // draw it: two half-turns can. Say so instead of emitting a
                // degenerate path the browser silently drops. The span keeps
                // its sign, as an `arc`'s does: `to` below `from` is the turn
                // the other way round, not the long way round.
                let span = to - from;
                if !(0.5..=359.5).contains(&span.abs()) {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg:
                            "`wedge` 要跨开一点：0.5° ≤ |to − from| ≤ 359.5°。整圈用两块拼"
                                .into(),
                    });
                    return;
                }
                let from = from + xf.degrees();
                self.push(Item::Wedge {
                    center: c,
                    inner: inner * xf.s,
                    outer: outer * xf.s,
                    from,
                    to: from + span,
                    style,
                });
            }
            Stmt::Rect { pts, fit, keys, .. } => {
                let line = stmt.line();
                let node = node_in(keys, font, &mut self.diags);
                // Claimed again at the end of the statement, for the one case
                // the collect pass cannot measure (`name_late`).
                let late = keyed_name(keys);
                let mut keys = self.keys(keys.clone());
                // The name was read in the collect pass, as a shape: it keeps
                // its nine anchors and nothing else. Taking the key here keeps
                // it from being reported as one this statement cannot use.
                let _ = keys.take("name");
                // `split` is a circle's word: a box cut in two is TikZ's
                // `rectangle split`, which stacks parts of their own heights
                // (`docs/DESIGN.md`), not a chord across the middle.
                if let Some(k) = keys.take("split") {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`split` 只给 `circle`：方块拆两半是 TikZ 的 `rectangle split`，\
                              这里不收"
                            .into(),
                    });
                    return;
                }
                // `fit` is a flag of the statement, not of a style: what a box
                // wraps is a fact about that line of the file.
                if keys.flag("fit", &mut self.diags) && !*fit {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`fit` 不能放在 `style=` 里：一条语句围什么，得在这条语句上写".into(),
                    });
                }
                if node.is_some() && (xf.s - 1.0).abs() > 1e-6 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg:
                            "字撑开的形状不能放在 `scale=` 里：框会跟着坐标缩，字不会；\
                              要么写死 `size=`，要么把字写成另一条 `text`"
                                .into(),
                    });
                    return;
                }
                // The label's own keys were read by `node_in`, from the
                // statement as written; taking them here keeps the shape from
                // reporting them as keys it cannot use. `min=` is not one of
                // them: `node_in` never looks at it, and it is read two lines
                // down into the box — taking it here would read `None` and
                // leave the floor silently unapplied.
                //
                // The face, size, cut and colour are read again because the
                // labels hung on this shape are set from them
                // (`push_marks`), and `node_in` keeps them to itself.
                let mut look = MarkLook {
                    size: keys.num("font", &mut self.diags).unwrap_or(12.0),
                    face: keys.face(&mut self.diags),
                    cut: keys.cut(&mut self.diags),
                    color: keys
                        .color("color", &mut self.diags)
                        .flatten()
                        .unwrap_or_else(palette::text),
                    label_gap: 0.0,
                    pin_gap: 0.0,
                };
                look.label_gap = keys.num("labeldistance", &mut self.diags).unwrap_or(0.0);
                look.pin_gap = keys
                    .num("pindistance", &mut self.diags)
                    .unwrap_or_else(|| look.default_pin_gap(font));
                let marks = keys.marks(&["label", "labelmath", "pin", "pinmath"]);
                for name in [
                    "text", "math", "font", "inset", "cut", "face", "align", "textwidth",
                    "textheight", "textdepth", "color", "lower", "lowermath", "lowerfont",
                    "lowercut", "lowerface", "lowercolor",
                ] {
                    let _ = keys.take(name);
                }
                let k = BoxKeys {
                    size: keys.pair("size", &mut self.diags),
                    hang: keys.hang(&mut self.diags),
                    pad: keys.num("pad", &mut self.diags),
                    node: node.as_ref().map(|n| self.node_box(n)),
                    lines: word_lines(node.as_ref(), font),
                    min: keys.num("min", &mut self.diags),
                    minw: keys.num("minw", &mut self.diags),
                    minh: keys.num("minh", &mut self.diags),
                    outer: outer_sep(&mut keys, &mut self.diags),
                    border: keys.num("borderrotate", &mut self.diags),
                };
                // A shape's own turn, read before the leftovers are reported:
                // `rotate=` is the shape's word here, not one it cannot use.
                let spin = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
                let kind = match shape_of(&mut keys, &mut self.diags) {
                    Some(k) => k,
                    None => return,
                };
                // The border's own turn, and the one shape it cannot turn: a
                // box that turns is a turned box, which `rotate=` already is.
                let tilt = k.border.unwrap_or(0.0);
                if tilt != 0.0 && !kind.is_polygon() {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`borderrotate=` 只转多边形（`shape=diamond` / `triangle` / \
                              `dart` / `trapezium`）：盒子要转就写 `rotate=`"
                            .into(),
                    });
                    return;
                }
                let corner = self.corner_num(&mut keys, line, "`rect`");
                if kind.is_polygon() && corner != 0.0 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!(
                            "`corner=` 是给盒子的四个直角的：{}的角是 {} 个尖，磨不了",
                            shape_word(kind),
                            poly(kind, (1.0, 1.0), 0.0).1
                        ),
                    });
                    return;
                }
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`rect`");
                let turned = xf.sin.abs() > f32::EPSILON || spin != 0.0;

                if !*fit && k.size.is_none() && k.node.is_none() && !k.has_floor() {
                    // Two written corners, through the same reader as always: a
                    // name is in world space already, and `unapply`-ing it only
                    // to map it back would move the last digits of every box.
                    if k.pad.is_some() {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: "`pad=` 是给 `fit` 的：这个盒子没有要围的东西".into(),
                        });
                        return;
                    }
                    if k.hang.is_some() {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: "`anchor=` 要配 `size=`：盒子得有尺寸，才知道哪一边落在这个点上"
                                .into(),
                        });
                        return;
                    }
                    if pts.len() != 2 {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!(
                                "`rect` 要么两个角，要么 `size=` 加一个点，要么 `fit` 加一串要\
                                 围住的东西（这里给了 {} 个坐标）",
                                pts.len()
                            ),
                        });
                        return;
                    }
                    if turned || kind.is_polygon() {
                        // Four corners as one closed stroke: the two written
                        // corners are *opposite* ones, and their min/max
                        // describes a different, smaller shape (28×28 at 30°
                        // came out 10×38). A polygon is a closed stroke at any
                        // angle, so it takes this path even unturned.
                        let a = self.local_point(&pts[0], xf, line);
                        let b = self.local_point(&pts[1], xf, line);
                        let mid = P::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                        let gx = spun(xf, self.pivot_of(pts, *fit, xf, mid), spin);
                        let item = if kind.is_polygon() {
                            let half = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
                            poly_ink(kind, mid, half, gx, tilt, style)
                        } else {
                            self.box_path(a, b, gx, corner, style, line)
                        };
                        self.push(item);
                        let half = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
                        let shape = span_shape(mid, half, gx, kind, k.lines, sep(xf, &k), tilt);
                        self.name_late(late, shape);
                        self.push_marks(marks, &shape, font, look, xf.degrees());
                    } else {
                        let pa = self.point(&pts[0], xf, line);
                        let pb = self.point(&pts[1], xf, line);
                        self.push(Item::Rect {
                            min: P::new(pa.x.min(pb.x), pa.y.min(pb.y)),
                            max: P::new(pa.x.max(pb.x), pa.y.max(pb.y)),
                            radius: corner,
                            style,
                        });
                        let mid = P::new((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0);
                        let half = ((pb.x - pa.x).abs() / 2.0, (pb.y - pa.y).abs() / 2.0);
                        let shape = span_shape(
                            mid,
                            half,
                            Xf::IDENTITY,
                            ShapeKind::Box,
                            k.lines,
                            sep(xf, &k),
                            0.0,
                        );
                        self.name_late(late, shape);
                        self.push_marks(marks, &shape, font, look, xf.degrees());
                    }
                    return;
                }

                let corners = if kind.is_polygon() {
                    self.poly_corners(pts, *fit, &k, kind, At::writing(xf, line))
                } else {
                    self.rect_corners(pts, *fit, &k, At::writing(xf, line))
                };
                let Some((a, b)) = corners else {
                    return;
                };
                let mid = P::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                let gx = spun(xf, self.pivot_of(pts, *fit, xf, mid), spin);
                if kind.is_polygon() {
                    let half = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
                    let item = poly_ink(kind, mid, half, gx, tilt, style);
                    self.push(item);
                } else if turned {
                    let item = self.box_path(a, b, gx, corner, style, line);
                    self.push(item);
                } else {
                    let pa = xf.apply(a);
                    let pb = xf.apply(b);
                    self.push(Item::Rect {
                        min: P::new(pa.x.min(pb.x), pa.y.min(pb.y)),
                        max: P::new(pa.x.max(pb.x), pa.y.max(pb.y)),
                        radius: corner,
                        style,
                    });
                }
                if let Some(n) = node {
                    self.push_node(n, gx.apply(mid), gx.degrees(), font);
                }
                let half = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
                let shape = span_shape(mid, half, gx, kind, k.lines, sep(xf, &k), tilt);
                self.name_late(late, shape);
                self.push_marks(marks, &shape, font, look, xf.degrees());
            }
            Stmt::Ellipse { pts, fit, keys, .. } => {
                let line = stmt.line();
                let node = node_in(keys, font, &mut self.diags);
                let late = keyed_name(keys);
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let _ = keys.flag("fit", &mut self.diags);
                let pad = keys.num("pad", &mut self.diags);
                if let Some(k) = keys.take("split") {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`split` 只给 `circle`：椭圆没有拆开的写法".into(),
                    });
                    return;
                }
                while let Some(k) = keys.take("corner") {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "椭圆没有角：`corner=` 是给 `rect` 的".into(),
                    });
                }
                if let Some(k) = keys.take("borderrotate") {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "椭圆没有边框角：`borderrotate=` 只转多边形，要转写 `rotate=`".into(),
                    });
                }
                let mut look = MarkLook {
                    size: keys.num("font", &mut self.diags).unwrap_or(12.0),
                    face: keys.face(&mut self.diags),
                    cut: keys.cut(&mut self.diags),
                    color: keys
                        .color("color", &mut self.diags)
                        .flatten()
                        .unwrap_or_else(palette::text),
                    label_gap: 0.0,
                    pin_gap: 0.0,
                };
                look.label_gap = keys.num("labeldistance", &mut self.diags).unwrap_or(0.0);
                look.pin_gap = keys
                    .num("pindistance", &mut self.diags)
                    .unwrap_or_else(|| look.default_pin_gap(font));
                let marks = keys.marks(&["label", "labelmath", "pin", "pinmath"]);
                for name in [
                    "text", "math", "font", "inset", "cut", "face", "align", "textwidth",
                    "textheight", "textdepth", "color", "lower", "lowermath", "lowerfont",
                    "lowercut", "lowerface", "lowercolor",
                ] {
                    let _ = keys.take(name);
                }
                let k = BoxKeys {
                    size: keys.pair("size", &mut self.diags),
                    hang: keys.hang(&mut self.diags),
                    pad,
                    node: node.as_ref().map(|n| self.node_box(n)),
                    lines: word_lines(node.as_ref(), font),
                    min: keys.num("min", &mut self.diags),
                    minw: keys.num("minw", &mut self.diags),
                    minh: keys.num("minh", &mut self.diags),
                    outer: outer_sep(&mut keys, &mut self.diags),
                    border: None,
                };
                let spin = keys.num("rotate", &mut self.diags).unwrap_or(0.0);
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`ellipse`");
                if node.is_some() && (xf.s - 1.0).abs() > 1e-6 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg:
                            "字撑开的椭圆不能放在 `scale=` 里：轴会跟着坐标缩，字不会；\
                              要么写死 `size=`，要么把字写成另一条 `text`"
                                .into(),
                    });
                    return;
                }
                // An ellipse asks for the box it is inscribed in, and a box has
                // three ways to be known (`docs/DESIGN.md`); two corners is not
                // one of them, because an ellipse has no corners to name.
                if !*fit && k.size.is_none() && k.node.is_none() && !k.has_floor() {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: if pts.len() == 2 {
                            "椭圆没有两个角：写 `size=` 加一个中心，或 `fit` 加一串要围住的东西"
                                .into()
                        } else {
                            "`ellipse` 要一个尺寸：`size=`、`text=` 撑开，或 `fit` 围住东西"
                                .into()
                        },
                    });
                    return;
                }
                if k.has_floor() && k.node.is_none() && k.size.is_none() && !*fit {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`min=` 是字撑开的椭圆的下限：没有字，尺寸写 `size=`"
                            .into(),
                    });
                    return;
                }
                let Some((a, b)) =
                    self.oval_corners(pts, *fit, &k, At::writing(xf, line))
                else {
                    return;
                };
                let mid = P::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                let gx = spun(xf, self.pivot_of(pts, *fit, xf, mid), spin);
                let turned = xf.sin.abs() > f32::EPSILON || spin != 0.0;
                if turned {
                    let item = self.oval_path(a, b, gx, style);
                    self.push(item);
                } else {
                    let pa = xf.apply(a);
                    let pb = xf.apply(b);
                    self.push(Item::Ellipse {
                        center: P::new((pa.x + pb.x) / 2.0, (pa.y + pb.y) / 2.0),
                        rx: (pb.x - pa.x).abs() / 2.0,
                        ry: (pb.y - pa.y).abs() / 2.0,
                        style,
                    });
                }
                if let Some(n) = node {
                    self.push_node(n, gx.apply(mid), gx.degrees(), font);
                }
                let half = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
                let shape = span_shape(mid, half, gx, ShapeKind::Ellipse, k.lines, sep(xf, &k), 0.0);
                self.name_late(late, shape);
                self.push_marks(marks, &shape, font, look, xf.degrees());
            }
            Stmt::Grid {
                a, b, step, keys, ..
            } => {
                let line = stmt.line();
                let mut keys = self.keys(keys.clone());
                // A lattice is a set of strokes: there is no face to fill and no
                // single path to name. `fill=` left to the style would paint
                // nothing and say nothing, and a name would point at one line of
                // many — both are refused where they are written.
                while let Some(k) = keys.take("fill") {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`grid` 是一组线，没有可填的面；要底色另写一条 `rect`"
                            .into(),
                    });
                }
                while let Some(k) = keys.take("name") {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`grid` 是一组线，没有单一的路径名可用".into(),
                    });
                }
                let phase = self.grid_phase(&mut keys);
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`grid`");

                // The lattice is built in the statement's own frame and each
                // line mapped from there: a turned grid is still a square grid,
                // and a corner may be a named point like a `rect`'s. Working in
                // that frame is also what the phase is measured in.
                let step = *step;
                let pa = self.local_point(a, xf, line);
                let pb = self.local_point(b, xf, line);
                let lo = P::new(pa.x.min(pb.x), pa.y.min(pb.y));
                let hi = P::new(pa.x.max(pb.x), pa.y.max(pb.y));
                let span = (hi.x - lo.x, hi.y - lo.y);
                // A step of zero switches that direction off, which is how TikZ
                // draws a grid of one direction only: "if the x-step or y-step
                // is 0, the corresponding lines are not drawn"
                // (`pgfmanual-en-tikz-paths.tex:656`). Negative steps are
                // refused: the box already says where the lattice stops, and a
                // step backwards would put every line outside it.
                if step.0 < 0.0 || step.1 < 0.0 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!(
                            "`grid` 的 `step=` 不能是负数，这里 {}；要让一向不画就写 0",
                            step.0.min(step.1)
                        ),
                    });
                    return;
                }
                if step.0 == 0.0 && step.1 == 0.0 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`grid` 的 `step=` 两向都是 0，没有线可画".into(),
                    });
                    return;
                }
                if span.0 <= 0.0 || span.1 <= 0.0 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`grid` 的两个角点在 x 和 y 上都要有跨度，否则没有网格可画"
                            .into(),
                    });
                    return;
                }
                let nx = if step.0 > 0.0 {
                    self.grid_steps(lo.x, hi.x, step.0, phase, "x", line)
                } else {
                    None
                };
                let ny = if step.1 > 0.0 {
                    self.grid_steps(lo.y, hi.y, step.1, phase, "y", line)
                } else {
                    None
                };
                // A direction that was asked for and could not be fitted has
                // been reported; half a lattice is not what the author asked
                // for, so the statement draws nothing.
                if (step.0 > 0.0 && nx.is_none()) || (step.1 > 0.0 && ny.is_none()) {
                    return;
                }
                let place = |x: f32, y: f32| xf.apply(P::new(x, y));
                if let Some((x0, n)) = nx {
                    for k in 0..n {
                        let x = x0 + k as f32 * step.0;
                        self.push(Item::Line {
                            pts: vec![place(x, lo.y), place(x, hi.y)],
                            closed: false,
                            style,
                        });
                    }
                }
                if let Some((y0, n)) = ny {
                    for k in 0..n {
                        let y = y0 + k as f32 * step.1;
                        self.push(Item::Line {
                            pts: vec![place(lo.x, y), place(hi.x, y)],
                            closed: false,
                            style,
                        });
                    }
                }
            }
            Stmt::Circle {
                pts,
                r,
                through,
                fit,
                keys,
                ..
            } => {
                let line = stmt.line();
                let node = node_in(keys, font, &mut self.diags);
                let late = keyed_name(keys);
                let mut keys = self.keys(keys.clone());
                let _ = keys.take("name");
                let _ = keys.flag("fit", &mut self.diags);
                // `split` is TikZ's `circle split`: the circle is cut across the
                // middle and the two halves hold the two parts of the text. Read
                // here beside the words, because the two keys are one idea and
                // `node_in` has already said so when only one of them is written.
                let split = keys.flag("split", &mut self.diags);
                let pad = keys.num("pad", &mut self.diags);
                for (name, why) in [
                    ("size", "`size=` 是给 `rect` 的：圆的尺寸就是一个 `r=`"),
                    ("anchor", "`circle` 挂的是圆心；要贴边就把 `r` 算进坐标"),
                    (
                        "rotate",
                        "圆转过去还是同一个圆：要转字就另写一条 `text … rotate=`，\
                         方位词也仍是东南西北",
                    ),
                    (
                        "borderrotate",
                        "圆没有边框角：`borderrotate=` 只转多边形，圆转过去还是同一个圆",
                    ),
                ] {
                    if let Some(k) = keys.take(name) {
                        self.diags.push(Diag {
                            line: k.line,
                            col: k.col,
                            msg: why.to_string(),
                        });
                    }
                }
                let mut look = MarkLook {
                    size: keys.num("font", &mut self.diags).unwrap_or(12.0),
                    face: keys.face(&mut self.diags),
                    cut: keys.cut(&mut self.diags),
                    color: keys
                        .color("color", &mut self.diags)
                        .flatten()
                        .unwrap_or_else(palette::text),
                    label_gap: 0.0,
                    pin_gap: 0.0,
                };
                look.label_gap = keys.num("labeldistance", &mut self.diags).unwrap_or(0.0);
                look.pin_gap = keys
                    .num("pindistance", &mut self.diags)
                    .unwrap_or_else(|| look.default_pin_gap(font));
                let marks = keys.marks(&["label", "labelmath", "pin", "pinmath"]);
                // `min=` stays: it is read into the box below, and only the
                // label's own keys are `node_in`'s.
                for name in [
                    "text", "math", "font", "inset", "cut", "face", "align", "textwidth",
                    "textheight", "textdepth", "color", "lower", "lowermath", "lowerfont",
                    "lowercut", "lowerface", "lowercolor",
                ] {
                    let _ = keys.take(name);
                }
                // Read before the leftover report, not after it: `min=` is not a
                // label key, so asking for it later would both report it unused
                // and read it too late to hold the radius up.
                let k = BoxKeys {
                    size: None,
                    hang: None,
                    pad,
                    node: node.as_ref().map(|n| self.node_box(n)),
                    lines: word_lines(node.as_ref(), font),
                    min: keys.num("min", &mut self.diags),
                    minw: keys.num("minw", &mut self.diags),
                    minh: keys.num("minh", &mut self.diags),
                    outer: outer_sep(&mut keys, &mut self.diags),
                    border: None,
                };
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`circle`");
                if node.is_some() && (xf.s - 1.0).abs() > 1e-6 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg:
                            "字撑开的圆不能放在 `scale=` 里：半径会跟着坐标缩，字不会；\
                              要么写死 `r=`，要么把字写成另一条 `text`"
                                .into(),
                    });
                    return;
                }
                let Some((local_center, r)) = self.circle_at(
                    pts,
                    *r,
                    through.as_deref(),
                    *fit,
                    &k,
                    At::writing(xf, line),
                ) else {
                    return;
                };
                // The plain form keeps reading its centre the way it always has:
                // a name is already in world space, and pulling it back through
                // `unapply` only to push it forward again would move the last
                // digits of every circle that sits on a named point.
                let c = if *fit {
                    xf.apply(local_center)
                } else {
                    self.point(&pts[0], xf, line)
                };
                self.push(Item::Circle {
                    center: c,
                    r: r * xf.s,
                    style,
                });
                if split && let Some(stroke) = style.stroke {
                    // The cut is part of the border, not a second line: it takes
                    // the border's width, dash and colour, and it is **not**
                    // doubled — TikZ strokes a shape's foreground path once,
                    // while `double` only wraps the background path
                    // (`pgflibraryshapes.multipart.code.tex:166-179`; the
                    // manual's own `circle split` on page 231 shows a doubled
                    // rim over a single chord).
                    let chord = Style {
                        stroke: Some(stroke),
                        fill: None,
                        double: None,
                        core: None,
                        arrow: Arrow::No,
                        heads: Heads::NONE,
                        ..style
                    };
                    self.push(Item::Line {
                        pts: vec![
                            xf.apply(P::new(local_center.x - r, local_center.y)),
                            xf.apply(P::new(local_center.x + r, local_center.y)),
                        ],
                        closed: false,
                        style: chord,
                    });
                }
                if let Some(n) = node {
                    self.push_node(n, c, xf.degrees(), font);
                }
                // A circle has one radius and no corner, so its frame only
                // decides which way `label=60` points: the two half-axes are
                // the radius along the frame's own axes.
                let shape = span_shape(c, (r, r), xf, ShapeKind::Circle, k.lines, sep(xf, &k), 0.0);
                self.name_late(late, shape);
                self.push_marks(marks, &shape, font, look, xf.degrees());
            }
            Stmt::Text { at, text, keys, .. } => {
                let line = stmt.line();
                let (pos, tangent) = self.place(at, xf, line);
                let mut keys = self.keys(keys.clone());
                self.no_opacity(&mut keys, "`text`");
                self.no_zigzag(&mut keys, "`text`");
                self.no_shadow(&mut keys, "`text`");
                self.no_fading(&mut keys, "`text`");
                let (anchor, mut valign) = keys.anchor(&mut self.diags);
                if let Some(old) = keys.valign(&mut self.diags) {
                    valign = old;
                }
                // `size` is a typographic length, not a geometric one: a group's
                // `scale` moves the point the text sits on, never how big it is.
                let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
                let face = keys.face(&mut self.diags);
                let color = keys
                    .color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
                let rotate = keys.num("rotate", &mut self.diags);
                let sloped = keys.flag("sloped", &mut self.diags);
                let upsidedown = keys.flag("upsidedown", &mut self.diags);
                let above = keys.num("above", &mut self.diags);
                let below = keys.num("below", &mut self.diags);
                // `bg=` is TikZ's `node[fill=white]`: the patch a label wears so
                // that it can cross a grid line instead of the line running
                // through it. `inset=` is the gap between ink and patch edge,
                // TikZ's `inner sep`; it is a length, so `scale` moves it.
                let bg = keys.color("bg", &mut self.diags).flatten();
                let inset = if bg.is_some() {
                    keys.num("inset", &mut self.diags).unwrap_or(2.0)
                } else {
                    2.0
                };
                // Both of these are the path speaking: an angle and a side only
                // exist on a path, and each has exactly one way to be said.
                if sloped && rotate.is_some() {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`sloped` 与 `rotate=` 只能写一个".into(),
                    });
                }
                // `upsidedown` says what a run that climbs leftwards should read
                // like; with no `sloped` there is no angle for it to keep.
                if upsidedown && !sloped {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`upsidedown` 只与 `sloped` 一起写：它说的是顺着路径写的那一行字要不要翻正"
                            .into(),
                    });
                }
                if above.is_some() && below.is_some() {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`above=` 与 `below=` 只能写一个".into(),
                    });
                }
                if tangent.is_none() && (sloped || above.is_some() || below.is_some()) {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`sloped` / `above=` / `below=` 要配 `(路径名, t)` 坐标"
                            .into(),
                    });
                }
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`text`");
                // A string may hold more than one line (`\n`) and more than one
                // ink (`[words]{color=ink}`) — TikZ's `align=center` plus `\\`, and its
                // `\textcolor`. One line of one run is what almost every `text`
                // is, and it keeps the code path (and the bytes) it always had.
                let lines = match runs::parse(text) {
                    Ok(lines) => lines,
                    Err(bad) => {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: bad.msg,
                        });
                        return;
                    }
                };
                let simple = lines.len() == 1 && lines[0].len() <= 1;
                if !simple && (sloped || rotate.is_some()) {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "多行或多色的字还不能转：转过去要逐段算位置，先用 `group rotate=`"
                            .into(),
                    });
                }
                // The point a run is placed on is its baseline; a figure that
                // is laid out in rows thinks in the middle of a line, and the
                // distance between the two is the face's own numbers.
                let mut pos =
                    P::new(pos.x, pos.y + valign.shift(face, size, font, lines.len()));
                let mut rotate = rotate.unwrap_or(0.0);
                // A point on a path is already in world space, `group` included,
                // so the group's own turn is not added on top. A run that
                // travels leftwards is turned round first, so that the words
                // read left to right — PGF negates the direction when its `x`
                // is negative (`pgfcoretransformations.code.tex:481-487`), and
                // `upsidedown` is the switch that keeps the path's own way.
                let turn = if let Some((tx, ty)) = tangent {
                    let (tx, ty) = if sloped && !upsidedown && tx < 0.0 {
                        (-tx, -ty)
                    } else {
                        (tx, ty)
                    };
                    if sloped {
                        rotate = ty.atan2(tx).to_degrees();
                    }
                    let d = above.unwrap_or(0.0) - below.unwrap_or(0.0);
                    if d != 0.0 {
                        pos = P::new(pos.x - ty * d, pos.y + tx * d);
                    }
                    0.0
                } else {
                    xf.degrees()
                };
                if let Some(bg) = bg {
                    let widths = self.line_widths(&lines, face, size, font);
                    self.backdrop(
                        pos,
                        Patch {
                            w: widths.iter().copied().fold(0.0, f32::max),
                            up: face.ascent(font) * size
                                + (lines.len().saturating_sub(1)) as f32
                                    * line_gap(size),
                            down: face.descent(font) * size,
                            anchor,
                            inset,
                            color: bg,
                            turn: rotate + turn,
                        },
                        line,
                    );
                }
                if simple {
                    let ink = match self.ink(lines[0].first(), color, line) {
                        Some(ink) => ink,
                        None => return,
                    };
                    self.push(Item::Text {
                        pos,
                        anchor,
                        text: runs::plain(&lines[0]),
                        text_length: None,
                        size,
                        color: ink,
                        face,
                        cut: lines[0].first().map(|r| r.cut).unwrap_or_default(),
                        rotate: rotate + turn,
                    });
                    return;
                }
                // A block: every line is one row of runs, laid from the line's
                // own left edge — the anchor is the block's, not each run's.
                let widths = self.line_widths(&lines, face, size, font);
                for (k, line_runs) in lines.iter().enumerate() {
                    let baseline = P::new(pos.x, pos.y - k as f32 * line_gap(size));
                    let mut x = match anchor {
                        Anchor::West => pos.x,
                        Anchor::Center => pos.x - widths[k] / 2.0,
                        Anchor::East => pos.x - widths[k],
                    };
                    for run in line_runs {
                        let ink = match self.ink(Some(run), color, line) {
                            Some(ink) => ink,
                            None => continue,
                        };
                        // A run often opens or closes with the space that joins
                        // it to the word beside it — `an [equilateral]{color=warm} on`
                        // is three runs, and the space belongs to neither word.
                        // It is spent in the coordinate instead: SVG drops a
                        // text node's edge whitespace (whether it does depends
                        // on `xml:space`, which a rasteriser may ignore), and a
                        // run that *keeps* the space has to stretch its letters
                        // over it to stay the measured width, which is what puts
                        // the next colour inside the last letter. So the run is
                        // its ink, the space is a gap, and the width the layout
                        // added up is the one the two of them occupy.
                        let words = run.text.trim();
                        let lead = face.width(
                            font,
                            run.cut,
                            &run.text[..run.text.len() - run.text.trim_start().len()],
                            size,
                        );
                        if !words.is_empty() {
                            // A run starts on a whole pixel. Glyph origins are
                            // rounded to the pixel grid by whoever draws the
                            // text, and a run that starts at 513.76 rounds every
                            // one of its twenty letters up: it comes out eight
                            // pixels wider than it was measured, and the next
                            // colour starts inside it. On the grid, the error
                            // stays under half a pixel, which is what makes a
                            // run's measured width mean anything.
                            self.push(Item::Text {
                                pos: P::new((x + lead).round(), baseline.y),
                                anchor: Anchor::West,
                                text: words.to_string(),
                                size,
                                color: ink,
                                face,
                                cut: run.cut,
                                rotate: rotate + turn,
                                text_length: Some(
                                    face.width(font, run.cut, words, size),
                                ),
                            });
                        }
                        x += face.width(font, run.cut, &run.text, size);
                    }
                }
            }
            Stmt::Math {
                at, latex, keys, ..
            } => {
                let line = stmt.line();
                let pos = self.point(at, xf, line);
                let mut keys = self.keys(keys.clone());
                self.no_opacity(&mut keys, "`math`");
                self.no_zigzag(&mut keys, "`math`");
                self.no_shadow(&mut keys, "`math`");
                self.no_fading(&mut keys, "`math`");
                let (anchor, mut valign) = keys.anchor(&mut self.diags);
                if let Some(old) = keys.valign(&mut self.diags) {
                    valign = old;
                }
                let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
                let color = keys
                    .color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
                let inline = keys.flag("inline", &mut self.diags);
                let display = keys.flag("display", &mut self.diags);
                // Same patch as `text`: a formula set over a grid needs its own
                // ground, and the box the engine already measured is that ground.
                let bg = keys.color("bg", &mut self.diags).flatten();
                let inset = if bg.is_some() {
                    keys.num("inset", &mut self.diags).unwrap_or(2.0)
                } else {
                    2.0
                };
                let style = if inline && display {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`inline` 与 `display` 只能写一个".into(),
                    });
                    MathStyle::Inline
                } else if inline {
                    MathStyle::Inline
                } else {
                    MathStyle::Display
                };
                let paint = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.no_ends(&paint, line, "`math`");
                match math::typeset(latex, size, color, style) {
                    Ok(set) => {
                        // The anchor names a point of the measured box: the
                        // baseline is where the formula is set, so `north` has
                        // to lift it by the ascent the engine reported.
                        let pos = P::new(
                            pos.x,
                            pos.y + valign.shift_math(
                                set.metrics.ascent,
                                set.metrics.descent,
                                half_ex(Face::Ui, font, size),
                            ),
                        );
                        if let Some(bg) = bg {
                            self.backdrop(
                                pos,
                                Patch {
                                    w: set.metrics.width,
                                    up: set.metrics.ascent,
                                    down: set.metrics.descent,
                                    anchor,
                                    inset,
                                    color: bg,
                                    turn: 0.0,
                                },
                                line,
                            );
                        }
                        self.push(Item::Math {
                            pos,
                            anchor,
                            latex: latex.clone(),
                            size,
                            color,
                            style,
                            metrics: set.metrics,
                            parts: set.parts,
                        });
                    }
                    Err(err) => self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!("公式排版失败：{err}"),
                    }),
                }
            }
            Stmt::Row {
                at, pieces, keys, ..
            } => {
                let line = stmt.line();
                let start = self.point(at, xf, line);
                let mut keys = self.keys(keys.clone());
                self.no_opacity(&mut keys, "`row`");
                self.no_zigzag(&mut keys, "`row`");
                self.no_shadow(&mut keys, "`row`");
                self.no_fading(&mut keys, "`row`");
                // One size, one colour and one gap for the whole line: that is
                // what a row is, next to a handful of `text` and `math` that
                // happen to stand in a line.
                let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
                let face = keys.face(&mut self.diags);
                let color = keys
                    .color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
                let gap = keys.num("gap", &mut self.diags).unwrap_or(6.0);
                let style = self.resolve_style(&mut keys);
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`row`");
                // Every piece is laid from the left edge of the one before it,
                // on one baseline: the row is a line of prose, and a formula in
                // the middle of it sits on that prose's baseline, not on its
                // own centre.
                let mut x = start.x;
                for (k, piece) in pieces.iter().enumerate() {
                    let last_piece = k + 1 == pieces.len();
                    match piece {
                        parse::RowPiece::Text(text) => {
                            let lines = match runs::parse(text) {
                                Ok(lines) => lines,
                                Err(bad) => {
                                    self.diags.push(Diag {
                                        line,
                                        col: 1,
                                        msg: bad.msg,
                                    });
                                    return;
                                }
                            };
                            if lines.len() != 1 {
                                self.diags.push(Diag {
                                    line,
                                    col: 1,
                                    msg: "`row` 的一段只有一行：要换行就写两条 `row`"
                                        .to_string(),
                                });
                                return;
                            }
                            let runs = &lines[0];
                            for (i, run) in runs.iter().enumerate() {
                                let ink = match self.ink(Some(run), color, line) {
                                    Some(ink) => ink,
                                    None => continue,
                                };
                                // The same two rules as a `text`: the run is its
                                // ink without its edge spaces, and it starts on a
                                // whole pixel so the width it was measured at is
                                // the width the next piece starts from.
                                let words = run.text.trim();
                                let lead = face.width(
                                    font,
                                    run.cut,
                                    &run.text
                                        [..run.text.len() - run.text.trim_start().len()],
                                    size,
                                );
                                if !words.is_empty() {
                                    let more = !last_piece || i + 1 < runs.len();
                                    self.push(Item::Text {
                                        pos: P::new((x + lead).round(), start.y),
                                        anchor: Anchor::West,
                                        text: words.to_string(),
                                        size,
                                        color: ink,
                                        face,
                                        cut: run.cut,
                                        rotate: 0.0,
                                        text_length: if more {
                                            Some(face.width(font, run.cut, words, size))
                                        } else {
                                            None
                                        },
                                    });
                                }
                                x += face.width(font, run.cut, &run.text, size);
                            }
                        }
                        parse::RowPiece::Math(latex) => {
                            match math::typeset(latex, size, color, MathStyle::Inline) {
                                Ok(set) => {
                                    self.push(Item::Math {
                                        pos: P::new(x.round(), start.y),
                                        anchor: Anchor::West,
                                        latex: latex.clone(),
                                        size,
                                        color,
                                        style: MathStyle::Inline,
                                        metrics: set.metrics,
                                        parts: set.parts,
                                    });
                                    x += set.metrics.width;
                                }
                                Err(err) => {
                                    self.diags.push(Diag {
                                        line,
                                        col: 1,
                                        msg: format!("公式排版失败：{err}"),
                                    });
                                    return;
                                }
                            }
                        }
                    }
                    if !last_piece {
                        x += gap;
                    }
                }
            }
            Stmt::Tree {
                at, newick, keys, ..
            } => {
                let line = stmt.line();
                let mut keys = self.keys(keys.clone());
                let style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.no_ends(&style, line, "`tree`");
                let size = keys.num("size", &mut self.diags).unwrap_or(12.0);
                let color = keys
                    .color("color", &mut self.diags)
                    .flatten()
                    .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
                let support = keys.num("support", &mut self.diags).unwrap_or(0.0);
                let gap = keys.num("gap", &mut self.diags).unwrap_or(40.0);
                let depth = keys.num("depth", &mut self.diags);
                let mode = keys.mode(&mut self.diags);
                self.report_leftovers(&keys);
                let Some(depth) = depth else {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`tree` 要一个 `depth=`：根到最深那片叶的横向距离"
                            .to_string(),
                    });
                    return;
                };
                let root = match crate::newick::parse(newick) {
                    Ok(root) => root,
                    Err(msg) => {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!("这棵树没能读进来：{msg}"),
                        });
                        return;
                    }
                };
                let options = crate::tree::Options {
                    gap,
                    depth,
                    mode,
                    label: size,
                    label_color: color,
                    support,
                    branch: style,
                };
                // The layout works around the root at the origin; `place` puts
                // that origin where the statement said, and carries the group's
                // rotation and scale along with it.
                let origin = self.point(at, xf, line);
                let place = Xf {
                    tx: origin.x,
                    ty: origin.y,
                    cos: xf.cos,
                    sin: xf.sin,
                    s: xf.s,
                };
                for item in crate::tree::draw(&root, &options) {
                    self.push(mapped(item, place));
                }
            }
            // Nothing to draw: a crossing is a place, and the collect pass has
            // already put it in the table. This is where it may speak, with a
            // line to blame, which the collect pass has not got.
            Stmt::Meet {
                a, b, take, line, ..
            } => {
                let _ = self.meet_at(a, b, *take, At::writing(xf, *line));
            }
            Stmt::Paths { body, keys, .. } => {
                let line = stmt.line();
                let mut keys = self.keys(keys.clone());
                if keys.take("name").is_some() {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`paths` 还没有 `name=`：一条名字是一条走法，`(名字, t)` 要在几条\
                              子路径上算弧长，这一轮没做"
                            .into(),
                    });
                }
                let mut style = self.resolve_ink(&mut keys, Ink::Stroke);
                self.report_leftovers(&keys);
                // Two keys that would each have to say what they mean across a
                // jump: the teeth would run along it, and an end would be the
                // end of one subpath out of several. Both are dropped, so what
                // is drawn after the sentence is the path without them.
                if style.zigzag {
                    style.zigzag = false;
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`paths` 没有 `zigzag`：锯齿沿一条路径撒，子路径之间那一跳也会\
                              长出一排齿。要锯齿就分开写几句"
                            .into(),
                    });
                }
                if !matches!(style.arrow, Arrow::No) {
                    style.arrow = Arrow::No;
                    style.heads = Heads::NONE;
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`paths` 没有 `arrow=`：一条路径的端点只有一个，几段子路径各有各的\
                              起头与收尾"
                            .into(),
                    });
                }
                let mut subpaths = Vec::new();
                let mut refused = false;
                let saved = self.held.take();
                for inner in body {
                    if !draws_one_path(inner) {
                        refused = true;
                        self.diags.push(Diag {
                            line: inner.line(),
                            col: 1,
                            msg: "`paths` 里只放画一条路径的形状：`line`、`curve`、`spline`、\
                                  `bend`、`parabola`、`brace`、`arc`、`rect`、`circle`、\
                                  `ellipse`；文字、点、网格、树、组都不行"
                                .into(),
                        });
                        continue;
                    }
                    self.held = Some(Vec::new());
                    self.emit(inner, xf, font);
                    let got = self.held.take().unwrap_or_default();
                    for item in &got {
                        // A statement that resolves to no geometry — a line with
                        // one point — is simply not there, like it is when it is
                        // written on its own.
                        if let Some(more) = subpaths_of(item) {
                            subpaths.extend(more);
                        }
                    }
                }
                self.held = saved;
                if subpaths.is_empty() {
                    // One sentence per mistake: a body of refused statements has
                    // already said what was wrong with it.
                    if !refused {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: "`paths` 里没有一条画得出来的路径：写下的坐标全落在一处，\
                                  或者没有一句形状"
                                .into(),
                        });
                    }
                    return;
                }
                let item = Item::Path { subpaths, style };
                // Several subpaths have no single end to hand on, and a closed
                // one has none either: the chain of `turn` stops here.
                self.carry = None;
                self.push(item);
            }
            Stmt::Group { .. }
            | Stmt::Point { .. }
            | Stmt::Style { .. }
            | Stmt::Layer { .. }
            // `spacing` was read while parsing, where the coordinates that obey
            // it are written; nothing is left for the drawing.
            | Stmt::Spacing { .. }
            // `bbox`, `trim` and `clip` change the frame or the window, neither
            // of which is an item of its own: `bbox` and `trim` were read in
            // `emit`, and a `clip` folds the items after it once the last
            // statement is in.
            | Stmt::Bbox { .. }
            | Stmt::Trim { .. }
            | Stmt::Clip { .. } => {}
        }
    }

    /// Moves to the next layer, cutting the drawing where the last one ended.
    ///
    /// Numbers go up by one and start at nought: the file reads back to front,
    /// because that is the order the marks are stacked in, and a layer that
    /// skipped a number would leave a slice of the stack nobody named.
    fn switch_layer(&mut self, n: u32, line: u32) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`layer` 只能在顶层用：group 里的图元跟着外面那一层走".to_string(),
            });
            return;
        }
        if n == self.layer {
            return;
        }
        if !self.clips.is_empty() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg:
                    "`clip` 之后不能再写 `layer`：裁切罩的是整幅画剩下的部分，图层会把它\
                      切成几摞"
                        .to_string(),
            });
            return;
        }
        if n == self.layer + 1 {
            // A layer with nothing in it is a depth the caller passes and
            // nothing is drawn at: the depth list and the file's layers would
            // stop lining up.
            if self.items.len() == self.layer_start {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "第 {} 层没有任何图元，`layer` 要从 0 起一层一层写",
                        self.layer
                    ),
                });
                return;
            }
            self.splits.push(self.items.len());
            self.layer = n;
            self.layer_start = self.items.len();
            return;
        }
        self.diags.push(Diag {
            line,
            col: 1,
            msg: format!(
                "层号要一个一个加：当前是第 {} 层，不能跳到第 {n} 层",
                self.layer
            ),
        });
    }

    /// `bbox (0, 0) (120, 80);`: the frame the author wrote down.
    ///
    /// PGF stops counting *after* the path that says so: the flag is cleared at
    /// the end of `\pgfusepath` (`basiclayer/pgfcorepathusage.code.tex:78`) and
    /// the size update above it has already run (`:116`), so the box is this
    /// path plus everything drawn before it, and every later statement is drawn
    /// but not measured. That is why a second `bbox` cannot move the frame: at
    /// that point nothing is counted any more, and the way to move it is
    /// `\pgfresetboundingbox`, which this language does not have.
    fn set_frame(&mut self, a: &Coord, b: &Coord, xf: Xf, line: u32, font: &Font) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`bbox` 只能在顶层用：PGF 里它只管到本组的末尾，这里不裁这一层"
                    .to_string(),
            });
            return;
        }
        if self.frame.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "图的框已经由上面那条 `bbox` 定了：PGF 在第一句之后就停止计数，\
                      第二句改不动它"
                    .to_string(),
            });
            return;
        }
        let p = self.point(a, xf, line);
        let q = self.point(b, xf, line);
        let mut frame = Bounds::point(p);
        frame.include(q);
        // What was drawn before this statement is already in the picture, and
        // PGF does not shrink a box that earlier paths made bigger.
        if let Some(ink) = bounds_of(&self.items, font) {
            frame.include(ink.min);
            frame.include(ink.max);
        }
        self.frame = Some(frame);
    }

    /// `trim left=0 right=120;`: where the frame stops, side by side.
    ///
    /// The two sides are independent, and a later statement overrides an
    /// earlier one on the side it writes. Nothing is drawn and no item changes:
    /// what is left of the cut is still painted, and the page's own edge is
    /// what hides it — the same division TikZ makes when TeX clips the box.
    fn cut_frame(&mut self, left: Option<f32>, right: Option<f32>, line: u32) {
        if self.depth > 1 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`trim` 只能在顶层用：它说的是整张图的纸".to_string(),
            });
            return;
        }
        if let Some(l) = left {
            self.trim.left = Some(l);
        }
        if let Some(r) = right {
            self.trim.right = Some(r);
        }
        self.trim.line = line;
    }

    /// The frame the figure ends up with: the one a `bbox` wrote down, or else
    /// the ink; then cut where `trim` says.
    ///
    /// Written once, here, rather than in each consumer: the SVG `viewBox`, the
    /// PNG's page and `Figure::size()` all read the same rectangle, which is
    /// the whole reason the frame lives on the figure and not on the drawing.
    fn frame_bounds(&mut self, font: &Font) -> Bounds {
        let mut b = match self.frame {
            Some(frame) => frame,
            None => {
                bounds_of(&self.items, font).unwrap_or(Bounds::point(P::new(0.0, 0.0)))
            }
        };
        if let Some(l) = self.trim.left {
            b.min.x = b.min.x.max(l);
        }
        if let Some(r) = self.trim.right {
            b.max.x = b.max.x.min(r);
        }
        if b.min.x > b.max.x {
            self.diags.push(Diag {
                line: self.trim.line,
                col: 1,
                msg: format!(
                    "`trim` 把整张图裁没了：左沿停在 {}，右沿停在 {}，后者落在前者左边",
                    b.min.x, b.max.x
                ),
            });
            b.max.x = b.min.x;
        }
        b
    }

    /// Resolves one coordinate. `line` is the statement it came from: a missing
    /// name is reported there, not at a made-up position.
    /// TikZ trims every path that names a node to that node's border, so
    /// `line (a) (b)` joins two shapes rather than their middles.
    ///
    /// Only the two ends are trimmed: a shape in the middle of a path would need
    /// both directions satisfied (TikZ bisects them), and no figure has asked
    /// for that yet. An anchored coordinate — `(a.west)` — is a point the author
    /// chose, so it is left where it was put.
    /// A `line` carrying `wave=`: PGF's snake.
    ///
    /// Only an open, two-point `line` is a chord to walk. A polyline would need
    /// the decoration to follow its own arc length, and a closed one has no ends
    /// for the head to aim at — both say so instead of drawing something close.
    fn waved(
        &mut self,
        pts: Vec<P>,
        amp: f32,
        len: f32,
        closed: bool,
        corner: &Corners,
        line: u32,
    ) -> Vec<P> {
        let gripe = if closed {
            Some("闭合的 `line` 收不了口：`wave=` 要一条有头有尾的线".to_string())
        } else if pts.len() != 2 {
            Some(format!(
                "`wave=` 只画一段直线：这条 `line` 有 {} 个点，先拆成一条条两点的线",
                pts.len()
            ))
        } else if corner.asked() {
            Some(
                "`wave=` 与 `corner=` 不能同时写：蛇形线处处是弯，没有直边可磨"
                    .to_string(),
            )
        } else {
            None
        };
        if let Some(msg) = gripe {
            self.diags.push(Diag { line, col: 1, msg });
            return pts;
        }
        match geom::wave(pts[0], pts[1], amp, len) {
            Ok(waved) => waved,
            Err(geom::NoWave::NotAPositivePeriod) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`wave=` 要两个正数（振幅,波长），这里收到 `{amp},{len}`"
                    ),
                });
                pts
            }
        }
    }

    /// How wide each line of a block is, in pixels.
    fn line_widths(
        &self,
        lines: &[Vec<runs::Run>],
        face: Face,
        size: f32,
        font: &Font,
    ) -> Vec<f32> {
        lines
            .iter()
            .map(|line| {
                line.iter()
                    .map(|run| face.width(font, run.cut, &run.text, size))
                    .sum()
            })
            .collect()
    }

    /// The ink one run wears: its own `[…]{color=ink}`, or the statement's `color=`.
    fn ink(&mut self, run: Option<&runs::Run>, color: Rgba, line: u32) -> Option<Rgba> {
        match run.and_then(|r| r.ink.as_deref()) {
            None => Some(color),
            Some(name) => ink_named(name, line, &mut self.diags),
        }
    }

    /// One end of a path, moved to the border of the shape it names — if it
    /// names one.
    fn border_of(&self, c: &Coord, at: P, toward: P) -> P {
        match self.shape_named(c) {
            Some(shape) => shape.border(toward),
            None => at,
        }
    }

    /// The one path a `curve` draws: one cubic for four points, and a chain of
    /// cubics joined at their ends when more were written. Only the outer ends
    /// are pulled to a named shape's border; the joins stay where they were
    /// written. A chain is one `Item::Path`, so the writer joins the segments
    /// with the stroke's `join` instead of capping each one separately.
    fn curve_item(&self, written: &[Coord], pts: &[P], style: Style) -> Item {
        let mut pts = pts.to_vec();
        let last = pts.len() - 1;
        pts[0] = self.border_of(&written[0], pts[0], pts[1]);
        // The last point is index 3 of the last cubic: `n` cubics lay out as
        // start, then three points each, so the end sits at 3n.
        pts[last] = self.border_of(&written[last], pts[last], pts[last - 1]);
        if pts.len() == 4 {
            return Item::Curve {
                p0: pts[0],
                c1: pts[1],
                c2: pts[2],
                p3: pts[3],
                style,
            };
        }
        let segs = pts[1..]
            .chunks_exact(3)
            .map(|s| Seg::Curve {
                c1: s[0],
                c2: s[1],
                to: s[2],
            })
            .collect();
        Item::path(pts[0], segs, false, style)
    }

    /// The one path a `spline` draws: a cubic between each pair of points, its
    /// two ends pulled to the border of the shape they name.
    ///
    /// An end is pulled toward the point next to it, which is what a `line`'s
    /// ends do too, and the curve is then built through the pulled ends. The
    /// curve therefore leaves the shape along the ray it was cut on, and the
    /// next point stays where it was written: moving the control points of the
    /// untrimmed curve instead would either hook back into the shape or fold the
    /// last segment over itself.
    ///
    /// A closed spline has no ends to pull: the first point is a point of the
    /// curve like every other, and the ring is cut nowhere. Its last segment is
    /// the one that returns to the first point, so the item carries `n` cubics
    /// and `closed` — the `Z` the backends add behind them is the zero-length
    /// closing line, which only tells them the stroke has no ends.
    fn spline_item(
        &self,
        written: &[Coord],
        pts: &[P],
        closed: bool,
        style: Style,
    ) -> Item {
        let mut pts = pts.to_vec();
        if !closed {
            let last = pts.len() - 1;
            pts[0] = self.border_of(&written[0], pts[0], pts[1]);
            pts[last] = self.border_of(&written[last], pts[last], pts[last - 1]);
        }
        Item::path(pts[0], spline_segs(&pts, closed), closed, style)
    }

    /// Pulls each end of a path that names a shape to that shape's border.
    ///
    /// `toward` is the point the end is pulled along the ray to, so it has to be
    /// the *next thing on the path*, not the next written coordinate: a `|-` or
    /// `-|` step leaves at right angles, and pulling along the chord instead
    /// would put the end on the wrong side of the shape.
    fn trim_ends(&self, pts: &[P], written: &[Coord], steps: &[Leg]) -> Vec<P> {
        let mut out = pts.to_vec();
        if pts.len() < 2 {
            return out;
        }
        let last = pts.len() - 1;
        let head =
            corner_of(pts[0], pts[1], steps.first().copied().unwrap_or(Leg::Line));
        // The end is pulled from the last thing on the path, which is the corner
        // when the last step turns and the point before it when it does not.
        // `corner_of` would answer the end itself in the second case, and a ray
        // toward a point is no direction at all.
        let tail = match steps.last() {
            Some(leg @ (Leg::Across | Leg::Down)) => {
                corner_of(pts[last - 1], pts[last], *leg)
            }
            _ => pts[last - 1],
        };
        out[0] = self.border_of(&written[0], pts[0], head);
        out[last] = self.border_of(&written[last], pts[last], tail);
        out
    }

    /// The shape a coordinate names, if it names one rather than a point.
    ///
    /// Returned by value because one of the two answers — `ink` — is built from
    /// the compiler's own box rather than found in the table.
    fn shape_named(&self, c: &Coord) -> Option<Shape> {
        let Coord::Named(name) = c else {
            return None;
        };
        match self.place_of(name) {
            Some(Place::Shape(shape)) => Some(shape),
            _ => None,
        }
    }

    /// Why a coordinate names nothing.
    ///
    /// A word the picture keeps for itself is a different mistake from a name
    /// the file never wrote: `ink` is there all along, it just has no box yet
    /// when it is the first thing in the file.
    fn no_place(&self, name: &str) -> String {
        if name == INK {
            format!("`{INK}` 是到这一句为止的框：这一句上面还没有画出东西")
        } else {
            format!("没有叫 `{name}` 的点")
        }
    }

    fn point(&mut self, c: &Coord, xf: Xf, line: u32) -> P {
        match c {
            Coord::Abs(x, y) => xf.apply(P::new(*x, *y)),
            Coord::Polar { angle, radius } => xf.apply(polar(*angle, *radius)),
            Coord::Named(name) => match self.place_of(name) {
                Some(place) => place.at(),
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: self.no_place(name),
                    });
                    P::new(0.0, 0.0)
                }
            },
            Coord::Anchor { name, anchor } => self.anchor_at(name, anchor, line),
            Coord::OnPath { name, t } => match self.on_path(name, *t, line) {
                Some(hit) => hit.p,
                None => P::new(0.0, 0.0),
            },
            // The operators work where the author wrote the numbers, so the whole
            // chain is computed in the statement's own frame and then placed —
            // which is why `(o -| p)` inside a turned group turns with it.
            Coord::Derived { base, ops } => {
                let mut p = self.local_point(base, xf, line);
                for op in ops {
                    p = match op {
                        parse::Op::Across(c) => {
                            let o = self.local_point(c, xf, line);
                            P::new(o.x, p.y)
                        }
                        parse::Op::Down(c) => {
                            let o = self.local_point(c, xf, line);
                            P::new(p.x, o.y)
                        }
                        parse::Op::Offset(dx, dy) => P::new(p.x + dx, p.y + dy),
                        parse::Op::Along { step, turn, to } => {
                            let o = self.local_point(to, xf, line);
                            match along(p, o, *step, *turn) {
                                Some(q) => q,
                                None => {
                                    self.diags.push(Diag {
                                        line,
                                        col: 1,
                                        msg: "`!…!` 要一个方向，可是链的起点与那个点是同一个点"
                                            .to_string(),
                                    });
                                    p
                                }
                            }
                        }
                        parse::Op::Foot { through, onto } => {
                            let a = self.local_point(through, xf, line);
                            let c = self.local_point(onto, xf, line);
                            match foot(p, a, c) {
                                Some(q) => q,
                                None => {
                                    self.diags.push(Diag {
                                        line,
                                        col: 1,
                                        msg: "投影片要一条线，可是它的两端是同一个点——\
                                              没有方向可投"
                                            .to_string(),
                                    });
                                    p
                                }
                            }
                        }
                    };
                }
                xf.apply(p)
            }
            Coord::Aside { .. } => xf.apply(self.local_point(c, xf, line)),
            Coord::Shift { .. } => xf.apply(self.local_point(c, xf, line)),
            Coord::Rel { .. } => self.rel_here(line),
            Coord::Turn { .. } => self.turn_here(line),
        }
    }

    /// A `spline`'s points, with the two mistakes only a spline can make said
    /// out loud: a first point that is a step, and the same point twice.
    ///
    /// Two equal neighbours are refused because there is no cubic between them
    /// to draw: the control points collapse onto the point itself, and the
    /// stretch the author asked for is gone. A near miss is left alone — it
    /// draws, small, and the figure is the author's.
    fn spline_points(
        &mut self,
        pts: &[Coord],
        xf: Xf,
        closed: bool,
        line: u32,
    ) -> Option<Vec<P>> {
        let first = match &pts[0] {
            Coord::Rel { .. } => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`spline` 的第一个点是一个地方：`++` 与 `+` 量的是前一个点，\
                          这一句里它前面还没有点"
                        .to_string(),
                });
                return None;
            }
            c => self.point(c, xf, line),
        };
        let mut out = vec![first];
        for c in &pts[1..] {
            let before = *out.last().expect("the first point");
            let p = self.follow(c, xf, before, line);
            if p.x == before.x && p.y == before.y {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`spline` 相邻两个点都在 ({}, {})：穿过同一个点两次，中间没有一段\
                         可画",
                        fmt_num(p.x),
                        fmt_num(p.y)
                    ),
                });
                return None;
            }
            out.push(p);
        }
        // The seam is a pair like any other once `close` is written: the last
        // point walks back to the first by one more cubic, and two points on one
        // spot leave nothing for it to pass through.
        if closed
            && let (Some(last), Some(first)) = (out.last(), out.first())
            && last.x == first.x
            && last.y == first.y
        {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`spline` 的首尾两点都在 ({}, {})：`close` 那一段没有东西可画，\
                     去掉一个点或去掉 `close`",
                    fmt_num(first.x),
                    fmt_num(first.y)
                ),
            });
            return None;
        }
        Some(out)
    }

    /// A `++` or `+` where no path runs. It names a step, and a step needs the
    /// point written before it, so outside `line`, `curve` and `bend` there is
    /// nothing for it to be measured from.
    fn rel_here(&mut self, line: u32) -> P {
        self.diags.push(Diag {
            line,
            col: 1,
            msg: "`++` 与 `+` 量的是前一个点，这里没有：它们只写在 `line`、`curve`、\
                  `bend` 的坐标位置"
                .to_string(),
        });
        P::new(0.0, 0.0)
    }

    /// A `turn` where no segment has been walked. It needs either the end of
    /// the statement before, or two points written before it, and only a `line`
    /// and a `curve` have either.
    fn turn_here(&mut self, line: u32) -> P {
        self.diags.push(Diag {
            line,
            col: 1,
            msg: "`turn` 顺着刚走过那一截的朝向转，这里没有那一截：它只写在 `line` 的\
                  坐标位置与 `curve` 的控制点上——写在 `line` 的第一个点时接上一条语句，\
                  之后要前面至少有两个点"
                .to_string(),
        });
        P::new(0.0, 0.0)
    }

    /// A coordinate, with `++` and `+` measured from the point before it.
    fn follow(&mut self, c: &Coord, xf: Xf, base: P, line: u32) -> P {
        match c {
            Coord::Rel { step, .. } => match self.silent_step(step, xf) {
                Some(off) => P::new(base.x + off.x, base.y + off.y),
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "相对坐标的步子写一对数或一个角度，如 `++(1, 0)`、`+(30: 60)`"
                            .to_string(),
                    });
                    base
                }
            },
            _ => self.point(c, xf, line),
        }
    }

    /// A `line`'s points in order, with the same rule as `silent_run`: the
    /// second half says whether the previous end was prepended.
    fn run(&mut self, pts: &[Coord], xf: Xf, line: u32) -> (Vec<P>, bool) {
        let opening =
            matches!(pts.first(), Some(Coord::Turn { .. })) && self.carry.is_some();
        let mut out = Vec::with_capacity(pts.len() + usize::from(opening));
        if let Some(carry) = self.carry.filter(|_| opening) {
            out.push(carry.end);
        }
        let mut base: Option<P> = None;
        let mut first = true;
        for c in pts {
            let p = match c {
                // The first coordinate of a statement is where a `turn` meets
                // the statement before it; after that, it reads the two points
                // written in this `line`.
                Coord::Turn { step } if first => {
                    match turned_from(step, xf, self.carry) {
                        Ok(p) => p,
                        Err(miss) => {
                            self.diags.push(Diag {
                                line,
                                col: 1,
                                msg: miss.text(),
                            });
                            out.last().copied().unwrap_or(P::new(0.0, 0.0))
                        }
                    }
                }
                // `turn` reads the two points before it, not one, so it is
                // settled here rather than in `follow`.
                Coord::Turn { step } => match turned_at(step, xf, &out) {
                    Ok(p) => p,
                    Err(miss) => {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: miss.text(),
                        });
                        out.last().copied().unwrap_or(P::new(0.0, 0.0))
                    }
                },
                _ => match base {
                    Some(b) => self.follow(c, xf, b, line),
                    None if matches!(c, Coord::Rel { .. }) => self.rel_here(line),
                    None => self.point(c, xf, line),
                },
            };
            out.push(p);
            if advances(c) {
                base = Some(p);
            }
            first = false;
        }
        (out, opening)
    }

    /// A `curve`'s points, with the same rule as `silent_curve`.
    fn curve_points(&mut self, pts: &[Coord], xf: Xf, line: u32) -> Vec<P> {
        let p0 = match &pts[0] {
            Coord::Rel { .. } => self.rel_here(line),
            Coord::Turn { .. } => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`curve` 的第一个点是一个地方：`turn` 只写在控制点上，\
                          它读的是接上来的那一截"
                        .to_string(),
                });
                P::new(0.0, 0.0)
            }
            c => self.point(c, xf, line),
        };
        let mut out = vec![p0];
        let mut from = p0;
        for seg in pts[1..].chunks_exact(3) {
            let dir = turn_dir(&out, self.carry);
            let p3 = self.cubic_here(&seg[2], xf, from, from, dir, line);
            let c1 = self.cubic_here(&seg[0], xf, from, from, dir, line);
            let c2 = self.cubic_here(&seg[1], xf, from, p3, dir, line);
            out.extend([c1, c2, p3]);
            from = p3;
        }
        out
    }

    /// One coordinate of a cubic, saying what went wrong with a `turn` that has
    /// nothing to turn against. `start` and `base` as in [`Compiler::cubic_point`].
    fn cubic_here(
        &mut self,
        c: &Coord,
        xf: Xf,
        start: P,
        base: P,
        dir: Option<(f32, f32)>,
        line: u32,
    ) -> P {
        let Coord::Turn { step } = c else {
            return self.follow(c, xf, base, line);
        };
        let turned =
            dir.map_or(Err(TurnMiss::NoEnd), |d| turned_along(step, xf, d, start));
        match turned {
            Ok(p) => p,
            Err(miss) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: miss.text(),
                });
                base
            }
        }
    }

    /// One operator's right-hand side, in the frame the operators work in, with
    /// the missing-name errors reported at the statement.
    /// A step read in the statement's own frame, for `shift=`.
    fn local_step(&mut self, c: &Coord, line: u32) -> P {
        match c {
            Coord::Abs(x, y) => P::new(*x, *y),
            Coord::Polar { angle, radius } => polar(*angle, *radius),
            Coord::Shift { by, at } => {
                let a = self.local_step(at, line);
                let b = self.local_step(by, line);
                P::new(a.x + b.x, a.y + b.y)
            }
            _ => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`shift=` 要一对数或极坐标：位移不从名字那里量".to_string(),
                });
                P::new(0.0, 0.0)
            }
        }
    }

    fn local_point(&mut self, c: &Coord, xf: Xf, line: u32) -> P {
        match c {
            Coord::Abs(x, y) => P::new(*x, *y),
            Coord::Polar { angle, radius } => polar(*angle, *radius),
            Coord::Named(name) => match self.place_of(name) {
                Some(place) => xf.unapply(place.at()),
                None => {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: self.no_place(name),
                    });
                    P::new(0.0, 0.0)
                }
            },
            Coord::Anchor { name, anchor } => {
                let p = self.anchor_at(name, anchor, line);
                xf.unapply(p)
            }
            Coord::OnPath { name, t } => match self.on_path(name, *t, line) {
                Some(hit) => xf.unapply(hit.p),
                None => P::new(0.0, 0.0),
            },
            Coord::Rel { .. } => self.rel_here(line),
            Coord::Turn { .. } => self.turn_here(line),
            Coord::Shift { by, at } => {
                let p = self.local_point(at, xf, line);
                let off = self.local_step(by, line);
                P::new(p.x + off.x, p.y + off.y)
            }
            Coord::Derived { .. } => xf.unapply(self.point(c, xf, line)),
            Coord::Aside {
                base,
                anchor,
                dir,
                dist,
            } => {
                let start = match anchor {
                    // `anchor_at` says what is wrong with a written anchor — no
                    // such name, a bare point, a word that is not one — so the
                    // phrase does not repeat that sentence in its own words.
                    Some(word) => Some(xf.unapply(self.anchor_at(base, word, line))),
                    None => self.aside_edge(base, None, *dir, xf).map(|e| xf.unapply(e)),
                };
                match start {
                    Some(p) => {
                        let (dx, dy) = dist.axes(*dir);
                        P::new(p.x + f32::from(dir.0) * dx, p.y + f32::from(dir.1) * dy)
                    }
                    None => {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: format!(
                                "没有叫 `{base}` 的东西，`({base} …)` 不知道从哪儿起步"
                            ),
                        });
                        P::new(0.0, 0.0)
                    }
                }
            }
        }
    }

    /// One of a shape's nine anchors, or an angle, in world space, or a
    /// diagnostic saying what went wrong: no such name, a name that is a bare
    /// point, a name that is a path, an anchor word that does not exist.
    fn anchor_at(&mut self, name: &str, anchor: &str, line: u32) -> P {
        let failed = |msg: String| Diag { line, col: 1, msg };
        match self.place_of(name) {
            // A path has a `t` and no border, so `(l.30)` is a different mistake
            // from `(nope.30)` and says which one it is.
            None if self.paths.contains_key(name) => {
                self.diags.push(failed(format!(
                    "`{name}` 是一条路径，只有 `({name}, t)`；方位是形状的事"
                )));
                P::new(0.0, 0.0)
            }
            None => {
                let msg = self.no_place(name);
                self.diags.push(failed(msg));
                P::new(0.0, 0.0)
            }
            Some(Place::Point(_)) => {
                self.diags
                    .push(failed(format!("`{name}` 是一个点，没有方位")));
                P::new(0.0, 0.0)
            }
            Some(Place::Shape(s)) => match s.anchor(anchor) {
                Some(p) => p,
                None => {
                    let hint = nearest(anchor, &ANCHORS)
                        .map(|n| format!("，是不是 `{n}`"))
                        .unwrap_or_default();
                    self.diags.push(failed(format!(
                        "`{name}` 没有叫 `{anchor}` 的方位{hint}；方位有 {}",
                        ANCHORS.join(" ")
                    )));
                    P::new(0.0, 0.0)
                }
            },
        }
    }

    /// The point and unit direction at `t` of the named path. Reports a path that
    /// is not there, a `t` outside `0..=1`, and a path with no length to walk:
    /// a zero-length `line` has two ends but no fraction of the way between them.
    fn on_path(&mut self, name: &str, t: f32, line: u32) -> Option<geom::Hit> {
        let Some(path) = self.paths.get(name).cloned() else {
            // A named shape lives in the other table: it has anchors, not a
            // length to walk, so `(frame, 0.5)` is a different mistake from a
            // name that was never written.
            let msg = match self.place_of(name) {
                Some(Place::Shape(_)) => {
                    format!("`{name}` 是一个形状，只有方位，没有端点与参数")
                }
                _ => format!("没有叫 `{name}` 的路径"),
            };
            self.diags.push(Diag { line, col: 1, msg });
            return None;
        };
        if !(0.0..=1.0).contains(&t) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("路径参数要在 0 与 1 之间：`({name}, {t})`"),
            });
            return None;
        }
        let hit = geom::at(&path, t);
        if hit.is_none() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("路径 `{name}` 没有长度，量不到 `t`"),
            });
        }
        hit
    }

    /// Where a statement that may sit on a path puts its point, and the direction
    /// there when it does sit on one.
    fn place(&mut self, c: &Coord, xf: Xf, line: u32) -> (P, Option<(f32, f32)>) {
        match c {
            Coord::OnPath { name, t } => match self.on_path(name, *t, line) {
                Some(hit) => (hit.p, Some(hit.tangent)),
                None => (P::new(0.0, 0.0), None),
            },
            _ => (self.point(c, xf, line), None),
        }
    }

    fn resolve_style(&mut self, keys: &mut Keys) -> Style {
        let mut style = Style::default();
        apply_style_keys(&mut style, keys, &mut self.diags);
        style
    }

    /// The style of a statement that draws something, with the default ink of
    /// its kind filled in when the statement wrote none of its own.
    ///
    /// `docs/HELIXLANG.md` §2.3, 默认墨: a `line` or a `rect` with no ink key is
    /// still a line or a box, and draws in the body ink — TikZ's `\draw`, whose
    /// verb carries the 0.4pt black. `fill=` alone stays a fill with no
    /// outline, which is `\fill`.
    fn resolve_ink(&mut self, keys: &mut Keys, kind: Ink) -> Style {
        // The default goes in first, then the keys: `opacity=` fades whatever
        // colour is already there, so a default added afterwards would come out
        // at full strength. With `wrote_ink` false there is no `stroke=` /
        // `fill=` / `style=` / words in the list, so the two cannot collide.
        let mut style = Style::default();
        if !keys.wrote_ink {
            kind.apply(&mut style);
        }
        apply_style_keys(&mut style, keys, &mut self.diags);
        style
    }

    /// Builds a key list, splicing the referenced styles in at the end so this
    /// statement's own keys win: `take` always finds the first match.
    fn keys(&mut self, items: Vec<Key>) -> Keys {
        if self.held.is_some() && !items.is_empty() {
            let first = &items[0];
            self.diags.push(Diag {
                line: first.line,
                col: first.col,
                msg: "`paths` 里的一句只写形状与坐标：样式写在 `paths` 上，它管整条路径"
                    .into(),
            });
            return Keys::new(Vec::new());
        }
        let mut keys = Keys::new(items);
        self.expand_style(&mut keys, 0);
        keys
    }

    fn expand_style(&mut self, keys: &mut Keys, depth: usize) {
        let Some(k) = keys.take("style") else {
            return;
        };
        let Some(Value::Ident(name)) = k.value else {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`style=` 后面要一个样式的名字".to_string(),
            });
            return;
        };
        if depth > 8 {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("样式 `{name}` 引用了自己"),
            });
            return;
        }
        match self.lookup_style(&name).cloned() {
            Some(def) => {
                let mut inner = Keys::new(def);
                self.expand_style(&mut inner, depth + 1);
                keys.items.extend(inner.items);
            }
            None => self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("没有叫 `{name}` 的样式"),
            }),
        }
    }

    fn lookup_style(&self, name: &str) -> Option<&Vec<Key>> {
        self.styles.iter().rev().find_map(|scope| scope.get(name))
    }

    fn report_leftovers(&mut self, keys: &Keys) {
        for k in &keys.items {
            // Two different mistakes, two different sentences: a misspelling
            // wants the nearest name, while a real key that this statement does
            // not take wants to be told it is real. Without the split,
            // `line … color=border` answered "未知的键 `color`，是不是 `color`？"
            // -- the hint pointing at the word itself.
            let msg = if KEY_NAMES.contains(&k.name.as_str()) {
                format!("键 `{}` 不能用在这条语句上", k.name)
            } else {
                let hint = nearest(&k.name, &KEY_NAMES)
                    .map(|n| format!("，是不是 `{n}`？"))
                    .unwrap_or_default();
                format!("未知的键 `{}`{}", k.name, hint)
            };
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg,
            });
        }
    }

    /// Rejects `arrow` on a statement whose shape has no ends. The accepted
    /// shapes are open strokes: `line` (not closed), `curve`, `bend`, `arc`.
    /// This is checked after the style is resolved, so an `arrow` inherited
    /// through `style=` is caught too; `line` is this statement's own line even
    /// when the key itself came from the style.
    fn no_ends(&mut self, style: &Style, line: u32, subject: &str) {
        if !matches!(style.arrow, Arrow::No) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("{subject} 没有端点，画不了箭头"),
            });
        }
    }

    /// The turn an `arc` covers, signed: counter-clockwise when `to` is the
    /// larger angle, clockwise when it is the smaller — the reading PGF's
    /// `\pgfpatharc` states ("if #2 > #1 the arc is drawn counter-clockwise,
    /// otherwise it is clockwise", `pgfcorepathconstruct.code.tex:276`). So
    /// `350 → 10` is 340° the long way round, not 20° across zero.
    ///
    /// A full turn or more is reported rather than drawn: the SVG writer emits
    /// one `A`, and an `A` whose ends coincide is dropped whole by the browser
    /// (SVG 1.1 F.6.2) — a figure that compiles must not lose half of itself on
    /// the way out.
    ///
    /// The two overflows get one sentence each: `0 → 450` has nothing to do
    /// with a full circle, so the "use `circle`" line would be advice for a
    /// figure the author is not drawing.
    fn arc_span(&mut self, from: f32, to: f32, line: u32) -> Option<f32> {
        let delta = to - from;
        let msg = if delta.abs() == 360.0 {
            "整圈用 `circle`，或拆成两条 180° 的 `arc`"
        } else if delta.abs() > 360.0 {
            "一条 `arc` 只画不足一圈，拆成多条"
        } else {
            return Some(delta);
        };
        self.diags.push(Diag {
            line,
            col: 1,
            msg: msg.into(),
        });
        None
    }

    /// `phase=`: where the lattice is pinned along both axes.
    ///
    /// The default is PGF's: on this statement's own origin, so that the lines
    /// are the multiples of the step (`pgfcorepathconstruct.code.tex:1150-1156`).
    /// `corner` pins the first line to the near corner instead, which frames a
    /// data box whose corner is not a multiple of the step.
    fn grid_phase(&mut self, keys: &mut Keys) -> Phase {
        let Some(k) = keys.take("phase") else {
            return Phase::Origin;
        };
        match k.value {
            Some(Value::Ident(word)) => match word.as_str() {
                "origin" => Phase::Origin,
                "corner" => Phase::Corner,
                _ => {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`phase={word}` 不认识；有两个：`origin`（连上原点，与 TikZ 一样）\
                             与 `corner`（贴着两个角的最小值）"
                        ),
                    });
                    Phase::Origin
                }
            },
            _ => {
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`phase=` 要一个词：`origin` 或 `corner`".to_string(),
                });
                Phase::Origin
            }
        }
    }

    /// The first line of one axis and how many there are, or a diagnostic.
    ///
    /// A step that leaves fewer than two lines is not a lattice, and one that
    /// makes thousands is shot noise — both are said here instead of drawn.
    fn grid_steps(
        &mut self,
        lo: f32,
        hi: f32,
        step: f32,
        phase: Phase,
        axis: &str,
        line: u32,
    ) -> Option<(f32, i32)> {
        // PGF's first line: the integer part of `lo / step`, then one step up
        // if that landed below the corner — `\divide` truncates toward zero,
        // which for a negative quotient is already a rounding up
        // (`pgfcorepathconstruct.code.tex:1150-1156`). `phase=corner` simply
        // starts at the corner.
        let start = match phase {
            Phase::Origin => {
                let k = ((lo - GRID_TOL) / step).ceil() * step;
                // `ceil` of a small negative number is -0, and a stamp of `-0`
                // in the SVG is a different byte from `0`.
                if k == 0.0 { 0.0 } else { k }
            }
            Phase::Corner => lo,
        };
        let count = ((hi + GRID_TOL - start) / step).floor() + 1.0;
        if count < 2.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`grid` 的 `step=` 太大：{axis} 向从 {lo} 到 {hi} 只落得下 {} 条线，\
                     不成网格；把 `step=` 调小，或者让框多跨一格",
                    count.max(0.0)
                ),
            });
            return None;
        }
        if count > GRID_MAX as f32 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!(
                    "`grid` 太密：{axis} 向会有 {count} 条线，上限是 {GRID_MAX}；把 `step=` 调大"
                ),
            });
            return None;
        }
        Some((start, count as i32))
    }

    /// Rejects `opacity` where the statement already carries alpha in its
    /// colour: `text` and `math`. The key is real, so it would otherwise be
    /// resolved into a `Style` the statement never reads and silently vanish.
    fn no_opacity(&mut self, keys: &mut Keys, subject: &str) {
        if let Some(k) = keys.take("opacity") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "{subject} 没有 `opacity`：淡写用 `color=名字@0.4`，不出现就交空串"
                ),
            });
        }
    }

    /// Rejects `zigzag` on the statements that draw no stroke to walk: a run of
    /// text, a formula, a row of them. The key is real, so it would otherwise
    /// reach a `Style` whose only reader is the geometry and vanish there.
    fn no_zigzag(&mut self, keys: &mut Keys, subject: &str) {
        if let Some(k) = keys.take("zigzag") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("{subject} 没有路径，`zigzag` 换的是一条路径的走法"),
            });
        }
    }

    /// Rejects `shadow` where there is no shape to cast one.
    ///
    /// The key is real, so a `Style` would carry it away and the geometry would
    /// never ask: a run of text has no box of its own to grow, and a `point`
    /// marks a place rather than drawing a shape.
    fn no_shadow(&mut self, keys: &mut Keys, subject: &str) {
        if let Some(k) = keys.take("shadow") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "{subject} 没有可以投影的形状，`shadow` 是给它底下的那份副本的"
                ),
            });
        }
    }

    /// Rejects `fading` and `shading` where there is no shape to fit a ramp
    /// over.
    ///
    /// Same argument as [`Compiler::no_shadow`]: the keys are real, so a `Style`
    /// would carry them to an item that draws its ink some other way and the
    /// ramp would be dropped without a word.
    fn no_fading(&mut self, keys: &mut Keys, subject: &str) {
        for name in ["fading", "fadingangle"] {
            if let Some(k) = keys.take(name) {
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "{subject} 没有可以罩住的形状，`fading=` 铺在这句自己的边框上"
                    ),
                });
            }
        }
        if let Some(k) = keys.take("shading") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "{subject} 没有可以铺坡的面，`shading=` 铺在这句自己的填充上"
                ),
            });
        }
    }

    /// Names the keys a `point`'s ink cannot use, and returns whether it named
    /// any.
    ///
    /// [`Compiler::resolve_ink`] reads every style key it knows into the
    /// `Style`, and a dot's ink is one colour: a pen width, a dash pattern, a
    /// tile or a fill rule is read there and then drawn as nothing, which
    /// leaves the picture quietly different from what was written — the one
    /// thing this compiler never does (`AGENTS.md`, 不静默降级). A key that is
    /// still in the list afterwards is not one of those: it is either a name
    /// this compiler does not know or one this statement has no place for, and
    /// [`Compiler::report_leftovers`] already answers for both.
    ///
    /// `arrow` is left out for [`Compiler::no_ends`] to answer for in its own
    /// words. The return value is for the caller: when a key written as ink
    /// (`pattern=`) has just been named, the dot's missing colour is the same
    /// mistake twice.
    fn only_colour(&mut self, written: &[Key], left: &Keys, subject: &str) -> bool {
        const INK: [&str; 5] = ["fill", "stroke", "color", "opacity", "arrow"];
        let mut named = false;
        for k in written {
            if INK.contains(&k.name.as_str())
                || left.items.iter().any(|l| l.name == k.name)
            {
                continue;
            }
            named = true;
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("{subject} 只认一颗点的墨色：`{}` 落不到它上面", k.name),
            });
        }
        named
    }

    fn push(&mut self, item: Item) {
        // A `paths` block is building one item out of several statements, so
        // what they draw waits here: shortening, teeth and a shadow are the
        // path's own, applied once to the whole thing below.
        if let Some(held) = self.held.as_mut() {
            held.push(item);
            return;
        }
        let item = shortened(zigzagged(item));
        // A shadow is a second copy of the same path, under it, so it goes in
        // first: later items sit on top. Building it here rather than at the
        // statement is what makes it follow the path the statement ended up
        // with — a zigzagged path wears a zigzagged shadow, as it does in TikZ,
        // where the shadow is a preaction on the very same path.
        if let Some(copy) = shadow_copy(&item) {
            self.items.push(copy);
        }
        self.items.push(item);
    }

    /// The patch a run stands on, when it asked for one (`bg=`).
    ///
    /// This is `node[fill=white]` in TikZ, and it earns its keep in the first
    /// figure of the manual: every tick label and every coloured formula sits
    /// on a grid line, and a grid line through a digit reads as a smudge. The
    /// patch is axis-aligned, so a turned run cannot wear one — the patch would
    /// stay put while the run swung out from under it.
    fn backdrop(&mut self, pos: P, patch: Patch, line: u32) {
        let Patch {
            w,
            up,
            down,
            anchor,
            inset,
            color,
            turn,
        } = patch;
        if turn != 0.0 {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "`bg=` 只配不转的文字：底框跟不上 `rotate=` / `sloped`".into(),
            });
            return;
        }
        let (x0, x1) = anchor_span(pos.x, w, anchor);
        self.push(Item::Rect {
            min: P::new(x0 - inset, pos.y - down - inset),
            max: P::new(x1 + inset, pos.y + up + inset),
            radius: 0.0,
            style: Style {
                fill: Some(Paint::Solid(color)),
                ..Style::default()
            },
        });
    }

    // ---- boxes whose geometry comes from somewhere else (`docs/DESIGN.md`) ----

    /// Reports, unless this is the collect pass.
    ///
    /// The collect pass runs before the tables are complete, so a miss there is
    /// either next round's job or the writer's error to report — saying it twice
    /// would put the same sentence in the file twice.
    fn note(&mut self, at: At, msg: String) {
        if !at.quiet {
            self.diags.push(Diag {
                line: at.line,
                col: 1,
                msg,
            });
        }
    }

    /// The frame a `rect` needs to hold these words: `inset` on every side.
    fn node_box(&self, n: &Node) -> (f32, f32) {
        n.frame()
    }

    /// The node's words, each part centred in the half it sits in.
    ///
    /// A run is placed by its baseline, and "centred" means the middle of the
    /// ink, not the middle of the line: the two differ by half of what hangs
    /// above the baseline against what hangs below. A split node's halves are
    /// a quarter of the frame above and below the middle, which is where
    /// `Node::lines` takes the baseline from.
    fn push_node(&mut self, n: Node, center: P, turn: f32, font: &Font) {
        let quarter = if n.lower.is_some() {
            n.frame().1 / 4.0
        } else {
            0.0
        };
        let upper = P::new(center.x, center.y + quarter);
        self.push_part(n.upper, upper, turn, font);
        if let Some(lower) = n.lower {
            self.push_part(lower, P::new(center.x, center.y - quarter), turn, font);
        }
    }

    /// One part of a node's words, its ink centred on `center`.
    fn push_part(&mut self, part: Part, center: P, turn: f32, font: &Font) {
        let Part {
            body,
            cut,
            align,
            w,
            up,
            down,
            size,
            face,
            color,
        } = part;
        let pos = P::new(center.x, center.y + (down - up) / 2.0);
        match body {
            // One line keeps the one statement it always was: the same point,
            // the same anchor, the same bytes. `align=` still says which edge
            // meets the column — with no column written the box is that line's
            // own width, so the three edges are one point; with one written the
            // line sits against the named edge, as TikZ's `text width` plus
            // `align` does (and `justify` on one line is `left`,
            // `pgfmanual-en-tikz-shapes.tex:1057-1058`).
            NodeBody::Text { lines } if lines.len() == 1 => {
                let Some(line) = lines.into_iter().next() else {
                    return;
                };
                let (dx, anchor) = edge(align, w);
                // The sideways half of the offset turns with the shape; the
                // vertical half stays where `pos` put it, because the writer
                // turns the run about the middle of its own box, which already
                // carries the baseline up the page.
                let (sin, cos) = turn.to_radians().sin_cos();
                let pos = P::new(pos.x + dx * cos, pos.y + dx * sin);
                self.push(Item::Text {
                    pos,
                    anchor,
                    text: line.text,
                    size,
                    color,
                    face,
                    cut,
                    rotate: turn,
                    text_length: None,
                });
            }
            // A block: every line is a run of its own, set against the edge
            // `align=` names. The offsets are from the box's centre and they
            // turn with it, so a turned shape carries its lines round in one
            // piece rather than spinning each line where it stands.
            NodeBody::Text { lines } => {
                if lines.is_empty() {
                    return;
                }
                let (sin, cos) = turn.to_radians().sin_cos();
                // `up` is the reach above the *first* baseline, so the gaps are
                // already counted in it: the first line sits half the block's
                // extra height lower than a one-line label's baseline would.
                let gaps = (lines.len() - 1) as f32 * line_gap(size);
                let base = (down - up) / 2.0 + gaps;
                for (k, line) in lines.iter().enumerate() {
                    let (dx, anchor) = edge(align, w);
                    let dy = base - k as f32 * line_gap(size);
                    let pos = P::new(
                        center.x + dx * cos - dy * sin,
                        center.y + dx * sin + dy * cos,
                    );
                    // A justified line goes out word by word, so the stretch
                    // lands in the gaps the author wrote rather than between
                    // every pair of letters.
                    if align == Align::Justify && line.broken && stretches(&line.text) {
                        let set = Justified {
                            column: w,
                            size,
                            face,
                            cut,
                            color,
                        };
                        self.push_words(line, pos, turn, set, font);
                        continue;
                    }
                    self.push(Item::Text {
                        pos,
                        anchor,
                        text: line.text.clone(),
                        size,
                        color,
                        face,
                        cut,
                        rotate: turn,
                        text_length: None,
                    });
                }
            }
            NodeBody::Math { latex, style, set } => self.push(Item::Math {
                pos,
                anchor: Anchor::Center,
                latex,
                size,
                color,
                style,
                metrics: set.metrics,
                parts: set.parts,
            }),
        }
    }

    /// One justified line, set word by word to the column's width.
    ///
    /// TeX stretches the glue between words and nothing else: the letters keep
    /// the spacing their font gave them, which is why the line is written as a
    /// run per word instead of one run told to be wider (`textLength` would
    /// spread the extra over every pair of letters). The extra goes in equal
    /// shares, one per gap, as an unadorned interword glue does.
    fn push_words(
        &mut self,
        line: &LabelLine,
        start: P,
        turn: f32,
        set: Justified,
        font: &Font,
    ) {
        let Justified {
            column,
            size,
            face,
            cut,
            color,
        } = set;
        let words: Vec<&str> = line
            .text
            .split(' ')
            .filter(|word| !word.is_empty())
            .collect();
        let gaps = (words.len() - 1) as f32;
        let space = face.width(font, cut, " ", size);
        let natural: f32 = words
            .iter()
            .map(|word| face.width(font, cut, word, size))
            .sum::<f32>()
            + gaps * space;
        // The column is what the wrap fitted the line into, so the extra is the
        // width the line left unused. A line that already reaches the column —
        // or one the numbers say is wider — is set as it stands.
        let stretch = ((column - natural) / gaps).max(0.0);
        let (sin, cos) = turn.to_radians().sin_cos();
        let mut at = 0.0;
        for (k, word) in words.iter().enumerate() {
            let w = face.width(font, cut, word, size);
            let pos = P::new(start.x + at * cos, start.y + at * sin);
            self.push(Item::Text {
                pos,
                anchor: Anchor::West,
                text: (*word).to_string(),
                size,
                color,
                face,
                cut,
                rotate: turn,
                // The next word's place was worked out from this one's measured
                // advance, so the viewer is told how wide this word is meant to
                // be — the same claim a line of several inks makes. The last
                // word has nothing after it to land inside, and stays as it is.
                text_length: if k + 1 < words.len() { Some(w) } else { None },
            });
            at += w + space + stretch;
        }
    }

    /// TikZ's `label=` and `pin=`: words set against the border of this shape.
    ///
    /// The shape has already drawn its frame and its own words; what arrives
    /// here is one key per mark, in the order they were written. A `pin` is two
    /// items — the hairline from the border, then the words — so a shape with
    /// three `pin=` options draws three pins, as TikZ does.
    ///
    /// The words face away from the shape: the place is read on the border, and
    /// the text's own anchor is the side of its box turned toward it, so the box
    /// grows outward. That anchor is the whole point of the key — written as a
    /// separate `text` it would be the author's job to pick it, and picking it
    /// by hand is what `label=` exists to avoid.
    ///
    /// `turn` is the **picture's** angle, not the shape's: a label stands up
    /// inside its scope, so a shape that writes `rotate=` moves the place on the
    /// border and leaves the words where they are.
    fn push_marks(
        &mut self,
        marks: Vec<Key>,
        shape: &Shape,
        font: &Font,
        look: MarkLook,
        turn: f32,
    ) {
        for k in marks {
            let pin = k.name.starts_with("pin");
            let is_math = k.name.ends_with("math");
            let Mark {
                seat,
                words,
                opts: mark_keys,
            } = match mark_value(&k) {
                Ok(mark) => mark,
                Err(msg) => {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg,
                    });
                    continue;
                }
            };
            if words.contains("\\n") {
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`{}` 是一行：要两行就另写一条 `text`，锚用这个方位词",
                        k.name
                    ),
                });
                continue;
            }
            let mut opts = self.mark_opts(mark_keys, pin, &k);
            let mut look = look;
            if let Some(c) = opts.color {
                look.color = c;
            }
            let (on, dir) = match seat {
                Seat::Center => (shape.center, (0.0, 0.0)),
                Seat::Ray(deg) => {
                    // Where the ray leaves: in the shape's own frame, unless
                    // `absolute` reads it on the paper — a box turned 80° has a
                    // paper `east` that its own `east` no longer points at
                    // (`tikz.code.tex:778-785`).
                    let dir = if opts.absolute {
                        let (sin, cos) = deg.to_radians().sin_cos();
                        (cos, sin)
                    } else {
                        shape.dir_at(deg)
                    };
                    (shape.border_dir(dir), dir)
                }
                Seat::Word(word, deg) => {
                    let p = if opts.absolute {
                        let (sin, cos) = deg.to_radians().sin_cos();
                        shape.border_dir((cos, sin))
                    } else {
                        shape.anchor(word).unwrap_or(shape.center)
                    };
                    (p, toward(shape.center, p))
                }
            };
            // Which side of its own box the words turn to the shape is read off
            // the way the place actually came out, not off the angle as written:
            // a label on a turned box faces the point the paper shows, which is
            // how TikZ picks it too (`tikz.code.tex:803-816`).
            let away = match seat {
                Seat::Center => "center",
                _ => face_away(dir.1.atan2(dir.0).to_degrees()),
            };
            let gap = if pin {
                opts.gap.unwrap_or(look.pin_gap)
            } else {
                look.label_gap
            };
            let at = P::new(on.x + dir.0 * gap, on.y + dir.1 * gap);
            if pin {
                let (style, trim) = match opts.edge.take() {
                    Some(edge) => edge,
                    None => (
                        Style {
                            stroke: Some(text_dim()),
                            ..Style::default()
                        },
                        0.0,
                    ),
                };
                // `shorten=` on the edge bites the near end — the end that
                // stays on the border — so a tip written there stands clear of
                // the shape it points at.
                let from = P::new(on.x + dir.0 * trim, on.y + dir.1 * trim);
                let pts = match opts.snake {
                    Some(pre) => geom::snake(from, at, pre, SNAKE_SEG, SNAKE_AMP),
                    None => vec![from, at],
                };
                self.push(Item::Line {
                    pts,
                    closed: false,
                    style,
                });
            }
            let (anchor, valign) = match opts.anchor {
                Some(pair) => pair,
                None => match anchor_pair(away) {
                    Some(pair) => pair,
                    None => continue,
                },
            };
            let mut item = if is_math {
                match math::typeset(&words, look.size, look.color, MathStyle::Inline) {
                    Ok(set) => Item::Math {
                        pos: P::new(
                            at.x,
                            at.y + valign.shift_math(
                                set.metrics.ascent,
                                set.metrics.descent,
                                half_ex(look.face, font, look.size),
                            ),
                        ),
                        anchor,
                        latex: words,
                        size: look.size,
                        color: look.color,
                        style: MathStyle::Inline,
                        metrics: set.metrics,
                        parts: set.parts,
                    },
                    Err(why) => {
                        self.diags.push(Diag {
                            line: k.line,
                            col: k.col,
                            msg: format!("`{}` 的公式排不出来：{why}", k.name),
                        });
                        continue;
                    }
                }
            } else {
                Item::Text {
                    pos: P::new(
                        at.x,
                        at.y + valign.shift(look.face, look.size, font, 1),
                    ),
                    anchor,
                    text: words,
                    size: look.size,
                    color: look.color,
                    face: look.face,
                    cut: look.cut,
                    // A label stands up: it is a node of its own, put down at a
                    // point on the shape's border, so the shape's own `rotate=`
                    // never reaches its words — the manual's `center:R` on a box
                    // turned 90° prints the `R` upright. The picture's own turn
                    // does reach it, the way it reaches everything inside a
                    // `scope` (`tikz.code.tex:890-905`).
                    rotate: turn,
                    text_length: None,
                }
            };
            // `draw`: the words stand in a frame of their own. TikZ's node
            // border is the words plus `inner sep` on every side, a third of the
            // type size unless written (`pgfmoduleshapes.code.tex:888-889`), and
            // the node is hung by that border — so the frame's near side sits on
            // the point and the words move `inset` in from it.
            //
            // The move happens in the picture's frame, not the page's: a label
            // inside a turned `group` is hung by its turned side, so both the
            // words and their frame are read in the frame they will be turned
            // in.
            let mut frame = None;
            if let Some(width) = opts.frame
                && let Some(b) = words_box(&item, font)
            {
                let pad = opts.inset.unwrap_or(look.size / 3.0);
                let middle =
                    P::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
                // From the frame's own middle to the point it hangs by: the
                // words' reach to their anchor, plus the air the frame adds.
                let (ox, oy) = (
                    at.x - middle.x - pad * inward(anchor),
                    at.y - middle.y - pad * inward_y(valign),
                );
                let (sin, cos) = turn.to_radians().sin_cos();
                let (rx, ry) = (ox * cos - oy * sin, ox * sin + oy * cos);
                let (dx, dy) = (at.x - rx - middle.x, at.y - ry - middle.y);
                match &mut item {
                    Item::Text { pos, .. } | Item::Math { pos, .. } => {
                        pos.x += dx;
                        pos.y += dy;
                    }
                    _ => {}
                }
                let b = Bounds {
                    min: P::new(b.min.x + dx, b.min.y + dy),
                    max: P::new(b.max.x + dx, b.max.y + dy),
                }
                .grow(pad);
                // The stroke is the words' own ink, so `[red draw]` reddens
                // both, and it is laid down before the words so a fill would
                // stand under them.
                let style = Style {
                    stroke: Some(look.color),
                    width,
                    ..Style::default()
                };
                self.push(framed(b, turn, style));
                frame = Some(turned(b, turn));
            }
            // `name=` on a mark names the box those words sit in, so a later
            // statement can hang from `(名字.north)`: TikZ's
            // `label={[name=label node]…}`. The entry carries the same numbers
            // the ink does — the em box, not the drawn glyphs — and the frame's
            // box when there is one, since a named node is the whole node.
            if let Some(name) = opts.name.take()
                && let Some(ink) = frame.or_else(|| item_bounds(&item, font))
            {
                self.names.insert(name, Place::Shape(box_shape(ink)));
            }
            self.push(item);
        }
    }

    /// The options in front of a mark's words: TikZ's `label={[red]…}`.
    ///
    /// A mark is a node in TikZ — `label` and `pin` run `node` again — so its
    /// options are a node's: an ink, an anchor of its own, a name, and for a pin
    /// the look of the line it hangs by. This language gives a node no option
    /// list (a shape is a statement), so what a mark needs of one is read here,
    /// and what is left over is reported like any statement's leftover key.
    fn mark_opts(&mut self, opts: Vec<Key>, pin: bool, k: &Key) -> MarkOpts {
        let mut out = MarkOpts::default();
        if opts.is_empty() {
            return out;
        }
        let mut keys = Keys::new(opts);
        // A bare palette word is the words' ink: TikZ writes `[red]`, and the
        // word stands where a key would.
        let mut bare: Option<(String, u32)> = None;
        keys.items.retain(|key| {
            if key.value.is_none()
                && bare.is_none()
                && palette::get(split_alpha(&key.name).0).is_some()
            {
                bare = Some((key.name.clone(), key.line));
                false
            } else {
                true
            }
        });
        if let Some((name, line)) = bare {
            out.color = ink_named(&name, line, &mut self.diags);
        }
        if let Some(key) = keys.take("color") {
            match color_of(&key, &mut self.diags) {
                Some(Some(c)) => out.color = Some(c),
                Some(None) => self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: format!("`{}` 的字总要一个颜色：`color=none` 没有意思", k.name),
                }),
                // `color_of` has already said what is wrong with the value.
                None => {}
            }
        }
        if keys.items.iter().any(|key| key.name == "anchor") {
            out.anchor = Some(keys.anchor(&mut self.diags));
        }
        if let Some(key) = keys.take("name") {
            match key.value {
                Some(Value::Ident(word)) => out.name = Some(word),
                _ => self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "`name=` 后面要一个标识：这个盒子只用来写 `(名字.方位)`"
                        .to_string(),
                }),
            }
        }
        if let Some(key) = keys.take("pindistance") {
            if !pin {
                self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "`pindistance=` 只给 `pin=`：`label=` 的距离写在语句上（`labeldistance=`）"
                        .to_string(),
                });
            } else {
                match key.value {
                    Some(Value::Num(n)) => out.gap = Some(n as f32),
                    _ => self.diags.push(Diag {
                        line: key.line,
                        col: key.col,
                        msg: "`pindistance=` 要一个数：这条细线多长".to_string(),
                    }),
                }
            }
        }
        if let Some(key) = keys.take("pinedge") {
            if !pin {
                self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "`pinedge=` 只给 `pin=`：`label=` 没有那条细线".to_string(),
                });
            } else {
                match key.value {
                    Some(Value::Keys(list)) => {
                        let mut line = Keys::new(list);
                        let mut style = Style {
                            stroke: Some(text_dim()),
                            ..Style::default()
                        };
                        apply_style_keys(&mut style, &mut line, &mut self.diags);
                        // `shorten=` is not a style key: it says how much of
                        // the line to leave out, which is geometry.
                        let trim = line.num("shorten", &mut self.diags).unwrap_or(0.0);
                        // `snake` decorates the hairline itself, and
                        // `prelength=` is the straight lead before the first
                        // wave. Both are the pin edge's own, not style keys;
                        // TikZ spells them `decorate` / `decoration={snake,pre
                        // length=4pt}` on `every pin edge`
                        // (`pgfmanual-en-tikz-shapes.tex:2347-2354`).
                        let snake = line.flag("snake", &mut self.diags);
                        let pre = line.num("prelength", &mut self.diags);
                        if snake {
                            out.snake = Some(pre.unwrap_or(0.0).max(0.0));
                        } else if pre.is_some() {
                            self.diags.push(Diag {
                                line: key.line,
                                col: key.col,
                                msg: "`prelength=` 给 `snake` 留直的起头：要先写 `pinedge={snake}`"
                                    .to_string(),
                            });
                        }
                        self.report_leftovers(&line);
                        out.edge = Some((style, trim));
                    }
                    _ => self.diags.push(Diag {
                        line: key.line,
                        col: key.col,
                        msg: "`pinedge=` 要一组键：`pinedge={stroke=blue width=thick}`"
                            .to_string(),
                    }),
                }
            }
        }
        // A mark is a node, so `draw` gives it a border of its own: the words'
        // box stroked, with `inset=` of air around them. `width=` is that
        // stroke's thickness — `{red,draw,thick}` in TikZ, whose bare `thick`
        // is this language's `width=thick`.
        let frame = keys.flag("draw", &mut self.diags);
        if frame {
            out.frame = Some(match keys.take("width") {
                Some(k) => width_of(&k, &mut self.diags).unwrap_or(1.0),
                None => 1.0,
            });
            out.inset = keys.num("inset", &mut self.diags);
        } else {
            for (name, why) in [
                (
                    "width",
                    "`width=` 是那圈框的线宽：标注没有 `draw`，画的框不存",
                ),
                (
                    "inset",
                    "`inset=` 是字到框的距离：标注没有 `draw`，字外边没有那道线",
                ),
            ] {
                if let Some(key) = keys.take(name) {
                    self.diags.push(Diag {
                        line: key.line,
                        col: key.col,
                        msg: why.to_string(),
                    });
                }
            }
        }
        // Where the place is measured: TikZ's `absolute` reads the angle on the
        // paper, this language's default reads it in the shape's own frame.
        out.absolute = keys.flag("absolute", &mut self.diags);
        self.report_leftovers(&keys);
        out
    }

    /// `size=`, `anchor=` and `pad=`, read through `style=` chains and without a
    /// word about anything wrong on the way.
    fn box_keys(&self, keys: &[Key], font: &Font) -> BoxKeys {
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
            outer: self.num_in(keys, "outersep", 0),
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

    /// A coordinate in the statement's own space: silently when this is the
    /// collect pass, with the usual diagnostics when it is the writer.
    fn local_maybe(&mut self, c: &Coord, at: At) -> Option<P> {
        if at.quiet {
            self.silent_local(c, at.xf)
        } else {
            let p = self.local_point(c, at.xf, at.line);
            Some(p)
        }
    }

    /// The two corners a `rect` occupies, in its own space.
    ///
    /// Three ways to know a box, one answer (`docs/DESIGN.md`): two corners
    /// as written, one point plus `size=` and the anchor the box hangs by, or a
    /// list of things to wrap. Which one was meant cannot be decided while
    /// parsing, because `size=` may arrive through a `style=`.
    fn rect_corners(
        &mut self,
        pts: &[Coord],
        fit: bool,
        k: &BoxKeys,
        at: At,
    ) -> Option<(P, P)> {
        if fit {
            if k.size.is_some() {
                self.note(
                    at,
                    "`size=` 与 `fit` 只能写一个：`fit` 的尺寸是围出来的".into(),
                );
                return None;
            }
            if k.hang.is_some() {
                self.note(at, "`fit` 的框自己摆，不再写 `anchor=`".into());
                return None;
            }
            if k.node.is_some() {
                self.note(
                    at,
                    "`fit` 的尺寸是围出来的，装不下字：字写成另一条 `text`，或改用 `size=`".into(),
                );
                return None;
            }
            if k.has_floor() {
                self.note(at, "`fit` 的尺寸是围出来的，不再写 `min=` 这个下限".into());
                return None;
            }
            return self.fit_corners(pts, k.pad.unwrap_or(0.0), at);
        }
        match k.size {
            Some((w, h)) => {
                if k.has_floor() {
                    self.note(
                        at,
                        "`min=` 是字撑开的框的下限，`size=` 已经是尺寸：两个一起写没有意义".into(),
                    );
                    return None;
                }
                if pts.len() != 1 {
                    self.note(
                        at,
                        format!(
                            "`size=` 之后只给一个点（`anchor=` 说盒子的哪一边落在它上面），\
                             这里给了 {} 个坐标",
                            pts.len()
                        ),
                    );
                    return None;
                }
                if w < 0.0 || h < 0.0 {
                    self.note(
                        at,
                        format!(
                            "`size=({}, {})` 里的负数不是尺寸：宽和高都要 ≥ 0",
                            fmt_num(w),
                            fmt_num(h)
                        ),
                    );
                    return None;
                }
                if let Some((tw, th)) = k.node
                    && (tw > w + 1e-3 || th > h + 1e-3)
                {
                    self.note(
                        at,
                        format!(
                            "字放不进 {}×{} 的盒子：它要 {}×{}（四边各留 `inset=`）；改 `size=` 或缩 `font=`",
                            fmt_num(w),
                            fmt_num(h),
                            fmt_num(tw),
                            fmt_num(th)
                        ),
                    );
                    return None;
                }
                let p = self.local_maybe(&pts[0], at)?;
                // The anchor sits at this fraction of the box, so the box starts
                // that much before it: `west` (sx = -1) starts at the point, and
                // `center` starts half a width before it. A baseline word is the
                // same sum with the fraction the frame gives it.
                let (sx, sy) = k.hang_pair(h);
                let min = P::new(p.x - (sx + 1.0) / 2.0 * w, p.y - (sy + 1.0) / 2.0 * h);
                Some((min, P::new(min.x + w, min.y + h)))
            }
            None => {
                if k.pad.is_some() {
                    self.note(at, "`pad=` 是给 `fit` 的：这个盒子没有要围的东西".into());
                    return None;
                }
                if k.has_floor() && k.node.is_none() {
                    self.note(
                        at,
                        "`min=` 是字撑开的框的下限：没有字，尺寸写 `size=`（或两个角）"
                            .into(),
                    );
                    return None;
                }
                // The fourth way to know a box: no size written, but words
                // inside. Then the box *is* the words plus `inset`, and one
                // point says where it hangs — which is all a node is.
                if let Some((tw, th)) = k.node {
                    if pts.len() != 1 {
                        self.note(
                            at,
                            format!(
                                "装字的盒子要一个点（`anchor=` 说盒子的哪一边落在它上面）：\
                                 这里给了 {} 个坐标",
                                pts.len()
                            ),
                        );
                        return None;
                    }
                    // `min=` is TikZ's `minimum size`: the box never comes out
                    // smaller than this, which is how a Petri place stays a
                    // readable circle when its label is three characters long.
                    let (tw, th) = (tw.max(k.floor_w()), th.max(k.floor_h()));
                    let p = self.local_maybe(&pts[0], at)?;
                    let (sx, sy) = k.hang_pair(th);
                    let min =
                        P::new(p.x - (sx + 1.0) / 2.0 * tw, p.y - (sy + 1.0) / 2.0 * th);
                    return Some((min, P::new(min.x + tw, min.y + th)));
                }
                if pts.len() != 2 {
                    self.note(
                        at,
                        format!(
                            "`rect` 要么两个角，要么 `size=` 加一个点，要么 `fit` 加一串\
                             要围住的东西（这里给了 {} 个坐标）",
                            pts.len()
                        ),
                    );
                    return None;
                }
                let a = self.local_maybe(&pts[0], at)?;
                let b = self.local_maybe(&pts[1], at)?;
                Some((a, b))
            }
        }
    }

    /// The box an ellipse is inscribed in, read the way PGF's `ellipse` shape
    /// reads its own: the same three ways to know a box as a `rect`, two
    /// different answers in the corners.
    ///
    /// - **Words grow the ellipse by `√2`, not by half an edge.** PGF multiplies
    ///   each half-axis by `1.4142136`, so the four corners of the words' frame
    ///   lie on the curve; an ellipse built like a `rect` cuts them off. A
    ///   written `size=` is exact, and then the question is whether those corners
    ///   are inside the curve — not whether they are inside the box.
    /// - **A hang word names a point on the border, not a corner of the box.**
    ///   `anchor=north_east` puts the curve's north-east point on the coordinate,
    ///   the same point `(e.north_east)` reads back (`Shape::anchor`), so the two
    ///   readers of that word still agree.
    fn oval_corners(
        &mut self,
        pts: &[Coord],
        fit: bool,
        k: &BoxKeys,
        at: At,
    ) -> Option<(P, P)> {
        if fit {
            return self.rect_corners(pts, fit, k, at);
        }
        let mut box_keys = *k;
        // With a size written, the words are asked about below, against the
        // curve the size gives; the box test would be a weaker question with a
        // wrong sentence attached.
        box_keys.node = if k.size.is_some() {
            None
        } else {
            k.node.map(|(w, h)| (w * OVAL_GROW, h * OVAL_GROW))
        };
        box_keys.hang = Some(Hang::Corner(0.0, 0.0));
        let (mut a, mut b) = self.rect_corners(pts, false, &box_keys, at)?;
        let (sx, sy) = k.hang_pair(b.y - a.y);
        if sx != 0.0 || sy != 0.0 {
            // A corner hangs the *curve* by that corner, which is outside the
            // frame the corners gave; a side or a baseline hangs by a point
            // that is on the frame already.
            let corner =
                matches!(k.hang, Some(Hang::Corner(cx, cy)) if cx != 0.0 && cy != 0.0);
            let f = if corner { CORNER_RAY } else { 1.0 };
            let dx = sx * f * (b.x - a.x) / 2.0;
            let dy = sy * f * (b.y - a.y) / 2.0;
            a = P::new(a.x - dx, a.y - dy);
            b = P::new(b.x - dx, b.y - dy);
        }
        if let Some((tw, th)) = k.node {
            let (rx, ry) = ((b.x - a.x) / 2.0, (b.y - a.y) / 2.0);
            if rx > 0.0 && ry > 0.0 {
                let (u, v) = (tw / 2.0 / rx, th / 2.0 / ry);
                if u * u + v * v > 1.0 + 1e-4 {
                    self.note(
                        at,
                        format!(
                            "字放不进 {}×{} 的椭圆：四角要落在曲线上，它要 {}×{}（四边各留 \
                             `inset=`）；改 `size=` 或缩 `font=`",
                            fmt_num(b.x - a.x),
                            fmt_num(b.y - a.y),
                            fmt_num(tw * OVAL_GROW),
                            fmt_num(th * OVAL_GROW)
                        ),
                    );
                    return None;
                }
            }
        }
        Some((a, b))
    }

    /// The box a polygon stands in: the same three ways to know a box as a
    /// `rect`, with two differences.
    ///
    /// - **Words grow the box by the polygon's own rule** ([`poly_grow`]). A
    ///   written `size=` is exact, and then the question is whether the words
    ///   are inside the polygon, not whether they are inside the box around it.
    /// - **A compass word hangs the box by the border, not by the corner.** The
    ///   corner of the box is outside a diamond and a triangle, so
    ///   `anchor=east` puts where the horizontal ray leaves the slant on the
    ///   coordinate. The baseline and midline words hang by the line they name,
    ///   which is inside the shape and unchanged.
    fn poly_corners(
        &mut self,
        pts: &[Coord],
        fit: bool,
        k: &BoxKeys,
        kind: ShapeKind,
        at: At,
    ) -> Option<(P, P)> {
        if fit {
            return self.rect_corners(pts, fit, k, at);
        }
        let mut box_keys = *k;
        // A written size asks its own question below; the frame test `rect` does
        // would be a weaker question with a wrong sentence attached.
        box_keys.node = if k.size.is_some() {
            None
        } else {
            k.node.map(|(w, h)| poly_grow(kind, w, h))
        };
        box_keys.hang = Some(Hang::Corner(0.0, 0.0));
        let (mut a, mut b) = self.rect_corners(pts, false, &box_keys, at)?;
        let tilt = k.border.unwrap_or(0.0);
        let half = ((b.x - a.x) / 2.0, (b.y - a.y) / 2.0);
        let (border, n) = poly(kind, half, tilt);
        let (sx, sy) = k.hang_pair(b.y - a.y);
        if sx != 0.0 || sy != 0.0 {
            let (fx, fy) = match k.hang {
                // A baseline or midline word keeps its height and travels
                // sideways, so on a polygon it lands where that horizontal ray
                // leaves the border — the same point `(名字.base_east)` is.
                Some(Hang::Base(_)) | Some(Hang::Mid(_)) => {
                    ShapeKind::leave(&border[..n], (0.0, sy), (sx, 0.0))
                        .unwrap_or((sx, sy))
                }
                _ => ShapeKind::reach(&border[..n], (sx, sy)),
            };
            let dx = fx * (b.x - a.x) / 2.0;
            let dy = fy * (b.y - a.y) / 2.0;
            a = P::new(a.x - dx, a.y - dy);
            b = P::new(b.x - dx, b.y - dy);
        }
        if let (Some((tw, th)), Some(_)) = (k.node, k.size) {
            let (rx, ry) = ((b.x - a.x) / 2.0, (b.y - a.y) / 2.0);
            if rx > 0.0 && ry > 0.0 {
                // A hair inside, so a box the author sized to touch still fits.
                // The check is against the border as the box built it, before
                // `borderrotate=` turned it: a turn is a choice about the
                // picture, and what `size=` promises is the box.
                let (flat, m) = poly(kind, half, 0.0);
                let f = 1.0 - 1e-4;
                let inside = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .iter()
                    .all(|&(qx, qy)| {
                        ShapeKind::holds(
                            &flat[..m],
                            (qx * f * tw / 2.0 / rx, qy * f * th / 2.0 / ry),
                        )
                    });
                if !inside {
                    let (nw, nh) = poly_grow(kind, tw, th);
                    self.note(
                        at,
                        format!(
                            "字放不进 {}×{} 的{}：它要 {}×{}（四角都在里的最小框）；改 `size=` \
                             或缩 `font=`",
                            fmt_num(b.x - a.x),
                            fmt_num(b.y - a.y),
                            shape_word(kind),
                            fmt_num(nw),
                            fmt_num(nh)
                        ),
                    );
                    return None;
                }
            }
        }
        Some((a, b))
    }

    /// The box that wraps a list of places, in the statement's own space.
    ///
    /// Every item contributes the corners it occupies, pulled back through the
    /// frame: a frame inside a turned `group` therefore hugs along the group's
    /// own axes and turns with it (`docs/DESIGN.md`).
    fn fit_corners(&mut self, pts: &[Coord], pad: f32, at: At) -> Option<(P, P)> {
        let mut b: Option<(P, P)> = None;
        for c in pts {
            for p in self.item_corners(c, at)? {
                match &mut b {
                    None => b = Some((p, p)),
                    Some((lo, hi)) => {
                        lo.x = lo.x.min(p.x);
                        lo.y = lo.y.min(p.y);
                        hi.x = hi.x.max(p.x);
                        hi.y = hi.y.max(p.y);
                    }
                }
            }
        }
        let (mut lo, mut hi) = b?;
        let (w, h) = (hi.x - lo.x, hi.y - lo.y);
        // `pad` is a length, not a coordinate: like `corner` it keeps its number
        // when a group is scaled, so it is divided by the scale to travel in a
        // frame that will multiply it back.
        let d = pad / at.xf.s.abs();
        lo = P::new(lo.x - d, lo.y - d);
        hi = P::new(hi.x + d, hi.y + d);
        if hi.x < lo.x || hi.y < lo.y {
            self.note(
                at,
                format!(
                    "`pad={}` 把框收反了：围出来的东西只有 {}×{}",
                    fmt_num(pad),
                    fmt_num(w),
                    fmt_num(h)
                ),
            );
            return None;
        }
        Some((lo, hi))
    }

    /// The corners one `fit` item contributes, in the statement's own space.
    ///
    /// A named shape contributes four; everything else is one point — including
    /// `(名字.center)` and `(路径名, t)`, which are coordinates and not shapes
    /// (`docs/DESIGN.md`).
    fn item_corners(&mut self, c: &Coord, at: At) -> Option<Vec<P>> {
        if let Coord::Named(name) = c {
            match self.place_of(name) {
                Some(Place::Shape(s)) => {
                    let (cx, cy) = (s.center.x, s.center.y);
                    // The box's four corners, and whatever the border puts
                    // outside them: a trapezium's base hangs wider than the
                    // box it was given. `fit` covers what is on the page, so
                    // it takes the union and stays the bigger frame.
                    let mut b = Bounds::point(P::new(cx, cy));
                    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    {
                        b.include(P::new(
                            cx + sx * s.u.0 + sy * s.v.0,
                            cy + sx * s.u.1 + sy * s.v.1,
                        ));
                    }
                    let e = s.extent();
                    b.include(e.min);
                    b.include(e.max);
                    return Some(vec![
                        at.xf.unapply(b.min),
                        at.xf.unapply(P::new(b.max.x, b.min.y)),
                        at.xf.unapply(b.max),
                        at.xf.unapply(P::new(b.min.x, b.max.y)),
                    ]);
                }
                Some(Place::Point(_)) => {}
                None => {
                    if self.paths.contains_key(name) {
                        self.note(
                            at,
                            format!("`{name}` 是一条线，没有外框；`fit` 围的是点与形状"),
                        );
                        return None;
                    }
                    // A name nobody wrote falls through to `local_maybe`, which
                    // says so in the writer's voice.
                }
            }
        }
        let p = self.local_maybe(c, at)?;
        Some(vec![p])
    }

    /// The centre and radius a `circle` draws, in its own space.
    ///
    /// `fit` takes both from the box it wraps, and the radius is the length of
    /// that box's radius vector — the half diagonal, not half a side: PGF's
    /// `circle` shape is built that way (`pgfmoduleshapes.code.tex:1187-1250`),
    /// so a circle around a wide box clears its corners.
    #[allow(clippy::too_many_arguments)]
    fn circle_at(
        &mut self,
        pts: &[Coord],
        r: Option<f32>,
        through: Option<&str>,
        fit: bool,
        k: &BoxKeys,
        at: At,
    ) -> Option<(P, f32)> {
        if fit {
            if let Some(r) = r {
                self.note(
                    at,
                    format!(
                        "`circle fit` 的半径是围出来的，不再写 `r={}`；要指定半径就围不住东西",
                        fmt_num(r)
                    ),
                );
                return None;
            }
            if let Some(name) = through {
                self.note(
                    at,
                    format!(
                        "`circle fit` 的半径是围出来的，不再写 `through={name}`；\
                         要穿过一个点就别写 `fit`"
                    ),
                );
                return None;
            }
            if k.size.is_some() || k.hang.is_some() {
                self.note(
                    at,
                    "`circle fit` 只收 `pad=`：圆心与半径都是围出来的".into(),
                );
                return None;
            }
            if k.node.is_some() {
                self.note(
                    at,
                    "`circle fit` 的半径是围出来的，装不下字：字写成另一条 `text`"
                        .into(),
                );
                return None;
            }
            if k.has_floor() {
                self.note(
                    at,
                    "`circle fit` 的半径是围出来的，不再写 `min=` 这个下限".into(),
                );
                return None;
            }
            let (lo, hi) = self.fit_corners(pts, k.pad.unwrap_or(0.0), at)?;
            let (w, h) = (hi.x - lo.x, hi.y - lo.y);
            let c = P::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0);
            return Some((c, (w * w + h * h).sqrt() / 2.0));
        }
        if pts.len() != 1 {
            self.note(
                at,
                format!("`circle` 要一个圆心坐标（这里给了 {} 个）", pts.len()),
            );
            return None;
        }
        if k.pad.is_some() {
            self.note(at, "`pad=` 是给 `fit` 的：这个圆没有要围的东西".into());
            return None;
        }
        let c = self.local_maybe(&pts[0], at)?;
        // `through=B`: the radius is the distance to `B`, read in this frame —
        // a circle drawn inside a turned, scaled group goes through `B` there,
        // and `r * xf.s` on the way out carries it to the page.
        if let Some(name) = through {
            if k.node.is_some() {
                self.note(
                    at,
                    "字撑开的圆与 `through=` 只能写一个：半径要么是字，要么是到那个点的距离"
                        .into(),
                );
                return None;
            }
            let t = self.local_maybe(&Coord::Named(name.to_string()), at)?;
            return Some((c, (t.x - c.x).hypot(t.y - c.y)));
        }
        let Some((tw, th)) = k.node else {
            if k.has_floor() {
                self.note(at, "`min=` 是字撑开的圆的下限：没有字，半径写 `r=`".into());
                return None;
            }
            return Some((c, r?));
        };
        // The radius a node's circle needs is the half diagonal of the frame its
        // words need, the same rule `circle fit` uses. A written `r=` that is
        // smaller is reported with both numbers rather than rounded up.
        if k.has_floor() && r.is_some() {
            self.note(
                at,
                "`min=` 是字撑开时的下限，`r=` 已经是半径：两个一起写没有意义".into(),
            );
            return None;
        }
        // PGF holds a circle's radius up against both halves of `minimum
        // width` and `minimum height` (`pgfmoduleshapes.code.tex:1243-1252`);
        // one radius, so the larger floor is the one that counts.
        let floor = k.floor_w().max(k.floor_h());
        let need = ((tw / 2.0).powi(2) + (th / 2.0).powi(2))
            .sqrt()
            .max(floor / 2.0);
        match r {
            Some(r) if r + 1e-3 < need => {
                self.note(
                    at,
                    format!(
                        "字放不进 r={} 的圆：它要 r={}（四周各留 `inset=`）；改 `r=` 或缩 `font=`",
                        fmt_num(r),
                        fmt_num(need)
                    ),
                );
                None
            }
            Some(r) => Some((c, r)),
            None => Some((c, need)),
        }
    }

    /// Where two named things cross, the one further along `take`.
    ///
    /// TikZ asks its `intersections` library, which walks both paths and finds
    /// every crossing by numbers. These meet in closed form — two rims by the
    /// chord they share, a rim and a straight segment by a quadratic — so the
    /// answer is algebra instead of a search, and exact rather than as good as
    /// the sampling step.
    ///
    /// `take=` is the four direction words `(名字 below 42)` reads, not a count:
    /// which crossing to keep is what the *picture* wants ("the upper one"), not
    /// what the path happens to list first.
    fn meet_at(
        &mut self,
        a: &Coord,
        b: &Coord,
        take: Option<(i8, i8)>,
        at: At,
    ) -> Option<P> {
        let (an, bn) = match (a, b) {
            (Coord::Named(a), Coord::Named(b)) => (a, b),
            _ => {
                self.note(
                    at,
                    "`meet` 收两个名字：两个圆，或者一个圆与一条有 `name=` 的线".into(),
                );
                return None;
            }
        };
        let (here, there) = (self.crossable_of(an, at)?, self.crossable_of(bn, at)?);
        let (spots, what) = match (here, there) {
            (
                Crossable::Rim {
                    center: c1,
                    radius: r1,
                },
                Crossable::Rim {
                    center: c2,
                    radius: r2,
                },
            ) => (self.rim_rim(an, bn, (c1, r1), (c2, r2), at)?, "两个圆"),
            (Crossable::Rim { center, radius }, Crossable::Stroke(path)) => (
                self.rim_stroke(an, bn, center, radius, &path, at)?,
                "这条线与圆",
            ),
            (Crossable::Stroke(path), Crossable::Rim { center, radius }) => (
                self.rim_stroke(bn, an, center, radius, &path, at)?,
                "这条线与圆",
            ),
            (Crossable::Stroke(pa), Crossable::Stroke(pb)) => {
                (self.stroke_stroke(an, bn, &pa, &pb, at)?, "两条线")
            }
        };
        self.pick(spots, take, at, what)
    }

    /// The two rims' crossings, from the chord they share: `along` from the
    /// first centre, then `h` either side of the chord's middle.
    fn rim_rim(
        &mut self,
        an: &str,
        bn: &str,
        (ca, ra): (P, f32),
        (cb, rb): (P, f32),
        at: At,
    ) -> Option<Vec<P>> {
        let d = (cb.x - ca.x).hypot(cb.y - ca.y);
        if d < 1e-6 {
            self.note(at, format!("两个圆心重合（都在 `{an}` 那里），交不出一点"));
            return None;
        }
        if d > ra + rb + 1e-4 || d < (ra - rb).abs() - 1e-4 {
            self.note(
                at,
                format!(
                    "`{an}` 与 `{bn}` 没有交点：圆心距 {}，半径 {} 与 {}",
                    fmt_num(d),
                    fmt_num(ra),
                    fmt_num(rb)
                ),
            );
            return None;
        }
        let along = (ra * ra - rb * rb + d * d) / (2.0 * d);
        let h = (ra * ra - along * along).max(0.0).sqrt();
        let (ux, uy) = ((cb.x - ca.x) / d, (cb.y - ca.y) / d);
        let base = P::new(ca.x + along * ux, ca.y + along * uy);
        let p = P::new(base.x - h * uy, base.y + h * ux);
        if h < 1e-4 {
            // Rims that touch: one place, whatever `take=` says.
            return Some(vec![p]);
        }
        Some(vec![p, P::new(base.x + h * uy, base.y - h * ux)])
    }

    /// Where a rim crosses a named stroke: every **straight** segment puts its
    /// two roots in, and only the roots that land on the segment count.
    ///
    /// Counting the segment and not the whole line through it is what TikZ does
    /// too — `(B) -- (F)` is the piece that was written — and it is what makes a
    /// circle crossed once need no `take=`.
    ///
    /// A closed stroke brings its closing edge: it is a segment like the rest,
    /// the one TikZ adds when it reads `cycle` as a `--` back to the start.
    fn rim_stroke(
        &mut self,
        rim: &str,
        line: &str,
        c: P,
        r: f32,
        path: &geom::Path,
        at: At,
    ) -> Option<Vec<P>> {
        let segs = self.edges_of(line, path, at)?;
        let mut spots: Vec<P> = Vec::new();
        let mut nearest = f32::INFINITY;
        for (a, b) in &segs {
            let (ex, ey) = (b.x - a.x, b.y - a.y);
            let ee = ex * ex + ey * ey;
            let (dx, dy) = (a.x - c.x, a.y - c.y);
            // How close the segment comes to the centre, for the message when
            // nothing lands: the foot of the perpendicular, clamped to the piece.
            let t = (-(dx * ex + dy * ey) / ee).clamp(0.0, 1.0);
            nearest = nearest.min((a.x + t * ex - c.x).hypot(a.y + t * ey - c.y));
            if ee < 1e-12 {
                continue;
            }
            // |a + t·e − c|² = r², in t.
            let de = dx * ex + dy * ey;
            let dd = dx * dx + dy * dy - r * r;
            let disc = de * de - ee * dd;
            let tol = 1e-6 * (de * de).abs().max((ee * dd).abs()).max(1.0);
            if disc < -tol {
                continue;
            }
            let root = disc.max(0.0).sqrt();
            for t in [(-de - root) / ee, (-de + root) / ee] {
                if !(-1e-5..=1.0 + 1e-5).contains(&t) {
                    continue;
                }
                let p = P::new(a.x + t * ex, a.y + t * ey);
                // A vertex joins two segments, and both find the same place.
                if !spots
                    .iter()
                    .any(|q| (q.x - p.x).abs() < 1e-3 && (q.y - p.y).abs() < 1e-3)
                {
                    spots.push(p);
                }
            }
        }
        if spots.is_empty() {
            self.note(
                at,
                format!(
                    "`{rim}` 与 `{line}` 没有交点：这一段离圆心最近 {}，半径 {}",
                    fmt_num(nearest),
                    fmt_num(r)
                ),
            );
            return None;
        }
        Some(spots)
    }

    /// The straight edges a named stroke offers, its closing edge included.
    ///
    /// A curve is refused by name: a cubic has no closed form to solve, and
    /// sampling it would make the answer as good as the step, so `meet` says
    /// which stroke it could not read instead.
    fn edges_of(
        &mut self,
        name: &str,
        path: &geom::Path,
        at: At,
    ) -> Option<Vec<(P, P)>> {
        let mut segs: Vec<(P, P)> = Vec::new();
        for seg in &path.segs {
            match seg {
                geom::Seg::Line { a, b } => segs.push((*a, *b)),
                _ => {
                    self.note(at, format!("`{name}` 里有曲线：`meet` 现在只算直线段"));
                    return None;
                }
            }
        }
        // The closing edge is not in `segs`: a closed path stores it as a flag,
        // not a segment. A loop is a loop at every point, so a `meet` against
        // one has to see the last edge as well.
        if path.closed
            && let (Some(&(_, last)), Some(&(first, _))) = (segs.last(), segs.first())
            && (last.x - first.x).hypot(last.y - first.y) > 1e-9
        {
            segs.push((last, first));
        }
        Some(segs)
    }

    /// Where two named strokes cross.
    ///
    /// Every pair of straight edges meets at most once — two lines solve each
    /// other with one 2×2 — and only a meeting that lands on both pieces counts,
    /// so a crossing of the two lines *through* the pieces but outside them is
    /// not one. Parallel edges are skipped by the same test that finds the
    /// others: the determinant is zero and there is nothing to divide.
    fn stroke_stroke(
        &mut self,
        an: &str,
        bn: &str,
        pa: &geom::Path,
        pb: &geom::Path,
        at: At,
    ) -> Option<Vec<P>> {
        let ea = self.edges_of(an, pa, at)?;
        let eb = self.edges_of(bn, pb, at)?;
        let mut spots: Vec<P> = Vec::new();
        for (a1, a2) in &ea {
            for (b1, b2) in &eb {
                let (rx, ry) = (a2.x - a1.x, a2.y - a1.y);
                let (sx, sy) = (b2.x - b1.x, b2.y - b1.y);
                let den = rx * sy - ry * sx;
                // Zero means parallel, or the same edge twice, which is not a
                // crossing either. The bound is relative to the two lengths,
                // so a long edge and a short one are judged by the angle
                // between them rather than by the numbers they happen to have.
                if den.abs() <= 1e-9 * (rx.hypot(ry) * sx.hypot(sy)).max(1e-9) {
                    continue;
                }
                let (qx, qy) = (b1.x - a1.x, b1.y - a1.y);
                let t = (qx * sy - qy * sx) / den;
                let u = (qx * ry - qy * rx) / den;
                if !(-1e-5..=1.0 + 1e-5).contains(&t)
                    || !(-1e-5..=1.0 + 1e-5).contains(&u)
                {
                    continue;
                }
                let p = P::new(a1.x + t * rx, a1.y + t * ry);
                // A vertex joins two edges, and both find the same place.
                if !spots
                    .iter()
                    .any(|q| (q.x - p.x).abs() < 1e-3 && (q.y - p.y).abs() < 1e-3)
                {
                    spots.push(p);
                }
            }
        }
        if spots.is_empty() {
            self.note(
                at,
                format!("`{an}` 与 `{bn}` 没有交点：写出来的那些段谁也不穿过谁"),
            );
            return None;
        }
        Some(spots)
    }

    /// Which of the crossings `take=` names, or the message that says why the
    /// statement cannot tell them apart.
    fn pick(
        &mut self,
        spots: Vec<P>,
        take: Option<(i8, i8)>,
        at: At,
        what: &str,
    ) -> Option<P> {
        if spots.len() == 1 {
            return spots.first().copied();
        }
        let Some(dir) = take else {
            let count = if spots.len() == 2 {
                "两".to_string()
            } else {
                spots.len().to_string()
            };
            self.note(
                at,
                format!("{what}交于{count}点：`take=above`（或 below / left / right）说要哪一个"),
            );
            return None;
        };
        // The direction is read in the statement's own frame, the same way a
        // relative placement is: a turned group turns "above" with it.
        let dir = {
            let here = at.xf.apply(P::new(0.0, 0.0));
            let step = at.xf.apply(P::new(f32::from(dir.0), f32::from(dir.1)));
            (step.x - here.x, step.y - here.y)
        };
        let mut scored: Vec<(f32, P)> = spots
            .into_iter()
            .map(|p| (p.x * dir.0 + p.y * dir.1, p))
            .collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0));
        if (scored[0].0 - scored[1].0).abs() < 1e-4 {
            self.note(
                at,
                "几个交点在这个方向上分不出先后：`take=` 换一个方向".into(),
            );
            return None;
        }
        Some(scored[0].1)
    }

    /// What a name in a `meet` stands for: a rim to cross, or a stroke to walk.
    fn crossable_of(&mut self, name: &str, at: At) -> Option<Crossable> {
        if let Some(path) = self.paths.get(name) {
            return Some(Crossable::Stroke(path.clone()));
        }
        match self.place_of(name) {
            Some(Place::Shape(s)) if s.kind == ShapeKind::Circle => {
                Some(Crossable::Rim {
                    center: s.center,
                    radius: (s.u.0 * s.u.0 + s.u.1 * s.u.1).sqrt(),
                })
            }
            Some(Place::Shape(s)) if s.kind == ShapeKind::Ellipse => {
                self.note(
                    at,
                    format!(
                        "`{name}` 是个椭圆：`meet` 收两个圆，或者一个圆一条线——椭圆没有\
                         单一的半径"
                    ),
                );
                None
            }
            Some(Place::Shape(s)) => {
                self.note(
                    at,
                    format!(
                        "`{name}` 是个{}：`meet` 收两个圆，或者一个圆一条线",
                        shape_word(s.kind)
                    ),
                );
                None
            }
            Some(Place::Point(_)) => {
                self.note(
                    at,
                    format!(
                        "`{name}` 是一个点：`meet` 要一个圆的边，或者一条有 `name=` 的线"
                    ),
                );
                None
            }
            None => {
                self.note(at, format!("没有叫 `{name}` 的圆，也没有叫 `{name}` 的线"));
                None
            }
        }
    }

    /// A turned box: four corners in the statement's own space, as one closed
    /// stroke. The two corners are opposite ones, so their min/max would
    /// describe a different, smaller shape (28×28 at 30° came out 10×38).
    fn box_path(
        &mut self,
        a: P,
        b: P,
        xf: Xf,
        corner: f32,
        style: Style,
        line: u32,
    ) -> Item {
        let corners = [a, P::new(b.x, a.y), b, P::new(a.x, b.y)];
        let pts: Vec<P> = corners.iter().map(|p| xf.apply(*p)).collect();
        self.stroked(pts, true, Corners::All(corner), style, line)
    }

    /// An ellipse as four cubic quarters, in world space.
    ///
    /// SVG's `<ellipse>` has no rotation, so a turned group cannot keep one:
    /// the same reason a turned `rect` becomes a closed path. The control
    /// points use the same `κ = 0.5522847` as `corner=`, which is the number
    /// that makes a cubic quarter match a quarter circle.
    fn oval_path(&self, a: P, b: P, xf: Xf, style: Style) -> Item {
        let center = P::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let (rx, ry) = ((b.x - a.x).abs() / 2.0, (b.y - a.y).abs() / 2.0);
        let c = xf.apply(center);
        let u = {
            let p = xf.apply(P::new(center.x + rx, center.y));
            (p.x - c.x, p.y - c.y)
        };
        let v = {
            let p = xf.apply(P::new(center.x, center.y + ry));
            (p.x - c.x, p.y - c.y)
        };
        let at = |su: f32, sv: f32| {
            P::new(c.x + su * u.0 + sv * v.0, c.y + su * u.1 + sv * v.1)
        };
        let kappa = 0.552_284_7;
        let p0 = at(1.0, 0.0);
        let p1 = at(0.0, 1.0);
        let p2 = at(-1.0, 0.0);
        let p3 = at(0.0, -1.0);
        let segs = [
            (p1, at(1.0, kappa), at(kappa, 1.0)),
            (p2, at(-kappa, 1.0), at(-1.0, kappa)),
            (p3, at(-1.0, -kappa), at(-kappa, -1.0)),
            (p0, at(kappa, -1.0), at(1.0, -kappa)),
        ]
        .into_iter()
        .map(|(to, c1, c2)| Seg::Curve { c1, c2, to })
        .collect();
        Item::path(p0, segs, true, style)
    }

    /// `corner=`: how far each edge is cut back at a vertex — TikZ's *inset*,
    /// not a radius. On a right angle the two are the same number; on any other
    /// angle they are not, and the one that reads "how much of the corner is
    /// gone" is the one an author can measure.
    ///
    /// The number is **not** multiplied by `scale`: TikZ keeps the inset out of
    /// the transformation ("the inset is *not* scaled if you use a scaling
    /// option like `scale=2`", `pgfmanual-en-tikz-paths.tex:393`), so it belongs
    /// with `width` and `size`, not with the coordinates.
    ///
    /// One number rounds every corner; a list rounds them one by one, in the
    /// order the path reaches them — TikZ's `[rounded corners=10pt] … [sharp
    /// corners] … [rounded corners=5pt]`, which changes the number partway
    /// along the same path.
    ///
    /// A negative inset is not a corner anyone can ask for, so it is refused
    /// where it is written rather than read as zero and forgotten.
    fn corner(&mut self, keys: &mut Keys) -> Corners {
        let Some(k) = keys.take("corner") else {
            return Corners::All(0.0);
        };
        let Some(nums) = k.value.as_ref().and_then(numbers_of) else {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`corner=` 要一个数，或者一个角一个数的列表，比如 `corner=(10, 10, 0, 5)`"
                    .into(),
            });
            return Corners::All(0.0);
        };
        if let Some((i, bad)) = nums.iter().enumerate().find(|(_, d)| **d < 0.0) {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "`corner=` 的第 {} 个数是 {}：切掉多少不能是负数；尖角那个角写 0",
                    i + 1,
                    fmt_num(*bad)
                ),
            });
            return Corners::All(0.0);
        }
        match nums.len() {
            1 => Corners::All(nums[0]),
            _ => Corners::Each(nums),
        }
    }

    /// The `corner=` of a shape whose four corners are one number by
    /// construction.
    ///
    /// A list is refused rather than read as its first entry: a box with two
    /// round corners is a closed four-point `line`, and saying so is more use
    /// than rounding the wrong two.
    fn corner_num(&mut self, keys: &mut Keys, line: u32, shape: &str) -> f32 {
        match self.corner(keys) {
            Corners::All(d) => d,
            Corners::Each(_) => {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "{shape}的四角只能一样圆：`corner=` 收一个数；四角不一样，就写成闭合的\
                         四点 `line`"
                    ),
                });
                0.0
            }
        }
    }

    /// One stroke, rounded or not.
    ///
    /// `corner = 0` — and every path too short to round — keeps `Item::Line`, so
    /// a figure that never asks for a corner is byte-for-byte what it was
    /// before the key existed. Otherwise the polyline becomes one
    /// `Item::Path`: each vertex replaced by a single cubic, one `cap` at each
    /// real end, one style throughout.
    ///
    /// A corner that cannot fit is reported, not clipped: TikZ warns that
    /// "very short line segments … may cause inadvertent effects"
    /// (`pgfmanual-en-tikz-paths.tex:421`), which is exactly the silent
    /// degradation this language does not do.
    /// A `line` whose steps are not all straight: `sin` and `cos` each make one
    /// cubic between two points, a `-|` or `|-` step two straight pieces through
    /// its corner, and the plain steps stay one straight piece.
    fn curved(&self, pts: Vec<P>, steps: &[Leg], closed: bool, style: Style) -> Item {
        let mut segs = Vec::with_capacity(steps.len() + 1 + usize::from(closed));
        for (i, step) in steps.iter().enumerate() {
            let (a, b) = (pts[i], pts[i + 1]);
            match step {
                Leg::Line => segs.push(Seg::Line(b)),
                Leg::Sin => segs.push(geom::sine(a, b)),
                Leg::Cos => segs.push(geom::cosine(a, b)),
                // Two straight pieces through the corner. A half that is
                // already no length — the two ends line up — is left out, so a
                // step that is really straight stays one segment.
                Leg::Across | Leg::Down => {
                    let corner = corner_of(a, b, *step);
                    if same_point(corner, b) {
                        segs.push(Seg::Line(b));
                    } else {
                        if !same_point(a, corner) {
                            segs.push(Seg::Line(corner));
                        }
                        segs.push(Seg::Line(b));
                    }
                }
            }
        }
        if closed {
            segs.push(Seg::Line(pts[0]));
        }
        Item::path(pts[0], segs, closed, style)
    }

    fn stroked(
        &mut self,
        pts: Vec<P>,
        closed: bool,
        corner: Corners,
        style: Style,
        line: u32,
    ) -> Item {
        if corner.asked() && pts.len() >= 2 {
            let Some(insets) = corner.per_vertex(pts.len(), closed) else {
                let corners = corner_count(pts.len(), closed);
                let given = match &corner {
                    Corners::All(_) => 1,
                    Corners::Each(v) => v.len(),
                };
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: format!(
                        "`corner=` 给了 {given} 个数，这条折线有 {corners} 个角{}；一个角一个数，\
                         或者只写一个数给所有角",
                        if closed { "（闭合的线每个顶点都是角）" } else { "（开口的两端不是角）" }
                    ),
                });
                return Item::Line { pts, closed, style };
            };
            match geom::rounded(&pts, closed, &insets) {
                Ok((start, segs)) => {
                    return Item::path(start, segs, closed, style);
                }
                Err(too_short) => {
                    let cuts = if too_short.head == too_short.tail {
                        format!("两端各要切 {}", fmt_num(too_short.head))
                    } else {
                        format!(
                            "两端要切 {} 与 {}",
                            fmt_num(too_short.head),
                            fmt_num(too_short.tail)
                        )
                    };
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!(
                            "`corner=` 放不下：顶点 ({}, {}) 到 ({}, {}) 这一段长 {}，{cuts}，\
                             一共要 {}；把 `corner` 调小，或把这段拉长",
                            fmt_num(too_short.from.x),
                            fmt_num(too_short.from.y),
                            fmt_num(too_short.to.x),
                            fmt_num(too_short.to.y),
                            fmt_num(too_short.len),
                            fmt_num(too_short.need),
                        ),
                    })
                }
            }
        }
        Item::Line { pts, closed, style }
    }
}

/// `corner=` as it was written: one number for every corner, or one per corner.
///
/// TikZ spells the second case by switching the option on and off partway along
/// a path — `[rounded corners=10pt] … [sharp corners] … [rounded corners=5pt]`.
/// An option that comes and goes between two points has no home in a statement
/// that is one line of the file, so the same drawing is said by listing the
/// numbers: the n-th one is the n-th corner the path reaches, and a `0` is
/// TikZ's `sharp corners` at that corner.
#[derive(Clone, Debug, PartialEq)]
enum Corners {
    /// The same inset at every corner: the common case, and the only one a
    /// shape whose corners are alike (`rect`) can take.
    All(f32),
    /// One inset per corner, in the order the path reaches them.
    Each(Vec<f32>),
}

impl Corners {
    /// Whether any corner asks to be rounded at all.
    fn asked(&self) -> bool {
        match self {
            Corners::All(d) => *d > 0.0,
            Corners::Each(v) => v.iter().any(|d| *d > 0.0),
        }
    }

    /// One inset per **vertex**, ends included, or `None` when the list does
    /// not have one number for each corner.
    ///
    /// The ends of an open path are not corners, so an open four-point line
    /// takes two numbers and a closed one takes four. The ends keep a zero so
    /// that the geometry can index by vertex without asking which case it is in.
    fn per_vertex(&self, n: usize, closed: bool) -> Option<Vec<f32>> {
        match self {
            Corners::All(d) => (n >= 2).then(|| vec![*d; n]),
            Corners::Each(v) if closed && v.len() == n => Some(v.clone()),
            Corners::Each(v) if !closed && n >= 2 && v.len() == n - 2 => {
                let mut insets = Vec::with_capacity(n);
                insets.push(0.0);
                insets.extend_from_slice(v);
                insets.push(0.0);
                Some(insets)
            }
            Corners::Each(_) => None,
        }
    }
}

/// How many corners a polyline of `n` points has.
fn corner_count(n: usize, closed: bool) -> usize {
    if closed { n } else { n.saturating_sub(2) }
}

/// The numbers a `corner=` value holds, however the parser had to spell them.
///
/// One number is a list of one; two are a `Pair`, or the `Coord::Abs` a bracket
/// of two numbers becomes; three or more are a `List`. Nothing else is a list,
/// and the caller decides whether the count fits the path.
fn numbers_of(v: &Value) -> Option<Vec<f32>> {
    match v {
        Value::Num(n) => Some(vec![*n as f32]),
        Value::Pair(a, b) => Some(vec![*a, *b]),
        Value::List(v) => Some(v.clone()),
        Value::Coord(Coord::Abs(a, b)) => Some(vec![*a, *b]),
        _ => None,
    }
}

/// Where a statement is being read: its frame, the line to blame, and whether
/// this is the pass that may speak.
///
/// A box is built twice — once to give its name a place, once to draw it — and
/// the two passes differ in exactly these three things.
#[derive(Clone, Copy)]
struct At {
    xf: Xf,
    line: u32,
    quiet: bool,
}

impl At {
    /// The collect pass: no frame to blame and nothing to say.
    fn collecting(xf: Xf) -> At {
        At {
            xf,
            line: 0,
            quiet: true,
        }
    }

    /// The writer: the statement's own line, and a voice.
    fn writing(xf: Xf, line: u32) -> At {
        At {
            xf,
            line,
            quiet: false,
        }
    }
}

/// What one side of a `meet` is.
///
/// Two things can be crossed, and both of them are already in a table: a round
/// `Place` has a centre and a radius, and a stroke with `name=` is in the path
/// table. The box and the point are named only to say why they are neither.
enum Crossable {
    /// A circle, as the rim sees itself.
    Rim {
        /// Middle, in world space.
        center: P,
        /// Radius, in world space.
        radius: f32,
    },
    /// A named stroke, to walk segment by segment.
    Stroke(geom::Path),
}

/// The three keys that describe a box's geometry, already read.
///
/// `size=` and `pad=` are lengths; `hang` is where the box's anchor sits, as a
/// multiple of each half-side. Both passes need the same three numbers, so they
/// are read once here and passed on rather than re-read (`docs/DESIGN.md`).
#[derive(Clone, Copy)]
struct BoxKeys {
    size: Option<(f32, f32)>,
    hang: Option<Hang>,
    pad: Option<f32>,
    /// How far outside the written border the anchors sit: TikZ's `outer sep`,
    /// a length of ink.
    outer: Option<f32>,
    /// The frame the shape's words need, if it holds any (`docs/DESIGN.md`).
    node: Option<(f32, f32)>,
    /// TikZ's `minimum size`: a floor under both sides of the frame, not a size.
    min: Option<f32>,
    /// `minimum width` / `minimum height`: the same floor on one side only.
    minw: Option<f32>,
    minh: Option<f32>,
    /// `borderrotate=`: the border's own angle, which moves the border and
    /// leaves the words where they are. Only a polygon has one.
    border: Option<f32>,
    /// Where the words' baseline and their mid-line sit, as distances above the
    /// middle of the frame. Both `0.0` for a shape with no words.
    lines: Lines,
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
enum Hang {
    /// A compass word: a multiple of each half-side.
    Corner(f32, f32),
    /// `base`, `base_west` or `base_east`: the multiple along the width, with
    /// the height read off the box.
    Base(f32),
    /// `mid`, `mid_west` or `mid_east`: the same, one line higher.
    Mid(f32),
}

impl BoxKeys {
    /// The floor under the frame's width, and under its height. `min=` is
    /// TikZ's `minimum size`, one number for both sides; the two per-side keys
    /// ask for a taller or a wider box without moving the other side, which is
    /// what `node[minimum height=1cm]` means.
    fn floor_w(&self) -> f32 {
        self.min.unwrap_or(0.0).max(self.minw.unwrap_or(0.0))
    }

    fn floor_h(&self) -> f32 {
        self.min.unwrap_or(0.0).max(self.minh.unwrap_or(0.0))
    }

    /// Whether any floor was written. `size=` and a floor answer the same
    /// question twice, so one of them has to be refused.
    fn has_floor(&self) -> bool {
        self.min.is_some() || self.minw.is_some() || self.minh.is_some()
    }

    /// The anchor a box hangs by, as a multiple of each half-side, for a frame
    /// `h` tall. A word that names a line — `base` or `mid` — keeps its distance
    /// from the middle whatever the frame's height turns out to be; that is what
    /// hanging by it means, and why the height has to wait until now.
    fn hang_pair(&self, h: f32) -> (f32, f32) {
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
fn anchor_pair(word: &str) -> Option<(Anchor, VAlign)> {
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
const ANCHORS_TEXT: [&str; 15] = [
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

impl MarkLook {
    /// How far a `pin=` sets its words from the border when the statement says
    /// nothing: TikZ's `pin distance` is `3ex`
    /// (`pgfmanual-en-tikz-shapes.tex:2323`), three x-heights of the font the
    /// words are set in.
    fn default_pin_gap(self, font: &Font) -> f32 {
        3.0 * self.face.x_height(font) * self.size
    }
}

/// Where a `label=` / `pin=` puts its words.
#[derive(Clone, Copy)]
enum Seat {
    /// A ray at this angle, in the shape's own frame: the border point is where
    /// the ray leaves, which is TikZ's `node.60`.
    Ray(f32),
    /// One of the shape's named anchors, with the angle that names the same
    /// place. `north` is the middle of the top side, `north_east` the corner of
    /// a box — the same points `(a.north)` and `(a.north_east)` read.
    Word(&'static str, f32),
    /// The middle: TikZ's `label=center:…`, which writes on top of the node.
    Center,
}

/// The place word a mark may be written with, as the anchor and its angle.
///
/// TikZ replaces `above`, `below`, `left`, `right` and the four corners with
/// `90`, `270`, `180`, `0`, `135`, … before it reads the place
/// (`pgfmanual-en-tikz-shapes.tex:2168`); here the words are the compass ones a
/// coordinate already uses, so the manual's `above` is written `north`.
fn seat_word(word: &str) -> Option<Seat> {
    Some(match word {
        "center" => Seat::Center,
        "north" => Seat::Word("north", 90.0),
        "south" => Seat::Word("south", 270.0),
        "east" => Seat::Word("east", 0.0),
        "west" => Seat::Word("west", 180.0),
        "north_east" => Seat::Word("north_east", 45.0),
        "north_west" => Seat::Word("north_west", 135.0),
        "south_east" => Seat::Word("south_east", 315.0),
        "south_west" => Seat::Word("south_west", 225.0),
        _ => return None,
    })
}

/// The place, the words and the options of one `label=` / `pin=` key.
struct Mark {
    /// Where the words sit on the shape.
    seat: Seat,
    /// What they say.
    words: String,
    /// The keys written in front of the place, `[red]` and its neighbours.
    opts: Vec<Key>,
}

/// The place and the words of one `label=` / `pin=` key.
///
/// Three forms are read: a place and a string (`north:"A"`, `60:"q"`), a string
/// alone (`"A"`), which is TikZ's default position, above (`north`), and either
/// of those behind a list of options (`[red]north:"A"`).
fn mark_value(k: &Key) -> Result<Mark, String> {
    let Some(value) = &k.value else {
        return Err(format!(
            "`{}` 要一个位置和一段字：写成 `north:\"A\"` 或 `60:\"A\"`",
            k.name
        ));
    };
    let (opts, value): (Vec<Key>, &Value) = match value {
        Value::Opts(opts, rest) => (opts.clone(), rest),
        other => (Vec::new(), other),
    };
    // TikZ's `label=$s$` names no place: the default is above.
    if let Value::Str(words) = value {
        return Ok(Mark {
            seat: Seat::Word("north", 90.0),
            words: words.clone(),
            opts,
        });
    }
    let Value::Beside(at, text) = value else {
        return Err(format!(
            "`{}` 要一个位置和一段字：写成 `north:\"A\"` 或 `60:\"A\"`",
            k.name
        ));
    };
    let seat = match &**at {
        Value::Num(deg) => Seat::Ray(*deg as f32),
        Value::Ident(word) => seat_word(word).ok_or_else(|| {
            format!(
                "`{}` 的位置收 0–360 的角度或九个方位名（手册的 `above` 在这里是 \
                 `north`），`{word}` 不是",
                k.name
            )
        })?,
        _ => {
            return Err(format!("`{}` 的冒号前面要一个角度或方位名", k.name));
        }
    };
    let Value::Str(words) = &**text else {
        return Err(format!("`{}` 的冒号后面要一个引号里的字符串", k.name));
    };
    Ok(Mark {
        seat,
        words: words.clone(),
        opts,
    })
}

/// Which side of its own box a label turns to the shape, for a mark pushed out
/// at `deg`.
///
/// TikZ's rule (`pgfmanual-en-tikz-shapes.tex:2241`): a place within two degrees
/// of a major direction takes that direction's side — `0°` faces `west`, `90°`
/// `south` — and every place between two of them takes the corner between, so
/// `30°` is `south_west` and `110°` `south_east`. The two-degree window is what
/// makes `label=2` and `label=3` land differently, the "jump" the manual warns
/// about; the printed figure at page 251 shows it.
///
/// `\tikz@compute@direction` (`tikz.code.tex:916`) cuts its sectors at whole
/// numbers `4`, `87`, `94`, …, one degree looser than the prose on each side.
/// The prose and the picture agree with each other and not with that table, and
/// a reader is taught the window, so the window is what is written here.
fn face_away(deg: f32) -> &'static str {
    let d = deg.rem_euclid(360.0);
    // The window is closed at both ends and wraps at 0: 358° is `west` too.
    let near = |major: f32| {
        let apart = (d - major).abs();
        apart <= 2.0 || apart >= 358.0
    };
    if near(0.0) {
        "west"
    } else if near(90.0) {
        "south"
    } else if near(180.0) {
        "east"
    } else if near(270.0) {
        "north"
    } else if d < 90.0 {
        "south_west"
    } else if d < 180.0 {
        "south_east"
    } else if d < 270.0 {
        "north_east"
    } else {
        "north_west"
    }
}

/// How a shape's marks are set: the same face, size, cut and colour as the
/// words inside the shape, because a label belongs to the node it hangs on.
#[derive(Clone, Copy)]
struct MarkLook {
    size: f32,
    face: Face,
    cut: Cut,
    color: Rgba,
    /// `labeldistance=`: how far a label's words sit from the border.
    label_gap: f32,
    /// `pindistance=`: the same for a pin's words, `3ex` unless written.
    pin_gap: f32,
}

/// What one mark's own options say — TikZ's `label={[red]above:X}`.
///
/// Empty for a mark written without them, which is most of them; every field
/// then answers "as the statement says".
#[derive(Default)]
struct MarkOpts {
    /// The words' ink, from a bare palette word or `color=`.
    color: Option<Rgba>,
    /// Which side of its own box the words turn to the shape. TikZ's
    /// `label={[below]180:…}` sets it with a placement key; here it is the
    /// same `anchor=` a `text` reads.
    anchor: Option<(Anchor, VAlign)>,
    /// A name for the words' box, so `(名字.north)` reads where they sit.
    name: Option<String>,
    /// `pindistance=`: this pin's own reach.
    gap: Option<f32>,
    /// `pinedge={…}`: the look of the line the pin hangs by, and how much of
    /// its near end `shorten=` leaves out.
    edge: Option<(Style, f32)>,
    /// `pinedge={snake prelength=…}`: replace the hairline with PGF's sinusoidal
    /// `snake` decoration. The number is the straight lead before the first
    /// wave; `None` leaves the line straight.
    snake: Option<f32>,
    /// `draw`: the width of the frame round the words. A mark is a node in
    /// TikZ, and a node's `draw` strokes its own border — the words plus
    /// `inner sep` on every side (`pgfmoduleshapes.code.tex:888-889`).
    frame: Option<f32>,
    /// `inset=`: the gap between the words and that frame, in place of a third
    /// of the type size.
    inset: Option<f32>,
    /// `absolute`: the place is an angle on the paper rather than one in the
    /// shape's own frame (`tikz.code.tex:778-785`).
    absolute: bool,
}

/// The ink of a pin's hairline. TikZ's `every pin edge` is `help lines`, which
/// is `gray` (`tikz.code.tex:1559`); this palette's gray is the dim text ink.
fn text_dim() -> Rgba {
    palette::get("text_dim").unwrap_or_else(palette::text)
}

/// The words a box may hang by: the nine compass words, and the three that name
/// a baseline. One table for both, so `anchor=base_west` and `(a.base_west)`
/// cannot drift apart.
fn hang_word(word: &str) -> Option<Hang> {
    if let Some(sx) = Shape::base_sign(word) {
        return Some(Hang::Base(sx));
    }
    if let Some(sx) = Shape::mid_sign(word) {
        return Some(Hang::Mid(sx));
    }
    Shape::sign(word).map(|(sx, sy)| Hang::Corner(sx, sy))
}

/// The ink one item puts on the page.
///
/// Two parts: the shape itself, and the arrow tips that hang on its ends. A tip
/// is a shape of its own — it is drawn beyond the end the path gave up, and a
/// path with `stroke=none` draws nothing but its tips — so the box has to take
/// it in as well.
pub(crate) fn item_bounds(item: &Item, font: &Font) -> Option<Bounds> {
    let shape = shape_bounds(item, font);
    let heads = item.style().and_then(|s| arrow_bounds(item, s));
    match (shape, heads) {
        (Some(a), Some(b)) => Some(Bounds {
            min: P::new(a.min.x.min(b.min.x), a.min.y.min(b.min.y)),
            max: P::new(a.max.x.max(b.max.x), a.max.y.max(b.max.y)),
        }),
        (a, b) => a.or(b),
    }
}

/// The ink the tips on this item's ends add, or `None` when it wears none.
///
/// A tip sits beyond the end of the path it hangs on, and an open one is drawn
/// as an outline half a pen wide; both of those reach outside the path. The
/// tips are placed by [`tips::seats`] and shaped by [`tips::placed`], the same
/// two calls the writer makes, so what is drawn and what is measured cannot
/// drift apart.
fn arrow_bounds(item: &Item, style: &Style) -> Option<Bounds> {
    if matches!(style.arrow, Arrow::No) {
        return None;
    }
    let path = geom::resolve(item)?;
    let total = geom::length(&path);
    if !style.heads_drawn(total) {
        return None;
    }
    let ends = geom::arrow_ends(&path)?;
    let (start, end) = if total > 0.0 {
        tips::shortening(&style.heads, style.arrow, style.width)
    } else {
        (0.0, 0.0)
    };
    let mut b: Option<Bounds> = None;
    for (which, end, cut) in [
        (Arrow::End, ends.end, end),
        (Arrow::Start, ends.start, start),
    ] {
        if !matches!(style.arrow, Arrow::Both) && style.arrow != which {
            continue;
        }
        for (tip, seat) in tips::seats(&path, end, which, cut, style) {
            if let Some(ink) = tip_bounds(&tip, seat, style) {
                b = Some(match b {
                    Some(v) => Bounds {
                        min: P::new(v.min.x.min(ink.min.x), v.min.y.min(ink.min.y)),
                        max: P::new(v.max.x.max(ink.max.x), v.max.y.max(ink.max.y)),
                    },
                    None => ink,
                });
            }
        }
    }
    b
}

/// One tip's own box: its outline, and half the pen that draws it.
///
/// The outline is read through its control points, which is what the writer
/// turns into a cubic — a curve stays inside the hull of those points, so the
/// box is a little larger than the ink and never smaller.
fn tip_bounds(tip: &Tip, seat: tips::Seat, style: &Style) -> Option<Bounds> {
    let mut b: Option<Bounds> = None;
    for cmd in tips::placed(tip, seat, style) {
        let mut add = |p: P| match &mut b {
            Some(v) => v.include(p),
            None => b = Some(Bounds::point(p)),
        };
        match cmd {
            tips::Placed::Move(p) | tips::Placed::Line(p) => add(p),
            tips::Placed::Curve(a, c, p) => {
                add(a);
                add(c);
                add(p);
            }
            tips::Placed::Close => {}
        }
    }
    b.map(|v| v.grow(tips::pen(tip, style).unwrap_or(0.0) * 0.5))
}

/// The box of one item's ink, without the tips on its ends.
///
/// A path with nothing to paint is no ink, and therefore no paper: PGF counts
/// a path into the picture's box when it is *used*, so one that is only walked
/// leaves the box where it was (`pgfcorepathusage.code.tex:121-127`). That is
/// what makes a figure whose only ink is a tip as small as the tip.
fn shape_bounds(item: &Item, font: &Font) -> Option<Bounds> {
    let blank = item
        .style()
        .is_some_and(|s| s.stroke.is_none() && s.fill.is_none() && s.shadow.is_none());
    if blank {
        return None;
    }
    geometry_bounds(item, font)
}

/// The box of one item's geometry, whether or not anything is painted on it.
///
/// Only a clip's region is read this way: a window that is not drawn is still a
/// window, and the part of the drawing it shows has to be cut at its edge.
fn geometry_bounds(item: &Item, font: &Font) -> Option<Bounds> {
    match item {
        // A window is as big as the window, not as big as what shows through it:
        // PGF stops counting the picture's size the moment a path is used as a
        // clip (`basiclayer/pgfcorepathusage.code.tex:172`), so everything inside
        // adds nothing and the region's own geometry is what is left. Page 187
        // measures it: that example's clipping circle is 2cm across, is never
        // drawn, and the picture is still 2cm square — while the visible lens is
        // 1cm wide.
        Item::Clip { region, .. } => geometry_bounds(region, font),
        Item::Line { pts, style, .. } => {
            let mut b = Bounds::point(pts.first().copied().unwrap_or(P::new(0.0, 0.0)));
            for p in pts {
                b.include(*p);
            }
            Some(b.grow(style.edge()))
        }
        Item::Curve {
            p0,
            c1,
            c2,
            p3,
            style,
        } => {
            let mut b = Bounds::point(*p0);
            for i in 0..=16 {
                let t = i as f32 / 16.0;
                let q = bezier(*p0, *c1, *c2, *p3, t);
                b.include(q);
            }
            Some(b.grow(style.edge()))
        }
        Item::Arc {
            center,
            r,
            from,
            to,
            style,
        } => {
            let mut b = Bounds::point(*center);
            for i in 0..=24 {
                let a = (from + (to - from) * i as f32 / 24.0).to_radians();
                b.include(P::new(center.x + r * a.cos(), center.y + r * a.sin()));
            }
            Some(b.grow(style.edge()))
        }
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            style,
        } => {
            // The centre is *not* part of the shape, so it must not widen the
            // box: a wedge on the right of the origin has its left edge at
            // `inner`, not at 0.
            let at = |degrees: f32, r: f32| {
                let a = degrees.to_radians();
                P::new(center.x + r * a.cos(), center.y + r * a.sin())
            };
            let mut b = Bounds::point(at(*from, *inner));
            for i in 0..=24 {
                let degrees = from + (to - from) * i as f32 / 24.0;
                for r in [inner, outer] {
                    b.include(at(degrees, *r));
                }
            }
            Some(b.grow(style.edge()))
        }
        Item::Rect {
            min, max, style, ..
        } => Some(
            Bounds {
                min: *min,
                max: *max,
            }
            .grow(style.edge()),
        ),
        Item::Path { subpaths, style } => {
            // A corner cuts *inside* the polyline it came from, so the box of
            // the vertices still holds the curve — what has to be added is the
            // control points' reach, which `bezier` samples answer.
            let mut b: Option<Bounds> = None;
            for sub in subpaths {
                let mut at = sub.start;
                b = Some(match b {
                    Some(mut b) => {
                        b.include(at);
                        b
                    }
                    None => Bounds::point(at),
                });
                for seg in &sub.segs {
                    match seg {
                        Seg::Line(to) => {
                            b.as_mut().expect("seeded").include(*to);
                            at = *to;
                        }
                        Seg::Curve { c1, c2, to } => {
                            for i in 0..=16 {
                                let p = bezier(at, *c1, *c2, *to, i as f32 / 16.0);
                                b.as_mut().expect("seeded").include(p);
                            }
                            at = *to;
                        }
                    }
                }
            }
            Some(b?.grow(style.edge()))
        }
        Item::Circle {
            center, r, style, ..
        } => Some(
            Bounds {
                min: P::new(center.x - r, center.y - r),
                max: P::new(center.x + r, center.y + r),
            }
            .grow(style.edge()),
        ),
        Item::Ellipse {
            center,
            rx,
            ry,
            style,
            ..
        } => Some(
            Bounds {
                min: P::new(center.x - rx, center.y - ry),
                max: P::new(center.x + rx, center.y + ry),
            }
            .grow(style.edge()),
        ),
        Item::Text { rotate, .. } => words_box(item, font).map(|b| turned(b, *rotate)),
        Item::Math { .. } => words_box(item, font),
        Item::Point { pos, dot: true, .. } => Some(Bounds {
            min: P::new(pos.x - 2.0, pos.y - 2.0),
            max: P::new(pos.x + 2.0, pos.y + 2.0),
        }),
        Item::Point { .. } => None,
    }
}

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
struct Node {
    /// The words every node has: TikZ's `text` part, which sits in the upper
    /// half when the shape is split.
    upper: Part,
    /// The other half of a split shape — `circle … split` — where TikZ's
    /// `\nodepart{lower}` puts its words. `None` for a node of one part.
    lower: Option<Part>,
    /// `inner sep`, on every side. One number for the whole node: TikZ has one
    /// `inner sep` too, and the two halves are separated by it, not by a number
    /// of their own.
    inset: f32,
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
    fn frame(&self) -> (f32, f32) {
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
    fn lines(&self, font: &Font) -> Lines {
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
struct Part {
    body: NodeBody,
    /// The cut the words are set in. TikZ says this in the style (`font=\itshape`);
    /// a shape here says it as a key, because the shape has no font of its own.
    cut: Cut,
    /// Which edge of the ink box the lines are set against.
    align: Align,
    /// The ink's box, measured from the baseline: what the shape has to hold.
    ///
    /// `up` and `down` are the words' own box until `textheight=` or
    /// `textdepth=` writes one; a written number replaces the measured one
    /// whole, line gaps included, because it is the author's claim about the
    /// box and not a floor under it (`minh=` is the floor).
    w: f32,
    up: f32,
    down: f32,
    /// The type size the box was measured at.
    size: f32,
    /// Which face the box was measured in. A formula keeps it too: its letters
    /// come from the engine's own faces, but `ex` — what `mid` is half of — is
    /// the surrounding text's, as it is in TeX.
    face: Face,
    color: Rgba,
}

/// A node's words. Two variants because the language has two kinds of run
/// everywhere else — `text` and `math` are separate statements — and a node that
/// took only one would be a third spelling of "put words here".
enum NodeBody {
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
struct LabelLine {
    text: String,
    w: f32,
    /// Whether this line ends where the column ran out — a break this compiler
    /// made, with more of the same paragraph below it. TikZ's `justify` reaches
    /// exactly these lines: the last line of a paragraph, and every line the
    /// author ended with `\\`, keep their ragged right border (TeX gives those
    /// two an infinite stretch at the end, so the glue between words never
    /// stretches).
    broken: bool,
}

/// What setting one justified line needs: the column it has to reach, and the
/// type it is set in.
///
/// The rest of the block's numbers — the baseline, the line gaps — are the same
/// for every line and already spent by the time a word is placed.
#[derive(Clone, Copy)]
struct Justified {
    column: f32,
    size: f32,
    face: Face,
    cut: Cut,
    color: Rgba,
}

/// Which edge of a box's ink the lines are set against — TikZ's `align`, without
/// the values that only change how a *broken* right border looks (`flush left`
/// and its two siblings say the same thing here: the breaks are the same, and
/// the border left over is ragged either way).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Align {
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
fn box_side(keys: &mut Keys, name: &str, note: &mut Vec<Diag>) -> Option<f32> {
    let k = keys.take(name)?;
    let what = if name == "textheight" {
        "高度"
    } else {
        "深度"
    };
    match k.value {
        Some(Value::Num(n)) if n >= 0.0 => Some(n as f32),
        Some(Value::Num(_)) => {
            note.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("`{name}=` 不能是负数：它是字盒的{what}"),
            });
            None
        }
        _ => {
            note.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("`{name}=` 要一个数：它是字盒的{what}"),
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
struct TextLook {
    size: f32,
    cut: Cut,
    face: Face,
    color: Rgba,
    align: Align,
    textwidth: Option<f32>,
    textheight: Option<f32>,
    textdepth: Option<f32>,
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
fn node_in(items: &[Key], font: &Font, note: &mut Vec<Diag>) -> Option<Node> {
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
            msg: "`split` 要两段字：上半段写 `text=` / `math=`，下半段写 `lower=` / \
                  `lowermath=`"
                .into(),
        });
        return None;
    }
    if !split && lower_given {
        let at = lower.as_ref().or(lowermath.as_ref());
        note.push(Diag {
            line: at.map_or(1, |k| k.line),
            col: at.map_or(1, |k| k.col),
            msg: "`lower=` / `lowermath=` 是拆开形状的下半段：只有 `circle … split` 有\
                  两段字"
                .into(),
        });
        return None;
    }
    if !upper_given {
        if let Some(k) = keys.take("inset") {
            note.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`inset=` 是字到边框的距离：这个形状里没有字".into(),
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
                    msg: format!("`{name}=` 是字盒的高与深：这个形状里没有字"),
                });
            }
        }
        return None;
    }
    let size = keys.num("font", note).unwrap_or(12.0);
    let color = keys
        .color("color", note)
        .flatten()
        .unwrap_or(Rgba::rgb(0.95, 0.97, 1.0));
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
                        msg: "`align=` 收 `left` `center` `right` `justify`：几行字靠哪一边"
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
            Some(Value::Num(n)) if n > 0.0 => Some(n as f32),
            Some(Value::Num(_)) => {
                note.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`textwidth=` 要一个正数：它是这一列排多宽".into(),
                });
                return None;
            }
            _ => {
                note.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`textwidth=` 要一个数".into(),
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
            size: keys.num("lowerfont", note).unwrap_or(look.size),
            cut: keys.cut_named("lowercut", note).unwrap_or(look.cut),
            face: keys.face_named("lowerface", note).unwrap_or(look.face),
            color: keys
                .color("lowercolor", note)
                .flatten()
                .unwrap_or(look.color),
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
fn part_in(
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
            msg: format!("`{text_name}=` 与 `{math_name}=` 只能写一个：一段只装一段字"),
        });
        return None;
    }
    if let Some(k) = text {
        let Some(Value::Str(body)) = k.value else {
            note.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("`{text_name}=` 要一个引号里的字符串"),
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
                                    "`textwidth=` 放不下 `{word}`：它要 {w:.1}，这一列只有 {width:.1}"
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
        unreachable!("两种写法都没有的话上面已经返回了")
    };
    if textwidth.is_some() {
        note.push(Diag {
            line: k.line,
            col: k.col,
            msg: format!(
                "`textwidth=` 只管 `{text_name}=`：公式的宽度由排版引擎算，不折行"
            ),
        });
        return None;
    }
    let Some(Value::Str(latex)) = k.value else {
        note.push(Diag {
            line: k.line,
            col: k.col,
            msg: format!("`{math_name}=` 要一个引号里的字符串"),
        });
        return None;
    };
    // A node's formula is set the way TikZ sets node text: text style, never
    // display — a display formula is taller than the line it sits in.
    if cut != Cut::Plain {
        note.push(Diag {
            line: k.line,
            col: k.col,
            msg: "`cut=` 只管 `text=`：公式里哪个字母斜，由公式自己决定".into(),
        });
        return None;
    }
    if align != Align::Center {
        note.push(Diag {
            line: k.line,
            col: k.col,
            msg: "`align=` 只管 `text=`：一个公式是一行，没有哪一边可对齐".into(),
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
                msg: format!("`{math_name}=` 排不出来：{why}"),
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
fn wrap_line(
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
        while let Some(rest) = line[start..].strip_prefix(' ') {
            start = line.len() - rest.len();
        }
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
            let next = line[end..].chars().next().unwrap_or(' ');
            if may_break(ch, next) {
                best = Some(end);
            }
        }
        let Some(end) = best else {
            // Not one atom fits: name the first one and what it asks for.
            let mut stop = start;
            for ch in line[start..].chars() {
                stop += ch.len_utf8();
                if stop < line.len() {
                    let next = line[stop..].chars().next().unwrap_or(' ');
                    if ch.is_whitespace()
                        || next.is_whitespace()
                        || is_cjk(ch)
                        || is_cjk(next)
                    {
                        break;
                    }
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
fn edge(align: Align, w: f32) -> (f32, Anchor) {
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
fn stretches(line: &str) -> bool {
    line.split(' ').filter(|word| !word.is_empty()).count() > 1
}

/// Whether a line may end after `a` and begin again at `b`.
fn may_break(a: char, b: char) -> bool {
    if a.is_whitespace() || b.is_whitespace() {
        // One gap between words, never a line break inside it.
        return !(a.is_whitespace() && b.is_whitespace());
    }
    if a == '-' {
        return b != '-';
    }
    if !(is_cjk(a) || is_cjk(b)) {
        return false;
    }
    !NO_BREAK_AFTER.contains(&a) && !NO_BREAK_BEFORE.contains(&b)
}

/// A character Chinese type sets without spaces between its neighbours.
fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x2E80..=0x9FFF | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFFEF
    )
}

/// Punctuation that may not start a line.
const NO_BREAK_BEFORE: &[char] = &[
    '，', '。', '、', '；', '：', '？', '！', '）', '」', '』', '》', '〉', '】', '”',
    '’', ',', '.', ';', ':', '?', '!', ')', ']', '}', '%',
];

/// Punctuation that may not end a line.
const NO_BREAK_AFTER: &[char] =
    &['（', '「', '『', '《', '〈', '【', '“', '‘', '(', '[', '{'];

/// A line of type's own ground (`bg=`), in the words the box needs.
///
/// `up`/`down` are the ink's reach from the baseline, already in pixels: a run
/// gets them from the font table, a formula from the typesetter's measured box.
/// `turn` is the run's angle, carried so the patch can refuse to be built under
/// a run that no longer sits square on it.
struct Patch {
    w: f32,
    up: f32,
    down: f32,
    anchor: Anchor,
    inset: f32,
    color: Rgba,
    turn: f32,
}

fn anchor_span(x: f32, w: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + w),
        Anchor::Center => (x - w * 0.5, x + w * 0.5),
        Anchor::East => (x - w, x),
    }
}

/// The unit vector from `from` to `to`, and `(0, 0)` when they are one point.
fn toward(from: P, to: P) -> (f32, f32) {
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
fn inward(anchor: Anchor) -> f32 {
    match anchor {
        Anchor::West => 1.0,
        Anchor::East => -1.0,
        Anchor::Center => 0.0,
    }
}

/// The same for the vertical side. A frame's border is its em box, so `base`
/// and `mid` — which sit inside that box rather than on an edge of it — have
/// nowhere to move to.
fn inward_y(valign: VAlign) -> f32 {
    match valign {
        VAlign::North => -1.0,
        VAlign::South => 1.0,
        VAlign::Center | VAlign::Base | VAlign::Mid => 0.0,
    }
}

/// The box a run or a formula occupies, before any turn.
///
/// A mark's `draw` strokes this box grown by `inset`, and `name=` hands the same
/// box out, so the two readers measure the words in one place.
fn words_box(item: &Item, font: &Font) -> Option<Bounds> {
    match item {
        Item::Text {
            pos,
            anchor,
            text,
            size,
            face,
            cut,
            ..
        } => {
            let w = face.width(font, *cut, text, *size);
            let (x0, x1) = anchor_span(pos.x, w, *anchor);
            // The em box, not the ink: a figure reserves room for the font,
            // which leaves a little air above a Latin capital and none above
            // an ideograph.
            Some(Bounds {
                min: P::new(x0, pos.y - face.descent(font) * size),
                max: P::new(x1, pos.y + face.ascent(font) * size),
            })
        }
        Item::Math {
            pos,
            anchor,
            metrics,
            ..
        } => {
            let (x0, x1) = anchor_span(pos.x, metrics.width, *anchor);
            Some(Bounds {
                min: P::new(x0, pos.y - metrics.descent),
                max: P::new(x1, pos.y + metrics.ascent),
            })
        }
        _ => None,
    }
}

/// A mark's frame, turned with the picture the way its words are.
///
/// A `rect` is axis-aligned, so only a frame with nothing to turn is one; a
/// frame inside a turned `group` is four corners joined, which is the same
/// stroke and the same turn the words get.
fn framed(b: Bounds, turn: f32, style: Style) -> Item {
    if turn == 0.0 {
        return Item::Rect {
            min: b.min,
            max: b.max,
            radius: 0.0,
            style,
        };
    }
    let middle = P::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
    let (sin, cos) = turn.to_radians().sin_cos();
    let at = |p: P| {
        let (dx, dy) = (p.x - middle.x, p.y - middle.y);
        P::new(
            middle.x + dx * cos - dy * sin,
            middle.y + dx * sin + dy * cos,
        )
    };
    Item::Line {
        pts: vec![
            at(b.min),
            at(P::new(b.max.x, b.min.y)),
            at(b.max),
            at(P::new(b.min.x, b.max.y)),
        ],
        closed: true,
        style,
    }
}

/// `(30:60)`: degrees counterclockwise from `+x`, on a canvas where y points up.
/// No unit conversion, because the language has one unit — a radius of `60` is
/// the same sixty pixels as a `60` in a pair, and `1cm` was always `60` here.
/// A named shape as a clip region.
///
/// A box is written as four corners rather than as a `rect`, because a `rect` is
/// axis-aligned and a box inside a turned group is not. A circle stays a circle:
/// the group's scale is uniform, so one radius still describes it. An ellipse
/// whose axes have been turned is the one case the items cannot say — an
/// `ellipse` item is upright — so it is refused instead of drawn flat.
fn region_of_shape(shape: &Shape) -> Result<Item, String> {
    let c = shape.center;
    let (ux, uy) = shape.u;
    let (vx, vy) = shape.v;
    let style = mask_style();
    let flat = 1e-3;
    match shape.kind {
        ShapeKind::Box => {
            let corner = |su: f32, sv: f32| {
                P::new(c.x + su * ux + sv * vx, c.y + su * uy + sv * vy)
            };
            Ok(Item::Line {
                pts: vec![
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                closed: true,
                style,
            })
        }
        ShapeKind::Diamond
        | ShapeKind::Triangle
        | ShapeKind::Dart
        | ShapeKind::Trapezium => Ok(Item::Line {
            pts: shape.outline(),
            closed: true,
            style,
        }),
        ShapeKind::Circle => Ok(Item::Circle {
            center: c,
            r: ux.hypot(uy),
            style,
        }),
        ShapeKind::Ellipse => {
            // `u` is the half axis drawn along the shape's own x. Upright means
            // it is horizontal; a quarter turn swaps the two, which is still an
            // ellipse, just with the radii the other way round.
            let (rx, ry) = if uy.abs() <= flat {
                (ux.abs(), vy.abs())
            } else if ux.abs() <= flat {
                (vx.abs(), uy.abs())
            } else {
                return Err("它转过一个角，而裁切的椭圆只能是不歪的".to_string());
            };
            Ok(Item::Ellipse {
                center: c,
                rx,
                ry,
                style,
            })
        }
    }
}

/// A named path as a clip region.
///
/// The path is closed whether or not the statement said `close`: a region is a
/// face. Its segments go into the item as they are, so a clip keeps whatever
/// shape the path has, at the precision the path has.
fn region_of_path(path: &geom::Path) -> Result<Item, String> {
    let style = mask_style();
    let mut end = Vec::with_capacity(path.segs.len());
    let mut straight = Vec::with_capacity(path.segs.len() + 1);
    let mut segs = Vec::with_capacity(path.segs.len());
    for seg in &path.segs {
        match seg {
            geom::Seg::Line { a, b } => {
                if straight.is_empty() {
                    straight.push(*a);
                }
                straight.push(*b);
                end.push(*b);
                segs.push(Seg::Line(*b));
            }
            geom::Seg::Cubic { c1, c2, p3, .. } => {
                straight.clear();
                end.push(*p3);
                segs.push(Seg::Curve {
                    c1: *c1,
                    c2: *c2,
                    to: *p3,
                });
            }
            geom::Seg::Arc { .. } => {
                return Err("它里面有圆弧，裁剪的边还不会走弧线".to_string());
            }
        }
    }
    let Some(first) = path.segs.first() else {
        return Err("它是空的，围不出面".to_string());
    };
    if !end.is_empty() && !straight.is_empty() && straight.len() == path.segs.len() + 1 {
        return Ok(Item::Line {
            pts: straight,
            closed: true,
            style,
        });
    }
    let start = match first {
        geom::Seg::Line { a, .. } => *a,
        geom::Seg::Cubic { p0, .. } => *p0,
        geom::Seg::Arc { .. } => unreachable!("已拒"),
    };
    Ok(Item::path(start, segs, true, style))
}

/// Whether a statement draws exactly one path, so `paths` can take it apart.
///
/// The list is the shapes, not the statements that draw several things: a
/// `grid` is a stack of lines, a `tree` is a tree, a `wedge` is a ring between
/// two arcs, and a `group` is whatever is inside it.
fn draws_one_path(stmt: &Stmt) -> bool {
    matches!(
        stmt,
        Stmt::Line { .. }
            | Stmt::Curve { .. }
            | Stmt::Spline { .. }
            | Stmt::Bend { .. }
            | Stmt::Parabola { .. }
            | Stmt::Brace { .. }
            | Stmt::Arc { .. }
            | Stmt::Rect { .. }
            | Stmt::Circle { .. }
            | Stmt::Ellipse { .. }
            | Stmt::Paths { .. }
    )
}

/// The subpaths one shape contributes to a `paths` block.
///
/// A shape is one subpath, which is the same walk the rest of the compiler
/// reads: `geom::resolve` holds the answer for every kind of item, so nothing
/// here has to know how a circle or a rounded box is built. An arc comes back as
/// the cubics PGF would have handed the renderer (`geom::arc_cubics`).
fn subpaths_of(item: &Item) -> Option<Vec<Subpath>> {
    // A `paths` inside a `paths` is already in the form wanted; going through
    // `resolve` would put its pieces back together and lose the boundaries.
    if let Item::Path { subpaths, .. } = item {
        return Some(subpaths.clone());
    }
    let path = geom::resolve(item)?;
    let mut segs = Vec::new();
    let mut start = None;
    for seg in &path.segs {
        match seg {
            geom::Seg::Line { a, b } => {
                start.get_or_insert(*a);
                segs.push(Seg::Line(*b));
            }
            geom::Seg::Cubic { p0, c1, c2, p3 } => {
                start.get_or_insert(*p0);
                segs.push(Seg::Curve {
                    c1: *c1,
                    c2: *c2,
                    to: *p3,
                });
            }
            geom::Seg::Arc {
                center,
                r,
                from,
                sweep,
            } => {
                for (p0, c1, c2, p3) in geom::arc_cubics(*center, *r, *from, *sweep) {
                    start.get_or_insert(p0);
                    segs.push(Seg::Curve { c1, c2, to: p3 });
                }
            }
        }
    }
    let start = start?;
    Some(vec![Subpath::new(start, segs, path.closed)])
}

/// The style of a region: no ink, and no width to pad a bound with.
///
/// A region is geometry. Its width is zero rather than one because the bounds
/// of a clip are read off its region, and a half-width of pretend ink would
/// make the figure a pixel bigger than the thing it shows.
fn mask_style() -> Style {
    Style {
        stroke: None,
        fill: None,
        width: 0.0,
        ..Style::default()
    }
}

fn polar(angle: f32, radius: f32) -> P {
    let (sin, cos) = angle.to_radians().sin_cos();
    P::new(radius * cos, radius * sin)
}

/// The centre of an `arc` written without `center=`: the stroke before it
/// stopped at `start`, and that point sits on the circle at `from` degrees, so
/// the centre is one radius back along that heading.
///
/// TikZ reads `arc[start angle=…]` the same way — the current point becomes the
/// point at the start angle (`pgfcorepathconstruct.code.tex:276`), which is why
/// its arc examples need no centre at all.
fn arc_center(start: P, r: f32, from: f32) -> P {
    let (sin, cos) = from.to_radians().sin_cos();
    P::new(start.x - r * cos, start.y - r * sin)
}

/// Why a `turn` step could not be taken. The three ways are told apart because
/// they are three different mistakes, and the fix for each is different: add a
/// point, move a point, or write the step.
enum TurnMiss {
    /// Fewer than two points behind it: no segment to turn from.
    Short,
    /// No previous stroke left an end to start from.
    NoEnd,
    /// The segment behind it has no direction, so there is nothing to turn from.
    Flat,
    /// The step was not a pair or a polar.
    Step,
}

impl TurnMiss {
    fn text(self) -> String {
        match self {
            TurnMiss::Short => {
                "`turn` 顺着刚走过那一截的朝向转，所以它前面要有两个点：现在只有这么些"
                    .to_string()
            }
            TurnMiss::NoEnd => {
                "`turn` 读上一条语句末端的朝向，这里没有：它写在 `line` 的第一个点或\
                 `curve` 的第一段控制点上时，前面得是一条留下端点的路径（`rect`、\
                 `circle`、`grid`、文本与 `clip` 组之后都没有）"
                    .to_string()
            }
            TurnMiss::Flat => "`turn` 要转的那一截两端是同一个点，没有朝向".to_string(),
            TurnMiss::Step => {
                "`turn` 的步子写一对数或一个角度，如 `(turn 0: 60)`、`(turn 1, 1)`"
                    .to_string()
            }
        }
    }
}

/// Where a statement stopped and which way it was going, in world space.
///
/// Only an open path with a length has an end. A closed shape comes back to its
/// start, and a grid is many lines at once, so neither can hand one on.
fn carry_of(item: &Item) -> Option<Carry> {
    let path = geom::resolve(item)?;
    if path.closed {
        return None;
    }
    let hit = geom::at(&path, 1.0)?;
    if hit.tangent == (0.0, 0.0) {
        return None;
    }
    Some(Carry {
        end: hit.p,
        dir: hit.tangent,
    })
}

/// `(turn -45: 60)` with the piece arriving at `base` pulling it round: `dir` is
/// that piece's heading in world space, `base` its far end.
///
/// The heading is pulled back into the statement's own frame, and the step is
/// turned there too. Both halves matter: a group's `rotate=` turns the piece and
/// the step by the same angle, so taking the angle of the world piece and then
/// rotating a world-space step by it would apply that angle twice.
fn turned_along(step: &Coord, xf: Xf, dir: (f32, f32), base: P) -> Result<P, TurnMiss> {
    let (x, y) = dir;
    // A direction loses the translation and keeps the turn, so the inverse is
    // the same rotation the point inverse uses, without subtracting `tx, ty`.
    let dx = (x * xf.cos + y * xf.sin) / xf.s;
    let dy = (-x * xf.sin + y * xf.cos) / xf.s;
    if dx.hypot(dy) < 1e-6 {
        return Err(TurnMiss::Flat);
    }
    let local = match step {
        Coord::Abs(x, y) => P::new(*x, *y),
        Coord::Polar { angle, radius } => polar(*angle, *radius),
        _ => return Err(TurnMiss::Step),
    };
    let (sin, cos) = dy.atan2(dx).sin_cos();
    let turned = P::new(local.x * cos - local.y * sin, local.x * sin + local.y * cos);
    let off = xf.vector(turned);
    Ok(P::new(base.x + off.x, base.y + off.y))
}

/// `(turn -45: 60)` as the first point of a `line`: a step in the frame of the
/// statement that just ended.
fn turned_from(step: &Coord, xf: Xf, carry: Option<Carry>) -> Result<P, TurnMiss> {
    match carry {
        Some(carry) => turned_along(step, xf, carry.dir, carry.end),
        None => Err(TurnMiss::NoEnd),
    }
}

/// `(turn -45: 60)` inside one `line`: a step in the frame of the segment that
/// just arrived, whose heading is the chord of the two points before it.
fn turned_at(step: &Coord, xf: Xf, seen: &[P]) -> Result<P, TurnMiss> {
    match seen {
        [.., prev, last] => {
            turned_along(step, xf, (last.x - prev.x, last.y - prev.y), *last)
        }
        _ => Err(TurnMiss::Short),
    }
}

/// The heading a `turn` inside a `curve` reads: the piece arriving at the
/// cubic's first point. Inside one cubic that is the chord of the two points
/// before it; at the curve's own start it is whatever heading the statement
/// before left, since TikZ reads every coordinate of `.. controls (a) .. (b)`
/// before it appends any of them (`pgfmanual-en-tikz-coordinates.tex:1000`).
fn turn_dir(out: &[P], carry: Option<Carry>) -> Option<(f32, f32)> {
    match out {
        [.., prev, last] => Some((last.x - prev.x, last.y - prev.y)),
        _ => carry.map(|c| c.dir),
    }
}

/// `a ! t ! b`, `a ! 1cm ! b`, `a ! 1cm ! 90: b`: a step out from `a` along
/// the ray to `b`.
///
/// A share of the ray needs no direction — half of an empty ray is the same
/// point — so `None` is reserved for the one case that really is undefined: a
/// length along a ray that has none.
///
/// The turn is applied to the ray, not to the result, and the length is read
/// off the unturned ray: `1cm` is a distance whichever way the ray points.
fn along(p: P, to: P, step: parse::Step, turn: Option<f32>) -> Option<P> {
    let (dx, dy) = (to.x - p.x, to.y - p.y);
    let len = (dx * dx + dy * dy).sqrt();
    let (dx, dy) = match turn {
        Some(deg) => {
            let (sin, cos) = deg.to_radians().sin_cos();
            (dx * cos - dy * sin, dx * sin + dy * cos)
        }
        None => (dx, dy),
    };
    let k = match step {
        parse::Step::Part(t) => t,
        parse::Step::Length(d) => {
            if len == 0.0 {
                return None;
            }
            d / len
        }
    };
    Some(P::new(p.x + dx * k, p.y + dy * k))
}

/// The foot of the perpendicular from `through` on the line `p`–`onto`.
///
/// The line, not the segment: TikZ's `($(b)!(a)!(c)$)` drops it on the line
/// through the two points, so a foot beyond an end is an answer, not an error.
/// `None` only when the two points that name the line are the same point.
fn foot(p: P, through: P, onto: P) -> Option<P> {
    let (dx, dy) = (onto.x - p.x, onto.y - p.y);
    let d2 = dx * dx + dy * dy;
    if d2 == 0.0 {
        return None;
    }
    let t = ((through.x - p.x) * dx + (through.y - p.y) * dy) / d2;
    Some(P::new(p.x + t * dx, p.y + t * dy))
}

/// The box a turned run covers: its four corners swung about its own middle.
///
/// A run turns in place (`rotate=` pivots on the middle of the box), so the box
/// is the same box, seen at an angle. The box a reader can draw a frame around
/// is the axis-aligned one that holds it.
fn turned(b: Bounds, degrees: f32) -> Bounds {
    if degrees == 0.0 {
        return b;
    }
    let middle = P::new((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = |p: P| {
        let (dx, dy) = (p.x - middle.x, p.y - middle.y);
        P::new(
            middle.x + dx * cos - dy * sin,
            middle.y + dx * sin + dy * cos,
        )
    };
    let mut out = Bounds::point(at(b.min));
    for corner in [
        P::new(b.min.x, b.max.y),
        P::new(b.max.x, b.min.y),
        P::new(b.max.x, b.max.y),
    ] {
        out.include(at(corner));
    }
    out
}

/// A number as a diagnostic writes it: two decimals at most, no trailing zeros.
///
/// A message about a corner has to show the coordinates the author wrote, not
/// `59.999996`: the point of the message is that the number is recognisable.
fn fmt_num(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn bezier(p0: P, c1: P, c2: P, p3: P, t: f32) -> P {
    let u = 1.0 - t;
    let a = u * u * u;
    let b = 3.0 * u * u * t;
    let c = 3.0 * u * t * t;
    let d = t * t * t;
    P::new(
        a * p0.x + b * c1.x + c * c2.x + d * p3.x,
        a * p0.y + b * c1.y + c * c2.y + d * p3.y,
    )
}

/// Moves one of the items a sub-layout produced into the statement's frame.
///
/// `tree` only emits lines and text; anything else would mean a sub-layout grew
/// a new kind of output without this function being told, so it is passed
/// through untouched rather than silently mangled.
fn mapped(item: Item, xf: Xf) -> Item {
    match item {
        Item::Line { pts, closed, style } => Item::Line {
            pts: pts.into_iter().map(|p| xf.apply(p)).collect(),
            closed,
            style,
        },
        Item::Text {
            pos,
            anchor,
            text,
            size,
            color,
            face,
            cut,
            rotate,
            text_length,
        } => Item::Text {
            pos: xf.apply(pos),
            anchor,
            text,
            size,
            color,
            face,
            cut,
            rotate: rotate + xf.degrees(),
            text_length,
        },
        other => other,
    }
}

/// Every key the language accepts, for the "did you mean" hint.
///
/// `report_leftovers` also uses this to tell a real key on the wrong statement
/// ("键 X 不能用在这条语句上") from a typo ("未知的键 X，是不是 Y？"). A key
/// that is accepted somewhere but absent here gets the wrong message and can
/// even pick a bogus neighbour, so the list has to cover every reader, including
/// the ones in `node_in` and the loops that drop shape keys after reading them.
pub const KEY_NAMES: [&str; 97] = [
    "stroke",
    "fill",
    "pattern",
    "patterncolor",
    "shading",
    "width",
    "dash",
    "arrow",
    "tips",
    "cap",
    "join",
    "miterlimit",
    "double",
    "core",
    "centers",
    "shadeangle",
    "fillrule",
    "opacity",
    "anchor",
    "valign",
    "size",
    "color",
    "mono",
    "name",
    "style",
    "at",
    "rotate",
    "borderrotate",
    "scale",
    "shape",
    "corner",
    "gap",
    "phase",
    "depth",
    "mode",
    "support",
    "inline",
    "display",
    "sloped",
    "upsidedown",
    "above",
    "below",
    "pad",
    "fit",
    "bg",
    "inset",
    "text",
    "math",
    "font",
    "align",
    "cut",
    "face",
    "textwidth",
    "textheight",
    "textdepth",
    "lower",
    "lowermath",
    "lowerfont",
    "lowercut",
    "lowerface",
    "lowercolor",
    "min",
    "minw",
    "minh",
    "outersep",
    "split",
    "wave",
    "zigzag",
    "angle",
    "out",
    "in",
    "looseness",
    "outloose",
    "inloose",
    "mindist",
    "apex",
    "bendpos",
    "height",
    "dashphase",
    "dashexpand",
    "clip",
    "label",
    "labelmath",
    "labeldistance",
    "pin",
    "pinmath",
    "pindistance",
    "pinedge",
    "snake",
    "prelength",
    "shorten",
    "shadow",
    "shadowscale",
    "fading",
    "fadingangle",
    "draw",
    "absolute",
];

/// How many statements a tree holds that put a name in the place table, groups
/// included — points, and the named shapes whose anchors are places too. A name
/// chain can be no longer than this, so it also bounds the sweeps `collect`
/// needs.
fn point_count(stmts: &[Stmt]) -> usize {
    stmts
        .iter()
        .map(|stmt| match stmt {
            Stmt::Point { .. } => 1,
            Stmt::Rect { keys, .. } | Stmt::Circle { keys, .. } => {
                usize::from(keyed_name(keys).is_some())
            }
            Stmt::Group { body, .. } => point_count(body),
            _ => 0,
        })
        .sum()
}

/// How many named paths a tree holds, groups included. Bounds the same sweeps,
/// for the other chain.
fn path_count(stmts: &[Stmt]) -> usize {
    stmts
        .iter()
        .map(|stmt| match stmt {
            Stmt::Group { body, .. } => path_count(body),
            other => usize::from(path_name(other).is_some()),
        })
        .sum()
}

/// The name a stroke statement gives its path. The four shapes `arrow` accepts
/// are the four that can carry one.
fn path_name(stmt: &Stmt) -> Option<&str> {
    let keys = match stmt {
        Stmt::Line { keys, .. }
        | Stmt::Curve { keys, .. }
        | Stmt::Spline { keys, .. }
        | Stmt::Bend { keys, .. }
        | Stmt::Parabola { keys, .. }
        | Stmt::Brace { keys, .. }
        | Stmt::Arc { keys, .. } => keys,
        _ => return None,
    };
    keyed_name(keys)
}

/// The `name=` a key list carries, if it carries one spelled as a word.
fn keyed_name(keys: &[Key]) -> Option<&str> {
    keys.iter().find_map(|k| match (k.name.as_str(), &k.value) {
        ("name", Some(Value::Ident(s))) => Some(s.as_str()),
        _ => None,
    })
}

/// How far a `bend`'s two control points sit from their ends: PGF's two
/// loosenesses and the floor under both.
///
/// Three numbers that always travel together, which is why they are one
/// argument rather than three: `bend_curve` already takes the two points, the
/// two shapes and the two angles.
#[derive(Clone, Copy, Debug)]
struct Reach {
    /// Multiple of the 0.3915 reach at the near end.
    near: f32,
    /// The same multiple at the far end.
    far: f32,
    /// What neither reach may fall below.
    min: f32,
}

/// A `bend`: where it sits on its two shapes, and the two control points that
/// make the arc — PGF's `bend left=<angle>`
/// (`tikzlibrarytopaths.code.tex:252-345`).
///
/// PGF does not put either end where the chord meets the shape. It puts it
/// where a ray turned by the bend angle does: the path is *leaving* along
/// `chord + angle` and *arriving* along `chord + 180 − angle`, so those are the
/// directions its ends are attached by. With a 45° chord and a 45° bend that
/// makes the far end the circle's west (or east) point, and the arrow arrives
/// horizontally — the manual's picture. Cutting on the chord instead leaves it
/// stabbing the rim at 45°, pointing at the centre.
///
/// The control points then sit `0.3915` of the distance between those two ends
/// away, at the same two angles, measured in the frame of the ends themselves
/// (`\tikz@to@compute@distance@main`). `loose` multiplies that reach, which is
/// PGF's `looseness`; the far end's angle is `in`, which `bend left=a` writes as
/// `180 − a` and `out=` / `in=` let an author say on its own. The two reaches
/// are separate, `out looseness` and `in looseness`, and either one may be
/// lifted to `min_dist` — PGF's floor, applied after the multiplication
/// (`tikzlibrarytopaths.code.tex:207-220`), so a tight looseness still leaves a
/// curve wide enough to see.
///
/// Two ends on one spot have no chord to measure those angles from. They are
/// read from `+x` instead, and each end becomes the shape's border in its own
/// direction: with a shape at both ends that is a loop, which is how TikZ
/// spells a self-edge (`q1.105` to `q1.75`,
/// `tikzlibrarytopaths.code.tex:364-373`). Without a shape there is no border
/// to leave from, and the path stays the point it was.
fn bend_curve(
    a: P,
    b: P,
    shape_a: Option<&Shape>,
    shape_b: Option<&Shape>,
    out_deg: f32,
    in_deg: f32,
    reach: Reach,
) -> (P, P, P, P) {
    const LOOSENESS: f32 = 0.3915;
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    // `bend left` turns the path counter-clockwise out of the chord, so the
    // near end is met `out` away from it and the far end `in`; `out=` / `in=`
    // say the same two angles one at a time, and `bend left=a` is `in = 180 − a`.
    let out = out_deg.to_radians();
    let far = in_deg.to_radians();
    let dir = |t: f32| (t.cos(), t.sin());
    let (start, end, coincident) = if dx == 0.0 && dy == 0.0 {
        // Both ends on one spot: there is no chord for the two angles to be
        // measured from, so they are read from `+x` and each end is the shape's
        // border in its own direction. Two ends on one shape then leave and come
        // back — a loop. TikZ writes a self-edge exactly this way, as `q1.105`
        // to `q1.75` (`tikzlibrarytopaths.code.tex:364-373`), and its two
        // control points are shifted by the absolute angles, not by the angles
        // off a chord the way `bend left` does it. Without a shape at both ends
        // there is no border to leave from, and the path stays the one point it
        // was.
        match (shape_a, shape_b) {
            (Some(sa), Some(sb)) => {
                (sa.border_dir(dir(out)), sb.border_dir(dir(far)), true)
            }
            _ => return (a, a, a, a),
        }
    } else {
        let phi = dy.atan2(dx);
        (
            match shape_a {
                Some(shape) => shape.border_dir(dir(phi + out)),
                None => a,
            },
            match shape_b {
                Some(shape) => shape.border_dir(dir(phi + far)),
                None => b,
            },
            false,
        )
    };
    // The frame is built on the two ends, not on the two centres: they are what
    // the curve actually runs between.
    let (ex, ey) = (end.x - start.x, end.y - start.y);
    let span = (ex * ex + ey * ey).sqrt();
    if span == 0.0 {
        return (start, start, start, start);
    }
    // A loop has no chord, so its two angles already point where they point;
    // everywhere else they sit off the line between the ends.
    let psi = if coincident { 0.0 } else { ey.atan2(ex) };
    let base = LOOSENESS * span;
    let reach_out = (base * reach.near).max(reach.min);
    let reach_in = (base * reach.far).max(reach.min);
    let (cx1, cy1) = dir(psi + out);
    let (cx2, cy2) = dir(psi + far);
    (
        start,
        P::new(start.x + cx1 * reach_out, start.y + cy1 * reach_out),
        P::new(end.x + cx2 * reach_in, end.y + cy2 * reach_in),
        end,
    )
}

/// The cubics a `spline` is made of: Catmull–Rom through the points.
///
/// Each pair of neighbours is one cubic, and its two control points sit a sixth
/// of the way along the line through each point's two neighbours — the same
/// factor CeTZ divides by (`src/bezier.typ:436`, tension `.5`). An open spline
/// makes the first point its own "before" and the last its own "after", so the
/// ends leave and arrive along the chord to their neighbours and two points give
/// a straight line whose controls only shorten the ends.
///
/// A closed one takes the neighbours across the seam: the first point's
/// "before" is the last point, and the last point's "after" is the first, so the
/// ring has one tangent at the seam instead of two. It also has one more cubic
/// than an open spline of the same points — the one coming back to the start —
/// and that cubic is a real segment, not the straight closing edge a flag alone
/// would draw (TikZ's `plot[smooth cycle]`, `pgfplothandlerclosedcurve`).
fn spline_segs(pts: &[P], closed: bool) -> Vec<Seg> {
    let n = pts.len();
    let at = |i: isize| pts[(i.rem_euclid(n as isize)) as usize];
    let segs = if closed { n } else { n.saturating_sub(1) };
    let mut out = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = pts[i];
        let b = at(i as isize + 1);
        let before = if closed {
            at(i as isize - 1)
        } else if i == 0 {
            a
        } else {
            pts[i - 1]
        };
        let after = if closed {
            at(i as isize + 2)
        } else if i + 2 >= n {
            b
        } else {
            pts[i + 2]
        };
        out.push(Seg::Curve {
            c1: P::new(a.x + (b.x - before.x) / 6.0, a.y + (b.y - before.y) / 6.0),
            c2: P::new(b.x - (after.x - a.x) / 6.0, b.y - (after.y - a.y) / 6.0),
            to: b,
        });
    }
    out
}

/// The ink a statement takes when it writes none of its own.
///
/// Two kinds, one row each, in one place — `docs/HELIXLANG.md` §2.3 keeps the
/// rule, this keeps the two colours. A statement that outlines something takes
/// `Stroke`, which is TikZ's `\draw`: the verb itself carries a 0.4pt black.
/// `point … dot` is the ink rather than an outline of it, so it takes `Fill`,
/// the way `\fill` does.
///
/// CeTZ keeps the same pair in a table (`ref/cetz-0.5.3/src/styles.typ:3`:
/// `fill: none, stroke: (paint: black, …)`), and `docs/DESIGN.md`「墨」says why
/// this language needs the statement rather than the key to carry it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ink {
    /// A line in the body ink.
    Stroke,
    /// A patch of the body ink.
    Fill,
}

impl Ink {
    fn apply(self, style: &mut Style) {
        let ink = palette::text();
        match self {
            Ink::Stroke => style.stroke = Some(ink),
            Ink::Fill => style.fill = Some(Paint::Solid(ink)),
        }
    }
}

struct Keys {
    items: Vec<Key>,
    /// Whether the statement said anything about ink at all: `stroke=`,
    /// `fill=`, a `style=` that carries either, or the words a shape holds
    /// (`text=` / `math=`, which draws itself).
    ///
    /// Read once, when the list is built, because resolving the keys takes them
    /// out: by the time the style exists, the evidence is gone. It decides one
    /// thing — whether the statement's default ink applies
    /// (`docs/HELIXLANG.md` §2.3, 默认墨).
    wrote_ink: bool,
}

/// Which part of a line of text its point names, vertically.
///
/// The three box words are the ones a shape has too — `north` is the top of the
/// line box, `center` its middle, `south` its bottom — and `base` is the
/// baseline, which a shape does not have. A word may name both axes at once
/// (`north_east`); the horizontal half is `Anchor`, and it is the same table a
/// shape reads for `(name.north_east)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VAlign {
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
    fn shift(self, face: Face, size: f32, font: &Font, lines: usize) -> f32 {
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
    fn shift_math(self, up: f32, down: f32, ex: f32) -> f32 {
        match self {
            VAlign::Base => 0.0,
            VAlign::Mid => -ex,
            VAlign::Center => -(up - down) * 0.5,
            VAlign::North => -up,
            VAlign::South => down,
        }
    }
}

/// Distance between the baselines of two lines of one block, in pixels —
/// TeX's `\baselineskip`, 1.2 em.
fn line_gap(size: f32) -> f32 {
    size * 1.2
}

impl Keys {
    fn new(items: Vec<Key>) -> Self {
        let wrote_ink = items.iter().any(|k| {
            matches!(
                k.name.as_str(),
                "stroke" | "fill" | "pattern" | "style" | "text" | "math"
            )
        });
        Self { items, wrote_ink }
    }

    /// Removes every entry with this name and returns the first, so a key can be
    /// repeated by a style without the copy showing up as "unknown key". First
    /// wins, which is what makes statement keys override a referenced style.
    /// A bare flag, e.g. `inline` in `math … inline;`.
    ///
    /// A flag written with a value (`inline=true`) is worth naming: every other
    /// key here takes `name=value`, so the habit is easy to fall into.
    fn flag(&mut self, name: &str, diags: &mut Vec<Diag>) -> bool {
        let Some(k) = self.take(name) else {
            return false;
        };
        if k.value.is_some() {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("`{name}` 是裸标志，不写值"),
            });
        }
        true
    }

    fn take(&mut self, name: &str) -> Option<Key> {
        let mut found = None;
        self.items.retain(|k| {
            if k.name != name {
                return true;
            }
            if found.is_none() {
                found = Some(k.clone());
            }
            false
        });
        found
    }

    /// Every key with one of these names, in the order they were written.
    ///
    /// `label`, `labelmath`, `pin` and `pinmath` say four things about one
    /// statement and TikZ adds them in the order given (`\node[...]` with three
    /// `pin=` options draws three pins in that order), so they cannot be taken
    /// one name at a time: taking all `label`s first and all `pin`s after would
    /// reorder the picture.
    fn marks(&mut self, names: &[&str]) -> Vec<Key> {
        let mut found = Vec::new();
        self.items.retain(|k| {
            if names.contains(&k.name.as_str()) {
                found.push(k.clone());
                false
            } else {
                true
            }
        });
        found
    }

    fn num(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<f32> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Num(n)) => Some(n as f32),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("键 `{name}` 要一个数"),
                });
                None
            }
        }
    }

    fn coord(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<Coord> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Coord(c)) => Some(c),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("键 `{name}` 要一个坐标"),
                });
                None
            }
        }
    }

    /// `anchor=` on a run of text or a formula: which point of its box the
    /// coordinate names.
    ///
    /// One word may name both axes. The nine compass words are the ones a shape
    /// reads for `(name.north_east)` — one table, two readers — and `base`, plus
    /// `base_west` / `base_east`, are the three a line of type has and a shape
    /// does not. So `anchor=` says the same thing on a label and on a box, as in
    /// TikZ, and `west` is the middle of the left edge there too.
    fn anchor(&mut self, diags: &mut Vec<Diag>) -> (Anchor, VAlign) {
        let Some(k) = self.take("anchor") else {
            return (Anchor::West, VAlign::Base);
        };
        match k.value {
            Some(Value::Ident(name)) => match anchor_pair(&name) {
                Some(pair) => pair,
                None => {
                    let hint = nearest(&name, &ANCHORS_TEXT)
                        .map(|n| format!("，是不是 `{n}`？"))
                        .unwrap_or_default();
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`anchor={name}` 不认识{hint}；方位有 {}",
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
                    msg: "`anchor=` 要一个方位名，比如 `base` 或 `north_east`"
                        .to_string(),
                });
                (Anchor::West, VAlign::Base)
            }
        }
    }

    /// `valign=` was the vertical half of the anchor, before `anchor=` took both
    /// axes. It still reads, so that an old figure says what to write instead of
    /// "unknown key", and it maps onto the word that means the same point.
    fn valign(&mut self, diags: &mut Vec<Diag>) -> Option<VAlign> {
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
                    msg: "`valign=` 收 `base` `middle` `top` `bottom`".to_string(),
                });
                return None;
            }
        };
        diags.push(Diag {
            line: k.line,
            col: k.col,
            msg: format!("`valign={word}` 并进了 `anchor=`：这里写 `anchor={today}`"),
        });
        Some(match word {
            "middle" => VAlign::Center,
            "top" => VAlign::North,
            "bottom" => VAlign::South,
            _ => VAlign::Base,
        })
    }

    /// `anchor=` on a box: which of its twelve points the box is hung by.
    fn hang(&mut self, diags: &mut Vec<Diag>) -> Option<Hang> {
        let k = self.take("anchor")?;
        let Some(Value::Ident(word)) = k.value else {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`anchor=` 要一个方位名，比如 `west` 或 `north_east`".to_string(),
            });
            return None;
        };
        match hang_word(&word) {
            Some(hang) => Some(hang),
            None => {
                let hint = nearest(&word, &ANCHORS)
                    .map(|n| format!("，是不是 `{n}`？"))
                    .unwrap_or_default();
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`anchor={word}` 不认识{hint}；方位有 {}",
                        ANCHORS.join(" ")
                    ),
                });
                None
            }
        }
    }

    /// `size=`: a width and a height, or one number for both.
    fn pair(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<(f32, f32)> {
        let k = self.take(name)?;
        match k.value {
            Some(Value::Num(n)) => Some((n as f32, n as f32)),
            Some(Value::Pair(a, b)) => Some((a, b)),
            Some(Value::Coord(Coord::Abs(a, b))) => Some((a, b)),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("键 `{name}` 要一个数，或一对 `(宽, 高)`"),
                });
                None
            }
        }
    }

    fn color(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<Option<Rgba>> {
        let k = self.take(name)?;
        color_of(&k, diags)
    }

    /// `face=` on the words inside a shape: which of the three faces sets them.
    ///
    /// TikZ says this in a style — `font=\itshape` for a box that quotes a book,
    /// `font=\ttfamily` for one that quotes a machine. A shape here has no font
    /// of its own, so the face is a key, and the words are the ones
    /// `Face::word` prints.
    fn face(&mut self, diags: &mut Vec<Diag>) -> Face {
        match self.face_named("face", diags) {
            Some(face) => face,
            // `mono` is the older spelling: a bare flag, from when there were
            // two faces and the second one only ever meant "digits that line
            // up". It still reads as `face=mono`, because every figure and
            // every table written before `face=` uses it.
            None if self.flag("mono", diags) => Face::Mono,
            None => Face::Ui,
        }
    }

    /// `face=` (or `lowerface=`) when it is written, `None` when it is not — the
    /// lower half of a split node keeps the upper half's face unless it says.
    fn face_named(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<Face> {
        let k = self.take(name)?;
        match &k.value {
            Some(Value::Ident(word)) => Some(match Face::from_word(word) {
                Some(face) => face,
                None => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!("`{name}=` 收 `sans` `mono` `serif`"),
                    });
                    Face::Ui
                }
            }),
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("`{name}=` 要一个词：`sans` `mono` `serif`"),
                });
                Some(Face::Ui)
            }
        }
    }

    /// `cut=` on a shape's words: which of the four faces of the family sets
    /// them. One reader for the shape's own text and for the labels hung on it,
    /// so `cut=italic` reaches both or neither.
    fn cut(&mut self, diags: &mut Vec<Diag>) -> Cut {
        self.cut_named("cut", diags).unwrap_or(Cut::Plain)
    }

    /// `cut=` (or `lowercut=`) when it is written: the lower half of a split
    /// node keeps the upper half's cut unless it says otherwise.
    fn cut_named(&mut self, name: &str, diags: &mut Vec<Diag>) -> Option<Cut> {
        let k = self.take(name)?;
        let word = match &k.value {
            Some(Value::Ident(word)) => Cut::from_word(word),
            _ => None,
        };
        match word {
            Some(cut) => Some(cut),
            None => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!("`{name}=` 收 `plain` `bold` `italic` `bold-italic`"),
                });
                Some(Cut::Plain)
            }
        }
    }

    /// `mode=` for `tree`: which axis carries the information.
    fn mode(&mut self, diags: &mut Vec<Diag>) -> crate::tree::Mode {
        use crate::tree::Mode;
        let Some(k) = self.take("mode") else {
            return Mode::Phylogram;
        };
        match k.value {
            Some(Value::Ident(name)) => match name.as_str() {
                "phylogram" => Mode::Phylogram,
                "cladogram" => Mode::Cladogram,
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`mode={name}` 不认识，只有 `phylogram` `cladogram`"
                        ),
                    });
                    Mode::Phylogram
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`mode=` 要 `phylogram` 或 `cladogram`".to_string(),
                });
                Mode::Phylogram
            }
        }
    }
}

/// Splits `name@opacity` in two; a bare name carries no opacity.
fn split_alpha(name: &str) -> (&str, Option<&str>) {
    match name.split_once('@') {
        Some((base, spec)) => (base, Some(spec)),
        None => (name, None),
    }
}

fn color_of(k: &Key, diags: &mut Vec<Diag>) -> Option<Option<Rgba>> {
    match &k.value {
        Some(Value::Color(c)) => Some(Some(*c)),
        Some(Value::Ident(name)) => {
            if name == "none" {
                return Some(None);
            }
            ink_named(name, k.line, diags).map(Some)
        }
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("键 `{}` 要一个颜色", k.name),
            });
            None
        }
    }
}

/// One end of a shade: a colour literal or a palette word, never `none`.
///
/// `fill=none` means "no face at all"; a shade with one end missing is not a
/// fainter shade, it is a question the figure did not answer, so it is refused
/// rather than guessed.
fn shade_end(v: &Value, k: &Key, diags: &mut Vec<Diag>) -> Option<Rgba> {
    match v {
        Value::Color(c) => Some(*c),
        Value::Ident(name) if name == "none" => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "渐变的两端都得是颜色，不能是 `none`".into(),
            });
            None
        }
        Value::Ident(name) => ink_named(name, k.line, diags),
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`..` 的两边要各是一个颜色".into(),
            });
            None
        }
    }
}

/// `fill=` is a paint: one colour, or two ends joined by `..`.
fn paint_of(k: &Key, diags: &mut Vec<Diag>) -> Option<Option<Paint>> {
    if let Some(Value::Range(top, bottom)) = &k.value {
        let top = shade_end(top, k, diags)?;
        let bottom = shade_end(bottom, k, diags)?;
        // The direction is `shadeangle=`'s business, read after this key;
        // straight down is the way a shade runs when nothing says otherwise.
        return Some(Some(Paint::Shade {
            top,
            bottom,
            angle: 0.0,
        }));
    }
    color_of(k, diags).map(|c| c.map(Paint::Solid))
}

/// The tile `pattern=` names.
///
/// Five of the library's tiles, and no more: those five are what the manual's own
/// examples pave a shape with, and a tile nobody has drawn against would be a
/// shape made up here rather than read (`docs/DESIGN.md`「图案」). A name outside
/// them is an error rather than an empty pavement, because a pattern that
/// silently drew nothing would look like a shape that was never filled.
fn tile_of(k: &Key, diags: &mut Vec<Diag>) -> Option<Tile> {
    let name = match &k.value {
        Some(Value::Ident(name)) => name.as_str(),
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`pattern=` 要一个名字：`dots`、`fivepointed-stars`、`bricks`、\
                      `horizontal-lines-light-blue` 或 `crosshatch-dots-light-steel-blue`"
                    .to_string(),
            });
            return None;
        }
    };
    let tile = match name {
        "dots" => Tile::Dots,
        "fivepointed-stars" => Tile::Stars,
        "bricks" => Tile::Bricks,
        // The library's two inherently coloured tiles, whose own pictures paint
        // a backdrop as well as their marks.
        "horizontal-lines-light-blue" => Tile::LinesLightBlue,
        "crosshatch-dots-light-steel-blue" => Tile::DotsLightSteelBlue,
        "none" => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`pattern=none` 不写就是了；要这块面空着，写 `fill=none`"
                    .to_string(),
            });
            return None;
        }
        // The names are also what a typo is measured against, so a near miss gets
        // the same "did you mean" a colour name does.
        _ => {
            let names = [
                "dots",
                "fivepointed-stars",
                "bricks",
                "horizontal-lines-light-blue",
                "crosshatch-dots-light-steel-blue",
            ];
            let hint = nearest(name, &names)
                .map(|n| format!("，是不是 `{n}`？"))
                .unwrap_or_default();
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "没有叫 `{name}` 的图案{hint}：这里只收了 `dots`、`fivepointed-stars`、\
                     `bricks`、`horizontal-lines-light-blue` 与 \
                     `crosshatch-dots-light-steel-blue`"
                ),
            });
            return None;
        }
    };
    Some(tile)
}

/// `shading=` picks how the fill's colours sweep: `axis` is the straight ramp
/// `fill=a..b` already draws, `radial` runs the same two colours from the middle
/// of the box outwards, and `ball` lights one colour from one corner.
///
/// The colours stay `fill=`'s business — one face, one answer — so this key
/// rewrites the paint it finds rather than carrying colours of its own. Written
/// alone, each ramp falls back to the one PGF ships (`tikz.code.tex:628-650`:
/// grey to white from the top, grey in the middle out to white, and a blue
/// ball), which is what lets `shading=` mean "shade this shape" the way TikZ's
/// own key does without a second set of colour keys.
fn shading_of(k: &Key, style: &mut Style, bare: bool, diags: &mut Vec<Diag>) {
    let name = match &k.value {
        Some(Value::Ident(name)) => name.as_str(),
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`shading=` 要一个名字：`axis`、`radial` 或 `ball`".to_string(),
            });
            return;
        }
    };
    if bare {
        diags.push(Diag {
            line: k.line,
            col: k.col,
            msg: "`shading=` 要一个面：同一句里的 `fill=none` 把它拿走了".to_string(),
        });
        return;
    }
    let two_colours = |what: &str| {
        format!("`shading={what}` 要两个颜色的 `fill=a..b`：{what} 的两个头各取一个")
    };
    match name {
        "axis" => match style.fill {
            None => {
                style.fill = Some(Paint::Shade {
                    top: SHADE_GREY,
                    bottom: SHADE_WHITE,
                    angle: 0.0,
                });
            }
            // The two colours of `fill=a..b` are already this ramp; the word only
            // names it, which is what TikZ writes when it means the default one.
            Some(Paint::Shade { .. }) => {}
            Some(_) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: two_colours("axis"),
            }),
        },
        "radial" => match style.fill {
            None => {
                style.fill = Some(Paint::Radial {
                    center: SHADE_GREY,
                    edge: SHADE_WHITE,
                });
            }
            Some(Paint::Shade { top, bottom, .. }) => {
                style.fill = Some(Paint::Radial {
                    center: top,
                    edge: bottom,
                });
            }
            Some(_) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: two_colours("radial"),
            }),
        },
        "ball" => match style.fill {
            None => style.fill = Some(Paint::Ball(SHADE_BLUE)),
            Some(Paint::Solid(c)) => style.fill = Some(Paint::Ball(c)),
            Some(_) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`shading=ball` 要一个颜色的 `fill=`：五个停点都由它调出来"
                    .to_string(),
            }),
        },
        _ => {
            let names = ["axis", "radial", "ball"];
            let hint = nearest(name, &names)
                .map(|n| format!("，是不是 `{n}`？"))
                .unwrap_or_default();
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "没有叫 `{name}` 的坡{hint}：只有 `axis`、`radial` 与 `ball`"
                ),
            });
        }
    }
}

/// The circular names of the fadings library, and where their ramp starts.
///
/// Each is declared with its stops in `bp` over a 25bp disc, and PGF fits that
/// disc onto the box's inscribed ellipse, so a stop's fraction of the way out is
/// the number of `bp` over 25 (`libraries/pgflibraryfadings.code.tex:39-57`).
/// The ring's three stops are `solid`, then the middle of the short gap inwards,
/// then the edge, which is where the writer puts them.
///
/// The spellings are the library's, spaces and all: `fading=` takes them inside
/// quotes because a bare word here has no spaces and no trailing number.
fn radial_fading(name: &str) -> Option<Fading> {
    Some(match name {
        "circle with fuzzy edge 10 percent" => Fading::Circle { solid: 0.90 },
        "circle with fuzzy edge 15 percent" => Fading::Circle { solid: 0.85 },
        "circle with fuzzy edge 20 percent" => Fading::Circle { solid: 0.80 },
        "fuzzy ring 15 percent" => Fading::Ring { solid: 0.85 },
        _ => return None,
    })
}

/// The four radial names, as `fading=` wants them and as an error lists them.
const RADIAL_NAMES: [&str; 4] = [
    "\"circle with fuzzy edge 10 percent\"",
    "\"circle with fuzzy edge 15 percent\"",
    "\"circle with fuzzy edge 20 percent\"",
    "\"fuzzy ring 15 percent\"",
];

/// One colour by name, with `@alpha` allowed — the reading `color=` gets,
/// factored out for the inks a string may name inside itself.
fn ink_named(name: &str, line: u32, diags: &mut Vec<Diag>) -> Option<Rgba> {
    let (base, opacity) = split_alpha(name);
    let Some(c) = palette::get(base) else {
        let hint = nearest(base, &palette::NAMES)
            .map(|n| format!("，是不是 `{n}`？"))
            .unwrap_or_default();
        diags.push(Diag {
            line,
            col: 1,
            msg: format!("没有叫 `{base}` 的颜色{hint}"),
        });
        return None;
    };
    let Some(spec) = opacity else {
        return Some(c);
    };
    match spec.parse::<f32>() {
        Ok(a) if (0.0..=1.0).contains(&a) => Some(Rgba::with_alpha(c.r, c.g, c.b, a)),
        _ => {
            diags.push(Diag {
                line,
                col: 1,
                msg: format!("`@{spec}` 要是 0 到 1 之间的不透明度"),
            });
            None
        }
    }
}

/// One TeX point in logical pixels.
///
/// A figure's scale is 60 pixels to the centimetre — the same 60 that makes
/// `node distance=1cm` a twentieth of a page — and TeX's point is 1/72.27 of an
/// inch, so a point is `60 × 2.54 ÷ 72.27` pixels. The named widths and dash
/// patterns are written in points in PGF's own source, so they come through
/// this one number.
const PT: f32 = 60.0 * 2.54 / 72.27;

/// How long one tooth of a `zigzag` is, and how far it stands off the path.
///
/// The two numbers PGF declares for every decoration before a library changes
/// them (`pgfmoduledecorations.code.tex:41-42`): 10pt of segment and 2.5pt of
/// amplitude. The manual's figure on page 189 is drawn with them.
const ZIGZAG_SEG: f32 = 10.0 * PT;
/// Half the peak-to-peak height of one `zigzag` tooth, in pixels.
const ZIGZAG_AMP: f32 = 2.5 * PT;

/// Segment and amplitude of the `snake` decoration on a pin's hairline, in
/// pixels. They are the same two PGF decoration defaults the zigzag uses
/// (`pgfmoduledecorations.code.tex:41-42`); the manual's pin example writes
/// only `pre length=4pt` and leaves these two alone.
const SNAKE_SEG: f32 = 10.0 * PT;
const SNAKE_AMP: f32 = 2.5 * PT;

/// How much bigger than the shape a `shadow`'s copy is, before `shadowscale=`.
///
/// TikZ's `shadow scale` inside `circular drop shadow`
/// (`libraries/tikzlibraryshadows.code.tex:73`); the manual's one figure on page
/// 189 writes 1.05 over it.
const SHADOW_SCALE: f32 = 1.1;

/// What a shadow's copy is filled with: TikZ's `black!50`, which is half of
/// black and half of white (`libraries/tikzlibraryshadows.code.tex:76`).
const SHADOW_GREY: Rgba = Rgba::rgb(0.5, 0.5, 0.5);

/// The colours PGF's three shadings start from, before any `fill=` says
/// otherwise: `gray` at the light end of the axis ramp and at the middle of the
/// radial one, `white` at the other end of both, and the ball's `blue`
/// (`tikz.code.tex:646-650`).
const SHADE_GREY: Rgba = Rgba::rgb(0.5, 0.5, 0.5);
const SHADE_WHITE: Rgba = Rgba::rgb(1.0, 1.0, 1.0);
const SHADE_BLUE: Rgba = Rgba::rgb(0.0, 0.0, 1.0);

/// TikZ's seven named line widths (`tikz.code.tex:1577-1583`), in points.
///
/// A name here is a width, not a style, so it is written `width=thin` instead
/// of `thin`: every option in this language says what it sets. A name that TikZ
/// spells with a space is spelled with a hyphen here, because a space is what
/// separates one key from the next.
const WIDTHS: [(&str, f32); 7] = [
    ("ultra-thin", 0.1),
    ("very-thin", 0.2),
    ("thin", 0.4),
    ("semithick", 0.6),
    ("thick", 0.8),
    ("very-thick", 1.2),
    ("ultra-thick", 1.6),
];

fn named_width(name: &str) -> Option<f32> {
    WIDTHS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, pt)| pt * PT)
}

fn width_names() -> String {
    WIDTHS
        .iter()
        .map(|(n, _)| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// TikZ's named dash patterns (`tikz.code.tex:1584-1601`), as lengths in pixels.
///
/// The patterns that begin with a dot take their "on" length from the line
/// width — `dotted` is `on \pgflinewidth off 2pt` — so the width has to be read
/// before this, which it is: the dash block sits below `width=`. `w` below
/// stands for that width.
///
/// `None` for `solid`, which is the absence of a pattern rather than a pattern
/// of zeroes; `Err` for a word that is not one of the thirteen.
fn named_dash(name: &str, w: f32) -> Option<Option<Dash>> {
    let pt = |n: f32| n * PT;
    let parts: Vec<f32> = match name {
        "solid" => return Some(None),
        "dotted" => vec![w, pt(2.0)],
        "densely-dotted" => vec![w, pt(1.0)],
        "loosely-dotted" => vec![w, pt(4.0)],
        "dashed" => vec![pt(3.0), pt(3.0)],
        "densely-dashed" => vec![pt(3.0), pt(2.0)],
        "loosely-dashed" => vec![pt(3.0), pt(6.0)],
        "dash-dot" => vec![pt(3.0), pt(2.0), w, pt(2.0)],
        "densely-dash-dot" => vec![pt(3.0), pt(1.0), w, pt(1.0)],
        "loosely-dash-dot" => vec![pt(3.0), pt(4.0), w, pt(4.0)],
        "dash-dot-dot" => vec![pt(3.0), pt(2.0), w, pt(2.0), w, pt(2.0)],
        "densely-dash-dot-dot" => vec![pt(3.0), pt(1.0), w, pt(1.0), w, pt(1.0)],
        "loosely-dash-dot-dot" => vec![pt(3.0), pt(4.0), w, pt(4.0), w, pt(4.0)],
        _ => return None,
    };
    Dash::of(&parts).map(Some)
}

fn dash_names() -> String {
    [
        "solid",
        "dotted",
        "densely-dotted",
        "loosely-dotted",
        "dashed",
        "densely-dashed",
        "loosely-dashed",
        "dash-dot",
        "densely-dash-dot",
        "loosely-dash-dot",
        "dash-dot-dot",
        "densely-dash-dot-dot",
        "loosely-dash-dot-dot",
    ]
    .iter()
    .map(|n| format!("`{n}`"))
    .collect::<Vec<_>>()
    .join(" ")
}

/// `width=`: a number of pixels, or one of TikZ's seven names.
///
/// The names exist because 0.4pt and 1.2pt are the two ends of a range nobody
/// wants to remember; here they are kept as names that resolve through `PT`, so
/// a figure that says `width=thick` and a figure that says `width=1.68695` draw
/// the same line. `None` when the key says neither — the sentence has been said.
fn width_of(k: &Key, diags: &mut Vec<Diag>) -> Option<f32> {
    match k.value {
        Some(Value::Num(n)) if n >= 0.0 => Some(n as f32),
        Some(Value::Num(_)) => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`width=` 不能是负数".to_string(),
            });
            None
        }
        Some(Value::Ident(ref s)) => match named_width(s) {
            Some(px) => Some(px),
            None => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`width={s}` 不认识：要么一个数，要么 {}",
                        width_names()
                    ),
                });
                None
            }
        },
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`width=` 要一个数（像素），或一个名字：`thin` 是 0.4pt"
                    .to_string(),
            });
            None
        }
    }
}

fn apply_style_keys(style: &mut Style, keys: &mut Keys, diags: &mut Vec<Diag>) {
    if let Some(k) = keys.take("stroke")
        && let Some(c) = color_of(&k, diags)
    {
        style.stroke = c;
    }
    // `fill=` and `pattern=` answer one question — what covers this shape — so
    // they are read together and the first one written wins, the way every key
    // here treats a repeat; a style's keys are spliced in after the statement's
    // own, so a statement's paint overrides the style's.
    let mut paint = keys.marks(&["fill", "pattern"]).into_iter();
    // `fill=none` written out loud, so that a `shading=` in the same sentence
    // is refused instead of quietly filling a face that was just taken away.
    let mut bare = false;
    if let Some(k) = paint.next() {
        if k.name == "fill" {
            if let Some(c) = paint_of(&k, diags) {
                bare = c.is_none();
                style.fill = c;
            }
        } else if let Some(tile) = tile_of(&k, diags) {
            style.fill = Some(Paint::Pattern {
                tile,
                // TikZ's `pattern color` starts out black; here it starts out
                // as the ink a statement that writes none of its own gets, or a
                // pattern on the dark background would be invisible.
                color: palette::text(),
            });
        }
    }
    if let Some(k) = keys.take("patterncolor") {
        // TikZ stores the colour and hands it to the pattern when the options
        // run, so it does not matter which side of `pattern=` it is written on;
        // here both orders land in the same place for the same reason.
        match color_of(&k, diags) {
            Some(Some(c)) => match &mut style.fill {
                Some(Paint::Pattern { tile, .. }) if tile.backdrop().is_some() => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "这块瓦片自带颜色（库里的 `inherently colored` 那几块），\
                              `patterncolor=` 换不掉它；要一种颜色的图案写 `dots` 或 \
                             `bricks`"
                            .to_string(),
                    });
                }
                Some(Paint::Pattern { color, .. }) => *color = c,
                _ => diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`patterncolor=` 要给图案换颜色，这一句得先有 `pattern=`"
                        .to_string(),
                }),
            },
            Some(None) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`patterncolor=` 要一个颜色；不要图案写 `fill=none`".to_string(),
            }),
            // `color_of` has already said what is wrong with the value.
            None => {}
        }
    }
    if let Some(k) = keys.take("shading") {
        shading_of(&k, style, bare, diags);
    }
    if let Some(k) = keys.take("shadeangle") {
        // TikZ's `shading angle` turns the shading, not the shape. It only
        // means something under a gradient that has a direction, so a solid
        // fill, and a ramp that runs outwards, are refused rather than left
        // looking set.
        match k.value {
            Some(Value::Num(n)) => match &mut style.fill {
                Some(Paint::Shade { angle, .. }) => *angle = n as f32,
                Some(Paint::Radial { .. } | Paint::Ball(_)) => diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg:
                        "`shadeangle=` 说的是直坡的方向：径向的坡四面一样，没有方向可转"
                            .to_string(),
                }),
                _ => diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`shadeangle=` 要有渐变的 `fill=`：它说这层渐变朝哪边走"
                        .to_string(),
                }),
            },
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`shadeangle=` 要一个角度（度）：90 是从左到右".to_string(),
            }),
        }
    }
    if let Some(k) = keys.take("double")
        && let Some(c) = color_of(&k, diags)
    {
        style.double = c;
    }
    if let Some(k) = keys.take("fillrule") {
        style.fillrule = match k.value {
            Some(Value::Ident(ref s)) if s == "evenodd" => FillRule::EvenOdd,
            Some(Value::Ident(ref s)) if s == "nonzero" => FillRule::NonZero,
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`fillrule=` 要 `nonzero` 或 `evenodd`".to_string(),
                });
                FillRule::NonZero
            }
        };
    }
    // A width is a number of pixels or one of TikZ's seven names. The names
    // exist because 0.4pt and 1.2pt are the two ends of a range nobody wants to
    // remember; here they are kept as names that resolve through `PT`, so a
    // figure that says `width=thick` and a figure that says `width=1.68695`
    // draw the same line.
    if let Some(k) = keys.take("width")
        && let Some(w) = width_of(&k, diags)
    {
        style.width = w;
    }
    // The core has two ways of being said: its own thickness, or the distance
    // between the centres of the two lines, which TikZ calls `double distance
    // between line centers`. They are one number apart — the centre distance
    // holds the core plus one border — so both at once is a contradiction, not
    // an order of precedence.
    let core_key = keys.take("core");
    let centers_key = keys.take("centers");
    let both = core_key.is_some() && centers_key.is_some();
    if both {
        let line = core_key.as_ref().map(|k| k.line).unwrap_or(0);
        diags.push(Diag {
            line,
            col: 1,
            msg: "`core=` 与 `centers=` 是同一个厚度的两种数法，写一个就够了"
                .to_string(),
        });
    }
    if let Some(k) = core_key.filter(|_| !both) {
        // TikZ's `double distance` is the thickness of the second pass, not the
        // gap between the two lines, so it is a width and it only means
        // anything under a doubled stroke. Saying it without `double=` would
        // otherwise change nothing at all.
        match k.value {
            Some(Value::Num(n)) if n >= 0.0 => {
                if style.double.is_some() {
                    style.core = Some(n as f32);
                } else {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`core=` 要有 `double=`：它是双线中间那道芯的宽度"
                            .to_string(),
                    });
                }
            }
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`core=` 要一个不小于 0 的数".to_string(),
            }),
        }
    }
    if let Some(k) = centers_key.filter(|_| !both) {
        // `double distance between line centers` counts from the middle of one
        // line to the middle of the other (`pgfmanual-en-tikz-actions.tex:563`).
        // A centre distance holds one border and the core, so the core is it
        // minus the width; the first pass is `2 * width + core`, which is the
        // manual's `width + distance`.
        match k.value {
            Some(Value::Num(_)) if style.double.is_none() => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`centers=` 要有 `double=`：它说的是两条线的中心隔多远".to_string(),
            }),
            Some(Value::Num(n)) if (n as f32) <= style.width => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "`centers=` 是两条线的中心距，要比线宽 {} 大：减掉线宽才是芯的厚度，\
                     现在只剩 {}",
                    fmt_num(style.width),
                    fmt_num(n as f32 - style.width)
                ),
            }),
            Some(Value::Num(n)) => style.core = Some(n as f32 - style.width),
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`centers=` 要一个数：两条线的中心隔多远".to_string(),
            }),
        }
    }
    // A pattern is a list of lengths, on and off in turn, or one of TikZ's
    // thirteen names. `solid` is a name for having no pattern at all, which is
    // why it comes back as the inner `None`. The named patterns that begin with
    // a dot measure their dots by the line width, so this has to be read after
    // `width=` — the same order the `centers=` block depends on, and for the
    // same reason: one key is written in terms of another.
    if let Some(k) = keys.take("dash") {
        let (line, col) = (k.line, k.col);
        let mut bad = false;
        match k.value {
            Some(Value::Pair(a, b)) => match Dash::of(&[a, b]) {
                Some(p) => style.dash = Some(p),
                None => bad = true,
            },
            // `(2, 3, 4, 4)`: three or more numbers in parentheses come in as a
            // list, and two as a coordinate, which is the same two numbers.
            Some(Value::List(ref v)) => match Dash::of(v) {
                Some(p) => style.dash = Some(p),
                None => bad = true,
            },
            Some(Value::Coord(Coord::Abs(a, b))) => match Dash::of(&[a, b]) {
                Some(p) => style.dash = Some(p),
                None => bad = true,
            },
            Some(Value::Ident(ref s)) => match named_dash(s, style.width) {
                // `solid` comes back as `Some(None)`: a name for no pattern.
                Some(p) => style.dash = p,
                None => {
                    diags.push(Diag {
                        line,
                        col,
                        msg: format!(
                            "`dash={s}` 不认识：要么一串长度，要么 {}",
                            dash_names()
                        ),
                    });
                }
            },
            _ => bad = true,
        }
        if bad {
            diags.push(Diag {
                line,
                col,
                msg: "`dash=` 要 `段长,间隔`、方括号里的偶数个长度（`[2, 1, 4, 1]`，\
                      交替画与不画），或一个名字：`dashed` 是 `3pt` 与 `3pt`"
                    .to_string(),
            });
        }
    }
    if let Some(n) = keys.num("dashphase", diags) {
        style.dashphase = n;
    }
    // `dashexpand` is TikZ's `dash expand off`: the gaps stretch so that the
    // pattern fills the path. The arithmetic wants one on and one off, so a
    // pattern of more parts, or none at all, is refused here rather than
    // quietly drawn as if the key were not there.
    if let Some(k) = keys.take("dashexpand") {
        if k.value.is_some() {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`dashexpand` 是裸标志，不写值".to_string(),
            });
        }
        match style.dash {
            Some(d) if d.parts().len() == 2 => style.dashexpand = true,
            Some(_) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg:
                    "`dashexpand` 只对一段画、一段空的图案有效：它要把图案重写成那两段，\
                      `dash=(20, 10, 4, 10)` 的第二段画会被吞掉"
                        .to_string(),
            }),
            None => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`dashexpand` 要与 `dash=` 一起写：它说的是那个图案的空档怎么分"
                    .to_string(),
            }),
        }
    }
    if let Some(k) = keys.take("arrow") {
        match k.value {
            Some(Value::Str(ref spec)) => {
                match tips::read(spec, style.width, style.core) {
                    Ok((arrow, heads)) => {
                        style.arrow = arrow;
                        style.heads = heads;
                    }
                    Err(msg) => {
                        diags.push(Diag {
                            line: k.line,
                            col: k.col,
                            msg,
                        });
                        style.arrow = Arrow::No;
                    }
                }
            }
            Some(Value::Ident(ref s)) => {
                style.arrow = match s.as_str() {
                    "start" => Arrow::Start,
                    "end" => Arrow::End,
                    "both" => Arrow::Both,
                    "none" => Arrow::No,
                    _ => {
                        diags.push(Diag {
                            line: k.line,
                            col: k.col,
                            msg: format!(
                                "`arrow={s}` 不认识，只有 `start` `end` `both` `none`，\
                             或者引号里的箭头样式（`arrow=\"-Stealth\"`）"
                            ),
                        });
                        Arrow::No
                    }
                }
            }
            _ => style.arrow = Arrow::No,
        };
        // `fill=pgffillcolor` hands the tips the path's own fill, so a fill that
        // is a ramp has to be refused here: a ramp shows a different colour at
        // every place on the shape, and a tip is one colour.
        if matches!(
            style.fill,
            Some(Paint::Shade { .. } | Paint::Radial { .. } | Paint::Ball(_))
        ) && style
            .heads
            .at(Arrow::Start)
            .iter()
            .chain(style.heads.at(Arrow::End))
            .any(|t| t.fill == TipFill::Path)
        {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg:
                    "`fill=pgffillcolor` 要路径的 `fill=` 是平涂：渐变每一处颜色都不同，\
                      给不了尖一种颜色"
                        .to_string(),
            });
        }
    }
    if let Some(k) = keys.take("tips") {
        style.tips = match k.value {
            None => Tips::Always,
            Some(Value::Ident(ref s)) => match s.as_str() {
                "true" => Tips::Always,
                "proper" => Tips::Proper,
                "never" | "false" => Tips::Never,
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`tips={s}` 不认识：要 `true` `proper` `never` 或 `false`。\
                             TikZ 的 `on draw` 与 `on proper draw` 就是前两个——\
                             这里的尖本来就画在描边上"
                        ),
                    });
                    Tips::Always
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`tips=` 要一个词：`true` `proper` `never` 或 `false`"
                        .to_string(),
                });
                Tips::Always
            }
        };
    }
    if let Some(k) = keys.take("cap") {
        style.cap = match k.value {
            Some(Value::Ident(ref s)) if s == "round" => Cap::Round,
            Some(Value::Ident(ref s)) if s == "rect" => Cap::Rect,
            Some(Value::Ident(ref s)) if s == "butt" => Cap::Butt,
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`cap=` 要 `butt` `rect` 或 `round`".to_string(),
                });
                Cap::Butt
            }
        };
    }
    if let Some(k) = keys.take("join") {
        style.join = match k.value {
            Some(Value::Ident(ref s)) if s == "miter" => Join::Miter,
            Some(Value::Ident(ref s)) if s == "round" => Join::Round,
            Some(Value::Ident(ref s)) if s == "bevel" => Join::Bevel,
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`join=` 要 `miter` `round` 或 `bevel`".to_string(),
                });
                Join::Miter
            }
        };
    }
    if let Some(k) = keys.take("miterlimit") {
        // TikZ's `miter limit`, initially 10: how far a spike may run past the
        // vertex, in multiples of the line width, before the join turns into a
        // bevel. SVG measures the same ratio, but its own floor is 1 and its
        // own default 4, so this number is always written out under `miter`.
        match k.value {
            Some(Value::Num(n)) if n >= 1.0 => {
                if style.join == Join::Miter {
                    style.miterlimit = n as f32;
                } else {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`miterlimit=` 只在 `join=miter` 上有意义".to_string(),
                    });
                }
            }
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`miterlimit=` 要一个不小于 1 的数，SVG 的上限从 1 起".to_string(),
            }),
        }
    }
    // `zigzag` is TikZ's `decorate, decoration=zigzag` without the two keys it
    // takes to say it: the path is walked with the decoration's own starting
    // numbers, 10pt of segment and 2.5pt of amplitude. Everything the flag
    // changes is geometry, so it is read here and applied in `push`.
    if keys.flag("zigzag", diags) {
        style.zigzag = true;
    }
    // `shadow` is TikZ's `circular drop shadow`, and `shadowscale=` the one key
    // of it worth writing: the copy is otherwise the style's own numbers
    // (`libraries/tikzlibraryshadows.code.tex:69-81`). Both are read together so
    // that either order is the same statement, the way `pattern` and
    // `patterncolor` are.
    let scale_key = keys.take("shadowscale");
    let mut scale = None;
    let mut bad = false;
    if let Some(k) = &scale_key {
        match k.value {
            Some(Value::Num(n)) if n > 0.0 => scale = Some(n as f32),
            Some(Value::Num(_)) => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`shadowscale=` 要一个正数：影比原形大多少倍".to_string(),
                });
                bad = true;
            }
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`shadowscale=` 要一个数：影比原形大多少倍".to_string(),
                });
                bad = true;
            }
        }
    }
    let wants = keys.flag("shadow", diags);
    if wants {
        style.shadow = Some(scale.unwrap_or(SHADOW_SCALE));
    } else if let Some(k) = scale_key.filter(|_| !bad) {
        // TikZ keeps `shadow scale` as a value the style reads when it runs, so
        // writing it alone leaves the path unshadowed and says nothing. Here it
        // is refused: a number that changes no drawing is a mistake.
        diags.push(Diag {
            line: k.line,
            col: k.col,
            msg: "`shadowscale=` 要有 `shadow`：它只说影比原形大多少".to_string(),
        });
    }
    // `fading=` is TikZ's `path fading`: the four straight names of the fadings
    // library, the four circular ones, or `none`; `fadingangle=` is its `fading
    // angle`. Both are read here and both are refused where they would change
    // nothing: a ramp needs a shape to be fitted over, and an angle needs a
    // straight ramp to turn.
    let angle_key = keys.take("fadingangle");
    let mut angle = 0.0;
    let mut angle_ok = false;
    if let Some(k) = &angle_key {
        match k.value {
            Some(Value::Num(n)) => {
                angle = n as f32;
                angle_ok = true;
            }
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`fadingangle=` 要一个角度（度），与 `rotate=` 一样逆时针量"
                    .to_string(),
            }),
        }
    }
    match keys.take("fading") {
        Some(k) => match k.value {
            Some(Value::Ident(ref word)) if word == "none" => {}
            Some(Value::Ident(ref word)) => {
                if let Some(side) = Side::of(word) {
                    style.fading = Some(Fading::Side { side, angle });
                } else {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "`fading={word}` 不认识；四个方向是 `south` `north` `east` \
                             `west`（这个方向淡掉），径向的四个要放进引号、照库里的名字\
                             写：{}；`none` 表示不淡",
                            RADIAL_NAMES.join("、")
                        ),
                    });
                }
            }
            // The circular names of the fadings library hold spaces and end in
            // a number, so they are written the way the library spells them,
            // inside quotes — the same treatment an arrow style gets.
            Some(Value::Str(ref name)) => match radial_fading(name) {
                Some(fade) => {
                    // A circular ramp is fitted to the box's two half-axes; a
                    // turned one would want another ellipse, and no example
                    // asks for it, so the key is refused instead of ignored.
                    if let Some(k) = angle_key.filter(|_| angle_ok) {
                        diags.push(Diag {
                            line: k.line,
                            col: k.col,
                            msg: "`fadingangle=` 只转四个方向词写的那条直坡；径向的淡出\
                                  铺在框的内接椭圆上，这里不给它转角"
                                .to_string(),
                        });
                    }
                    style.fading = Some(fade);
                }
                None => diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "`fading=\"{name}\"` 不认识；径向的四个名字是 {}",
                        RADIAL_NAMES.join("、")
                    ),
                }),
            },
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`fading=` 要一个名字：裸词 `south` `north` `east` `west` 或 `none`，\
                      径向的四个用引号照库里的写法（\"circle with fuzzy edge 15 \
                      percent\"、\"fuzzy ring 15 percent\"）"
                    .to_string(),
            }),
        },
        None => {
            if let Some(k) = angle_key.filter(|_| angle_ok) {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`fadingangle=` 要有 `fading=`：它只说那层淡出往哪边转"
                        .to_string(),
                });
            }
        }
    }
    if let Some(k) = keys.take("opacity") {
        if let Some(Value::Num(n)) = k.value {
            let a = n.clamp(0.0, 1.0) as f32;
            if let Some(c) = style.stroke {
                style.stroke = Some(Rgba::with_alpha(c.r, c.g, c.b, c.a * a));
            }
            if let Some(c) = style.double {
                style.double = Some(Rgba::with_alpha(c.r, c.g, c.b, c.a * a));
            }
            if let Some(p) = style.fill {
                style.fill = Some(p.fade(a));
            }
        } else {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`opacity=` 要一个 0 到 1 的数".to_string(),
            });
        }
    }
}

/// Where a `parabola`'s bend sits when it is not written as a point: `at` of
/// the way along the chord from `a` to `b`, lifted by `height` along `up`.
///
/// TikZ's `parabola height` is `bend pos=.5` plus a `bend` of `+(0,h)`, so the
/// height is a step in the drawing's own frame — a turned group lifts the bend
/// the way it turns a `++` step.
fn bend_on(a: P, b: P, at: f32, height: f32, up: P) -> P {
    P::new(
        a.x + (b.x - a.x) * at + up.x * height,
        a.y + (b.y - a.y) * at + up.y * height,
    )
}

/// The control point of the quadratic from `p` to the bend: half way along
/// horizontally, level with the bend.
fn half_way(p: P, apex: P) -> P {
    P::new(0.5 * (p.x + apex.x), apex.y)
}

/// Where a `-|` or `|-` step turns.
///
/// `-|` is "first horizontal, then vertical" (`pgfmanual-en-tikz-paths.tex:282`),
/// so it keeps the height it started at and takes the `x` it is going to; `|-`
/// keeps the `x` (`:305`). Every other step turns nowhere, and the point the
/// path is pulled toward is the far end itself.
fn corner_of(a: P, b: P, leg: Leg) -> P {
    match leg {
        Leg::Across => P::new(b.x, a.y),
        Leg::Down => P::new(a.x, b.y),
        Leg::Line | Leg::Sin | Leg::Cos => b,
    }
}

/// Whether two points are the same one, to the precision the drawing keeps.
fn same_point(a: P, b: P) -> bool {
    (a.x - b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4
}

/// The step words a `line` uses, in the order they first appear, so a message
/// about the whole statement can name what is in it.
fn legs_said(steps: &[Leg]) -> String {
    let mut out: Vec<&str> = Vec::new();
    for leg in steps {
        let word = match leg {
            Leg::Line => continue,
            Leg::Sin => "`sin`",
            Leg::Cos => "`cos`",
            Leg::Across => "`-|`",
            Leg::Down => "`|-`",
        };
        if !out.contains(&word) {
            out.push(word);
        }
    }
    out.join(" / ")
}

/// Widens the gaps of a dash pattern so that the pattern fills the path.
///
/// TikZ's `dash expand off` (`tikz.code.tex:154-186`): the dashes keep the
/// length they were written with and the gaps take up the slack, so the last
/// dash is a whole one instead of one cut short by the end of the path. `len`
/// is the path's own length, before the tips are given their share. Both the
/// pattern and the phase come out changed — the pattern starts one dash in —
/// and both are what the writer hands to SVG, so nothing downstream has to
/// know the key was written.
fn stretched(item: &mut Item, len: f32) {
    let Some(style) = item.style_mut() else {
        return;
    };
    if !style.dashexpand {
        return;
    }
    let Some(dash) = style.dash else {
        return;
    };
    if let Some((dash, phase)) = dash.stretched(len, style.dashphase) {
        style.dash = Some(dash);
        style.dashphase = phase;
    }
}

/// The copy a `shadow` draws under a shape, or `None` when nothing casts one.
///
/// TikZ's `circular drop shadow` is a preaction: the path is walked again, grown
/// about the middle of its own bounding box, shifted down and to the right, and
/// filled with half grey that fades out towards the box's edge
/// (`libraries/tikzlibraryshadows.code.tex:69-81`). The growth and the shift are
/// the whole of the geometry, and both are about the box the path covers, not
/// about a centre the shape was drawn around — which is why a zigzagged circle
/// casts a shadow of the zigzag.
///
/// The face is only read to measure text, and a run of text carries no style to
/// cast a shadow with, so the built-in one answers every question asked here.
fn shadow_copy(item: &Item) -> Option<Item> {
    let scale = item.style()?.shadow?;
    let b = item_bounds(item, Font::builtin())?;
    let c = P::new((b.min.x + b.max.x) / 2.0, (b.min.y + b.max.y) / 2.0);
    // `.3ex` each way, down and right: the values inside `circular drop shadow`,
    // measured in the default face at the default size.
    let nudge = 0.3 * Font::builtin().x_height() * 12.0;
    let at = |p: P| {
        P::new(
            c.x + (p.x - c.x) * scale + nudge,
            c.y + (p.y - c.y) * scale - nudge,
        )
    };
    let style = Style {
        fill: Some(Paint::Fade(SHADOW_GREY)),
        ..Style::default()
    };
    Some(match item {
        Item::Line { pts, closed, .. } => Item::Line {
            pts: pts.iter().map(|p| at(*p)).collect(),
            closed: *closed,
            style,
        },
        Item::Curve { p0, c1, c2, p3, .. } => Item::Curve {
            p0: at(*p0),
            c1: at(*c1),
            c2: at(*c2),
            p3: at(*p3),
            style,
        },
        // A uniform growth keeps an arc an arc: its centre moves, its radius
        // grows, and the two angles are angles.
        Item::Arc {
            center,
            r,
            from,
            to,
            ..
        } => Item::Arc {
            center: at(*center),
            r: r * scale,
            from: *from,
            to: *to,
            style,
        },
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            ..
        } => Item::Wedge {
            center: at(*center),
            inner: inner * scale,
            outer: outer * scale,
            from: *from,
            to: *to,
            style,
        },
        Item::Rect {
            min, max, radius, ..
        } => Item::Rect {
            min: at(*min),
            max: at(*max),
            radius: radius * scale,
            style,
        },
        Item::Path { subpaths, .. } => Item::Path {
            subpaths: subpaths
                .iter()
                .map(|sub| Subpath {
                    start: at(sub.start),
                    segs: sub
                        .segs
                        .iter()
                        .map(|seg| match seg {
                            Seg::Line(to) => Seg::Line(at(*to)),
                            Seg::Curve { c1, c2, to } => Seg::Curve {
                                c1: at(*c1),
                                c2: at(*c2),
                                to: at(*to),
                            },
                        })
                        .collect(),
                    closed: sub.closed,
                })
                .collect(),
            style,
        },
        Item::Circle { center, r, .. } => Item::Circle {
            center: at(*center),
            r: r * scale,
            style,
        },
        Item::Ellipse { center, rx, ry, .. } => Item::Ellipse {
            center: at(*center),
            rx: rx * scale,
            ry: ry * scale,
            style,
        },
        // Everything else draws no path: `Item::style` has already turned away
        // the runs of text and the clips, and a point is a place, not a shape.
        Item::Text { .. }
        | Item::Math { .. }
        | Item::Point { .. }
        | Item::Clip { .. } => {
            return None;
        }
    })
}

/// Replaces a path with the saw-tooth `zigzag` would put in its place.
///
/// The decoration is not a second drawing laid over the first: TikZ hands the
/// decorated path to the renderer in place of the original, so the stroke, the
/// paint and the tips all land on the teeth. That is why this turns the item
/// into a `Line` of the walked points and keeps the style, rather than emitting
/// a second item. A path of no length keeps its own geometry: there is no
/// direction along it for a tooth to stand on.
fn zigzagged(item: Item) -> Item {
    let Some(style) = item.style().copied() else {
        return item;
    };
    if !style.zigzag {
        return item;
    }
    let Some(path) = geom::resolve(&item) else {
        return item;
    };
    let Some(pts) = geom::zigzag(&path, ZIGZAG_SEG, ZIGZAG_AMP) else {
        return item;
    };
    Item::Line {
        pts,
        closed: path.closed,
        style,
    }
}

/// Gives up the end of a path that an open arrow tip would leave visible.
///
/// TikZ shortens every path that carries a tip; here only the paths where it
/// shows are shortened. A filled head covers the end of the line, so moving it
/// would change the `d` string and not the picture, and the goldens rest on
/// that string; an open head is hollow, and a line running through it up to the
/// tip is a different drawing. A cap wears the line's own width, so the stroke
/// has to stop under it or its round cap pokes out. `length - inset` is how much
/// TikZ gives up for an open tip and the cap's own length for a cap, and the
/// same amount is taken here, along the end's own tangent (TikZ's `quick`).
///
/// A tip longer than the last segment stops at that segment's far point: TikZ
/// eats whole segments and warns, which is a second pass this does not do.
fn shortened(mut item: Item) -> Item {
    // The path's own length, before the tips are given their share: that is
    // the length TikZ measures the dash pattern against, so a dashed line
    // wearing a tip keeps the pattern it would have had without one.
    let len = geom::resolve(&item).map_or(0.0, |p| geom::length(&p));
    stretched(&mut item, len);
    let (style, closed) = match &item {
        Item::Line { style, closed, .. } => (*style, *closed),
        Item::Curve { style, .. } => (*style, false),
        Item::Arc { style, .. } => (*style, false),
        Item::Path { style, subpaths } => (*style, subpaths.iter().any(|s| s.closed)),
        _ => return item,
    };
    if closed || matches!(style.arrow, Arrow::No) {
        return item;
    }
    // A path with no length has nothing to give up — cutting it would only move
    // an arc's angles — and `tips=` can drop the heads altogether; either way
    // the geometry stays exactly as written.
    if len <= 0.0 || !style.heads_drawn(len) {
        return item;
    }
    let (start, end) = tips::shortening(&style.heads, style.arrow, style.width);
    if start <= 0.0 && end <= 0.0 {
        return item;
    }
    // Two ways to give up the last few pixels. Following the curve leaves a
    // piece of the same cubic, which is what the tips are measured against and
    // what every curved end here did before `quick` was read: it is the
    // `bending` library's way (`pgfmanual-en-tikz-arrows.tex:1155-1160`).
    // Along the tangent is TikZ's cheaper one, and it does reshape the rest of
    // the curve — the manual calls that "much sharper curvature near its end"
    // (`:1093-1113`) — so it only happens where `quick` was written.
    let quick_start = style.heads.cuts_quickly(Arrow::Start);
    let quick_end = style.heads.cuts_quickly(Arrow::End);
    match &mut item {
        Item::Line { pts, .. } => {
            let n = pts.len();
            if n >= 2 {
                if end > 0.0 {
                    pts[n - 1] = towards(pts[n - 1], pts[n - 2], end);
                }
                if start > 0.0 {
                    pts[0] = towards(pts[0], pts[1], start);
                }
            }
        }
        Item::Curve { p0, c1, c2, p3, .. } => {
            let (mut a, mut b, mut c, mut d) = (*p0, *c1, *c2, *p3);
            if end > 0.0 {
                if quick_end {
                    // The end slides back along the line to the second support
                    // point, which is the tangent at the end; the supports stay
                    // where they were, so the tangent keeps its direction and
                    // the curve inside them bends a little more.
                    d = towards(d, c, end);
                } else {
                    (a, b, c, d) = geom::sub_cubic(a, b, c, d, end, true);
                }
            }
            if start > 0.0 {
                if quick_start {
                    a = towards(a, b, start);
                } else {
                    (a, b, c, d) = geom::sub_cubic(a, b, c, d, start, false);
                }
            }
            *p0 = a;
            *c1 = b;
            *c2 = c;
            *p3 = d;
        }
        Item::Arc {
            r,
            from,
            to,
            style: arc_style,
            ..
        } => {
            // An arc's end can only move along the circle it is already on, so
            // there is no tangent to slide it down: a `quick` here cuts the way
            // it always did, and the writer is told so by the flag going away.
            arc_style.heads.quick_start = false;
            arc_style.heads.quick_end = false;
            if *r > 0.0 {
                let sign = if *to < *from { -1.0 } else { 1.0 };
                if start > 0.0 {
                    *from += sign * (start / *r).to_degrees();
                }
                if end > 0.0 {
                    *to -= sign * (end / *r).to_degrees();
                }
                // An arc that swallows itself would be drawn backwards; leave a
                // thousandth of a degree rather than flip the sweep.
                if (*to - *from).abs() < 1e-3 {
                    *to = *from + sign * 1e-3;
                }
            }
        }
        Item::Path { subpaths, .. } => {
            let n = subpaths.len();
            if n == 0 {
                return item;
            }
            if end > 0.0 {
                let last = &mut subpaths[n - 1];
                let segs = last.segs.len();
                if segs > 0 {
                    let prev = if segs >= 2 {
                        seg_end(&last.start, &last.segs[segs - 2])
                    } else {
                        last.start
                    };
                    cut_end(&mut last.segs[segs - 1], prev, end, quick_end);
                }
            }
            if start > 0.0 {
                let first = &mut subpaths[0];
                if !first.segs.is_empty() {
                    let first_end = seg_end(&first.start, &first.segs[0]);
                    first.start = cut_start(
                        first.start,
                        &mut first.segs[0],
                        first_end,
                        start,
                        quick_start,
                    );
                }
            }
        }
        _ => {}
    }
    item
}

/// Where a segment ends, given where it starts.
fn seg_end(_from: &P, seg: &Seg) -> P {
    match seg {
        Seg::Line(to) => *to,
        Seg::Curve { to, .. } => *to,
    }
}

/// The point `d` along the way from `from` to `towards`, stopping short of it.
fn towards(from: P, towards: P, d: f32) -> P {
    let (dx, dy) = (towards.x - from.x, towards.y - from.y);
    let len = dx.hypot(dy);
    if len < 1e-6 {
        return from;
    }
    let d = d.min(len * 0.999);
    P::new(from.x + dx / len * d, from.y + dy / len * d)
}

/// Pulls a path segment's end back by `d`, keeping its end tangent.
///
/// The end follows the curve unless `quick` says to slide it along the tangent,
/// which is the same two answers a lone cubic gets above.
fn cut_end(seg: &mut Seg, prev: P, d: f32, quick: bool) {
    match seg {
        Seg::Line(to) => *to = towards(*to, prev, d),
        Seg::Curve { c1, c2, to } => {
            if quick {
                *to = towards(*to, *c2, d);
                return;
            }
            let (_, b, c, e) = geom::sub_cubic(prev, *c1, *c2, *to, d, true);
            *c1 = b;
            *c2 = c;
            *to = e;
        }
    }
}

/// The same at the start of the path, which is the item's own point.
fn cut_start(p: P, seg: &mut Seg, to: P, d: f32, quick: bool) -> P {
    match seg {
        Seg::Line(..) => towards(p, to, d),
        Seg::Curve { c1, c2, .. } => {
            if quick {
                return towards(p, *c1, d);
            }
            let (a, b, c, _) = geom::sub_cubic(p, *c1, *c2, to, d, false);
            *c1 = b;
            *c2 = c;
            a
        }
    }
}
