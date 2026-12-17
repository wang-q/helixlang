//! Writing a [`Figure`] as a PDF file.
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

use std::collections::BTreeMap;

use pdf_writer::types::{
    CidFontType, ColorSpaceOperand, FontFlags, FunctionShadingType, LineCapStyle,
    LineJoinStyle, MaskType, PaintType, SystemInfo, TilingType, UnicodeCmap,
};
use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str, TextStr};
use subsetter::GlyphRemapper;

use crate::font::{Cut, Face, Font};
use crate::geom::{self, Seg};
use crate::ir::{
    Anchor, Arrow, Bounds as ItemBounds, Fading, Figure, FillRule, Item, MathPart, P,
    Paint, PathCmd, Rgba, Style, Tile, Tip, TipFill,
};
use crate::tips::{self, Placed};
use crate::units::{MM, PT as TEX_PT};
use crate::{math, palette};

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
pub fn to_pdf(figure: &Figure) -> Result<Vec<u8>, String> {
    to_pdf_with_metadata(figure, PdfMetadata::default())
}

/// Like [`to_pdf`], with only the supplied document information fields.
pub fn to_pdf_with_metadata(
    figure: &Figure,
    metadata: PdfMetadata<'_>,
) -> Result<Vec<u8>, String> {
    write_pdf(figure, metadata, None)
}

/// Tag the entire page as one figure with its alternative description.
pub fn to_pdf_with_alt(
    figure: &Figure,
    metadata: PdfMetadata<'_>,
    alt: &str,
) -> Result<Vec<u8>, String> {
    if alt.trim().is_empty() {
        return Err("PDF alternative text must not be empty".into());
    }
    write_pdf(figure, metadata, Some(alt))
}

