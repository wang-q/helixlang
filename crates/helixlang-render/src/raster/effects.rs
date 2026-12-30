//! Pattern cells and whole-item opacity ramps in logical coordinates.
use super::*;
use crate::units::{MM, PT};

impl Canvas<'_> {
    pub(super) fn faded(
        &mut self,
        shaft: &sk::Path,
        style: &Style,
        fade: Fading,
        b: Bounds,
        heads: Vec<tips::Arrowhead>,
    ) -> Result<(), String> {
        // Composite once so overlapping strokes, fills and tips share one opacity.
        let t = self.transform;
        let mut layer = sk::Pixmap::new(self.pixels.width(), self.pixels.height())
            .ok_or("PNG writer: invalid fading layer")?;
        Canvas {
            pixels: &mut layer,
            transform: t,
            mask: None,
        }
        .paint_item(shaft, style, heads)?;
        let (w, h) = b.size();
        let (w, h) = (w.max(0.2), h.max(0.2));
        let (cx, cy) = ((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
        let axis = if let Fading::Side { side, angle } = fade {
            let (x, y) = side.toward();
            let (s, c) = angle.to_radians().sin_cos();
            let (u, v) = ((x * c - y * s) * w, (x * s + y * c) * h);
            let len = u * u + v * v;
            Some((u / len, v / len))
        } else {
            None
        };
        let width = layer.width() as usize;
        for (i, p) in layer
            .data_mut()
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .enumerate()
        {
            if p[3] == 0 {
                continue;
            }
            let x = ((i % width) as f32 + 0.5 - t.tx) / t.sx - cx;
            let y = ((i / width) as f32 + 0.5 - t.ty) / t.sy - cy;
            let alpha = if let Some((u, v)) = axis {
                0.5 - x * u - y * v
            } else {
                let r = 2. * (x / w).hypot(y / h);
                match fade {
                    Fading::Circle { solid } => {
                        (1. - r) / (1. - solid).max(f32::EPSILON)
                    }
                    Fading::Ring { solid } => {
                        2. * (1. - r).min(r - solid) / (1. - solid).max(f32::EPSILON)
                    }
                    _ => unreachable!(),
                }
            }
            .clamp(0., 1.);
            for c in p {
                *c = (*c as f32 * alpha).round() as u8
            }
        }
        self.pixels.draw_pixmap(
            0,
            0,
            layer.as_ref(),
            &Default::default(),
            Transform::identity(),
            self.mask,
        );
        Ok(())
    }

    pub(super) fn pattern(
        &mut self,
        path: &sk::Path,
        rule: sk::FillRule,
        tile: Tile,
        color: Rgba,
    ) -> Result<(), String> {
        let step = match tile {
            Tile::Dots => 3. * PT,
            Tile::Stars => 3. * MM,
            Tile::Bricks => 4. * MM,
            Tile::LinesLightBlue => 4. * PT,
            Tile::DotsLightSteelBlue => 8. * PT,
        };
        let n = (step * self.transform.sx).ceil() as u32;
        if n > 8192 {
            return Err("PNG writer: pattern cell too large".into());
        }
        let mut cell =
            sk::Pixmap::new(n, n).ok_or("PNG writer: invalid pattern cell")?;
        let k = n as f32 / step;
        let t = Transform::from_scale(k, k);
        let paint = ink(color);
        let fill = |cell: &mut sk::Pixmap, p: sk::Path, c: Rgba| {
            cell.fill_path(&p, &ink(c), sk::FillRule::Winding, t, None)
        };
        match tile {
            Tile::Dots => {
                for x in [0., step] {
                    for y in [0., step] {
                        fill(
                            &mut cell,
                            PathBuilder::from_circle(x, y, 0.5 * PT).unwrap(),
                            color,
                        )
                    }
                }
            }
            Tile::Stars => {
                let mut b = PathBuilder::new();
                for (i, a) in [18f32, 162., 306., 90., 234.].into_iter().enumerate() {
                    let (s, c) = a.to_radians().sin_cos();
                    let (x, y) = (MM * (1. + c), MM * (1. + s));
                    if i == 0 {
                        b.move_to(x, y)
                    } else {
                        b.line_to(x, y)
                    }
                }
                b.close();
                fill(&mut cell, b.finish().unwrap(), color)
            }
            Tile::Bricks => {
                let mut b = PathBuilder::new();
                for (x, y, u, v) in [
                    (0., 1., 4., 1.),
                    (0., 3., 4., 3.),
                    (1., 0., 1., 1.),
                    (3., 1., 3., 3.),
                    (1., 3., 1., 4.),
                ] {
                    b.move_to(x * MM, y * MM);
                    b.line_to(u * MM, v * MM)
                }
                cell.stroke_path(
                    &b.finish().unwrap(),
                    &paint,
                    &sk::Stroke {
                        width: 0.8 * PT,
                        ..Default::default()
                    },
                    t,
                    None,
                )
            }
            Tile::LinesLightBlue => {
                let upper = Rgba::with_alpha(0.85, 0.85, 1., color.a);
                let lower = Rgba {
                    a: color.a,
                    ..tile.backdrop().unwrap()
                };
                for (y, c) in [(0., lower), (2., upper), (-2., upper)] {
                    cell.fill_rect(
                        sk::Rect::from_xywh(0., y * PT, step, 2.5 * PT).unwrap(),
                        &ink(c),
                        t,
                        None,
                    );
                }
            }
            Tile::DotsLightSteelBlue => {
                let steel = Rgba {
                    a: color.a,
                    ..tile.backdrop().unwrap()
                };
                cell.fill_rect(
                    sk::Rect::from_xywh(0., 0., step, step).unwrap(),
                    &ink(steel),
                    t,
                    None,
                );
                for (x, y) in [(2., 1.75), (6., 5.75)] {
                    for (lift, k) in [(0., 0.1), (0.5, 0.7)] {
                        let mix = |v: f32| v * 0.5 * k + 1. - k;
                        fill(
                            &mut cell,
                            PathBuilder::from_circle(x * PT, (y + lift) * PT, PT)
                                .unwrap(),
                            Rgba::with_alpha(
                                mix(steel.r),
                                mix(steel.g),
                                mix(steel.b),
                                color.a,
                            ),
                        )
                    }
                }
            }
        }
        let shader = sk::Pattern::new(
            cell.as_ref(),
            sk::SpreadMode::Repeat,
            sk::FilterQuality::Bilinear,
            1.,
            Transform::from_scale(1. / k, 1. / k),
        );
        self.pixels.fill_path(
            path,
            &sk::Paint {
                shader,
                ..Default::default()
            },
            rule,
            self.transform,
            self.mask,
        );
        Ok(())
    }
}
