//! Web fonts are stored in first-use order, including runs inside clips.
use crate::{Cut, Face, Font};
use helixlang_figure::font as fonts;
use std::fmt::Write;

#[derive(Default)]
pub(super) struct Fonts {
    files: Vec<(Face, Cut)>,
    pub(super) subsets: Option<Vec<std::collections::BTreeMap<char, u16>>>,
}

impl Fonts {
    pub(super) fn register(
        &mut self,
        font: &Font,
        face: Face,
        cut: Cut,
        text: &str,
    ) -> Result<String, String> {
        let file = fonts::svg_font(face, font, cut)?;

        let bytes = fonts::svg_bytes(face, font, cut);
        if !bytes.starts_with(&[0, 1, 0, 0]) && !bytes.starts_with(b"OTTO") {
            return Err(
                "SVG writer: embedding requires a standalone TTF or OTF file".into(),
            );
        }
        let id = if let Some(i) = self.files.iter().position(|&(f, c)| {
            (f, c) == (face, cut) || fonts::svg_bytes(f, font, c) == bytes
        }) {
            i
        } else {
            self.files.push((face, cut));
            self.files.len() - 1
        };
        if let Some(ref mut maps) = self.subsets {
            maps.resize_with(self.files.len(), Default::default);
        }
        for ch in text.chars() {
            let gid = super::glyph(&file, face, cut, ch)?;
            if let Some(ref mut maps) = self.subsets {
                maps[id].insert(ch, gid.0);
            }
        }
        Ok(format!("HxsFont{id}"))
    }

    pub(super) fn write(self, font: &Font, defs: &mut String) -> Result<(), String> {
        if self.files.is_empty() {
            return Ok(());
        }
        defs.push_str("<style>\n");
        for (id, (face, cut)) in self.files.into_iter().enumerate() {
            let bytes = fonts::svg_bytes(face, font, cut);
            let mime = if bytes.starts_with(b"OTTO") {
                "otf"
            } else {
                "ttf"
            };
            let (weight, italic) = match fonts::file(face, font, cut) {
                Some(f) if !fonts::is_builtin(f) => {
                    (fonts::weight(f), fonts::is_italic(f))
                }
                _ => (if cut.bold() { 700 } else { 400 }, cut.italic()),
            };
            let style = if italic { "italic" } else { "normal" };
            write!(
                defs,
                "@font-face{{font-family:HxsFont{id};font-weight:{weight};\
                 font-style:{style};src:url(data:font/{mime};base64,"
            )
            .unwrap();
            if let Some(ref maps) = self.subsets {
                base64(&super::subset::subset(bytes, &maps[id], weight)?, defs);
            } else {
                base64(bytes, defs);
            }
            defs.push_str(")}\n");
        }
        defs.push_str("</style>\n");
        Ok(())
    }
}

// RFC 4648 standard alphabet, with padding and no line breaks in the URL.
pub(super) fn base64(bytes: &[u8], out: &mut String) {
    const ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    out.reserve(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut padded = [0; 4];
        padded[1..=chunk.len()].copy_from_slice(chunk);
        let bits = u32::from_be_bytes(padded);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            out.push(if i > chunk.len() {
                '='
            } else {
                ALPHABET[((bits >> shift) & 63) as usize] as char
            });
        }
    }
}

#[test]
fn base64_padding_and_alphabet() {
    for (bytes, expected) in [
        (b"f".as_slice(), "Zg=="),
        (b"fo", "Zm8="),
        (b"foobar", "Zm9vYmFy"),
        (&[251, 255, 255], "+///"),
    ] {
        let mut out = String::new();
        base64(bytes, &mut out);
        assert_eq!(out, expected);
    }
}
