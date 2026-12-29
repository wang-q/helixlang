//! HXS entry points use the output formats enabled by this crate.
use crate::{Diag, Figure, Font, Vars, WorkProfile};
use helixlang_engine as engine;
use std::collections::BTreeMap;
use std::num::NonZeroU32;

mod library;
pub use helixlang_engine::{
    DEFAULT_WORK_LIMIT, Execution, FileDiag, KEY_NAMES, PicCall, SourceMappedFigure,
    SourceOrigin,
};
pub use library::Library;

// The engine is also usable on its own. A dependency's features cannot
// enable raster scatter for a host without a PNG writer.
const PNG: bool = cfg!(feature = "png");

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
    execute_with(src, &Vars::new())
}

/// Run a program with typed host inputs and the built-in font.
pub fn execute_with(src: &str, vars: &Vars) -> Result<Execution, Vec<Diag>> {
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
    vars: &Vars,
    headers: &[&str],
    row: &[crate::expr::Value],
) -> Result<Execution, Vec<Diag>> {
    CompileOptions::default()
        .engine()
        .execute_with_row(src, vars, headers, row)
}

/// Run a program with typed inputs and a caller-supplied UI font.
pub fn execute_with_font(
    src: &str,
    vars: &Vars,
    font: &Font,
) -> Result<Execution, Vec<Diag>> {
    Library::default().execute(src, vars, font)
}

/// Like [execute_with_font], collecting work even if evaluation fails.
pub fn execute_with_profile(
    src: &str,
    vars: &Vars,
    font: &Font,
    profile: &mut WorkProfile,
) -> Result<Execution, Vec<Diag>> {
    WorkOptions {
        profile: Some(profile),
        ..Default::default()
    }
    .execute(src, vars, font)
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
    compile_with(src, &Vars::new())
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
pub fn compile_with(src: &str, vars: &Vars) -> Result<Figure, Vec<Diag>> {
    compile_with_font(src, vars, Font::builtin())
}

/// Compiles a figure source with `vars` and a caller-supplied UI font.
///
/// UI widths use the requested cut of `font`; UI vertical metrics use its plain
/// face. Serif and mono retain their built-in metrics. SVG viewers may choose
/// different system fonts, so their displayed bounds can differ.
pub fn compile_with_font(
    src: &str,
    vars: &Vars,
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
    vars: &Vars,
    font: &Font,
) -> Result<SourceMappedFigure, Vec<Diag>> {
    Library::default().compile_with_source_map(src, vars, font)
}

/// Compile an entry and its libraries from a virtual project.
/// Bare imports use the embedded standard library. Project files with the
/// same names remain accessible through relative paths such as `./plot.hxs`.
pub fn compile_files(
    entry: &str,
    files: &BTreeMap<String, String>,
    vars: &Vars,
    font: &Font,
) -> Result<SourceMappedFigure, Vec<FileDiag>> {
    CompileOptions::default()
        .engine()
        .compile_files(entry, files, vars, font)
}

/// Resolve normalized project paths to canonical identities and read each once.
/// The resolver must enforce the physical project boundary when following links.
/// Neither callback is invoked for standard libraries.
pub fn compile_with_loader(
    entry: &str,
    text: &str,
    vars: &Vars,
    font: &Font,
    resolve: impl FnMut(&str) -> Result<String, String>,
    read: impl FnMut(&str) -> Result<String, String>,
) -> Result<SourceMappedFigure, Vec<FileDiag>> {
    compile_with_loader_and_profile(entry, text, vars, font, resolve, read, None)
}

/// Like [compile_with_loader], optionally collecting work even on evaluation errors.
pub fn compile_with_loader_and_profile(
    entry: &str,
    text: &str,
    vars: &Vars,
    font: &Font,
    resolve: impl FnMut(&str) -> Result<String, String>,
    read: impl FnMut(&str) -> Result<String, String>,
    profile: Option<&mut crate::WorkProfile>,
) -> Result<SourceMappedFigure, Vec<FileDiag>> {
    WorkOptions {
        profile,
        ..Default::default()
    }
    .compile_with_loader(entry, text, vars, font, resolve, read)
}

/// Host settings for a single execution. Imported libraries share the entry
/// budget. Without imports, independent evaluations each get the full limit.
pub struct WorkOptions<'a> {
    /// Evaluation units per budget. Zero rejects any positive charge.
    pub limit: usize,
    /// Optional report, cleared on entry and populated even on evaluation errors.
    pub profile: Option<&'a mut WorkProfile>,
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
        vars: &Vars,
        font: &Font,
    ) -> Result<Execution, Vec<Diag>> {
        CompileOptions {
            work: self,
            ..Default::default()
        }
        .execute(src, vars, font)
    }

    /// Like [compile_with_loader], with the supplied work limit and optional report.
    pub fn compile_with_loader(
        self,
        entry: &str,
        text: &str,
        vars: &Vars,
        font: &Font,
        resolve: impl FnMut(&str) -> Result<String, String>,
        read: impl FnMut(&str) -> Result<String, String>,
    ) -> Result<SourceMappedFigure, Vec<FileDiag>> {
        CompileOptions {
            work: self,
            ..Default::default()
        }
        .compile_with_loader(entry, text, vars, font, resolve, read)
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

impl<'a> CompileOptions<'a> {
    /// Run a single source, retaining the drawing and any expression result.
    pub fn execute(
        self,
        src: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<Execution, Vec<Diag>> {
        self.engine().execute(src, vars, font)
    }

    fn engine(self) -> engine::Options<'a> {
        engine::Options {
            limit: self.work.limit,
            profile: self.work.profile,
            png_enabled: PNG,
            raster_scatter: self.raster_scatter,
        }
    }

    /// Apply the same output and work settings to the entry and its imports.
    pub fn compile_with_loader(
        self,
        entry: &str,
        text: &str,
        vars: &Vars,
        font: &Font,
        resolve: impl FnMut(&str) -> Result<String, String>,
        read: impl FnMut(&str) -> Result<String, String>,
    ) -> Result<SourceMappedFigure, Vec<FileDiag>> {
        self.engine()
            .compile_with_loader(entry, text, vars, font, resolve, read)
    }
}
