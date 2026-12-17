use super::paint::{fading_box, gradient_alpha, has_own_alpha};
use super::{Ctx, PaintPath, Resources};
use crate::geom::Seg;
use crate::ir::{Arrow, FillRule, Item, P, Paint, Rgba, Style, Tip, TipFill};
use crate::tips::Placed;
use crate::{geom, palette, tips};
use pdf_writer::Finish;
use pdf_writer::types::{ColorSpaceOperand, LineCapStyle, LineJoinStyle};
use pdf_writer::{Content, Name, Rect, Ref};

impl Ctx<'_> {
    /// Draws one shape, wearing its `fading=` mask if it has one.
    ///
    /// The mask is a second form XObject: the item is drawn as usual with the
    /// mask named in the graphics state, and the form's grey ramp decides how
    /// much of that ink survives. `item_bounds` is the same ink box `svg` uses,
    /// tips and half-pens included, so the two writers fit the same ramp.
    ///
    /// A fill that brings a ramp of its own (`Fade`, or a gradient whose endpoint
    /// alphas differ) would need a second mask. One graphics state names one soft
    /// mask, so that item is painted into an isolated group wearing the fill's
    /// ramp, and the group is drawn wearing `fading=`: the two alphas multiply.
    pub(super) fn shape(
        &mut self,
        item: &Item,
        path: &geom::Path,
        style: &Style,
    ) -> Result<(), String> {
        let path = &PaintPath {
            geometry: path,
            subpaths: match item {
                Item::Path { subpaths, .. } if subpaths.len() > 1 => Some(subpaths),
                _ => None,
            },
        };
        let Some(fade) = style.fading else {
            return self.shape_paint(path, style);
        };
        let Some(bounds) = crate::compile::item_bounds(item, &self.fonts.figure_font)
        else {
            return self.shape_paint(path, style);
        };
        let mask = self.fading_mask(fade, bounds)?;
        let outer = self.mask;
        if has_own_alpha(style) {
            // A graphics state names one soft mask, so the fill's own ramp and
            // `fading=` cannot both sit in it. The item goes into an isolated
            // group wearing the fill's ramp, and the group is drawn wearing
            // `fading=`: the two alphas multiply, the same way an SVG `mask` on
            // a `<g>` multiplies with the alpha of the shape inside it.
            let group = self.shape_layer(path, style, fading_box(bounds))?;
            self.content.save_state();
            self.mask = Some(mask);
            self.current = None;
            self.alpha(1.0, 1.0)?;
            let name = format!("Fm{}", self.resources.xobjects.len() + 1);
            self.content.x_object(Name(name.as_bytes()));
            self.content.restore_state();
            self.mask = outer;
            self.current = None;
            self.resources.xobjects.push((name, group));
            return Ok(());
        }
        self.content.save_state();
        self.mask = Some(mask);
        self.current = None;
        let result = self.shape_paint(path, style);
        self.content.restore_state();
        self.mask = outer;
        self.current = None;
        result
    }

    /// Paints one shape into a form XObject of its own.
    ///
    /// The form is a transparency group, isolated so that what it paints does
    /// not mix with the page behind it before the group's own mask is applied.
    /// Its content is written in IR units with no matrix of its own; `Do` runs
    /// under the page's `cm`, which is what puts the ink where the page's other
    /// items are. Everything the shape's operators name (shadings, states,
    /// patterns) belongs to the form and is written into its resource table.
    fn shape_layer(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
        box_: Rect,
    ) -> Result<Ref, String> {
        let mut content = Content::new();
        let mut resources = Resources::default();
        {
            let mut inner = Ctx {
                page: self.page,
                content: &mut content,
                pdf: &mut *self.pdf,
                refs: &mut *self.refs,
                fonts: self.fonts,
                resources: &mut resources,
                mask: None,
                matrix: self.matrix,
                current: None,
            };
            inner.shape_paint(path, style)?;
        }
        let data = content.finish();
        let form = self.refs.alloc();
        let mut xobject = self.pdf.form_xobject(form, &data);
        xobject.bbox(box_);
        {
            let mut dict = xobject.resources();
            if !resources.shadings.is_empty() {
                let mut names = dict.shadings();
                for (name, reference) in &resources.shadings {
                    names.pair(Name(name.as_bytes()), *reference);
                }
            }
            if !resources.states.is_empty() {
                let mut names = dict.ext_g_states();
                for (name, reference) in &resources.states {
                    names.pair(Name(name.as_bytes()), *reference);
                }
            }
            if !resources.patterns.is_empty() {
                let mut names = dict.patterns();
                for (name, reference) in &resources.patterns {
                    names.pair(Name(name.as_bytes()), *reference);
                }
            }
        }
        {
            let mut group = xobject.group();
            group.transparency();
            group.color_space().device_rgb();
            group.isolated(true);
        }
        xobject.finish();
        Ok(form)
    }

    fn shape_paint(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
    ) -> Result<(), String> {
        if let Some(core) = style.double {
            let core_width = style.core.unwrap_or(style.width);
            let border = Style {
                width: style.width * 2.0 + core_width,
                ..*style
            };
            self.paint(
                path,
                &border,
                border.fill.as_ref(),
                border.stroke,
                border.width,
            )?;
            let hollow = Style {
                width: core_width,
                stroke: Some(core),
                fill: None,
                ..*style
            };
            self.paint(path, &hollow, None, Some(core), core_width)?;
        } else {
            self.paint(path, style, style.fill.as_ref(), style.stroke, style.width)?;
        }
        self.arrows(path.geometry, style)
    }

    pub(super) fn paint(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
        fill: Option<&Paint>,
        stroke: Option<Rgba>,
        width: f32,
    ) -> Result<(), String> {
        if !width.is_finite() || width < 0.0 {
            return Err(
                "PDF writer: line width must be a finite positive number".to_string()
            );
        }
        let bounds = bounds_of(path.geometry)?;
        let mut fill_colour = None;
        let mut shading = None;
        let mut pattern = None;
        let mut fill_alpha = 1.0;
        let mut fill_mask = None;
        match fill {
            Some(Paint::Solid(colour)) => {
                fill_colour = Some(*colour);
                fill_alpha = colour.a;
            }
            // `fade` is a flat colour under a radial ramp, not a gradient with
            // its own alpha: the colour is solid and the mask decides how much
            // of it shows. The last stop is zero, so the mask carries the paint
            // colour's own alpha at the middle.
            Some(Paint::Fade(colour)) => {
                fill_mask = Some(self.fade_mask(*colour, bounds)?);
                fill_colour = Some(Rgba::with_alpha(colour.r, colour.g, colour.b, 1.0));
            }
            Some(paint @ (Paint::Shade { .. } | Paint::Radial { .. })) => {
                let (first, last) = gradient_alpha(paint);
                if (first - last).abs() > 1e-6 {
                    fill_mask = Some(self.gradient_mask(bounds, paint, first, last)?);
                } else {
                    fill_alpha = first;
                }
                shading = Some(self.shading(path.geometry, paint)?);
            }
            Some(paint @ Paint::Ball(colour)) => {
                fill_alpha = colour.a;
                shading = Some(self.shading(path.geometry, paint)?);
            }
            Some(Paint::Pattern { tile, color }) => {
                fill_alpha = color.a;
                pattern = Some(self.tiling(*tile, *color)?);
            }
            None => {}
        }
        let stroke_alpha = stroke.map(|colour| colour.a).unwrap_or(1.0);

        // A mask belongs to the fill. Stroking the same path under the same
        // mask would fade the outline by the fill's ramp, so the two are
        // painted in turn: the fill wearing the mask, then the stroke without.
        if let Some(mask) = fill_mask {
            let outer = self.mask;
            self.mask = Some(mask);
            self.current = None;
            self.alpha(fill_alpha, 1.0)?;
            self.paint_fill(path, style, fill_colour, shading.as_ref())?;
            self.mask = outer;
            self.current = None;
            if let Some(colour) = stroke {
                self.alpha(1.0, stroke_alpha)?;
                self.stroke_state(style, width)?;
                self.stroke_colour(colour)?;
                self.emit_paint_path(path)?;
                self.content.stroke();
            }
            return Ok(());
        }

        self.alpha(fill_alpha, stroke_alpha)?;
        if stroke.is_some() {
            self.stroke_state(style, width)?;
        }

        if let Some((name, matrix)) = &shading {
            self.paint_shading(path, style, name, *matrix)?;
            if let Some(colour) = stroke {
                self.stroke_colour(colour)?;
                self.emit_paint_path(path)?;
                self.content.stroke();
            }
        } else if let Some(name) = &pattern {
            self.pattern_fill(path, style, name)?;
            if let Some(colour) = stroke {
                self.stroke_colour(colour)?;
                self.emit_paint_path(path)?;
                self.content.stroke();
            }
        } else if let Some(colour) = fill_colour {
            self.fill_colour(colour)?;
            if let Some(stroke) = stroke {
                self.stroke_colour(stroke)?;
                self.emit_paint_path(path)?;
                match style.fillrule {
                    FillRule::EvenOdd => self.content.fill_even_odd_and_stroke(),
                    FillRule::NonZero => self.content.fill_nonzero_and_stroke(),
                };
            } else {
                self.emit_paint_path(path)?;
                match style.fillrule {
                    FillRule::EvenOdd => self.content.fill_even_odd(),
                    FillRule::NonZero => self.content.fill_nonzero(),
                };
            }
        } else if let Some(colour) = stroke {
            self.stroke_colour(colour)?;
            self.emit_paint_path(path)?;
            self.content.stroke();
        }
        Ok(())
    }

    fn pattern_fill(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
        name: &str,
    ) -> Result<(), String> {
        self.content
            .set_fill_color_space(ColorSpaceOperand::Pattern);
        self.content.set_fill_pattern([], Name(name.as_bytes()));
        self.emit_paint_path(path)?;
        match style.fillrule {
            FillRule::EvenOdd => self.content.fill_even_odd(),
            FillRule::NonZero => self.content.fill_nonzero(),
        };
        Ok(())
    }

    fn paint_fill(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
        colour: Option<Rgba>,
        shading: Option<&(String, Option<[f32; 6]>)>,
    ) -> Result<(), String> {
        if let Some((name, matrix)) = shading {
            return self.paint_shading(path, style, name, *matrix);
        }
        if let Some(colour) = colour {
            self.fill_colour(colour)?;
            self.emit_paint_path(path)?;
            match style.fillrule {
                FillRule::EvenOdd => self.content.fill_even_odd(),
                FillRule::NonZero => self.content.fill_nonzero(),
            };
        }
        Ok(())
    }

    fn paint_shading(
        &mut self,
        path: &PaintPath<'_>,
        style: &Style,
        name: &str,
        matrix: Option<[f32; 6]>,
    ) -> Result<(), String> {
        self.content.save_state();
        self.emit_paint_path(path)?;
        match style.fillrule {
            FillRule::EvenOdd => self.content.clip_even_odd(),
            FillRule::NonZero => self.content.clip_nonzero(),
        };
        self.content.end_path();
        if let Some(matrix) = matrix {
            self.content.transform(matrix);
        }
        self.content.shading(Name(name.as_bytes()));
        self.content.restore_state();
        Ok(())
    }

    fn stroke_state(&mut self, style: &Style, width: f32) -> Result<(), String> {
        self.content.set_line_width(width);
        match style.cap {
            crate::ir::Cap::Butt => self.content.set_line_cap(LineCapStyle::ButtCap),
            crate::ir::Cap::Round => self.content.set_line_cap(LineCapStyle::RoundCap),
            crate::ir::Cap::Rect => {
                self.content.set_line_cap(LineCapStyle::ProjectingSquareCap)
            }
        };
        match style.join {
            crate::ir::Join::Miter => {
                self.content.set_line_join(LineJoinStyle::MiterJoin)
            }
            crate::ir::Join::Round => {
                self.content.set_line_join(LineJoinStyle::RoundJoin)
            }
            crate::ir::Join::Bevel => {
                self.content.set_line_join(LineJoinStyle::BevelJoin)
            }
        };
        self.content.set_miter_limit(style.miterlimit);
        if let Some(dash) = &style.dash {
            let parts: Vec<f32> = dash.parts().to_vec();
            self.content.set_dash_pattern(parts, style.dashphase);
        } else {
            self.content.set_dash_pattern([], 0.0);
        }
        Ok(())
    }

    pub(super) fn emit_paint_path(
        &mut self,
        path: &PaintPath<'_>,
    ) -> Result<(), String> {
        if let Some(subpaths) = path.subpaths {
            for subpath in subpaths {
                let item = Item::Path {
                    subpaths: vec![subpath.clone()],
                    style: Style::default(),
                };
                let single = geom::resolve(&item).expect("IR path has geometry");
                self.emit(&single)?;
            }
            Ok(())
        } else {
            self.emit(path.geometry)
        }
    }

    pub(super) fn emit(&mut self, path: &geom::Path) -> Result<(), String> {
        let mut first = true;
        for segment in &path.segs {
            match *segment {
                Seg::Line { a, b } => {
                    if first {
                        let (x, y) = self.xy(a)?;
                        self.content.move_to(x, y);
                        first = false;
                    }
                    let (x, y) = self.xy(b)?;
                    self.content.line_to(x, y);
                }
                Seg::Cubic { p0, c1, c2, p3 } => {
                    if first {
                        let (x, y) = self.xy(p0)?;
                        self.content.move_to(x, y);
                        first = false;
                    }
                    let (x1, y1) = self.xy(c1)?;
                    let (x2, y2) = self.xy(c2)?;
                    let (x, y) = self.xy(p3)?;
                    self.content.cubic_to(x1, y1, x2, y2, x, y);
                }
                Seg::Arc {
                    center,
                    r,
                    from,
                    sweep,
                } => {
                    for (p0, c1, c2, p3) in geom::arc_cubics(center, r, from, sweep) {
                        if first {
                            let (x, y) = self.xy(p0)?;
                            self.content.move_to(x, y);
                            first = false;
                        }
                        let (x1, y1) = self.xy(c1)?;
                        let (x2, y2) = self.xy(c2)?;
                        let (x, y) = self.xy(p3)?;
                        self.content.cubic_to(x1, y1, x2, y2, x, y);
                    }
                }
            }
        }
        if path.closed {
            self.content.close_path();
        }
        Ok(())
    }

    pub(super) fn xy(&self, point: P) -> Result<(f32, f32), String> {
        if !point.x.is_finite() || !point.y.is_finite() {
            return Err("PDF writer: coordinate is not finite".to_string());
        }
        Ok((point.x, point.y))
    }

    pub(super) fn rectangle(
        &mut self,
        min: P,
        max: P,
        colour: Rgba,
    ) -> Result<(), String> {
        let path = geom::Path {
            segs: vec![
                Seg::Line {
                    a: min,
                    b: P::new(max.x, min.y),
                },
                Seg::Line {
                    a: P::new(max.x, min.y),
                    b: max,
                },
                Seg::Line {
                    a: max,
                    b: P::new(min.x, max.y),
                },
            ],
            closed: true,
        };
        self.alpha(colour.a, 1.0)?;
        self.fill_colour(colour)?;
        self.emit(&path)?;
        self.content.fill_nonzero();
        Ok(())
    }

    fn arrows(&mut self, path: &geom::Path, style: &Style) -> Result<(), String> {
        if matches!(style.arrow, Arrow::No) {
            return Ok(());
        }
        let total = geom::length(path);
        if !style.heads_drawn(total) {
            return Ok(());
        }
        let Some(ends) = geom::arrow_ends(path) else {
            return Ok(());
        };
        let (start, end) = if total > 0.0 {
            tips::shortening(&style.heads, style.arrow, style.width)
        } else {
            (0.0, 0.0)
        };
        if matches!(style.arrow, Arrow::End | Arrow::Both) {
            for (tip, seat) in tips::seats(path, ends.end, Arrow::End, end, style) {
                self.tip(&tip, seat, style)?;
            }
        }
        if matches!(style.arrow, Arrow::Start | Arrow::Both) {
            for (tip, seat) in tips::seats(path, ends.start, Arrow::Start, start, style)
            {
                self.tip(&tip, seat, style)?;
            }
        }
        Ok(())
    }

    fn tip(&mut self, tip: &Tip, seat: tips::Seat, style: &Style) -> Result<(), String> {
        if tip.kind == crate::ir::TipKind::Space {
            return Ok(());
        }
        let cmds = tips::placed(tip, seat, style);
        if cmds.is_empty() {
            return Ok(());
        }
        let ink = Some(tip.ink.or(style.stroke).unwrap_or_else(palette::text));
        let solid = tips::solid(tip);
        let coat = if solid {
            match tip.fill {
                TipFill::Colour(colour) => Some(colour),
                TipFill::Path => match &style.fill {
                    Some(Paint::Solid(colour)) => Some(*colour),
                    Some(Paint::Fade(colour)) => Some(*colour),
                    Some(Paint::Pattern { color, .. }) => Some(*color),
                    _ => ink,
                },
                TipFill::Ink | TipFill::Open => ink,
            }
        } else {
            None
        };
        let pen = tips::pen(tip, style);
        let fill_alpha = coat.map(|colour| colour.a).unwrap_or(1.0);
        let stroke_alpha = match (pen, ink) {
            (Some(_), Some(colour)) => colour.a,
            _ => 1.0,
        };
        self.alpha(fill_alpha, stroke_alpha)?;
        if let Some(colour) = coat {
            self.fill_colour(colour)?;
        }
        if let Some(colour) = ink
            && pen.is_some()
        {
            self.stroke_colour(colour)?;
        }
        for cmd in &cmds {
            match *cmd {
                Placed::Move(p) => {
                    let (x, y) = self.xy(p)?;
                    self.content.move_to(x, y);
                }
                Placed::Line(p) => {
                    let (x, y) = self.xy(p)?;
                    self.content.line_to(x, y);
                }
                Placed::Curve(a, b, p) => {
                    let (ax, ay) = self.xy(a)?;
                    let (bx, by) = self.xy(b)?;
                    let (x, y) = self.xy(p)?;
                    self.content.cubic_to(ax, ay, bx, by, x, y);
                }
                Placed::Close => {
                    self.content.close_path();
                }
            }
        }
        if let (Some(line), Some(_)) = (pen, ink) {
            if !line.is_finite() || line < 0.0 {
                return Err(
                    "PDF writer: arrow line width must be a finite positive number"
                        .to_string(),
                );
            }
            self.content.set_line_width(line);
            // A tip is not part of the path's stroke: it carries no dash
            // pattern, just as the SVG writer gives it no dasharray.
            self.content.set_dash_pattern([], 0.0);
            if tip.cap_round {
                self.content.set_line_cap(LineCapStyle::RoundCap);
            } else {
                self.content.set_line_cap(LineCapStyle::ButtCap);
            }
            if tip.join_round {
                self.content.set_line_join(LineJoinStyle::RoundJoin);
            } else {
                self.content.set_line_join(LineJoinStyle::MiterJoin);
                self.content.set_miter_limit(style.miterlimit);
            }
            if coat.is_some() {
                self.content.fill_nonzero_and_stroke();
            } else {
                self.content.stroke();
            }
        } else if coat.is_some() {
            self.content.fill_nonzero();
        }
        Ok(())
    }
}
pub(super) struct Bounds {
    pub(super) min: P,
    pub(super) max: P,
}

