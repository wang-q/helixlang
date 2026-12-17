//! Bridge to the LaTeX engine.
//!
//! This is the only place that knows the engine exists. Everything above it
//! speaks in `MathBox` and logical pixels; swapping the engine means rewriting
//! this file and nothing else.
//!
//! Coordinate trap: the engine lays out in em units with **y pointing down** and
//! the baseline at `y = height`. That flip is done here, once, and has nothing
//! to do with the flip the SVG writer does for the whole figure.

use ratex_types::MathStyle as Engine;

use crate::ir::{MathBox, MathPart, MathStyle, P, PathCmd, Rgba};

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
    latex: &str,
    ink: Rgba,
    style: MathStyle,
) -> Result<ratex_layout::LayoutBox, String> {
    check(latex)?;
    let nodes = ratex_parser::parse(latex)
        .map_err(|e| format!("Cannot typeset this formula: {e}"))?;
    // The engine's `Text` is TeX's text style, which is the one an inline
    // formula gets. Spelling the mapping here rather than re-exporting the
    // engine's enum keeps the rest of the crate from learning eight style names
    // it never uses.
    let engine = match style {
        MathStyle::Display => Engine::Display,
        MathStyle::Inline => Engine::Text,
    };
    let opts = ratex_layout::LayoutOptions::default()
        .with_style(engine)
        .with_color(ratex_types::Color::new(ink.r, ink.g, ink.b, ink.a));
    Ok(ratex_layout::layout(&nodes, &opts))
}

/// Commands that would reach outside the box: colour, size, box construction
/// and page-break control belong to the figure, not to the formula.
const FORBIDDEN: &[&str] = &[
    "\\color",
    "\\textcolor",
    "\\colorbox",
    "\\fcolorbox",
    "\\blue",
    "\\orange",
    "\\pink",
    "\\red",
    "\\green",
    "\\gray",
    "\\purple",
    "\\text",
    "\\textbf",
    "\\textrm",
    "\\textit",
    "\\textsf",
    "\\texttt",
    "\\textnormal",
    "\\huge",
    "\\Huge",
    "\\LARGE",
    "\\Large",
    "\\large",
    "\\normalsize",
    "\\small",
    "\\footnotesize",
    "\\scriptsize",
    "\\tiny",
    "\\hspace",
    "\\hfill",
    "\\hskip",
    "\\kern",
    "\\mkern",
    "\\mskip",
    "\\raisebox",
    "\\rule",
    "\\fbox",
    "\\hbox",
    "\\boxed",
    "\\newline",
    "\\tag",
    "\\htmlStyle",
    "\\htmlClass",
    "\\htmlData",
    "\\htmlId",
    "\\href",
    "\\url",
    "\\def",
    "\\gdef",
    "\\edef",
    "\\xdef",
    "\\let",
    "\\global",
    "\\long",
    "\\futurelet",
    "\\newcommand",
    "\\renewcommand",
    "\\providecommand",
    "\\smash",
    "\\mathllap",
    "\\mathrlap",
    "\\mathclap",
    "\\llap",
    "\\rlap",
    "\\clap",
];

const ENVIRONMENTS: &[&str] = &[
    "cases",
    "aligned",
    "matrix",
    "matrix*",
    "pmatrix",
    "pmatrix*",
    "bmatrix",
    "bmatrix*",
    "Bmatrix",
    "Bmatrix*",
    "vmatrix",
    "vmatrix*",
    "Vmatrix",
    "Vmatrix*",
    "smallmatrix",
];

