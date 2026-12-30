//! Drawing instructions and their geometry checks.

use super::{Anchor, MathBox, MathLayout, MathStyle, P, Rgba, Seg, Style, Subpath};
use crate::font::{Cut, Face};

/// A scatter series with ordered world-space centers.
#[derive(Clone, Debug)]
pub struct Markers {
    centers: Vec<P>,
    mark: MarkerKind,
    raster: Option<MarkerRaster>,
}

/// Sampling request and its source location for the figure's pixel budget.
#[derive(Clone, Copy, Debug)]
pub struct MarkerRaster {
    pub scale: u32,
    pub line: u32,
    pub col: u32,
}

#[derive(Clone, Debug)]
pub enum MarkerKind {
    Outline(Box<crate::MarkerOutline>),
    Circles(Box<Disks>),
}

/// Only varying channels allocate storage per painted point.
#[derive(Clone, Debug)]
pub struct Disks {
    pub radius: f32,
    pub radii: Option<Vec<f32>>,
    pub colors: Option<Vec<Rgba>>,
    pub style: Style,
}

impl Disks {
    pub fn radius_at(&self, i: usize) -> f32 {
        self.radii.as_ref().map_or(self.radius, |rs| rs[i])
    }
    pub fn at(&self, center: P, i: usize) -> Item {
        let mut style = self.style.clone();
        if let Some(colors) = &self.colors {
            style.fill = Some(super::Paint::Solid(colors[i]));
        }
        Item::Circle {
            center,
            r: self.radius_at(i),
            style,
        }
    }
}

impl Markers {
    /// Build a batch using a single outline or matching per-center channels.
    ///
    /// # Panics
    /// If a per-center channel has a different length than the center list.
    pub fn new(centers: Vec<P>, mark: MarkerKind, raster: Option<MarkerRaster>) -> Self {
        if let MarkerKind::Circles(disks) = &mark {
            if let Some(radii) = &disks.radii {
                assert_eq!(radii.len(), centers.len(), "expected one radius per center");
            }
            if let Some(colors) = &disks.colors {
                assert_eq!(colors.len(), centers.len(), "expected one color per center");
            }
        }
        Self {
            centers,
            mark,
            raster,
        }
    }

    pub fn kind(&self) -> &MarkerKind {
        &self.mark
    }

    pub fn request(&self) -> Option<MarkerRaster> {
        self.raster
    }

    pub fn translate(&mut self, delta: P) {
        for center in &mut self.centers {
            *center = center.shifted(delta.x, delta.y);
        }
    }

    /// Requested pixels per logical unit for vector export, if selected.
    pub fn raster_scale(&self) -> Option<u32> {
        self.raster.as_ref().map(|r| r.scale)
    }

    /// Painted positions in input order, including duplicates.
    pub fn centers(&self) -> &[P] {
        &self.centers
    }

    /// Expand one path or circle at a time, retaining the original rounding order.
    pub fn paths(&self) -> impl ExactSizeIterator<Item = Item> + '_ {
        (0..self.centers.len()).map(|i| self.at(i))
    }

    pub fn at(&self, i: usize) -> Item {
        let p = self.centers[i];
        match &self.mark {
            MarkerKind::Outline(mark) => mark.at(p),
            MarkerKind::Circles(disks) => disks.at(p, i),
        }
    }

    // Shared outlines reach their extrema at the extreme centers.
    // Variable radii instead require the edges of every circle.
    pub fn extremes(&self) -> Option<[Item; 2]> {
        let mut bounds = super::Bounds::point(*self.centers.first()?);
        match &self.mark {
            MarkerKind::Outline(mark) => {
                for &p in &self.centers {
                    bounds.include(p);
                }
                Some([mark.at(bounds.min), mark.at(bounds.max)])
            }
            MarkerKind::Circles(disks) => {
                for (i, &p) in self.centers.iter().enumerate() {
                    let r = disks.radius_at(i);
                    bounds.include(P::new(p.x - r, p.y - r));
                    bounds.include(P::new(p.x + r, p.y + r));
                }
                let mut style = disks.style.clone();
                if let Some(colors) = &disks.colors {
                    style.fill = Some(super::Paint::Solid(colors[0]));
                }
                Some([bounds.min, bounds.max].map(|center| Item::Circle {
                    center,
                    r: 0.,
                    style: style.clone(),
                }))
            }
        }
    }
}

