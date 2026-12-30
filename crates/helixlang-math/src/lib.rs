//! Mathematical layout in em units, converted to figure coordinates at the baseline.
pub mod node;
use node::Node;
mod engine;
mod hbox;
mod katex_svg;
mod layout_box;
mod layout_options;
mod spacing;
mod stacked_delim;
mod surd;
mod to_display;
mod vbox;

use engine::layout;
use layout_box::LayoutBox;
use layout_options::LayoutOptions;
use resource_limits::validate_layout;
use to_display::to_display_list;

mod resource_limits;

mod scoped_options;

mod font;
mod types;

mod svg;
use crate::types::MathStyle as Engine;

use helixlang_figure::ir::{MathBox, MathPart, MathStyle, P, PathCmd, Rgba};

/// A typeset formula, ready to be dropped into an SVG document.
pub struct Fragment {
    /// Inner markup: paths, text and rules, in the fragment's own viewport.
    pub body: String,
    /// That viewport, as `left`, `top`, `width`, `height` in logical pixels.
    ///
    /// The units are the figure's own — a formula is laid out at its final size,
    /// never scaled on the way in — so a writer only has to move this corner to
    /// the place the caller asked for. The engine's `width`/`height` attributes
    /// are not used for this: they are the same numbers printed with fewer
    /// decimals, and taking the rounded one would invent a scale of 0.99996.
    pub view_box: [f32; 4],
    /// Distance from the top of the viewport down to the baseline.
    pub ascent: f32,
}

/// A formula laid out once: what it measures, and what it is made of.
#[derive(Debug)]
pub struct Typeset {
    /// Measured box, in logical pixels.
    pub metrics: MathBox,
    /// Drawable pieces, in the formula's own frame.
    pub parts: Vec<MathPart>,
}

fn box_of(
    nodes: &[Node],
    ink: Rgba,
    style: MathStyle,
) -> Result<crate::LayoutBox, String> {
    resource_limits::validate_input(nodes)?;
    // The engine's `Text` is TeX's text style, which is the one an inline
    // formula gets. Spelling the mapping here rather than re-exporting the
    // engine's enum keeps the rest of the crate from learning eight style names
    // it never uses.
    let engine = match style {
        MathStyle::Display => Engine::Display,
        MathStyle::Inline => Engine::Text,
    };
    let opts = crate::LayoutOptions::default()
        .with_style(engine)
        .with_color(crate::types::Color::new(ink.r, ink.g, ink.b, ink.a));
    let result = crate::layout(nodes, &opts);
    validate_layout(&result)?;
    Ok(result)
}

