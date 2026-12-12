//! How long a number is.
//!
//! A coordinate is a logical pixel, sixty to the centimetre, which puts the
//! paper at 152.4 dpi. Line widths, dash patterns, the size of a tip and the
//! size of the words are all counted in that same pixel, so every length in
//! the language comes through one of the two numbers below.
//!
//! `docs/HELIXLANG.md` §2.1 prints the table, `docs/DESIGN.md` the reason it is
//! sixty and not the 37.8 of a CSS pixel.

/// One TeX point in logical pixels.
///
/// TeX's point is 1/72.27 of an inch and an inch is 2.54cm, so a point is
/// `60 × 2.54 ÷ 72.27` = 2.1088 pixels. PGF writes the named line widths, the
/// dash patterns, the decoration segments and the size of the two drawn arrow
/// heads in points; they all come through here.
pub(crate) const PT: f32 = 60.0 * 2.54 / 72.27;

/// One millimetre in logical pixels: sixty to the centimetre.
pub(crate) const MM: f32 = 6.0;
