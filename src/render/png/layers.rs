use super::*;
/// Draw layers in order using the figure bounds and font.
pub fn render(fig: &Figure, scale: u32, layers: &[Layer]) -> Result<Vec<u8>, String> {
    paint(fig, fig.bounds, scale, layers, false)?
        .pixels
        .encode_png()
        .map_err(|e| e.to_string())
}

/// A transparent image positioned in logical figure coordinates.
pub struct Raster {
    pub(crate) bounds: Bounds,
    pub(crate) pixels: sk::Pixmap,
}

/// Render a region for reuse in vector documents. The figure supplies the font.
pub fn rasterize(
    fig: &Figure,
    bounds: Bounds,
    scale: u32,
    layers: &[Layer],
) -> Result<Raster, String> {
    paint(fig, bounds, scale, layers, true)
}
fn paint(
    fig: &Figure,
    bounds: Bounds,
    scale: u32,
    layers: &[Layer],
    fit: bool,
) -> Result<Raster, String> {
    let (w, h) = bounds.size();
    let s = scale as f32;
    let (width, height) = ((w * s).ceil() as u32, (h * s).ceil() as u32);
    if !bounds.is_finite()
        || width == 0
        || height == 0
        || u64::from(width) * u64::from(height) > 64 * 1024 * 1024
    {
        return Err(
            "PNG writer: invalid dimensions or image exceeds 64 megapixels".into(),
        );
    }
    let mut pixels =
        sk::Pixmap::new(width, height).ok_or("PNG writer: invalid canvas")?;
    let (sx, sy) = if fit {
        (width as f32 / w, height as f32 / h)
    } else {
        (s, s)
    };
    let transform =
        Transform::from_row(sx, 0., 0., -sy, -sx * bounds.min.x, sy * bounds.max.y);
    for layer in layers {
        layer.draw(&mut pixels, transform, fig)?;
    }
    Ok(Raster { bounds, pixels })
}
/// Borrowed data in figure coordinates. Layers are painted from back to front.
pub enum Layer<'a> {
    /// Composite into transparent pixels first, then apply opacity once.
    Group {
        opacity: f32,
        layers: &'a [Layer<'a>],
    },
    /// Ordinary IR, including nested clips.
    Items(&'a [Item]),
    /// Unpremultiplied RGBA8 rows, top first, sampled by nearest neighbour.
    Raster {
        bounds: Bounds,
        width: u32,
        height: u32,
        rgba: &'a [u8],
    },
    /// Filled circles in input order with an optional rectangular clip.
    Points {
        centers: &'a [P],
        radius: f32,
        color: Rgba,
        clip: Option<Bounds>,
    },
}
fn rect(b: Bounds) -> Result<sk::Rect, String> {
    sk::Rect::from_ltrb(b.min.x, b.min.y, b.max.x, b.max.y)
        .filter(|r| r.width() > 0. && r.height() > 0. && b.is_finite())
        .ok_or_else(|| "PNG writer: invalid layer bounds".into())
}
impl Layer<'_> {
    fn draw(
        &self,
        pixels: &mut sk::Pixmap,
        t: Transform,
        fig: &Figure,
    ) -> Result<(), String> {
        match *self {
            Self::Group { opacity, layers } => {
                if !(0.0..=1.0).contains(&opacity) {
                    return Err("Group opacity must be in [0, 1]".into());
                }
                let mut isolated = sk::Pixmap::new(pixels.width(), pixels.height())
                    .ok_or("Invalid group dimensions")?;
                for layer in layers {
                    layer.draw(&mut isolated, t, fig)?;
                }
                pixels.draw_pixmap(
                    0,
                    0,
                    isolated.as_ref(),
                    &sk::PixmapPaint {
                        opacity,
                        ..Default::default()
                    },
                    Transform::identity(),
                    None,
                );
            }
            Self::Items(items) => {
                if !items.iter().all(Item::geometry_is_finite) {
                    return Err("PNG writer: non-finite geometry".into());
                }
                Canvas {
                    pixels,
                    transform: t,
                    mask: None,
                }
                .draw(items, &fig.font)?;
            }
            Self::Raster {
                bounds,
                width,
                height,
                rgba,
            } => {
                let r = rect(bounds)?;
                let len = u64::from(width) * u64::from(height);
                if len == 0 || len > 64 * 1024 * 1024 || rgba.len() != len as usize * 4 {
                    return Err("PNG writer: invalid raster size or RGBA length".into());
                }
                let mut image = sk::Pixmap::new(width, height)
                    .ok_or("PNG writer: invalid raster")?;
                for (p, c) in image.pixels_mut().iter_mut().zip(rgba.as_chunks::<4>().0)
                {
                    *p = sk::ColorU8::from_rgba(c[0], c[1], c[2], c[3]).premultiply();
                }
                let map = t
                    .pre_translate(bounds.min.x, bounds.max.y)
                    .pre_scale(r.width() / width as f32, -r.height() / height as f32);
                pixels.draw_pixmap(
                    0,
                    0,
                    image.as_ref(),
                    &sk::PixmapPaint::default(),
                    map,
                    None,
                );
            }
            Self::Points {
                centers,
                radius,
                color,
                clip,
            } => {
                if !radius.is_finite()
                    || radius <= 0.
                    || !centers.iter().all(|p| p.is_finite())
                {
                    return Err("PNG writer: invalid point radius or position".into());
                }
                let mask = if let Some(b) = clip {
                    let mut mask = sk::Mask::new(pixels.width(), pixels.height())
                        .ok_or("PNG writer: invalid clip")?;
                    mask.fill_path(
                        &PathBuilder::from_rect(rect(b)?),
                        sk::FillRule::Winding,
                        true,
                        t,
                    );
                    Some(mask)
                } else {
                    None
                };
                let circle = path(&Item::Circle {
                    center: P::new(0., 0.),
                    r: radius,
                    style: Style::default(),
                })?;
                let paint = ink(color);
                for p in centers {
                    pixels.fill_path(
                        &circle,
                        &paint,
                        sk::FillRule::Winding,
                        t.pre_translate(p.x, p.y),
                        mask.as_ref(),
                    )
                }
            }
        }
        Ok(())
    }
}
