//! Compile declarative figures to SVG, HTML, PDF and PNG.
//!
//! The writers share a flat figure IR. Coordinates are logical pixels with
//! **y pointing up**. The default CLI includes PNG rendering. Library users
//! can disable default features and enable `png` separately for raster layers.
//!
//! Command line: `hxs`. Spec: `docs/HELIXLANG.md`.

pub mod chart;
mod compile;
mod data;
mod geometry;
pub mod ir;
pub mod palette;
mod path;
mod render;
mod syntax;
mod text;
pub mod tree;
pub mod units;

pub use data::{newick, table};
pub use geometry::{geom, shape};
pub use helixexpr as expr;
pub use path::{mark, tips};
pub use render::{pdf, svg};
pub use syntax::{ast, parse, vars};
pub use text::{font, math, runs};

#[doc(no_inline)]
pub use ast::{Diag, STATEMENTS};
pub use compile::{
    CompileOptions, DEFAULT_WORK_LIMIT, Execution, FileDiag, KEY_NAMES, Library,
    PicCall, SourceMappedFigure, SourceOrigin, WorkOptions, bounds_of, compile,
    compile_files, compile_with, compile_with_font, compile_with_loader,
    compile_with_loader_and_profile, compile_with_source_map, execute, execute_with,
    execute_with_font, execute_with_profile, execute_with_row, figure_of,
    figure_of_with,
};
#[doc(no_inline)]
pub use font::{Cut, Face, Font, text_width};
pub use ir::{
    Anchor, Arrow, Bounds, Cap, Fading, Figure, Heads, Item, MathBox, MathStyle, P,
    Paint, Place, Rgba, Seg, Side, Style, Subpath, Tile, Tip, TipFill, TipKind, TipMode,
    Tips,
};
pub use parse::{SiteWork, WorkProfile};
#[cfg(feature = "png")]
pub use render::{png, terminal};
#[doc(no_inline)]
pub use shape::{ANCHORS, Shape, ShapeKind};
#[doc(no_inline)]
pub use vars::{Record, Var, Vars, font_vars_of, interpolate, printed, record, spell};
