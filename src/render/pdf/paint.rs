use super::path::{Bounds, bounds_of};
use super::{Ctx, GState, components, rect_of};
use crate::geom;
use crate::ir::Bounds as ItemBounds;
use crate::ir::{Fading, P, Paint, Rgba, Style, Tile};
use crate::units::MM;
use crate::units::PT as TEX_PT;
use pdf_writer::Finish;
use pdf_writer::types::{
    FunctionShadingType, LineCapStyle, MaskType, PaintType, TilingType,
};
use pdf_writer::{Content, Name, Rect, Ref};

impl Ctx<'_> {
    pub(super) fn fill_colour(&mut self, colour: Rgba) -> Result<(), String> {
        let (r, g, b) = components(colour)?;
        self.content.set_fill_rgb(r, g, b);
        Ok(())
    }

    pub(super) fn stroke_colour(&mut self, colour: Rgba) -> Result<(), String> {
        let (r, g, b) = components(colour)?;
        self.content.set_stroke_rgb(r, g, b);
        Ok(())
    }

    /// Puts the writer's fill and stroke alpha, and its current mask, into the
    /// content stream.
    ///
    /// A state that is already in force is not written twice; a `Q` forgets
    /// what is in force, so the next paint writes the state again. Writing the
    /// default state after a translucent one is what keeps the next item from
    /// inheriting the old alpha.
    pub(super) fn alpha(&mut self, fill: f32, stroke: f32) -> Result<(), String> {
        if !fill.is_finite() || !stroke.is_finite() {
            return Err("PDF writer: color alpha is not finite".to_string());
        }
        let wanted = GState {
            fill: fill.clamp(0.0, 1.0),
            stroke: stroke.clamp(0.0, 1.0),
            mask: self.mask,
        };
        if self.current == Some(wanted) {
            return Ok(());
        }
        let reference = self.refs.alloc();
        let name = format!("GS{}", self.resources.states.len() + 1);
        {
            let mut state = self.pdf.ext_graphics(reference);
            state
                .non_stroking_alpha(wanted.fill)
                .stroking_alpha(wanted.stroke);
            if let Some(form) = wanted.mask {
                state
                    .soft_mask()
                    .subtype(MaskType::Luminosity)
                    .group(form)
                    .finish();
            } else {
                // `gs` leaves a parameter it does not name alone, so a state
                // written after a masked one has to say the mask is gone or
                // the next item would keep wearing it.
                state.soft_mask_name(Name(b"None"));
            }
        }
        self.content.set_parameters(Name(name.as_bytes()));
        self.resources.states.push((name, reference));
        self.current = Some(wanted);
        Ok(())
    }

    /// One tiling pattern for a fill, written into the page's resource table.
    ///
    /// The tile is a little stream of its own, painted in IR units; the page's
    /// own `cm` is the pattern matrix, so a tile at (0, 0) lands on the IR
    /// origin, where SVG's `patternUnits="userSpaceOnUse"` puts it too.
    pub(super) fn tiling(&mut self, tile: Tile, colour: Rgba) -> Result<String, String> {
        let (box_, xstep, ystep, data) = tile_stream(tile, colour)?;
        let reference = self.refs.alloc();
        let name = format!("P{}", self.resources.patterns.len() + 1);
        {
            let mut pattern = self.pdf.tiling_pattern(reference, &data);
            pattern
                .paint_type(PaintType::Colored)
                .tiling_type(TilingType::ConstantSpacing)
                .bbox(box_)
                .x_step(xstep)
                .y_step(ystep)
                .matrix(self.matrix);
            pattern.resources();
        }
        self.resources.patterns.push((name.clone(), reference));
        Ok(name)
    }

    pub(super) fn shading(
        &mut self,
        path: &geom::Path,
        paint: &Paint,
    ) -> Result<(String, Option<[f32; 6]>), String> {
        let bounds = bounds_of(path)?;
        let name = format!("Sh{}", self.resources.shadings.len() + 1);
        let (shading, matrix) = match *paint {
            Paint::Shade { top, bottom, angle } => {
                let function = self.refs.alloc();
                let (tr, tg, tb) = components(top)?;
                let (br, bg, bb) = components(bottom)?;
                self.pdf
                    .exponential_function(function)
                    .c0([tr, tg, tb])
                    .c1([br, bg, bb])
                    .n(1.0)
                    .domain([0.0, 1.0])
                    .finish();
                let (sin, cos) = angle.to_radians().sin_cos();
                let reach = 0.5 * (sin.abs() + cos.abs());
                let (cx, cy) = (
                    (bounds.min.x + bounds.max.x) * 0.5,
                    (bounds.min.y + bounds.max.y) * 0.5,
                );
                let (width, height) =
                    (bounds.max.x - bounds.min.x, bounds.max.y - bounds.min.y);
                // The same axis `src/render/svg/mod.rs`'s `shade_line` builds: zero runs
                // from the top edge `top` is at to the bottom edge `bottom`
                // is at, and a slope reaches out to two opposite corners.
                let start = P::new(cx - reach * sin * width, cy + reach * cos * height);
                let end = P::new(cx + reach * sin * width, cy - reach * cos * height);
                let (x1, y1) = self.xy(start)?;
                let (x2, y2) = self.xy(end)?;
                let shading = self.refs.alloc();
                let mut dict = self.pdf.function_shading(shading);
                dict.shading_type(FunctionShadingType::Axial);
                dict.color_space().device_rgb();
                dict.function(function)
                    .coords([x1, y1, x2, y2])
                    .extend([true, true])
                    .finish();
                (shading, None)
            }
            Paint::Radial { center, edge } => {
                let function = self.refs.alloc();
                let (cr, cg, cb) = components(center)?;
                let (er, eg, eb) = components(edge)?;
                self.pdf
                    .exponential_function(function)
                    .c0([cr, cg, cb])
                    .c1([er, eg, eb])
                    .n(1.0)
                    .domain([0.0, 1.0])
                    .finish();
                let width = bounds.max.x - bounds.min.x;
                let height = bounds.max.y - bounds.min.y;
                let (left, bottom) = self.xy(P::new(bounds.min.x, bounds.min.y))?;
                let shading = self.refs.alloc();
                let mut dict = self.pdf.function_shading(shading);
                dict.shading_type(FunctionShadingType::Radial);
                dict.color_space().device_rgb();
                dict.function(function)
                    .coords([0.5, 0.5, 0.0, 0.5, 0.5, 0.5])
                    .extend([true, true])
                    .finish();
                // `svg` draws `Radial` in the shape's box: `r=0.5` is half the
                // box each way, an ellipse. `sh` ignores a shading `/Matrix`
                // under the readers we checked, so the ellipse is the `cm`
                // in front of the call instead.
                (shading, Some([width, 0.0, 0.0, height, left, bottom]))
            }
            // The ball is one colour with the light in it: five stops of the
            // same hue at 0, 18, 36, 50 and 100 percent of the radius, the first
            // two mixed towards white and the last three towards black
            // (`tikz.code.tex:639-645`). The light sits at 30 percent from the
            // top and the left in `svg`'s y-down box, which is 70 percent up
            // from the bottom here.
            Paint::Ball(colour) => {
                let stops: Vec<(f32, Vec<f32>)> = ball_stops(colour)
                    .iter()
                    .map(|(at, colour)| (*at, vec![colour.r, colour.g, colour.b]))
                    .collect();
                let function = self.ramp_function(&stops);
                let width = bounds.max.x - bounds.min.x;
                let height = bounds.max.y - bounds.min.y;
                let (left, bottom) = self.xy(P::new(bounds.min.x, bounds.min.y))?;
                let shading = self.refs.alloc();
                let mut dict = self.pdf.function_shading(shading);
                dict.shading_type(FunctionShadingType::Radial);
                dict.color_space().device_rgb();
                dict.function(function)
                    .coords([0.3, 0.7, 0.0, 0.5, 0.5, 1.0])
                    .extend([true, true])
                    .finish();
                (shading, Some([width, 0.0, 0.0, height, left, bottom]))
            }
            _ => {
                return Err(
                    "PDF writer: this fill has no PDF representation".to_string()
                );
            }
        };
        self.resources.shadings.push((name.clone(), shading));
        Ok((name, matrix))
    }

    /// One function for a piecewise-linear ramp: a stop per colour, the
    /// straight line between a pair as an exponential function, and a
    /// stitching function when there is more than one segment.
    fn ramp_function(&mut self, stops: &[(f32, Vec<f32>)]) -> Ref {
        let mut functions = Vec::with_capacity(stops.len().saturating_sub(1));
        for pair in stops.windows(2) {
            let function = self.refs.alloc();
            self.pdf
                .exponential_function(function)
                .c0(pair[0].1.clone())
                .c1(pair[1].1.clone())
                .n(1.0)
                .domain([0.0, 1.0])
                .finish();
            functions.push(function);
        }
        if functions.len() == 1 {
            return functions[0];
        }
        let stitching = self.refs.alloc();
        let bounds: Vec<f32> = stops[1..stops.len() - 1]
            .iter()
            .map(|stop| stop.0)
            .collect();
        let encode: Vec<f32> = functions.iter().flat_map(|_| [0.0, 1.0]).collect();
        self.pdf
            .stitching_function(stitching)
            .functions(functions)
            .bounds(bounds)
            .encode(encode)
            .domain([0.0, 1.0])
            .finish();
        stitching
    }

    /// A form XObject holding one grey shading, for use as a soft mask.
    ///
    /// The form's box is in IR units and the shading is written there too.
    /// `gs` is issued while the page's `cm` is in force, and PDF 32000-2
    /// 11.6.5.1 makes that matrix part of the mask's coordinate system, so the
    /// form needs no matrix of its own. `/CS /DeviceGray` is what makes a
    /// `Luminosity` mask read the ramp as opacity.
    fn mask_form(
        &mut self,
        box_: Rect,
        shading: Ref,
        matrix: Option<[f32; 6]>,
    ) -> Result<Ref, String> {
        let mut content = Content::new();
        if let Some(matrix) = matrix {
            content.transform(matrix);
        }
        content.shading(Name(b"Sh1"));
        let data = content.finish();
        let form = self.refs.alloc();
        let mut xobject = self.pdf.form_xobject(form, &data);
        xobject.bbox(box_);
        {
            let mut resources = xobject.resources();
            resources.shadings().pair(Name(b"Sh1"), shading);
        }
        {
            let mut group = xobject.group();
            group.transparency();
            group.color_space().device_gray();
        }
        xobject.finish();
        Ok(form)
    }

    /// The radial ramp a [`Paint::Fade`] is drawn under.
    ///
    /// The colour's own alpha is the ramp's value in the solid middle; the
    /// edge is zero. The gradient is written in the shape's unit box and the
    /// `cm` in the form turns it into the box's two half-axes, the same
    /// `r="0.5"` `svg` uses.
    pub(super) fn fade_mask(
        &mut self,
        colour: Rgba,
        bounds: Bounds,
    ) -> Result<Ref, String> {
        let raw_width = bounds.max.x - bounds.min.x;
        let raw_height = bounds.max.y - bounds.min.y;
        let width = if raw_width > 0.0 { raw_width } else { 0.2 };
        let height = if raw_height > 0.0 { raw_height } else { 0.2 };
        let (cx, cy) = (
            (bounds.min.x + bounds.max.x) * 0.5,
            (bounds.min.y + bounds.max.y) * 0.5,
        );
        let (left, bottom) = self.xy(P::new(cx - 0.5 * width, cy - 0.5 * height))?;
        let alpha = colour.a.clamp(0.0, 1.0);
        let function = self.ramp_function(&[
            (0.0, vec![alpha]),
            (FADE_SOLID, vec![alpha]),
            (1.0, vec![0.0]),
        ]);
        let shading = self.refs.alloc();
        {
            let mut dict = self.pdf.function_shading(shading);
            dict.shading_type(FunctionShadingType::Radial);
            dict.color_space().device_gray();
            dict.function(function)
                .coords([0.5, 0.5, 0.0, 0.5, 0.5, 0.5])
                .extend([true, true])
                .finish();
        }
        let box_ = rect_of(
            P::new(cx - 0.5 * width, cy - 0.5 * height),
            P::new(cx + 0.5 * width, cy + 0.5 * height),
        );
        self.mask_form(box_, shading, Some([width, 0.0, 0.0, height, left, bottom]))
    }

    /// The ramp that carries a gradient's endpoint alpha.
    ///
    /// The mask follows the same axis as the colour shading: the same two
    /// points for an axial gradient, the same unit circle and `cm` for a radial
    /// one. Only the values differ — one grey channel from the first alpha to
    /// the last.
    pub(super) fn gradient_mask(
        &mut self,
        bounds: Bounds,
        paint: &Paint,
        first: f32,
        last: f32,
    ) -> Result<Ref, String> {
        let width = bounds.max.x - bounds.min.x;
        let height = bounds.max.y - bounds.min.y;
        let (left, bottom) = self.xy(P::new(bounds.min.x, bounds.min.y))?;
        let function = self.ramp_function(&[
            (0.0, vec![first.clamp(0.0, 1.0)]),
            (1.0, vec![last.clamp(0.0, 1.0)]),
        ]);
        let shading = self.refs.alloc();
        let matrix = match *paint {
            Paint::Shade { angle, .. } => {
                let (sin, cos) = angle.to_radians().sin_cos();
                let reach = 0.5 * (sin.abs() + cos.abs());
                let (cx, cy) = (
                    (bounds.min.x + bounds.max.x) * 0.5,
                    (bounds.min.y + bounds.max.y) * 0.5,
                );
                let start = P::new(cx - reach * sin * width, cy + reach * cos * height);
                let end = P::new(cx + reach * sin * width, cy - reach * cos * height);
                let (x1, y1) = self.xy(start)?;
                let (x2, y2) = self.xy(end)?;
                {
                    let mut dict = self.pdf.function_shading(shading);
                    dict.shading_type(FunctionShadingType::Axial);
                    dict.color_space().device_gray();
                    dict.function(function)
                        .coords([x1, y1, x2, y2])
                        .extend([true, true])
                        .finish();
                }
                None
            }
            Paint::Radial { .. } => {
                {
                    let mut dict = self.pdf.function_shading(shading);
                    dict.shading_type(FunctionShadingType::Radial);
                    dict.color_space().device_gray();
                    dict.function(function)
                        .coords([0.5, 0.5, 0.0, 0.5, 0.5, 0.5])
                        .extend([true, true])
                        .finish();
                }
                Some([width, 0.0, 0.0, height, left, bottom])
            }
            _ => {
                return Err(
                    "PDF writer: this gradient has no PDF representation".to_string()
                );
            }
        };
        let box_ = rect_of(bounds.min, bounds.max);
        self.mask_form(box_, shading, matrix)
    }

    /// The grey ramp a `fading=` mask uses, fitted to the item's ink box.
    ///
    /// `svg::masked` is the reference: the straight ramp is opaque at the side
    /// away from `side` and gone at `side`, turned by `angle`; the circular
    /// ones put the fading picture's 25bp disc on the box's edge, so their
    /// stops are fractions of the box's half-axes.
    pub(super) fn fading_mask(
        &mut self,
        fade: Fading,
        bounds: ItemBounds,
    ) -> Result<Ref, String> {
        let width = (bounds.max.x - bounds.min.x).max(0.2);
        let height = (bounds.max.y - bounds.min.y).max(0.2);
        let (cx, cy) = (
            (bounds.min.x + bounds.max.x) * 0.5,
            (bounds.min.y + bounds.max.y) * 0.5,
        );
        let shading = self.refs.alloc();
        let matrix = match fade {
            Fading::Side { side, angle } => {
                let (dx, dy) = side.toward();
                let (sin, cos) = angle.to_radians().sin_cos();
                let (ux, uy) = (dx * cos - dy * sin, dx * sin + dy * cos);
                let start = P::new(cx - 0.5 * width * ux, cy - 0.5 * height * uy);
                let end = P::new(cx + 0.5 * width * ux, cy + 0.5 * height * uy);
                let (x1, y1) = self.xy(start)?;
                let (x2, y2) = self.xy(end)?;
                let function = self.ramp_function(&[(0.0, vec![1.0]), (1.0, vec![0.0])]);
                {
                    let mut dict = self.pdf.function_shading(shading);
                    dict.shading_type(FunctionShadingType::Axial);
                    dict.color_space().device_gray();
                    dict.function(function)
                        .coords([x1, y1, x2, y2])
                        .extend([true, true])
                        .finish();
                }
                None
            }
            Fading::Circle { solid } => {
                let solid = solid.clamp(0.0, 0.999);
                let function = self.ramp_function(&[
                    (0.0, vec![1.0]),
                    (solid, vec![1.0]),
                    (1.0, vec![0.0]),
                ]);
                {
                    let mut dict = self.pdf.function_shading(shading);
                    dict.shading_type(FunctionShadingType::Radial);
                    dict.color_space().device_gray();
                    dict.function(function)
                        .coords([0.5, 0.5, 0.0, 0.5, 0.5, 0.5])
                        .extend([true, true])
                        .finish();
                }
                Some([width, 0.0, 0.0, height, cx - 0.5 * width, cy - 0.5 * height])
            }
            Fading::Ring { solid } => {
                let solid = solid.clamp(0.0, 0.999);
                let mid = 0.5 * (solid + 1.0);
                let function = self.ramp_function(&[
                    (0.0, vec![0.0]),
                    (solid, vec![0.0]),
                    (mid, vec![1.0]),
                    (1.0, vec![0.0]),
                ]);
                {
                    let mut dict = self.pdf.function_shading(shading);
                    dict.shading_type(FunctionShadingType::Radial);
                    dict.color_space().device_gray();
                    dict.function(function)
                        .coords([0.5, 0.5, 0.0, 0.5, 0.5, 0.5])
                        .extend([true, true])
                        .finish();
                }
                Some([width, 0.0, 0.0, height, cx - 0.5 * width, cy - 0.5 * height])
            }
        };
        // The mask is the ink box with half its larger side added all round.
        // A stroke's half-width and a tip's barbs reach past the ink box, and
        // this is what leaves them some mask to be drawn in.
        self.mask_form(fading_box(bounds), shading, matrix)
    }
}

