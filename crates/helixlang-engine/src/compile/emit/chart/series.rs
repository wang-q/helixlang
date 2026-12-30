//! Read data, prepare marker geometry and link legend samples.

use super::*;

// Only visible paint contributes to a mark's ink and legend slot.
pub(super) fn visible_paint(item: &mut Item) -> bool {
    let Some(style) = item.style_mut() else {
        return true;
    };
    style.stroke = style.stroke.filter(|c| c.a > 0. && style.width > 0.);
    if matches!(style.fill, Some(Paint::Solid(c)) if c.a == 0.) {
        style.fill = None;
    }
    style.stroke.is_some() || style.fill.is_some()
}

// Prepare a custom mark once per series without touching the main drawing state.
fn prepare_symbol(
    stmts: &[Stmt],
    key: &Key,
    font: &Font,
) -> Result<PreparedSymbol, Diag> {
    let mut items = Vec::new();
    for (index, stmt) in stmts.iter().enumerate() {
        let mut scratch = Compiler::default();
        scratch.emit_all(std::slice::from_ref(stmt), Xf::IDENTITY, font);
        if let Some(diag) = scratch.diags.first() {
            return Err(Diag {
                line: key.line,
                col: key.col,
                msg: format!("in `mark` item {}: {}", index + 1, diag.msg),
            });
        }
        scratch.items.retain_mut(visible_paint);
        for item in &scratch.items {
            if !crate::ir::geometry_is_finite(item)
                || item_bounds(item, font).is_some_and(|bounds| !bounds.is_finite())
            {
                return Err(Diag {
                    line: key.line,
                    col: key.col,
                    msg: format!(
                        "in `mark` item {}: the mark exceeds the finite numeric range",
                        index + 1
                    ),
                });
            }
        }
        items.extend(scratch.items);
    }
    let bounds = bounds_of(&items, font).ok_or_else(|| Diag {
        line: key.line,
        col: key.col,
        msg: "A scatter mark group has no visible drawing".into(),
    })?;
    if !bounds.is_finite() {
        return Err(Diag {
            line: key.line,
            col: key.col,
            msg: "The scatter mark bounds exceed the finite numeric range".into(),
        });
    }
    Ok(PreparedSymbol {
        items,
        bounds,
        line: key.line,
        col: key.col,
    })
}

// The parser has already evaluated table and column expressions in scope.
pub(super) fn array(k: &Key) -> Result<&[Input], Diag> {
    let Some(Value::Array(values)) = &k.value else {
        return Err(err(
            k,
            format!(
                "`{}` requires an array. Use `@name` to read a binding or input.",
                k.name
            ),
        ));
    };
    if values.is_empty() {
        return Err(err(k, "Chart data is empty"));
    }
    Ok(values)
}

pub(super) fn column<'a, T>(
    k: &'a Key,
    table: Option<&'a [Input]>,
    detail: &str,
    mut convert: impl FnMut(&'a Input) -> Option<T>,
) -> Result<Vec<T>, Diag> {
    let (values, field) = match table {
        Some(rows) if !matches!(k.value, Some(Value::Array(_))) => {
            (rows, Some(word(k)?))
        }
        _ => (array(k)?, None),
    };
    if let Some(rows) = table
        && rows.len() != values.len()
    {
        return Err(err(
            k,
            format!(
                "Chart columns must have equal length: table has {}, `{}` has {}",
                rows.len(),
                k.name,
                values.len()
            ),
        ));
    }
    let name = field.unwrap_or(&k.name);
    let mut column = Vec::with_capacity(values.len());
    for (index, row) in values.iter().enumerate() {
        let value = match field {
            Some(name) => vars::field(row, name),
            None => Some(row),
        };
        let Some(n) = value.and_then(&mut convert) else {
            let row = index + 1;
            let msg = format!(
                "Missing or invalid value in column `{name}` at data row {row}{detail}"
            );
            return Err(err(k, msg));
        };
        column.push(n);
    }
    Ok(column)
}

