//! AST to IR entry points, shared compiler state and pass order.

mod emit;
mod files;
pub use files::{
    FileDiag, compile_files, compile_with_loader, compile_with_loader_and_profile,
};
mod layout;
mod library;
mod path;
mod resolve;
mod scene;
mod source;
mod style;

pub(crate) use layout::bounds::item_bounds;
pub use library::Library;
use source::SourceTables;
pub use source::{PicCall, SourceMappedFigure, SourceOrigin};
pub use style::KEY_NAMES;

use crate::ast::{Diag, Key, Stmt, Value};
use crate::compile::layout::bounds::item_drawing_is_finite;
use crate::compile::resolve::coords::Xf;
use crate::font::Font;
use crate::ir::{Bounds, Figure, FillRule, Item, P, Place};
use crate::shape::ShapeKind;
use crate::{geom, parse, vars};
pub use layout::bounds::bounds_of;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::sync::Arc;

/// The outputs of one HXS program. A drawing and a result can coexist.
#[derive(Clone, Debug)]
pub struct Execution {
    /// An unterminated final expression returns a value, including explicit null.
    pub result: Option<crate::expr::Value>,
    /// The compiled drawing, empty for an expression-only program.
    pub figure: Figure,
    has_drawing: bool,
    label_overlaps: Vec<Diag>,
}

impl Execution {
    /// The first pair of overlapping data labels in each affected chart.
    /// These are inspection hints. All requested labels remain in the drawing.
    pub fn label_overlaps(&self) -> &[Diag] {
        &self.label_overlaps
    }

    /// Final top-level bindings, excluding inputs and nested scopes.
    pub fn bindings(&self) -> &BTreeMap<String, crate::expr::Value> {
        &self.figure.bindings
    }

    /// Whether the source includes drawing syntax, even if it emits no items.
    pub fn has_drawing(&self) -> bool {
        self.has_drawing
    }

    /// Display the result for a text or browser host. Explicit null prints as
    /// `null`. Other values use [`crate::expr::Value::expression_text`] and
    /// its output limit. Reading [`Self::result`] requires no formatting.
    pub fn result_text(&self) -> Result<Option<String>, crate::expr::Kind> {
        self.result
            .as_ref()
            .map(|value| match value {
                crate::expr::Value::Null => Ok("null".into()),
                _ => value.expression_text(),
            })
            .transpose()
    }
}

/// Run a complete HelixExpr program or a program with drawing statements.
///
/// ```
/// use helixlang::{execute, expr::Value::Int};
///
/// let output = execute("10 as @r; draw circle([0,0],@r); 2 * @r").unwrap();
/// assert_eq!(output.result, Some(Int(20)));
/// assert_eq!(output.bindings()["r"], Int(10));
/// assert_eq!(output.figure.items.len(), 1);
/// assert_eq!(execute("1 + 2;").unwrap().result, None);
/// ```
pub fn execute(src: &str) -> Result<Execution, Vec<Diag>> {
    execute_with(src, &vars::Vars::new())
}

/// Run a program with typed host inputs and the built-in font.
pub fn execute_with(src: &str, vars: &vars::Vars) -> Result<Execution, Vec<Diag>> {
    execute_with_font(src, vars, Font::builtin())
}

/// Run with one physical row, additional named inputs and the built-in font.
/// As in [`crate::expr::Expression::bind_row`], slot zero holds the original
/// row and the remaining slots correspond to the headers in order.
///
/// ```
/// use helixlang::{execute_with_row, Vars, expr::Value::{Int, Text}};
///
/// let row = [Text("001\t4".into()), Text("001".into()), Int(4)];
/// let run = execute_with_row("draw circle([@2,0],2); @id", &Vars::new(), &["id","x"], &row).unwrap();
/// assert_eq!(run.result, Some(Text("001".into())));
/// assert_eq!(run.figure.items.len(), 1);
/// ```
pub fn execute_with_row(
    src: &str,
    vars: &vars::Vars,
    headers: &[&str],
    row: &[crate::expr::Value],
) -> Result<Execution, Vec<Diag>> {
    if row.len() != headers.len() + 1 {
        return Err(vec![Diag {
            line: 1,
            col: 1,
            msg: format!(
                "Expected the original row and {} fields, got {} values 'Arity'",
                headers.len(),
                row.len()
            ),
        }]);
    }
    let font = Font::builtin();
    let row = parse::InputRow {
        headers,
        values: row,
    };
    let program = parse::prepare(src, vars, font, None, Some(row))?;
    compile_stmts(program, vars, font, false, None).map(|(execution, _)| execution)
}

/// Run a program with typed inputs and a caller-supplied UI font.
pub fn execute_with_font(
    src: &str,
    vars: &vars::Vars,
    font: &Font,
) -> Result<Execution, Vec<Diag>> {
    Library::default().execute(src, vars, font)
}

