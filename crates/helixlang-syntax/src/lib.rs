//! Parse drawing statements and evaluate HXS expressions and library imports.
pub mod chart;
pub use helixlang_geometry::geom::coordinates;
mod frontend;
mod names;
mod syntax;
pub mod table;
pub mod tex;
use ast::{Diag, STATEMENTS};
use helixexpr as expr;
use helixlang_geometry::{geom, mark, palette, tips};
use helixlang_ir as ir;
use ir::{
    P, Rgba, Seg, Subpath, font,
    font::{Cut, Face, Font},
};
pub use names::KEY_NAMES;
pub use syntax::{ast, chem, parse, vars};
use vars::{Var, Vars};

/// Inputs and source maps used when compiling a parsed drawing.
pub mod compiler {
    pub use crate::frontend::Frontend;
    pub use crate::parse::imports::FileDiag;
    pub use crate::parse::{
        InputRow, MAX_COPIES, Picture, Pictures, Program, SourceLine, imports, ink,
        picture_body, prepare, project, symbol, with_work,
    };
}
#[cfg(feature = "test-support")]
pub use parse::{imports::LIBRARIES, libraries::load, registry};
/// Work per expression budget. Browser builds retain the smaller allowance.
pub const DEFAULT_WORK_LIMIT: usize = if cfg!(target_family = "wasm") {
    1_000_000
} else {
    10_000_000
};