pub(super) fn bounds_of(path: &geom::Path) -> Result<Bounds, String> {
    let mut min = P::new(f32::INFINITY, f32::INFINITY);
    let mut max = P::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
    let mut add = |point: P| {
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
    };
    for segment in &path.segs {
        match *segment {
            Seg::Line { a, b } => {
                add(a);
                add(b);
            }
            Seg::Cubic { p0, c1, c2, p3 } => {
                add(p0);
                add(p3);
                let roots = cubic_derivative_roots(p0.x, c1.x, c2.x, p3.x)
                    .into_iter()
                    .chain(cubic_derivative_roots(p0.y, c1.y, c2.y, p3.y));
                for t in roots {
                    if t > 0.0 && t < 1.0 {
                        add(cubic_at(p0, c1, c2, p3, t));
                    }
                }
            }
            Seg::Arc {
                center,
                r,
                from,
                sweep,
            } => {
                let at = |degrees: f32| {
                    let a = degrees.to_radians();
                    P::new(center.x + r * a.cos(), center.y + r * a.sin())
                };
                add(at(from));
                add(at(from + sweep));
                let (lo, hi) = (from.min(from + sweep), from.max(from + sweep));
                for base in [0.0f32, 90.0, 180.0, 270.0] {
                    let turn = ((lo - base) / 360.0).ceil();
                    let angle = base + turn * 360.0;
                    if angle <= hi {
                        add(at(angle));
                    }
                }
            }
        }
    }
    if !min.x.is_finite() || !max.x.is_finite() {
        return Err("PDF writer: an empty path has no area to fill".to_string());
    }
    Ok(Bounds { min, max })
}

fn cubic_at(p0: P, c1: P, c2: P, p3: P, t: f32) -> P {
    let u = 1.0 - t;
    let w0 = u * u * u;
    let w1 = 3.0 * u * u * t;
    let w2 = 3.0 * u * t * t;
    let w3 = t * t * t;
    P::new(
        w0 * p0.x + w1 * c1.x + w2 * c2.x + w3 * p3.x,
        w0 * p0.y + w1 * c1.y + w2 * c2.y + w3 * p3.y,
    )
}

fn cubic_derivative_roots(p0: f32, c1: f32, c2: f32, p3: f32) -> Vec<f32> {
    let a = -p0 + 3.0 * c1 - 3.0 * c2 + p3;
    let b = 2.0 * (p0 - 2.0 * c1 + c2);
    let c = c1 - p0;
    if a.abs() < 1e-6 {
        return if b.abs() > 1e-6 {
            vec![-c / b]
        } else {
            Vec::new()
        };
    }
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return Vec::new();
    }
    let s = disc.sqrt();
    vec![(-b - s) / (2.0 * a), (-b + s) / (2.0 * a)]
}
