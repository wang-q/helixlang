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
    pub(crate) smooth: bool,
    pub(crate) matrix: [f32; 6],
    pub(crate) clip: Option<Bounds>,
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
        || u64::from(width) * u64::from(height) > MAX_PIXELS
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
    Ok(Raster::new(bounds, pixels))
}
/// Borrowed data in figure coordinates. Layers are painted from back to front.
pub enum Layer<'a> {
    /// A positioned image with its own sampling and clip.
    Image(&'a Raster),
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
    pub(crate) fn draw(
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
                if !items.iter().all(crate::ir::geometry_is_finite) {
                    return Err("PNG writer: non-finite geometry".into());
                }
                Canvas {
                    pixels,
                    transform: t,
                    mask: None,
                }
                .draw(items, &fig.font, Default::default())?;
            }
            Self::Raster {
                bounds,
                width,
                height,
                rgba,
            } => {
                Layer::Image(&Raster::from_rgba(bounds, width, height, rgba)?)
                    .draw(pixels, t, fig)?;
            }
            Self::Image(r) => {
                let [a, b, c, d, e, f] = r.matrix;
                let transform = t
                    .pre_concat(Transform::from_row(a, b, c, d, e, f))
                    .pre_translate(r.bounds.min.x, r.bounds.max.y)
                    .pre_scale(
                        r.bounds.size().0 / r.pixels.width() as f32,
                        -r.bounds.size().1 / r.pixels.height() as f32,
                    );
                let mut mask = None;
                if let Some(bounds) = r.clip {
                    let mut m = sk::Mask::new(pixels.width(), pixels.height())
                        .ok_or("Invalid clip dimensions")?;
                    m.fill_path(
                        &PathBuilder::from_rect(rect(bounds)?),
                        sk::FillRule::Winding,
                        true,
                        t,
                    );
                    mask = Some(m);
                }
                let paint = sk::PixmapPaint {
                    quality: if r.smooth {
                        sk::FilterQuality::Bilinear
                    } else {
                        sk::FilterQuality::Nearest
                    },
                    ..Default::default()
                };
                pixels.draw_pixmap(
                    0,
                    0,
                    r.pixels.as_ref(),
                    &paint,
                    transform,
                    mask.as_ref(),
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
                    || !centers.iter().all(|p| crate::ir::point_is_finite(*p))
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

impl Raster {
    pub(super) fn new(bounds: Bounds, pixels: sk::Pixmap) -> Self {
        Self {
            bounds,
            pixels,
            smooth: false,
            matrix: [1., 0., 0., 1., 0., 0.],
            clip: None,
        }
    }
    /// Keep the original RGBA8 resolution. Rows start at the top.
    pub fn from_rgba(
        bounds: Bounds,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<Self, String> {
        rect(bounds)?;
        let len = u64::from(width) * u64::from(height);
        if len == 0 || len > MAX_PIXELS || rgba.len() != len as usize * 4 {
            return Err("PNG writer: invalid raster size or RGBA length".into());
        }
        let mut image =
            sk::Pixmap::new(width, height).ok_or("PNG writer: invalid raster")?;
        for (p, c) in image.pixels_mut().iter_mut().zip(rgba.as_chunks::<4>().0) {
            *p = sk::ColorU8::from_rgba(c[0], c[1], c[2], c[3]).premultiply();
        }

        Ok(Self::new(bounds, image))
    }
    /// Select bilinear PNG sampling and request viewer interpolation for SVG/PDF.
    pub fn interpolate(mut self, smooth: bool) -> Self {
        self.smooth = smooth;
        self
    }
    /// Replace placement. Reflect first, then rotate counterclockwise about the
    /// image center. The optional clip stays in page coordinates.
    pub fn place(
        mut self,
        degrees: f32,
        flip_x: bool,
        flip_y: bool,
        clip: Option<Bounds>,
    ) -> Result<Self, String> {
        if let Some(b) = clip {
            rect(b)?;
        }
        let (w, h) = self.bounds.size();
        let (x, y) = (self.bounds.min.x + w / 2., self.bounds.min.y + h / 2.);
        let (s, c) = degrees.to_radians().sin_cos();
        let (a, b) = if flip_x { (-c, -s) } else { (c, s) };
        let (u, v) = if flip_y { (s, -c) } else { (-s, c) };
        self.matrix = [a, b, u, v, x - a * x - u * y, y - b * x - v * y];
        if !self.matrix.iter().all(|v| v.is_finite()) {
            return Err("Invalid image placement".into());
        }
        self.clip = clip;
        Ok(self)
    }
}
