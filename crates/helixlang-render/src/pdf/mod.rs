//! Writing a [`Drawing`] as a PDF file.
//!
//! The IR is in logical pixels with y up; PDF is in points with y up. One
//! point is a seventy-second of an inch and an inch is 2.54 cm, so a pixel —
//! one sixtieth of a centimetre — is `72 / (2.54 * 60)` points. The content
//! stream starts with one `cm` that scales the whole IR onto the page and moves
//! its own box's corner to the page's, so paths, widths and font sizes are
//! written in IR units, not converted one by one.
//!
//! Fonts are subset to the glyphs the page uses: a Type 0 font with
//! `/Identity-H`, a CID font, a descriptor and the file itself. TrueType
//! outlines go in a CIDFontType2 with `/CIDToGIDMap /Identity`; CFF outlines go
//! in a CIDFontType0 whose `/FontFile3` is the bare `CFF ` table. The subsetter
//! renumbers the glyphs from one, so a CID is the new glyph ID either way. A
//! `/ToUnicode` map turns those IDs back into characters, which is what lets a
//! reader select and search text. The monospaced face carries no file: Courier
//! is one of the fourteen fonts every reader has, and its advance is 600/1000,
//! the same as [`Face::Mono`].
//!
//! A font that has no glyph for a character is an error here, not a guess.
//! The SVG writer can let a viewer substitute a face; a PDF carries the face
//! with it, so a missing glyph would be drawn as nothing.

use helixlang_ir::font as fonts;
mod font;
mod paint;
mod path;
mod text;
mod validate;
use crate::font::{Cut, Face};
use crate::geom;
use crate::geom::Seg;
use crate::ir::{Anchor, Drawing, FillRule, Item, P, Rgba, Style};
use font::Fonts;
use pdf_writer::Finish;
use pdf_writer::{Content, Name, Pdf, Rect, Ref, TextStr};
use validate::pdf_values_are_finite;

/// Points per logical pixel: `72 / (2.54 * 60)`.
const PT: f32 = 72.0 / 2.54 / 60.0;

/// Optional fields of the PDF document information dictionary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PdfMetadata<'a> {
    pub title: Option<&'a str>,
    pub author: Option<&'a str>,
    pub subject: Option<&'a str>,
}

/// Writes one picture as a PDF.
///
/// The page is exactly the picture's box, and every item is drawn on it in the
/// order it appears in the IR.
/// Returns an error for non-finite values, nonpositive page dimensions, missing
/// glyphs or unsupported font outlines, among other PDF writing failures.
pub fn to_pdf(figure: Drawing<'_>) -> Result<Vec<u8>, String> {
    to_pdf_with_metadata(figure, PdfMetadata::default())
}

/// Like [`to_pdf`], with only the supplied document information fields.
pub fn to_pdf_with_metadata(
    figure: Drawing<'_>,
    metadata: PdfMetadata<'_>,
) -> Result<Vec<u8>, String> {
    to_pdf_document(&[PdfPage::new(figure)], metadata)
}

/// Tag the entire page as one figure with its alternative description.
pub fn to_pdf_with_alt(
    figure: Drawing<'_>,
    metadata: PdfMetadata<'_>,
    alt: &str,
) -> Result<Vec<u8>, String> {
    let mut page = PdfPage::new(figure);
    page.alt = Some(alt);
    to_pdf_document(&[page], metadata)
}

fn check_alt(alt: Option<&str>) -> Result<(), String> {
    if alt.is_some_and(|s| s.trim().is_empty()) {
        return Err("PDF alternative text must not be empty".into());
    }
    Ok(())
}

/// A borrowed page with an optional whole-figure description.
pub struct PdfPage<'a> {
    pub figure: Drawing<'a>,
    pub alt: Option<&'a str>,
    #[cfg(feature = "png")]
    pub images: &'a [(usize, &'a super::raster::Raster)],
}
impl<'a> PdfPage<'a> {
    /// Start with an untagged vector page.
    pub fn new(figure: Drawing<'a>) -> Self {
        Self {
            figure,
            alt: None,
            #[cfg(feature = "png")]
            images: &[],
        }
    }
}

