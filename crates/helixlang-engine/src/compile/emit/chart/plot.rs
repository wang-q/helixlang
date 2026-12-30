//! Place axes, labels, marks and series in the plot frame.

use super::*;

impl Plot<'_, '_> {
    pub(super) fn line(&mut self, pts: Vec<P>, style: &Style) {
        self.compiler.push(Item::Line {
            pts: pts.into_iter().map(|p| self.frame.apply(p)).collect(),
            closed: false,
            style: style.clone(),
        });
    }

    pub(super) fn measure(&self, text: &str) -> Measure {
        Measure::text(
            self.face.width(self.font, Cut::Plain, text, self.size),
            self.face,
            self.font,
            self.size,
        )
    }

    fn label(&mut self, p: P, text: &str, anchor: Anchor, m: Measure) {
        let angle = self.frame.radial_degrees();
        let pivot = self.frame.apply(p);
        self.compiler
            .push(self.text_at(pivot, angle, text, anchor, m));
    }

    fn text_at(
        &self,
        pivot: P,
        angle: f32,
        text: &str,
        anchor: Anchor,
        m: Measure,
    ) -> Item {
        let pos = crate::compile::layout::content::turned_text(
            P::new(pivot.x, pivot.y - m.half),
            pivot,
            anchor,
            m.width,
            m.half,
            angle,
        );
        Item::Text {
            pos,
            anchor,
            text: text.into(),
            size: self.size,
            color: self.color,
            face: self.face,
            cut: Cut::Plain,
            rotate: angle,
            text_length: None,
        }
    }

    pub(super) fn label_ink(
        &self,
        at: P,
        text: &str,
        anchor: Anchor,
        m: Measure,
    ) -> Bounds {
        item_bounds(&self.text_at(at, 0., text, anchor, m), self.font)
            .unwrap_or(Bounds::point(at))
    }

    pub(super) fn axis(
        &mut self,
        axis: &Axis,
        cross: f32,
        horizontal: bool,
        vertical: bool,
        clearance: f32,
    ) {
        // Glyphs such as the last letter of "West" can exceed their advance.
        let mut distance = MAJOR_TICK + LABEL_GAP;
        if !axis.inner && clearance > 0. {
            for text in axis.ticks.iter().filter_map(|(_, t)| t.as_deref()) {
                let m = self.measure(text);
                let (anchor, angle, offset) = if vertical {
                    (Anchor::Center, 90., m.width * 0.5)
                } else if horizontal {
                    (Anchor::Center, 0., (m.up + m.down) * 0.5)
                } else {
                    (Anchor::East, 0., 0.)
                };
                let item = self.text_at(P::new(0., 0.), angle, text, anchor, m);
                if let Some(ink) = item_bounds(&item, self.font) {
                    let reach = if horizontal { ink.max.y } else { ink.max.x };
                    distance = distance.max(clearance + reach - offset);
                }
            }
        }
        let point = |a, b| {
            if horizontal {
                P::new(a, b)
            } else {
                P::new(b, a)
            }
        };
        let ink = Style {
            stroke: Some(self.color),
            width: self.width,
            ..Style::default()
        };
        let grid = self.grid.clone();
        let mut end = f32::NEG_INFINITY;
        let mut extent = 0f32;
        for (index, (at, text)) in axis.ticks.iter().enumerate() {
            let at = *at;
            if axis.grid && text.is_some() && at > 0. {
                self.line(vec![point(at, 0.), point(at, cross)], &grid)
            }
            self.line(
                vec![
                    point(at, 0.),
                    point(
                        at,
                        if text.is_some() {
                            -MAJOR_TICK
                        } else {
                            -MAJOR_TICK * 0.5
                        },
                    ),
                ],
                &ink,
            );
            if let Some(text) = text
                && !axis.inner
            {
                let m = self.measure(text);
                let height = m.up + m.down;
                if vertical {
                    self.vertical_label(point(at, -distance - m.width * 0.5), text, m);
                    extent = extent.max(m.width);
                    continue;
                }
                let half = if horizontal { m.width } else { height } * 0.5;
                if at - half >= end {
                    extent = extent.max(if horizontal { height } else { m.width });
                    if horizontal {
                        self.label(
                            point(at, -distance - height * 0.5),
                            text,
                            Anchor::Center,
                            m,
                        )
                    } else {
                        self.label(point(at, -distance), text, Anchor::East, m)
                    }
                    end = at + half + 4.;
                } else if let Some((line, col)) = axis.explicit_at {
                    let dimension = if horizontal { "width" } else { "height" };
                    self.compiler.diags.push(Diag {
                        line,
                        col,
                        msg: format!(
                            "Labels overlap at tick {}. Increase chart {dimension}, \
                             reduce label size or supply fewer ticks",
                            index + 1
                        ),
                    });
                    return;
                }
            }
        }
        self.line(vec![point(0., 0.), point(axis.length, 0.)], &ink);
        if let Some(title) = &axis.title
            && !axis.inner
        {
            let m = self.measure(title);
            let at = point(
                axis.length / 2.,
                -distance - extent - 5. - (m.up + m.down) * 0.5,
            );
            if horizontal {
                self.label(at, title, Anchor::Center, m);
            } else {
                self.vertical_label(at, title, m);
            }
        }
    }