/// One drawing instruction.
#[derive(Clone, Debug)]
pub enum Item {
    /// Built-in scatter marks painted individually in input order.
    Markers(Box<Markers>),
    /// Isolated transparency group. Excluded child indices affect only measurement.
    Opacity {
        opacity: f32,
        items: Vec<Item>,
        excluded: Vec<usize>,
    },
    /// Open or closed polyline.
    Line {
        /// Vertices in order.
        pts: Vec<P>,
        /// Whether the last point joins the first.
        closed: bool,
        /// Stroke and fill.
        style: Style,
    },
    /// Cubic Bézier from `p0` to `p3`.
    Curve {
        /// Start point.
        p0: P,
        /// First control point.
        c1: P,
        /// Second control point.
        c2: P,
        /// End point.
        p3: P,
        /// Stroke and fill.
        style: Style,
    },
    /// Circular arc, from `from` to `to`, turning the way the sign of
    /// `to - from` says: counter-clockwise when it is positive.
    Arc {
        /// Centre.
        center: P,
        /// Radius.
        r: f32,
        /// Start angle in degrees.
        from: f32,
        /// End angle in degrees, folded to `from + span` with `span` signed in
        /// `-360..360` — an arc never turns a full circle (see the compiler's
        /// `arc_span`), so one span describes it for every backend.
        to: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// Annular sector: the ring between two radii, one arc to the other.
    ///
    /// Its own item rather than a closed `Line`, because the shape is **not**
    /// convex: a fan from one vertex fills the space between the two arcs,
    /// which is exactly the part that must stay empty. A wheel, a donut chart
    /// and a progress ring are all this shape.
    Wedge {
        /// Centre of both arcs.
        center: P,
        /// Inner radius.
        inner: f32,
        /// Outer radius.
        outer: f32,
        /// Start angle in degrees.
        from: f32,
        /// End angle in degrees, turning the way the sign of `to - from` says
        /// (the same reading `arc` has), folded to `from + span` with `span`
        /// signed in `-360..360`.
        to: f32,
        /// Stroke and fill. `fill` paints the ring, `stroke` its outline.
        style: Style,
    },
    /// Axis-aligned rectangle with an optional corner radius.
    Rect {
        /// Lower-left corner.
        min: P,
        /// Upper-right corner.
        max: P,
        /// Corner radius, `0.0` for square corners.
        radius: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// A path built out of segments: what a rounded corner needs.
    ///
    /// The three simple variants stay for the shapes that are one thing —
    /// a polyline, one cubic, one arc. This one is "several of those joined",
    /// which is the only form a corner can be drawn in: four sides and four
    /// arcs is not four statements, it is one stroke with eight pieces.
    ///
    /// More than one subpath is what `paths` asks for: TikZ's one path with a
    /// move-to in the middle. It is the only way to fill a union of pieces
    /// once — two fills of two touching shapes leave a second layer of ink
    /// where they overlap.
    Path {
        /// The subpaths, in the order they are travelled.
        subpaths: Vec<Subpath>,
        /// Stroke and fill.
        style: Style,
    },
    /// Circle.
    Circle {
        /// Centre.
        center: P,
        /// Radius.
        r: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// Ellipse, with its own two half axes.
    ///
    /// Its own variant rather than a `Circle` with two radii: a circle has one
    /// number, and every consumer that asks for it (`meet`, the radius in a
    /// diagnostic) would have to decide which of the two it meant.
    Ellipse {
        /// Centre.
        center: P,
        /// Half the width.
        rx: f32,
        /// Half the height.
        ry: f32,
        /// Stroke and fill.
        style: Style,
    },
    /// Run of text, set on its baseline.
    Text {
        /// Baseline point, on the anchor edge.
        pos: P,
        /// Which horizontal edge `pos` refers to.
        anchor: Anchor,
        /// The string.
        text: String,
        /// Font size in logical pixels.
        size: f32,
        /// Colour.
        color: Rgba,
        /// Which face the run is set in: prose, or the monospaced one for
        /// numbers and residues.
        face: Face,
        /// Which cut of that face: upright, bold, leaning, or both.
        ///
        /// This is what the words were *measured* in, not only what they look
        /// like: a bold run is wider, and a viewer that draws it in a face of
        /// its own still gets the positions the layout gave it.
        cut: Cut,
        /// How far the run is turned, in degrees counter-clockwise, about the
        /// middle of its own box. `0.0` for an upright run, which is almost
        /// every run: this is for labels that read along a radius.
        rotate: f32,
        /// The width this run was measured at, when another colour follows it
        /// on the same line.
        ///
        /// A line of several inks is laid out by adding up measured widths, so
        /// the position of the second colour is a claim about how wide the
        /// first one is. A viewer whose font is not the one those numbers came
        /// from draws the second word inside the first; SVG can be told the
        /// width instead (`textLength`), so the number travels with the run.
        /// `None` for a run that stands alone: its own width is nobody's move.
        text_length: Option<f32>,
    },
    /// Formula set by the math engine.
    ///
    /// Writers use the resolved drawing commands in `parts`. Source, input
    /// colour and style are metadata and never trigger layout during export.
    Math {
        /// Baseline point, on the anchor edge.
        pos: P,
        /// Which horizontal edge `pos` refers to.
        anchor: Anchor,
        /// Degrees counter-clockwise about the measured box center.
        rotate: f32,
        /// Original formula text (TeX or chemical notation). The historical
        /// field name is retained for callers that construct items directly.
        latex: String,
        /// Font size in logical pixels.
        size: f32,
        /// Colour.
        color: Rgba,
        /// Display or inline.
        style: MathStyle,
        /// Measured box.
        metrics: MathBox,
        /// Drawable pieces, in the formula's own frame.
        parts: MathLayout,
    },
    /// Named position. Draws nothing unless `dot` is set.
    Point {
        /// Location.
        pos: P,
        /// Name, for later references.
        name: String,
        /// Draw a small disc at the point.
        dot: bool,
        /// Stroke and fill, used only when `dot` is set.
        style: Style,
    },
    /// Items in a `group(clip="window")`. Only the geometry of the
    /// named shape or path contributes to the mask and the page bounds.
    Clip {
        /// The region. Only its geometry is used.
        region: Box<Item>,
        /// What is shown through it.
        items: Vec<Item>,
    },
}

impl Item {
    /// Whether every geometric number in this item is finite.
    pub fn geometry_is_finite(&self) -> bool {
        let finite = match self {
            Item::Markers(batch) => {
                // Min/max can discard a NaN radius between two finite circles.
                batch.centers.iter().enumerate().all(|(i, p)| {
                    p.is_finite()
                        && match &batch.mark {
                            MarkerKind::Circles(disks) => disks.radius_at(i).is_finite(),
                            MarkerKind::Outline(_) => true,
                        }
                }) && batch
                    .extremes()
                    .is_none_or(|items| items.iter().all(Item::geometry_is_finite))
            }
            Item::Line { pts, .. } => pts.iter().all(|p| p.is_finite()),
            Item::Curve { p0, c1, c2, p3, .. } => {
                p0.is_finite() && c1.is_finite() && c2.is_finite() && p3.is_finite()
            }
            Item::Arc {
                center,
                r,
                from,
                to,
                ..
            } => {
                center.is_finite() && r.is_finite() && from.is_finite() && to.is_finite()
            }
            Item::Wedge {
                center,
                inner,
                outer,
                from,
                to,
                ..
            } => {
                center.is_finite()
                    && inner.is_finite()
                    && outer.is_finite()
                    && from.is_finite()
                    && to.is_finite()
            }
            Item::Rect {
                min, max, radius, ..
            } => min.is_finite() && max.is_finite() && radius.is_finite(),
            Item::Path { subpaths, .. } => subpaths.iter().all(|subpath| {
                subpath.start.is_finite()
                    && subpath.segs.iter().all(|seg| match seg {
                        Seg::Line(to) => to.is_finite(),
                        Seg::Curve { c1, c2, to } => {
                            c1.is_finite() && c2.is_finite() && to.is_finite()
                        }
                    })
            }),
            Item::Circle { center, r, .. } => center.is_finite() && r.is_finite(),
            Item::Ellipse { center, rx, ry, .. } => {
                center.is_finite() && rx.is_finite() && ry.is_finite()
            }
            Item::Text {
                pos,
                size,
                rotate,
                text_length,
                ..
            } => {
                pos.is_finite()
                    && size.is_finite()
                    && rotate.is_finite()
                    && text_length.is_none_or(f32::is_finite)
            }
            Item::Math {
                pos,
                rotate,
                size,
                metrics,
                parts,
                ..
            } => {
                pos.is_finite()
                    && size.is_finite()
                    && rotate.is_finite()
                    && metrics.width.is_finite()
                    && metrics.ascent.is_finite()
                    && metrics.descent.is_finite()
                    && parts.width.is_finite()
                    && parts.height.is_finite()
                    && parts.depth.is_finite()
                    && parts.baseline.is_finite()
                    && parts.axis.is_finite()
                    && parts.projected(*size).all(|p| p.geometry_is_finite())
            }
            Item::Point { pos, .. } => pos.is_finite(),
            Item::Opacity { opacity, items, .. } => {
                (0.0..=1.0).contains(opacity)
                    && items.iter().all(Item::geometry_is_finite)
            }
            Item::Clip { region, items } => {
                region.geometry_is_finite() && items.iter().all(Item::geometry_is_finite)
            }
        };
        finite && self.style().is_none_or(Style::geometry_is_finite)
    }
}

impl Item {
    /// A path of one subpath, which is what every statement but `paths` draws.
    pub fn path(start: P, segs: Vec<Seg>, closed: bool, style: Style) -> Self {
        Item::Path {
            subpaths: vec![Subpath::new(start, segs, closed)],
            style,
        }
    }

    /// Radius of a named point's dot in logical pixels.
    pub const DOT_RADIUS: f32 = 2.;

    /// Center and ink of a visible named point. A dot has one colour, with
    /// the fill taking precedence over the stroke.
    pub fn dot(&self) -> Option<(P, Rgba)> {
        let Item::Point {
            pos,
            dot: true,
            style,
            ..
        } = self
        else {
            return None;
        };
        let ink = style.fill.map(|paint| paint.at(1.)).or(style.stroke)?;
        Some((*pos, ink))
    }

    /// The style this item is drawn with, for the items that have one.
    ///
    /// Includes paths with arrowheads or fading masks, even when the path
    /// itself has no visible stroke.
    pub fn style(&self) -> Option<&Style> {
        match self {
            Item::Line { style, .. }
            | Item::Curve { style, .. }
            | Item::Arc { style, .. }
            | Item::Wedge { style, .. }
            | Item::Rect { style, .. }
            | Item::Path { style, .. }
            | Item::Circle { style, .. }
            | Item::Ellipse { style, .. } => Some(style),
            _ => None,
        }
    }

    /// [`Item::style`], to write through.
    pub fn style_mut(&mut self) -> Option<&mut Style> {
        match self {
            Item::Line { style, .. }
            | Item::Curve { style, .. }
            | Item::Arc { style, .. }
            | Item::Wedge { style, .. }
            | Item::Rect { style, .. }
            | Item::Path { style, .. }
            | Item::Circle { style, .. }
            | Item::Ellipse { style, .. } => Some(style),
            _ => None,
        }
    }
}
