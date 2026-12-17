//! Web fonts are stored in first-use order, including runs inside clips.
use crate::{Cut, Face, Font};
use std::fmt::Write;

#[derive(Default)]
pub(super) struct Fonts(Vec<(Face, Cut)>);

impl Fonts {
    pub(super) fn register(
        &mut self,
        font: &Font,
        face: Face,
        cut: Cut,
        text: &str,
    ) -> Result<String, String> {
        let file = face.svg_font(font, cut)?;
        for ch in text.chars() {
            super::glyph(&file, face, cut, ch)?;
        }
        let bytes = face.svg_bytes(font, cut);
        if !bytes.starts_with(&[0, 1, 0, 0]) && !bytes.starts_with(b"OTTO") {
            return Err(
                "SVG writer: embedding requires a standalone TTF or OTF file".into(),
            );
        }
        let id =
            if let Some(i) = self.0.iter().position(|&(f, c)| {
                (f, c) == (face, cut) || f.svg_bytes(font, c) == bytes
            }) {
                i
            } else {
                self.0.push((face, cut));
                self.0.len() - 1
            };
        Ok(format!("HxsFont{id}"))
    }

    pub(super) fn write(self, font: &Font, defs: &mut String) {
        if self.0.is_empty() {
            return;
        }
        defs.push_str("<style>\n");
        for (id, (face, cut)) in self.0.into_iter().enumerate() {
            let bytes = face.svg_bytes(font, cut);
            let mime = if bytes.starts_with(b"OTTO") {
                "otf"
            } else {
                "ttf"
            };
            let (weight, italic) = match face.file(font, cut) {
                Some(f) if !f.is_builtin() => (f.weight(), f.is_italic()),
                _ => (if cut.bold() { 700 } else { 400 }, cut.italic()),
            };
            let style = if italic { "italic" } else { "normal" };
            write!(
                defs,
                "@font-face{{font-family:HxsFont{id};font-weight:{weight};\
                 font-style:{style};src:url(data:font/{mime};base64,"
            )
            .unwrap();
            base64(bytes, defs);
            defs.push_str(")}\n");
        }
        defs.push_str("</style>\n");
    }
}

// RFC 4648 standard alphabet, with padding and no line breaks in the URL.
fn base64(bytes: &[u8], out: &mut String) {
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
