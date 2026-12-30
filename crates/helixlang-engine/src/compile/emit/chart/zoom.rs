//! Bound distant chart geometry in local coordinates before rounding to the IR.
use super::{
    Axis, Diag, Interpolation, Item, Paint, Plot, Position, Sample, Series, Style, area,
    interpolate::{controls, narrow},
};
use crate::ir::{Seg, Subpath};
use kurbo::{CubicBez, Line, ParamCurve, ParamCurveArclen, PathSeg, Point};
use std::ops::Range;

const MARGIN: f32 = 32768.;

impl Axis {
    // Beyond 2^15 pixels the spacing of f32 positions is at least 1/256 px.
    pub(super) fn remote(&self, at: f32) -> bool {
        self.windowed && (at < -MARGIN || at > self.length + MARGIN)
    }

    pub(super) fn outside(&self, a: f64, b: f64) -> bool {
        self.windowed
            && (self.transform(a.max(b)) <= self.min
                || self.transform(a.min(b)) >= self.max)
    }

    // Axis-aligned fills need no interpolation in the other dimension.
    pub(super) fn interval(&self, a: f64, b: f64) -> Option<(f32, f32)> {
        let (l, r) = (self.map(a), self.map(b));
        if self.windowed && (self.remote(l) || self.remote(r) || l == r) {
            if self.outside(a, b) {
                return None;
            }
            let trim = |v: f32| v.clamp(-4., self.length + 4.);
            return Some((trim(l), trim(r)));
        }
        Some((l, r))
    }

    fn project(&self, v: f64) -> f64 {
        crate::chart::fraction(self.transform(v), [self.min, self.max])
            * f64::from(self.length)
    }

    pub(super) fn resolved(&self, a: f64, b: f64) -> bool {
        let (left, right) = (self.map(a), self.map(b));
        left < right || (self.remote(left) && self.project(a) < self.project(b))
    }
}

impl Position<'_> {
    pub(super) fn distant(&self, s: &Series, run: &[Sample]) -> Option<usize> {
        if !(self.domain.windowed || self.values.windowed) || s.scatter || run.len() < 2
        {
            return None;
        }
        let x = self.domain;
        let y = self.values;
        run.iter().position(|&(a, b, e)| {
            x.remote(x.map(a))
                || if s.band.is_some() {
                    y.remote(y.map(b - e)) || y.remote(y.map(b + e))
                } else {
                    y.remote(y.map(b)) || (s.area.is_some() && y.remote(y.map(e)))
                }
        })
    }
}

// The four inequalities are expressed as signed distances, positive inside.
// Every chart segment, including a Steffen cubic, is monotone in each axis.
#[derive(Clone, Copy)]
struct Side {
    x: bool,
    lower: bool,
    limit: f64,
}

impl Side {
    fn distance(self, p: Point) -> f64 {
        let v = if self.x { p.x } else { p.y };
        if self.lower {
            v - self.limit
        } else {
            self.limit - v
        }
    }

    fn trim(self, seg: PathSeg, range: &mut Range<f64>) -> bool {
        let a = self.distance(seg.start());
        let b = self.distance(seg.end());
        if a >= 0. && b >= 0. {
            return true;
        }
        if a < 0. && b < 0. {
            return false;
        }
        let t = if matches!(seg, PathSeg::Line(_)) {
            a / (a - b)
        } else {
            // Bisection also covers a flat tangent at the boundary.
            let (mut lo, mut hi) = (0_f64, 1_f64);
            for _ in 0..56 {
                let mid = lo.midpoint(hi);
                if (self.distance(seg.eval(mid)) < 0.) == (a < 0.) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            lo.midpoint(hi)
        };
        if a < 0. {
            range.start = range.start.max(t);
        } else {
            range.end = range.end.min(t);
        }
        range.start < range.end
    }
}

fn line(a: Point, b: Point) -> PathSeg {
    PathSeg::Line(Line::new(a, b))
}

fn cubic([a, b, c, d]: [Point; 4]) -> PathSeg {
    PathSeg::Cubic(CubicBez::new(a, b, c, d))
}

// Each half-plane needs only its first and last intersection. Connectors
// outside the actual clip preserve winding and corners enclosed by the fill.
fn trim_fill(
    mut path: impl Iterator<Item = PathSeg>,
    side: Side,
) -> impl Iterator<Item = PathSeg> {
    let (mut first, mut last, mut pending) = (None, None, None);
    std::iter::from_fn(move || {
        if let Some(part) = pending.take() {
            return Some(part);
        }
        for seg in path.by_ref() {
            let mut range = 0.0..1.0;
            if !side.trim(seg, &mut range) {
                continue;
            }
            let part = if range == (0.0..1.0) {
                seg
            } else {
                seg.subsegment(range)
            };
            first.get_or_insert(part.start());
            if let Some(end) = last.replace(part.end())
                && end != part.start()
            {
                pending = Some(part);
                return Some(line(end, part.start()));
            }
            return Some(part);
        }
        let (start, end) = (first.take()?, last.take()?);
        (end != start).then(|| line(end, start))
    })
}

impl Plot<'_, '_> {
    fn zoom_fill(
        &mut self,
        contour: impl Iterator<Item = PathSeg>,
        [left, right, bottom, top]: [Side; 4],
        smooth: bool,
        style: Style,
    ) {
        let across = trim_fill(trim_fill(contour, left), right);
        let visible = trim_fill(trim_fill(across, bottom), top);
        if smooth {
            self.zoom_path(&visible.collect::<Vec<_>>(), true, style);
        } else {
            let pts: Vec<_> = visible
                .map(|s| self.frame.apply(narrow(s.start())))
                .collect();
            if !pts.is_empty() {
                self.compiler.push(Item::Line {
                    pts,
                    closed: true,
                    style,
                });
            }
        }
    }