/// Measures a formula and cuts it into drawable pieces.
///
/// One layout pass, so the box and the pieces can never disagree.
pub fn typeset(
    nodes: &[Node],
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Typeset, String> {
    let b = box_of(nodes, ink, style)?;
    let list = crate::to_display_list(&b);
    // The engine works in em, y down, with the top of the box at y = 0. Our
    // frame is y up with the origin on the baseline.
    let asc = list.height as f32;
    let px = |v: f64| v as f32 * size;
    let up = |v: f64| (asc - v as f32) * size;
    let mut parts = Vec::with_capacity(list.items.len());
    for item in &list.items {
        parts.push(match item {
            crate::types::display_item::DisplayItem::GlyphPath {
                x,
                y,
                scale,
                font,
                char_code,
                color,
            } => MathPart::Glyph {
                at: P::new(px(*x), up(*y)),
                size: px(*scale),
                face: font.clone(),
                ch: glyph_char(font, *char_code),
                color: rgba(*color),
            },
            crate::types::display_item::DisplayItem::Line {
                x,
                y,
                width,
                thickness,
                color,
                ..
            } => MathPart::Rule {
                at: P::new(px(*x), up(*y)),
                width: px(*width),
                thickness: px(*thickness),
                color: rgba(*color),
            },
            crate::types::display_item::DisplayItem::Rect {
                x,
                y,
                width,
                height,
                color,
            } => MathPart::Rect {
                // Bottom-left: `y` is the top edge, `height` grows downward.
                at: P::new(px(*x), up(*y + *height)),
                size: P::new(px(*width), px(*height)),
                color: rgba(*color),
            },
            crate::types::display_item::DisplayItem::Path {
                x,
                y,
                commands,
                fill,
                color,
            } => {
                // Path coordinates are relative to `(x, y)`, all in em.
                let tx = *x;
                let ty = *y;
                let at = |qx: f64, qy: f64| P::new(px(tx + qx), up(ty + qy));
                let mut cmds = Vec::with_capacity(commands.len());
                for cmd in commands {
                    cmds.push(match *cmd {
                        crate::types::path_command::PathCommand::MoveTo { x, y } => {
                            PathCmd::Move(at(x, y))
                        }
                        crate::types::path_command::PathCommand::LineTo { x, y } => {
                            PathCmd::Line(at(x, y))
                        }
                        crate::types::path_command::PathCommand::QuadTo {
                            x1,
                            y1,
                            x,
                            y,
                        } => PathCmd::Quad(at(x1, y1), at(x, y)),
                        crate::types::path_command::PathCommand::CubicTo {
                            x1,
                            y1,
                            x2,
                            y2,
                            x,
                            y,
                        } => PathCmd::Cubic(at(x1, y1), at(x2, y2), at(x, y)),
                        crate::types::path_command::PathCommand::Close => PathCmd::Close,
                    });
                }
                MathPart::Path {
                    cmds,
                    fill: *fill,
                    width: size * 0.04,
                    color: rgba(*color),
                }
            }
        });
    }
    Ok(Typeset {
        metrics: MathBox {
            width: list.width as f32 * size,
            ascent: list.height as f32 * size,
            descent: list.depth as f32 * size,
        },
        parts,
    })
}

/// Typesets a formula into an SVG fragment.
pub fn fragment(
    nodes: &[Node],
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Fragment, String> {
    let b = box_of(nodes, ink, style)?;
    let list = crate::to_display_list(&b);
    let (body, view_box) = svg::fragment(&list, size);
    Ok(Fragment {
        body,
        view_box,
        ascent: b.height as f32 * size,
    })
}

fn rgba(c: crate::types::Color) -> Rgba {
    Rgba::with_alpha(c.r, c.g, c.b, c.a)
}

/// The character a `(face, code)` pair actually names.
///
/// The typesetter's codes are mostly Unicode, but the math alphanumerics
/// (script, double-struck, …) are private codes that only mean something to a
/// particular face, so the mapping has to come from the engine.
fn glyph_char(face: &str, code: u32) -> char {
    let id = font::FontId::parse(face).unwrap_or(font::FontId::MainRegular);
    font::katex_ttf_glyph_char(id, code)
}

/// KaTeX file that carries a face, as the typesetter names it.
///
/// `Main-Regular` → `KaTeX_Main-Regular.ttf`. Names the engine invents
/// (`Cjk-Regular`, system fallbacks) have no embedded file, and return `None`.
pub fn ttf_file(face: &str) -> Option<String> {
    let id = font::FontId::parse(face)?;
    let name = format!("KaTeX_{}.ttf", id.as_str());
    embedded(face).map(|_| name)
}

fn embedded(face: &str) -> Option<&'static [u8]> {
    match face {
        "AMS-Regular" => Some(include_bytes!("../fonts/KaTeX_AMS-Regular.ttf")),
        "Caligraphic-Bold" => {
            Some(include_bytes!("../fonts/KaTeX_Caligraphic-Bold.ttf"))
        }
        "Caligraphic-Regular" => {
            Some(include_bytes!("../fonts/KaTeX_Caligraphic-Regular.ttf"))
        }
        "Fraktur-Bold" => Some(include_bytes!("../fonts/KaTeX_Fraktur-Bold.ttf")),
        "Fraktur-Regular" => Some(include_bytes!("../fonts/KaTeX_Fraktur-Regular.ttf")),
        "Main-Bold" => Some(include_bytes!("../fonts/KaTeX_Main-Bold.ttf")),
        "Main-BoldItalic" => Some(include_bytes!("../fonts/KaTeX_Main-BoldItalic.ttf")),
        "Main-Italic" => Some(include_bytes!("../fonts/KaTeX_Main-Italic.ttf")),
        "Main-Regular" => Some(include_bytes!("../fonts/KaTeX_Main-Regular.ttf")),
        "Math-BoldItalic" => Some(include_bytes!("../fonts/KaTeX_Math-BoldItalic.ttf")),
        "Math-Italic" => Some(include_bytes!("../fonts/KaTeX_Math-Italic.ttf")),
        "SansSerif-Bold" => Some(include_bytes!("../fonts/KaTeX_SansSerif-Bold.ttf")),
        "SansSerif-Italic" => {
            Some(include_bytes!("../fonts/KaTeX_SansSerif-Italic.ttf"))
        }
        "SansSerif-Regular" => {
            Some(include_bytes!("../fonts/KaTeX_SansSerif-Regular.ttf"))
        }
        "Script-Regular" => Some(include_bytes!("../fonts/KaTeX_Script-Regular.ttf")),
        "Size1-Regular" => Some(include_bytes!("../fonts/KaTeX_Size1-Regular.ttf")),
        "Size2-Regular" => Some(include_bytes!("../fonts/KaTeX_Size2-Regular.ttf")),
        "Size3-Regular" => Some(include_bytes!("../fonts/KaTeX_Size3-Regular.ttf")),
        "Size4-Regular" => Some(include_bytes!("../fonts/KaTeX_Size4-Regular.ttf")),
        "Typewriter-Regular" => {
            Some(include_bytes!("../fonts/KaTeX_Typewriter-Regular.ttf"))
        }
        _ => None,
    }
}

/// Bytes of a face's font file, for a renderer that draws the glyphs itself.
pub fn font_bytes(face: &str) -> Option<Vec<u8>> {
    embedded(font::FontId::parse(face)?.as_str()).map(<[u8]>::to_vec)
}

/// A face's own vertical metrics, in em: `(ascent, descent)`.
///
/// Read from the file's `head` and `hhea` tables, because those are the numbers
/// a text pipeline uses to put a baseline into a line box. They differ from face
/// to face: `Main-Regular` is 0.903 / 0.272, `Math-Italic` 0.717 / 0.218. One
/// number for all of them — which is what a renderer does by default — leaves
/// the italic variable of `\varphi + 1` a third of a glyph below the digit
/// beside it.
///
/// Plain `ttf` only: these files have no `ttcf` collection header.
pub fn vertical(face: &str) -> Option<(f32, f32)> {
    let bytes = embedded(font::FontId::parse(face)?.as_str())?;
    let face = ttf_parser::Face::parse(bytes, 0).ok()?;
    let upm = f32::from(face.units_per_em());
    let hhea = face.tables().hhea;
    Some((
        f32::from(hhea.ascender) / upm,
        -f32::from(hhea.descender) / upm,
    ))
}

#[cfg(test)]
mod tests;
