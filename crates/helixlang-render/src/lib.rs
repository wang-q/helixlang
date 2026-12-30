//! Write resolved drawings as SVG, HTML or PDF. The `png` feature also
//! enables raster layers, PNG output and terminal previews.
//!
//! Use the same frame and font for each output. The drawing borrows the items.
//!
//! ```
//! use helixlang_render::{ir::{Bounds, Drawing, Item, P, Style, font::Font}, pdf, svg};
//!
//! let items = [Item::Circle {
//!     center: P::new(8., 8.), r: 4., style: Style::default(),
//! }];
//! let page = Drawing {
//!     items: &items,
//!     bounds: Bounds { min: P::new(0., 0.), max: P::new(16., 16.) },
//!     font: Font::builtin(),
//! };
//! assert!(svg::to_svg(page).contains("<circle"));
//! assert!(pdf::to_pdf(page)?.starts_with(b"%PDF"));
//! # Ok::<(), String>(())
//! ```

use font::{Cut, Face, Font};
use helixlang_geometry::scatter::ClipBounds;
use helixlang_geometry::{bounds, geom, palette, tips, units};
pub use helixlang_ir as ir;
use ir::{Rgba, font};

pub mod pdf;
#[cfg(feature = "png")]
pub mod png;
#[cfg(feature = "png")]
mod raster;
mod scatter;
pub mod svg;

#[cfg(feature = "png")]
pub mod terminal;

/// Keep only this item's tips while fitting the mask and painting the layer.
fn faded_ink(
    item: &ir::Item,
    font: &Font,
    path: Option<&geom::Path>,
) -> (Option<ir::Bounds>, Vec<tips::Arrowhead>) {
    let heads: Vec<_> = match (path, item.style()) {
        (Some(path), Some(style)) => tips::arrowheads(path, style).collect(),
        _ => Vec::new(),
    };
    (bounds::bounds_with_arrowheads(item, font, &heads), heads)
}

/// The five stops of a ball: one colour mixed towards white where the light
/// lands and towards black at the rim.
///
/// PGF declares them at 0, 9, 18, 25 and 50 bp of a 50bp radius, the colour
/// mixed 15 parts to white, 75 to white, 70 to black and 50 to black, the last
/// stop plain black (`tikz.code.tex:639-645`). The gradient is written with the
/// full half-box as its radius (`r="1"`), so each fraction is the stop's radius
/// over 50bp: the third one lands on the box's edge and the last is twice as far
/// out, which is where the corners of a non-square box take their darkening.
fn ball_stops(color: Rgba) -> [(f32, Rgba); 5] {
    let towards = |other: [f32; 3], share: f32| {
        Rgba::with_alpha(
            color.r + (other[0] - color.r) * share,
            color.g + (other[1] - color.g) * share,
            color.b + (other[2] - color.b) * share,
            color.a,
        )
    };
    [
        (0.0, towards([1.0, 1.0, 1.0], 0.85)),
        (0.18, towards([1.0, 1.0, 1.0], 0.25)),
        (0.36, towards([0.0, 0.0, 0.0], 0.30)),
        (0.5, towards([0.0, 0.0, 0.0], 0.50)),
        (1.0, towards([0.0, 0.0, 0.0], 1.00)),
    ]
}

/// How much of a [`crate::ir::Paint::Fade`]'s box is solid before it starts to thin out.
///
/// `circle with fuzzy edge 15 percent` puts its two stops at 21.25bp and 25bp of
/// a 25bp radius, so the ramp is the last 15% of the way to the edge
/// (`libraries/pgflibraryfadings.code.tex:44-47`). The printed page agrees to
/// within a point: the manual's one shadow, on page 189, is solid to about
/// 0.86 of the box's half-width and gone by 0.96 (`DESIGN.md`, 「影子」).
const FADE_SOLID: f32 = 0.85;
