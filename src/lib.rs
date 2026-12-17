//! A declarative figure language: DSL → IR → SVG, HTML and PDF.
//!
//! Standalone on purpose — it knows nothing about a renderer, this repository or
//! its scenarios, so the same crate serves any project that wants vector figures
//! with real math typesetting. Coordinates are logical pixels with **y pointing
//! up**, so a figure reads the same way it is laid out in world space; the one
//! flip to SVG's y-down lives in [`svg`].
//!
//! Command line: `hxs`. Spec: `docs/HELIXLANG.md`.

pub mod ast;
pub mod calc;
pub mod calc_syntax;
pub mod font;
pub mod geom;
pub mod ir;
pub mod math;
pub mod newick;
mod outline;
pub mod palette;
pub mod parse;
pub mod pdf;
mod project;
pub mod runs;
pub mod shape;
pub mod svg;
mod svg_path;
pub mod table;
pub mod tips;
pub mod tree;
pub mod units;
pub mod vars;

mod compile;
mod mark;

pub use ast::{Diag, STATEMENTS};
pub use compile::{
    KEY_NAMES, Library, SourceMappedFigure, SourceOrigin, compile, compile_with,
    compile_with_font, compile_with_source_map, figure_of, figure_of_with,
};
pub use font::{Cut, Face, Font, text_width};
pub use ir::{
    Anchor, Arrow, Bounds, Cap, Fading, Figure, Heads, Item, MathBox, MathStyle, P,
    Paint, Place, Rgba, Seg, Side, Style, Subpath, Tile, Tip, TipFill, TipKind, TipMode,
    Tips,
};
pub use shape::{ANCHORS, Shape, ShapeKind};
pub use vars::{
    Record, Var, Vars, font_vars_of, interpolate, printed, record, spell,
    substitute_lets_with, substitute_with,
};