/// Write figures in order with shared font subsets.
pub fn to_pdf_pages(figures: &[Drawing<'_>]) -> Result<Vec<u8>, String> {
    let pages: Vec<_> = figures.iter().copied().map(PdfPage::new).collect();
    to_pdf_document(&pages, Default::default())
}
/// Write a document with independent frames, raster layers and descriptions.
pub fn to_pdf_document(
    input: &[PdfPage<'_>],
    metadata: PdfMetadata<'_>,
) -> Result<Vec<u8>, String> {
    if input.is_empty() {
        return Err("Expected at least one PDF page".into());
    }
    let mut pdf = Pdf::new();
    let mut refs = Refs::default();
    let catalog = refs.alloc();
    let pages = refs.alloc();

    let mut tables: Vec<Fonts> = Vec::new();
    let mut indices = Vec::new();
    for spec in input {
        check_alt(spec.alt)?;
        let figure = spec.figure;
        #[cfg(feature = "png")]
        if spec.images.iter().any(|(i, _)| *i > figure.items.len()) {
            return Err("Invalid raster index".into());
        }
        if !crate::ir::point_is_finite(figure.bounds.min)
            || !crate::ir::point_is_finite(figure.bounds.max)
            || figure.items.iter().any(|item| !pdf_values_are_finite(item))
        {
            return Err(
                "PDF writer: an item or the bounding box contains a non-finite number"
                    .to_string(),
            );
        }
        let (width, height) = figure.size();
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(
                "PDF writer: figure width and height must be positive".to_string()
            );
        }
        let page = refs.alloc();
        let contents = refs.alloc();
        let index = tables
            .iter()
            .position(|t| fonts::same_faces(&t.figure_font, figure.font))
            .unwrap_or_else(|| {
                tables.push(Fonts::new(figure.font));
                tables.len() - 1
            });
        indices.push((index, page, contents, width * PT, height * PT));
        for item in figure.items {
            tables[index].collect(item)?;
        }
    }
    let mut ids = Vec::new();
    for fonts in &mut tables {
        fonts.write(&mut pdf, &mut refs)?;
    }
    let mut tagged = Vec::new();
    for (number, (spec, (index, page, contents, page_width, page_height))) in
        input.iter().zip(indices).enumerate()
    {
        let figure = spec.figure;
        let alt = spec.alt;
        let fonts = &tables[index];
        let mut resources = Resources {
            fonts: fonts
                .entries
                .iter()
                .map(|entry| (entry.name.clone(), entry.reference))
                .collect(),
            ..Resources::default()
        };
        let mut content = Content::new();
        if alt.is_some() {
            content
                .begin_marked_content_with_properties(Name(b"Figure"))
                .properties()
                .pair(Name(b"MCID"), 0);
        }
        let content_matrix = [
            PT,
            0.0,
            0.0,
            PT,
            -figure.bounds.min.x * PT,
            -figure.bounds.min.y * PT,
        ];
        content.save_state();
        content.transform(content_matrix);
        let mut ctx = Ctx {
            content: &mut content,
            page: Rect::new(
                figure.bounds.min.x,
                figure.bounds.min.y,
                figure.bounds.max.x,
                figure.bounds.max.y,
            ),
            pdf: &mut pdf,
            refs: &mut refs,
            fonts,
            resources: &mut resources,
            mask: None,
            matrix: content_matrix,
            current: Some(GState {
                fill: 1.0,
                stroke: 1.0,
                mask: None,
            }),
        };
        // The last position accepts images after all vector items.
        for index in 0..=figure.items.len() {
            #[cfg(feature = "png")]
            insert_images(spec.images, index, &mut ctx)?;
            if let Some(item) = figure.items.get(index) {
                ctx.item(item, Default::default())?;
            }
        }
        content.restore_state();
        if alt.is_some() {
            content.end_marked_content();
        }
        let stream = content.finish();
        pdf.stream(contents, &stream).finish();

        let mut page_dict = pdf.page(page);
        page_dict.media_box(Rect::new(0.0, 0.0, page_width, page_height));
        page_dict.parent(pages);
        page_dict.contents(contents);
        {
            write_resources(page_dict.resources(), &resources);
        }
        if let Some(description) = alt {
            page_dict.struct_parents(number as i32);
            tagged.push((number as i32, page, refs.alloc(), description));
        }
        page_dict.finish();

        ids.push(page);
    }

    pdf.pages(pages)
        .kids(ids.iter().copied())
        .count(ids.len() as i32);
    let mut catalog_dict = pdf.catalog(catalog);
    catalog_dict.pages(pages);
    if !tagged.is_empty() {
        let root = refs.alloc();

        catalog_dict.mark_info().marked(true);
        catalog_dict.pair(Name(b"StructTreeRoot"), root);
        catalog_dict.finish();
        let mut tree = pdf.indirect(root).dict();
        tree.pair(Name(b"Type"), Name(b"StructTreeRoot"));
        let document = refs.alloc();
        tree.pair(Name(b"K"), document);
        {
            let mut parent = tree.insert(Name(b"ParentTree")).dict();
            let mut nums = parent.insert(Name(b"Nums")).array();
            for &(number, _, element, _) in &tagged {
                nums.item(number);
                nums.push().array().item(element);
            }
        }
        tree.finish();
        let mut doc = pdf.indirect(document).dict();
        doc.pair(Name(b"Type"), Name(b"StructElem"))
            .pair(Name(b"S"), Name(b"Document"))
            .pair(Name(b"P"), root);
        {
            let mut kids = doc.insert(Name(b"K")).array();
            for &(_, _, element, _) in &tagged {
                kids.item(element);
            }
        }
        doc.finish();
        for (_, page, element, alt) in tagged {
            pdf.indirect(element)
                .dict()
                .pair(Name(b"Type"), Name(b"StructElem"))
                .pair(Name(b"S"), Name(b"Figure"))
                .pair(Name(b"P"), document)
                .pair(Name(b"Pg"), page)
                .pair(Name(b"K"), 0)
                .pair(Name(b"Alt"), TextStr(alt));
        }
    } else {
        catalog_dict.finish();
    }
    if metadata != PdfMetadata::default() {
        let mut info = pdf.document_info(refs.alloc());
        if let Some(title) = metadata.title {
            info.title(TextStr(title));
        }
        if let Some(author) = metadata.author {
            info.author(TextStr(author));
        }
        if let Some(subject) = metadata.subject {
            info.subject(TextStr(subject));
        }
    }
    Ok(pdf.finish())
}

#[derive(Default)]
struct Refs {
    next: i32,
}

impl Refs {
    fn alloc(&mut self) -> Ref {
        let reference = Ref::new(self.next + 1);
        self.next += 1;
        reference
    }
}

#[derive(Default)]
struct Resources {
    fonts: Vec<(String, Ref)>,
    shadings: Vec<(String, Ref)>,
    states: Vec<(String, Ref)>,
    patterns: Vec<(String, Ref)>,
    xobjects: Vec<(String, Ref)>,
}

/// One run of text, with the fields the operator writer needs.
struct TextRun<'a> {
    pos: P,
    anchor: Anchor,
    text: &'a str,
    size: f32,
    colour: Rgba,
    face: Face,
    cut: Cut,
    rotate: f32,
    text_length: Option<f32>,
}

