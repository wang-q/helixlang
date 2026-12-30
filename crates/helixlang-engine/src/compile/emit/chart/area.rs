//! A signed height above zero, or two independently measured endpoints.
use super::{
    Compiler, Diag, Ink, Interpolation, Item, Key, Keys, P, Plot, Position, Sample,
    Series, Style, err, interpolate::cubics, runs,
};
use crate::ir::{Seg, Subpath};

#[derive(Clone, Copy)]
pub(super) struct Area {
    pub(super) interval: bool,
    line: u32,
    col: u32,
}

impl Area {
    pub(super) fn read(keys: &Keys, series: &Key) -> Result<Self, Diag> {
        let get = |name| Key::find(&keys.items, name);
        if let Some(key) = get("error") {
            return Err(err(
                key,
                "An area requires `y` or both `low` and `high`, not `error`",
            ));
        }
        let interval = get("y").is_none();
        if interval {
            if get("low").is_none() || get("high").is_none() {
                return Err(err(
                    series,
                    "An area requires `y` or both `low` and `high`",
                ));
            }
        } else if let Some(key) = get("low").or_else(|| get("high")) {
            return Err(err(key, "An area cannot combine `y` with `low` or `high`"));
        }
        let x = get("x").unwrap_or(series);
        Ok(Self {
            interval,
            line: x.line,
            col: x.col,
        })
    }

    pub(super) fn order_error(self, row: usize, reason: &str) -> Diag {
        Diag {
            line: self.line,
            col: self.col,
            msg: format!("{reason} at data row {row}"),
        }
    }

    pub(super) fn check_runs(self, points: &[Sample], gap: f64) -> Result<(), Diag> {
        if let Some(i) = points.windows(2).position(|p| p[0].0 > p[1].0) {
            return Err(self.order_error(i + 2, "Area x positions cannot decrease"));
        }
        let mut row = 1;
        for run in runs(points, gap) {
            if run[0].0 == run[run.len() - 1].0 {
                return Err(self.order_error(
                    row + run.len() - 1,
                    "Each area segment needs at least two distinct x positions",
                ));
            }
            row += run.len();
        }
        Ok(())
    }
}

pub(super) fn check_interval(
    key: &Key,
    high: f64,
    low: f64,
    index: usize,
) -> Result<(), Diag> {
    if low > high {
        return Err(err(
            key,
            format!(
                "Area `high` must be at least `low` at data row {}",
                index + 1
            ),
        ));
    }
    Ok(())
}

impl Compiler<'_> {
    pub(super) fn area_style(
        &mut self,
        keys: Keys,
        series: &Key,
    ) -> Result<Style, Diag> {
        if let Some(key) = keys
            .items
            .iter()
            .find(|key| !matches!(key.name.as_str(), "fill" | "shading"))
        {
            return Err(err(
                key,
                format!("Unsupported area series key `{}`", key.name),
            ));
        }
        let mut keys = Keys::new(keys.items);
        let (style, _) = self.resolve_ink(&mut keys, Ink::Fill);
        self.report_leftovers(&keys);
        if !style
            .fill
            .is_some_and(|paint| paint.at(0.).a > 0. || paint.at(1.).a > 0.)
        {
            return Err(err(series, "An area requires a visible fill"));
        }
        Ok(style)
    }
}

// Both cubics have identical x coordinates. Check their vertical separation
// at the stationary points, including the case of a quadratic height.
pub(super) fn crosses([a, b, c, d]: [f64; 4]) -> bool {
    if b >= 0. && c >= 0. {
        return false;
    }
    let roots = kurbo::common::solve_quadratic(
        b - a,
        2. * (c - 2. * b + a),
        d - 3. * c + 3. * b - a,
    );
    let tol = 16. * f64::EPSILON * a.max(b.abs()).max(c.abs()).max(d);
    roots.into_iter().any(|t| {
        let u = 1. - t;
        t > 0.
            && t < 1.
            && a * u * u * u + 3. * b * u * u * t + 3. * c * u * t * t + d * t * t * t
                < -tol
    })
}

impl Plot<'_, '_> {
    pub(super) fn area(
        &mut self,
        area: Area,
        s: &Series,
        points: &[Sample],
        pos: &Position,
    ) -> Result<(), Diag> {
        let (x, y) = (pos.domain, pos.values);
        // Check the original neighbours, including those separated by a gap.
        // Remote edges are intersected before casting to the drawing precision.
        for (i, pair) in points.windows(2).enumerate() {
            let (a, b) = (pair[0].0, pair[1].0);
            if a != b && !x.resolved(a, b) {
                return Err(area.order_error(
                    i + 2,
                    "Distinct area x values must map to distinct positions",
                ));
            }
        }
        let mut row = 0;
        for run in runs(points, s.gap) {
            if let Some(i) = pos.distant(s, run) {
                self.zoom_run(s, run, pos, row, i)?;
                row += run.len();
                continue;
            }
            let mut upper = Vec::with_capacity(run.len());
            let mut lower = Vec::with_capacity(run.len());
            let first_row = row + 1;
            // Build both edges forward: reversing the inputs would reverse step timing.
            for &(a, high, low) in run {
                row += 1;
                let at = x.map(a);
                s.interpolation
                    .append(&mut upper, P::new(at, y.map(high)), row)?;
                s.interpolation
                    .append(&mut lower, P::new(at, y.map(low)), row)?;
            }
            let style = s.style.clone();
            if let Interpolation::Monotone { line, col } = s.interpolation
                && run.len() > 2
            {
                let n = run.len() - 1;
                let mut segs = vec![Seg::Line(self.frame.apply(lower[n])); 2 * n + 1];
                let curve = |c1, c2, to| Seg::Curve {
                    c1: self.frame.apply(c1),
                    c2: self.frame.apply(c2),
                    to: self.frame.apply(to),
                };
                for (i, (hi, lo)) in cubics(&upper).zip(cubics(&lower)).enumerate() {
                    if area.interval
                        && crosses(std::array::from_fn(|j| {
                            f64::from(hi[j].y) - f64::from(lo[j].y)
                        }))
                    {
                        let r = first_row + i;
                        return Err(Diag {
                            line,
                            col,
                            msg: format!(
                                "Monotone area boundaries cross between data rows {r} and {}. Use linear interpolation or revise the endpoints",
                                r + 1
                            ),
                        });
                    }
                    segs[i] = curve(hi[1], hi[2], hi[3]);
                    segs[2 * n - i] = curve(lo[2], lo[1], lo[0]);
                }
                let path = Subpath {
                    start: self.frame.apply(upper[0]),
                    segs,
                    closed: true,
                };
                self.compiler.push(Item::Path {
                    subpaths: vec![path],
                    style,
                });
            } else {
                upper.extend(lower.into_iter().rev());
                for p in &mut upper {
                    *p = self.frame.apply(*p);
                }
                self.compiler.push(Item::Line {
                    pts: upper,
                    closed: true,
                    style,
                });
            }
        }
        Ok(())
    }
}