fn write_pdf(
    figure: &Figure,
    metadata: PdfMetadata<'_>,
    alt: Option<&str>,
) -> Result<Vec<u8>, String> {
    if !figure.bounds.min.is_finite()
        || !figure.bounds.max.is_finite()
        || figure.items.iter().any(|item| !pdf_values_are_finite(item))
    {
        return Err(
            "PDF writer: an item or the bounding box contains a non-finite number"
                .to_string(),
        );
    }
    let (width, height) = figure.size();
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return Err("PDF writer: figure width and height must be positive".to_string());
    }
    let page_width = width * PT;
    let page_height = height * PT;

    let mut pdf = Pdf::new();
    let mut refs = Refs::default();
    let catalog = refs.alloc();
    let pages = refs.alloc();
    let page = refs.alloc();
    let contents = refs.alloc();

    let mut fonts = Fonts::new(&figure.font);
    for item in &figure.items {
        fonts.collect(item)?;
    }
    fonts.write(&mut pdf, &mut refs)?;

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
        pdf: &mut pdf,
        refs: &mut refs,
        fonts: &fonts,
        resources: &mut resources,
        mask: None,
        matrix: content_matrix,
        current: Some(GState {
            fill: 1.0,
            stroke: 1.0,
            mask: None,
        }),
    };
    for item in &figure.items {
        ctx.item(item)?;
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
        let mut page_resources = page_dict.resources();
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
    if alt.is_some() {
        page_dict.struct_parents(0);
    }
    page_dict.finish();

    pdf.pages(pages).kids([page]).count(1);
    let mut catalog_dict = pdf.catalog(catalog);
    catalog_dict.pages(pages);
    if let Some(alt) = alt {
        let root = refs.alloc();
        let element = refs.alloc();
        catalog_dict.mark_info().marked(true);
        catalog_dict.pair(Name(b"StructTreeRoot"), root);
        catalog_dict.finish();
        let mut tree = pdf.indirect(root).dict();
        tree.pair(Name(b"Type"), Name(b"StructTreeRoot"))
            .pair(Name(b"K"), element);
        {
            let mut parent = tree.insert(Name(b"ParentTree")).dict();
            let mut nums = parent.insert(Name(b"Nums")).array();
            nums.item(0);
            nums.push().array().item(element);
        }
        tree.finish();
        pdf.indirect(element)
            .dict()
            .pair(Name(b"Type"), Name(b"StructElem"))
            .pair(Name(b"S"), Name(b"Figure"))
            .pair(Name(b"P"), root)
            .pair(Name(b"Pg"), page)
            .pair(Name(b"K"), 0)
            .pair(Name(b"Alt"), TextStr(alt));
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

/// One face's entry in the font table.
struct Entry {
    name: String,
    reference: Ref,
    font: Font,
    /// The base-14 name when this face is not embedded (mono only).
    courier: Option<&'static str>,
    /// Glyph ID to the character it stands for, in ID order.
    chars: BTreeMap<u16, char>,
    /// All source characters, including aliases sharing a glyph.
    glyphs: BTreeMap<char, u16>,
    /// Character to its CID in the subset font, filled in `write`.
    cids: BTreeMap<char, u16>,
    /// The word an error names this face by.
    label: String,
}

struct Fonts {
    entries: Vec<Entry>,
    keys: BTreeMap<String, usize>,
    /// The face `Ui` and `Cut::Plain` are set in, and the one a run's half
    /// height is measured in whatever its cut.
    figure_font: Font,
    /// Parsed math faces, by the name the math engine gave them.
    math_faces: BTreeMap<String, Font>,
}

impl Fonts {
    fn new(figure_font: &Font) -> Self {
        Self {
            entries: Vec::new(),
            keys: BTreeMap::new(),
            figure_font: figure_font.clone(),
            math_faces: BTreeMap::new(),
        }
    }

    fn collect(&mut self, item: &Item) -> Result<(), String> {
        if matches!(item, Item::Text { size, .. } | Item::Math { size, .. } if !size.is_finite())
        {
            return Err("PDF writer: font size must be finite".to_string());
        }
        if matches!(item, Item::Text { size, .. } | Item::Math { size, .. } if *size <= 0.0)
        {
            return Ok(());
        }
        match item {
            Item::Text {
                text, face, cut, ..
            } => {
                if text.is_empty() {
                    return Ok(());
                }
                self.use_text(*face, *cut, text)?;
            }
            Item::Math { parts, .. } => {
                for part in parts {
                    if let MathPart::Glyph { face, ch, size, .. } = part
                        && *size > 0.0
                    {
                        self.use_math(face, *ch)?;
                    }
                }
            }
            Item::Clip { region, items } => {
                self.collect(region)?;
                for item in items {
                    self.collect(item)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn use_text(&mut self, face: Face, cut: Cut, text: &str) -> Result<(), String> {
        let key = format!("{face:?}/{cut:?}");
        let font = face
            .file(&self.figure_font, cut)
            .unwrap_or(&self.figure_font)
            .clone();
        let label = match (face, cut) {
            (Face::Ui, _) => format!("sans-serif {} face", cut_word(cut)),
            (Face::Serif, _) => format!("serif {} face", cut_word(cut)),
            (Face::Mono, _) => "monospace font".to_string(),
        };
        let courier = match (face, cut) {
            (Face::Mono, Cut::Plain) => Some("Courier"),
            (Face::Mono, Cut::Bold) => Some("Courier-Bold"),
            (Face::Mono, Cut::Italic) => Some("Courier-Oblique"),
            (Face::Mono, Cut::BoldItalic) => Some("Courier-BoldOblique"),
            _ => None,
        };
        let index = if let Some(index) = self.keys.get(&key) {
            *index
        } else {
            let index = self.entries.len();
            self.entries.push(Entry {
                name: String::new(),
                // Replaced by the real reference in `write`, once every face
                // has been collected and the object numbers are known.
                reference: Ref::new(1),
                font,
                courier,
                chars: BTreeMap::new(),
                glyphs: BTreeMap::new(),
                cids: BTreeMap::new(),
                label: label.clone(),
            });
            self.keys.insert(key, index);
            index
        };
        let entry = &mut self.entries[index];
        for ch in text.chars() {
            if entry.courier.is_some() {
                if !ch.is_ascii() {
                    return Err(format!(
                        "PDF writer: the {} supports ASCII only; `{ch}` is not ASCII",
                        entry.label
                    ));
                }
                entry.chars.insert(ch as u16, ch);
            } else {
                let gid = entry
                    .font
                    .face()
                    .and_then(|face| face.glyph_index(ch))
                    .map(|gid| gid.0)
                    .ok_or_else(|| {
                        format!(
                            "PDF writer: the {} has no glyph for `{ch}` (U+{:04X})",
                            entry.label, ch as u32
                        )
                    })?;
                entry.chars.insert(gid, ch);
                entry.glyphs.insert(ch, gid);
            }
        }
        Ok(())
    }

    fn use_math(&mut self, face_name: &str, ch: char) -> Result<(), String> {
        let key = format!("math/{face_name}");
        let index = if let Some(index) = self.keys.get(&key) {
            *index
        } else {
            let bytes = math::font_bytes(face_name).ok_or_else(|| {
                format!("PDF writer: math font `{face_name}` not found")
            })?;
            let font = Font::from_bytes(&bytes).map_err(|error| {
                format!("PDF writer: cannot read math font `{face_name}`: {error}")
            })?;
            self.math_faces.insert(face_name.to_string(), font.clone());
            let index = self.entries.len();
            self.entries.push(Entry {
                name: String::new(),
                // Replaced by the real reference in `write`, once every face
                // has been collected and the object numbers are known.
                reference: Ref::new(1),
                font,
                courier: None,
                chars: BTreeMap::new(),
                glyphs: BTreeMap::new(),
                cids: BTreeMap::new(),
                label: format!("math font `{face_name}`"),
            });
            self.keys.insert(key, index);
            index
        };
        let entry = &mut self.entries[index];
        let gid = entry
            .font
            .face()
            .and_then(|face| face.glyph_index(ch))
            .map(|gid| gid.0)
            .ok_or_else(|| {
                format!(
                    "PDF writer: the {} has no glyph for `{ch}` (U+{:04X})",
                    entry.label, ch as u32
                )
            })?;
        entry.chars.insert(gid, ch);
        entry.glyphs.insert(ch, gid);
        Ok(())
    }

    fn index_of(&self, face: Face, cut: Cut) -> Option<usize> {
        self.keys.get(&format!("{face:?}/{cut:?}")).copied()
    }

    fn math_index(&self, face_name: &str) -> Option<usize> {
        self.keys.get(&format!("math/{face_name}")).copied()
    }

    fn write(&mut self, pdf: &mut Pdf, refs: &mut Refs) -> Result<(), String> {
        for index in 0..self.entries.len() {
            self.entries[index].name = format!("F{}", index + 1);
            self.entries[index].reference = refs.alloc();
        }
        for index in 0..self.entries.len() {
            let reference = self.entries[index].reference;
            if let Some(base) = self.entries[index].courier {
                pdf.type1_font(reference)
                    .base_font(Name(base.as_bytes()))
                    .encoding_predefined(Name(b"WinAnsiEncoding"))
                    .finish();
                continue;
            }

            let file = refs.alloc();
            let descriptor = refs.alloc();
            let cid = refs.alloc();
            let unicode = refs.alloc();

            let face = self.entries[index].font.face().ok_or_else(|| {
                "PDF writer: cannot read the embedded font".to_string()
            })?;
            let cff = face.tables().cff.is_some();
            if !cff && face.tables().glyf.is_none() {
                return Err(format!(
                    "PDF writer: {} has neither TrueType nor CFF outlines",
                    self.entries[index].label
                ));
            }
            let glyphs: Vec<u16> = self.entries[index].chars.keys().copied().collect();
            let remapper = GlyphRemapper::new_from_glyphs_sorted(&glyphs);
            let bytes =
                subsetter::subset(self.entries[index].font.bytes(), 0, &remapper)
                    .map_err(|error| {
                        format!(
                            "PDF writer: failed to subset {}: {error}",
                            self.entries[index].label
                        )
                    })?;
            if cff {
                let table = cff_table(&bytes).ok_or_else(|| {
                    format!(
                        "PDF writer: {} has no CFF table after subsetting",
                        self.entries[index].label
                    )
                })?;
                let mut stream = pdf.stream(file, table);
                stream.pair(Name(b"Subtype"), Name(b"CIDFontType0C"));
                stream.finish();
            } else {
                let length = bytes.len() as i32;
                let mut stream = pdf.stream(file, &bytes);
                stream.pair(Name(b"Length1"), length);
                stream.finish();
            }

            let upm = f32::from(face.units_per_em());
            let scale = 1000.0 / upm;
            let bbox = face.global_bounding_box();
            let name = Name(b"HelixFont");
            let mut descriptor_dict = pdf.font_descriptor(descriptor);
            descriptor_dict
                .name(name)
                .flags(FontFlags::NON_SYMBOLIC)
                .bbox(Rect::new(
                    f32::from(bbox.x_min) * scale,
                    f32::from(bbox.y_min) * scale,
                    f32::from(bbox.x_max) * scale,
                    f32::from(bbox.y_max) * scale,
                ))
                .italic_angle(face.italic_angle())
                .ascent(self.entries[index].font.ascent() * 1000.0)
                .descent(-self.entries[index].font.descent() * 1000.0);
            if cff {
                descriptor_dict.font_file3(file);
            } else {
                descriptor_dict.font_file2(file);
            }
            if let Some(height) = face.capital_height() {
                descriptor_dict.cap_height(f32::from(height) * scale);
            }
            descriptor_dict.finish();

            let mut cids = BTreeMap::new();
            let mut cid_dict = pdf.cid_font(cid);
            cid_dict
                .subtype(if cff {
                    CidFontType::Type0
                } else {
                    CidFontType::Type2
                })
                .base_font(name)
                .system_info(SystemInfo {
                    registry: Str(b"Adobe"),
                    ordering: Str(b"Identity"),
                    supplement: 0,
                })
                .font_descriptor(descriptor)
                .default_width(1000.0);
            if !cff {
                cid_dict.cid_to_gid_map_predefined(Name(b"Identity"));
            }
            {
                let mut widths = cid_dict.widths();
                for (gid, ch) in &self.entries[index].chars {
                    let new = remapper.get(*gid).ok_or_else(|| {
                        format!(
                            "PDF writer: {} lost a glyph during subsetting",
                            self.entries[index].label
                        )
                    })?;
                    let advance =
                        (self.entries[index].font.advance(*ch) * 1000.0).round();
                    widths.consecutive(new, [advance]);
                }
            }
            cid_dict.finish();
            for (ch, gid) in &self.entries[index].glyphs {
                let new = remapper.get(*gid).ok_or_else(|| {
                    format!(
                        "PDF writer: {} lost a glyph during subsetting",
                        self.entries[index].label
                    )
                })?;
                cids.insert(*ch, new);
            }

            let mut cmap = UnicodeCmap::new(
                Name(b"Helix-UTF16"),
                SystemInfo {
                    registry: Str(b"Adobe"),
                    ordering: Str(b"UCS"),
                    supplement: 0,
                },
            );
            for (gid, ch) in &self.entries[index].chars {
                let new = remapper.get(*gid).ok_or_else(|| {
                    format!(
                        "PDF writer: {} lost a glyph during subsetting",
                        self.entries[index].label
                    )
                })?;
                cmap.pair(new, *ch);
            }
            let cmap_bytes = cmap.finish();
            pdf.stream(unicode, &cmap_bytes).finish();

            self.entries[index].cids = cids;

            pdf.type0_font(reference)
                .base_font(name)
                .encoding_predefined(Name(b"Identity-H"))
                .descendant_font(cid)
                .to_unicode(unicode)
                .finish();
        }
        Ok(())
    }
}

fn cut_word(cut: Cut) -> &'static str {
    match cut {
        Cut::Plain => "plain",
        Cut::Bold => "bold",
        Cut::Italic => "italic",
        Cut::BoldItalic => "bold-italic",
    }
}

/// The `CFF ` table inside an OpenType font.
///
/// The subsetter answers in a container, an OpenType font whose outlines are
/// in `CFF `; a CID font's `/FontFile3` wants the table alone.
fn cff_table(sfnt: &[u8]) -> Option<&[u8]> {
    let count = u16::from_be_bytes([*sfnt.get(4)?, *sfnt.get(5)?]) as usize;
    for index in 0..count {
        let record = 12 + index * 16;
        if sfnt.get(record..record + 4)? != b"CFF " {
            continue;
        }
        let offset: [u8; 4] = sfnt.get(record + 8..record + 12)?.try_into().ok()?;
        let length: [u8; 4] = sfnt.get(record + 12..record + 16)?.try_into().ok()?;
        let offset = u32::from_be_bytes(offset) as usize;
        let length = u32::from_be_bytes(length) as usize;
        return sfnt.get(offset..offset + length);
    }
    None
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
    fn item(&mut self, item: &Item) -> Result<(), String> {
        match item {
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
                let c = metrics.center(*pos, *anchor);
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
                for item in items {
                    self.item(item)?;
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

    /// Draws one shape, wearing its `fading=` mask if it has one.
    ///
    /// The mask is a second form XObject: the item is drawn as usual with the
    /// mask named in the graphics state, and the form's grey ramp decides how
    /// much of that ink survives. `item_bounds` is the same ink box `svg` uses,
    /// tips and half-pens included, so the two writers fit the same ramp.
    ///
    /// A fill that brings a ramp of its own (`Fade`, or a gradient whose endpoint
    /// alphas differ) would need a second mask. One graphics state names one soft
    /// mask, so that item is painted into an isolated group wearing the fill's
    /// ramp, and the group is drawn wearing `fading=`: the two alphas multiply.
    fn shape(
        &mut self,
        item: &Item,
        path: &geom::Path,
        style: &Style,
    ) -> Result<(), String> {
        let path = &PaintPath {
            geometry: path,
            subpaths: match item {
                Item::Path { subpaths, .. } if subpaths.len() > 1 => Some(subpaths),
                _ => None,
            },
        };
        let Some(fade) = style.fading else {
            return self.shape_paint(path, style);
        };
        let Some(bounds) = crate::compile::item_bounds(item, &self.fonts.figure_font)
        else {
            return self.shape_paint(path, style);
        };
        let mask = self.fading_mask(fade, bounds)?;
        let outer = self.mask;
        if has_own_alpha(style) {
            // A graphics state names one soft mask, so the fill's own ramp and
            // `fading=` cannot both sit in it. The item goes into an isolated
            // group wearing the fill's ramp, and the group is drawn wearing
            // `fading=`: the two alphas multiply, the same way an SVG `mask` on
            // a `<g>` multiplies with the alpha of the shape inside it.
            let group = self.shape_layer(path, style, fading_box(bounds))?;
            self.content.save_state();
            self.mask = Some(mask);
            self.current = None;
            self.alpha(1.0, 1.0)?;
            let name = format!("Fm{}", self.resources.xobjects.len() + 1);
            self.content.x_object(Name(name.as_bytes()));
            self.content.restore_state();
            self.mask = outer;
            self.current = None;
            self.resources.xobjects.push((name, group));
            return Ok(());
        }
        self.content.save_state();
        self.mask = Some(mask);
        self.current = None;
        let result = self.shape_paint(path, style);
        self.content.restore_state();
        self.mask = outer;
        self.current = None;
        result
    }

    /// Paints one shape into a form XObject of its own.
    ///
    /// The form is a transparency group, isolated so that what it paints does
    /// not mix with the page behind it before the group's own mask is applied.
    /// Its content is written in IR units with no matrix of its own; `Do` runs
    /// under the page's `cm`, which is what puts the ink where the page's other
    /// items are. Everything the shape's operators name (shadings, states,
    /// patterns) belongs to the form and is written into its resource table.
    fn shape_layer(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
        box_: Rect,
    ) -> Result<Ref, String> {
        let mut content = Content::new();
        let mut resources = Resources::default();
        {
            let mut inner = Ctx {
                content: &mut content,
                pdf: &mut *self.pdf,
                refs: &mut *self.refs,
                fonts: self.fonts,
                resources: &mut resources,
                mask: None,
                matrix: self.matrix,
                current: None,
            };
            inner.shape_paint(path, style)?;
        }
        let data = content.finish();
        let form = self.refs.alloc();
        let mut xobject = self.pdf.form_xobject(form, &data);
        xobject.bbox(box_);
        {
            let mut dict = xobject.resources();
            if !resources.shadings.is_empty() {
                let mut names = dict.shadings();
                for (name, reference) in &resources.shadings {
                    names.pair(Name(name.as_bytes()), *reference);
                }
            }
            if !resources.states.is_empty() {
                let mut names = dict.ext_g_states();
                for (name, reference) in &resources.states {
                    names.pair(Name(name.as_bytes()), *reference);
                }
            }
            if !resources.patterns.is_empty() {
                let mut names = dict.patterns();
                for (name, reference) in &resources.patterns {
                    names.pair(Name(name.as_bytes()), *reference);
                }
            }
        }
        {
            let mut group = xobject.group();
            group.transparency();
            group.color_space().device_rgb();
            group.isolated(true);
        }
        xobject.finish();
        Ok(form)
    }

    fn shape_paint(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
    ) -> Result<(), String> {
        if let Some(core) = style.double {
            let core_width = style.core.unwrap_or(style.width);
            let border = Style {
                width: style.width * 2.0 + core_width,
                ..*style
            };
            self.paint(
                path,
                &border,
                border.fill.as_ref(),
                border.stroke,
                border.width,
            )?;
            let hollow = Style {
                width: core_width,
                stroke: Some(core),
                fill: None,
                ..*style
            };
            self.paint(path, &hollow, None, Some(core), core_width)?;
        } else {
            self.paint(path, style, style.fill.as_ref(), style.stroke, style.width)?;
        }
        self.arrows(path.geometry, style)
    }

    fn paint(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
        fill: Option<&Paint>,
        stroke: Option<Rgba>,
        width: f32,
    ) -> Result<(), String> {
        if !width.is_finite() || width < 0.0 {
            return Err(
                "PDF writer: line width must be a finite positive number".to_string()
            );
        }
        let bounds = bounds_of(path.geometry)?;
        let mut fill_colour = None;
        let mut shading = None;
        let mut pattern = None;
        let mut fill_alpha = 1.0;
        let mut fill_mask = None;
        match fill {
            Some(Paint::Solid(colour)) => {
                fill_colour = Some(*colour);
                fill_alpha = colour.a;
            }
            // `fade` is a flat colour under a radial ramp, not a gradient with
            // its own alpha: the colour is solid and the mask decides how much
            // of it shows. The last stop is zero, so the mask carries the paint
            // colour's own alpha at the middle.
            Some(Paint::Fade(colour)) => {
                fill_mask = Some(self.fade_mask(*colour, bounds)?);
                fill_colour = Some(Rgba::with_alpha(colour.r, colour.g, colour.b, 1.0));
            }
            Some(paint @ (Paint::Shade { .. } | Paint::Radial { .. })) => {
                let (first, last) = gradient_alpha(paint);
                if (first - last).abs() > 1e-6 {
                    fill_mask = Some(self.gradient_mask(bounds, paint, first, last)?);
                } else {
                    fill_alpha = first;
                }
                shading = Some(self.shading(path.geometry, paint)?);
            }
            Some(paint @ Paint::Ball(colour)) => {
                fill_alpha = colour.a;
                shading = Some(self.shading(path.geometry, paint)?);
            }
            Some(Paint::Pattern { tile, color }) => {
                fill_alpha = color.a;
                pattern = Some(self.tiling(*tile, *color)?);
            }
            None => {}
        }
        let stroke_alpha = stroke.map(|colour| colour.a).unwrap_or(1.0);

        // A mask belongs to the fill. Stroking the same path under the same
        // mask would fade the outline by the fill's ramp, so the two are
        // painted in turn: the fill wearing the mask, then the stroke without.
        if let Some(mask) = fill_mask {
            let outer = self.mask;
            self.mask = Some(mask);
            self.current = None;
            self.alpha(fill_alpha, 1.0)?;
            self.paint_fill(path, style, fill_colour, shading.as_ref())?;
            self.mask = outer;
            self.current = None;
            if let Some(colour) = stroke {
                self.alpha(1.0, stroke_alpha)?;
                self.stroke_state(style, width)?;
                self.stroke_colour(colour)?;
                self.emit_paint_path(path)?;
                self.content.stroke();
            }
            return Ok(());
        }

        self.alpha(fill_alpha, stroke_alpha)?;
        if stroke.is_some() {
            self.stroke_state(style, width)?;
        }

        if let Some((name, matrix)) = &shading {
            self.paint_shading(path, style, name, *matrix)?;
            if let Some(colour) = stroke {
                self.stroke_colour(colour)?;
                self.emit_paint_path(path)?;
                self.content.stroke();
            }
        } else if let Some(name) = &pattern {
            self.pattern_fill(path, style, name)?;
            if let Some(colour) = stroke {
                self.stroke_colour(colour)?;
                self.emit_paint_path(path)?;
                self.content.stroke();
            }
        } else if let Some(colour) = fill_colour {
            self.fill_colour(colour)?;
            if let Some(stroke) = stroke {
                self.stroke_colour(stroke)?;
                self.emit_paint_path(path)?;
                match style.fillrule {
                    FillRule::EvenOdd => self.content.fill_even_odd_and_stroke(),
                    FillRule::NonZero => self.content.fill_nonzero_and_stroke(),
                };
            } else {
                self.emit_paint_path(path)?;
                match style.fillrule {
                    FillRule::EvenOdd => self.content.fill_even_odd(),
                    FillRule::NonZero => self.content.fill_nonzero(),
                };
            }
        } else if let Some(colour) = stroke {
            self.stroke_colour(colour)?;
            self.emit_paint_path(path)?;
            self.content.stroke();
        }
        Ok(())
    }

    fn pattern_fill(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
        name: &str,
    ) -> Result<(), String> {
        self.content
            .set_fill_color_space(ColorSpaceOperand::Pattern);
        self.content.set_fill_pattern([], Name(name.as_bytes()));
        self.emit_paint_path(path)?;
        match style.fillrule {
            FillRule::EvenOdd => self.content.fill_even_odd(),
            FillRule::NonZero => self.content.fill_nonzero(),
        };
        Ok(())
    }

    fn paint_fill(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
        colour: Option<Rgba>,
        shading: Option<&(String, Option<[f32; 6]>)>,
    ) -> Result<(), String> {
        if let Some((name, matrix)) = shading {
            return self.paint_shading(path, style, name, *matrix);
        }
        if let Some(colour) = colour {
            self.fill_colour(colour)?;
            self.emit_paint_path(path)?;
            match style.fillrule {
                FillRule::EvenOdd => self.content.fill_even_odd(),
                FillRule::NonZero => self.content.fill_nonzero(),
            };
        }
        Ok(())
    }

    fn paint_shading(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
        name: &str,
        matrix: Option<[f32; 6]>,
    ) -> Result<(), String> {
        self.content.save_state();
        self.emit_paint_path(path)?;
        match style.fillrule {
            FillRule::EvenOdd => self.content.clip_even_odd(),
            FillRule::NonZero => self.content.clip_nonzero(),
        };
        self.content.end_path();
        if let Some(matrix) = matrix {
            self.content.transform(matrix);
        }
        self.content.shading(Name(name.as_bytes()));
        self.content.restore_state();
        Ok(())
    }

    fn stroke_state(&mut self, style: &Style, width: f32) -> Result<(), String> {
        self.content.set_line_width(width);
        match style.cap {
            crate::ir::Cap::Butt => self.content.set_line_cap(LineCapStyle::ButtCap),
            crate::ir::Cap::Round => self.content.set_line_cap(LineCapStyle::RoundCap),
            crate::ir::Cap::Rect => {
                self.content.set_line_cap(LineCapStyle::ProjectingSquareCap)
            }
        };
        match style.join {
            crate::ir::Join::Miter => {
                self.content.set_line_join(LineJoinStyle::MiterJoin)
            }
            crate::ir::Join::Round => {
                self.content.set_line_join(LineJoinStyle::RoundJoin)
            }
            crate::ir::Join::Bevel => {
                self.content.set_line_join(LineJoinStyle::BevelJoin)
            }
        };
        self.content.set_miter_limit(style.miterlimit);
        if let Some(dash) = &style.dash {
            let parts: Vec<f32> = dash.parts().to_vec();
            self.content.set_dash_pattern(parts, style.dashphase);
        } else {
            self.content.set_dash_pattern([], 0.0);
        }
        Ok(())
    }

    fn emit_paint_path(&mut self, path: &PaintPath<'_>) -> Result<(), String> {
        if let Some(subpaths) = path.subpaths {
            for subpath in subpaths {
                let item = Item::Path {
                    subpaths: vec![subpath.clone()],
                    style: Style::default(),
                };
                let single = geom::resolve(&item).expect("IR path has geometry");
                self.emit(&single)?;
            }
            Ok(())
        } else {
            self.emit(path.geometry)
        }
    }

    fn emit(&mut self, path: &geom::Path) -> Result<(), String> {
        let mut first = true;
        for segment in &path.segs {
            match *segment {
                Seg::Line { a, b } => {
                    if first {
                        let (x, y) = self.xy(a)?;
                        self.content.move_to(x, y);
                        first = false;
                    }
                    let (x, y) = self.xy(b)?;
                    self.content.line_to(x, y);
                }
                Seg::Cubic { p0, c1, c2, p3 } => {
                    if first {
                        let (x, y) = self.xy(p0)?;
                        self.content.move_to(x, y);
                        first = false;
                    }
                    let (x1, y1) = self.xy(c1)?;
                    let (x2, y2) = self.xy(c2)?;
                    let (x, y) = self.xy(p3)?;
                    self.content.cubic_to(x1, y1, x2, y2, x, y);
                }
                Seg::Arc {
                    center,
                    r,
                    from,
                    sweep,
                } => {
                    for (p0, c1, c2, p3) in geom::arc_cubics(center, r, from, sweep) {
                        if first {
                            let (x, y) = self.xy(p0)?;
                            self.content.move_to(x, y);
                            first = false;
                        }
                        let (x1, y1) = self.xy(c1)?;
                        let (x2, y2) = self.xy(c2)?;
                        let (x, y) = self.xy(p3)?;
                        self.content.cubic_to(x1, y1, x2, y2, x, y);
                    }
                }
            }
        }
        if path.closed {
            self.content.close_path();
        }
        Ok(())
    }

    fn xy(&self, point: P) -> Result<(f32, f32), String> {
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err("PDF writer: coordinate is not finite".to_string());
        }
        Ok((point.x, point.y))
    }

    fn fill_colour(&mut self, colour: Rgba) -> Result<(), String> {
        let (r, g, b) = components(colour)?;
        self.content.set_fill_rgb(r, g, b);
        Ok(())
    }

    fn stroke_colour(&mut self, colour: Rgba) -> Result<(), String> {
        let (r, g, b) = components(colour)?;
        self.content.set_stroke_rgb(r, g, b);
        Ok(())
    }

    /// Puts the writer's fill and stroke alpha, and its current mask, into the
    /// content stream.
    ///
    /// A state that is already in force is not written twice; a `Q` forgets
    /// what is in force, so the next paint writes the state again. Writing the
    /// default state after a translucent one is what keeps the next item from
    /// inheriting the old alpha.
    fn alpha(&mut self, fill: f32, stroke: f32) -> Result<(), String> {
        if !fill.is_finite() || !stroke.is_finite() {
            return Err("PDF writer: color alpha is not finite".to_string());
        }
        let wanted = GState {
            fill: fill.clamp(0.0, 1.0),
            stroke: stroke.clamp(0.0, 1.0),
            mask: self.mask,
        };
        if self.current == Some(wanted) {
            return Ok(());
        }
        let reference = self.refs.alloc();
        let name = format!("GS{}", self.resources.states.len() + 1);
        {
            let mut state = self.pdf.ext_graphics(reference);
            state
                .non_stroking_alpha(wanted.fill)
                .stroking_alpha(wanted.stroke);
            if let Some(form) = wanted.mask {
                state
                    .soft_mask()
                    .subtype(MaskType::Luminosity)
                    .group(form)
                    .finish();
            } else {
                // `gs` leaves a parameter it does not name alone, so a state
                // written after a masked one has to say the mask is gone or
                // the next item would keep wearing it.
                state.soft_mask_name(Name(b"None"));
            }
        }
        self.content.set_parameters(Name(name.as_bytes()));
        self.resources.states.push((name, reference));
        self.current = Some(wanted);
        Ok(())
    }

    /// One tiling pattern for a fill, written into the page's resource table.
    ///
    /// The tile is a little stream of its own, painted in IR units; the page's
    /// own `cm` is the pattern matrix, so a tile at (0, 0) lands on the IR
    /// origin, where SVG's `patternUnits="userSpaceOnUse"` puts it too.
    fn tiling(&mut self, tile: Tile, colour: Rgba) -> Result<String, String> {
        let (box_, xstep, ystep, data) = tile_stream(tile, colour)?;
        let reference = self.refs.alloc();
        let name = format!("P{}", self.resources.patterns.len() + 1);
        {
            let mut pattern = self.pdf.tiling_pattern(reference, &data);
            pattern
                .paint_type(PaintType::Colored)
                .tiling_type(TilingType::ConstantSpacing)
                .bbox(box_)
                .x_step(xstep)
                .y_step(ystep)
                .matrix(self.matrix);
            pattern.resources();
        }
        self.resources.patterns.push((name.clone(), reference));
        Ok(name)
    }

    fn shading(
        &mut self,
        path: &geom::Path,
        paint: &Paint,
    ) -> Result<(String, Option<[f32; 6]>), String> {
        let bounds = bounds_of(path)?;
        let name = format!("Sh{}", self.resources.shadings.len() + 1);
        let (shading, matrix) = match *paint {
            Paint::Shade { top, bottom, angle } => {
                let function = self.refs.alloc();
                let (tr, tg, tb) = components(top)?;
                let (br, bg, bb) = components(bottom)?;
                self.pdf
                    .exponential_function(function)
                    .c0([tr, tg, tb])
                    .c1([br, bg, bb])
                    .n(1.0)
                    .domain([0.0, 1.0])
                    .finish();
                let (sin, cos) = angle.to_radians().sin_cos();
                let reach = 0.5 * (sin.abs() + cos.abs());
                let (cx, cy) = (
                    (bounds.min.x + bounds.max.x) * 0.5,
                    (bounds.min.y + bounds.max.y) * 0.5,
                );
                let (width, height) =
                    (bounds.max.x - bounds.min.x, bounds.max.y - bounds.min.y);
                // The same axis `src/svg.rs`'s `shade_line` builds: zero runs
                // from the top edge `top` is at to the bottom edge `bottom`
                // is at, and a slope reaches out to two opposite corners.
                let start = P::new(cx - reach * sin * width, cy + reach * cos * height);
                let end = P::new(cx + reach * sin * width, cy - reach * cos * height);
                let (x1, y1) = self.xy(start)?;
                let (x2, y2) = self.xy(end)?;
                let shading = self.refs.alloc();
                let mut dict = self.pdf.function_shading(shading);
                dict.shading_type(FunctionShadingType::Axial);
                dict.color_space().device_rgb();
                dict.function(function)
                    .coords([x1, y1, x2, y2])
                    .extend([true, true])
                    .finish();
                (shading, None)
            }
            Paint::Radial { center, edge } => {
                let function = self.refs.alloc();
                let (cr, cg, cb) = components(center)?;
                let (er, eg, eb) = components(edge)?;
                self.pdf
                    .exponential_function(function)
                    .c0([cr, cg, cb])
                    .c1([er, eg, eb])
                    .n(1.0)
                    .domain([0.0, 1.0])
                    .finish();
                let width = bounds.max.x - bounds.min.x;
                let height = bounds.max.y - bounds.min.y;
                let (left, bottom) = self.xy(P::new(bounds.min.x, bounds.min.y))?;
                let shading = self.refs.alloc();
                let mut dict = self.pdf.function_shading(shading);
                dict.shading_type(FunctionShadingType::Radial);
                dict.color_space().device_rgb();
                dict.function(function)
                    .coords([0.5, 0.5, 0.0, 0.5, 0.5, 0.5])
                    .extend([true, true])
                    .finish();
                // `svg` draws `Radial` in the shape's box: `r=0.5` is half the
                // box each way, an ellipse. `sh` ignores a shading `/Matrix`
                // under the readers we checked, so the ellipse is the `cm`
                // in front of the call instead.
                (shading, Some([width, 0.0, 0.0, height, left, bottom]))
            }
            // The ball is one colour with the light in it: five stops of the
            // same hue at 0, 18, 36, 50 and 100 percent of the radius, the first
            // two mixed towards white and the last three towards black
            // (`tikz.code.tex:639-645`). The light sits at 30 percent from the
            // top and the left in `svg`'s y-down box, which is 70 percent up
            // from the bottom here.
            Paint::Ball(colour) => {
                let stops: Vec<(f32, Vec<f32>)> = ball_stops(colour)
                    .iter()
                    .map(|(at, colour)| (*at, vec![colour.r, colour.g, colour.b]))
                    .collect();
                let function = self.ramp_function(&stops);
                let width = bounds.max.x - bounds.min.x;
                let height = bounds.max.y - bounds.min.y;
                let (left, bottom) = self.xy(P::new(bounds.min.x, bounds.min.y))?;
                let shading = self.refs.alloc();
                let mut dict = self.pdf.function_shading(shading);
                dict.shading_type(FunctionShadingType::Radial);
                dict.color_space().device_rgb();
                dict.function(function)
                    .coords([0.3, 0.7, 0.0, 0.5, 0.5, 1.0])
                    .extend([true, true])
                    .finish();
                (shading, Some([width, 0.0, 0.0, height, left, bottom]))
            }
            _ => {
                return Err(
                    "PDF writer: this fill has no PDF representation".to_string()
                );
            }
        };
        self.resources.shadings.push((name.clone(), shading));
        Ok((name, matrix))
    }

    /// One function for a piecewise-linear ramp: a stop per colour, the
    /// straight line between a pair as an exponential function, and a
    /// stitching function when there is more than one segment.
    fn ramp_function(&mut self, stops: &[(f32, Vec<f32>)]) -> Ref {
        let mut functions = Vec::with_capacity(stops.len().saturating_sub(1));
        for pair in stops.windows(2) {
            let function = self.refs.alloc();
            self.pdf
                .exponential_function(function)
                .c0(pair[0].1.clone())
                .c1(pair[1].1.clone())
                .n(1.0)
                .domain([0.0, 1.0])
                .finish();
            functions.push(function);
        }
        if functions.len() == 1 {
            return functions[0];
        }
        let stitching = self.refs.alloc();
        let bounds: Vec<f32> = stops[1..stops.len() - 1]
            .iter()
            .map(|stop| stop.0)
            .collect();
        let encode: Vec<f32> = functions.iter().flat_map(|_| [0.0, 1.0]).collect();
        self.pdf
            .stitching_function(stitching)
            .functions(functions)
            .bounds(bounds)
            .encode(encode)
            .domain([0.0, 1.0])
            .finish();
        stitching
    }

    /// A form XObject holding one grey shading, for use as a soft mask.
    ///
    /// The form's box is in IR units and the shading is written there too.
    /// `gs` is issued while the page's `cm` is in force, and PDF 32000-2
    /// 11.6.5.1 makes that matrix part of the mask's coordinate system, so the
    /// form needs no matrix of its own. `/CS /DeviceGray` is what makes a
    /// `Luminosity` mask read the ramp as opacity.
    fn mask_form(
        &mut self,
        box_: Rect,
        shading: Ref,
        matrix: Option<[f32; 6]>,
    ) -> Result<Ref, String> {
        let mut content = Content::new();
        if let Some(matrix) = matrix {
            content.transform(matrix);
        }
        content.shading(Name(b"Sh1"));
        let data = content.finish();
        let form = self.refs.alloc();
        let mut xobject = self.pdf.form_xobject(form, &data);
        xobject.bbox(box_);
        {
            let mut resources = xobject.resources();
            resources.shadings().pair(Name(b"Sh1"), shading);
        }
        {
            let mut group = xobject.group();
            group.transparency();
            group.color_space().device_gray();
        }
        xobject.finish();
        Ok(form)
    }

    /// The radial ramp a [`Paint::Fade`] is drawn under.
    ///
    /// The colour's own alpha is the ramp's value in the solid middle; the
    /// edge is zero. The gradient is written in the shape's unit box and the
    /// `cm` in the form turns it into the box's two half-axes, the same
    /// `r="0.5"` `svg` uses.
    fn fade_mask(&mut self, colour: Rgba, bounds: Bounds) -> Result<Ref, String> {
        let raw_width = bounds.max.x - bounds.min.x;
        let raw_height = bounds.max.y - bounds.min.y;
        let width = if raw_width > 0.0 { raw_width } else { 0.2 };
        let height = if raw_height > 0.0 { raw_height } else { 0.2 };
        let (cx, cy) = (
            (bounds.min.x + bounds.max.x) * 0.5,
            (bounds.min.y + bounds.max.y) * 0.5,
        );
        let (left, bottom) = self.xy(P::new(cx - 0.5 * width, cy - 0.5 * height))?;
        let alpha = colour.a.clamp(0.0, 1.0);
        let function = self.ramp_function(&[
            (0.0, vec![alpha]),
            (FADE_SOLID, vec![alpha]),
            (1.0, vec![0.0]),
        ]);
        let shading = self.refs.alloc();
        {
            let mut dict = self.pdf.function_shading(shading);
            dict.shading_type(FunctionShadingType::Radial);
            dict.color_space().device_gray();
            dict.function(function)
                .coords([0.5, 0.5, 0.0, 0.5, 0.5, 0.5])
                .extend([true, true])
                .finish();
        }
        let box_ = rect_of(
            P::new(cx - 0.5 * width, cy - 0.5 * height),
            P::new(cx + 0.5 * width, cy + 0.5 * height),
        );
        self.mask_form(box_, shading, Some([width, 0.0, 0.0, height, left, bottom]))
    }

    /// The ramp that carries a gradient's endpoint alpha.
    ///
    /// The mask follows the same axis as the colour shading: the same two
    /// points for an axial gradient, the same unit circle and `cm` for a radial
    /// one. Only the values differ — one grey channel from the first alpha to
    /// the last.
    fn gradient_mask(
        &mut self,
        bounds: Bounds,
        paint: &Paint,
        first: f32,
        last: f32,
    ) -> Result<Ref, String> {
        let width = bounds.max.x - bounds.min.x;
        let height = bounds.max.y - bounds.min.y;
        let (left, bottom) = self.xy(P::new(bounds.min.x, bounds.min.y))?;
        let function = self.ramp_function(&[
            (0.0, vec![first.clamp(0.0, 1.0)]),
            (1.0, vec![last.clamp(0.0, 1.0)]),
        ]);
        let shading = self.refs.alloc();
        let matrix = match *paint {
            Paint::Shade { angle, .. } => {
                let (sin, cos) = angle.to_radians().sin_cos();
                let reach = 0.5 * (sin.abs() + cos.abs());
                let (cx, cy) = (
                    (bounds.min.x + bounds.max.x) * 0.5,
                    (bounds.min.y + bounds.max.y) * 0.5,
                );
                let start = P::new(cx - reach * sin * width, cy + reach * cos * height);
                let end = P::new(cx + reach * sin * width, cy - reach * cos * height);
                let (x1, y1) = self.xy(start)?;
                let (x2, y2) = self.xy(end)?;
                {
                    let mut dict = self.pdf.function_shading(shading);
                    dict.shading_type(FunctionShadingType::Axial);
                    dict.color_space().device_gray();
                    dict.function(function)
                        .coords([x1, y1, x2, y2])
                        .extend([true, true])
                        .finish();
                }
                None
            }
            Paint::Radial { .. } => {
                {
                    let mut dict = self.pdf.function_shading(shading);
                    dict.shading_type(FunctionShadingType::Radial);
                    dict.color_space().device_gray();
                    dict.function(function)
                        .coords([0.5, 0.5, 0.0, 0.5, 0.5, 0.5])
                        .extend([true, true])
                        .finish();
                }
                Some([width, 0.0, 0.0, height, left, bottom])
            }
            _ => {
                return Err(
                    "PDF writer: this gradient has no PDF representation".to_string()
                );
            }
        };
        let box_ = rect_of(bounds.min, bounds.max);
        self.mask_form(box_, shading, matrix)
    }

    /// The grey ramp a `fading=` mask uses, fitted to the item's ink box.
    ///
    /// `svg::masked` is the reference: the straight ramp is opaque at the side
    /// away from `side` and gone at `side`, turned by `angle`; the circular
    /// ones put the fading picture's 25bp disc on the box's edge, so their
    /// stops are fractions of the box's half-axes.
    fn fading_mask(&mut self, fade: Fading, bounds: ItemBounds) -> Result<Ref, String> {
        let width = (bounds.max.x - bounds.min.x).max(0.2);
        let height = (bounds.max.y - bounds.min.y).max(0.2);
        let (cx, cy) = (
            (bounds.min.x + bounds.max.x) * 0.5,
            (bounds.min.y + bounds.max.y) * 0.5,
        );
        let shading = self.refs.alloc();
        let matrix = match fade {
            Fading::Side { side, angle } => {
                let (dx, dy) = side.toward();
                let (sin, cos) = angle.to_radians().sin_cos();
                let (ux, uy) = (dx * cos - dy * sin, dx * sin + dy * cos);
                let start = P::new(cx - 0.5 * width * ux, cy - 0.5 * height * uy);
                let end = P::new(cx + 0.5 * width * ux, cy + 0.5 * height * uy);
                let (x1, y1) = self.xy(start)?;
                let (x2, y2) = self.xy(end)?;
                let function = self.ramp_function(&[(0.0, vec![1.0]), (1.0, vec![0.0])]);
                {
                    let mut dict = self.pdf.function_shading(shading);
                    dict.shading_type(FunctionShadingType::Axial);
                    dict.color_space().device_gray();
                    dict.function(function)
                        .coords([x1, y1, x2, y2])
                        .extend([true, true])
                        .finish();
                }
                None
            }
            Fading::Circle { solid } => {
                let solid = solid.clamp(0.0, 0.999);
                let function = self.ramp_function(&[
                    (0.0, vec![1.0]),
                    (solid, vec![1.0]),
                    (1.0, vec![0.0]),
                ]);
                {
                    let mut dict = self.pdf.function_shading(shading);
                    dict.shading_type(FunctionShadingType::Radial);
                    dict.color_space().device_gray();
                    dict.function(function)
                        .coords([0.5, 0.5, 0.0, 0.5, 0.5, 0.5])
                        .extend([true, true])
                        .finish();
                }
                Some([width, 0.0, 0.0, height, cx - 0.5 * width, cy - 0.5 * height])
            }
            Fading::Ring { solid } => {
                let solid = solid.clamp(0.0, 0.999);
                let mid = 0.5 * (solid + 1.0);
                let function = self.ramp_function(&[
                    (0.0, vec![0.0]),
                    (solid, vec![0.0]),
                    (mid, vec![1.0]),
                    (1.0, vec![0.0]),
                ]);
                {
                    let mut dict = self.pdf.function_shading(shading);
                    dict.shading_type(FunctionShadingType::Radial);
                    dict.color_space().device_gray();
                    dict.function(function)
                        .coords([0.5, 0.5, 0.0, 0.5, 0.5, 0.5])
                        .extend([true, true])
                        .finish();
                }
                Some([width, 0.0, 0.0, height, cx - 0.5 * width, cy - 0.5 * height])
            }
        };
        // The mask is the ink box with half its larger side added all round.
        // A stroke's half-width and a tip's barbs reach past the ink box, and
        // this is what leaves them some mask to be drawn in.
        self.mask_form(fading_box(bounds), shading, matrix)
    }

    fn text(&mut self, run: TextRun<'_>) -> Result<(), String> {
        let TextRun {
            pos,
            anchor,
            text,
            size,
            colour,
            face,
            cut,
            rotate,
            text_length,
        } = run;
        if size <= 0.0 || text.is_empty() {
            return Ok(());
        }
        if !size.is_finite() || !rotate.is_finite() {
            return Err(
                "PDF writer: font size or rotation angle is not finite".to_string()
            );
        }
        let index = self
            .fonts
            .index_of(face, cut)
            .ok_or_else(|| "PDF writer: no font for this text".to_string())?;
        let entry = &self.fonts.entries[index];
        if entry.chars.is_empty() && !text.is_empty() {
            return Err("PDF writer: no font for this text".to_string());
        }
        let width = font_width(entry, text, size);
        let count = text.chars().count();
        let target = text_length.filter(|target| count > 1 && target.is_finite());
        let (x0, x1) = span(pos.x, target.unwrap_or(width), anchor);
        let baseline = P::new(x0, pos.y);
        let (bx, by) = self.xy(baseline)?;
        // The run turns about the middle of its own line box, the same pivot
        // `src/svg.rs` rotates about; a face's box is not always the figure
        // font's (mono is Courier's, serif its own file).
        let pivot = P::new(
            (x0 + x1) * 0.5,
            pos.y + face.half(&self.fonts.figure_font) * size,
        );
        let (px, py) = self.xy(pivot)?;
        let matrix = if rotate == 0.0 {
            [1.0, 0.0, 0.0, 1.0, bx, by]
        } else {
            let (sin, cos) = rotate.to_radians().sin_cos();
            // The glyph origin, turned about the pivot: `p + R(b - p)`. Rotating
            // the text frame at the origin and then adding `b` would move the
            // run by `(I - R)b` as well.
            let (dx, dy) = (bx - px, by - py);
            [
                cos,
                sin,
                -sin,
                cos,
                px + cos * dx - sin * dy,
                py + sin * dx + cos * dy,
            ]
        };
        let glyphs = glyph_bytes(entry, text)?;
        if glyphs.is_empty() {
            return Ok(());
        }
        let replacement = text.chars().any(|ch| needs_actual_text(entry, ch));
        self.alpha(colour.a, 1.0)?;
        self.fill_colour(colour)?;
        if replacement {
            let mut mark = self
                .content
                .begin_marked_content_with_properties(Name(b"Span"));
            mark.properties().actual_text(TextStr(text));
            mark.finish();
        }
        self.content.begin_text();
        self.content.set_font(Name(entry.name.as_bytes()), size);
        self.content.set_text_matrix(matrix);
        if let Some(target) = target {
            // `Tc` adds to every glyph's advance. Spreading the difference over
            // all characters would move the last glyph one gap short of the
            // target; the SVG writer's `lengthAdjust="spacing"` adjusts the
            // gaps between characters, so the divisor is one less than the
            // count. A single character has no gap to stretch.
            let spacing = (target - width) / (count - 1) as f32;
            self.content.set_char_spacing(spacing);
        }
        self.content.show(Str(&glyphs));
        if text_length.is_some() {
            self.content.set_char_spacing(0.0);
        }
        self.content.end_text();
        if replacement {
            self.content.end_marked_content();
        }
        Ok(())
    }

    fn math(
        &mut self,
        pos: P,
        anchor: Anchor,
        size: f32,
        metrics: crate::ir::MathBox,
        parts: &[MathPart],
    ) -> Result<(), String> {
        if size <= 0.0 {
            return Ok(());
        }
        let left = match anchor {
            Anchor::West => pos.x,
            Anchor::Center => pos.x - metrics.width * 0.5,
            Anchor::East => pos.x - metrics.width,
        };
        for part in parts {
            match part {
                MathPart::Glyph {
                    at,
                    size: glyph_size,
                    face,
                    ch,
                    color,
                } => {
                    if *glyph_size <= 0.0 {
                        continue;
                    }
                    let Some(index) = self.fonts.math_index(face) else {
                        return Err(format!("PDF writer: math font `{face}` not found"));
                    };
                    let entry = &self.fonts.entries[index];
                    let cid = entry.cids.get(ch).copied().ok_or_else(|| {
                        format!("PDF writer: math font `{face}` has no glyph for `{ch}`")
                    })?;
                    let replacement = needs_actual_text(entry, *ch);
                    let (x, y) = self.xy(P::new(left + at.x, pos.y + at.y))?;
                    self.alpha(color.a, 1.0)?;
                    self.fill_colour(*color)?;
                    if replacement {
                        let mut mark = self
                            .content
                            .begin_marked_content_with_properties(Name(b"Span"));
                        mark.properties().actual_text(TextStr(&ch.to_string()));
                        mark.finish();
                    }
                    self.content.begin_text();
                    self.content
                        .set_font(Name(entry.name.as_bytes()), *glyph_size);
                    self.content.set_text_matrix([1.0, 0.0, 0.0, 1.0, x, y]);
                    let cid_bytes = cid.to_be_bytes();
                    self.content.show(Str(&cid_bytes));
                    self.content.end_text();
                    if replacement {
                        self.content.end_marked_content();
                    }
                }
                MathPart::Rule {
                    at,
                    width,
                    thickness,
                    color,
                } => {
                    let min = P::new(left + at.x, pos.y + at.y - thickness * 0.5);
                    let max = P::new(min.x + width, min.y + thickness);
                    self.rectangle(min, max, *color)?;
                }
                MathPart::Rect { at, size, color } => {
                    let min = P::new(left + at.x, pos.y + at.y);
                    let max = P::new(min.x + size.x, min.y + size.y);
                    self.rectangle(min, max, *color)?;
                }
                MathPart::Path {
                    cmds,
                    fill,
                    width,
                    color,
                } => {
                    let mut current = P::new(0.0, 0.0);
                    let mut subpath_start = None;
                    for cmd in cmds {
                        match *cmd {
                            PathCmd::Move(p) => {
                                let (x, y) = self.xy(P::new(left + p.x, pos.y + p.y))?;
                                self.content.move_to(x, y);
                                current = p;
                                subpath_start = Some(p);
                            }
                            PathCmd::Line(p) => {
                                let (x, y) = self.xy(P::new(left + p.x, pos.y + p.y))?;
                                self.content.line_to(x, y);
                                current = p;
                            }
                            PathCmd::Quad(c, p) => {
                                // A quadratic is the cubic whose two controls
                                // split the trip at a third and two thirds.
                                let c1 = P::new(
                                    current.x + 2.0 / 3.0 * (c.x - current.x),
                                    current.y + 2.0 / 3.0 * (c.y - current.y),
                                );
                                let c2 = P::new(
                                    p.x + 2.0 / 3.0 * (c.x - p.x),
                                    p.y + 2.0 / 3.0 * (c.y - p.y),
                                );
                                let (c1x, c1y) =
                                    self.xy(P::new(left + c1.x, pos.y + c1.y))?;
                                let (c2x, c2y) =
                                    self.xy(P::new(left + c2.x, pos.y + c2.y))?;
                                let (x, y) = self.xy(P::new(left + p.x, pos.y + p.y))?;
                                self.content.cubic_to(c1x, c1y, c2x, c2y, x, y);
                                current = p;
                            }
                            PathCmd::Cubic(c1, c2, p) => {
                                let (c1x, c1y) =
                                    self.xy(P::new(left + c1.x, pos.y + c1.y))?;
                                let (c2x, c2y) =
                                    self.xy(P::new(left + c2.x, pos.y + c2.y))?;
                                let (x, y) = self.xy(P::new(left + p.x, pos.y + p.y))?;
                                self.content.cubic_to(c1x, c1y, c2x, c2y, x, y);
                                current = p;
                            }
                            PathCmd::Close => {
                                self.content.close_path();
                                if let Some(start) = subpath_start {
                                    current = start;
                                }
                            }
                        }
                    }
                    if *fill {
                        self.alpha(color.a, 1.0)?;
                        self.fill_colour(*color)?;
                        self.content.fill_nonzero();
                    } else {
                        if !width.is_finite() || *width < 0.0 {
                            return Err("PDF writer: line width must be a finite positive number".to_string());
                        }
                        self.alpha(1.0, color.a)?;
                        self.stroke_colour(*color)?;
                        self.content.set_line_width(*width);
                        self.content.stroke();
                    }
                }
            }
        }
        Ok(())
    }

    fn rectangle(&mut self, min: P, max: P, colour: Rgba) -> Result<(), String> {
        let path = geom::Path {
            segs: vec![
                Seg::Line {
                    a: min,
                    b: P::new(max.x, min.y),
                },
                Seg::Line {
                    a: P::new(max.x, min.y),
                    b: max,
                },
                Seg::Line {
                    a: max,
                    b: P::new(min.x, max.y),
                },
            ],
            closed: true,
        };
        self.alpha(colour.a, 1.0)?;
        self.fill_colour(colour)?;
        self.emit(&path)?;
        self.content.fill_nonzero();
        Ok(())
    }

    fn arrows(&mut self, path: &geom::Path, style: &Style) -> Result<(), String> {
        if matches!(style.arrow, Arrow::No) {
            return Ok(());
        }
        let total = geom::length(path);
        if !style.heads_drawn(total) {
            return Ok(());
        }
        let Some(ends) = geom::arrow_ends(path) else {
            return Ok(());
        };
        let (start, end) = if total > 0.0 {
            tips::shortening(&style.heads, style.arrow, style.width)
        } else {
            (0.0, 0.0)
        };
        if matches!(style.arrow, Arrow::End | Arrow::Both) {
            for (tip, seat) in tips::seats(path, ends.end, Arrow::End, end, style) {
                self.tip(&tip, seat, style)?;
            }
        }
        if matches!(style.arrow, Arrow::Start | Arrow::Both) {
            for (tip, seat) in tips::seats(path, ends.start, Arrow::Start, start, style)
            {
                self.tip(&tip, seat, style)?;
            }
        }
        Ok(())
    }

    fn tip(&mut self, tip: &Tip, seat: tips::Seat, style: &Style) -> Result<(), String> {
        if tip.kind == crate::ir::TipKind::Space {
            return Ok(());
        }
        let cmds = tips::placed(tip, seat, style);
        if cmds.is_empty() {
            return Ok(());
        }
        let ink = Some(tip.ink.or(style.stroke).unwrap_or_else(palette::text));
        let solid = tips::solid(tip);
        let coat = if solid {
            match tip.fill {
                TipFill::Colour(colour) => Some(colour),
                TipFill::Path => match &style.fill {
                    Some(Paint::Solid(colour)) => Some(*colour),
                    Some(Paint::Fade(colour)) => Some(*colour),
                    Some(Paint::Pattern { color, .. }) => Some(*color),
                    _ => ink,
                },
                TipFill::Ink | TipFill::Open => ink,
            }
        } else {
            None
        };
        let pen = tips::pen(tip, style);
        let fill_alpha = coat.map(|colour| colour.a).unwrap_or(1.0);
        let stroke_alpha = match (pen, ink) {
            (Some(_), Some(colour)) => colour.a,
            _ => 1.0,
        };
        self.alpha(fill_alpha, stroke_alpha)?;
        if let Some(colour) = coat {
            self.fill_colour(colour)?;
        }
        if let Some(colour) = ink
            && pen.is_some()
        {
            self.stroke_colour(colour)?;
        }
        for cmd in &cmds {
            match *cmd {
                Placed::Move(p) => {
                    let (x, y) = self.xy(p)?;
                    self.content.move_to(x, y);
                }
                Placed::Line(p) => {
                    let (x, y) = self.xy(p)?;
                    self.content.line_to(x, y);
                }
                Placed::Curve(a, b, p) => {
                    let (ax, ay) = self.xy(a)?;
                    let (bx, by) = self.xy(b)?;
                    let (x, y) = self.xy(p)?;
                    self.content.cubic_to(ax, ay, bx, by, x, y);
                }
                Placed::Close => {
                    self.content.close_path();
                }
            }
        }
        if let (Some(line), Some(_)) = (pen, ink) {
            if !line.is_finite() || line < 0.0 {
                return Err(
                    "PDF writer: arrow line width must be a finite positive number"
                        .to_string(),
                );
            }
            self.content.set_line_width(line);
            // A tip is not part of the path's stroke: it carries no dash
            // pattern, just as the SVG writer gives it no dasharray.
            self.content.set_dash_pattern([], 0.0);
            if tip.cap_round {
                self.content.set_line_cap(LineCapStyle::RoundCap);
            } else {
                self.content.set_line_cap(LineCapStyle::ButtCap);
            }
            if tip.join_round {
                self.content.set_line_join(LineJoinStyle::RoundJoin);
            } else {
                self.content.set_line_join(LineJoinStyle::MiterJoin);
                self.content.set_miter_limit(style.miterlimit);
            }
            if coat.is_some() {
                self.content.fill_nonzero_and_stroke();
            } else {
                self.content.stroke();
            }
        } else if coat.is_some() {
            self.content.fill_nonzero();
        }
        Ok(())
    }
}

/// How much of a [`Paint::Fade`]'s box is solid before it starts to thin out.
/// The same 85 percent `src/svg.rs` uses: `circle with fuzzy edge 15 percent`
/// puts its two stops at 21.25bp and 25bp of a 25bp radius.
const FADE_SOLID: f32 = 0.85;

fn ball_stops(colour: Rgba) -> [(f32, Rgba); 5] {
    let towards = |other: [f32; 3], share: f32| {
        Rgba::with_alpha(
            colour.r + (other[0] - colour.r) * share,
            colour.g + (other[1] - colour.g) * share,
            colour.b + (other[2] - colour.b) * share,
            colour.a,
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

/// The two endpoint alphas of a gradient fill, in the order its stops run.
fn gradient_alpha(paint: &Paint) -> (f32, f32) {
    match paint {
        Paint::Shade { top, bottom, .. } => (top.a, bottom.a),
        Paint::Radial { center, edge } => (center.a, edge.a),
        _ => (1.0, 1.0),
    }
}

/// Whether the fill needs a soft mask of its own. An item that also has
/// `fading=` wears that as a second mask, which is why its ink goes into a group.
fn has_own_alpha(style: &Style) -> bool {
    match &style.fill {
        Some(Paint::Fade(_)) => true,
        Some(paint @ (Paint::Shade { .. } | Paint::Radial { .. })) => {
            let (first, last) = gradient_alpha(paint);
            (first - last).abs() > 1e-6
        }
        _ => false,
    }
}

/// The box a `fading=` mask is fitted to: the ink box with half its larger side
/// added all round, so a stroke's half-width and a tip's barbs have mask left.
/// The group that wears the mask is clipped to the same box.
fn fading_box(bounds: ItemBounds) -> Rect {
    let width = (bounds.max.x - bounds.min.x).max(0.2);
    let height = (bounds.max.y - bounds.min.y).max(0.2);
    let margin = (0.5 * width.max(height)).max(2.0);
    Rect::new(
        bounds.min.x - margin,
        bounds.min.y - margin,
        bounds.min.x - margin + width + 2.0 * margin,
        bounds.min.y - margin + height + 2.0 * margin,
    )
}

/// The five tiles, written in IR units and clipped to one cell.
///
/// The geometry is the same as `svg::pattern_def`, with the y axis no longer
/// turned over: a PDF page has y up, so the picture inside a cell is the PGF
/// one. A tile whose ink runs over its edge gets the same extra copies the SVG
/// pattern carries, so the half a neighbour would supply is present after the
/// cell is clipped.
fn tile_stream(tile: Tile, colour: Rgba) -> Result<(Rect, f32, f32, Vec<u8>), String> {
    let mut content = Content::new();
    match tile {
        Tile::Dots => {
            let step = 3.0 * TEX_PT;
            for (x, y) in [(0.0, 0.0), (step, 0.0), (0.0, step), (step, step)] {
                tile_circle(&mut content, P::new(x, y), 0.5 * TEX_PT, colour)?;
            }
            Ok((
                Rect::new(0.0, 0.0, step, step),
                step,
                step,
                content.finish().to_vec(),
            ))
        }
        Tile::Stars => {
            let step = 3.0 * MM;
            let (c, r) = (MM, MM);
            let (red, green, blue) = components(colour)?;
            content.set_fill_rgb(red, green, blue);
            let mut first = true;
            for deg in [18.0f32, 162.0, 306.0, 90.0, 234.0] {
                let (sin, cos) = deg.to_radians().sin_cos();
                let point = P::new(c + r * cos, c + r * sin);
                if first {
                    content.move_to(point.x, point.y);
                    first = false;
                } else {
                    content.line_to(point.x, point.y);
                }
            }
            content.close_path().fill_nonzero();
            Ok((
                Rect::new(0.0, 0.0, step, step),
                step,
                step,
                content.finish().to_vec(),
            ))
        }
        Tile::Bricks => {
            let step = 4.0 * MM;
            let pen = 0.8 * TEX_PT;
            let (red, green, blue) = components(colour)?;
            content
                .set_stroke_rgb(red, green, blue)
                .set_line_width(pen)
                .set_line_cap(LineCapStyle::ButtCap);
            let joints = [
                ((0.0, MM), (4.0 * MM, MM)),
                ((0.0, 3.0 * MM), (4.0 * MM, 3.0 * MM)),
                ((MM, 0.0), (MM, MM)),
                ((3.0 * MM, MM), (3.0 * MM, 3.0 * MM)),
                ((MM, 3.0 * MM), (MM, 4.0 * MM)),
            ];
            for (dx, dy) in [(0.0, 0.0), (step, 0.0), (0.0, step), (step, step)] {
                for (a, b) in joints {
                    content.move_to(a.0 + dx, a.1 + dy);
                    content.line_to(b.0 + dx, b.1 + dy);
                }
            }
            content.stroke();
            Ok((
                Rect::new(0.0, 0.0, step, step),
                step,
                step,
                content.finish().to_vec(),
            ))
        }
        Tile::LinesLightBlue => {
            let step = 4.0 * TEX_PT;
            let wide = 100.0 * TEX_PT;
            let lower = Rgba::rgb(0.90, 0.90, 1.00);
            let upper = Rgba::rgb(0.85, 0.85, 1.00);
            // The upper band reaches half a point past the cell. The copy one
            // cell down is what puts that half point back at the bottom, which
            // is the same copy `svg::pattern_def` draws.
            for dy in [0.0, -step] {
                tile_rect(&mut content, 0.0, dy, wide, 2.5 * TEX_PT, lower)?;
                tile_rect(
                    &mut content,
                    0.0,
                    dy + 2.0 * TEX_PT,
                    wide,
                    2.5 * TEX_PT,
                    upper,
                )?;
            }
            Ok((
                Rect::new(0.0, 0.0, wide, step),
                wide,
                step,
                content.finish().to_vec(),
            ))
        }
        Tile::DotsLightSteelBlue => {
            let step = 8.0 * TEX_PT;
            let steel = Rgba::rgb(0.6875, 0.765625, 0.8671875);
            let dark = Rgba::rgb(steel.r * 0.5, steel.g * 0.5, steel.b * 0.5);
            let mix = |c: Rgba, k: f32| {
                Rgba::rgb(c.r * k + 1.0 - k, c.g * k + 1.0 - k, c.b * k + 1.0 - k)
            };
            tile_rect(&mut content, 0.0, 0.0, step, step, steel)?;
            for (x, y) in [(2.0, 1.75), (6.0, 5.75)] {
                for (lift, colour) in [(0.0, mix(dark, 0.10)), (0.5, mix(dark, 0.70))] {
                    tile_circle(
                        &mut content,
                        P::new(x * TEX_PT, (y + lift) * TEX_PT),
                        TEX_PT,
                        colour,
                    )?;
                }
            }
            Ok((
                Rect::new(0.0, 0.0, step, step),
                step,
                step,
                content.finish().to_vec(),
            ))
        }
    }
}

fn tile_rect(
    content: &mut Content,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    colour: Rgba,
) -> Result<(), String> {
    let (red, green, blue) = components(colour)?;
    content.set_fill_rgb(red, green, blue);
    content.rect(x, y, width, height).fill_nonzero();
    Ok(())
}

fn tile_circle(
    content: &mut Content,
    center: P,
    radius: f32,
    colour: Rgba,
) -> Result<(), String> {
    let (red, green, blue) = components(colour)?;
    content.set_fill_rgb(red, green, blue);
    let mut first = true;
    for (p0, c1, c2, p3) in geom::arc_cubics(center, radius, 0.0, 360.0) {
        if first {
            content.move_to(p0.x, p0.y);
            first = false;
        }
        content.cubic_to(c1.x, c1.y, c2.x, c2.y, p3.x, p3.y);
    }
    content.close_path().fill_nonzero();
    Ok(())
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

fn pdf_values_are_finite(item: &Item) -> bool {
    if !item.geometry_is_finite()
        || item
            .style()
            .is_some_and(|style| !style_values_are_finite(style))
    {
        return false;
    }
    match item {
        Item::Text { color, .. } | Item::Math { color, .. }
            if !rgba_is_finite(*color) =>
        {
            false
        }
        Item::Math { parts, .. } => parts.iter().all(|part| match part {
            MathPart::Glyph { color, .. }
            | MathPart::Rule { color, .. }
            | MathPart::Rect { color, .. }
            | MathPart::Path { color, .. } => rgba_is_finite(*color),
        }),
        Item::Clip { region, items } => {
            pdf_values_are_finite(region) && items.iter().all(pdf_values_are_finite)
        }
        _ => true,
    }
}

fn style_values_are_finite(style: &Style) -> bool {
    style.stroke.is_none_or(rgba_is_finite)
        && style.double.is_none_or(rgba_is_finite)
        && style.fill.as_ref().is_none_or(paint_values_are_finite)
        && style.fading.is_none_or(|fade| match fade {
            Fading::Side { angle, .. } => angle.is_finite(),
            Fading::Circle { solid } | Fading::Ring { solid } => solid.is_finite(),
        })
        && style.heads.start.iter().chain(&style.heads.end).all(|tip| {
            tip.ink.is_none_or(rgba_is_finite)
                && match tip.fill {
                    TipFill::Colour(color) => rgba_is_finite(color),
                    TipFill::Open | TipFill::Ink | TipFill::Path => true,
                }
        })
}

fn paint_values_are_finite(paint: &Paint) -> bool {
    match paint {
        Paint::Solid(color)
        | Paint::Ball(color)
        | Paint::Fade(color)
        | Paint::Pattern { color, .. } => rgba_is_finite(*color),
        Paint::Shade { top, bottom, angle } => {
            rgba_is_finite(*top) && rgba_is_finite(*bottom) && angle.is_finite()
        }
        Paint::Radial { center, edge } => {
            rgba_is_finite(*center) && rgba_is_finite(*edge)
        }
    }
}

fn rgba_is_finite(color: Rgba) -> bool {
    [color.r, color.g, color.b, color.a]
        .into_iter()
        .all(f32::is_finite)
}

fn span(x: f32, width: f32, anchor: Anchor) -> (f32, f32) {
    match anchor {
        Anchor::West => (x, x + width),
        Anchor::Center => (x - width * 0.5, x + width * 0.5),
        Anchor::East => (x - width, x),
    }
}

fn font_width(entry: &Entry, text: &str, size: f32) -> f32 {
    if entry.courier.is_some() {
        text.chars().count() as f32 * 0.6 * size
    } else {
        text.chars().map(|ch| entry.font.advance(ch)).sum::<f32>() * size
    }
}

fn needs_actual_text(entry: &Entry, ch: char) -> bool {
    entry
        .glyphs
        .get(&ch)
        .is_some_and(|gid| entry.chars.get(gid) != Some(&ch))
}

fn glyph_bytes(entry: &Entry, text: &str) -> Result<Vec<u8>, String> {
    if entry.courier.is_some() {
        let mut bytes = Vec::with_capacity(text.len());
        for ch in text.chars() {
            if !ch.is_ascii() {
                return Err(format!(
                    "PDF writer: {} has no glyph for `{ch}`",
                    entry.label
                ));
            }
            bytes.push(ch as u8);
        }
        return Ok(bytes);
    }
    let mut bytes = Vec::with_capacity(text.len() * 2);
    for ch in text.chars() {
        let Some(cid) = entry.cids.get(&ch) else {
            return Err(format!(
                "PDF writer: {} has no glyph for `{ch}`",
                entry.label
            ));
        };
        bytes.extend_from_slice(&cid.to_be_bytes());
    }
    Ok(bytes)
}

struct Bounds {
    min: P,
    max: P,
}

fn bounds_of(path: &geom::Path) -> Result<Bounds, String> {
    let mut min = P::new(f32::INFINITY, f32::INFINITY);
    let mut max = P::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
    let mut add = |point: P| {
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
    };
    for segment in &path.segs {
        match *segment {
            Seg::Line { a, b } => {
                add(a);
                add(b);
            }
            Seg::Cubic { p0, c1, c2, p3 } => {
                add(p0);
                add(p3);
                let roots = cubic_derivative_roots(p0.x, c1.x, c2.x, p3.x)
                    .into_iter()
                    .chain(cubic_derivative_roots(p0.y, c1.y, c2.y, p3.y));
                for t in roots {
                    if t > 0.0 && t < 1.0 {
                        add(cubic_at(p0, c1, c2, p3, t));
                    }
                }
            }
            Seg::Arc {
                center,
                r,
                from,
                sweep,
            } => {
                let at = |degrees: f32| {
                    let a = degrees.to_radians();
                    P::new(center.x + r * a.cos(), center.y + r * a.sin())
                };
                add(at(from));
                add(at(from + sweep));
                let (lo, hi) = (from.min(from + sweep), from.max(from + sweep));
                for base in [0.0f32, 90.0, 180.0, 270.0] {
                    let turn = ((lo - base) / 360.0).ceil();
                    let angle = base + turn * 360.0;
                    if angle <= hi {
                        add(at(angle));
                    }
                }
            }
        }
    }
    if !min.x.is_finite() || !max.x.is_finite() {
        return Err("PDF writer: an empty path has no area to fill".to_string());
    }
    Ok(Bounds { min, max })
}

fn cubic_at(p0: P, c1: P, c2: P, p3: P, t: f32) -> P {
    let u = 1.0 - t;
    let w0 = u * u * u;
    let w1 = 3.0 * u * u * t;
    let w2 = 3.0 * u * t * t;
    let w3 = t * t * t;
    P::new(
        w0 * p0.x + w1 * c1.x + w2 * c2.x + w3 * p3.x,
        w0 * p0.y + w1 * c1.y + w2 * c2.y + w3 * p3.y,
    )
}

fn cubic_derivative_roots(p0: f32, c1: f32, c2: f32, p3: f32) -> Vec<f32> {
    let a = -p0 + 3.0 * c1 - 3.0 * c2 + p3;
    let b = 2.0 * (p0 - 2.0 * c1 + c2);
    let c = c1 - p0;
    if a.abs() < 1e-6 {
        return if b.abs() > 1e-6 {
            vec![-c / b]
        } else {
            Vec::new()
        };
    }
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return Vec::new();
    }
    let s = disc.sqrt();
    vec![(-b - s) / (2.0 * a), (-b + s) / (2.0 * a)]
}