    fn vertical_label(&mut self, at: P, text: &str, m: Measure) {
        let old = self.frame;
        self.frame = Xf::group(at, 90., 1.).then(old);
        self.label(P::new(0., 0.), text, Anchor::Center, m);
        self.frame = old;
    }

    fn marker(
        &mut self,
        p: P,
        mark: &SeriesMark,
        style: &Style,
        index: usize,
    ) -> Result<(), Diag> {
        match mark {
            SeriesMark::Builtin(spec) => {
                let hit = geom::Hit {
                    p: self.frame.apply(p),
                    tangent: (
                        self.frame.cos * self.frame.s,
                        self.frame.sin * self.frame.s,
                    ),
                };
                self.compiler.push(mark::at_point(spec, style, hit, 1.).0);
                Ok(())
            }
            SeriesMark::Circles(disks) => {
                if disks.radius_at(index) > 0. {
                    self.compiler.push(disks.at(self.frame.apply(p), index));
                }
                Ok(())
            }
            SeriesMark::Symbol(symbol) => self.symbol_marker(p, symbol),
        }
    }

    fn linear(&self, q: P) -> P {
        let x = q.x * self.frame.s;
        let y = q.y * self.frame.s;
        P::new(
            x * self.frame.cos - y * self.frame.sin,
            x * self.frame.sin + y * self.frame.cos,
        )
    }

    fn place(&self, center: P, q: P) -> P {
        let offset = self.linear(q);
        P::new(center.x + offset.x, center.y + offset.y)
    }

    fn symbol_marker(&mut self, p: P, symbol: &PreparedSymbol) -> Result<(), Diag> {
        let center = self.frame.apply(p);
        let mut placed = Vec::with_capacity(symbol.items.len());
        for item in &symbol.items {
            let item = match item {
                Item::Circle {
                    center: c,
                    r,
                    style,
                } => Item::Circle {
                    center: self.place(center, *c),
                    r: *r,
                    style: style.clone(),
                },
                Item::Line { pts, closed, style } => Item::Line {
                    pts: pts.iter().map(|q| self.place(center, *q)).collect(),
                    closed: *closed,
                    style: style.clone(),
                },
                _ => {
                    return Err(Diag {
                        line: symbol.line,
                        col: symbol.col,
                        msg: "A custom mark produced an unsupported drawing item".into(),
                    });
                }
            };
            if !crate::ir::geometry_is_finite(&item)
                || item_bounds(&item, self.font).is_some_and(|b| !b.is_finite())
            {
                return Err(Diag {
                    line: symbol.line,
                    col: symbol.col,
                    msg: "The placed custom mark geometry exceeds the finite numeric range"
                        .into(),
                });
            }
            placed.push(item);
        }
        for item in placed {
            let source = self.compiler.active_source.clone();
            self.compiler.push_item_with_source(item, source);
        }
        Ok(())
    }

    pub(super) fn legend_bounds(&self, s: &Series) -> Result<Bounds, Diag> {
        let mut item = match s.legend_mark() {
            Some(SeriesMark::Symbol(symbol)) => return Ok(symbol.bounds),
            Some(SeriesMark::Circles(disks)) => disks.at(P::new(0., 0.), 0),
            Some(SeriesMark::Builtin(spec)) => {
                let hit = geom::Hit {
                    p: P::new(0., 0.),
                    tangent: (1., 0.),
                };
                mark::at_point(spec, &s.solid(), hit, 1.).0
            }
            None if s.bars.is_some() || s.tiles.is_some() || s.area.is_some() => {
                Item::Line {
                    pts: vec![
                        P::new(-10., -4.),
                        P::new(10., -4.),
                        P::new(10., 4.),
                        P::new(-10., 4.),
                    ],
                    closed: true,
                    style: s.style.clone(),
                }
            }
            None => Item::Line {
                pts: vec![P::new(-10., 0.), P::new(10., 0.)],
                closed: false,
                style: s.legend_style(),
            },
        };
        if let Some(key) = &s.legend_key
            && !series::visible_paint(&mut item)
        {
            return Err(err(
                key,
                "A series with `legend_key` needs a visible legend sample",
            ));
        }
        Ok(item_bounds(&item, self.font).unwrap_or(Bounds::ORIGIN))
    }