    fn zoom_path(&mut self, parts: &[PathSeg], closed: bool, style: Style) {
        if parts.is_empty() {
            return;
        }
        if parts.iter().all(|s| matches!(s, PathSeg::Line(_))) {
            let mut pts = Vec::with_capacity(parts.len() + 1);
            pts.push(narrow(parts[0].start()));
            pts.extend(parts.iter().map(|s| narrow(s.end())));
            if !closed {
                self.line(pts, &style);
                return;
            }
            if pts.first() == pts.last() {
                pts.pop();
            }
            for p in &mut pts {
                *p = self.frame.apply(*p);
            }
            self.compiler.push(Item::Line { pts, closed, style });
            return;
        }
        self.compiler.push(Item::Path {
            subpaths: vec![self.zoom_subpath(parts, closed)],
            style,
        });
    }

    fn zoom_subpath(&self, parts: &[PathSeg], closed: bool) -> Subpath {
        let map = |p| self.frame.apply(narrow(p));
        let start = map(parts[0].start());
        let segs = parts
            .iter()
            .map(|part| match part {
                PathSeg::Line(l) => Seg::Line(map(l.p1)),
                PathSeg::Cubic(c) => Seg::Curve {
                    c1: map(c.p1),
                    c2: map(c.p2),
                    to: map(c.p3),
                },
                PathSeg::Quad(_) => {
                    unreachable!("chart interpolation is linear or cubic")
                }
            })
            .collect();
        Subpath {
            start,
            segs,
            closed,
        }
    }

    fn zoom_stroke(
        &mut self,
        segments: impl Iterator<Item = PathSeg>,
        sides: [Side; 4],
        mut style: Style,
    ) {
        let period = style
            .dash
            .map(|d| d.parts().iter().map(|&v| f64::from(v)).sum::<f64>());
        let mut phase = f64::from(style.dashphase);
        let mut parts = Vec::new();
        let mut subpaths = Vec::new();
        let mut connected = false;
        let mut shared_alpha = None;
        for seg in segments {
            let mut range = 0.0..1.0;
            let visible = sides.iter().all(|side| side.trim(seg, &mut range));
            if visible {
                if !connected && !parts.is_empty() {
                    // Dash phases require separate paths. Once the stroke
                    // splits, composite its opacity once for the entire run.
                    if period.is_some() {
                        if let Some(color) = &mut style.stroke
                            && color.a < 1.
                        {
                            shared_alpha = Some((self.compiler.items.len(), color.a));
                            color.a = 1.;
                        }
                        self.zoom_path(&parts, false, style.clone());
                    } else {
                        subpaths.push(self.zoom_subpath(&parts, false));
                    }
                    parts.clear();
                }
                if parts.is_empty()
                    && let Some(period) = period
                {
                    let skipped = if range.start > 0. {
                        seg.subsegment(0.0..range.start).arclen(0.0001)
                    } else {
                        0.
                    };
                    style.dashphase = (phase + skipped).rem_euclid(period) as f32;
                }
                parts.push(if range == (0.0..1.0) {
                    seg
                } else {
                    seg.subsegment(range.clone())
                });
            }
            connected = visible && range.end == 1.;
            if let Some(period) = period {
                phase = (phase + seg.arclen(0.0001)).rem_euclid(period);
            }
        }
        if subpaths.is_empty() {
            self.zoom_path(&parts, false, style);
            if let Some((start, opacity)) = shared_alpha {
                self.compiler.fold_opacity(start, opacity);
            }
        } else {
            subpaths.push(self.zoom_subpath(&parts, false));
            self.compiler.push(Item::Path { subpaths, style });
        }
    }