/// One alpha state already written into the content stream.
#[derive(Clone, Copy, PartialEq)]
struct GState {
    fill: f32,
    stroke: f32,
    mask: Option<Ref>,
}

/// Drawing boundaries alongside the flattened geometry used for metrics.
struct PaintPath<'a> {
    geometry: &'a geom::Path,
    subpaths: Option<&'a [crate::ir::Subpath]>,
}

/// What one painted item needs to know while its operators are written.
struct Ctx<'a> {
    content: &'a mut Content,
    page: Rect,
    pdf: &'a mut Pdf,
    refs: &'a mut Refs,
    fonts: &'a Fonts,
    resources: &'a mut Resources,
    /// The soft mask the item being drawn wears, if any.
    mask: Option<Ref>,
    /// The `cm` that maps IR onto the page; a tiling pattern maps its own space
    /// the same way.
    matrix: [f32; 6],
    /// The alpha state the content stream is in; `None` after a `Q`, where the
    /// writer has to write the state again before it can trust it.
    current: Option<GState>,
}

impl Ctx<'_> {
    fn item(&mut self, item: &Item, clip: super::ClipBounds) -> Result<(), String> {
        match item {
            Item::Markers(batch) => {
                #[cfg(feature = "png")]
                if let Some(scale) = batch.raster_scale() {
                    if let Some(image) = super::raster::paint_scatter(
                        batch,
                        &self.fonts.figure_font,
                        clip,
                        scale,
                    )? {
                        insert_image(&image, self)?;
                    }
                    return Ok(());
                }
                for path in clip.paths(batch, &self.fonts.figure_font) {
                    self.item(&path, clip)?;
                }
                Ok(())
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
            } => self.text(TextRun {
                pos: *pos,
                anchor: *anchor,
                text,
                size: *size,
                colour: *color,
                face: *face,
                cut: *cut,
                rotate: *rotate,
                text_length: *text_length,
            }),
            Item::Math {
                pos,
                anchor,
                size,
                parts,
                metrics,
                rotate,
                ..
            } => {
                if *rotate == 0.0 {
                    return self.math(*pos, *anchor, *size, *metrics, parts);
                }
                let c = crate::ir::math_center(*metrics, *pos, *anchor);
                let (sin, cos) = rotate.to_radians().sin_cos();
                let (tx, ty) = self.xy(P::new(
                    c.x - cos * c.x + sin * c.y,
                    c.y - sin * c.x - cos * c.y,
                ))?;
                self.content.save_state();
                self.content.transform([cos, sin, -sin, cos, tx, ty]);
                self.math(*pos, *anchor, *size, *metrics, parts)?;
                self.content.restore_state();
                Ok(())
            }
            Item::Opacity { opacity, items, .. } => {
                let mut content = Content::new();
                let mut resources = Resources {
                    fonts: self.resources.fonts.clone(),
                    ..Default::default()
                };
                let mut child = Ctx {
                    content: &mut content,
                    page: self.page,
                    pdf: self.pdf,
                    refs: self.refs,
                    fonts: self.fonts,
                    resources: &mut resources,
                    mask: None,
                    matrix: [1., 0., 0., 1., 0., 0.],
                    current: None,
                };
                for i in items {
                    child.item(i, clip)?;
                }
                let id = self.refs.alloc();
                let data = content.finish();
                let mut form = self.pdf.form_xobject(id, &data);
                form.bbox(self.page);
                write_resources(form.resources(), &resources);
                {
                    let mut group = form.group();
                    group.transparency().isolated(true);
                    group.color_space().device_rgb();
                }
                form.finish();
                let name = format!("Group{}", self.resources.xobjects.len());
                self.content.save_state();
                self.alpha(*opacity, *opacity)?;
                self.content.x_object(Name(name.as_bytes()));
                self.content.restore_state();
                self.current = None;
                self.resources.xobjects.push((name, id));
                Ok(())
            }
            Item::Clip { region, items } => {
                self.content.save_state();
                let Some(path) = geom::resolve(region) else {
                    return Err("PDF writer: clip region must be a path".to_string());
                };
                let path = PaintPath {
                    geometry: &path,
                    subpaths: match region.as_ref() {
                        Item::Path { subpaths, .. } if subpaths.len() > 1 => {
                            Some(subpaths)
                        }
                        _ => None,
                    },
                };
                self.emit_paint_path(&path)?;
                match style_of(region).map(|style| style.fillrule) {
                    Some(FillRule::EvenOdd) => self.content.clip_even_odd(),
                    _ => self.content.clip_nonzero(),
                };
                self.content.end_path();
                let clip = clip.within(item, &self.fonts.figure_font, 0.);
                for item in items {
                    self.item(item, clip)?;
                }
                self.content.restore_state();
                self.current = None;
                Ok(())
            }
            Item::Point {
                pos,
                dot: true,
                style,
                ..
            } => {
                let Some(ink) = style
                    .fill
                    .as_ref()
                    .map(|paint| paint.at(1.0))
                    .or(style.stroke)
                else {
                    return Ok(());
                };
                let path = geom::Path {
                    segs: geom::arc_cubics(*pos, 2.0, 0.0, 360.0)
                        .into_iter()
                        .map(|(p0, c1, c2, p3)| Seg::Cubic { p0, c1, c2, p3 })
                        .collect(),
                    closed: true,
                };
                self.alpha(ink.a, 1.0)?;
                self.fill_colour(ink)?;
                self.emit(&path)?;
                self.content.fill_nonzero();
                Ok(())
            }
            Item::Point { .. } => Ok(()),
            _ => {
                let Some(path) = geom::resolve(item) else {
                    return Ok(());
                };
                let Some(style) = style_of(item) else {
                    return Ok(());
                };
                self.shape(item, &path, style)
            }
        }
    }
}
/// A box for a shading's form. A flat path has no height to give a shading, so
/// the box is given a hair of its own to stand in.
fn rect_of(min: P, max: P) -> Rect {
    let (mut x0, mut y0, mut x1, mut y1) = (min.x, min.y, max.x, max.y);
    if x1 - x0 < 0.01 {
        x0 -= 0.005;
        x1 += 0.005;
    }
    if y1 - y0 < 0.01 {
        y0 -= 0.005;
        y1 += 0.005;
    }
    Rect::new(x0, y0, x1, y1)
}