/// Like [execute_with_font], collecting work even if evaluation fails.
pub fn execute_with_profile(
    src: &str,
    vars: &vars::Vars,
    font: &Font,
    profile: &mut parse::WorkProfile,
) -> Result<Execution, Vec<Diag>> {
    WorkOptions {
        profile: Some(profile),
        ..Default::default()
    }
    .execute(src, vars, font)
}

/// Work per expression budget. Browser builds retain the smaller allowance.
pub const DEFAULT_WORK_LIMIT: usize = if cfg!(target_family = "wasm") {
    1_000_000
} else {
    10_000_000
};

/// Host settings for a single execution. Imported libraries share the entry
/// budget. Without imports, independent evaluations each get the full limit.
pub struct WorkOptions<'a> {
    /// Evaluation units per budget. Zero rejects any positive charge.
    pub limit: usize,
    /// Optional report, cleared on entry and populated even on evaluation errors.
    pub profile: Option<&'a mut parse::WorkProfile>,
}

impl Default for WorkOptions<'_> {
    fn default() -> Self {
        Self {
            limit: DEFAULT_WORK_LIMIT,
            profile: None,
        }
    }
}

impl WorkOptions<'_> {
    /// Run a single source with this host's work limit and optional report.
    pub fn execute(
        self,
        src: &str,
        vars: &vars::Vars,
        font: &Font,
    ) -> Result<Execution, Vec<Diag>> {
        CompileOptions {
            work: self,
            ..Default::default()
        }
        .execute(src, vars, font)
    }
}

/// Per-execution settings for hosts that choose a scatter export resolution.
#[derive(Default)]
pub struct CompileOptions<'a> {
    /// Work limit and optional profile for the entry and its libraries.
    pub work: WorkOptions<'a>,
    /// Pixels per logical unit for scatter series without an explicit `raster`.
    /// Requires the `png` feature and at least one eligible series.
    pub raster_scatter: Option<NonZeroU32>,
}

impl CompileOptions<'_> {
    /// Run a single source, retaining the drawing and any expression result.
    pub fn execute(
        self,
        src: &str,
        vars: &vars::Vars,
        font: &Font,
    ) -> Result<Execution, Vec<Diag>> {
        let WorkOptions { limit, mut profile } = self.work;
        if let Some(p) = profile.as_deref_mut() {
            *p = parse::WorkProfile::default();
        }
        let program = parse::with_work(src, vars, font, limit, profile)?;
        compile_stmts(program, vars, font, false, self.raster_scatter)
            .map(|(execution, _)| execution)
    }
}

/// Compiles a figure source into the IR. Reports every error it finds.
///
/// `import("plot.hxs") as @plot;` uses the embedded plot library.
/// Use [`compile_files`] for project paths such as `./plot.hxs`.
///
/// Use [`execute`] to also retrieve the optional final expression.
/// Top-level bindings are available in [`Figure::bindings`]. To provide
/// additional values from the caller, use [`compile_with`].
pub fn compile(src: &str) -> Result<Figure, Vec<Diag>> {
    compile_with(src, &vars::Vars::new())
}

/// Compile with typed host inputs available as `@name` in expressions.
///
/// Inputs are read-only. A drawing can shadow them with `as`, and only its
/// own top-level bindings are kept in the returned [`Figure`].
///
/// ```
/// use helixlang::{Var, Vars, compile_with, expr::Value};
///
/// let inputs = Vars::from([("xs".into(), Var::Nums(vec![10., 25., 50.]))]);
/// let source = "count(@xs) as @n; each @xs as @x { draw circle([@x,0],3); }";
/// let figure = compile_with(source, &inputs).unwrap();
/// assert_eq!(figure.items.len(), 3);
/// assert_eq!(figure.bindings["n"], Value::Int(3));
/// assert!(!figure.bindings.contains_key("xs"));
/// assert!(!figure.bindings.contains_key("x"));
/// ```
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
    execute_with_font(src, vars, font).map(|out| out.figure)
}

/// Compiles a figure and records the source line for each top-level IR item.
///
/// Each [`SourceOrigin`] records the statement and the innermost loop
/// iteration, if any. For registered pictures, use
/// [`Library::compile_with_source_map`]. [`compile_with_font`] skips tracing.
pub fn compile_with_source_map(
    src: &str,
    vars: &vars::Vars,
    font: &Font,
) -> Result<SourceMappedFigure, Vec<Diag>> {
    Library::default().compile_with_source_map(src, vars, font)
}

