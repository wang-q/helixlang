//! Borrowed point and line charts for figure and terminal output.
use crate::{Anchor, Cut, Face, Figure, Font, Item, P, Rgba, Style, figure_of};

/// Subtract validated numbers without merging adjacent integers above 2^53.
pub(crate) fn difference(v: &crate::expr::Value, origin: &crate::expr::Value) -> f64 {
    use crate::expr::Value::{Float, Int};
    let mixed = |i: i64, f: f64| {
        let rounded = i as f64;
        (rounded - f) + (i128::from(i) - rounded as i128) as f64
    };
    match (v, origin) {
        (Int(x), Int(y)) => (i128::from(*x) - i128::from(*y)) as f64,
        (Float(x), Float(y)) => x - y,
        (Int(x), Float(y)) => mixed(*x, *y),
        (Float(x), Int(y)) => -mixed(*y, *x),
        _ => unreachable!("validated chart values"),
    }
}

/// Fraction along a validated linear axis, before output-specific rounding.
pub(crate) fn fraction(v: f64, [lo, hi]: [f64; 2]) -> f64 {
    (v - lo) / (hi - lo)
}
#[test]
fn euro_thresholds() {
    for (raw, want) in [(0.14, 0.1), (1.5, 2.), (3., 5.), (7., 10.), (20., 20.)] {
        assert_eq!(nice(raw), want);
    }
}

// TikZ datavisualization's "euro about strategy".
pub(crate) fn nice(raw: f64) -> f64 {
    let power = 10f64.powf(raw.log10().floor());
    let m = raw / power;
    power
        * if m < 1.5 {
            1.
        } else if m < 3. {
            2.
        } else if m < 7. {
            5.
        } else {
            10.
        }
}

pub(crate) fn ticks([lo, hi]: [f64; 2]) -> Vec<(f64, String)> {
    let format = |v: f64| {
        let plain = v.to_string();
        let exp = format!("{v:e}");
        if plain.len() > 8 && exp.len() < plain.len() {
            exp
        } else {
            plain
        }
    };
    let mut out = vec![(lo, format(lo))];
    let step = nice((hi - lo) / 4.);
    if step.is_finite() && step > 0. {
        for i in 0..=7 {
            let v = ((lo / step).ceil() + f64::from(i)) * step;
            if v > out.last().unwrap().0 && v < hi {
                let clean = if step >= 1. {
                    v
                } else {
                    let digits = (-step.log10()).ceil() as usize;
                    format!("{v:.digits$}").parse().unwrap_or(v)
                };
                if clean > out.last().unwrap().0 && clean < hi {
                    out.push((clean, format(clean)));
                }
            }
        }
    }
    out.push((hi, format(hi)));
    out
}
/// A named set of observations or samples of a caller-computed fit.
pub struct Series<'a> {
    pub label: &'a str,
    pub points: &'a [(f64, f64)],
    pub marker: char,
    pub connect: bool,
}

/// A linear chart. Titles are ordered x, y. Series order determines legend and paint order.
pub struct Chart<'a> {
    pub series: &'a [Series<'a>],
    pub x: [f64; 2],
    pub y: [f64; 2],
    pub titles: [&'a str; 2],
}

const COLORS: [Rgba; 6] = [
    Rgba::rgb(0.75, 0.12, 0.16),
    Rgba::rgb(0.1, 0.52, 0.24),
    Rgba::rgb(0.73, 0.46, 0.02),
    Rgba::rgb(0.12, 0.32, 0.75),
    Rgba::rgb(0.61, 0.18, 0.62),
    Rgba::rgb(0., 0.49, 0.55),
];

