//! Position adjustments are evaluated once per series, independent of missing rows.
use super::{
    Anchor, Axis, Categories, Diag, Input, Key, Keys, P, Plot, Sample, Series,
    SeriesMark, Style, Value, array, column, err, mapping, word,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(super) struct Dodge {
    pub index: usize,
    pub count: usize,
}

impl Dodge {
    pub fn bounds(self, axis: &Axis, category: f64) -> (f32, f32) {
        let width = axis.length / (axis.max - axis.min) as f32 * 0.8;
        let start = axis.map(category) - width / 2.;
        let step = width / self.count as f32;
        (
            start + step * self.index as f32,
            start + step * (self.index + 1) as f32,
        )
    }
}

#[derive(Default)]
pub(super) struct Groups {
    // The flag prevents a second bar layer from claiming the same group.
    names: BTreeMap<String, (usize, bool)>,
}

fn text(v: &Input) -> Option<String> {
    match v {
        Input::Text(s) if !s.trim().is_empty() && !s.chars().any(char::is_control) => {
            Some(s.to_string())
        }
        _ => None,
    }
}

impl Groups {
    pub fn read(k: &Key) -> Result<Self, Diag> {
        let mut groups = Self::default();
        let Some(Value::Array(items)) = &k.value else {
            return Err(err(k, "Expected a list of group names for `dodge`"));
        };
        if items.is_empty() {
            return Err(err(k, "Expected a nonempty `dodge` list"));
        }
        for (i, v) in items.iter().enumerate() {
            let name = text(v).ok_or_else(|| {
                err(k, format!("Invalid `dodge` group name at item {}", i + 1))
            })?;
            if groups.names.insert(name, (i, false)).is_some() {
                return Err(err(
                    k,
                    format!("Duplicate `dodge` group at item {}", i + 1),
                ));
            }
        }
        Ok(groups)
    }

    pub fn select(
        categories: Option<&mut Categories>,
        series: &Key,
        keys: &mut Keys,
    ) -> Result<Option<Dodge>, Diag> {
        let groups = categories.and_then(|c| c.groups.as_mut());
        let Some(k) = keys.take("dodge") else {
            if groups.is_some() && series.name == "bar" {
                return Err(err(
                    series,
                    "A bar requires `dodge` when the categorical axis declares groups",
                ));
            }
            return Ok(None);
        };
        let Some(groups) = groups else {
            return Err(err(
                &k,
                "Series `dodge` requires a `dodge` list on a categorical axis",
            ));
        };
        if !matches!(series.name.as_str(), "bar" | "line" | "scatter") {
            return Err(err(&k, "Only bar, line and scatter accept a `dodge` group"));
        }
        let name = word(&k)?;
        let count = groups.names.len();
        let Some((index, used)) = groups.names.get_mut(name) else {
            return Err(err(&k, format!("Unknown `dodge` group {name:?}")));
        };
        if series.name == "bar" {
            if *used {
                return Err(err(
                    &k,
                    format!("Duplicate bar series for `dodge` group {name:?}"),
                ));
            }
            *used = true;
        }
        Ok(Some(Dodge {
            index: *index,
            count,
        }))
    }
}

pub(super) fn labels(
    k: &Key,
    source: Option<&Key>,
    n: usize,
) -> Result<Vec<String>, Diag> {
    let values = column(
        k,
        source.map(array).transpose()?,
        " (expected nonempty text)",
        text,
    )?;
    if values.len() != n {
        return Err(err(k, format!("Expected column `labels` of length {n}")));
    }
    Ok(values)
}

pub(super) fn intervals(
    keys: &mut Keys,
    series: &Key,
    cols: mapping::Columns<'_>,
    points: &[Sample],
) -> Result<Vec<(f64, f64)>, Diag> {
    let mut ends = |name| {
        let key = keys.take(name).ok_or_else(|| {
            err(series, "A scatter interval requires both `low` and `high`")
        })?;
        cols.values(&key)
    };
    let low = ends("low")?;
    let high = ends("high")?;
    let mut out = Vec::with_capacity(points.len());
    for (i, &(_, value, _)) in points.iter().enumerate() {
        if low[i] > value || high[i] < value {
            return Err(err(
                series,
                format!(
                    "Scatter interval `low` and `high` must contain the value at data row {}",
                    i + 1
                ),
            ));
        }
        out.push((low[i], high[i]));
    }
    Ok(out)
}

impl Series {
    pub(super) fn endpoints(&self, i: usize, value: f64, offset: f64) -> (f64, f64) {
        if let Some(ends) = &self.intervals {
            ends[i]
        } else if self.area.is_some() || self.tiles.is_some() {
            (value.min(offset), value.max(offset))
        } else {
            (value - offset, value + offset)
        }
    }
}

// Work along the category and value axes first. A horizontal chart counts
// categories and subgroups downwards from the top edge.
pub(super) struct Position<'a> {
    pub domain: &'a Axis,
    pub values: &'a Axis,
    pub horizontal: bool,
    pub dodge: Option<Dodge>,
}

