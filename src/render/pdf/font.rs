use super::Refs;
use crate::font::{Cut, Face, Font};
use crate::ir::{Item, MathDraw};
use helixlang_figure::font as fonts;
use helixlang_figure::math_font as math;
use pdf_writer::Finish;
use pdf_writer::types::{CidFontType, FontFlags, SystemInfo, UnicodeCmap};
use pdf_writer::{Name, Pdf, Rect, Ref, Str};
use std::collections::BTreeMap;
use subsetter::GlyphRemapper;

/// One face's entry in the font table.
pub(super) struct Entry {
    pub(super) name: String,
    pub(super) reference: Ref,
    font: Font,
    /// The base-14 name when this face is not embedded (mono only).
    courier: Option<&'static str>,
    /// Glyph ID to the character it stands for, in ID order.
    pub(super) chars: BTreeMap<u16, char>,
    /// All source characters, including aliases sharing a glyph.
    glyphs: BTreeMap<char, u16>,
    /// Character to its CID in the subset font, filled in `write`.
    pub(super) cids: BTreeMap<char, u16>,
    /// The word an error names this face by.
    label: String,
}

pub(super) struct Fonts {
    pub(super) entries: Vec<Entry>,
    keys: BTreeMap<String, usize>,
    /// The face `Ui` and `Cut::Plain` are set in, and the one a run's half
    /// height is measured in whatever its cut.
    pub(super) figure_font: Font,
    /// Parsed math faces, by the name the math engine gave them.
    math_faces: BTreeMap<String, Font>,
}

impl Fonts {
    pub(super) fn new(figure_font: &Font) -> Self {
        Self {
            entries: Vec::new(),
            keys: BTreeMap::new(),
            figure_font: figure_font.clone(),
            math_faces: BTreeMap::new(),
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
                for part in &parts.items {
                    if let MathDraw::Glyph {
                        font,
                        char_code,
                        scale,
                        ..
                    } = part
                        && *scale as f32 * *size > 0.0
                    {
                        self.use_math(
                            font.as_str(),
                            math::katex_ttf_glyph_char(*font, *char_code),
                        )?;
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
        let key = format!("{face:?}/{cut:?}");
        let font = fonts::file(face, &self.figure_font, cut)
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
                let gid = fonts::face(&entry.font)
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
            let bytes = math::font_data(face_name).ok_or_else(|| {
                format!("PDF writer: math font `{face_name}` not found")
            })?;
            let font = Font::from_bytes(bytes).map_err(|error| {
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
        let gid = fonts::face(&entry.font)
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

    pub(super) fn index_of(&self, face: Face, cut: Cut) -> Option<usize> {
        self.keys.get(&format!("{face:?}/{cut:?}")).copied()
    }

    pub(super) fn math_index(&self, face_name: &str) -> Option<usize> {
        self.keys.get(&format!("math/{face_name}")).copied()
    }

    pub(super) fn write(
        &mut self,
        pdf: &mut Pdf,
        refs: &mut Refs,
    ) -> Result<(), String> {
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

            let face = fonts::face(&self.entries[index].font).ok_or_else(|| {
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
                subsetter::subset(fonts::bytes(&self.entries[index].font), 0, &remapper)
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

pub(super) fn font_width(entry: &Entry, text: &str, size: f32) -> f32 {
    if entry.courier.is_some() {
        text.chars().count() as f32 * 0.6 * size
    } else {
        text.chars().map(|ch| entry.font.advance(ch)).sum::<f32>() * size
    }
}

pub(super) fn needs_actual_text(entry: &Entry, ch: char) -> bool {
    entry
        .glyphs
        .get(&ch)
        .is_some_and(|gid| entry.chars.get(gid) != Some(&ch))
}

pub(super) fn glyph_bytes(entry: &Entry, text: &str) -> Result<Vec<u8>, String> {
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
