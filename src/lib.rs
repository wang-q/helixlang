//! Compile declarative figures to SVG, HTML, PDF and PNG.
//!
//! The writers share a flat figure IR. Coordinates are logical pixels with
//! **y pointing up**. The default CLI includes PNG rendering. Library users
//! can disable default features and enable `png` separately for raster layers.
//!
//! Command line: `hxs`. Spec: `docs/HELIXLANG.md`.

pub mod chart;
mod compile;
mod render;

pub use helixexpr as expr;
pub mod math;
pub use helixlang_engine::{ast, newick, parse, table, tree, vars};
use helixlang_figure::bounds;
pub use helixlang_figure::math_font::FontId as MathFont;
pub use helixlang_figure::{palette, shape};
pub use render::{pdf, svg};

// Keep the compiler's and writers' shared helpers out of the public modules.

/// Font faces, text widths and vertical metrics.
pub mod font {
    pub use helixlang_figure::font::{
        Cut, Face, Font, advance, ascent, descent, measured, text_width, x_height,
    };
}

/// Paths, intersections, curve construction and transformations.
pub mod geom {
    pub(crate) use helixlang_figure::geom::visit_extrema;
    pub use helixlang_figure::geom::{
        ARROW_HEAD_HALF, End, Ends, Hit, KAPPA, NoWave, Path, Seg, TooShort, arc_cubics,
        arc_through, arrow_ends, at, at_distance, bezier_through, brace, circle_through,
        cosine, curvature, head_len, hobby, layered_figure, length, merge_path, normal,
        parabola, polygon, project_plane, resolve, rounded, sine, slice, snake, star,
        sub_cubic, transform_path, viewport, wave, zigzag,
    };
}

/// A flat list of drawing instructions in absolute, y-up logical pixels.
pub mod ir {
    pub use helixlang_figure::ir::{
        Anchor, Arrow, Bounds, Cap, Dash, Fading, Figure, FillRule, Heads, Item, Join,
        MAX_TIPS, Markers, MathBox, MathDraw, MathLayout, MathPart, MathPath, MathStyle,
        P, Paint, PathCmd, Place, Rgba, Seg, Side, Style, Subpath, Tile, Tip, TipFill,
        TipKind, TipMode, Tips,
    };
    pub(crate) use helixlang_figure::ir::{
        check_text, geometry_is_finite, math_center, outer_width, point_is_finite,
    };
}

/// Specifications for path markers.
pub mod mark {
    pub use helixlang_figure::mark::{Anchor, Position, ShapeKind, Shorten, Spec};
}

/// Rich text runs.
pub mod runs {
    pub use helixlang_figure::runs::{Bad, Run, parse, plain};
}

/// Arrowhead outlines and placement.
pub mod tips {
    pub use helixlang_figure::tips::{
        ArrowSpec, Cmd, Placed, Seat, outline, pen, placed, seats, shortening, solid,
    };
}

/// One logical centimetre is sixty pixels.
pub mod units {
    pub(crate) use helixlang_figure::units::{MM, PT};
}

#[doc(no_inline)]
pub use ast::{Diag, STATEMENTS};
pub use compile::{
    CompileOptions, DEFAULT_WORK_LIMIT, Execution, FileDiag, KEY_NAMES, Library,
    PicCall, SourceMappedFigure, SourceOrigin, WorkOptions, compile, compile_files,
    compile_with, compile_with_font, compile_with_loader,
    compile_with_loader_and_profile, compile_with_source_map, execute, execute_with,
    execute_with_font, execute_with_profile, execute_with_row,
};
#[doc(no_inline)]
pub use font::{Cut, Face, Font, text_width};
pub use helixlang_figure::{figure_of, figure_of_with};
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

/// Measure a slice of laid-out items without cloning them or building a figure.
///
/// Uses the same logical pixels and font metrics as [`crate::figure_of_with`].
/// Includes stroke widths, arrowheads and rotated text boxes. A clip contributes
/// its region's bounds, even if its children cover only part of that region.
/// Explicit figure framing and trimming do not apply. Returns `None` if no
/// item contributes bounds. This does not validate font coverage for export.
///
/// ```
/// use helixlang::{bounds_of, compile};
/// let fig = compile(r#"draw text([0,0],"Mean GC");"#).unwrap();
/// let label = bounds_of(&fig.items, &fig.font).unwrap();
/// assert_eq!(label.size(), fig.size());
/// ```
pub fn bounds_of(items: &[Item], font: &Font) -> Option<Bounds> {
    helixlang_figure::bounds_of(items, font)
}