fn check(latex: &str) -> Result<(), String> {
    for &word in FORBIDDEN {
        for (at, _) in latex.match_indices(word) {
            let after = latex[at + word.len()..].chars().next();
            if after.is_some_and(|c| c.is_alphabetic()) {
                continue;
            }
            return Err(format!(
                "`{word}` is not allowed in a formula; it changes the surrounding box (use `color=` for color and `size=` for size)"
            ));
        }
    }
    // The engine checks environment syntax. Track scope here so a row
    // separator cannot introduce an extra line outside the formula box.
    let mut rest = latex;
    let mut envs = Vec::new();
    while let Some(at) = rest.find(['\\', '%']) {
        if rest.as_bytes()[at] == b'%' {
            rest = rest[at..].split_once('\n').map_or("", |(_, tail)| tail);
            continue;
        }
        rest = &rest[at + 1..];
        let end = rest
            .find(|c: char| !c.is_alphabetic())
            .unwrap_or(rest.len());
        let command = &rest[..end];
        rest = &rest[end..];
        match command {
            "begin" | "end" => {
                let Some((name, tail)) = rest
                    .trim_start()
                    .strip_prefix('{')
                    .and_then(|s| s.split_once('}'))
                else {
                    return Err(format!(
                        "Expected an environment name after `\\{command}`"
                    ));
                };
                if !ENVIRONMENTS.contains(&name) {
                    return Err(format!(
                        "`{name}` environment is not supported in formulas"
                    ));
                }
                if command == "begin" {
                    envs.push(name);
                } else if envs.pop() != Some(name) {
                    return Err(format!("Mismatched formula environment `{name}`"));
                }
                rest = tail;
            }
            "cr" | ""
                if command == "cr" || (rest.starts_with('\\') && envs.is_empty()) =>
            {
                return Err("Formulas cannot contain line breaks here; use `\\\\` inside a matrix, `cases` or `aligned`".into());
            }
            "" => {
                if let Some(c) = rest.chars().next() {
                    rest = &rest[c.len_utf8()..];
                }
            }
            _ => {}
        }
    }
    if let Some(name) = envs.last() {
        return Err(format!("Unclosed formula environment `{name}`"));
    }
    Ok(())
}

