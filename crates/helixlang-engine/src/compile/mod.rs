//! AST to IR entry points, shared compiler state and pass order.

mod emit;
mod files;
pub use files::FileDiag;
mod layout;
mod library;
mod path;
mod resolve;
mod scatter;
mod scene;
mod source;
mod style;

pub use library::Library;
use source::SourceTables;
pub use source::{PicCall, SourceMappedFigure, SourceOrigin};
pub use style::KEY_NAMES;

use crate::ast::{Diag, Key, Stmt, Value};
use crate::bounds::item_drawing_is_finite;
use crate::compile::resolve::coords::Xf;
use crate::font::Font;
use crate::ir::{Bounds, Figure, FillRule, Item, P, Place};
use crate::shape::ShapeKind;
use crate::{geom, parse, vars};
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

/// Work per expression budget. Browser builds retain the smaller allowance.
pub const DEFAULT_WORK_LIMIT: usize = if cfg!(target_family = "wasm") {
    1_000_000
} else {
    10_000_000
};

/// Host settings shared by single-file and project compilation.
pub struct Options<'a> {
    pub limit: usize,
    pub profile: Option<&'a mut parse::WorkProfile>,
    /// Whether the calling host has a PNG writer for scatter bitmaps.
    pub png_enabled: bool,
    pub raster_scatter: Option<NonZeroU32>,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            limit: DEFAULT_WORK_LIMIT,
            profile: None,
            png_enabled: false,
            raster_scatter: None,
        }
    }
}

impl Options<'_> {
    /// Execute one physical row, with the original row in slot zero.
    pub fn execute_with_row(
        self,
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
        self.run(src, vars, font, Some(row))
    }

    /// Run a single source, retaining the drawing and any expression result.
    pub fn execute(
        self,
        src: &str,
        vars: &vars::Vars,
        font: &Font,
    ) -> Result<Execution, Vec<Diag>> {
        self.run(src, vars, font, None)
    }

    fn run(
        self,
        src: &str,
        vars: &vars::Vars,
        font: &Font,
        row: Option<parse::InputRow<'_>>,
    ) -> Result<Execution, Vec<Diag>> {
        let Self {
            limit,
            mut profile,
            png_enabled,
            raster_scatter,
        } = self;
        if let Some(p) = profile.as_deref_mut() {
            *p = parse::WorkProfile::default();
        }
        let program = parse::with_work(src, vars, font, limit, profile, row)?;
        compile_stmts(program, vars, font, false, png_enabled, raster_scatter)
            .map(|(execution, _)| execution)
    }
}

fn compile_stmts(
    program: parse::Program,
    vars: &vars::Vars,
    font: &Font,
    trace_sources: bool,
    png_enabled: bool,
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
        png_enabled,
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
    if compiler.has_raster {
        scatter::check(&compiler.items, font)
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
    png_enabled: bool,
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
