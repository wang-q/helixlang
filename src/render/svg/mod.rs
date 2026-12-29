//! SVG writer. One consumer of the IR; a renderer is another.
//!
//! This is a *preview* channel: a figure written here is meant to be opened in a
//! browser or diffed in a test, not read back. By default text goes out as `<text>` with a
//! system font stack, which the future SVG reader will not accept — that reader
//! only needs the path geometry of things we generate.

use helixlang_figure::font as fonts;
mod embed;
mod outline;
mod subset;

/// Embed only the TrueType glyphs used by selectable text.
pub fn to_svg_with_subsets(fig: &Figure) -> Result<String, String> {
    let mut fonts = embed::Fonts::default();
    fonts.subsets = Some(Vec::new());
    write_svg(fig, None, TextMode::Embed(fonts))
}

/// Wrap an SVG with embedded TrueType subsets in an HTML page.
pub fn to_html_with_subsets(fig: &Figure, title: &str) -> Result<String, String> {
    html(title, to_svg_with_subsets(fig)?)
}

use crate::font::{Cut, Face, Font};
use crate::geom;
use crate::ir::{
    Anchor, Arrow, Bounds, Cap, Fading, Figure, FillRule, Item, Join, P, Paint, Rgba,
    Seg, Style, Tile, Tip, TipFill, TipKind,
};
use crate::math;
use crate::palette;
use crate::tips;
use crate::units::{MM, PT};

const FONT_STACK: &str =
    "Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, sans-serif";
/// The stack a leaning run is drawn with: a face that has an italic cut, first.
///
/// Noto Sans SC has none, and a browser asked to lean it invents an oblique
/// while resvg sets the run upright. Arial does have one, and Arimo — the face
/// the run was measured in — has the same advances, so naming Arial first puts
/// the letters where they were measured. Chinese characters have no glyph in
/// Arial, fall through to the CJK families, and stay upright, which is what a
/// Chinese text does with a leaning phrase.
const FONT_STACK_ITALIC: &str = "Arial, Arimo, Liberation Sans, Helvetica, \
                                 Noto Sans SC, Source Han Sans SC, PingFang SC, Segoe UI, \
                                 sans-serif";
/// The monospaced stack: the first face with a glyph wins.
const MONO_STACK: &str = "Fira Mono, DejaVu Sans Mono, ui-monospace, monospace";
/// The serif stack: the faces a box that quotes a book would be set in.
const SERIF_STACK: &str =
    "Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, serif";
/// That stack with a face that has an italic cut in front, on the same argument
/// as [`FONT_STACK_ITALIC`]: Tinos Italic is Times New Roman Italic's advances.
const SERIF_STACK_ITALIC: &str = "Times New Roman, Tinos, Liberation Serif, \
                                  Noto Serif SC, Source Han Serif SC, Songti SC, Georgia, \
                                  serif";

/// Options shared by standalone SVG and inline HTML output.
#[derive(Clone, Copy, Debug, Default)]
pub struct SvgOptions {
    /// Replace text with paths and report missing glyphs.
    pub outline_text: bool,
}

/// Writes an SVG, returning an error if a requested outline is unavailable.
pub fn to_svg_with_options(fig: &Figure, options: SvgOptions) -> Result<String, String> {
    let mode = if options.outline_text {
        TextMode::Outline(Default::default())
    } else {
        TextMode::System
    };
    write_svg(fig, None, mode)
}

/// Writes selectable SVG text with each used TTF or OTF file embedded in full.
pub fn to_svg_with_fonts(fig: &Figure) -> Result<String, String> {
    write_svg(fig, None, TextMode::Embed(Default::default()))
}

enum TextMode {
    System,
    Outline(outline::Outlines),
    Embed(embed::Fonts),
}

#[derive(Default, Clone, Copy)]
struct Scope<'a> {
    children: Option<&'a [crate::SourceOrigin]>,
    clip: super::ClipBounds,
}

pub(crate) fn glyph(
    file: &ttf_parser::Face<'_>,
    face: Face,
    cut: Cut,
    ch: char,
) -> Result<ttf_parser::GlyphId, String> {
    file.glyph_index(ch).filter(|id| id.0 != 0).ok_or_else(|| {
        format!(
            "SVG writer: the {face:?} {cut:?} face has no glyph for `{ch}` (U+{:04X})",
            ch as u32
        )
    })
}

/// Writes a figure as an SVG document.
///
/// Output width and height are each at least one logical pixel. The caller must
/// supply valid IR; this writer does not return validation diagnostics.
///
/// # Panics
/// Panics on invalid XML text. Use [`to_svg_with_options`] for unchecked IR.
pub fn to_svg(fig: &Figure) -> String {
    write_svg(fig, None, TextMode::System).expect("expected XML-compatible drawing text")
}

