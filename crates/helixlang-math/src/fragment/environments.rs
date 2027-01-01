//! Size table cells and list labels before positioning their contents.
use super::{
    Align, Baseline, Block, Measure, Part, TableRow, Typeface, Typesetter, half_ex,
    line_gap,
};
use helixdraw_ir::{
    Item, P, Paint, Style,
    layout::{
        LineExtents,
        table::{Column, Table},
    },
};

impl Typesetter<'_> {
    pub(super) fn list(
        &mut self,
        items: &[Vec<Part<'_>>],
        numbered: bool,
        face: Typeface,
        column: Option<f32>,
    ) -> Result<Block, String> {
        self.visit(items.len())?;
        let mut labels = Vec::new();
        let mut indent = 2.5 * self.size;
        let gap = 0.5 * self.size;
        let mut list = Block::default();
        if numbered {
            for i in 1..=items.len() {
                let text = match self.numbering {
                    0 => format!("{i}."),
                    1 if i <= 26 => format!("({})", char::from(b'a' + i as u8 - 1)),
                    2 => format!("{}.", roman(i)),
                    3 if i <= 26 => format!("{}.", char::from(b'A' + i as u8 - 1)),
                    1 | 3 => {
                        return Err(
                            "LaTeX alphabetic numbering is limited to 26 items".into()
                        );
                    }
                    _ => {
                        return Err(
                            "LaTeX supports up to four nested enumerations".into()
                        );
                    }
                };
                let label = self.block(&[Part::Text(&text)], face, None, Align::Left)?;
                indent = indent.max(label.width + gap);
                labels.push(label);
            }
        }
        let width = column.map(|w| w - indent);
        if width.is_some_and(|w| w <= 0.) && self.size > 0. {
            return Err("LaTeX list indentation leaves no width for the items".into());
        }
        if !numbered {
            self.charge(items.len())?;
        }
        self.numbering += usize::from(numbered);
        let mut labels = labels.into_iter();
        for (i, parts) in items.iter().enumerate() {
            let content = self.block(parts, face, width, Align::Left)?;
            if content.row.items.is_empty() {
                return Err("LaTeX: expected content after list item".into());
            }
            let mut entry = Block::default();
            if let Some(label) = labels.next() {
                let x = indent - gap - label.width;
                entry.add(label, x, 0.);
            } else {
                let marker = Item::Circle {
                    center: P::new(
                        indent - gap - 0.15 * self.size,
                        half_ex(face.face, self.font, self.size),
                    ),
                    r: 0.15 * self.size,
                    style: Style {
                        fill: Some(Paint::Solid(self.color)),
                        ..Style::default()
                    },
                };
                entry.row.items.push((marker, None));
            }
            entry.last_base = content.last_base;
            entry.add(content, indent, 0.);
            list.stack(entry, 0., i == 0, self.size, 0.);
        }
        self.numbering -= usize::from(numbered);
        Ok(list)
    }

    pub(super) fn table(
        &mut self,
        columns: &[Column],
        rows: &[TableRow<'_>],
        rules: &[usize],
        baseline: Baseline,
        face: Typeface,
    ) -> Result<Block, String> {
        self.visit(columns.len())?;
        self.visit(rows.len())?;
        for row in rows {
            self.visit(row.cells.len())?;
            if row.cells.is_empty() || !(row.gap * self.size).is_finite() {
                return Err("Expected table cells and a finite row gap".into());
            }
        }
        if columns
            .iter()
            .any(|s| matches!(s, Column::Rule { dashed: true }))
        {
            return Err("Dashed rules are not supported in text tables".into());
        }
        let count = rows.iter().map(|r| r.cells.len()).max().unwrap_or(0);
        let vertical = columns
            .iter()
            .filter(|s| matches!(s, Column::Rule { .. }))
            .count();
        if count == 0
            || count > columns.len() - vertical
            || rules.len() != rows.len() + 1
        {
            return Err("Invalid table dimensions or rule boundaries".into());
        }
        self.charge(vertical.saturating_mul(rows.len()))?;
        for &n in rules {
            self.charge(n)?;
        }
        let mut widths = vec![0_f64; count];
        let mut measured = Vec::with_capacity(rows.len());
        let size = f64::from(self.size);
        // The text font already reserves space above and below the baseline.
        let metrics = Measure::text(0., face.face, self.font, self.size);
        let leading = (line_gap(self.size) - metrics.up - metrics.down).max(0.);
        let min_up = f64::from(metrics.up + 0.7 * leading);
        let minimum = f64::from(metrics.down + 0.3 * leading);
        let thickness = 0.04 * size;
        for row in rows {
            let mut line = LineExtents {
                up: min_up,
                down: minimum,
            };
            let mut cells = Vec::with_capacity(row.cells.len());
            for (cell, width) in row.cells.iter().zip(&mut widths) {
                let content = self.block(cell, face, None, Align::Left)?;
                *width = width.max(f64::from(content.width));
                let m = content.measure();
                line.include(m.up.into(), m.down.into());
                cells.push(content);
            }
            measured.push((cells, line));
        }

        let mut table = Table::new(
            &widths,
            columns.iter().copied(),
            0.6 * size,
            true,
            0.2 * size,
        );
        table.rules(std::iter::repeat_n(false, rules[0]), thickness);
        let mut block = Block::default();
        let mut top = 0.;
        let mut bottom = 0.;
        for (i, (cells, line)) in measured.into_iter().enumerate() {
            bottom = table.row(
                cells.len(),
                line,
                minimum,
                f64::from(rows[i].gap) * size,
                0.,
            );
            if i == 0 {
                top = bottom;
            }
            for (index, cell) in cells.into_iter().enumerate() {
                let x = table.cell_x(index, f64::from(cell.width));
                block.add(cell, x as f32, -(bottom as f32));
            }
            table.rules(std::iter::repeat_n(false, rules[i + 1]), thickness);
        }
        let width = table.width as f32;
        let mut rule = |points: [P; 2]| {
            let item = Item::Line {
                pts: points.into(),
                closed: false,
                style: Style {
                    stroke: Some(self.color),
                    width: thickness as f32,
                    ..Style::default()
                },
            };
            block.row.items.push((item, None));
        };
        for (y, _) in table.horizontal {
            rule([P::new(0., -y as f32), P::new(width, -y as f32)]);
        }
        for stroke in table.vertical {
            let x = stroke.x as f32;
            rule([
                P::new(x, -stroke.y as f32),
                P::new(x, -(stroke.y + stroke.height) as f32),
            ]);
        }
        let base = match baseline {
            Baseline::Top => top,
            Baseline::Bottom => bottom,
            Baseline::Center => table.height * 0.5 + 0.25 * size,
        };
        block.shift(0., base as f32);
        block.width = width;
        block.row.extents.up = base as f32;
        block.row.extents.down = (table.height - base) as f32;
        Ok(block)
    }
}

fn roman(mut number: usize) -> String {
    let mut text = String::new();
    for (n, label) in [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ] {
        while number >= n {
            text.push_str(label);
            number -= n;
        }
    }
    text
}