    fn rectangle(&self, x0: f32, x1: f32, y0: f32, y1: f32, style: Style) -> Item {
        let pts = [
            P::new(x0, y0),
            P::new(x1, y0),
            P::new(x1, y1),
            P::new(x0, y1),
        ]
        .into_iter()
        .map(|p| self.frame.apply(p))
        .collect();
        Item::Line {
            pts,
            closed: true,
            style,
        }
    }

    fn block(&mut self, x0: f32, x1: f32, y0: f32, y1: f32, style: Style) {
        self.compiler.push(self.rectangle(x0, x1, y0, y1, style));
    }

    pub(super) fn draw(
        &mut self,
        mut series: Vec<Series>,
        linked: &BTreeMap<usize, Vec<usize>>,
        [x, y]: [&Axis; 2],
        stacked: bool,
        horizontal_bars: bool,
        vertical: bool,
    ) -> Result<(), Diag> {
        let groups = series
            .iter()
            .filter(|s| s.bars.as_ref().is_some_and(Vec::is_empty))
            .count();
        let mut group = 0;
        let domain = if horizontal_bars { y } else { x };
        let position = |s: &Series| Position {
            domain,
            values: if horizontal_bars { x } else { y },
            horizontal: horizontal_bars,
            dodge: s.dodge,
        };
        let mut labels = Vec::new();
        for (index, s) in series.iter_mut().enumerate() {
            if s.bars.as_ref().is_some_and(Vec::is_empty) {
                s.dodge.get_or_insert(Dodge {
                    index: group,
                    count: if stacked { 1 } else { groups },
                });
                if !stacked {
                    group += 1;
                }
            }
            self.data_labels(s, index, &position(s), &mut labels)?;
        }
        if let Some(issue) = position::overlap(&labels, &series) {
            self.compiler.label_overlaps.push(issue);
        }
        // Leave the tick marks and grid at the original data coordinates.
        let (mut bottom, mut west) = (0_f32, 0_f32);
        for label in &labels {
            let b = label.bounds;
            if b.max.x >= 0. && b.min.x <= x.length {
                bottom = bottom.max(LABEL_GAP - b.min.y);
            }
            if b.max.y >= 0. && b.min.y <= y.length {
                west = west.max(LABEL_GAP - b.min.x);
            }
        }
        self.axis(x, y.length, true, vertical, bottom);
        self.axis(y, x.length, false, false, west);

        let mut half_heights = Vec::new();
        let (mut max_left, mut max_right) = (10f32, 10f32);
        let mut expand = !linked.is_empty();
        if series.iter().any(Series::has_legend_sample) {
            half_heights.reserve(series.len());
            // All samples share an origin. The column uses every contributor's
            // horizontal reach, but only samples in one row share its height.
            for s in &series {
                if !s.has_legend_sample() {
                    half_heights.push(0.);
                    continue;
                }
                let b = self.legend_bounds(s)?;
                max_left = max_left.max(-b.min.x);
                max_right = max_right.max(b.max.x);
                half_heights.push(b.max.y.max(-b.min.y));
                // Small ordinary samples fit the original column and its 6px gap.
                expand |= max_left.max(max_right) >= 16.
                    || matches!(
                        s.mark,
                        Some(SeriesMark::Symbol(_) | SeriesMark::Circles(_))
                    );
            }
        }
        let mut left = x.length + 16.;
        let mut legend_rows = Vec::new();
        let mut legend_top = y.length;
        for (index, s) in series.iter().enumerate() {
            let Some(label) = &s.legend else { continue };
            let members = linked
                .get(&index)
                .map_or(std::slice::from_ref(&index), Vec::as_slice);
            let m = self.measure(word(label)?);
            let mut half = ((m.up + m.down) * 0.5).max(5.);
            for &i in members {
                half = half.max(half_heights[i]);
            }
            let row = 2. * half + 6.;
            legend_rows.push((legend_top - row * 0.5, m));
            legend_top -= row;
        }
        for label in &labels {
            let b = label.bounds;
            if b.max.y >= legend_top && b.min.y <= y.length {
                left = left
                    .max(b.max.x + LABEL_GAP + if expand { 0. } else { max_left - 10. });
            }
        }
        let mut legend_rows = legend_rows.into_iter();
        let mut labels = labels.into_iter().peekable();
        let sample_x = left + if expand { max_left } else { 10. };
        // Preserve the original floating point addition order for ordinary keys.
        let (x0, x1, label_x) = if expand {
            (sample_x - 10., sample_x + 10., sample_x + max_right + 6.)
        } else {
            (left, left + 20., left + 26.)
        };
        let chart_source = self.compiler.active_source.clone();
        let windowed = x.windowed || y.windowed;
        let defer_guides = windowed || series.iter().any(|s| s.labels.is_some());
        let start = self.compiler.items.len();
        let mut guides = Vec::new();
        let mut guide_sources = Vec::new();
        for index in 0..series.len() {
            // A later row can still need this series' pen and mark, but
            // release the input points as soon as the data layer is drawn.
            let points = std::mem::take(&mut series[index].points);
            let disk_batch = if series[index].batch
                && let Some(SeriesMark::Circles(disks)) = &mut series[index].mark
            {
                Some(Box::new(crate::ir::Disks {
                    radius: disks.radius,
                    radii: disks.radii.take(),
                    colors: disks.colors.take(),
                    style: disks.style.clone(),
                }))
            } else {
                None
            };
            let s = &series[index];
            let pos = position(s);
            if defer_guides || s.legend_key.is_some() {
                self.compiler.set_source_line(s.line);
            }
            let solid = s.solid();
            // Like PGF plot stream jumps, a break starts a fresh path, not a new legend.
            if let Some(tile) = &s.tiles {
                for (i, &(x0, hi, lo)) in points.iter().enumerate() {
                    let (Some((l, r)), Some((b, t))) =
                        (x.interval(x0, tile.upper[i]), y.interval(lo, hi))
                    else {
                        continue;
                    };
                    if l >= r || b >= t {
                        if x.outside(x0, tile.upper[i]) || y.outside(lo, hi) {
                            continue;
                        }
                        return Err(Diag {
                            line: s.line,
                            col: 1,
                            msg: format!(
                                "Tile edges coincide after projection at data row {}",
                                i + 1
                            ),
                        });
                    }
                    let mut style = s.style.clone();
                    if let Some(colors) = &tile.colors {
                        style.fill = Some(Paint::Solid(colors[i]));
                    }
                    self.block(l, r, b, t, style);
                }
            } else if let Some(edges) = &s.bars {
                for (i, &(a, b, base)) in points.iter().enumerate() {
                    if b == base {
                        continue;
                    }
                    let Some((start, end)) = pos.values.interval(base, b) else {
                        continue;
                    };
                    let (l, r) = if edges.is_empty() {
                        pos.dodge.expect("categorical bar slot").bounds(domain, a)
                    } else {
                        let Some((left, right)) = x.interval(a, edges[i]) else {
                            continue;
                        };
                        if left >= right {
                            if pos.values.outside(base, b) {
                                continue;
                            }
                            return Err(Diag {
                                line: s.line,
                                col: 1,
                                msg: format!(
                                    "Histogram edges coincide after projection at data row {}",
                                    i + 1
                                ),
                            });
                        }
                        (left, right)
                    };
                    if horizontal_bars {
                        self.block(
                            start,
                            end,
                            y.length - r,
                            y.length - l,
                            s.style.clone(),
                        );
                    } else {
                        self.block(l, r, start, end, s.style.clone());
                    }
                }
            } else if let Some(area) = s.area {
                self.area(area, s, &points, &pos)?;
            } else if let Some(mut disks) = disk_batch {
                let mut centers = Vec::with_capacity(points.len());
                for (i, &(a, b, _)) in points.iter().enumerate() {
                    let r = disks.radius_at(i);
                    if r == 0. {
                        continue;
                    }
                    if let Some(rs) = &mut disks.radii {
                        rs[centers.len()] = r;
                    }
                    if let Some(cs) = &mut disks.colors {
                        cs[centers.len()] = cs[i];
                    }
                    centers.push(self.frame.apply(P::new(x.map(a), y.map(b))));
                }
                if let Some(rs) = &mut disks.radii {
                    rs.truncate(centers.len());
                }
                if let Some(cs) = &mut disks.colors {
                    cs.truncate(centers.len());
                }
                if !centers.is_empty() {
                    self.compiler
                        .push(crate::scatter::circles(centers, disks, s.raster));
                }
            } else if s.batch
                && let Some(SeriesMark::Builtin(spec)) = &s.mark
            {
                let centers = points
                    .iter()
                    .map(|&(a, b, _)| self.frame.apply(P::new(x.map(a), y.map(b))))
                    .collect();
                self.compiler.push(crate::scatter::outline(
                    centers,
                    spec,
                    &solid,
                    (self.frame.cos * self.frame.s, self.frame.sin * self.frame.s),
                    s.raster,
                ));
            } else {
                let mut row = 0;
                for run in runs(&points, s.gap) {
                    let far = pos.distant(s, run);
                    if far.is_none()
                        && let Some(color) = s.band
                    {
                        let edge = |&(a, b, e): &Sample, sign: f64| {
                            self.frame.apply(P::new(pos.center(a), y.map(b + sign * e)))
                        };
                        let pts = run
                            .iter()
                            .map(|p| edge(p, 1.))
                            .chain(run.iter().rev().map(|p| edge(p, -1.)))
                            .collect();
                        self.compiler.push(Item::Line {
                            pts,
                            closed: true,
                            style: Style {
                                stroke: None,
                                fill: Some(Paint::Solid(color)),
                                ..Style::default()
                            },
                        });
                    }
                    let mut pts = Vec::new();
                    for &(a, b, e) in run {
                        row += 1;
                        let center = pos.center(a);
                        let p = pos.point(center, pos.values.map(b));
                        if (e > 0. || s.intervals.is_some()) && s.band.is_none() {
                            let ends = s.endpoints(row - 1, b, e);
                            if ends.0 < ends.1 {
                                self.error_bar(&pos, center, ends, &solid);
                            }
                        }
                        if far.is_some() {
                            continue;
                        }
                        if let Some(mark) = &s.mark
                            && (s.scatter || run.len() == 1)
                        {
                            self.marker(p, mark, &solid, row - 1)?
                        } else {
                            s.interpolation.append(&mut pts, p, row)?;
                        }
                    }
                    if let Some(i) = far {
                        self.zoom_run(s, run, &pos, row - run.len(), i)?;
                    } else if matches!(s.interpolation, Interpolation::Monotone { .. })
                        && pts.len() > 2
                    {
                        self.monotone(&pts, s.style.clone());
                    } else if !pts.is_empty() {
                        self.line(pts, &s.style)
                    }
                }
            }
            let data_end = self.compiler.items.len();
            if let Some(texts) = &s.labels {
                while let Some(label) = labels.next_if(|l| l.series == index) {
                    self.label(label.at, &texts[label.row], label.anchor, label.measure);
                }
            }
            if let Some(label) = &s.legend {
                let members = linked
                    .get(&index)
                    .map_or(std::slice::from_ref(&index), Vec::as_slice);
                let text = word(label)?;
                let (center, m) = legend_rows.next().expect("measured legend row");
                for &i in members {
                    let sample = &series[i];
                    if sample.legend_key.is_some() {
                        self.compiler.set_source_line(sample.line);
                    }
                    if sample.bars.is_some()
                        || sample.tiles.is_some()
                        || sample.area.is_some()
                    {
                        self.block(
                            x0,
                            x1,
                            center - 4.,
                            center + 4.,
                            sample.style.clone(),
                        );
                    } else if let Some(mark) = sample.legend_mark() {
                        self.marker(P::new(sample_x, center), mark, &sample.solid(), 0)?;
                    } else {
                        self.line(
                            vec![P::new(x0, center), P::new(x1, center)],
                            &sample.legend_style(),
                        );
                    }
                }
                if s.legend_key.is_some() {
                    self.compiler.set_source_line(label.line);
                }
                self.label(P::new(label_x, center), text, Anchor::West, m);
            }
            // Keep labels above all data, including later stacked segments.
            // Without labels or a window, preserve the original legend order.
            if defer_guides && self.compiler.items.len() != data_end {
                guides.extend(self.compiler.items.drain(data_end..));
                if let Some(sources) = &mut self.compiler.item_sources {
                    guide_sources.extend(sources.drain(data_end..));
                }
            }
            if defer_guides || s.legend_key.is_some() {
                self.compiler.active_source = chart_source.clone();
            }
        }
        if windowed && self.compiler.items.len() > start {
            let region = self.rectangle(
                0.,
                x.length,
                0.,
                y.length,
                Style {
                    stroke: None,
                    fill: Some(Paint::Solid(self.color)),
                    ..Style::default()
                },
            );
            self.compiler.fold_clip(start, region, chart_source);
        }
        if defer_guides {
            self.compiler.items.extend(guides);
            if let Some(sources) = &mut self.compiler.item_sources {
                sources.extend(guide_sources);
            }
        }
        Ok(())
    }
}
