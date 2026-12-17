//! A declarative figure language: DSL → IR → SVG, HTML and PDF.
//!
//! Standalone on purpose — it knows nothing about a renderer, this repository or
//! its scenarios, so the same crate serves any project that wants vector figures
//! with real math typesetting. Coordinates are logical pixels with **y pointing
//! up**, so a figure reads the same way it is laid out in world space; the one
//! flip to SVG's y-down lives in [`svg`].
//!
//! Command line: `hxs`. Spec: `docs/HELIXLANG.md`.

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
pub(crate) use path::mark;
pub use path::tips;
pub use render::{pdf, svg};
pub use syntax::{ast, calc, calc_syntax, parse, vars};
pub use text::{font, math, runs};

#[doc(no_inline)]
pub use ast::{Diag, STATEMENTS};
pub use compile::{
    KEY_NAMES, Library, SourceMappedFigure, SourceOrigin, bounds_of, compile,
    compile_with, compile_with_font, compile_with_source_map, figure_of, figure_of_with,
};
#[doc(no_inline)]
pub use font::{Cut, Face, Font, text_width};
pub use ir::{
    Anchor, Arrow, Bounds, Cap, Fading, Figure, Heads, Item, MathBox, MathStyle, P,
    Paint, Place, Rgba, Seg, Side, Style, Subpath, Tile, Tip, TipFill, TipKind, TipMode,
    Tips,
};
#[cfg(feature = "png")]
pub use render::png;
#[doc(no_inline)]
pub use shape::{ANCHORS, Shape, ShapeKind};
#[doc(no_inline)]
pub use vars::{
    Record, Var, Vars, font_vars_of, interpolate, printed, record, spell,
    substitute_lets_with, substitute_with,
};
