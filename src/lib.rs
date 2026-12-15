//! A declarative figure language: DSL → IR → SVG, HTML and PDF.
//!
//! Standalone on purpose — it knows nothing about a renderer, this repository or
//! its scenarios, so the same crate serves any project that wants vector figures
//! with real math typesetting. Coordinates are logical pixels with **y pointing
//! up**, so a figure reads the same way it is laid out in world space; the one
//! flip to SVG's y-down lives in [`svg`].
//!
//! Command line: `hxs`. Spec: `docs/HELIXLANG.md`.

pub mod calc;
#[cfg(feature = "parser-experiment")]
pub mod calc_next;
pub mod font;
pub mod geom;
pub mod ir;
pub mod math;
pub mod newick;
pub mod palette;
pub mod parse;
#[cfg(feature = "parser-experiment")]
pub mod parse_next;
pub mod pdf;
pub mod runs;
pub mod shape;
pub mod svg;
pub mod table;
pub mod tips;
pub mod tree;
pub mod units;
pub mod vars;

mod compile;

pub use compile::{
    KEY_NAMES, compile, compile_with, compile_with_font, figure_of, figure_of_with,
};
#[cfg(feature = "parser-experiment")]
pub use compile::{compile_with_font_parser_experiment, compile_with_parser_experiment};
pub use font::{Cut, Face, Font, text_width};
pub use ir::{
    Anchor, Arrow, Bounds, Cap, Fading, Figure, Heads, Item, MathBox, MathStyle, P,
    Paint, Place, Rgba, Seg, Side, Style, Subpath, Tile, Tip, TipFill, TipKind, TipMode,
    Tips,
};
pub use parse::{Diag, STATEMENTS};
pub use shape::{ANCHORS, Shape, ShapeKind};
pub use vars::{
    Record, Var, Vars, font_vars_of, interpolate, printed, record, spell,
    substitute_lets_with, substitute_with,
};
