//! Text faces and [formula font resources](math) shared by layout and drawing.
//!
//! # Text measurements
//! A face's own numbers: how wide each character is, and how far the ascent and
//! descent reach.
//!
//! The numbers come from the font bytes the caller hands in — `head` for the
//! units per em, `hhea` for the vertical metrics, `cmap`/`hmtx` for advances —
//! so a figure and the renderer that draws it are measured from the same file.
//! Before this the crate carried a generated table for one face, which only
//! answered for that face and only for the characters someone had remembered
//! to list.
//!
//! Nothing is summarised up front: a lookup parses the face and asks it. Parsing
//! is a zero-copy walk over the tables and the questions are binary searches, so
//! a compile that measures a few thousand characters is still cheaper than a
//! shaper. Widths are the sum of advances, without kerning. The native PDF
//! writer uses those advances too; SVG text is shaped by the viewer, so its
//! natural width can differ. Multi-run labels carry `textLength` to preserve
//! the widths used to position subsequent runs.
//!
//! A character the face has no glyph for is not an error. ASCII falls back to
//! `ASCII_ADVANCE`, everything else to one em — the rule that holds for the
//! ideographs and full-width punctuation a CJK face is set with. [`Font::measured`]
//! says which of the two happened.

pub mod math;
mod math_alpha;
mod text;

pub use text::*;
