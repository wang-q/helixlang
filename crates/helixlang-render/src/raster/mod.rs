//! Shared pixel drawing for bitmap layers, vector exports and terminal previews.
use super::{FADE_SOLID, ball_stops, span};
use crate::{Font, geom, ir::*, tips, tips::Placed};
use helixlang_ir::font as fonts;
use tiny_skia::{self as sk, PathBuilder, Transform};

mod effects;
mod layers;
pub(super) use layers::paint;
mod scatter;
pub use layers::{Layer, Raster, rasterize};
pub(super) use scatter::paint as paint_scatter;

use helixlang_geometry::scatter::MAX_PIXELS;

fn ink(c: Rgba) -> sk::Paint<'static> {
    let mut paint = sk::Paint::default();
    let byte = |x: f32| (x.clamp(0., 1.) * 255.).round() as u8;
    paint.set_color_rgba8(byte(c.r), byte(c.g), byte(c.b), byte(c.a));
    paint
}
fn rule(rule: FillRule) -> sk::FillRule {
    match rule {
        FillRule::EvenOdd => sk::FillRule::EvenOdd,
        FillRule::NonZero => sk::FillRule::Winding,
    }
}

fn path(item: &Item) -> Result<sk::Path, String> {
    let mut b = PathBuilder::new();
    if let Item::Path { subpaths, .. } = item {
        for sub in subpaths {
            b.move_to(sub.start.x, sub.start.y);
            for seg in &sub.segs {
                match *seg {
                    Seg::Line(p) => b.line_to(p.x, p.y),
                    Seg::Curve { c1, c2, to } => {
                        b.cubic_to(c1.x, c1.y, c2.x, c2.y, to.x, to.y)
                    }
                }
            }
            if sub.closed {
                b.close()
            }
        }
    } else {
        return trace(&geom::resolve(item).ok_or("PNG writer: missing geometry")?);
    }
    b.finish().ok_or_else(|| "PNG writer: empty path".into())
}

fn trace(g: &geom::Path) -> Result<sk::Path, String> {
    let mut b = PathBuilder::new();
    for (i, seg) in g.segs.iter().enumerate() {
        match *seg {
            geom::Seg::Line { a, b: p } => {
                if i == 0 {
                    b.move_to(a.x, a.y)
                }
                b.line_to(p.x, p.y)
            }
            geom::Seg::Cubic { p0, c1, c2, p3 } => {
                if i == 0 {
                    b.move_to(p0.x, p0.y)
                }
                b.cubic_to(c1.x, c1.y, c2.x, c2.y, p3.x, p3.y)
            }
            geom::Seg::Arc {
                center,
                r,
                from,
                sweep,
            } => {
                for (j, (a, c, d, p)) in geom::arc_cubics(center, r, from, sweep)
                    .into_iter()
                    .enumerate()
                {
                    if i == 0 && j == 0 {
                        b.move_to(a.x, a.y)
                    }
                    b.cubic_to(c.x, c.y, d.x, d.y, p.x, p.y)
                }
            }
        }
    }
    if g.closed {
        b.close()
    }
    b.finish().ok_or_else(|| "PNG writer: empty path".into())
}

