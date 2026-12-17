//! AST → IR: style resolution, group transforms, named points.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::font::Font;
use crate::ir::{Arrow, Bounds, Figure, FillRule, Item, P, Place};
use crate::shape::{Shape, ShapeKind};
use crate::{ast, geom, tips, vars};
use ast::{Coord, Diag, Key, Stmt, Value};

mod boolean;
mod bounds;
mod chart;
mod content;
mod coords;
mod corners;
mod decorate;
mod grid;
mod keys;
mod library;
pub use library::Library;
mod marks;
mod shapes;
mod stroke;
mod style;
mod text;
mod trees;

pub(crate) use self::bounds::item_bounds;
use self::bounds::*;
use self::coords::*;
use self::decorate::*;
pub use self::style::KEY_NAMES;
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

/// Compiles a figure source with `vars` and a caller-supplied UI font.
///
/// UI widths use the requested cut of `font`; UI vertical metrics use its plain
/// face. Serif and mono retain their built-in metrics. SVG viewers may choose
/// different system fonts, so their displayed bounds can differ.
pub fn compile_with_font(
    src: &str,
    vars: &vars::Vars,
    font: &Font,
) -> Result<Figure, Vec<Diag>> {
    let expanded = crate::vars::substitute_lets_mapped_columns(src, vars, font)?;
    let stmts = crate::parse::parse_subset(&expanded.0)
        .map_err(|diags| remap(diags, &expanded.2, &expanded.3))?;
    compile_stmts(expanded, stmts, font, vars, false).map(|(figure, _)| figure)
}

/// A compiled figure with an origin for each top-level IR item.
#[derive(Clone, Debug)]
pub struct SourceMappedFigure {
    figure: Figure,
    origins: Vec<SourceOrigin>,
}

impl SourceMappedFigure {
    /// Returns the compiled figure.
    pub fn figure(&self) -> &Figure {
        &self.figure
    }

    /// Returns the source location of each top-level IR item, in item order.
    pub fn origins(&self) -> &[SourceOrigin] {
        &self.origins
    }
}

/// The source statement and optional `each` copy that produced an IR item.
///
/// A clip owns a nested origin for each item inside it; every other item has
/// `children` empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceOrigin {
    /// One-based line number in the original source.
    pub line: u32,
    /// One-based `each` body copy, if the item came from an `each` statement.
    pub each_copy: Option<usize>,
    /// Origins of the items inside a clip, in item order.
    pub children: Vec<SourceOrigin>,
}

impl SourceOrigin {
    /// Builds a leaf origin for an item that contains no other items.
    pub fn leaf(line: u32, each_copy: Option<usize>) -> Self {
        SourceOrigin {
            line,
            each_copy,
            children: Vec::new(),
        }
    }
}

/// Compiles a figure and records the source line for each top-level IR item.
///
/// This opt-in path adds source tracking during compilation; [`compile_with_font`]
/// remains the lower-overhead API when the mapping is not needed.
pub fn compile_with_source_map(
    src: &str,
    vars: &vars::Vars,
    font: &Font,
) -> Result<SourceMappedFigure, Vec<Diag>> {
    let expanded = crate::vars::substitute_lets_mapped_columns(src, vars, font)?;
    let stmts = crate::parse::parse_subset(&expanded.0)
        .map_err(|diags| remap(diags, &expanded.2, &expanded.3))?;
    let (figure, origins) = compile_stmts(expanded, stmts, font, vars, true)?;
    Ok(SourceMappedFigure { figure, origins })
}

fn compile_stmts(
    expanded: vars::Expansion,
    stmts: Vec<Stmt>,
    font: &Font,
    data: &vars::Vars,
    trace_sources: bool,
) -> Result<(Figure, Vec<SourceOrigin>), Vec<Diag>> {
    let (src, lets, map, columns, each_copies) = expanded;
    // A figure that never writes `ink` has no reason to pay for measuring it,
    // and the word is written nowhere else in the language. The test is on the
    // text rather than on the parse tree because a coordinate may arrive through
    // a `let` or a style, and both are in the text by then.
    let mut compiler = Compiler {
        data: Some(data),
        ink_wanted: src.contains(INK),
        source_tables: trace_sources.then(|| SourceTables {
            lines: map.clone(),
            each_copies: each_copies.clone(),
        }),
        item_sources: trace_sources.then(Vec::new),
        ..Compiler::default()
    };
    compiler.declare(&stmts);
    compiler.collect(&stmts, Xf::IDENTITY, font);
    compiler.emit_all(&stmts, Xf::IDENTITY, font);
    compiler.close_clips();
    if compiler.diags.is_empty()
        && !compiler.splits.is_empty()
        && compiler.items.len() == compiler.layer_start
    {
        let line = stmts
            .iter()
            .find_map(|stmt| match stmt {
                Stmt::Layer { n, line } if *n == compiler.layer => Some(*line),
                _ => None,
            })
            .expect("a split layer has a top-level declaration");
        compiler.diags.push(Diag {
            line,
            col: 1,
            msg: format!("Layer {} has no items", compiler.layer),
        });
    }
    if compiler.diags.is_empty()
        && compiler
            .items
            .iter()
            .any(|item| !item_drawing_is_finite(item, font))
    {
        compiler.diags.push(Diag {
            line: stmts.last().map(Stmt::line).unwrap_or(1),
            col: 1,
            msg: "Item geometry, drawing bounds, or arc length exceeds the finite numeric range".into(),
        });
    }
    let bounds = compiler.frame_bounds(font);
    if compiler.diags.is_empty() && !bounds.is_finite() {
        compiler.diags.push(Diag {
            line: stmts.last().map(Stmt::line).unwrap_or(1),
            col: 1,
            msg: "The figure bounding box coordinates, width, or height exceed the finite numeric range".into(),
        });
    }
    if !compiler.diags.is_empty() {
        return Err(remap(compiler.diags, &map, &columns));
    }
    let figure = Figure {
        items: compiler.items,
        names: compiler.names,
        bounds,
        splits: compiler.splits,
        lets,
        font: Arc::new(font.clone()),
    };
    Ok((figure, compiler.item_sources.unwrap_or_default()))
}