fn samples(
    categories: Option<&mut Categories>,
    keys: &mut Keys,
    key: &Key,
    interval: bool,
) -> Result<Vec<Sample>, Diag> {
    let source = keys.take("data");
    let table = source.as_ref().map(array).transpose()?;
    let numbers = |k: &Key| {
        let detail = if k.name == "error" {
            " (expected a finite nonnegative error)"
        } else {
            ""
        };
        column(k, table, detail, |v| {
            v.as_f64()
                .filter(|x| x.is_finite() && (k.name != "error" || *x >= 0.))
        })
    };
    let slots = |k: &Key, c: &mut Categories| {
        let detail = if c.fixed {
            " (expected a category in the `categorical` list)"
        } else {
            ""
        };
        column(k, table, detail, |v| c.index(v))
    };
    let x = keys
        .take("x")
        .ok_or_else(|| err(key, "Missing chart column `x`"))?;
    let value = if interval { "high" } else { "y" };
    let y = keys
        .take(value)
        .ok_or_else(|| err(key, format!("Missing chart column `{value}`")))?;
    let horizontal_bars = categories.as_ref().is_some_and(|c| c.on_y);
    let (xs, ys) = match categories {
        Some(c) if c.on_y => (numbers(&x)?, slots(&y, c)?),
        Some(c) => (slots(&x, c)?, numbers(&y)?),
        None => (numbers(&x)?, numbers(&y)?),
    };
    if xs.len() != ys.len() {
        return Err(err(
            &y,
            format!(
                "Chart columns must have equal length: x has {}, {value} has {}",
                xs.len(),
                ys.len()
            ),
        ));
    }
    // Keep physical column keys for diagnostics. Both bar orientations
    // use (slot, value, base) from here until plot placement.
    let (xs, ys) = if horizontal_bars { (ys, xs) } else { (xs, ys) };
    let third = if interval { "low" } else { "error" };
    let offsets = if let Some(k) = keys.take(third) {
        let e = numbers(&k)?;
        if e.len() != xs.len() {
            return Err(err(
                &k,
                format!(
                    "Chart columns must have equal length: x has {}, {third} has {}",
                    xs.len(),
                    e.len()
                ),
            ));
        }
        for (i, (&top, &delta)) in ys.iter().zip(&e).enumerate() {
            if interval {
                area::check_interval(&y, top, delta, i)?;
            } else if !(top.abs() + delta).is_finite() {
                return Err(err(
                    &k,
                    format!("Non-finite error endpoint at data row {}", i + 1),
                ));
            }
        }
        e
    } else {
        vec![0.; xs.len()]
    };
    Ok(xs
        .into_iter()
        .zip(ys)
        .zip(offsets)
        .map(|((x, y), e)| (x, y, e))
        .collect())
}

