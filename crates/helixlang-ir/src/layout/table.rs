//! Geometry shared by text tables and mathematical arrays. All lengths use
//! the caller's units. Positions start at the top left and grow right and down.
use super::LineExtents;
use crate::Anchor;

/// The order of columns and vertical rules, including adjacent rules.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Column {
    Cell {
        anchor: Anchor,
        before: Option<f64>,
        after: Option<f64>,
    },
    Rule {
        dashed: bool,
    },
}

#[derive(Debug, Clone)]
pub struct VerticalRule {
    pub x: f64,
    pub y: f64,
    pub height: f64,
    pub dashed: bool,
}

struct Track {
    left: f64,
    width: f64,
    anchor: Anchor,
}

/// A table after measuring the widest cell per column. Only written cells
/// have positions. No rectangular expansion is needed for short rows.
pub struct Table {
    columns: Vec<Track>,
    separators: Vec<(usize, f64, bool)>,
    step: f64,
    pub width: f64,
    pub height: f64,
    pub horizontal: Vec<(f64, bool)>,
    pub vertical: Vec<VerticalRule>,
}

impl Table {
    /// Use 'padding' on each side unless a column specifies its own gap.
    /// The outer gaps can be omitted when the table sits inside delimiters.
    pub fn new(
        widths: &[f64],
        specs: impl Iterator<Item = Column>,
        padding: f64,
        outer: bool,
        step: f64,
    ) -> Self {
        let mut columns = Vec::with_capacity(widths.len());
        let mut separators = Vec::new();
        let mut specs = specs.peekable();
        let mut x = 0.;
        if !widths.is_empty() {
            for boundary in 0..=widths.len() {
                let mut first = true;
                while let Some(Column::Rule { dashed }) =
                    specs.next_if(|s| matches!(s, Column::Rule { .. }))
                {
                    if !first {
                        x += step;
                    }
                    separators.push((boundary, x, dashed));
                    first = false;
                }
                let Some(&width) = widths.get(boundary) else {
                    break;
                };
                let (anchor, before, after) = match specs.next() {
                    Some(Column::Cell {
                        anchor,
                        before,
                        after,
                    }) => (anchor, before, after),
                    _ => (Anchor::Center, None, None),
                };
                if outer || boundary > 0 {
                    x += before.unwrap_or(padding);
                }
                columns.push(Track {
                    left: x,
                    width,
                    anchor,
                });
                x += width;
                if outer || boundary + 1 < widths.len() {
                    x += after.unwrap_or(padding);
                }
            }
        }
        Self {
            columns,
            separators,
            step,
            width: x,
            height: 0.,
            horizontal: vec![],
            vertical: vec![],
        }
    }

    /// Left edge of an aligned cell in a measured column.
    pub fn cell_x(&self, index: usize, width: f64) -> f64 {
        let c = &self.columns[index];
        let slack = c.width - width;
        c.left
            + match c.anchor {
                Anchor::West => 0.,
                Anchor::Center => slack / 2.,
                Anchor::East => slack,
            }
    }

    /// Add a group of horizontal rules, separated by their center distances.
    /// Each flag is true for a dashed rule and false for a solid rule.
    pub fn rules(&mut self, lines: impl ExactSizeIterator<Item = bool>, thickness: f64) {
        let count = lines.len();
        if count == 0 {
            return;
        }
        for (i, dashed) in lines.enumerate() {
            self.horizontal
                .push((self.height + thickness / 2. + i as f64 * self.step, dashed));
        }
        self.height += thickness + (count - 1) as f64 * self.step;
    }

    /// Place the separators of the written cells and return their baseline.
    /// Positive extra space raises the minimum depth. Negative space shifts
    /// the following boundary without shortening any stroke.
    pub fn row(
        &mut self,
        count: usize,
        line: LineExtents<f64>,
        min_depth: f64,
        gap: f64,
        extra: f64,
    ) -> f64 {
        let depth = line.down.max(min_depth + gap) + extra;
        for &(boundary, x, dashed) in &self.separators {
            if boundary > count {
                break;
            }
            self.vertical.push(VerticalRule {
                x,
                y: self.height,
                height: line.up + depth,
                dashed,
            });
        }
        let baseline = self.height + line.up;
        self.height += line.up + depth + gap.min(0.);
        baseline
    }
}