/// Give the whole figure a single accessible name, including outlined text.
///
/// Pass an unlabeled SVG or HTML document emitted by this module. The same
/// operation works with source maps, embedded fonts and print dimensions.
/// The page title and the contents of the SVG are preserved.
pub fn with_alt(mut document: String, alt: &str) -> Result<String, String> {
    crate::ir::check_text(alt)?;
    if alt.trim().is_empty() {
        return Err("SVG alternative text must not be empty".into());
    }
    let Some((_, svg)) =
        document.split_once(r#"<svg xmlns="http://www.w3.org/2000/svg""#)
    else {
        return Err("Expected an SVG or HTML document generated by HelixLang".into());
    };
    let Some((root, _)) = svg.split_once('>') else {
        return Err("Incomplete SVG opening tag".into());
    };
    if root.contains(" aria-label=") {
        return Err("SVG already has alternative text".into());
    }
    // Character references prevent XML attribute whitespace normalization.
    let label = escape(alt).replace('\n', "&#10;").replace('\t', "&#9;");
    let end = document.len() - svg.len() + root.len();
    document.insert_str(end, &format!(r#" role="img" aria-label="{label}""#));
    Ok(document)
}

/// Writes an SVG with source-line attributes on each IR item.
///
/// `origins` must have one entry per top-level item in `fig`, and each clip
/// origin must have one child per item inside that clip. The ordinary
/// [`to_svg`] output remains unchanged and carries no source attributes.
pub fn to_svg_with_source_map(
    fig: &Figure,
    origins: &[crate::SourceOrigin],
) -> Result<String, &'static str> {
    if origins.len() != fig.items.len() {
        return Err("source map length must match the figure item count");
    }
    if !source_map_matches(&fig.items, origins) {
        return Err("source map must match the items inside each clip");
    }
    write_svg(fig, Some(origins), TextMode::System)
        .map_err(|_| "invalid XML character in SVG text")
}

fn source_map_matches(items: &[Item], origins: &[crate::SourceOrigin]) -> bool {
    items.len() == origins.len()
        && items.iter().zip(origins).all(|(item, origin)| match item {
            Item::Opacity { items, .. } | Item::Clip { items, .. } => {
                source_map_matches(items, &origin.children)
            }
            _ => origin.children.is_empty(),
        })
}

fn write_origin_group(out: &mut String, origin: &crate::SourceOrigin) {
    out.push_str(&format!("<g data-hxs-line=\"{}\"", origin.line));
    if let Some(copy) = origin.each_copy {
        out.push_str(&format!(" data-hxs-each-copy=\"{copy}\""));
    }
    if let Some(call) = origin.usepic {
        out.push_str(&format!(" data-hxs-usepic-line=\"{}\"", call.line));
        if let Some(copy) = call.each_copy {
            out.push_str(&format!(" data-hxs-usepic-each-copy=\"{copy}\""));
        }
    }
    out.push_str(">\n");
}

/// Keep the viewBox in logical units and express the viewport in millimetres.
#[cfg(feature = "png")]
pub fn to_print_svg(
    fig: &Figure,
    images: &[(usize, &crate::png::Raster)],
) -> Result<String, String> {
    print_svg(fig, images, TextMode::System)
}

/// Print physical dimensions and embed the glyphs used by selectable labels.
#[cfg(feature = "png")]
pub fn to_print_svg_with_subsets(
    fig: &Figure,
    images: &[(usize, &crate::png::Raster)],
) -> Result<String, String> {
    let mut fonts = embed::Fonts::default();
    fonts.subsets = Some(Vec::new());
    print_svg(fig, images, TextMode::Embed(fonts))
}
#[cfg(feature = "png")]
fn print_svg(
    fig: &Figure,
    images: &[(usize, &crate::png::Raster)],
    mode: TextMode,
) -> Result<String, String> {
    if !fig.bounds.is_finite() || fig.size().0 <= 0. || fig.size().1 <= 0. {
        return Err("Invalid print bounds".into());
    }
    if images.iter().any(|(i, _)| *i > fig.items.len()) {
        return Err("Invalid raster index".into());
    }
    write_document(fig, None, mode, true, |index, out| {
        for (id, (_, r)) in images.iter().enumerate().filter(|(_, (i, _))| *i == index) {
            if let Some(clip) = r.clip {
                let (w, h) = clip.size();
                out.push_str(&format!(r#"<clipPath id="raster{id}"><rect x="{}" y="{}" width="{w}" height="{h}"/></clipPath><g clip-path="url(#raster{id})">"#,clip.min.x,-clip.max.y));
            }
            write_image(out, r)?;
            if r.clip.is_some() {
                out.push_str("</g>");
            }
        }
        Ok(())
    })
}
#[cfg(feature = "png")]
fn write_image(out: &mut String, r: &crate::png::Raster) -> Result<(), String> {
    let [a, b, c, d, e, f] = r.matrix;
    let (b, c, f) = (-b, -c, -f);
    let sampling = if r.smooth { "auto" } else { "pixelated" };
    let bounds = r.bounds;
    let (w, h) = bounds.size();
    out.push_str(&format!(r#"<image transform="matrix({a} {b} {c} {d} {e} {f})" image-rendering="{sampling}" preserveAspectRatio="none" x="{}" y="{}" width="{w}" height="{h}" href="data:image/png;base64,"#,bounds.min.x,-bounds.max.y));
    embed::base64(&r.pixels.encode_png().map_err(|e| e.to_string())?, out);
    out.push_str("\"/>\n");
    Ok(())
}

fn write_svg(
    fig: &Figure,
    origins: Option<&[crate::SourceOrigin]>,
    mode: TextMode,
) -> Result<String, String> {
    write_document(fig, origins, mode, false, |_, _| Ok(()))
}
fn write_document(
    fig: &Figure,
    origins: Option<&[crate::SourceOrigin]>,
    mut mode: TextMode,
    print: bool,
    mut insert: impl FnMut(usize, &mut String) -> Result<(), String>,
) -> Result<String, String> {
    let xlink = if matches!(mode, TextMode::Outline(_)) {
        r#" xmlns:xlink="http://www.w3.org/1999/xlink""#
    } else {
        ""
    };
    let b = fig.bounds;
    let (w, h) = ((b.max.x - b.min.x).max(1.0), (b.max.y - b.min.y).max(1.0));
    let (width, height) = if print {
        (
            format!("{}mm", fig.size().0 / MM),
            format!("{}mm", fig.size().1 / MM),
        )
    } else {
        (w.to_string(), h.to_string())
    };
    let mut out = String::new();
    let mut defs = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\"{xlink} viewBox=\"{} {} {} {}\" width=\"{width}\" height=\"{height}\">\n",
        fmt(b.min.x),
        fmt(-b.max.y),
        fmt(w),
        fmt(h)
    ));
    for (index, item) in fig.items.iter().enumerate() {
        insert(index, &mut out)?;
        if let Some(origins) = origins {
            let origin = &origins[index];
            write_origin_group(&mut out, origin);
            write_item(
                &mut out,
                item,
                Scope {
                    children: Some(&origin.children),
                    ..Default::default()
                },
                &fig.font,
                &mut defs,
                &mut mode,
            )?;
            out.push_str("</g>\n");
        } else {
            write_item(
                &mut out,
                item,
                Scope::default(),
                &fig.font,
                &mut defs,
                &mut mode,
            )?;
        }
    }
    insert(fig.items.len(), &mut out)?;
    // Shadings are named where they are used and defined once, above the
    // drawing: a `<linearGradient>` is written as it is met, and a document
    // that defined none gets no `<defs>` at all, so every figure drawn before
    // shades existed keeps its bytes.
    match mode {
        TextMode::Outline(cache) => defs.push_str(&cache.defs),
        TextMode::Embed(fonts) => fonts.write(&fig.font, &mut defs)?,
        TextMode::System => {}
    }
    if !defs.is_empty() {
        let at = out.find(">\n").map(|i| i + 2).unwrap_or(0);
        out.insert_str(at, &format!("<defs>\n{defs}</defs>\n"));
    }
    out.push_str("</svg>\n");
    Ok(out)
}

/// Writes a figure into a page whose background is the palette's `bg`, so the
/// browser preview uses the figure's background colour.
///
/// # Panics
/// Panics on invalid XML text in the figure or title. Use [`to_html_with_options`]
/// to receive a diagnostic.
pub fn to_html(fig: &Figure, title: &str) -> String {
    to_html_with_options(fig, title, SvgOptions::default())
        .expect("expected XML-compatible drawing text")
}

/// Writes an HTML page using the given SVG options.
pub fn to_html_with_options(
    fig: &Figure,
    title: &str,
    options: SvgOptions,
) -> Result<String, String> {
    html(title, to_svg_with_options(fig, options)?)
}

/// Writes an HTML page with the same full font files as [`to_svg_with_fonts`].
pub fn to_html_with_fonts(fig: &Figure, title: &str) -> Result<String, String> {
    html(title, to_svg_with_fonts(fig)?)
}

fn html(title: &str, mut svg: String) -> Result<String, String> {
    crate::ir::check_text(title)?;
    let bg = crate::palette::get("bg")
        .unwrap_or(Rgba::rgb(0.0, 0.0, 0.0))
        .hex();
    let header = format!(
        "<!doctype html>\n<meta charset=\"utf-8\">\n<title>{}</title>\n\
         <style>\n  body {{ margin: 0; background: {bg}; display: grid; place-items: center; min-height: 100vh; }}\n  \
         svg {{ max-width: 96vw; max-height: 96vh; }}\n</style>\n",
        escape(title)
    );
    svg.insert_str(0, &header);
    Ok(svg)
}

/// Writes one item, behind a mask when its style asked for a fading.
///
/// A fading is a ramp over the *whole* item, stroke and tips included, so the
/// item is written into a holding string first and wrapped once. The ramp is
/// fitted to the item's own box — the ink box, which is the path's box grown by
/// half a line width when something is stroked, exactly the box PGF fits a
/// fading over (`pgfcoretransparency.code.tex:176-206`).
fn write_item(
    out: &mut String,
    item: &Item,
    scope: Scope<'_>,
    font: &Font,
    defs: &mut String,
    mode: &mut TextMode,
) -> Result<(), String> {
    let Some(fade) = item.style().and_then(|style| style.fading) else {
        return write_ink(out, item, scope, font, defs, false, mode);
    };
    // A shot at the truth: an item with no ink of its own has no box to fit a
    // ramp over, and a mask over nothing is nothing.
    let Some(b) = crate::bounds::item_bounds(item, font) else {
        return write_ink(out, item, scope, font, defs, false, mode);
    };
    let mut body = String::new();
    write_ink(&mut body, item, scope, font, defs, false, mode)?;
    let n = defs.matches("<mask ").count();
    let (mask, gradient) = masked(fade, b, &format!("mask{n}"), &format!("mask{n}g"));
    defs.push_str(&gradient);
    defs.push_str(&mask);
    out.push_str(&format!("<g mask=\"url(#mask{n})\">\n{body}</g>\n"));
    Ok(())
}

fn write_ink(
    out: &mut String,
    item: &Item,
    scope: Scope<'_>,
    font: &Font,
    defs: &mut String,
    clipping: bool,
    mode: &mut TextMode,
) -> Result<(), String> {
    let put_shape = |out: &mut String,
                     tag: &str,
                     geometry: &str,
                     style: &Style,
                     defs: &mut String| {
        if clipping && style.fillrule == FillRule::EvenOdd {
            put(
                out,
                tag,
                &format!("{geometry} clip-rule=\"evenodd\""),
                style,
                defs,
            );
        } else {
            put(out, tag, geometry, style, defs);
        }
    };
    match item {
        Item::Markers(batch) => {
            #[cfg(feature = "png")]
            if let Some(scale) = batch.raster_scale() {
                if let Some(image) =
                    crate::png::paint_scatter(batch, font, scope.clip, scale)?
                {
                    write_image(out, &image)?;
                }
                return Ok(());
            }
            for path in scope.clip.paths(batch, font) {
                write_item(out, &path, Scope::default(), font, defs, mode)?;
            }
        }
        // A clip is a region and what shows through it. The region is written
        // into `<clipPath>` as the ordinary element it is: SVG reads the raw
        // geometry of a clip's children and ignores their ink, so the same
        // writer serves both and a region cannot drift from the shape it names.
        Item::Opacity { items, .. } | Item::Clip { items, .. } => {
            let mut clip = scope.clip;
            if let Item::Opacity { opacity, .. } = item {
                out.push_str(&format!("<g opacity=\"{opacity}\">\n"));
            } else if let Item::Clip { region, .. } = item {
                clip = clip.within(item, font, 0.);
                let n = defs.matches("<clipPath").count() + 1;
                let mut held = String::new();
                // A clip reads its child's geometry and ignores its ink, so the
                // region goes out unadorned: a mask has no place inside a
                // `<clipPath>`.
                write_ink(
                    &mut held,
                    region,
                    Scope::default(),
                    font,
                    &mut String::new(),
                    true,
                    mode,
                )?;
                defs.push_str(&format!(
                    "<clipPath id=\"clip{n}\">\n{held}</clipPath>\n"
                ));
                out.push_str(&format!("<g clip-path=\"url(#clip{n})\">\n"));
            }
            for (index, inner) in items.iter().enumerate() {
                match scope.children.and_then(|list| list.get(index)) {
                    Some(origin) => {
                        write_origin_group(out, origin);
                        write_item(
                            out,
                            inner,
                            Scope {
                                children: Some(&origin.children),
                                clip,
                            },
                            font,
                            defs,
                            mode,
                        )?;
                        out.push_str("</g>\n");
                    }
                    None => write_item(
                        out,
                        inner,
                        Scope {
                            children: None,
                            clip,
                        },
                        font,
                        defs,
                        mode,
                    )?,
                }
            }
            out.push_str("</g>\n");
        }
        Item::Line { pts, closed, style } => {
            if pts.len() < 2 {
                return Ok(());
            }
            let fmt = path_format(pts.iter().copied().chain(closed.then_some(pts[0])));
            let mut d = format!("M {} {}", fmt(pts[0].x), fmt(-pts[0].y));
            for p in &pts[1..] {
                d.push_str(&format!(" L {} {}", fmt(p.x), fmt(-p.y)));
            }
            if *closed {
                d.push_str(" Z");
            }
            put_shape(out, "path", &format!("d=\"{d}\""), style, defs);
            if !clipping {
                arrows(out, item, style);
            }
        }
        Item::Path { subpaths, style } => {
            if subpaths.iter().all(|sub| sub.segs.is_empty()) {
                return Ok(());
            }
            // One `M` per subpath: the pen lifts between them, and a `Z` closes
            // the subpath it ends rather than the whole `d`.
            let mut d = String::new();
            for sub in subpaths {
                if sub.segs.is_empty() {
                    continue;
                }
                let points = sub
                    .segs
                    .iter()
                    .flat_map(|seg| match *seg {
                        Seg::Line(p) => [Some(p), None, None],
                        Seg::Curve { c1, c2, to } => [Some(c1), Some(c2), Some(to)],
                    })
                    .flatten();
                let fmt = path_format(
                    std::iter::once(sub.start)
                        .chain(points)
                        .chain(sub.closed.then_some(sub.start)),
                );
                d.push_str(&format!("M {} {}", fmt(sub.start.x), fmt(-sub.start.y)));
                for seg in &sub.segs {
                    match seg {
                        Seg::Line(to) => {
                            d.push_str(&format!(" L {} {}", fmt(to.x), fmt(-to.y)));
                        }
                        Seg::Curve { c1, c2, to } => {
                            d.push_str(&format!(
                                " C {} {}, {} {}, {} {}",
                                fmt(c1.x),
                                fmt(-c1.y),
                                fmt(c2.x),
                                fmt(-c2.y),
                                fmt(to.x),
                                fmt(-to.y)
                            ));
                        }
                    }
                }
                if sub.closed {
                    d.push_str(" Z");
                }
            }
            put_shape(out, "path", &format!("d=\"{d}\""), style, defs);
            if !clipping {
                arrows(out, item, style);
            }
        }
        Item::Curve {
            p0,
            c1,
            c2,
            p3,
            style,
        } => {
            let fmt = path_format([*p0, *c1, *c2, *p3]);
            let d = format!(
                "M {} {} C {} {}, {} {}, {} {}",
                fmt(p0.x),
                fmt(-p0.y),
                fmt(c1.x),
                fmt(-c1.y),
                fmt(c2.x),
                fmt(-c2.y),
                fmt(p3.x),
                fmt(-p3.y)
            );
            put_shape(out, "path", &format!("d=\"{d}\""), style, defs);
            if !clipping {
                arrows(out, item, style);
            }
        }
        Item::Arc {
            center,
            r,
            from,
            to,
            style,
        } => {
            // Signed: a negative turn runs the other way, which is sweep-flag 1
            // in a frame whose y is flipped (see `fmt(-y)` below).
            let delta = to - from;
            let large = usize::from(delta.abs() > 180.0);
            let sweep = usize::from(delta < 0.0);
            let a0 = from.to_radians();
            let a1 = to.to_radians();
            let p0 = P::new(center.x + r * a0.cos(), center.y + r * a0.sin());
            let p1 = P::new(center.x + r * a1.cos(), center.y + r * a1.sin());
            let fmt = path_format([p0, p1]);
            let d = format!(
                "M {} {} A {} {} 0 {large} {sweep} {} {}",
                fmt(p0.x),
                fmt(-p0.y),
                length(*r),
                length(*r),
                fmt(p1.x),
                fmt(-p1.y)
            );
            put_shape(out, "path", &format!("d=\"{d}\""), style, defs);
            // An arc used to get no head at all, while the screen drew one.
            if !clipping {
                arrows(out, item, style);
            }
        }
        Item::Wedge {
            center,
            inner,
            outer,
            from,
            to,
            style,
        } => {
            let delta = to - from;
            let large = usize::from(delta.abs() > 180.0);
            let sweep = usize::from(delta < 0.0);
            let at = |degrees: f32, r: f32| {
                let a = degrees.to_radians();
                (center.x + r * a.cos(), -(center.y + r * a.sin()))
            };
            let (ox0, oy0) = at(*from, *outer);
            let (ox1, oy1) = at(*to, *outer);
            let (ix0, iy0) = at(*from, *inner);
            let (ix1, iy1) = at(*to, *inner);
            let fmt = path_format([
                P::new(ox0, oy0),
                P::new(ox1, oy1),
                P::new(ix1, iy1),
                P::new(ix0, iy0),
                P::new(ox0, oy0),
            ]);
            let radius = |r: f32| {
                if outer - inner <= 0.01 {
                    r.to_string()
                } else {
                    length(r)
                }
            };
            // Two arcs of different radii, joined by the two radial edges. The
            // outer one runs with the angle (same sweep flag as `Arc`); the
            // inner one runs back, so its flag flips.
            let d = format!(
                "M {} {} A {r} {r} 0 {large} {sweep} {} {} L {} {} A {ri} {ri} 0 {large} {back} {} {} Z",
                fmt(ox0),
                fmt(oy0),
                fmt(ox1),
                fmt(oy1),
                fmt(ix1),
                fmt(iy1),
                fmt(ix0),
                fmt(iy0),
                r = radius(*outer),
                ri = radius(*inner),
                back = 1 - sweep
            );
            put_shape(out, "path", &format!("d=\"{d}\""), style, defs);
        }
        Item::Rect {
            min,
            max,
            radius,
            style,
        } => {
            put_shape(
                out,
                "rect",
                &format!(
                    "x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"",
                    fmt(min.x),
                    fmt(-max.y),
                    length(max.x - min.x),
                    length(max.y - min.y),
                    length(*radius)
                ),
                style,
                defs,
            );
        }
        Item::Circle { center, r, style } => {
            put_shape(
                out,
                "circle",
                &format!(
                    "cx=\"{}\" cy=\"{}\" r=\"{}\"",
                    fmt(center.x),
                    fmt(-center.y),
                    length(*r)
                ),
                style,
                defs,
            );
        }
        Item::Ellipse {
            center,
            rx,
            ry,
            style,
        } => {
            put_shape(
                out,
                "ellipse",
                &format!(
                    "cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"",
                    fmt(center.x),
                    fmt(-center.y),
                    length(*rx),
                    length(*ry)
                ),
                style,
                defs,
            );
        }
        Item::Text {
            pos,
            anchor,
            text,
            size,
            color,
            face,
            cut,
            rotate,
            text_length,
        } => {
            crate::ir::check_text(text)?;
            // A label that fails a width check can use `size=0` to hide
            // itself. Omit the invisible element entirely.
            if *size <= 0.0 {
                return Ok(());
            }
            // A face the caller handed in is named ahead of the stack, so a
            // browser that has it draws the cut the layout measured; without
            // one the stack, the cut's weight and the italic stack are all
            // there is. Mono and serif are always the crate's own faces.
            let drawn = match face {
                Face::Ui => fonts::file(Face::Ui, font, *cut)
                    .filter(|drawn| !fonts::is_builtin(drawn)),
                Face::Mono | Face::Serif => None,
            };
            // A turned run is turned here, where the y axis flips: a
            // counter-clockwise angle in the figure is a clockwise one in SVG,
            // around the middle of the run's own box as specified by the IR.
            let turn = if *rotate == 0.0 {
                String::new()
            } else {
                let w = text_length
                    .filter(|_| text.chars().count() > 1)
                    .unwrap_or_else(|| face.width(font, *cut, text, *size));
                let (x0, x1) = span(pos.x, w, *anchor);
                format!(
                    " transform=\"rotate({} {} {})\"",
                    fmt(-*rotate),
                    fmt((x0 + x1) * 0.5),
                    fmt(-(pos.y + face.half(font) * size))
                )
            };
            let family = match mode {
                TextMode::Outline(cache) => return cache.write(out, item, font, &turn),
                TextMode::Embed(fonts) => fonts.register(font, *face, *cut, text)?,
                TextMode::System => {
                    let stack = match (face, cut.italic()) {
                        (Face::Ui, false) => FONT_STACK,
                        (Face::Ui, true) => FONT_STACK_ITALIC,
                        (Face::Mono, _) => MONO_STACK,
                        (Face::Serif, false) => SERIF_STACK,
                        (Face::Serif, true) => SERIF_STACK_ITALIC,
                    };
                    match drawn.and_then(fonts::family) {
                        Some(name) => format!("{name}, {stack}"),
                        None => stack.to_string(),
                    }
                }
            };
            crate::ir::check_text(&family)?;
            // CSS fallback and variable font instances can have different
            // advances. Anchor even standalone ticks to the measured width:
            // otherwise a leading minus may fall outside the viewport.
            let fit = if text.chars().nth(1).is_some() {
                let width =
                    text_length.unwrap_or_else(|| face.width(font, *cut, text, *size));
                format!(" textLength=\"{}\" lengthAdjust=\"spacing\"", length(width))
            } else {
                String::new()
            };
            // A run set heavier or leaning says so. With a face of the
            // caller's the weight and the slant are the file's own — a CJK
            // family's "bold" may be a Medium at 500 — and a plain run of a
            // custom face names it too, so a preview shows the cut the PDF
            // embeds. Without one the stack's own cuts answer: 700 and
            // italic, and a plain run writes neither attribute, which keeps
            // the bytes of every built-in figure as they were.
            let heaviness = match drawn {
                Some(drawn) => {
                    let mut out = String::new();
                    if fonts::weight(drawn) != 400 {
                        out.push_str(&format!(
                            " font-weight=\"{}\"",
                            fonts::weight(drawn)
                        ));
                    }
                    if fonts::is_italic(drawn) {
                        out.push_str(" font-style=\"italic\"");
                    }
                    out
                }
                None => match (cut.bold(), cut.italic()) {
                    (false, false) => String::new(),
                    (bold, italic) => {
                        let mut out = String::new();
                        if bold {
                            out.push_str(" font-weight=\"700\"");
                        }
                        if italic {
                            out.push_str(" font-style=\"italic\"");
                        }
                        out
                    }
                },
            };
            let space =
                if text.starts_with(' ') || text.ends_with(' ') || text.contains("  ") {
                    " white-space=\"pre\""
                } else {
                    ""
                };
            out.push_str(&format!(
                "<text x=\"{}\" y=\"{}\"{turn}{fit}{space} font-family=\"{}\" font-size=\"{}\"{heaviness} fill=\"{}\" text-anchor=\"{}\">{}</text>\n",
                fmt(pos.x),
                fmt(-pos.y),
                escape(&family),
                length(*size),
                color.hex(),
                anchor_name(*anchor),
                escape(text)
            ));
        }
        Item::Math {
            pos,
            rotate,
            anchor,
            latex,
            size,
            color,
            style,
            metrics,
            ..
        } => {
            if *size <= 0.0 {
                return Ok(());
            }
            // Compilation already checked this source. It can fail here only
            // after caller mutation or a later typesetting/serialization error;
            // this String-returning writer has no diagnostic channel.
            let Ok(frag) = math::fragment(latex, *size, *color, *style) else {
                return Ok(());
            };
            let x = match anchor {
                Anchor::West => pos.x,
                Anchor::Center => pos.x - metrics.width * 0.5,
                Anchor::East => pos.x - metrics.width,
            };
            // Flattened, not nested: a formula used to go out as an `<svg>`
            // inside the `<svg>` — a document a browser knows how to enter and
            // a rasteriser or Illustrator may not. The fragment's units are
            // already pixels, so a group at the right corner draws the same
            // thing, and nothing that reads the file needs a second document.
            let [left, top, ..] = frag.view_box;
            let turn = if *rotate == 0.0 {
                String::new()
            } else {
                let c = crate::ir::math_center(*metrics, *pos, *anchor);
                format!("rotate({} {} {}) ", fmt(-*rotate), fmt(c.x), fmt(-c.y))
            };
            out.push_str(&format!(
                "<g transform=\"{turn}translate({} {})\">{}</g>\n",
                fmt(x - left),
                fmt(-pos.y - frag.ascent - top),
                frag.body
            ));
        }
        Item::Point {
            pos,
            dot: true,
            style,
            ..
        } => {
            // `dot` without ink is rejected at compile time, so there is always
            // a colour here; a figure built by hand still may not have one, and
            // then the dot is not drawn rather than drawn in a colour nobody
            // asked for.
            let Some(ink) = style.fill.map(|p| p.at(1.0)).or(style.stroke) else {
                return Ok(());
            };
            out.push_str(&format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"2\" fill=\"{}\"/>\n",
                fmt(pos.x),
                fmt(-pos.y),
                ink.hex()
            ));
        }
        Item::Point { .. } => {}
    }
    Ok(())
}

/// Arrow heads.
///
/// Directions come from [`geom`], so a curve's head follows the end tangent
/// instead of the chord, and the curvature there is what a tip asking for
/// `flex` or `bend` turns or bends by.
///
/// A head is a stack: `>>` is two barbs, the second one behind the first, and
/// `sep` is the room between them. Each tip is placed behind the end's own
/// point, so the start and the end need no special case — the direction
/// already points out of the path at both.
fn arrows(out: &mut String, item: &Item, style: &Style) {
    if matches!(style.arrow, Arrow::No) {
        return;
    }
    let Some(path) = geom::resolve(item) else {
        return;
    };
    let total = geom::length(&path);
    if !style.heads_drawn(total) {
        return;
    }
    let Some(ends) = geom::arrow_ends(&path) else {
        return;
    };
    // The path handed in has already given up its ends to the tips (see the
    // compiler's `shortened`), so the tips themselves have to be put back where
    // the path *used to* end: an open tip's point belongs at the tip end, and
    // the line stops at its back. A path with no length gave up nothing, so its
    // tips sit on the spot itself.
    let (start, end) = if total > 0.0 {
        tips::shortening(&style.heads, style.arrow, style.width)
    } else {
        (0.0, 0.0)
    };
    if matches!(style.arrow, Arrow::End | Arrow::Both) {
        stack(out, &path, ends.end, Arrow::End, end, style);
    }
    if matches!(style.arrow, Arrow::Start | Arrow::Both) {
        stack(out, &path, ends.start, Arrow::Start, start, style);
    }
}

/// One end's tips, from the outermost inwards.
///
/// Where each one sits is [`tips::seats`]'s answer; this writes what it hands
/// over.
fn stack(
    out: &mut String,
    path: &geom::Path,
    end: geom::End,
    which: Arrow,
    cut: f32,
    style: &Style,
) {
    for (tip, seat) in tips::seats(path, end, which, cut, style) {
        tip_at(out, &tip, seat, style);
    }
}

/// Draws one tip at its seat.
///
/// The shape is [`tips::outline`]'s, built in the tip's frame — tip at the
/// origin, line running back along `-x` — and [`tips::placed`] has already put
/// it where the seat says. What is left here is the paint: which colour fills
/// the outline, and which pen draws it.
fn tip_at(out: &mut String, tip: &Tip, seat: tips::Seat, style: &Style) {
    if tip.kind == TipKind::Space {
        return;
    }
    let cmds = tips::placed(tip, seat, style);
    if cmds.is_empty() {
        return;
    }
    let fmt = path_format(
        cmds.iter()
            .flat_map(|cmd| match *cmd {
                tips::Placed::Move(p) | tips::Placed::Line(p) => [Some(p), None, None],
                tips::Placed::Curve(a, b, p) => [Some(a), Some(b), Some(p)],
                tips::Placed::Close => [None; 3],
            })
            .flatten(),
    );
    let put = |d: &mut String, tag: &str, p: P| {
        d.push_str(&format!(" {tag} {} {}", fmt(p.x), fmt(-p.y)));
    };
    let mut d = String::new();
    for cmd in &cmds {
        match cmd {
            tips::Placed::Move(p) => put(&mut d, "M", *p),
            tips::Placed::Line(p) => put(&mut d, "L", *p),
            tips::Placed::Curve(a, b, p) => {
                put(&mut d, "C", *a);
                put(&mut d, "", *b);
                put(&mut d, "", *p);
            }
            tips::Placed::Close => d.push_str(" Z"),
        }
    }
    let d = d.trim_start();
    // A tip's own ink is the stroke's colour. With the stroke taken away it is
    // still ink, so it falls back to the colour a stroke gets by default
    // (`docs/HELIXLANG.md` §2.3): `stroke="none"` takes the line away, not the
    // pen the picture is drawn with. TikZ reads it the same way — `\path` sets
    // a stroke colour whether or not it draws with it.
    let ink = Some(tip.ink.or(style.stroke).unwrap_or_else(palette::text));
    let solid = tips::solid(tip);
    let mut attrs = String::new();
    // What the outline is filled with. Three of the four answers come from the
    // tip; the fourth looks at the shape the tip sits on.
    let coat = if solid {
        match tip.fill {
            TipFill::Colour(c) => Some(c),
            TipFill::Path => match style.fill {
                Some(Paint::Solid(c)) => Some(c),
                // A fade is one colour thinning out, so its colour is the
                // whole answer — the same one `Paint::at` gives.
                Some(Paint::Fade(c)) => Some(c),
                // A pattern has no one colour either; the ink its lines are
                // drawn in is what `Paint::at` answers, and what a tip taking
                // the path's fill gets.
                Some(Paint::Pattern { color, .. }) => Some(color),
                // A gradient is not one colour, so the compiler refuses this
                // pairing before the writer is handed the figure.
                Some(Paint::Shade { .. } | Paint::Radial { .. } | Paint::Ball(_))
                | None => ink,
            },
            TipFill::Ink | TipFill::Open => ink,
        }
    } else {
        None
    };
    match coat {
        Some(c) => attrs.push_str(&format!(" fill=\"{}\"", c.hex())),
        None => attrs.push_str(" fill=\"none\""),
    }
    // A stroke-only shape is drawn by its outline; a filled one is filled, and
    // stroked as well only when `line width=` asked for a pen. An *open* filled
    // tip is the outline and nothing else, so it needs a pen either way — TikZ
    // gives it the path's own width.
    let pen = tips::pen(tip, style);
    if let Some(line) = pen
        && let Some(c) = ink
    {
        attrs.push_str(&format!(
            " stroke=\"{}\" stroke-width=\"{}\"",
            c.hex(),
            length(line)
        ));
        if tip.cap_round {
            attrs.push_str(" stroke-linecap=\"round\"");
        }
        if tip.join_round {
            attrs.push_str(" stroke-linejoin=\"round\"");
        } else {
            // SVG bevels a miter longer than four widths; TikZ keeps it up to
            // ten, and a tip's flanks can make such a spike (the two drawn
            // heads written `sharp`, say). Without this the ink the writer
            // leaves room for at the end of the path would not be the ink
            // drawn there.
            attrs.push_str(&format!(" stroke-miterlimit=\"{}\"", fmt(style.miterlimit)));
        }
    }
    out.push_str(&format!("<path d=\"{d}\"{attrs}/>\n"));
}

/// Writes one element, or two when the stroke is doubled.
///
/// TikZ's `double` is not a second path: the same path is drawn twice, first at
/// full width in the line's own colour, then at the core width in the second
/// colour. The fill goes with the first pass; the second is a stroke and
/// nothing more. The first pass is `2 * width + core` across, which leaves one
/// line width of border on each side of a core of any width — TikZ writes the
/// same sum (`pgfmanual-en-tikz-actions.tex:552`). A core as wide as the line
/// (the default) makes the pile three widths across.
fn put(out: &mut String, tag: &str, geom: &str, style: &Style, defs: &mut String) {
    let Some(core) = style.double else {
        out.push_str(&format!("<{tag} {geom} {}/>\n", paint(style, defs)));
        return;
    };
    let core_w = style.core.unwrap_or(style.width);
    let border = Style {
        width: crate::ir::outer_width(style),
        ..*style
    };
    out.push_str(&format!("<{tag} {geom} {}/>\n", paint(&border, defs)));
    let hollow = Style {
        width: core_w,
        stroke: Some(core),
        fill: None,
        ..*style
    };
    out.push_str(&format!("<{tag} {geom} {}/>\n", paint(&hollow, defs)));
}

/// The `<mask>` and the gradient that fills it, for a fading fitted over the box
/// `b`.
///
/// A mask is the only syntax that reaches a stroke as well as a fill, which is
/// what `path fading` does in TikZ (`tikz.code.tex:2247-2261`): the item is
/// drawn as usual and the mask decides how much of it survives. White keeps
/// ink, black drops it — SVG reads the mask's luminance unless told otherwise.
///
/// A straight ramp is opaque at the far side, gone at the near one, and half
/// faded across the middle of the box. That is what the library's stops come to
/// once PGF has fitted them: the 0bp..100bp fading picture is stretched so that
/// the box lands on 25bp..75bp, its flat quarters fall outside the box, and what
/// is left over the box is a straight line from nothing to everything
/// (`pgfcoretransparency.code.tex:176-206`). `angle` turns the whole ramp about
/// the middle of the box, in the box's own frame rather than in a circle, which
/// is what makes a turned fading run diagonally across a wide box. The circular
/// ones are fitted the same way, which is what puts their 25bp circle on the
/// box's edge.
fn masked(fade: Fading, b: Bounds, id: &str, gid: &str) -> (String, String) {
    // PGF's own floor on a box with no extent, so that a fading over a straight
    // line has a direction to run in (`pgfcoretransparency.code.tex:186-192`).
    let w = (b.max.x - b.min.x).max(0.2);
    let h = (b.max.y - b.min.y).max(0.2);
    let (cx, cy) = ((b.min.x + b.max.x) * 0.5, -(b.min.y + b.max.y) * 0.5);
    let gradient = match fade {
        Fading::Side { side, angle } => {
            // Which way the ink thins out, first in the figure's frame (where
            // the angle is counter-clockwise), then in the writer's, where y
            // points down.
            let (dx, dy) = side.toward();
            let (sin, cos) = angle.to_radians().sin_cos();
            let (ux, uy) = (dx * cos - dy * sin, -(dx * sin + dy * cos));
            // The far end of the ramp and the near one. The gradient is measured
            // in the box's own axes, so a step `u` across the box is
            // `(w·ux, h·uy)` on paper.
            let (hx, hy) = (0.5 * w * ux, 0.5 * h * uy);
            let (x0, y0) = (fmt(cx - hx), fmt(cy - hy));
            let (x1, y1) = (fmt(cx + hx), fmt(cy + hy));
            format!(
                "<linearGradient id=\"{gid}\" gradientUnits=\"userSpaceOnUse\" \
                 x1=\"{x0}\" y1=\"{y0}\" x2=\"{x1}\" y2=\"{y1}\">\
                 <stop offset=\"0\" stop-color=\"#ffffff\"/>\
                 <stop offset=\"1\" stop-color=\"#000000\"/></linearGradient>\n"
            )
        }
        // The circular ones: the fading picture's disc is the box's inscribed
        // ellipse, so the ramp runs out from the middle along both half-axes at
        // once. SVG has no ellipse for a radial gradient, but it has the
        // transform that turns a circle into one.
        Fading::Circle { solid } => {
            radial_ramp(gid, cx, cy, w, h, &[(0.0, true), (solid, true)])
        }
        // The ring: opaque at `solid`, gone at the edge, and gone again on the
        // way in — the library's three inner stops (21.25bp, 23.125bp, 25bp)
        // over its 25bp radius.
        Fading::Ring { solid } => {
            let mid = 0.5 * (solid + 1.0);
            radial_ramp(
                gid,
                cx,
                cy,
                w,
                h,
                &[(0.0, false), (solid, false), (mid, true)],
            )
        }
    };
    // The region is the box with half its larger side added all round, and the
    // rect in it is the same: the ramp is pinned to the box by the gradient's
    // own two ends, so a rect larger than the box paints nothing new — but a
    // stroke's half-width and a tip's barbs reach past the ink box, and the
    // region is what drops everything outside it. The two-pixel floor keeps a
    // flat box (a straight line's) from clipping its own stroke.
    let m = (0.5 * w.max(h)).max(2.0);
    let (rx, ry) = (b.min.x - m, -b.max.y - m);
    let (rw, rh) = (w + 2.0 * m, h + 2.0 * m);
    let mask = format!(
        "<mask id=\"{id}\" maskUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" \
         width=\"{}\" height=\"{}\">\
         <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"url(#{gid})\"/>\
         </mask>\n",
        fmt(rx),
        fmt(ry),
        length(rw),
        length(rh),
        fmt(rx),
        fmt(ry),
        length(rw),
        length(rh)
    );
    (mask, gradient)
}

/// A radial ramp inside a mask: white where the ink stays, black where it goes.
///
/// The stops are fractions of the box's half-width, so the gradient is written
/// in its own unit circle (`r="1"`) and the `gradientTransform` hands that
/// circle the box's two half-axes. A circular fading is therefore an ellipse on
/// a box that is not square, which is what PGF's fit does to it.
fn radial_ramp(
    gid: &str,
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    stops: &[(f32, bool)],
) -> String {
    let mut out = format!(
        "<radialGradient id=\"{gid}\" gradientUnits=\"userSpaceOnUse\" \
         cx=\"0\" cy=\"0\" r=\"1\" gradientTransform=\"translate({} {}) scale({} {})\">",
        fmt(cx),
        fmt(cy),
        length(0.5 * w),
        length(0.5 * h)
    );
    for (at, kept) in stops {
        out.push_str(&format!(
            "<stop offset=\"{}\" stop-color=\"{}\"/>",
            fmt(*at),
            if *kept { "#ffffff" } else { "#000000" }
        ));
    }
    out.push_str("<stop offset=\"1\" stop-color=\"#000000\"/></radialGradient>\n");
    out
}

fn paint(style: &Style, defs: &mut String) -> String {
    let mut attrs = String::new();
    match style.fill {
        Some(Paint::Solid(c)) => attrs.push_str(&format!("fill=\"{}\"", c.hex())),
        Some(Paint::Shade { top, bottom, angle }) => {
            // The gradient's axis inside the shape's own box: SVG's y grows
            // downwards, so zero degrees runs from the upper edge, where `top`
            // goes, to the lower one. The ends reach far enough out to cover the
            // box along that direction, which is why they are not always on its
            // edges: 45 degrees puts them on two opposite corners.
            let (x1, y1, x2, y2) = shade_line(angle);
            let id = format!("shade{}", defs.matches("<linearGradient").count());
            defs.push_str(&format!(
                "<linearGradient id=\"{id}\" x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\">\
                 <stop offset=\"0\" stop-color=\"{}\"/>\
                 <stop offset=\"1\" stop-color=\"{}\"/></linearGradient>\n",
                top.hex(),
                bottom.hex()
            ));
            attrs.push_str(&format!("fill=\"url(#{id})\""));
        }
        // A radial ramp: the middle of the box one colour, its edge the other.
        // `r="0.5"` in the shape's own box puts the outer circle on the edge
        // midpoints, which is where PGF's 25bp stop lands, and a box that is not
        // square stretches the circle into an ellipse the same way.
        Some(Paint::Radial { center, edge }) => {
            let id = format!("radial{}", defs.matches("<radialGradient").count());
            defs.push_str(&format!(
                "<radialGradient id=\"{id}\" cx=\"0.5\" cy=\"0.5\" r=\"0.5\">\
                 <stop offset=\"0\" stop-color=\"{}\"/>\
                 <stop offset=\"1\" stop-color=\"{}\"/></radialGradient>\n",
                center.hex(),
                edge.hex()
            ));
            attrs.push_str(&format!("fill=\"url(#{id})\""));
        }
        // The ball: five stops of one colour, lit from up and to the left. The
        // light sits at (-10bp, 10bp) of a 50bp radius, so it is a fifth of the
        // half-box out from the middle both ways; the stops are the declared
        // radii over that 50bp (`tikz.code.tex:639-645`).
        Some(Paint::Ball(color)) => {
            let id = format!("radial{}", defs.matches("<radialGradient").count());
            let mut stops = String::new();
            for (at, stop) in ball_stops(color) {
                stops.push_str(&format!(
                    "<stop offset=\"{}\" stop-color=\"{}\"/>",
                    fmt(at),
                    stop.hex()
                ));
            }
            defs.push_str(&format!(
                "<radialGradient id=\"{id}\" cx=\"0.5\" cy=\"0.5\" r=\"1\" \
                 fx=\"0.3\" fy=\"0.3\">{stops}</radialGradient>\n"
            ));
            attrs.push_str(&format!("fill=\"url(#{id})\""));
        }
        // A pattern is a paint server too: one `<pattern>` per use, named as it
        // is written, the way the gradients above are.
        Some(Paint::Pattern { tile, color }) => {
            let id = format!("pat{}", defs.matches("<pattern ").count());
            defs.push_str(&pattern_def(&id, tile, color));
            attrs.push_str(&format!("fill=\"url(#{id})\""));
        }
        // A fade is the one radial paint here: solid over the middle of the
        // shape's box, thinned to nothing at its edge. No `gradientUnits`, so
        // the box it is measured in is the element's own, which is what PGF's
        // fading is stretched over as well.
        Some(Paint::Fade(c)) => {
            let id = format!("fade{}", defs.matches("<radialGradient").count());
            let hex = c.hex();
            defs.push_str(&format!(
                "<radialGradient id=\"{id}\" cx=\"0.5\" cy=\"0.5\" r=\"0.5\">\
                 <stop offset=\"0\" stop-color=\"{hex}\"/>\
                 <stop offset=\"{}\" stop-color=\"{hex}\"/>\
                 <stop offset=\"1\" stop-color=\"{hex}\" stop-opacity=\"0\"/>\
                 </radialGradient>\n",
                fmt(FADE_SOLID)
            ));
            attrs.push_str(&format!("fill=\"url(#{id})\""));
        }
        None => attrs.push_str("fill=\"none\""),
    }
    // Only a fill counts boundaries, so only a fill carries the rule. `nonzero`
    // is SVG's default and TikZ's; `evenodd` is TikZ's `even odd rule`.
    if style.fill.is_some() && style.fillrule == FillRule::EvenOdd {
        attrs.push_str(" fill-rule=\"evenodd\"");
    }
    if let Some(c) = style.stroke {
        attrs.push_str(&format!(
            " stroke=\"{}\" stroke-width=\"{}\"",
            c.hex(),
            length(style.width)
        ));
        if let Some(dash) = style.dash {
            // `stroke-dasharray` takes the same alternating list, in the same
            // units, so the numbers go across as they are. An odd count means
            // something different to SVG — it repeats the list twice to make it
            // even — which is why `Dash` refuses one.
            let parts: Vec<String> = dash.parts().iter().map(|p| length(*p)).collect();
            attrs.push_str(&format!(" stroke-dasharray=\"{}\"", parts.join(" ")));
            // `dash phase` says how far into the pattern the path starts, which
            // is what SVG's offset counts from too, so the number is not
            // negated: TikZ's 10pt and SVG's 10 put the same 10-length first
            // dash on the path.
            if style.dashphase != 0.0 {
                attrs.push_str(&format!(
                    " stroke-dashoffset=\"{}\"",
                    fmt(style.dashphase)
                ));
            }
        }
        match style.cap {
            // The cap only closes the two ends. A corner is a join, which is a
            // different question (`line join` in TikZ) and has its own answer
            // below. `butt` is SVG's default, written nowhere for the same
            // reason as the join type; TikZ calls the third one `rect`, SVG
            // `square`, and both mean half a width past the point.
            Cap::Butt => {}
            Cap::Round => attrs.push_str(" stroke-linecap=\"round\""),
            Cap::Rect => attrs.push_str(" stroke-linecap=\"square\""),
        }
        match style.join {
            // The join is SVG's default `miter` too, so the type is written
            // nowhere; the ceiling on the spike is not the same one. SVG stops
            // at four times the width, TikZ at ten (`miter limit`, initially
            // 10), and PGF's own SVG backend writes the ten out for exactly
            // this reason. Without it a five-point stroke on a sharp angle
            // would cut its tip off here and keep it there.
            Join::Miter => {
                attrs.push_str(&format!(
                    " stroke-miterlimit=\"{}\"",
                    fmt(style.miterlimit)
                ));
            }
            Join::Round => attrs.push_str(" stroke-linejoin=\"round\""),
            Join::Bevel => attrs.push_str(" stroke-linejoin=\"bevel\""),
        }
    }
    attrs
}

fn anchor_name(anchor: Anchor) -> &'static str {
    match anchor {
        Anchor::West => "start",
        Anchor::Center => "middle",
        Anchor::East => "end",
    }
}

/// The run's left and right edge, given the point `x` its anchor edge sits on.
pub(crate) fn span(x: f32, w: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + w),
        Anchor::Center => (x - w * 0.5, x + w * 0.5),
        Anchor::East => (x - w, x),
    }
}

pub(crate) fn fmt(v: f32) -> String {
    let s = format!("{v:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

// Keep the usual two decimals for reproducible output across math libraries.
// A positive dimension below half a hundredth would disappear altogether.
fn length(v: f32) -> String {
    if v.abs() <= 0.005 {
        v.to_string()
    } else {
        fmt(v)
    }
}

// Use one precision along the whole path so adjacent segments still join.
fn path_format(points: impl IntoIterator<Item = P>) -> fn(f32) -> String {
    let mut points = points.into_iter();
    let Some(first) = points.next() else {
        return fmt;
    };
    let mut prev = first;
    for p in points {
        if p != prev && (p.x - prev.x).abs() <= 0.01 && (p.y - prev.y).abs() <= 0.01 {
            return |n| n.to_string();
        }
        prev = p;
    }
    fmt
}

/// The two ends of a linear gradient inside the shape's unit box, for a sweep
/// `angle` degrees clockwise from straight down.
///
/// A gradient at an angle has to reach across the whole box along that
/// direction or the first and last colours would stop short of two corners.
/// How far the unit square reaches in a direction is `|sin| + |cos|` of it: one
/// edge width for a sweep along an edge, `√2` corner to corner, and the axis
/// runs through the box's middle so both ends are the same distance out.
fn shade_line(angle: f32) -> (String, String, String, String) {
    let (sin, cos) = angle.to_radians().sin_cos();
    let reach = 0.5 * (sin.abs() + cos.abs());
    let at = |d: f32| fmt(0.5 + d);
    (
        at(-reach * sin),
        at(-reach * cos),
        at(reach * sin),
        at(reach * cos),
    )
}

/// One `<pattern>`: a tile the size PGF gives it, drawn in the pattern's colour.
///
/// The tile is PGF's own — a step, a little picture, its lower left corner on
/// the origin — and a millimetre is six logical pixels here (the figure's sixty
/// to the centimetre), a TeX point the same `60 × 2.54 ÷ 72.27` a line width
/// uses. The numbers below are the ones in `pgflibrarypatterns.code.tex`, with
/// `y` turned over by `down`: SVG's y grows downwards, and the flip is done in
/// the numbers rather than with a `scale=1 -1` group because a `<pattern>`
/// whose tile starts at a negative `y` comes out empty in the browser this
/// project renders with. Starting the tile at `0` instead moves it a whole tile,
/// and a pavement cannot tell one tile from the next.
///
/// PGF declares each tile with a bounding box larger than its step, which is
/// how a dot on the tile's corner and a stroke on its edge come out whole: the
/// tile that owns them lets its ink spill into the neighbours. SVG clips a
/// pattern's content to the tile instead, so the picture is written at the four
/// corners of the tile — one copy per corner, the union over the lattice being
/// the picture PGF draws. A tile whose ink sits clear of its edges needs one
/// copy, and gets one.
fn pattern_def(id: &str, tile: Tile, color: Rgba) -> String {
    let (w, h, body) = match tile {
        // `dots`: a filled circle of half a point on a three-point lattice.
        Tile::Dots => {
            let step = 3.0 * PT;
            let down = |y: f32| step - y;
            let r = 0.5 * PT;
            let mut body = String::new();
            for (x, y) in [(0.0, 0.0), (step, 0.0), (0.0, step), (step, step)] {
                body.push_str(&format!(
                    "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>",
                    fmt(x),
                    fmt(down(y)),
                    fmt(r),
                    color.hex()
                ));
            }
            (step, step, body)
        }
        // `fivepointed stars`: a star of one millimetre's radius on a three
        // millimetre square, its five points at 18°, 162°, 306°, 90° and 234°
        // from the point one millimetre in from the tile's corner.
        Tile::Stars => {
            let step = 3.0 * MM;
            let down = |y: f32| step - y;
            let (c, r) = (MM, MM);
            let mut d = String::new();
            for (i, deg) in [18.0f32, 162.0, 306.0, 90.0, 234.0].into_iter().enumerate()
            {
                let (sin, cos) = deg.to_radians().sin_cos();
                d.push_str(&format!(
                    "{} {} {}",
                    if i == 0 { "M" } else { "L" },
                    fmt(c + r * cos),
                    fmt(down(c + r * sin))
                ));
            }
            d.push_str(" Z");
            (
                step,
                step,
                format!("<path d=\"{d}\" fill=\"{}\"/>", color.hex()),
            )
        }
        // `bricks`: two courses on a four-millimetre square, the joints of the
        // upper one over the middles of the lower one.
        Tile::Bricks => {
            let step = 4.0 * MM;
            let down = |y: f32| step - y;
            let pen = 0.8 * PT;
            let mut d = String::new();
            for (a, b) in [
                ((0.0, MM), (4.0 * MM, MM)),
                ((0.0, 3.0 * MM), (4.0 * MM, 3.0 * MM)),
                ((MM, 0.0), (MM, MM)),
                ((3.0 * MM, MM), (3.0 * MM, 3.0 * MM)),
                ((MM, 3.0 * MM), (MM, 4.0 * MM)),
            ] {
                d.push_str(&format!(
                    "M {} {} L {} {}",
                    fmt(a.0),
                    fmt(down(a.1)),
                    fmt(b.0),
                    fmt(down(b.1))
                ));
            }
            let mut body = String::new();
            for (dx, dy) in [(0.0, 0.0), (step, 0.0), (0.0, step), (step, step)] {
                body.push_str(&format!(
                    "<path transform=\"translate({} {})\" d=\"{d}\" fill=\"none\" \
                     stroke=\"{}\" stroke-width=\"{}\"/>",
                    fmt(dx),
                    fmt(dy),
                    color.hex(),
                    fmt(pen)
                ));
            }
            (step, step, body)
        }
        // `horizontal lines light blue`: the first of the two tiles that bring
        // their own colours — a hundred points wide and four high, filled with
        // two pale blue bands, the lower from 0 to 2.5pt and the upper from 2pt
        // to 4.5pt (`:201-217`). The upper band reaches half a point past the
        // tile, so the copy one tile down is what fills that half point here;
        // both bands span the full width, so no copy is needed sideways.
        Tile::LinesLightBlue => {
            let step = 4.0 * PT;
            let wide = 100.0 * PT;
            let down = |y: f32| step - y;
            // `blue!10` is the tone the tile calls its own (`Tile::backdrop`);
            // the upper band is `blue!15`, one notch deeper, which nothing else
            // needs to know. `color` is the pattern's alpha and nothing more —
            // a tile with its own colours has none to be given.
            let tint = |c: Rgba| Rgba::with_alpha(c.r, c.g, c.b, color.a);
            let lower = tint(tile.backdrop().expect("a tile with its own colors"));
            let upper = tint(Rgba::rgb(0.85, 0.85, 1.0));
            let band = |from: f32, to: f32, c: Rgba| {
                format!(
                    "<rect x=\"0\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
                    fmt(down(to)),
                    fmt(wide),
                    fmt(to - from),
                    c.hex()
                )
            };
            let mut body = String::new();
            for dy in [0.0, step] {
                body.push_str(&format!("<g transform=\"translate(0 {})\">", fmt(dy)));
                body.push_str(&band(0.0, 2.5 * PT, lower));
                body.push_str(&band(2.0 * PT, 4.5 * PT, upper));
                body.push_str("</g>");
            }
            (wide, step, body)
        }
        // `crosshatch dots light steel blue`: light steel blue over the whole
        // eight-point square, then two pairs of dots — a pale one and, half a
        // point lower, a dark one, which is what makes them look pressed in
        // (`:246-262`). The dark tone is the library's `black!50!lightsteelblue`,
        // half of the backdrop. Everything sits inside the tile, so one copy
        // does.
        Tile::DotsLightSteelBlue => {
            let step = 8.0 * PT;
            let down = |y: f32| step - y;
            let steel = Rgba::with_alpha(0.6875, 0.765625, 0.8671875, color.a);
            let dark =
                Rgba::with_alpha(steel.r * 0.5, steel.g * 0.5, steel.b * 0.5, color.a);
            // `dark!10` and `dark!70`: that colour mixed with white.
            let mix = |c: Rgba, k: f32| {
                Rgba::with_alpha(
                    c.r * k + 1.0 - k,
                    c.g * k + 1.0 - k,
                    c.b * k + 1.0 - k,
                    color.a,
                )
            };
            let mut body = format!(
                "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
                fmt(step),
                fmt(step),
                steel.hex()
            );
            // Two pairs of dots: the pale one first, the dark one half a point
            // above it.
            for (x, y) in [(2.0, 1.75), (6.0, 5.75)] {
                for (lift, c) in [(0.0, mix(dark, 0.10)), (0.5, mix(dark, 0.70))] {
                    body.push_str(&format!(
                        "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>",
                        fmt(x * PT),
                        fmt(down((y + lift) * PT)),
                        fmt(PT),
                        c.hex()
                    ));
                }
            }
            (step, step, body)
        }
    };
    format!(
        "<pattern id=\"{id}\" patternUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" \
         width=\"{}\" height=\"{}\">{body}</pattern>\n",
        fmt(w),
        fmt(h)
    )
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
pub(crate) fn ball_stops(color: Rgba) -> [(f32, Rgba); 5] {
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

/// How much of a [`Paint::Fade`]'s box is solid before it starts to thin out.
///
/// `circle with fuzzy edge 15 percent` puts its two stops at 21.25bp and 25bp of
/// a 25bp radius, so the ramp is the last 15% of the way to the edge
/// (`libraries/pgflibraryfadings.code.tex:44-47`). The printed page agrees to
/// within a point: the manual's one shadow, on page 189, is solid to about
/// 0.86 of the box's half-width and gone by 0.96 (`DESIGN.md`, 「影子」).
pub(crate) const FADE_SOLID: f32 = 0.85;

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
#[test]
fn html_reuses_svg_storage_when_the_header_fits() {
    let mut svg = String::with_capacity(4096);
    svg.push_str("<svg>图</svg>\n");
    let storage = svg.as_ptr();
    let page = html("A&B", svg).unwrap();
    assert!(page.contains("<title>A&amp;B</title>"));
    assert!(page.ends_with("</style>\n<svg>图</svg>\n"));
    assert_eq!(page.as_ptr(), storage);
}