/// Measures a formula and cuts it into drawable pieces.
///
/// One parse and one layout pass, so the box and the pieces can never disagree.
pub fn typeset(
    latex: &str,
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Typeset, String> {
    let b = box_of(latex, ink, style)?;
    let list = ratex_layout::to_display_list(&b);
    // The engine works in em, y down, with the top of the box at y = 0. Our
    // frame is y up with the origin on the baseline.
    let asc = list.height as f32;
    let px = |v: f64| v as f32 * size;
    let up = |v: f64| (asc - v as f32) * size;
    let mut parts = Vec::with_capacity(list.items.len());
    for item in &list.items {
        parts.push(match item {
            ratex_types::display_item::DisplayItem::GlyphPath {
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
            ratex_types::display_item::DisplayItem::Line {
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
            ratex_types::display_item::DisplayItem::Rect {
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
            ratex_types::display_item::DisplayItem::Path {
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
                        ratex_types::path_command::PathCommand::MoveTo { x, y } => {
                            PathCmd::Move(at(x, y))
                        }
                        ratex_types::path_command::PathCommand::LineTo { x, y } => {
                            PathCmd::Line(at(x, y))
                        }
                        ratex_types::path_command::PathCommand::QuadTo {
                            x1,
                            y1,
                            x,
                            y,
                        } => PathCmd::Quad(at(x1, y1), at(x, y)),
                        ratex_types::path_command::PathCommand::CubicTo {
                            x1,
                            y1,
                            x2,
                            y2,
                            x,
                            y,
                        } => PathCmd::Cubic(at(x1, y1), at(x2, y2), at(x, y)),
                        ratex_types::path_command::PathCommand::Close => PathCmd::Close,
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
    latex: &str,
    size: f32,
    ink: Rgba,
    style: MathStyle,
) -> Result<Fragment, String> {
    let b = box_of(latex, ink, style)?;
    let list = ratex_layout::to_display_list(&b);
    let opts = ratex_svg::SvgOptions {
        font_size: f64::from(size),
        // No padding: the caller positions the fragment by its baseline, and
        // padding would shift it by an amount nobody can see in the numbers.
        padding: 0.0,
        stroke_width: f64::from(size * 0.04),
        embed_glyphs: true,
        font_dir: String::new(),
    };
    let doc = ratex_svg::render_to_svg(&list, &opts);
    let Some(open_at) = doc.find("<svg") else {
        return Err("Formula typesetting produced no SVG".to_string());
    };
    let Some(close_at) = doc[open_at..].find('>').map(|i| open_at + i) else {
        return Err("The opening tag of the formula SVG is not closed".to_string());
    };
    let open = &doc[open_at..=close_at];
    let Some(body_at) = doc.rfind("</svg>") else {
        return Err("The formula SVG is not closed".to_string());
    };
    let view_box = attr_str(open, "viewBox")
        .and_then(|text| four(&text))
        .unwrap_or([
            0.0,
            0.0,
            b.width as f32 * size,
            (b.height + b.depth) as f32 * size,
        ]);
    Ok(Fragment {
        body: doc[close_at + 1..body_at].to_string(),
        view_box,
        ascent: b.height as f32 * size,
    })
}

/// The four numbers of a `viewBox`. Anything else — a percent, a fifth number —
/// is no view box, and the caller falls back to the measured box.
fn four(text: &str) -> Option<[f32; 4]> {
    let mut it = text.split_whitespace().map(|v| v.parse::<f32>().ok());
    let values = [it.next()??, it.next()??, it.next()??, it.next()??];
    it.next().is_none().then_some(values)
}

fn attr_str(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn rgba(c: ratex_types::Color) -> Rgba {
    Rgba::with_alpha(c.r, c.g, c.b, c.a)
}

/// The character a `(face, code)` pair actually names.
///
/// The typesetter's codes are mostly Unicode, but the math alphanumerics
/// (script, double-struck, …) are private codes that only mean something to a
/// particular face, so the mapping has to come from the engine.
fn glyph_char(face: &str, code: u32) -> char {
    let id = ratex_font::FontId::parse(face).unwrap_or(ratex_font::FontId::MainRegular);
    ratex_font::katex_ttf_glyph_char(id, code)
}

/// KaTeX file that carries a face, as the typesetter names it.
///
/// `Main-Regular` → `KaTeX_Main-Regular.ttf`. Names the engine invents
/// (`Cjk-Regular`, system fallbacks) have no embedded file, and return `None`.
pub fn ttf_file(face: &str) -> Option<String> {
    let id = ratex_font::FontId::parse(face)?;
    let name = format!("KaTeX_{}.ttf", id.as_str());
    ratex_katex_fonts::ttf_bytes(&name).map(|_| name)
}

/// Bytes of a face's font file, for a renderer that draws the glyphs itself.
pub fn font_bytes(face: &str) -> Option<Vec<u8>> {
    let name = ttf_file(face)?;
    ratex_katex_fonts::ttf_bytes(&name).map(std::borrow::Cow::into_owned)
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
    let bytes = font_bytes(face)?;
    let upm = f32::from(u16_at(table(&bytes, b"head")?, 18)?);
    let hhea = table(&bytes, b"hhea")?;
    let ascent = f32::from(i16_at(hhea, 4)?);
    let descent = f32::from(i16_at(hhea, 6)?);
    if upm <= 0.0 {
        return None;
    }
    Some((ascent / upm, -descent / upm))
}

/// Bytes of one table of an sfnt file.
fn table<'a>(font: &'a [u8], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let count = u16_at(font, 4)? as usize;
    for i in 0..count {
        let record = 12 + i * 16;
        if font.get(record..record + 4)? == tag.as_slice() {
            let offset = u32_at(font, record + 8)? as usize;
            let length = u32_at(font, record + 12)? as usize;
            return font.get(offset..offset + length);
        }
    }
    None
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn i16_at(b: &[u8], at: usize) -> Option<i16> {
    Some(i16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

#[cfg(test)]
mod tests {
    use super::four;

    #[test]
    fn a_view_box_has_exactly_four_numbers() {
        assert_eq!(four("-1 2 30 40"), Some([-1.0, 2.0, 30.0, 40.0]));
        assert_eq!(four("0 0 30"), None);
        assert_eq!(four("0 0 30 40%"), None);
        assert_eq!(four("0 0 30 40 50"), None);
    }
}
