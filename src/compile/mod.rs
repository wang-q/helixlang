//! AST → IR: style resolution, group transforms, named points.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::font::{Cut, Face, Font};
use crate::ir::{
    Anchor, Arrow, Bounds, Cap, Dash, Fading, Figure, FillRule, Heads, Item, Join,
    MathStyle, P, Paint, Place, Rgba, Seg, Side, Style, Subpath, Tile, Tip, TipFill,
    Tips,
};
use crate::shape::{ANCHORS, Shape, ShapeKind, poly};
use crate::{geom, math, palette, parse, runs, tips, vars};
use parse::{Coord, Diag, Key, Leg, Stmt, Value, nearest};

mod bounds;
mod coords;
mod corners;
mod decorate;
mod grid;
mod marks;
mod shapes;
mod stroke;
mod style;
mod text;

pub(crate) use self::bounds::item_bounds;
use self::bounds::*;
use self::coords::*;
use self::decorate::*;
use self::marks::*;
use self::style::*;
use self::text::*;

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

/// The one word a coordinate may use that the file did not name: `(ink.north)`
/// is the picture's box as it stands when that statement is read.
///
/// TikZ spells it `current bounding box` — a node, so it has a `rectangle`'s
/// anchors and a size that is always the picture's own
/// (`modules/pgfmoduleshapes.code.tex:1116-1123`). A coordinate here cannot
/// hold a space, and the word is a box of ink rather than a page, so it is
/// `ink`.
const INK: &str = "ink";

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

/// A number as a diagnostic writes it: two decimals at most, no trailing zeros.
///
/// A message about a corner has to show the coordinates the author wrote, not
/// `59.999996`: the point of the message is that the number is recognisable.
fn fmt_num(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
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
}