/// How much of a [`Paint::Fade`]'s box is solid before it starts to thin out.
/// The same 85 percent `src/render/svg/mod.rs` uses: `circle with fuzzy edge 15 percent`
/// puts its two stops at 21.25bp and 25bp of a 25bp radius.
const FADE_SOLID: f32 = 0.85;

fn ball_stops(colour: Rgba) -> [(f32, Rgba); 5] {
    let towards = |other: [f32; 3], share: f32| {
        Rgba::with_alpha(
            colour.r + (other[0] - colour.r) * share,
            colour.g + (other[1] - colour.g) * share,
            colour.b + (other[2] - colour.b) * share,
            colour.a,
        )
    };
    [
        (0.0, towards([1.0, 1.0, 1.0], 0.85)),
        (0.18, towards([1.0, 1.0, 1.0], 0.25)),
        (0.36, towards([0.0, 0.0, 0.0], 0.30)),
        (0.5, towards([0.0, 0.0, 0.0], 0.50)),
        (1.0, towards([0.0, 0.0, 0.0], 1.00)),
    ]
}

/// The two endpoint alphas of a gradient fill, in the order its stops run.
pub(super) fn gradient_alpha(paint: &Paint) -> (f32, f32) {
    match paint {
        Paint::Shade { top, bottom, .. } => (top.a, bottom.a),
        Paint::Radial { center, edge } => (center.a, edge.a),
        _ => (1.0, 1.0),
    }
}