/// Puts diagnostics back on the lines the author wrote.
///
/// `each` copies a body, so the text the parser sees is longer than the file.
/// The expansion pass keeps a line table; this walks the diagnostics through it.
/// An empty table means nothing was copied, and the numbers are already right.
fn remap(
    diags: Vec<Diag>,
    map: &[u32],
    columns: &[Option<Vec<(u32, u32)>>],
) -> Vec<Diag> {
    if map.is_empty() {
        return diags;
    }
    diags
        .into_iter()
        .map(|d| {
            let at = (d.line as usize).checked_sub(1);
            let line = at.and_then(|i| map.get(i)).copied().unwrap_or(d.line);
            let pos = at
                .and_then(|i| columns.get(i))
                .and_then(Option::as_ref)
                .and_then(|cols| {
                    d.col.checked_sub(1).and_then(|col| cols.get(col as usize))
                })
                .copied()
                .unwrap_or((line, d.col));
            Diag {
                line: pos.0,
                col: pos.1,
                ..d
            }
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
///
/// This only measures the supplied items; it does not run the source compiler's
/// validation or transformations. The caller must supply valid, resolved IR.
pub fn figure_of(items: Vec<Item>) -> Figure {
    figure_of_with(items, Font::builtin())
}

/// [`figure_of`] using `font` for UI text metrics and retaining it for writers.
/// Serif and mono retain their built-in metrics, as in [`compile_with_font`].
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
        ShapeKind::Box => "box",
        ShapeKind::Circle => "circle",
        ShapeKind::Ellipse => "ellipse",
        ShapeKind::Diamond => "diamond",
        ShapeKind::Triangle => "triangle",
        ShapeKind::Dart => "dart",
        ShapeKind::Trapezium => "trapezium",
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

#[derive(Clone, PartialEq)]
struct NamedPath {
    geometry: geom::Path,
    fillrule: FillRule,
}

struct SourceTables {
    lines: Vec<u32>,
    each_copies: Vec<Option<usize>>,
}

impl SourceTables {
    fn at_line(&self, expanded_line: u32) -> SourceOrigin {
        let index = expanded_line.saturating_sub(1) as usize;
        SourceOrigin::leaf(
            self.lines.get(index).copied().unwrap_or(expanded_line),
            self.each_copies.get(index).copied().flatten(),
        )
    }
}

#[derive(Default)]
struct Compiler<'a> {
    repeating: bool,
    data: Option<&'a vars::Vars>,
    names: BTreeMap<String, Place>,
    /// Named world-space geometry and region rules. Path and position names
    /// occupy separate namespaces; `(name, t)` selects the path table.
    paths: BTreeMap<String, NamedPath>,
    /// Compound regions retain their move-to boundaries and have no path parameter.
    regions: BTreeMap<String, Item>,
    /// Group boxes measured by a probe emission. Collection exposes each one
    /// only after walking that group's body, matching `name_group` in writing.
    group_names: BTreeMap<String, Place>,
    styles: Vec<BTreeMap<String, Vec<Key>>>,
    items: Vec<Item>,
    source_tables: Option<SourceTables>,
    item_sources: Option<Vec<SourceOrigin>>,
    active_source: Option<SourceOrigin>,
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
    /// Path names have their own namespace, but are still unique within it.
    declared_paths: BTreeMap<String, u32>,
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
    /// Open top-level and group clips: their starting item index and region.
    /// Group clips close when their body ends; top-level clips close after the
    /// last statement. The outermost entry also determines pending ink bounds.
    clips: Vec<(usize, Item, Option<SourceOrigin>)>,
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

/// How many collected place names a statement tree can add, including group
/// bodies: points, crossings, and named rectangles, ellipses, and circles. A
/// name chain can be no longer than this, so it also bounds `collect`'s sweeps.
fn place_count(stmts: &[Stmt]) -> usize {
    stmts
        .iter()
        .map(|stmt| match stmt {
            Stmt::Point { .. } | Stmt::Meet { .. } => 1,
            Stmt::Tree { keys, .. }
            | Stmt::Rect { keys, .. }
            | Stmt::Ellipse { keys, .. }
            | Stmt::Circle { keys, .. } => usize::from(keyed_name(keys).is_some()),
            Stmt::Group { body, .. } => place_count(body),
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
            other => usize::from(path_binding(other).is_some()),
        })
        .sum()
}

/// Named groups become available only after their bodies have been written,
/// but a body may depend on places and paths collected in earlier rounds.
fn group_count(stmts: &[Stmt]) -> usize {
    stmts
        .iter()
        .map(|stmt| match stmt {
            Stmt::Group { keys, body, .. } => {
                usize::from(keyed_name(keys).is_some()) + group_count(body)
            }
            _ => 0,
        })
        .sum()
}

fn group_names(stmts: &[Stmt], names: &mut Vec<String>) {
    for stmt in stmts {
        if let Stmt::Group { keys, body, .. } = stmt {
            if let Some(name) = keyed_name(keys) {
                names.push(name.to_string());
            }
            group_names(body, names);
        }
    }
}

/// A named stroke and the statement keys that define its region rule.
fn path_binding(stmt: &Stmt) -> Option<(&str, &[Key])> {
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
    keyed_name(keys).map(|name| (name, keys.as_slice()))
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

impl Compiler<'_> {
    /// Pass zero: who claimed which word.
    ///
    /// TikZ lets a later `\xdef` overwrite an earlier name, and the figure goes
    /// on drawing — with one shape where the author meant two. A word that is
    /// already taken is reported where the second one is written, which is the
    /// only place the mistake can be seen.
    fn declare(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            let path_name = match stmt {
                Stmt::Boolean { keys, .. }
                | Stmt::SvgPath { keys, .. }
                | Stmt::Paths { keys, .. } => keyed_name(keys),
                _ => path_binding(stmt).map(|(name, _)| name),
            };
            if let Some(name) = path_name {
                if name == INK {
                    self.diags.push(Diag {
                        line: stmt.line(),
                        col: 1,
                        msg: format!(
                            "`{INK}` is reserved for the box up to here (§2.4): choose another name"
                        ),
                    });
                }
                if let Some(first_line) = self.declared_paths.get(name) {
                    self.diags.push(Diag {
                        line: stmt.line(),
                        col: 1,
                        msg: format!(
                            "Path name `{name}` is already taken by a path on line {first_line}"
                        ),
                    });
                } else {
                    self.declared_paths.insert(name.to_string(), stmt.line());
                }
            }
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
                self.declare_place(name, what, stmt.line());
            }
            if let Stmt::Tree { keys, newick, .. } = stmt
                && let Some(prefix) = keyed_name(keys)
                && let Ok(root) = trees::root(newick, keys, false)
            {
                root.walk(&mut |node| {
                    if node.name.is_empty() {
                        return;
                    }
                    let name = format!("{prefix}_{}", node.name);
                    if node.name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                        self.declare_place(&name, "tree", stmt.line());
                    } else {
                        self.diags.push(Diag {
                            line: stmt.line(),
                            col: 1,
                            msg: format!(
                                "Tree point `{name}` needs a label containing only letters, digits and underscores"
                            ),
                        });
                    }
                });
            }
            // A group's own name is claimed before its body, so an outer group
            // and an inner one that want the same word report the outer first.
            if let Stmt::Group { body, .. } = stmt {
                self.declare(body);
            }
        }
    }

    fn tree_points(&mut self, prefix: &str, nodes: &[crate::tree::Placed], place: Xf) {
        for node in nodes {
            if !node.name.is_empty() {
                let p = place.apply(P::new(node.x, node.y));
                let value = if let Some(mut frame) = node.frame {
                    let u = place.vector(P::new(frame.u.0, 0.));
                    let v = place.vector(P::new(0., frame.v.1));
                    frame.center = p;
                    frame.u = (u.x, u.y);
                    frame.v = (v.x, v.y);
                    Place::Shape(frame)
                } else {
                    Place::Point(p)
                };
                self.names.insert(format!("{prefix}_{}", node.name), value);
            }
        }
    }

    fn declare_place(&mut self, name: &str, what: &'static str, line_no: u32) {
        if name == INK {
            self.diags.push(Diag {
                line: line_no,
                col: 1,
                msg: format!(
                    "`{INK}` is reserved for the box up to here (§2.4): choose another name"
                ),
            });
        }
        match self.declared.get(name) {
            Some((line, first)) => self.diags.push(Diag {
                line: line_no,
                col: 1,
                msg: format!(
                    "Name `{name}` is already taken by `{first}` on line {line}"
                ),
            }),
            None => {
                self.declared.insert(name.to_string(), (line_no, what));
            }
        }
    }

    /// Pass one: every `point` and every named path, in world space. Names are
    /// usable before they are written, which is what makes a figure read
    /// top-down; a point may sit on a path and a path may end on a point, so one
    /// sweep resolves one link of either chain — sweep until neither table moves.
    ///
    /// The number of named places and paths bounds the rounds: a chain can be
    /// no longer than the things it runs through.
    fn collect(&mut self, stmts: &[Stmt], xf: Xf, font: &Font) {
        for _ in 0..=place_count(stmts) + path_count(stmts) + group_count(stmts) {
            self.forget_group_names();
            let before = (
                self.names.clone(),
                self.paths.clone(),
                self.group_names.clone(),
            );
            self.collect_pass(stmts, xf, font);
            self.forget_group_names();
            let mut carry = None;
            self.collect_paths(stmts, xf, &mut carry);
            self.forget_group_names();
            self.collect_points_reverse(stmts, xf);
            self.group_names = if group_count(stmts) == 0 {
                BTreeMap::new()
            } else {
                self.probe_group_names(stmts, xf, font)
            };
            if self.names == before.0
                && self.paths == before.1
                && self.group_names == before.2
            {
                return;
            }
        }
    }

    /// Resolve point-to-point chains in reverse source order after the regular
    /// collection pass has made later shapes and paths available.
    fn collect_points_reverse(&mut self, stmts: &[Stmt], xf: Xf) {
        self.styles.push(BTreeMap::new());
        for stmt in stmts {
            if let Stmt::Style { name, keys, .. } = stmt {
                self.styles
                    .last_mut()
                    .expect("scope")
                    .insert(name.clone(), keys.clone());
            }
        }
        for stmt in stmts.iter().rev() {
            match stmt {
                Stmt::Point { at, name, .. } => {
                    if let Some(point) = self.silent_point(at, xf) {
                        self.names.insert(name.clone(), Place::Point(point));
                    }
                }
                Stmt::Group { keys, body, .. } => {
                    let inner = self.group_xf(keys, xf);
                    self.collect_points_reverse(body, inner);
                }
                _ => {}
            }
        }
        self.styles.pop();
    }

    fn forget_group_names(&mut self) {
        for name in self.group_names.keys() {
            self.names.remove(name);
        }
    }

    /// Group boxes depend on drawn ink, so measuring them shares the writer's
    /// geometry. The probe sees the names collected so far, and its results
    /// become visible at group boundaries in the next collection round.
    fn probe_group_names(
        &self,
        stmts: &[Stmt],
        xf: Xf,
        font: &Font,
    ) -> BTreeMap<String, Place> {
        let mut names = self.names.clone();
        for name in self.group_names.keys() {
            names.remove(name);
        }
        let mut probe = Compiler {
            data: self.data,
            names,
            paths: self.paths.clone(),
            ink_wanted: self.ink_wanted,
            ..Compiler::default()
        };
        probe.emit_all(stmts, xf, font);
        probe.close_clips();

        let mut declared = Vec::new();
        group_names(stmts, &mut declared);
        declared
            .into_iter()
            .filter_map(|name| {
                probe.names.get(&name).copied().map(|place| (name, place))
            })
            .collect()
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
                Stmt::Tree {
                    keys, newick, at, ..
                } => {
                    let Some(prefix) = keyed_name(keys) else {
                        continue;
                    };
                    let Some(origin) = self.silent_point(at, xf) else {
                        continue;
                    };
                    let Ok(root) = trees::root(newick, keys, false) else {
                        continue;
                    };
                    // Emission reports diagnostics once, after forward references settle.
                    let prior = self.diags.len();
                    let view = self.tree_options(keys, xf, stmt.line());
                    self.diags.truncate(prior);
                    let Some(view) = view else {
                        continue;
                    };
                    let nodes = crate::tree::layout(&root, &view.options, font);
                    self.tree_points(prefix, &nodes, xf.tree_at(origin));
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
                    if let Some(name) = keyed_name(keys)
                        && let Some(place) = self.group_names.get(name)
                    {
                        self.names.insert(name.to_string(), *place);
                    }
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
                // `emit` expands `style=` before reading `clip=`. Keep the
                // path walk in the same scope when a group gets its clip key
                // from a style.
                let clipped = self.key_in(keys, "clip", 0).is_some()
                    || self.key_in(keys, "step", 0).is_some();
                if clipped {
                    *carry = None;
                }
                self.collect_paths(body, self.group_xf(keys, xf), carry);
                if let Some(name) = keyed_name(keys)
                    && let Some(place) = self.group_names.get(name)
                {
                    self.names.insert(name.to_string(), *place);
                }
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
                if let Some((name, keys)) = path_binding(stmt)
                    && let Some(geometry) = geom::resolve(item)
                {
                    let fillrule = if self.ident_in(keys, "fillrule", 0).as_deref()
                        == Some("evenodd")
                    {
                        FillRule::EvenOdd
                    } else {
                        FillRule::NonZero
                    };
                    self.paths
                        .insert(name.to_string(), NamedPath { geometry, fillrule });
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
        // The writer expands a group's `style=` before taking these keys. The
        // prepasses must place forward names in that same frame.
        let mut expanded = Vec::new();
        for name in [
            "at",
            "rotate",
            "scale",
            "sloped",
            "upsidedown",
            "above",
            "below",
        ] {
            if let Some(key) = self.key_in(keys, name, 0) {
                expanded.push(key);
            }
        }
        let mut k = Keys::new(expanded);
        let at = k.coord("at", &mut sink);
        let rotate = k.num("rotate", &mut sink).unwrap_or(0.0);
        let scale = k.num("scale", &mut sink).unwrap_or(1.0);
        if k.flag("sloped", &mut sink)
            && let Some(Coord::OnPath { name, t }) = &at
            && let Some(path) = self.paths.get(name)
            && let Some(hit) = geom::at(&path.geometry, *t)
        {
            let offset = k.num("above", &mut sink).unwrap_or(0.)
                - k.num("below", &mut sink).unwrap_or(0.);
            return sloped_group(
                hit,
                xf,
                scale,
                k.flag("upsidedown", &mut sink),
                offset,
            );
        }
        let origin = at
            .as_ref()
            .and_then(|c| self.silent_local(c, xf))
            .unwrap_or(P::new(0.0, 0.0));
        let inner = Xf::group(origin, rotate, scale);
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
                    msg: "`clip=` requires a name: `group clip=hole { … }`, where `hole` is a named shape or path"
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
                    "Nothing in the group has an extent: the bounding box of `{name}` is empty (a `point` without `dot` and a `meet` that draws nothing take no space)"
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
                msg: "`clip` is only allowed at top level: to clip inside a group, write `group clip=name { … }`"
                    .to_string(),
            });
            return;
        }
        if !self.splits.is_empty() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg:
                    "`clip` cannot be written after `layer`: a clip masks the rest of the whole picture, and layers would cut it into stacks"
                        .to_string(),
            });
            return;
        }
        let Some(region) = self.region_named(name, line) else {
            return;
        };
        self.clips
            .push((self.items.len(), region, self.active_source.clone()));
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
        while let Some((at, region, source)) = self.clips.pop() {
            self.fold_clip(at, region, source);
        }
    }

    /// Wraps the items and origins from `at` into a clip, keeping each child's
    /// own origin under the clip statement's origin.
    fn fold_clip(&mut self, at: usize, region: Item, source: Option<SourceOrigin>) {
        let held = self.items.split_off(at);
        let mut origin = source;
        if let Some(sources) = self.item_sources.as_mut() {
            let children = sources.split_off(at);
            origin
                .as_mut()
                .expect("tracked items have a source statement")
                .children = children;
        }
        self.push_item_with_source(
            Item::Clip {
                region: Box::new(region),
                items: held,
            },
            origin,
        );
    }

    fn emit(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
        let previous = self.active_source.clone();
        if let Some(tables) = &self.source_tables {
            self.active_source = Some(tables.at_line(stmt.line()));
        }
        self.emit_stmt(stmt, xf, font);
        self.active_source = previous;
    }

    fn emit_stmt(&mut self, stmt: &Stmt, xf: Xf, font: &Font) {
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
                let rotate = keys.num("rotate", &mut self.diags);
                let sloped = keys.flag("sloped", &mut self.diags);
                let keep = keys.flag("upsidedown", &mut self.diags);
                let above = keys.num("above", &mut self.diags);
                let below = keys.num("below", &mut self.diags);
                let step = keys.num("step", &mut self.diags);
                let stop = keys.num("stop", &mut self.diags);
                let fail = |msg: &str| Diag {
                    line,
                    col: 1,
                    msg: msg.into(),
                };
                if (above.is_some() && below.is_some())
                    || (!sloped
                        && (above.is_some() || below.is_some() || step.is_some()))
                {
                    self.diags.push(fail("Group offsets and spacing require `sloped` and at most one of `above=`, `below=`"));
                    return;
                }
                if stop.is_some() && step.is_none() {
                    self.diags.push(fail("Group `stop=` requires `step=`"));
                    return;
                }
                let offset = above.unwrap_or(0.) - below.unwrap_or(0.);
                if keep && !sloped {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`upsidedown` requires `sloped`".into(),
                    });
                }
                if sloped && rotate.is_some() {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "`sloped` and `rotate=` cannot both be written".into(),
                    });
                }
                let scale = keys.num("scale", &mut self.diags).unwrap_or(1.0);
                let name = match keys.take("name").map(|k| (k.value, k.line, k.col)) {
                    None => None,
                    Some((Some(Value::Ident(word)), _, _)) => Some(word),
                    Some((_, at_line, col)) => {
                        self.diags.push(Diag {
                            line: at_line,
                            col,
                            msg:
                                "`name=` requires an identifier: the group name is only used to write `(name.anchor)`"
                                    .into(),
                        });
                        None
                    }
                };
                let clip = self.clip_key(&mut keys, line);
                self.report_leftovers(&keys);
                if scale.abs() < 1e-6 {
                    // The inverse frame is used to pull named places back into
                    // the group's coordinates. Near zero, that division loses
                    // enough precision to make the place unusable.
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "The absolute value of `scale=` cannot be less than 0.000001: too close to zero makes coordinates in the group unstable to map".into(),
                    });
                    return;
                }
                let mut extra = Vec::new();
                let named = name.is_some();
                let composed = if sloped {
                    let Some(Coord::OnPath { name, t }) = at else {
                        self.diags.push(Diag {
                            line,
                            col: 1,
                            msg: "`sloped` requires `at=(path, t)`".into(),
                        });
                        return;
                    };
                    let Some(hit) = self.on_path(&name, t, line) else {
                        return;
                    };
                    if let Some(step) = step {
                        if self.repeating
                            || named
                            || place_count(body) + path_count(body) + group_count(body)
                                > 0
                            || named_region(body)
                        {
                            self.diags.push(fail("Repeated groups cannot nest repetitions or declare names"));
                            return;
                        }
                        let stop = stop.unwrap_or(1.);
                        if step <= 0.
                            || !(0.0..=1.).contains(&t)
                            || !(t..=1.).contains(&stop)
                        {
                            self.diags.push(fail(
                                "Expected positive `step=` and 0 <= start <= stop <= 1",
                            ));
                            return;
                        }
                        let path = &self.paths[&name].geometry;
                        let mut sampler = geom::ForwardPathSampler::new(path);
                        let count = (stop - t) * sampler.total / step;
                        // Allow for roundoff in decimal start and stop fractions.
                        let count = (count + 4. * f32::EPSILON * count).floor();
                        if !count.is_finite() || count >= grid::GRID_MAX as f32 {
                            self.diags
                                .push(fail("Group spacing exceeds 2048 placements"));
                            return;
                        }
                        for i in 1..=count as usize {
                            let pos = (t + i as f32 * (step / sampler.total)).min(stop);
                            let Some(sample) = sampler.at_fraction(pos) else {
                                self.diags.push(fail("Cannot sample the group path"));
                                return;
                            };
                            extra.push(sloped_group(sample, xf, scale, keep, offset));
                        }
                    }
                    sloped_group(hit, xf, scale, keep, offset)
                } else {
                    let origin =
                        at.map_or(P::new(0.0, 0.0), |c| self.local_point(&c, xf, line));
                    Xf::group(origin, rotate.unwrap_or(0.), scale).then(xf)
                };
                if composed.s == 0.0 {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "The combined scale of `group` underflows to zero, so coordinates in the group cannot be mapped".into(),
                    });
                    return;
                }
                if !composed.is_finite() || extra.iter().any(|frame| !frame.is_finite())
                {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: "The combined transform of `group` exceeds the finite numeric range".into(),
                    });
                    return;
                }
                let start = self.items.len();
                let clipped = clip.is_some();
                if let Some(region) = clip {
                    self.clips.push((start, region, self.active_source.clone()));
                    // What the region hides cannot be walked to: the end of a
                    // path inside it may be outside the hole.
                    self.carry = None;
                }
                if step.is_some() {
                    self.repeating = true;
                    for frame in std::iter::once(composed).chain(extra) {
                        self.carry = None;
                        let before = self.diags.len();
                        self.emit_all(body, frame, font);
                        if self.diags.len() != before {
                            break;
                        }
                    }
                    self.carry = None;
                    self.repeating = false;
                } else {
                    self.emit_all(body, composed, font);
                }
                if clipped {
                    let (_, region, source) =
                        self.clips.pop().expect("active group clip");
                    self.fold_clip(start, region, source);
                    self.ink = None;
                    self.ink_upto = 0;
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
                let clean = self.diags.len() == quiet;
                let named = clean && self.only_colour(&written, &keys, "`point`");
                self.report_leftovers(&keys);
                self.no_ends(&style, line, "`point`");
                if !*dot && clean {
                    // Without a dot the three inks have nothing to colour: this
                    // statement is TikZ's `\coordinate`, a name for a place.
                    self.no_dot_ink(&written, &keys, "`point`");
                }
                if *dot && !named && style.fill.is_none() && style.stroke.is_none() {
                    // `dot` asks for ink and the two keys that could give it
                    // were both said to be nothing: the author wrote a mark and
                    // the picture would have none.
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg:
                            "`point` asked for `dot` but this statement has no ink: `stroke=none` / `fill=none` remove that dot"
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
                msg: "`layer` is only allowed at top level: items inside a group belong to the surrounding layer".to_string(),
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
                    "`layer` cannot be written after `clip`: a clip masks the rest of the whole picture, and layers would cut it into stacks"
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
                        "Layer {} has no items; number `layer` from 0 upward one layer at a time",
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
                "Layer numbers must increase by one: currently on layer {}, cannot jump to layer {n}",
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
                msg: "`bbox` is only allowed at top level: in PGF it only applies to the end of its group, and does not crop this layer here"
                    .to_string(),
            });
            return;
        }
        if self.frame.is_some() {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "The figure box is already set by the earlier `bbox`: PGF stops counting after the first statement, so a second one cannot change it"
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
                msg: "`trim` is only allowed at top level: it describes the paper of the whole figure".to_string(),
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
        if (self.trim.left.is_some() || self.trim.right.is_some()) && b.min.x >= b.max.x
        {
            self.diags.push(Diag {
                line: self.trim.line,
                col: 1,
                msg: format!(
                    "`trim` removes the whole figure: the left edge stops at {} and the right edge at {}, so the right edge is at or left of the left edge",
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
            format!(
                "`{INK}` is the box up to here: nothing has been drawn before this statement"
            )
        } else {
            format!("No point named `{name}`")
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
        let source = self.active_source.clone();
        self.push_final(item, source);
    }

    /// Pushes an item after shortening, teeth and marks have been applied.
    ///
    /// A shadow is a second copy of the same path, under it, so it goes in
    /// first: later items sit on top. Building it here rather than at the
    /// statement is what makes it follow the path the statement ended up with —
    /// a zigzagged path wears a zigzagged shadow, as it does in TikZ, where the
    /// shadow is a preaction on the very same path.
    fn push_final(&mut self, item: Item, source: Option<SourceOrigin>) {
        if let Some(copy) = shadow_copy(&item) {
            self.push_item_with_source(copy, source.clone());
        }
        self.push_item_with_source(item, source);
    }

    /// Reads the repeated `mark=` keys of a path statement.
    fn read_marks(&mut self, keys: &mut Keys) -> Vec<crate::mark::Spec> {
        let raw = keys.marks(&["mark"]);
        if raw.is_empty() {
            return Vec::new();
        }
        let mut specs = Vec::new();
        for key in raw {
            match key.value {
                Some(Value::Str(ref text)) => match crate::mark::parse(text) {
                    Ok(spec) => specs.push(spec),
                    Err(msg) => self.diags.push(Diag {
                        line: key.line,
                        col: key.col,
                        msg,
                    }),
                },
                _ => self.diags.push(Diag {
                    line: key.line,
                    col: key.col,
                    msg: "`mark=` requires a quoted string, like `mark=\"0.5:Circle\"`"
                        .into(),
                }),
            }
        }
        specs
    }

    /// Pushes a path statement together with its marks.
    fn push_marked(&mut self, item: Item, line: u32, marks: Vec<crate::mark::Spec>) {
        if marks.is_empty() {
            return self.push(item);
        }
        if let Some(held) = self.held.as_mut() {
            held.push(item);
            return;
        }
        let item = zigzagged(item);
        // Measure marks before arrow tips take their share of the path.
        let written_path = geom::resolve(&item);
        let item = shortened(item);
        let source = self.active_source.clone();
        let Some(style) = item.style().copied() else {
            self.push_final(item, source);
            return;
        };
        if let Item::Path { subpaths, .. } = &item
            && subpaths.len() > 1
        {
            if marks
                .iter()
                .any(|m| matches!(m.position, crate::mark::Position::Length(_)))
            {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`mark=` with a pixel position needs a single subpath: a `paths` block with several subpaths has no shared arc length"
                        .into(),
                });
                self.push_final(item, source);
                return;
            }
            if marks.iter().any(|m| m.shorten.is_some()) {
                self.diags.push(Diag {
                    line,
                    col: 1,
                    msg: "`shorten=` in a mark needs a single subpath: a `paths` block with several subpaths has no one end to cut"
                        .into(),
                });
                self.push_final(item, source);
                return;
            }
            let mut placed_items = Vec::new();
            let Item::Path {
                subpaths,
                style: path_style,
            } = &item
            else {
                unreachable!()
            };
            for sub in subpaths {
                let single = Item::Path {
                    subpaths: vec![sub.clone()],
                    style: *path_style,
                };
                let Some(path) = geom::resolve(&single) else {
                    continue;
                };
                if geom::length(&path) <= 0.0 {
                    continue;
                }
                match crate::mark::place(&path, path_style, &marks) {
                    Ok(placed) => placed_items.extend(placed.items),
                    Err(msg) => {
                        self.diags.push(Diag { line, col: 1, msg });
                        placed_items.clear();
                        break;
                    }
                }
            }
            self.push_final(item, source.clone());
            for mark_item in placed_items {
                self.push_final(mark_item, source.clone());
            }
            return;
        }
        let Some(path) = written_path else {
            self.push_final(item, source);
            return;
        };
        if marks.iter().any(|m| m.shorten.is_some())
            && style.arrow != crate::ir::Arrow::No
        {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: "A mark's `shorten=` cannot be combined with `arrow=` on the same path: the path has only one end"
                    .into(),
            });
            self.push_final(item, source);
            return;
        }
        match crate::mark::place(&path, &style, &marks) {
            Ok(placed) => {
                let host = if placed.trim_start > 0.0 || placed.trim_end > 0.0 {
                    let total = geom::length(&path);
                    geom::slice(&path, placed.trim_start, total - placed.trim_end)
                        .and_then(|cut| item_from_geom(&cut, style))
                        .unwrap_or(item)
                } else {
                    item
                };
                self.push_final(host, source.clone());
                for mark_item in placed.items {
                    self.push_final(mark_item, source.clone());
                }
            }
            Err(msg) => {
                self.diags.push(Diag { line, col: 1, msg });
                self.push_final(item, source);
            }
        }
    }

    /// Whether a path's arrow cuts fit, reporting a diagnostic when they do not.
    fn arrows_fit(&mut self, item: &Item, line: u32) -> bool {
        if self.held.is_none()
            && let Some(style) = item.style()
            && style.arrow != crate::ir::Arrow::No
            && let Some(path) = geom::resolve(item)
            && !path.closed
        {
            let length = geom::length(&path);
            if length > 0.0 && style.heads_drawn(length) {
                let (start, end) =
                    tips::shortening(&style.heads, style.arrow, style.width);
                let (start_limit, end_limit) = geom::arrow_cut_limits(
                    &path,
                    style.heads.cuts_quickly(Arrow::Start),
                    style.heads.cuts_quickly(Arrow::End),
                    matches!(item, Item::Line { .. }),
                );
                if start > start_limit * 0.999
                    || end > end_limit * 0.999
                    || start + end > length
                {
                    self.diags.push(Diag {
                        line,
                        col: 1,
                        msg: format!(
                            "The arrow tip needs clipping by {:.3} pixels; path length {:.3}, start segment allows {:.3}, end segment allows {:.3}; shorten the tip or lengthen an end segment",
                            start + end, length, start_limit, end_limit
                        ),
                    });
                    return false;
                }
            }
        }
        true
    }

    fn push_item_with_source(&mut self, item: Item, source: Option<SourceOrigin>) {
        self.items.push(item);
        if let Some(sources) = self.item_sources.as_mut() {
            sources.push(source.expect("tracked items have a source statement"));
        }
    }

    /// Rejects arrow cuts that exceed an endpoint segment or overlap.
    fn push_open_path(&mut self, item: Item, line: u32) {
        if self.arrows_fit(&item, line) {
            self.push(item);
        }
    }

    /// [`push_open_path`] with the statement's marks placed after the path.
    fn push_open_path_marked(
        &mut self,
        item: Item,
        line: u32,
        marks: Vec<crate::mark::Spec>,
        decoration: Option<Key>,
    ) {
        let item = if let Some(key) = decoration {
            let result = if item.style().is_some_and(|s| s.zigzag) {
                Err("cannot be combined with the `zigzag` flag".into())
            } else {
                decorated(&item, &key)
            };
            match result {
                Ok(item) => item,
                Err(msg) => {
                    self.diags.push(Diag {
                        line: key.line,
                        col: key.col,
                        msg: format!("`decorate=`: {msg}"),
                    });
                    return;
                }
            }
        } else {
            item
        };
        if self.arrows_fit(&item, line) {
            self.push_marked(item, line, marks);
        }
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

/// Turns a geometry path back into one IR path item with the given style.
fn item_from_geom(path: &geom::Path, style: crate::ir::Style) -> Option<Item> {
    Some(Item::Path {
        subpaths: vec![bounds::path_subpath(path)?],
        style,
    })
}

fn named_region(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|stmt| match stmt {
        Stmt::Paths { keys, .. } | Stmt::Boolean { keys, .. } => {
            keyed_name(keys).is_some()
        }
        Stmt::Group { body, .. } => named_region(body),
        _ => false,
    })
}