fn compile_stmts(
    program: parse::Program,
    vars: &vars::Vars,
    font: &Font,
    trace_sources: bool,
    raster_scatter: Option<NonZeroU32>,
) -> Result<(Execution, Vec<SourceOrigin>), Vec<Diag>> {
    let parse::Program {
        stmts,
        bindings,
        result,
        has_drawing,
        lines,
    } = program;
    let sources = SourceTables(lines);
    let mut compiler = Compiler {
        inputs: Some(vars),
        raster_scatter,
        source_tables: Some(&sources),
        item_sources: trace_sources.then(Vec::new),
        ..Compiler::default()
    };
    compiler.declare(&stmts);
    compiler.collect(&stmts, Xf::IDENTITY, font);
    compiler.emit_all(&stmts, Xf::IDENTITY, font);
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
        return Err(sources.remap(compiler.diags));
    }
    compiler.sort_depths();
    if raster_scatter.is_some() && !compiler.has_raster {
        return Err(vec![Diag {
            line: 1,
            col: 1,
            msg: "No numeric scatter series to rasterize".into(),
        }]);
    }
    #[cfg(feature = "png")]
    if compiler.has_raster {
        crate::png::check_scatter(&compiler.items, font)
            .map_err(|diag| sources.remap(vec![diag]))?;
    }
    let figure = Figure {
        items: compiler.items,
        names: compiler.names,
        bounds,
        splits: compiler.splits,
        bindings,
        font: Arc::new(font.clone()),
    };
    let execution = Execution {
        result,
        figure,
        has_drawing,
        label_overlaps: sources.remap(compiler.label_overlaps),
    };
    Ok((execution, compiler.item_sources.unwrap_or_default()))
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
        bindings: BTreeMap::new(),
        font: Arc::new(font.clone()),
    }
}

/// The border a word of `shape` names, or `None` for a word that names none.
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
/// business (`min`), and the shape simply takes what is written.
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

/// The running picture bounds, equivalent to TikZ's `current bounding box`
/// (`modules/pgfmoduleshapes.code.tex:1116-1123`). The name is reserved even
/// when it comes from a computed expression or a host input.
const INK: &str = "ink";

#[derive(Clone, PartialEq)]
struct NamedPath {
    geometry: geom::Path,
    fillrule: FillRule,
}

#[derive(Default)]
struct Compiler<'a> {
    inputs: Option<&'a vars::Vars>,
    raster_scatter: Option<NonZeroU32>,
    has_raster: bool,
    column_rows: usize,
    repeating: bool,
    /// Actual placements, including repetitions on subpaths and in groups.
    placed_marks: usize,
    /// Placed IR items produced by custom chart marks.
    symbol_items: usize,
    names: BTreeMap<String, Place>,
    /// Named world-space geometry and region rules. Path and position names
    /// occupy separate namespaces; `on_path(name,t)` selects the path table.
    paths: BTreeMap<String, NamedPath>,
    /// Compound regions retain their move-to boundaries and have no path parameter.
    regions: BTreeMap<String, Item>,
    /// Group boxes measured by a probe emission. Collection exposes each one
    /// only after walking that group's body, matching `name_group` in writing.
    group_names: BTreeMap<String, Place>,
    /// Final group positions of isolated bodies for this immutable program.
    local_groups: BTreeMap<usize, (Xf, BTreeMap<String, Place>)>,
    items: Vec<Item>,
    has_path_anchors: bool,
    depths: BTreeMap<usize, f32>,
    floating: std::collections::BTreeSet<usize>,
    source_tables: Option<&'a SourceTables>,
    item_sources: Option<Vec<SourceOrigin>>,
    active_source: Option<SourceOrigin>,
    diags: Vec<Diag>,
    label_overlaps: Vec<Diag>,
    /// The layer being filled, where it started, and where the ones before it
    /// ended.
    layer: u32,
    layer_start: usize,
    splits: Vec<usize>,
    /// How deep in `draw group() { … }` the compiler is; `layer` is only legal at 1.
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
    /// The frame the picture was given by the `bbox` option: what had been
    /// drawn when it was read, plus its own two corners. `None` — the usual
    /// case — means the frame is simply the ink.
    frame: Option<Bounds>,
    /// The font and number of items present when the current statement began.
    /// Collection has no running picture bounds.
    ink_before: Option<(&'a Font, usize)>,
    /// Prefix length and ink bounds already measured by `place_of`. Only a
    /// lookup of the reserved name needs this cache.
    ink_cache: Cell<(usize, Option<Bounds>)>,
    /// Where `left` / `right` cut that frame.
    trim: Trim,
    /// The outermost open group sets the visible bounds during clipping.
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

/// Horizontal limits for the final page. Each side is independently
/// replaceable. Keep the last update for diagnostics about an empty page.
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

/// The object name in an option list, if present.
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