/// Whether the fill needs a soft mask of its own. An item that also has
/// `fading=` wears that as a second mask, which is why its ink goes into a group.
pub(super) fn has_own_alpha(style: &Style) -> bool {
    match &style.fill {
        Some(Paint::Fade(_)) => true,
        Some(paint @ (Paint::Shade { .. } | Paint::Radial { .. })) => {
            let (first, last) = gradient_alpha(paint);
            (first - last).abs() > 1e-6
        }
        _ => false,
    }
}

/// The box a `fading=` mask is fitted to: the ink box with half its larger side
/// added all round, so a stroke's half-width and a tip's barbs have mask left.
/// The group that wears the mask is clipped to the same box.
pub(super) fn fading_box(bounds: ItemBounds) -> Rect {
    let width = (bounds.max.x - bounds.min.x).max(0.2);
    let height = (bounds.max.y - bounds.min.y).max(0.2);
    let margin = (0.5 * width.max(height)).max(2.0);
    Rect::new(
        bounds.min.x - margin,
        bounds.min.y - margin,
        bounds.min.x - margin + width + 2.0 * margin,
        bounds.min.y - margin + height + 2.0 * margin,
    )
}

/// The five tiles, written in IR units and clipped to one cell.
///
/// The geometry is the same as `svg::pattern_def`, with the y axis no longer
/// turned over: a PDF page has y up, so the picture inside a cell is the PGF
/// one. A tile whose ink runs over its edge gets the same extra copies the SVG
/// pattern carries, so the half a neighbour would supply is present after the
/// cell is clipped.
fn tile_stream(tile: Tile, colour: Rgba) -> Result<(Rect, f32, f32, Vec<u8>), String> {
    let mut content = Content::new();
    match tile {
        Tile::Dots => {
            let step = 3.0 * TEX_PT;
            for (x, y) in [(0.0, 0.0), (step, 0.0), (0.0, step), (step, step)] {
                tile_circle(&mut content, P::new(x, y), 0.5 * TEX_PT, colour)?;
            }
            Ok((
                Rect::new(0.0, 0.0, step, step),
                step,
                step,
                content.finish().to_vec(),
            ))
        }
        Tile::Stars => {
            let step = 3.0 * MM;
            let (c, r) = (MM, MM);
            let (red, green, blue) = components(colour)?;
            content.set_fill_rgb(red, green, blue);
            let mut first = true;
            for deg in [18.0f32, 162.0, 306.0, 90.0, 234.0] {
                let (sin, cos) = deg.to_radians().sin_cos();
                let point = P::new(c + r * cos, c + r * sin);
                if first {
                    content.move_to(point.x, point.y);
                    first = false;
                } else {
                    content.line_to(point.x, point.y);
                }
            }
            content.close_path().fill_nonzero();
            Ok((
                Rect::new(0.0, 0.0, step, step),
                step,
                step,
                content.finish().to_vec(),
            ))
        }
        Tile::Bricks => {
            let step = 4.0 * MM;
            let pen = 0.8 * TEX_PT;
            let (red, green, blue) = components(colour)?;
            content
                .set_stroke_rgb(red, green, blue)
                .set_line_width(pen)
                .set_line_cap(LineCapStyle::ButtCap);
            let joints = [
                ((0.0, MM), (4.0 * MM, MM)),
                ((0.0, 3.0 * MM), (4.0 * MM, 3.0 * MM)),
                ((MM, 0.0), (MM, MM)),
                ((3.0 * MM, MM), (3.0 * MM, 3.0 * MM)),
                ((MM, 3.0 * MM), (MM, 4.0 * MM)),
            ];
            for (dx, dy) in [(0.0, 0.0), (step, 0.0), (0.0, step), (step, step)] {
                for (a, b) in joints {
                    content.move_to(a.0 + dx, a.1 + dy);
                    content.line_to(b.0 + dx, b.1 + dy);
                }
            }
            content.stroke();
            Ok((
                Rect::new(0.0, 0.0, step, step),
                step,
                step,
                content.finish().to_vec(),
            ))
        }
        Tile::LinesLightBlue => {
            let step = 4.0 * TEX_PT;
            let wide = 100.0 * TEX_PT;
            let lower = Rgba::rgb(0.90, 0.90, 1.00);
            let upper = Rgba::rgb(0.85, 0.85, 1.00);
            // The upper band reaches half a point past the cell. The copy one
            // cell down is what puts that half point back at the bottom, which
            // is the same copy `svg::pattern_def` draws.
            for dy in [0.0, -step] {
                tile_rect(&mut content, 0.0, dy, wide, 2.5 * TEX_PT, lower)?;
                tile_rect(
                    &mut content,
                    0.0,
                    dy + 2.0 * TEX_PT,
                    wide,
                    2.5 * TEX_PT,
                    upper,
                )?;
            }
            Ok((
                Rect::new(0.0, 0.0, wide, step),
                wide,
                step,
                content.finish().to_vec(),
            ))
        }
        Tile::DotsLightSteelBlue => {
            let step = 8.0 * TEX_PT;
            let steel = Rgba::rgb(0.6875, 0.765625, 0.8671875);
            let dark = Rgba::rgb(steel.r * 0.5, steel.g * 0.5, steel.b * 0.5);
            let mix = |c: Rgba, k: f32| {
                Rgba::rgb(c.r * k + 1.0 - k, c.g * k + 1.0 - k, c.b * k + 1.0 - k)
            };
            tile_rect(&mut content, 0.0, 0.0, step, step, steel)?;
            for (x, y) in [(2.0, 1.75), (6.0, 5.75)] {
                for (lift, colour) in [(0.0, mix(dark, 0.10)), (0.5, mix(dark, 0.70))] {
                    tile_circle(
                        &mut content,
                        P::new(x * TEX_PT, (y + lift) * TEX_PT),
                        TEX_PT,
                        colour,
                    )?;
                }
            }
            Ok((
                Rect::new(0.0, 0.0, step, step),
                step,
                step,
                content.finish().to_vec(),
            ))
        }
    }
}

fn tile_rect(
    content: &mut Content,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    colour: Rgba,
) -> Result<(), String> {
    let (red, green, blue) = components(colour)?;
    content.set_fill_rgb(red, green, blue);
    content.rect(x, y, width, height).fill_nonzero();
    Ok(())
}

fn tile_circle(
    content: &mut Content,
    center: P,
    radius: f32,
    colour: Rgba,
) -> Result<(), String> {
    let (red, green, blue) = components(colour)?;
    content.set_fill_rgb(red, green, blue);
    let mut first = true;
    for (p0, c1, c2, p3) in geom::arc_cubics(center, radius, 0.0, 360.0) {
        if first {
            content.move_to(p0.x, p0.y);
            first = false;
        }
        content.cubic_to(c1.x, c1.y, c2.x, c2.y, p3.x, p3.y);
    }
    content.close_path().fill_nonzero();
    Ok(())
}
