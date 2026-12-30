use super::Refs;
use crate::font::{Cut, Face, Font};
use crate::ir::{Item, ProjectedMathPart};
use helixlang_ir::font::{self as fonts, math};
use pdf_writer::Finish;
use pdf_writer::types::{CidFontType, FontFlags, SystemInfo, UnicodeCmap};
use pdf_writer::{Name, Pdf, Rect, Ref, Str};
use std::collections::{BTreeMap, HashMap, btree_map};
use subsetter::GlyphRemapper;
use ttf_parser::{Face as TtfFace, GlyphId};

// Text faces borrow the document's font files. Math faces already live
// in the IR cache. Only Courier needs no file or subset.
enum Source<'a> {
    Text(Box<TtfFace<'a>>),
    Math(&'static TtfFace<'static>),
    Courier(&'static str),
}

/// One source character, resolved first in the font file and then in the subset.
struct Glyph {
    id: u16,
    encoded: Option<Encoded>,
}

#[derive(Clone, Copy)]
pub(super) struct Encoded {
    pub(super) cid: u16,
    pub(super) actual_text: bool,
}

/// One face's entry in the font table.
pub(super) struct Entry<'a> {
    pub(super) name: String,
    pub(super) reference: Ref,
    source: Source<'a>,
    /// Glyph ID to the character it stands for, in ID order.
    chars: BTreeMap<u16, char>,
    /// All source characters, including aliases sharing a glyph.
    glyphs: BTreeMap<char, Glyph>,
    /// The word an error names this face by.
    label: String,
}

impl<'a> Entry<'a> {
    fn new(source: Source<'a>, label: String) -> Self {
        Self {
            name: String::new(),
            // Assigned in first-use order after collection.
            reference: Ref::new(1),
            source,
            chars: BTreeMap::new(),
            glyphs: BTreeMap::new(),
            label,
        }
    }

    fn register(&mut self, ch: char, slot: char) -> Result<(), String> {
        let face = match &self.source {
            Source::Text(face) => face.as_ref(),
            Source::Math(face) => *face,
            Source::Courier(_) => {
                if !ch.is_ascii() {
                    return Err(format!(
                        "PDF writer: the {} supports ASCII only; `{ch}` is not ASCII",
                        self.label
                    ));
                }
                return Ok(());
            }
        };
        let gid = match self.glyphs.entry(ch) {
            btree_map::Entry::Occupied(entry) => entry.get().id,
            btree_map::Entry::Vacant(entry) => {
                let GlyphId(id) = face.glyph_index(slot).ok_or_else(|| {
                    format!(
                        "PDF writer: the {} has no glyph for `{ch}` (U+{:04X})",
                        self.label, ch as u32
                    )
                })?;
                entry.insert(Glyph { id, encoded: None });
                id
            }
        };
        // The last occurrence chooses the representative even on a cache hit.
        self.chars.insert(gid, ch);
        Ok(())
    }

    pub(super) fn encode(&self, ch: char) -> Option<Encoded> {
        self.glyphs.get(&ch)?.encoded
    }

    pub(super) fn encode_text(&self, text: &str) -> Result<(Vec<u8>, bool), String> {
        if matches!(self.source, Source::Courier(_)) {
            // Collection has already checked every character for ASCII.
            return Ok((text.as_bytes().to_vec(), false));
        }
        let mut bytes = Vec::with_capacity(text.len() * 2);
        let mut actual_text = false;
        for ch in text.chars() {
            let glyph = self.encode(ch).ok_or_else(|| {
                format!("PDF writer: {} has no glyph for `{ch}`", self.label)
            })?;
            bytes.extend_from_slice(&glyph.cid.to_be_bytes());
            actual_text |= glyph.actual_text;
        }
        Ok((bytes, actual_text))
    }
}

pub(super) struct Fonts<'a> {
    pub(super) entries: Vec<Entry<'a>>,
    text: HashMap<(Face, Cut), usize>,
    math: HashMap<math::FontId, usize>,
    pub(super) figure_font: &'a Font,
}

impl<'a> Fonts<'a> {
    pub(super) fn new(figure_font: &'a Font) -> Self {
        Self {
            entries: Vec::new(),
            text: HashMap::new(),
            math: HashMap::new(),
            figure_font,
        }
    }

