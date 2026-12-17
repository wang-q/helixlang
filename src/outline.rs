//! Shared glyph paths in font units, with SVG's downward y axis.
use crate::{
    Cut, Face, Font,
    ir::Item,
    svg::{fmt, span},
};
use std::{collections::HashMap, fmt::Write};
use ttf_parser::OutlineBuilder;

#[derive(Default)]
struct Path(String);
impl OutlineBuilder for Path {
    fn move_to(&mut self, x: f32, y: f32) {
        write!(self.0, "M{x} {}", -y).unwrap();
    }
    fn line_to(&mut self, x: f32, y: f32) {
        write!(self.0, "L{x} {}", -y).unwrap();
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        write!(self.0, "Q{a} {} {x} {}", -b, -y).unwrap();
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        write!(self.0, "C{a} {} {c} {} {x} {}", -b, -d, -y).unwrap();
    }
    fn close(&mut self) {
        self.0.push('Z');
    }
}

fn mono(cut: Cut) -> &'static [u8] {
    match cut {
        Cut::Plain => include_bytes!("../assets/fonts/HxsMono-ascii.ttf"),
        Cut::Bold => include_bytes!("../assets/fonts/HxsMono-ascii-bold.ttf"),
        Cut::Italic => include_bytes!("../assets/fonts/HxsMono-ascii-italic.ttf"),
        Cut::BoldItalic => {
            include_bytes!("../assets/fonts/HxsMono-ascii-bold-italic.ttf")
        }
    }
}

#[derive(Default)]
pub(crate) struct Outlines {
    ids: HashMap<(Face, Cut, u16), usize>,
    pub(crate) defs: String,
}

impl Outlines {
    pub(crate) fn write(
        &mut self,
        out: &mut String,
        item: &Item,
        font: &Font,
        turn: &str,
    ) -> Result<(), String> {
        let Item::Text {
            pos,
            anchor,
            text,
            size,
            color,
            face,
            cut,
            text_length,
            ..
        } = item
        else {
            unreachable!()
        };
        let file = match face.file(font, *cut) {
            Some(f) => f.face(),
            None => ttf_parser::Face::parse(mono(*cut), 0).ok(),
        }
        .ok_or_else(|| format!("SVG writer: cannot read {face:?} {cut:?} font"))?;
        let upm = f32::from(file.units_per_em());
        let scale = size / upm;
        let count = text.chars().count();
        let natural = face.width(font, *cut, text, *size);
        let target = text_length.filter(|_| count > 1);
        let gap = target.map_or(0., |w| (w - natural) / (count - 1) as f32);
        let (start, _) = span(pos.x, target.unwrap_or(natural), *anchor);
        let mut em = 0.;
        writeln!(out, r#"<g fill="{}"{turn}>"#, color.hex()).unwrap();
        for (i, ch) in text.chars().enumerate() {
            let glyph = file.glyph_index(ch).filter(|id| id.0 != 0).ok_or_else(|| {
                format!(
                    "SVG writer: the {face:?} {cut:?} face has no glyph for `{ch}` (U+{:04X})",
                    ch as u32
                )
            })?;
            if !ch.is_whitespace() {
                let key = (*face, *cut, glyph.0);
                let id = if let Some(&id) = self.ids.get(&key) {
                    id
                } else {
                    let mut path = Path::default();
                    file.outline_glyph(glyph, &mut path).ok_or_else(|| {
                        format!(
                            "SVG writer: no outline for `{ch}` (U+{:04X})",
                            ch as u32
                        )
                    })?;
                    let id = self.ids.len();
                    self.ids.insert(key, id);
                    writeln!(self.defs, r#"<path id="glyph{id}" d="{}"/>"#, path.0)
                        .unwrap();
                    id
                };
                let x = start + em * size + i as f32 * gap;
                writeln!(
                    out,
                    r##"<use xlink:href="#glyph{id}" transform="translate({} {}) scale({scale})"/>"##,
                    fmt(x), fmt(-pos.y)
                ).unwrap();
            }
            em +=
                if *face == Face::Mono {
                    face.advance(font, ch)
                } else {
                    f32::from(file.glyph_hor_advance(glyph).ok_or_else(|| {
                        format!("SVG writer: missing advance for `{ch}`")
                    })?) / upm
                };
        }
        out.push_str("</g>\n");
        Ok(())
    }
}
