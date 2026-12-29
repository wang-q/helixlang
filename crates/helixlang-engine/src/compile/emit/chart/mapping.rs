//! Numeric channels shared by point and rectangle series.
use super::*;
use crate::chart::difference;
use crate::ir::Disks;
use std::borrow::Cow;
use std::cmp::Ordering::{Greater, Less};

fn color_at(v: &Input, limits: &[Input], stops: &[Rgba]) -> Option<Rgba> {
    let last = limits.len() - 1;
    if v.compare(&limits[0]) == Some(Less) || v.compare(&limits[last]) == Some(Greater) {
        return None;
    }
    let i = limits[1..last].partition_point(|x| x.compare(v) != Some(Greater));
    let (lo, hi) = (&limits[i], &limits[i + 1]);
    let span = difference(hi, lo);
    let t = if span.is_finite() {
        difference(v, lo) / span
    } else {
        // Opposite finite endpoints can have an infinite difference.
        let half = |x: &Input| x.as_f64().unwrap() / 2.;
        crate::chart::fraction(half(v), [half(lo), half(hi)])
    };
    let (index, amount) = if last == 1 {
        let pos = t * (stops.len() - 1) as f64;
        let index = (pos as usize).min(stops.len() - 2);
        (index, pos - index as f64)
    } else {
        (i, t)
    };
    Some(crate::ir::mix(
        stops[index],
        stops[index + 1],
        amount as f32,
    ))
}

pub(super) struct Columns<'a> {
    rows: Option<&'a [Input]>,
    numeric: Option<&'a crate::table::Columns>,
    len: usize,
}

impl<'a> Columns<'a> {
    pub(super) fn new(
        data: Option<&'a Key>,
        inputs: Option<&'a crate::Vars>,
        len: usize,
    ) -> Result<Self, Diag> {
        let mut cols = Self {
            rows: None,
            numeric: None,
            len,
        };
        if let Some(data) = data {
            if let Some(Value::Str(name)) = &data.value {
                let Some(crate::Var::Columns(_, table)) =
                    inputs.and_then(|m| m.get(name))
                else {
                    return Err(err(data, "Expected a numeric table"));
                };
                cols.numeric = Some(table);
            } else {
                cols.rows = Some(array(data)?);
            }
        }
        Ok(cols)
    }