    pub(super) fn collect(&mut self, item: &Item) -> Result<(), String> {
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
            Item::Math { parts, size, .. } => {
                for part in parts.projected(*size) {
                    if let ProjectedMathPart::Glyph {
                        font,
                        ch,
                        slot,
                        size,
                        ..
                    } = part
                        && size > 0.0
                    {
                        self.use_math(font, ch, slot)?;
                    }
                }
            }
            Item::Opacity { items, .. } => {
                for i in items {
                    self.collect(i)?;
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
        let index = if let Some(index) = self.index_of(face, cut) {
            index
        } else {
            let (source, label) = match face {
                Face::Mono => {
                    let base = match cut {
                        Cut::Plain => "Courier",
                        Cut::Bold => "Courier-Bold",
                        Cut::Italic => "Courier-Oblique",
                        Cut::BoldItalic => "Courier-BoldOblique",
                    };
                    (Source::Courier(base), "monospace font".to_string())
                }
                Face::Ui | Face::Serif => {
                    let parsed = fonts::file(face, self.figure_font, cut)
                        .and_then(fonts::face)
                        .ok_or("PDF writer: cannot read the embedded font")?;
                    let family = if face == Face::Ui {
                        "sans-serif"
                    } else {
                        "serif"
                    };
                    (
                        Source::Text(Box::new(parsed)),
                        format!("{family} {} face", cut_word(cut)),
                    )
                }
            };
            let index = self.entries.len();
            self.entries.push(Entry::new(source, label));
            self.text.insert((face, cut), index);
            index
        };
        for ch in text.chars() {
            self.entries[index].register(ch, ch)?;
        }
        Ok(())
    }

    fn use_math(
        &mut self,
        id: math::FontId,
        ch: char,
        slot: char,
    ) -> Result<(), String> {
        let index = if let Some(index) = self.math_index(id) {
            index
        } else {
            let face = id
                .face()
                .ok_or_else(|| format!("PDF writer: math font `{id}` not found"))?;
            let index = self.entries.len();
            self.entries
                .push(Entry::new(Source::Math(face), format!("math font `{id}`")));
            self.math.insert(id, index);
            index
        };
        self.entries[index].register(ch, slot)
    }

    pub(super) fn index_of(&self, face: Face, cut: Cut) -> Option<usize> {
        self.text.get(&(face, cut)).copied()
    }

    pub(super) fn math_index(&self, id: math::FontId) -> Option<usize> {
        self.math.get(&id).copied()
    }

    pub(super) fn write(
        &mut self,
        pdf: &mut Pdf,
        refs: &mut Refs,
    ) -> Result<(), String> {
        for (index, entry) in self.entries.iter_mut().enumerate() {
            entry.name = format!("F{}", index + 1);
            entry.reference = refs.alloc();
        }
        for entry in &mut self.entries {
            let reference = entry.reference;
            let face = match &entry.source {
                Source::Text(face) => face.as_ref(),
                Source::Math(face) => *face,
                Source::Courier(base) => {
                    pdf.type1_font(reference)
                        .base_font(Name(base.as_bytes()))
                        .encoding_predefined(Name(b"WinAnsiEncoding"))
                        .finish();
                    continue;
                }
            };

            let file = refs.alloc();
            let descriptor = refs.alloc();
            let cid = refs.alloc();
            let unicode = refs.alloc();

            let cff = face.tables().cff.is_some();
            if !cff && face.tables().glyf.is_none() {
                return Err(format!(
                    "PDF writer: {} has neither TrueType nor CFF outlines",
                    entry.label
                ));
            }
            let glyphs: Vec<u16> = entry.chars.keys().copied().collect();
            let remapper = GlyphRemapper::new_from_glyphs_sorted(&glyphs);
            let bytes = subsetter::subset(face.raw_face().data, 0, &remapper).map_err(
                |error| format!("PDF writer: failed to subset {}: {error}", entry.label),
            )?;
            if cff {
                let table = cff_table(&bytes).ok_or_else(|| {
                    format!(
                        "PDF writer: {} has no CFF table after subsetting",
                        entry.label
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
                .ascent((f32::from(face.ascender()) / upm) * 1000.0)
                .descent((f32::from(face.descender()) / upm) * 1000.0);
            if cff {
                descriptor_dict.font_file3(file);
            } else {
                descriptor_dict.font_file2(file);
            }
            if let Some(height) = face.capital_height() {
                descriptor_dict.cap_height(f32::from(height) * scale);
            }
            descriptor_dict.finish();

            let mut cmap = UnicodeCmap::new(
                Name(b"Helix-UTF16"),
                SystemInfo {
                    registry: Str(b"Adobe"),
                    ordering: Str(b"UCS"),
                    supplement: 0,
                },
            );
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
            let cid_for = |gid| {
                remapper.get(gid).ok_or_else(|| {
                    format!("PDF writer: {} lost a glyph during subsetting", entry.label)
                })
            };
            {
                let mut widths = cid_dict.widths();
                for (&gid, &ch) in &entry.chars {
                    let cid = cid_for(gid)?;
                    let advance =
                        (fonts::glyph_width(face, GlyphId(gid), ch) * 1000.0).round();
                    widths.consecutive(cid, [advance]);
                    cmap.pair(cid, ch);
                }
            }
            cid_dict.finish();
            pdf.stream(unicode, &cmap.finish()).finish();

            for (&ch, glyph) in &mut entry.glyphs {
                glyph.encoded = Some(Encoded {
                    cid: cid_for(glyph.id)?,
                    actual_text: entry.chars.get(&glyph.id) != Some(&ch),
                });
            }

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