// Both the hit and its tangent already include the parent rotation.
fn sloped_group(hit: geom::Hit, xf: Xf, scale: f32, keep: bool, offset: f32) -> Xf {
    let (x, y) = hit.tangent;
    let (x, y) = if !keep && x < 0. { (-x, -y) } else { (x, y) };
    let origin = P::new(hit.p.x - y * offset, hit.p.y + x * offset);
    Xf::group(origin, y.atan2(x).to_degrees(), xf.s.abs() * scale)
}

#[cfg(test)]
mod source_trace_tests {
    use super::*;

    fn traced(source: &str) -> (Figure, Vec<SourceOrigin>) {
        let font = Font::builtin();
        let expanded = crate::vars::substitute_lets_mapped_columns(
            source,
            &vars::Vars::new(),
            font,
        )
        .expect("source expansion should succeed");
        let stmts =
            crate::parse::parse_subset(&expanded.0).expect("source should parse");
        compile_stmts(expanded, stmts, font, &vars::Vars::new(), true)
            .expect("source should compile")
    }

    #[test]
    fn each_copy_and_shadow_items_keep_their_source_origin() {
        let (figure, sources) =
            traced("each $x in (10, 20) {\n  circle ($x, 0) r=2 shadow;\n}");
        assert_eq!(figure.items.len(), 4);
        assert_eq!(
            sources,
            [
                SourceOrigin::leaf(2, Some(1)),
                SourceOrigin::leaf(2, Some(1)),
                SourceOrigin::leaf(2, Some(2)),
                SourceOrigin::leaf(2, Some(2)),
            ]
        );
    }

    #[test]
    fn scalar_substitution_keeps_the_original_statement_line() {
        let (figure, sources) =
            traced("let radius = 10;\ncircle (0, 0) r=$radius shadow;");
        assert_eq!(figure.items.len(), 2);
        assert_eq!(sources.len(), figure.items.len());
        assert!(
            sources
                .iter()
                .all(|source| *source == SourceOrigin::leaf(2, None))
        );
    }

    #[test]
    fn clip_wrappers_keep_their_own_source_line() {
        let (figure, sources) = traced(
            "rect (0,0) (20,20) name=window fill=paper;\n\
             group clip=window { circle (10,10) r=2; }",
        );
        assert_eq!(figure.items.len(), 2);
        assert_eq!(sources.len(), figure.items.len());
        assert_eq!(sources[0].line, 1);
        assert_eq!(sources[1].line, 2);
    }
}
