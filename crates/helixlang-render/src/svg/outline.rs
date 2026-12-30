//! Shared glyph paths in font units, with SVG's downward y axis.
use crate::{
    Cut, Face, Font,
    ir::{Item, TextPlacement},
    svg::fmt,
};
use helixlang_ir::font as fonts;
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
        placed: &TextPlacement<'_>,
    ) -> Result<(), String> {
        let Item::Text {
            size,
            color,
            face,
            cut,
            ..
        } = item
        else {
            unreachable!()
        };
        let file = fonts::outline_font(*face, font, *cut)
            .map_err(|e| format!("SVG writer: {e}"))?;
        let scale = size / f32::from(file.units_per_em());
        writeln!(out, r#"<g fill="{}"{turn}>"#, color.hex()).unwrap();
        for (ch, pos) in placed.positions() {
            let glyph = crate::svg::glyph(&file, *face, *cut, ch)?;
            if file.glyph_hor_advance(glyph).is_none() {
                return Err(format!("SVG writer: missing advance for `{ch}`"));
            }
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
                writeln!(
                    out,
                    r##"<use xlink:href="#glyph{id}" transform="translate({} {}) scale({scale})"/>"##,
                    fmt(pos.x), fmt(-pos.y)
                ).unwrap();
            }
        }
        out.push_str("</g>\n");
        Ok(())
    }
}