struct Canvas<'a> {
    pixels: &'a mut sk::Pixmap,
    transform: Transform,
    mask: Option<&'a sk::Mask>,
}
impl Canvas<'_> {
    fn markers(
        &mut self,
        batch: &crate::ir::Markers,
        font: &Font,
        clip: super::ClipBounds,
    ) -> Result<(), String> {
        for path in clip.paths(batch, font) {
            self.draw(&[path], font, clip)?;
        }
        Ok(())
    }

    fn draw(
        &mut self,
        items: &[Item],
        font: &Font,
        clip: super::ClipBounds,
    ) -> Result<(), String> {
        let t = self.transform;
        for item in items {
            match item {
                Item::Markers(batch) => self.markers(batch, font, clip)?,
                Item::Opacity { items, opacity, .. } => {
                    let mut buffer =
                        sk::Pixmap::new(self.pixels.width(), self.pixels.height())
                            .ok_or("Invalid group dimensions")?;
                    Canvas {
                        pixels: &mut buffer,
                        transform: t,
                        mask: None,
                    }
                    .draw(items, font, clip)?;
                    self.pixels.draw_pixmap(
                        0,
                        0,
                        buffer.as_ref(),
                        &sk::PixmapPaint {
                            opacity: *opacity,
                            ..Default::default()
                        },
                        Transform::identity(),
                        self.mask,
                    );
                }
                Item::Clip { region, items } => {
                    let p = path(region)?;
                    let r =
                        rule(region.style().ok_or("PNG writer: invalid clip")?.fillrule);
                    let mask = if let Some(parent) = self.mask {
                        let mut mask = parent.clone();
                        mask.intersect_path(&p, r, true, t);
                        mask
                    } else {
                        let mut mask =
                            sk::Mask::new(self.pixels.width(), self.pixels.height())
                                .ok_or("PNG writer: invalid mask")?;
                        mask.fill_path(&p, r, true, t);
                        mask
                    };
                    Canvas {
                        pixels: self.pixels,
                        transform: t,
                        mask: Some(&mask),
                    }
                    .draw(
                        items,
                        font,
                        clip.within(item, font, 1. / t.sx.abs().min(t.sy.abs())),
                    )?;
                }
                Item::Point { .. } => {
                    if let Some((pos, c)) = item.dot() {
                        let p = PathBuilder::from_circle(pos.x, pos.y, Item::DOT_RADIUS)
                            .ok_or("PNG writer: invalid dot")?;
                        self.fill(&p, c, t)
                    }
                }
                Item::Text { color, .. } if color.a == 0. => {}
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
                    let metrics = fonts::metrics_font(*face, font, *cut)
                        .map_err(|e| format!("PNG writer: {e}"))?;
                    let file = fonts::outline_font(*face, font, *cut)
                        .map_err(|e| format!("PNG writer: {e}"))?;
                    let natural = face.width(font, *cut, text, *size);
                    let n = text.chars().count();
                    let target = text_length.filter(|_| n > 1);
                    let gap = target.map_or(0., |w| (w - natural) / (n - 1) as f32);
                    let (left, right) = span(pos.x, target.unwrap_or(natural), *anchor);
                    let turn = t.pre_rotate_at(
                        *rotate,
                        (left + right) * 0.5,
                        pos.y + face.half(font) * size,
                    );
                    let mut x = left;
                    for ch in text.chars() {
                        let id = self.glyph(
                            &file,
                            ch,
                            *size,
                            *color,
                            turn.pre_translate(x, pos.y),
                        )?;
                        let advance = if *face == crate::Face::Mono {
                            face.advance(font, ch)
                        } else {
                            f32::from(
                                metrics
                                    .glyph_hor_advance(id)
                                    .ok_or("PNG writer: missing advance")?,
                            ) / f32::from(file.units_per_em())
                        };
                        x += advance * size + gap;
                    }
                }
                Item::Math {
                    pos,
                    anchor,
                    rotate,
                    metrics,
                    parts,
                    size,
                    ..
                } => {
                    if *size <= 0. {
                        continue;
                    }
                    let placed = metrics.place(*pos, *anchor);
                    let turn = t
                        .pre_rotate_at(*rotate, placed.center.x, placed.center.y)
                        .pre_translate(placed.origin.x, placed.origin.y);
                    for part in parts.pixels(*size) {
                        self.math_part(&part, turn)?
                    }
                }
                _ => {
                    let style = item.style().ok_or("PNG writer: unknown item")?;
                    if let Some(fade) = style.fading
                        && let Some(bounds) = crate::bounds::item_bounds(item, font)
                    {
                        self.faded(item, style, fade, bounds)?;
                    } else {
                        self.paint_item(item, style)?;
                    }
                }
            }
        }
        Ok(())
    }
    fn paint_item(&mut self, item: &Item, style: &Style) -> Result<(), String> {
        if style.arrow == Arrow::No {
            return self.shape(&path(item)?, style);
        }
        let geometry = geom::resolve(item).ok_or("PNG writer: invalid arrow path")?;
        let shaft = if matches!(item, Item::Path { .. }) {
            path(item)?
        } else {
            trace(&geometry)?
        };
        self.shape(&shaft, style)?;
        for head in tips::arrowheads(&geometry, style) {
            self.arrowhead(head)?;
        }
        Ok(())
    }

    fn arrowhead(&mut self, tip: tips::Arrowhead) -> Result<(), String> {
        let mut b = PathBuilder::new();
        for cmd in tip.commands {
            match cmd {
                Placed::Move(p) => b.move_to(p.x, p.y),
                Placed::Line(p) => b.line_to(p.x, p.y),
                Placed::Curve(a, d, p) => b.cubic_to(a.x, a.y, d.x, d.y, p.x, p.y),
                Placed::Close => b.close(),
            }
        }
        let path = b.finish().ok_or("PNG writer: invalid arrow")?;
        if let Some(fill) = tip.fill {
            self.fill(&path, fill, self.transform);
        }
        if let Some(pen) = tip.stroke {
            self.stroke(&path, &pen, self.transform)?;
        }
        Ok(())
    }

    fn shape(&mut self, p: &sk::Path, style: &Style) -> Result<(), String> {
        for pass in style.paint_passes() {
            if let Some(Paint::Pattern { tile, color }) = pass.fill {
                self.pattern(p, rule(pass.fillrule), tile, color)?;
            } else if let Some(fill) = pass.fill {
                self.pixels.fill_path(
                    p,
                    &fill_paint(fill, p)?,
                    rule(pass.fillrule),
                    self.transform,
                    self.mask,
                );
            }
            if let Some(pen) = pass.stroke {
                self.stroke(p, &pen, self.transform)?;
            }
        }
        Ok(())
    }

    fn stroke(&mut self, p: &sk::Path, s: &Stroke, t: Transform) -> Result<(), String> {
        let pen = sk::Stroke {
            width: s.width,
            line_cap: match s.cap {
                Cap::Butt => sk::LineCap::Butt,
                Cap::Round => sk::LineCap::Round,
                Cap::Rect => sk::LineCap::Square,
            },
            line_join: match s.join {
                Join::Miter => sk::LineJoin::Miter,
                Join::Round => sk::LineJoin::Round,
                Join::Bevel => sk::LineJoin::Bevel,
            },
            miter_limit: s.miterlimit,
            dash: s
                .dash
                .map(|d| {
                    sk::StrokeDash::new(d.parts().to_vec(), s.dashphase)
                        .ok_or("PNG writer: invalid dash")
                })
                .transpose()?,
        };
        if pen.width > 0. {
            self.pixels
                .stroke_path(p, &ink(s.color), &pen, t, self.mask);
        }
        Ok(())
    }

    fn fill(&mut self, p: &sk::Path, c: Rgba, t: Transform) {
        self.pixels
            .fill_path(p, &ink(c), sk::FillRule::Winding, t, self.mask)
    }
    fn glyph(
        &mut self,
        file: &ttf_parser::Face<'_>,
        ch: char,
        size: f32,
        c: Rgba,
        t: Transform,
    ) -> Result<ttf_parser::GlyphId, String> {
        let id = file
            .glyph_index(ch)
            .filter(|id| id.0 != 0)
            .ok_or_else(|| format!("PNG writer: missing glyph for {ch}"))?;
        if !ch.is_whitespace() {
            let mut outline = Outline(PathBuilder::new());
            file.outline_glyph(id, &mut outline)
                .ok_or_else(|| format!("PNG writer: missing outline for {ch}"))?;
            let scale = size / f32::from(file.units_per_em());
            self.fill(
                &outline.0.finish().ok_or("PNG writer: empty glyph")?,
                c,
                t.pre_scale(scale, scale),
            );
        }
        Ok(id)
    }
    fn math_part(&mut self, part: &MathPart, t: Transform) -> Result<(), String> {
        match part {
            MathPart::Glyph {
                at,
                size,
                face,
                ch,
                color,
            } => {
                if *size <= 0. {
                    return Ok(());
                }
                let font = helixlang_ir::math_font::font_face(face)
                    .ok_or_else(|| format!("PNG writer: missing math font {face}"))?;
                self.glyph(font, *ch, *size, *color, t.pre_translate(at.x, at.y))?;
            }
            MathPart::Rule {
                at,
                width,
                thickness,
                color,
                dashed,
            } => {
                if *dashed {
                    let dash = MathDraw::DASH_FACTOR * thickness;
                    let pattern = sk::StrokeDash::new(vec![dash, dash], 0.)
                        .ok_or("PNG writer: invalid formula dash length")?;
                    let mut path = PathBuilder::new();
                    path.move_to(at.x, at.y);
                    path.line_to(at.x + width, at.y);
                    self.pixels.stroke_path(
                        &path.finish().ok_or("PNG writer: invalid rule")?,
                        &ink(*color),
                        &sk::Stroke {
                            width: *thickness,
                            dash: Some(pattern),
                            ..Default::default()
                        },
                        t,
                        self.mask,
                    );
                    return Ok(());
                }
                let rect = sk::Rect::from_xywh(
                    at.x,
                    at.y - thickness * 0.5,
                    *width,
                    *thickness,
                )
                .ok_or("PNG writer: invalid rule")?;
                self.pixels.fill_rect(rect, &ink(*color), t, self.mask);
            }
            MathPart::Rect { at, size, color } => {
                let rect = sk::Rect::from_xywh(at.x, at.y, size.x, size.y)
                    .ok_or("PNG writer: invalid rectangle")?;
                self.pixels.fill_rect(rect, &ink(*color), t, self.mask);
            }
            MathPart::Path {
                cmds,
                fill,
                width,
                color,
            } => {
                let mut b = PathBuilder::new();
                for cmd in cmds {
                    match *cmd {
                        PathCmd::Move(p) => b.move_to(p.x, p.y),
                        PathCmd::Line(p) => b.line_to(p.x, p.y),
                        PathCmd::Quad(a, p) => b.quad_to(a.x, a.y, p.x, p.y),
                        PathCmd::Cubic(a, d, p) => {
                            b.cubic_to(a.x, a.y, d.x, d.y, p.x, p.y)
                        }
                        PathCmd::Close => b.close(),
                    }
                }
                let p = b.finish().ok_or("PNG writer: empty formula path")?;
                if *fill {
                    self.fill(&p, *color, t)
                } else {
                    self.stroke(&p, &MathDraw::outline_stroke(*color, *width), t)?;
                }
            }
        }
        Ok(())
    }
}
struct Outline(PathBuilder);
impl ttf_parser::OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y)
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y)
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.quad_to(a, b, x, y)
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.cubic_to(a, b, c, d, x, y)
    }
    fn close(&mut self) {
        self.0.close()
    }
}