fn components(colour: Rgba) -> Result<(f32, f32, f32), String> {
    if !colour.r.is_finite() || !colour.g.is_finite() || !colour.b.is_finite() {
        return Err("PDF writer: color is not finite".to_string());
    }
    Ok((
        colour.r.clamp(0.0, 1.0),
        colour.g.clamp(0.0, 1.0),
        colour.b.clamp(0.0, 1.0),
    ))
}

fn style_of(item: &Item) -> Option<&Style> {
    match item {
        Item::Line { style, .. }
        | Item::Curve { style, .. }
        | Item::Arc { style, .. }
        | Item::Wedge { style, .. }
        | Item::Rect { style, .. }
        | Item::Path { style, .. }
        | Item::Circle { style, .. }
        | Item::Ellipse { style, .. } => Some(style),
        Item::Point { style, .. } => Some(style),
        _ => None,
    }
}

/// Keep the original stream unless compression also pays for its filter entry.
#[cfg(feature = "png")]
fn compressed_image(data: &[u8]) -> Result<Option<Vec<u8>>, String> {
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;
    const FILTER: usize = b"  /Filter /FlateDecode\n".len();
    if data.len() <= FILTER {
        return Ok(None);
    }
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
    let bytes = encoder
        .write_all(data)
        .and_then(|_| encoder.finish())
        .map_err(|e| format!("PDF writer: image compression failed: {e}"))?;
    Ok((bytes.len() + FILTER < data.len()).then_some(bytes))
}

