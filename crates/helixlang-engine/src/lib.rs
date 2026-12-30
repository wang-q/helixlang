//! Compile HXS into resolved figures without linking output writers.
//! The standalone entry points reject requests for raster scatter.

use helixlang_syntax::chart;
mod compile;
mod data;
pub mod tree;

pub use compile::{
    DEFAULT_WORK_LIMIT, Execution, FileDiag, KEY_NAMES, PicCall, SourceMappedFigure,
    SourceOrigin,
};
pub use data::newick;
pub use helixexpr as expr;
use helixlang_figure::{bounds, scatter};
pub use helixlang_figure::{font, geom, ir, mark, palette, runs, shape, tips, units};
pub use helixlang_syntax::table;
pub use helixlang_syntax::{ast, vars};
pub mod parse {
    pub(crate) use helixlang_syntax::compiler::{
        Frontend, InputRow, MAX_COPIES, Pictures, Program, SourceLine, ink,
        picture_body, prepare, project, symbol,
    };
    pub use helixlang_syntax::parse::{SiteWork, WorkProfile, parse_subset, parse_with};
}
pub mod math;

pub use compile::{Library, Options};

#[doc(no_inline)]
pub use ast::{Diag, STATEMENTS};

#[doc(no_inline)]
pub use font::{Cut, Face, Font, text_width};
pub use helixlang_figure::{figure_of, figure_of_with};
pub use ir::{
    Anchor, Arrow, Bounds, Cap, Fading, Figure, Heads, Item, MathBox, MathStyle, P,
    Paint, Place, Rgba, Seg, Side, Style, Subpath, Tile, Tip, TipFill, TipKind, TipMode,
    Tips,
};
pub use parse::{SiteWork, WorkProfile};
#[doc(no_inline)]
pub use shape::{ANCHORS, Shape, ShapeKind};
#[doc(no_inline)]
pub use vars::{Record, Var, Vars, font_vars_of, interpolate, printed, record, spell};

/// Compile a standalone HXS source with the built-in font.
pub fn compile(src: &str) -> Result<Figure, Vec<Diag>> {
    compile_with(src, &Vars::new())
}

/// Compile a drawing with typed host inputs and the built-in font.
pub fn compile_with(src: &str, vars: &Vars) -> Result<Figure, Vec<Diag>> {
    Library::default().compile(src, vars, Font::builtin())
}

/// Compile a drawing and trace the original statement for each item.
pub fn compile_with_source_map(
    src: &str,
    vars: &Vars,
    font: &Font,
) -> Result<SourceMappedFigure, Vec<Diag>> {
    Library::default().compile_with_source_map(src, vars, font)
}

/// Return both the expression result and the drawing of a standalone source.
pub fn execute(src: &str) -> Result<Execution, Vec<Diag>> {
    execute_with(src, &Vars::new())
}

/// Execute a standalone program with typed host inputs.
pub fn execute_with(src: &str, vars: &Vars) -> Result<Execution, Vec<Diag>> {
    Library::default().execute(src, vars, Font::builtin())
}

/// Execute the program with one physical input row in addition to named inputs.
pub fn execute_with_row(
    src: &str,
    vars: &Vars,
    headers: &[&str],
    row: &[expr::Value],
) -> Result<Execution, Vec<Diag>> {
    Options::default().execute_with_row(src, vars, headers, row)
}

#[cfg(any(test, feature = "test-support"))]
mod chemistry;

/// Fixtures used by the facade's integration tests, including when unpacked.
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub mod test_support {
    pub use crate::chemistry::bonds::{
        chains::structures_from_text, ethane_isopropanol_and_fused_rings,
    };
    pub mod registry {
        pub use helixlang_syntax::registry::{
            arity, constructors, host_functions, named_arguments, words,
        };
    }

    pub fn bundled_source(path: &str) -> Option<&'static str> {
        helixlang_syntax::LIBRARIES
            .iter()
            .find_map(|&(name, source)| (name == path).then_some(source))
    }
}

#[cfg(test)]
mod bundled;
#[cfg(test)]
mod libraries;
#[cfg(test)]
mod parsed;