    pub(super) fn values(&self, k: &Key) -> Result<Cow<'a, [f64]>, Diag> {
        let values = if let Some(cols) = self.numeric {
            let name = word(k)?;
            Cow::Borrowed(
                cols.0
                    .get(name)
                    .ok_or_else(|| err(k, format!("Missing numeric column `{name}`")))?
                    .as_slice(),
            )
        } else {
            Cow::Owned(column(k, self.rows, "", |v| {
                v.as_f64().filter(|x| x.is_finite())
            })?)
        };
        if values.len() != self.len {
            return Err(err(
                k,
                format!("Expected column `{}` of length {}", k.name, self.len),
            ));
        }
        Ok(values)
    }

    pub(super) fn colors(
        &self,
        keys: &mut Keys,
        at: &Key,
    ) -> Result<Option<Vec<Rgba>>, Diag> {
        let Some(tone) = keys.take("tone") else {
            if keys
                .items
                .iter()
                .any(|k| matches!(k.name.as_str(), "domain" | "palette"))
            {
                return Err(err(at, "A color domain or palette requires `tone`"));
            }
            return Ok(None);
        };
        if keys.items.iter().any(|k| k.name == "fill") {
            return Err(err(at, "Cannot combine `tone` and `fill`"));
        }
        let domain = keys
            .take("domain")
            .ok_or_else(|| err(at, "Missing `domain` for tone"))?;
        let limits = array(&domain)?;
        if limits.len() < 2
            || !limits
                .iter()
                .all(|v| v.as_f64().is_some_and(f64::is_finite))
            || !limits.windows(2).all(|p| p[0].compare(&p[1]) == Some(Less))
        {
            return Err(err(
                &domain,
                "Expected increasing finite values in `domain`",
            ));
        }
        let palette = keys
            .take("palette")
            .ok_or_else(|| err(at, "Missing `palette` for tone"))?;
        let stops = array(&palette)?
            .iter()
            .map(|v| {
                crate::parse::ink(v)
                    .map_err(|msg| err(&palette, format!("Invalid palette: {msg}")))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if stops.len() < 2 {
            return Err(err(&palette, "Expected at least two colors in `palette`"));
        }
        if limits.len() != 2 && limits.len() != stops.len() {
            return Err(err(
                &domain,
                "Expected two endpoints or one `domain` value per color",
            ));
        }
        let color = |i: usize, v: &Input| {
            color_at(v, limits, &stops).ok_or_else(|| {
                err(&tone, format!("Tone outside domain at data row {}", i + 1))
            })
        };
        let colors = if self.numeric.is_some() {
            self.values(&tone)?
                .iter()
                .enumerate()
                .map(|(i, &v)| color(i, &Input::Float(v)))
                .collect::<Result<_, _>>()?
        } else {
            let values = column(&tone, self.rows, "", |v| {
                v.as_f64().is_some_and(f64::is_finite).then_some(v)
            })?;
            if values.len() != self.len {
                return Err(err(
                    &tone,
                    format!("Expected column `tone` of length {}", self.len),
                ));
            }
            values
                .into_iter()
                .enumerate()
                .map(|(i, v)| color(i, v))
                .collect::<Result<_, _>>()?
        };
        Ok(Some(colors))
    }
}

impl Compiler<'_> {
    pub(super) fn scatter_disks(
        &mut self,
        keys: &mut Keys,
        at: &Key,
        columns: Columns<'_>,
        legend: Option<&Key>,
    ) -> Result<Disks, Diag> {
        let radius = number(keys, "r")?.unwrap_or(4.) as f32;
        if !radius.is_finite() || radius <= 0. {
            return Err(err(at, "Expected positive finite circle radius `r`"));
        }
        let max = number(keys, "max")?;
        if max.is_some_and(|v| v <= 0.) {
            return Err(err(at, "Expected positive `max`"));
        }
        let radii = if let Some(key) = keys.take("magnitude") {
            let values = columns.values(&key)?;
            let bound = max.unwrap_or_else(|| values.iter().copied().fold(0., f64::max));
            let root = bound.sqrt();
            Some(
                values
                    .iter()
                    .enumerate()
                    .map(|(i, &v)| {
                        if v == 0. {
                            return Ok(0.);
                        }
                        let r = (f64::from(radius) * (v.sqrt() / root)) as f32;
                        if v < 0. || v > bound || !r.is_finite() || r == 0. {
                            return Err(err(
                                &key,
                                format!(
                                    "Invalid magnitude or radius at data row {}",
                                    i + 1
                                ),
                            ));
                        }
                        Ok(r)
                    })
                    .collect::<Result<_, _>>()?,
            )
        } else {
            if max.is_some() {
                return Err(err(at, "`max` requires `magnitude`"));
            }
            None
        };
        let colors = columns.colors(keys, at)?;
        if let Some(key) = legend
            && (colors.is_some() || radii.is_some())
        {
            return Err(err(key, "A mapped scatter needs a separate scale legend"));
        }
        let fill = keys.color("fill", &mut self.diags);
        let explicit = keys.items.iter().any(|k| k.name == "stroke");
        let mut pen = Keys::new(
            keys.items
                .iter()
                .filter(|k| matches!(k.name.as_str(), "stroke" | "width"))
                .cloned()
                .collect(),
        );
        let mut style = self.resolve_ink(&mut pen, Ink::Stroke);
        style.fill = fill.unwrap_or(style.stroke).map(Paint::Solid);
        if !explicit || (fill.is_none() && colors.is_none()) {
            style.stroke = None;
        }
        if colors.is_none()
            && style
                .fill
                .is_none_or(|p| matches!(p,Paint::Solid(c) if c.a==0.))
            && (style.stroke.is_none_or(|c| c.a == 0.) || style.width <= 0.)
        {
            return Err(err(at, "A circle requires visible paint"));
        }
        Ok(Disks {
            radius,
            radii,
            colors,
            style,
        })
    }
}