    pub(super) fn zoom_run(
        &mut self,
        s: &Series,
        run: &[Sample],
        pos: &Position,
        offset: usize,
        far: usize,
    ) -> Result<(), Diag> {
        let problem = |i: usize, reason: &str| Diag {
            line: s.line,
            col: 1,
            msg: format!(
                "Cannot project data row {} into this window: {reason}. Use a wider window or rescale the data",
                offset + i + 1
            ),
        };
        if s.style.fading.is_some()
            || s.style.fill.is_some_and(|p| !matches!(p, Paint::Solid(_)))
        {
            return Err(problem(
                far,
                "shortening the path would change its gradient or fading",
            ));
        }
        let pad = 4. + f64::from(s.style.edge() * s.style.miterlimit.max(1.));
        if pad > f64::from(MARGIN) {
            return Err(problem(far, "stroke too wide for a reliable intersection"));
        }
        let sides = [
            Side {
                x: true,
                lower: true,
                limit: -pad,
            },
            Side {
                x: true,
                lower: false,
                limit: f64::from(pos.domain.length) + pad,
            },
            Side {
                x: false,
                lower: true,
                limit: -pad,
            },
            Side {
                x: false,
                lower: false,
                limit: f64::from(pos.values.length) + pad,
            },
        ];
        let smooth =
            matches!(s.interpolation, Interpolation::Monotone { .. }) && run.len() > 2;
        // The area caller has checked the complete x ordering. Linear and
        // stepped edges need just one neighbour on either side of the frame.
        // Smooth edges still need all their tangents and crossing checks.
        let mut rows = 0..run.len();
        if s.area.is_some() && !smooth && pos.domain.windowed {
            let before =
                run.partition_point(|p| pos.domain.project(p.0) < sides[0].limit);
            let after =
                run.partition_point(|p| pos.domain.project(p.0) <= sides[1].limit);
            rows = before.saturating_sub(1)..(after + 1).min(run.len());
            if rows.len() < 2 {
                return Ok(());
            }
        }
        let project = |value: fn(f64, f64) -> f64| -> Result<Vec<Point>, Diag> {
            let mut pts: Vec<Point> = Vec::with_capacity(rows.len());
            for i in rows.clone() {
                let (a, b, e) = run[i];
                let x = if pos.dodge.is_some() {
                    f64::from(pos.center(a))
                } else {
                    pos.domain.project(a)
                };
                let y = pos.values.project(value(b, e));
                // Reserve subpixel precision for the subsequent intersection.
                if x.abs().max(y.abs()) > (1_u64 << 41) as f64 {
                    return Err(problem(
                        i,
                        "insufficient precision for a reliable intersection",
                    ));
                }
                let q = Point::new(x, y);
                if let Some(&prev) = pts.last() {
                    if matches!(s.interpolation, Interpolation::Monotone { .. })
                        && pos.dodge.is_none()
                        && !pos.domain.resolved(run[i - 1].0, a)
                    {
                        return Err(s.interpolation.order_error(offset + i + 1));
                    }
                    s.interpolation
                        .between(prev, q, offset + i + 1, |p| pts.push(p))?;
                }
                pts.push(q);
            }
            Ok(pts)
        };
        let high = if s.band.is_some() {
            project(|b, e| b + e)?
        } else {
            project(|b, _| b)?
        };
        if s.area.is_some() || s.band.is_some() {
            let mut low = if s.band.is_some() {
                project(|b, e| b - e)?
            } else {
                project(|_, e| e)?
            };
            if smooth && s.area.is_some_and(|a| a.interval) {
                for (i, (a, b)) in controls(&high, |p| p)
                    .zip(controls(&low, |p| p))
                    .enumerate()
                {
                    if area::crosses(std::array::from_fn(|j| a[j].y - b[j].y)) {
                        return Err(problem(i, "monotone area boundaries cross"));
                    }
                }
            }
            let style = if let Some(color) = s.band {
                Style {
                    stroke: None,
                    fill: Some(Paint::Solid(color)),
                    ..Style::default()
                }
            } else {
                s.style.clone()
            };
            // Reverse only after expanding steps and validating both edges.
            low.reverse();
            let right = line(*high.last().unwrap(), low[0]);
            let left = line(*low.last().unwrap(), high[0]);
            if smooth {
                let contour = controls(&high, |p| p)
                    .map(cubic)
                    .chain([right])
                    .chain(controls(&low, |p| p).map(cubic))
                    .chain([left]);
                self.zoom_fill(contour, sides, true, style);
            } else {
                let contour = high
                    .windows(2)
                    .map(|p| line(p[0], p[1]))
                    .chain([right])
                    .chain(low.windows(2).map(|p| line(p[0], p[1])))
                    .chain([left]);
                self.zoom_fill(contour, sides, false, style);
            }
            if s.area.is_some() {
                return Ok(());
            }
        }
        let pts = if s.band.is_some() {
            project(|b, _| b)?
        } else {
            high
        };
        if smooth {
            self.zoom_stroke(controls(&pts, |p| p).map(cubic), sides, s.style.clone());
        } else {
            self.zoom_stroke(
                pts.windows(2).map(|p| line(p[0], p[1])),
                sides,
                s.style.clone(),
            );
        }
        Ok(())
    }
}