impl Position<'_> {
    pub fn center(&self, a: f64) -> f32 {
        if let Some(group) = self.dodge {
            let (left, right) = group.bounds(self.domain, a);
            left.midpoint(right)
        } else {
            self.domain.map(a)
        }
    }

    pub fn point(&self, center: f32, value: f32) -> P {
        if self.horizontal {
            P::new(value, self.domain.length - center)
        } else {
            P::new(center, value)
        }
    }
}

impl Plot<'_, '_> {
    pub(super) fn error_bar(
        &mut self,
        pos: &Position,
        center: f32,
        ends: (f64, f64),
        style: &Style,
    ) {
        let [a, b] = [ends.0, ends.1].map(|v| pos.values.map(v));
        self.line(vec![pos.point(center, a), pos.point(center, b)], style);
        for h in [a, b] {
            let mut cap = vec![pos.point(center - 3., h), pos.point(center + 3., h)];
            if pos.horizontal {
                cap.reverse();
            }
            self.line(cap, style);
        }
    }

    pub(super) fn data_labels(
        &mut self,
        s: &Series,
        points: &[Sample],
        pos: &Position,
    ) -> Result<(), Diag> {
        let Some(labels) = &s.labels else {
            return Ok(());
        };
        let bounds =
            if s.bars.is_none() && !matches!(s.mark, Some(SeriesMark::Circles(_))) {
                Some(self.legend_bounds(s)?)
            } else {
                None
            };
        for (i, (&(a, b, e), text)) in points.iter().zip(labels).enumerate() {
            let sign = if b < 0. { -1. } else { 1. };
            let (end, cap) = if s.bars.is_some() {
                (b, 0.)
            } else {
                let (low, high) = s.endpoints(i, b, e);
                let cap = if low < high && s.band.is_none() {
                    s.style.width * 0.5
                } else {
                    0.
                };
                (if sign > 0. { high } else { low }, cap)
            };
            if pos.values.windowed
                && (!pos.values.contains(b) || !pos.values.contains(end))
            {
                continue;
            }
            let reach = if let Some(SeriesMark::Circles(disks)) = &s.mark {
                disks.radius_at(i)
                    + if disks.style.stroke.is_some() {
                        disks.style.width * 0.5
                    } else {
                        0.
                    }
            } else if let Some(bounds) = bounds {
                let (min, max) = if pos.horizontal {
                    (bounds.min.x, bounds.max.x)
                } else {
                    (bounds.min.y, bounds.max.y)
                };
                if sign > 0. { max } else { -min }
            } else {
                0.
            };
            let m = self.measure(text);
            let offset = (sign * pos.values.map(end) + cap)
                .max(sign * pos.values.map(b) + reach)
                + 4.;
            let (v, anchor) = if pos.horizontal {
                (
                    sign * offset,
                    if sign > 0. {
                        Anchor::West
                    } else {
                        Anchor::East
                    },
                )
            } else {
                (sign * (offset + 0.5 * (m.up + m.down)), Anchor::Center)
            };
            self.label(pos.point(pos.center(a), v), text, anchor, m);
        }
        Ok(())
    }
}