fn fill_paint(fill: Paint, path: &sk::Path) -> Result<sk::Paint<'static>, String> {
    use sk::{GradientStop, Point, SpreadMode};
    let bounds = path
        .compute_tight_bounds()
        .ok_or("PNG writer: invalid fill bounds")?;
    let t = Transform::from_row(
        bounds.width(),
        0.,
        0.,
        bounds.height(),
        bounds.left(),
        bounds.top(),
    );
    let stops = |a: Rgba, b: Rgba| -> Result<Vec<GradientStop>, String> {
        let color = |c: Rgba| {
            sk::Color::from_rgba(c.r, c.g, c.b, c.a)
                .ok_or("PNG writer: invalid gradient color")
        };
        Ok(vec![
            GradientStop::new(0., color(a)?),
            GradientStop::new(1., color(b)?),
        ])
    };
    let shader = match fill {
        Paint::Solid(c) => return Ok(ink(c)),
        Paint::Shade { top, bottom, angle } => {
            let (sin, cos) = angle.to_radians().sin_cos();
            let r = 0.5 * (sin.abs() + cos.abs());
            sk::LinearGradient::new(
                Point::from_xy(0.5 - r * sin, 0.5 + r * cos),
                Point::from_xy(0.5 + r * sin, 0.5 - r * cos),
                stops(top, bottom)?,
                SpreadMode::Pad,
                t,
            )
        }
        Paint::Radial { center, edge } => {
            let mid = Point::from_xy(0.5, 0.5);
            sk::RadialGradient::new(
                mid,
                0.,
                mid,
                0.5,
                stops(center, edge)?,
                SpreadMode::Pad,
                t,
            )
        }
        Paint::Ball(c) | Paint::Fade(c) => {
            let mid = Point::from_xy(0.5, 0.5);
            let (focus, radius, colors) = if matches!(fill, Paint::Ball(_)) {
                (Point::from_xy(0.3, 0.7), 1., ball_stops(c).to_vec())
            } else {
                (
                    mid,
                    0.5,
                    vec![(0., c), (FADE_SOLID, c), (1., Rgba { a: 0., ..c })],
                )
            };
            let stops = colors
                .into_iter()
                .map(|(at, c)| {
                    sk::Color::from_rgba(c.r, c.g, c.b, c.a)
                        .map(|v| GradientStop::new(at, v))
                        .ok_or("PNG writer: invalid gradient")
                })
                .collect::<Result<Vec<_>, _>>()?;
            sk::RadialGradient::new(focus, 0., mid, radius, stops, SpreadMode::Pad, t)
        }
        Paint::Pattern { .. } => unreachable!(),
    }
    .ok_or("PNG writer: invalid gradient")?;
    Ok(sk::Paint {
        shader,
        ..Default::default()
    })
}