impl Compiler<'_> {
    fn numeric_samples(
        &mut self,
        keys: &mut Keys,
        data: &Key,
        name: &str,
        interval: bool,
    ) -> Result<Vec<Sample>, Diag> {
        let Some(crate::Var::Columns(id, columns)) =
            self.host.inputs.and_then(|vars| vars.get(name))
        else {
            return Err(err(
                data,
                format!(
                    "Unknown numeric table `{name}`. Use --columns or pass an array with `data=@name`."
                ),
            ));
        };
        if id != name {
            return Err(err(data, "Numeric table name must match its input key"));
        }
        let has_error = keys.items.iter().any(|k| k.name == "error");
        let mut select = |field: &str| {
            let k = keys
                .take(field)
                .ok_or_else(|| err(data, format!("Missing chart column `{field}`")))?;
            let column = word(&k)?;
            let values = columns
                .get(column)
                .ok_or_else(|| err(&k, format!("Missing numeric column `{column}`")))?;
            Ok::<_, Diag>((k, values))
        };
        let (_, xs) = select("x")?;
        let (value, ys) = select(if interval { "high" } else { "y" })?;
        if xs.len() > 1_000_000 - self.usage.column_rows {
            return Err(err(
                data,
                "Numeric chart tables exceed 1000000 rows per figure",
            ));
        }
        self.usage.column_rows += xs.len();
        let offsets = if interval {
            Some(select("low")?)
        } else if has_error {
            Some(select("error")?)
        } else {
            None
        };
        let mut points = Vec::with_capacity(xs.len());
        for (i, (&x, &y)) in xs.iter().zip(ys).enumerate() {
            let mut delta = 0.;
            if let Some((key, values)) = &offsets {
                delta = values[i];
                if interval {
                    area::check_interval(&value, y, delta, i)?;
                } else if delta < 0. || !(y.abs() + delta).is_finite() {
                    return Err(err(
                        key,
                        format!(
                            "Expected a nonnegative error with finite endpoints at data row {}",
                            i + 1
                        ),
                    ));
                }
            }
            points.push((x, y, delta));
        }
        Ok(points)
    }

    fn scatter_raster(
        &mut self,
        series: &Key,
        keys: &mut Keys,
        categorical_or_interval: bool,
        custom_mark: bool,
    ) -> Result<Option<crate::ir::MarkerRaster>, Diag> {
        if series.name != "scatter" {
            return Ok(None);
        }
        let key = keys.take("raster");
        let (source, scale) = match &key {
            Some(k) => {
                let Some(Value::Num(n)) = k.value else {
                    return Err(err(k, "`raster` requires a positive integer"));
                };
                (k, n as u32)
            }
            None => match self.host.raster_scatter {
                Some(n) => (series, n.get()),
                None => return Ok(None),
            },
        };
        let request = crate::ir::MarkerRaster {
            scale,
            line: source.line,
            col: source.col,
        };
        if !self.host.png_enabled {
            return Err(Diag {
                line: request.line,
                col: request.col,
                msg: "Raster scatter requires the `png` feature".into(),
            });
        }
        if categorical_or_interval {
            return Err(err(
                source,
                "Raster scatter requires numeric axes without error intervals",
            ));
        }
        if custom_mark {
            return Err(err(source, "Raster scatter requires a built-in mark"));
        }
        self.usage.has_raster = true;
        Ok(Some(request))
    }

    pub(super) fn chart_series(
        &mut self,
        k: &Key,
        mut categories: Option<&mut Categories>,
        font: &Font,
    ) -> Result<Series, Diag> {
        if let Some(c) = categories.as_ref()
            && c.on_y
            && k.name != "bar"
            && !(c.groups.is_some() && k.name == "scatter")
        {
            return Err(err(
                k,
                format!(
                    "A categorical `y_axis` requires bars and cannot include `{}`",
                    k.name
                ),
            ));
        }
        let mut keys = self.keys(block(k)?);
        let dodge = Groups::select(categories.as_deref_mut(), k, &mut keys)?;
        let labels = keys.take("labels");
        if let Some(key) = &labels
            && (categories.is_none()
                || !matches!(k.name.as_str(), "bar" | "line" | "scatter"))
        {
            return Err(err(
                key,
                "`labels` requires a categorical bar, line or scatter series",
            ));
        }
        let area = (k.name == "area")
            .then(|| Area::read(&keys, k))
            .transpose()?;
        let tile = k.name == "tile";
        let interval = tile || area.is_some_and(|a| a.interval);
        let interpolation = keys.take("interpolate");
        if let Some(key) = &interpolation
            && !matches!(k.name.as_str(), "line" | "area")
        {
            return Err(err(key, "Only line and area series accept `interpolate`"));
        }
        let legend_key = keys.take("legend_key");
        if let Some(key) = &legend_key
            && !matches!(k.name.as_str(), "line" | "scatter" | "area")
        {
            return Err(err(
                key,
                "Only line, scatter and area series accept `legend_key`",
            ));
        }
        let legend = keys.take("legend");
        if let Some(label) = &legend {
            word(label)?;
        }
        let absolute = k.name == "scatter"
            && keys
                .items
                .iter()
                .any(|k| matches!(k.name.as_str(), "low" | "high"));
        let has_error = keys.items.iter().any(|k| k.name == "error");
        if absolute && has_error {
            return Err(err(
                k,
                "Use either `error` or `low` and `high` for scatter intervals",
            ));
        }
        if tile
            && (categories.is_some()
                || has_error
                || !keys.items.iter().any(|key| key.name == "low"))
        {
            return Err(err(
                k,
                "Tiles require numeric axes, low and high without error",
            ));
        }
        if has_error && matches!(k.name.as_str(), "bar" | "histogram") {
            return Err(err(k, "Bars do not accept error columns"));
        }
        let categorical = categories.is_some();
        let custom_mark = keys
            .items
            .iter()
            .find(|key| {
                key.name == "mark"
                    && matches!(key.value, Some(Value::Array(_) | Value::Symbol(_)))
            })
            .cloned();
        let raster = self.scatter_raster(
            k,
            &mut keys,
            categorical || has_error || absolute,
            custom_mark.is_some(),
        )?;
        let source = Key::find(&keys.items, "data").cloned();
        let mut batch = raster.is_some();
        let points = if matches!(k.name.as_str(), "scatter" | "area")
            && let Some(data) = keys.items.iter().find(|key| {
                key.name == "data" && matches!(key.value, Some(Value::Str(_)))
            }) {
            if categorical || custom_mark.is_some() {
                return Err(err(
                    data,
                    "Numeric tables require numeric axes and either area or scatter with a built-in mark",
                ));
            }
            let data = keys.take("data").unwrap();
            batch = k.name == "scatter" && !has_error && !absolute;
            self.numeric_samples(&mut keys, &data, word(&data)?, interval)?
        } else {
            samples(categories, &mut keys, k, interval)?
        };
        let labels = labels
            .as_ref()
            .map(|key| position::labels(key, source.as_ref(), points.len()))
            .transpose()?;
        let intervals = if absolute {
            let cols =
                mapping::Columns::new(source.as_ref(), self.host.inputs, points.len())?;
            Some(position::intervals(&mut keys, k, cols, &points)?)
        } else {
            None
        };
        if k.name != "scatter"
            && let Some(key) = &custom_mark
        {
            return Err(err(
                key,
                "A custom `group` mark is supported only on `scatter` series",
            ));
        }
        if tile || matches!(k.name.as_str(), "bar" | "histogram") {
            let mut tiles = None;
            let mut upper = Vec::new();
            if tile {
                let cols = mapping::Columns::new(
                    source.as_ref(),
                    self.host.inputs,
                    points.len(),
                )?;
                let key = keys
                    .take("upper")
                    .ok_or_else(|| err(k, "Missing upper tile edge"))?;
                let right = cols.values(&key)?.into_owned();
                for (i, (&(x, hi, lo), &end)) in points.iter().zip(&right).enumerate() {
                    if x >= end || lo >= hi {
                        return Err(err(
                            k,
                            format!(
                                "Expected increasing tile edges at data row {}",
                                i + 1
                            ),
                        ));
                    }
                }
                let colors = cols.colors(&mut keys, k)?;
                if colors.is_some() && legend.is_some() {
                    return Err(err(k, "Mapped tiles require a separate color legend"));
                }
                if colors.is_none() && !keys.items.iter().any(|k| k.name == "fill") {
                    return Err(err(k, "A tile requires fill or tone"));
                }
                tiles = Some(Tiles {
                    upper: right,
                    colors,
                });
            } else if k.name == "bar" {
                if !categorical {
                    return Err(err(k, "Bars require a categorical x-axis or y-axis"));
                }
                let mut seen = std::collections::BTreeSet::new();
                if points.iter().any(|p| !seen.insert(p.0 as usize)) {
                    return Err(err(k, "Duplicate category in bar series"));
                }
            } else {
                if categorical {
                    return Err(err(k, "Histograms require a numeric x-axis"));
                }
                let mut inputs = self.keys(block(k)?);
                let mut end = keys
                    .take("upper")
                    .ok_or_else(|| err(k, "Missing upper bin column"))?;
                end.name = "x".into();
                inputs.take("x");
                inputs.items.push(end);
                let ends = samples(None, &mut inputs, k, false)?;
                for ((left, height, _), (right, _, _)) in points.iter().zip(ends) {
                    if *left >= right
                        || *height < 0.
                        || upper.last().is_some_and(|prev| prev > left)
                    {
                        return Err(err(
                            k,
                            "Expected ordered non-overlapping bins with positive widths and nonnegative heights",
                        ));
                    }
                    upper.push(right);
                }
            }
            let fill = keys
                .color("fill", &mut self.diags)
                .unwrap_or(Some(palette::text()))
                .ok_or_else(|| err(k, "Bars require a fill"))?;
            self.report_leftovers(&keys);
            return Ok(Series {
                line: k.line,
                batch: false,
                raster: None,
                dodge,
                labels,
                intervals,
                bars: (!tile).then_some(upper),
                tiles,
                area: None,
                gap: f64::INFINITY,
                interpolation: Interpolation::Linear,
                scatter: false,
                line_sample: false,
                band: None,
                points,
                mark: None,
                legend,
                legend_key,
                style: Style {
                    fill: Some(Paint::Solid(fill)),
                    ..Style::default()
                },
            });
        }
        let mut gap = f64::INFINITY;
        if matches!(k.name.as_str(), "line" | "area")
            && let Some(key) = keys.take("gap")
        {
            match key.value {
                Some(Value::Num(v)) if v.is_finite() && v > 0. => gap = v,
                _ => return Err(err(&key, "Expected a positive finite gap")),
            }
        }
        let band = if k.name == "line" {
            keys.color("fill", &mut self.diags).flatten()
        } else {
            None
        };
        let interpolation = match interpolation {
            Some(key) => Interpolation::read(&key, band.is_some())?,
            None => Interpolation::Linear,
        };
        if let Some(area) = area {
            area.check_runs(&points, gap)?;
            let style = self.area_style(keys, k)?;
            return Ok(Series {
                line: k.line,
                batch: false,
                raster: None,
                dodge,
                labels,
                intervals,
                bars: None,
                tiles: None,
                area: Some(area),
                gap,
                interpolation,
                scatter: false,
                line_sample: false,
                band: None,
                points,
                style,
                mark: None,
                legend,
                legend_key,
            });
        }
        if band.is_some()
            && (!has_error
                || points.len() < 2
                || points.windows(2).any(|p| p[0].0 >= p[1].0))
        {
            return Err(err(
                k,
                "An error band needs an error column and at least two strictly increasing x values",
            ));
        }
        let scatter = k.name == "scatter";
        let isolated = !scatter && runs(&points, gap).any(|run| run.len() == 1);
        if band.is_some() && isolated {
            return Err(err(k, "Each error band segment needs at least two samples"));
        }
        let line_sample =
            !scatter && (!isolated || runs(&points, gap).any(|run| run.len() > 1));
        let builtin_mark = scatter || isolated;
        let mut mark = match keys.take("mark") {
            None => builtin_mark
                .then(|| {
                    mark::shape("Circle", mark::Position::Fraction(0.))
                        .map(SeriesMark::Builtin)
                        .map_err(|m| err(k, m))
                })
                .transpose()?,
            Some(key) => {
                if let Some(Value::Symbol(body)) = &key.value {
                    let stmts = body.as_ref().map_err(|msg| err(&key, msg.clone()))?;
                    Some(SeriesMark::Symbol(prepare_symbol(stmts, &key, font)?))
                } else if builtin_mark {
                    let shape = word(&key)?;
                    Some(SeriesMark::Builtin(
                        mark::shape(shape, mark::Position::Fraction(0.))
                            .map_err(|m| err(k, m))?,
                    ))
                } else {
                    return Err(err(
                        &key,
                        format!("Unsupported chart series key `{}`", key.name),
                    ));
                }
            }
        };
        let circles = scatter
            && keys.items.iter().any(|key| {
                matches!(
                    key.name.as_str(),
                    "r" | "fill" | "magnitude" | "max" | "tone" | "domain" | "palette"
                )
            });
        if circles {
            if !matches!(&mark,Some(SeriesMark::Builtin(spec)) if spec.kind==mark::ShapeKind::Circle)
            {
                return Err(err(
                    k,
                    "Mapped sizes, colors and fills require the built-in Circle mark",
                ));
            }
            let columns =
                mapping::Columns::new(source.as_ref(), self.host.inputs, points.len())?;
            let disks = self.scatter_disks(
                &mut keys,
                k,
                columns,
                legend.as_ref().or(legend_key.as_ref()),
            )?;
            mark = Some(SeriesMark::Circles(Box::new(disks)));
        }
        if let Some(bad) = keys.items.iter().find(|key| {
            !(matches!(key.name.as_str(), "stroke" | "width")
                || (k.name == "line" && matches!(key.name.as_str(), "dash" | "fading")))
        }) {
            return Err(err(
                bad,
                format!("Unsupported chart series key `{}`", bad.name),
            ));
        }
        // The fill belongs to the band. Only the remaining keys style the center line.
        let mut keys = Keys::new(keys.items);
        let (style, _) = self.resolve_ink(&mut keys, Ink::Stroke);
        self.report_leftovers(&keys);
        if style.stroke.is_none() && (!circles || has_error || absolute) {
            return Err(err(k, "A chart series needs a visible stroke"));
        }
        Ok(Series {
            line: k.line,
            batch,
            raster,
            dodge,
            labels,
            intervals,
            bars: None,
            tiles: None,
            area: None,
            gap,
            interpolation,
            scatter,
            line_sample,
            band,
            points,
            style,
            mark,
            legend,
            legend_key,
        })
    }

    // Index by the series that owns the label. Iterating the series later
    // preserves row order even if an earlier layer contributed a sample.
    pub(super) fn linked_samples(
        &self,
        series: &[Series],
    ) -> Result<BTreeMap<usize, Vec<usize>>, Diag> {
        let mut groups = BTreeMap::<_, Vec<usize>>::new();
        for (i, s) in series.iter().enumerate() {
            if let Some(key) = &s.legend_key {
                let [Input::Text(mapping), Input::Text(value)] = array(key)? else {
                    unreachable!("validated legend key")
                };
                groups
                    .entry((mapping.as_str(), value.as_str()))
                    .or_default()
                    .push(i);
            }
        }
        let mut linked = BTreeMap::new();
        for ((mapping, value), members) in groups {
            let mut labels = members
                .iter()
                .filter_map(|&i| series[i].legend.as_ref().map(|k| (i, k)));
            let Some((owner, first)) = labels.next() else {
                let i = members[0];
                return Err(err(
                    series[i].legend_key.as_ref().unwrap(),
                    format!(
                        "Series {} with `legend_key` [{mapping:?}, {value:?}] is missing a `legend` label",
                        i + 1
                    ),
                ));
            };
            if let Some((i, second)) = labels.next() {
                return Err(err(
                    second,
                    format!(
                        "Duplicate `legend` for `legend_key` [{mapping:?}, {value:?}] on series {}. The first label is on line {} (series {})",
                        i + 1,
                        self.declaration_line(first.line),
                        owner + 1
                    ),
                ));
            }
            linked.insert(owner, members);
        }
        Ok(linked)
    }
}