impl Chart<'_> {
    pub(crate) fn layers(&self) -> impl Iterator<Item = (usize, &Series<'_>)> {
        self.series
            .iter()
            .enumerate()
            .map(|(i, s)| (i % COLORS.len(), s))
    }
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.series.is_empty() {
            return Err("Expected at least one series".into());
        }
        for [lo, hi] in [self.x, self.y] {
            if hi <= lo || !(hi - lo).is_finite() {
                return Err("Expected finite increasing axis limits".into());
            }
        }
        if self.titles.iter().any(|t| t.chars().any(char::is_control)) {
            return Err("Invalid chart title".into());
        }
        for s in self.series {
            if s.marker.is_control()
                || s.marker.is_whitespace()
                || s.label.trim().is_empty()
                || s.label.chars().any(char::is_control)
            {
                return Err("Invalid series marker or label".into());
            }
        }
        Ok(())
    }
    /// Render directly into character cells without allocating figure items.
    #[cfg(feature = "png")]
    pub fn terminal(&self, opt: &crate::terminal::Options) -> Result<String, String> {
        crate::terminal::series_chart(self.series, self.x, self.y, self.titles, opt)
    }
    /// Build a figure with a plot area in logical pixels. Labels extend outside it.
    pub fn figure(&self, width: f32, height: f32) -> Result<Figure, String> {
        self.validate()?;
        if ![width, height].iter().all(|v| v.is_finite() && *v > 0.) {
            return Err("Expected positive finite chart dimensions".into());
        }
        let mut items = Vec::new();
        let ink = Rgba::rgb(0.12, 0.14, 0.18);
        let font = Font::builtin();
        let text = |x, y, t: &str, anchor, color| Item::Text {
            pos: P::new(x, y - 12. * font.half()),
            anchor,
            text: t.into(),
            size: 12.,
            color,
            face: Face::Ui,
            cut: Cut::Plain,
            rotate: 0.,
            text_length: None,
        };
        let line = |pts, color| Item::Line {
            pts,
            closed: false,
            style: Style {
                stroke: Some(color),
                width: 1.,
                ..Default::default()
            },
        };
        let point = |a, b| {
            P::new(
                fraction(a, self.x) as f32 * width,
                fraction(b, self.y) as f32 * height,
            )
        };
        items.push(line(
            vec![P::new(0., height), P::new(0., 0.), P::new(width, 0.)],
            ink,
        ));
        for (horizontal, range, len) in [(true, self.x, width), (false, self.y, height)]
        {
            let mut end = f32::NEG_INFINITY;
            let labels = ticks(range);
            let half = |t: &str| {
                if horizontal {
                    font.width(t, 12.) / 2.
                } else {
                    7.
                }
            };
            let limit = len - half(&labels.last().unwrap().1);
            for (v, t) in labels {
                let at = fraction(v, range) as f32 * len;
                let h = half(&t);
                if v != range[1] && at + h + 4. > limit {
                    if v == range[0] {
                        return Err("Chart too small for endpoint labels".into());
                    }
                    continue;
                }
                if at - h < end {
                    continue;
                }
                end = at + h + 4.;
                if horizontal {
                    items.push(line(vec![P::new(at, 0.), P::new(at, -5.)], ink));
                    items.push(text(at, -18., &t, Anchor::Center, ink));
                } else {
                    items.push(line(vec![P::new(0., at), P::new(-5., at)], ink));
                    items.push(text(-10., at, &t, Anchor::East, ink));
                }
            }
        }
        if !self.titles[0].is_empty() {
            items.push(text(width / 2., -39., self.titles[0], Anchor::Center, ink));
        }
        if !self.titles[1].is_empty() {
            items.push(text(0., height + 20., self.titles[1], Anchor::West, ink));
        }
        let mut legend_y = height;
        let legend_x = width + 20. + (font.width(self.titles[1], 12.) - width).max(0.);
        for (slot, s) in self.layers() {
            let color = COLORS[slot];
            let marker = s.marker.to_string();
            let mut path = Vec::new();
            for &(a, b) in s.points {
                if !(self.x[0]..=self.x[1]).contains(&a)
                    || !(self.y[0]..=self.y[1]).contains(&b)
                {
                    return Err("Chart value outside axis limits".into());
                }
                if s.connect {
                    path.push(point(a, b));
                }
            }
            if path.len() > 1 {
                items.push(line(path, color));
            }
            for &(a, b) in s.points {
                let p = point(a, b);
                items.push(text(p.x, p.y, &marker, Anchor::Center, color));
            }
            items.push(text(legend_x, legend_y, &s.legend(), Anchor::West, color));
            legend_y -= 19.;
        }
        Ok(figure_of(items))
    }
}

impl Series<'_> {
    pub(crate) fn legend(&self) -> String {
        format!("{} {}", self.marker, self.label)
    }
}