/// Insert images before the given item indices, or at the end of the page.
#[cfg(feature = "png")]
pub fn to_pdf_with_rasters(
    fig: Drawing<'_>,
    images: &[(usize, &super::raster::Raster)],
) -> Result<Vec<u8>, String> {
    to_pdf_with_rasters_and_metadata(fig, images, Default::default(), None)
}

/// Insert raster layers and optionally tag the whole figure with alternative text.
#[cfg(feature = "png")]
pub fn to_pdf_with_rasters_and_metadata(
    fig: Drawing<'_>,
    images: &[(usize, &super::raster::Raster)],
    metadata: PdfMetadata<'_>,
    alt: Option<&str>,
) -> Result<Vec<u8>, String> {
    to_pdf_document(
        &[PdfPage {
            figure: fig,
            alt,
            images,
        }],
        metadata,
    )
}
#[cfg(feature = "png")]
fn insert_images(
    images: &[(usize, &super::raster::Raster)],
    index: usize,
    ctx: &mut Ctx,
) -> Result<(), String> {
    for (_, r) in images.iter().filter(|(i, _)| *i == index) {
        insert_image(r, ctx)?;
    }
    Ok(())
}
#[cfg(feature = "png")]
fn insert_image(r: &super::raster::Raster, ctx: &mut Ctx) -> Result<(), String> {
    let mut rgb = Vec::with_capacity(r.pixels.pixels().len() * 3);
    let mut alpha = Vec::with_capacity(r.pixels.pixels().len());
    for p in r.pixels.pixels() {
        let c = p.demultiply();
        rgb.extend([c.red(), c.green(), c.blue()]);
        alpha.push(c.alpha());
    }
    let id = ctx.refs.alloc();
    let name = format!("Im{}", ctx.resources.xobjects.len());
    let mask = alpha.iter().any(|&a| a != 255).then(|| ctx.refs.alloc());
    let w = r.pixels.width() as i32;
    let h = r.pixels.height() as i32;
    if let Some(m) = mask {
        let encoded = compressed_image(&alpha)?;
        let mut image = ctx
            .pdf
            .image_xobject(m, encoded.as_deref().unwrap_or(&alpha));
        if encoded.is_some() {
            image.filter(pdf_writer::Filter::FlateDecode);
        }
        image
            .width(w)
            .height(h)
            .bits_per_component(8)
            .interpolate(r.smooth);
        image.color_space().device_gray();
    }
    let encoded = compressed_image(&rgb)?;
    let mut image = ctx
        .pdf
        .image_xobject(id, encoded.as_deref().unwrap_or(&rgb));
    if encoded.is_some() {
        image.filter(pdf_writer::Filter::FlateDecode);
    }
    image
        .width(w)
        .height(h)
        .bits_per_component(8)
        .interpolate(r.smooth);
    image.color_space().device_rgb();
    if let Some(m) = mask {
        image.s_mask(m);
    }
    image.finish();
    let b = r.bounds;
    let (w, h) = b.size();
    ctx.content.save_state();
    ctx.alpha(1., 1.)?;
    if let Some(clip) = r.clip {
        let (cw, ch) = clip.size();
        ctx.content
            .rect(clip.min.x, clip.min.y, cw, ch)
            .clip_nonzero()
            .end_path();
    }
    ctx.content.transform(r.matrix);
    ctx.content.transform([w, 0., 0., h, b.min.x, b.min.y]);
    ctx.content.x_object(Name(name.as_bytes()));
    ctx.content.restore_state();
    ctx.current = None;
    ctx.resources.xobjects.push((name, id));
    Ok(())
}

fn write_resources(
    mut page_resources: pdf_writer::writers::Resources<'_>,
    resources: &Resources,
) {
    {
        let mut names = page_resources.fonts();
        for (name, reference) in &resources.fonts {
            names.pair(Name(name.as_bytes()), *reference);
        }
    }
    if !resources.shadings.is_empty() {
        let mut names = page_resources.shadings();
        for (name, reference) in &resources.shadings {
            names.pair(Name(name.as_bytes()), *reference);
        }
    }
    if !resources.states.is_empty() {
        let mut names = page_resources.ext_g_states();
        for (name, reference) in &resources.states {
            names.pair(Name(name.as_bytes()), *reference);
        }
    }
    if !resources.patterns.is_empty() {
        let mut names = page_resources.patterns();
        for (name, reference) in &resources.patterns {
            names.pair(Name(name.as_bytes()), *reference);
        }
    }
    if !resources.xobjects.is_empty() {
        let mut names = page_resources.x_objects();
        for (name, reference) in &resources.xobjects {
            names.pair(Name(name.as_bytes()), *reference);
        }
    }
}
