//! Lay out resolved text, formulas and environments relative to the first baseline.
mod environments;
mod flow;

use crate::node::Node;
use crate::resource_limits::MAX_LAYOUT_OUTPUT_ITEMS;
use helixdraw_ir::{
    Anchor, Item, MathStyle, P, Rgba,
    font::{Cut, Face, Font},
    layout::{
        Align, Measure, MeasuredRow as Row, half_ex, line_gap, map_row_points,
        table::Column,
    },
};

/// Host font and column geometry in logical pixels.
#[derive(Clone, Copy)]
pub struct Options<'a> {
    pub font: &'a Font,
    pub face: Face,
    pub cut: Cut,
    pub size: f32,
    pub color: Rgba,
    pub width: Option<f32>,
    pub align: Align,
}

/// A change in the surrounding text face, scoped to its children.
#[derive(Clone, Copy)]
pub enum FontChange {
    Bold,
    Medium,
    Italic,
    Upright,
    Emphasis,
    Normal,
    Family(Face),
}

/// Which baseline of a child box sits on the parent's baseline.
#[derive(Clone, Copy)]
pub enum Baseline {
    Top,
    Center,
    Bottom,
}

/// A resolved fragment. Text is literal, lengths are in em and formulas
/// contain layout nodes. Only the original label is copied into the IR.
pub enum Part<'a> {
    Text(&'a str),
    Math {
        source: &'a str,
        style: MathStyle,
        body: Vec<Node>,
    },
    Styled(FontChange, Vec<Self>),
    Mbox(Vec<Self>),
    List {
        numbered: bool,
        items: Vec<Vec<Self>>,
    },
    Tabular {
        columns: Vec<Column>,
        rows: Vec<TableRow<'a>>,
        /// Number of horizontal rules at each boundary, including the bottom.
        rules: &'a [usize],
        baseline: Baseline,
    },
    Parbox {
        baseline: Baseline,
        width: f32,
        body: Vec<Self>,
    },
    Break(f32),
    Paragraph,
}

/// A ragged row with optional extra space below it, in em.
pub struct TableRow<'a> {
    pub cells: Vec<Vec<Part<'a>>>,
    pub gap: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Typeface {
    face: Face,
    cut: Cut,
}

impl Typeface {
    fn changed(mut self, change: FontChange, default: Face) -> Self {
        let bold = self.cut.bold();
        let italic = self.cut.italic();
        match change {
            FontChange::Bold => self.cut = Cut::new(true, italic),
            FontChange::Medium => self.cut = Cut::new(false, italic),
            FontChange::Italic => self.cut = Cut::new(bold, true),
            FontChange::Upright => self.cut = Cut::new(bold, false),
            FontChange::Emphasis => self.cut = Cut::new(bold, !italic),
            FontChange::Family(face) => self.face = face,
            FontChange::Normal => {
                self.face = default;
                self.cut = Cut::Plain;
            }
        }
        self
    }
}

/// An unplaced block. Positions are relative to the first baseline.
#[derive(Default)]
pub struct Block {
    row: Row,
    last_base: f32,
    width: f32,
    formula: bool,
}

impl Block {
    /// A single formula with no enclosing column has its own native anchor.
    pub fn is_formula(&self) -> bool {
        self.formula
    }

    pub fn measure(&self) -> Measure {
        let ext = self.row.extents;
        Measure {
            width: self.width,
            up: ext.up,
            down: ext.down,
            half: (ext.up - ext.down) * 0.5,
        }
    }

    fn shift(&mut self, dx: f32, dy: f32) {
        for (item, _) in &mut self.row.items {
            map_row_points(item, |p| p.shifted(dx, dy));
        }
    }

    // A box ending in text can become the prefix of a longer line.
    fn keep_last_width(&mut self) {
        if let Some((Item::Text { text_length, .. }, Some(m))) =
            self.row.items.last_mut()
        {
            *text_length = Some(m.width);
        }
    }

    pub fn append_to(mut self, row: &mut Row, x: f32, y: f32, more: bool) {
        if more {
            self.keep_last_width();
        }
        row.extents
            .include(self.row.extents.up, self.row.extents.down);
        self.shift(x, y);
        row.items.append(&mut self.row.items);
    }

    fn add(&mut self, mut child: Self, x: f32, y: f32) {
        let ext = child.row.extents;
        self.row.extents.include(ext.up + y, ext.down - y);
        self.width = self.width.max(x + child.width);
        child.shift(x, y);
        self.row.items.append(&mut child.row.items);
    }

    fn stack(&mut self, line: Self, x: f32, first: bool, size: f32, gap: f32) {
        let base = if first {
            0.
        } else {
            (self.last_base - line_gap(size))
                .min(-self.row.extents.down - line.row.extents.up)
                - gap
        };
        self.last_base = base + line.last_base;
        self.add(line, x, base);
    }

    fn rebase(&mut self, baseline: Baseline, size: f32) {
        let dy = match baseline {
            Baseline::Top => return,
            Baseline::Center => size * 0.25 - self.measure().half,
            Baseline::Bottom => -self.last_base,
        };
        self.shift(0., dy);
        self.row.extents.up += dy;
        self.row.extents.down -= dy;
        self.last_base += dy;
    }

    /// Consume the block, keeping local positions and unrounded advances.
    pub fn into_row(self) -> Row {
        self.row
    }
}

struct Typesetter<'a> {
    font: &'a Font,
    face: Face,
    size: f32,
    color: Rgba,
    depth: usize,
    input_budget: usize,
    remaining: usize,
    numbering: usize,
}

impl Typesetter<'_> {
    // Empty cells and groups still cost work even though they emit nothing.
    fn visit(&mut self, count: usize) -> Result<(), String> {
        self.input_budget = self
            .input_budget
            .checked_sub(count)
            .ok_or("LaTeX fragment input limit exceeded")?;
        Ok(())
    }

    fn charge(&mut self, cost: usize) -> Result<(), String> {
        self.remaining = self
            .remaining
            .checked_sub(cost)
            .ok_or("LaTeX fragment layout limit exceeded")?;
        Ok(())
    }

    fn formula(
        &mut self,
        source: &str,
        body: &[Node],
        style: MathStyle,
    ) -> Result<Block, String> {
        let parts =
            crate::prepare_with_budget(body, self.color, style, &mut self.input_budget)?;
        self.charge(parts.items.len().max(1))?;
        let metrics = parts.metrics(self.size);
        let item = Item::Math {
            pos: P::new(0., 0.),
            anchor: Anchor::West,
            rotate: 0.,
            latex: source.to_owned(),
            size: self.size,
            color: self.color,
            style,
            metrics,
            parts,
        };
        let measure = Measure::formula(metrics);
        let mut block = Block {
            width: metrics.width,
            formula: true,
            ..Block::default()
        };
        block.row.extents.up = measure.up;
        block.row.extents.down = measure.down;
        block.row.items.push((item, Some(measure)));
        Ok(block)
    }
}

/// Measure all parts, retaining native text, formulas, table rules and bullets.
pub fn typeset(parts: &[Part<'_>], options: Options<'_>) -> Result<Block, String> {
    let Options {
        font,
        face,
        cut,
        size,
        color,
        width,
        align,
    } = options;
    if !size.is_finite() || size < 0. || width.is_some_and(|w| !w.is_finite() || w <= 0.)
    {
        return Err(
            "Expected a finite nonnegative size and positive column width".into(),
        );
    }
    let mut setter = Typesetter {
        font,
        face,
        size,
        color,
        depth: 0,
        remaining: MAX_LAYOUT_OUTPUT_ITEMS,
        input_budget: MAX_LAYOUT_OUTPUT_ITEMS,
        numbering: 0,
    };
    let block = if let [
        Part::Math {
            source,
            style,
            body,
        },
    ] = parts
        && width.is_none()
    {
        setter.formula(source, body, *style)?
    } else {
        setter.block(parts, Typeface { face, cut }, width, align)?
    };
    let m = block.measure();
    if ![m.width, m.up, m.down, m.half]
        .iter()
        .all(|n| n.is_finite())
        || block
            .row
            .items
            .iter()
            .any(|(item, _)| !item.geometry_is_finite())
    {
        return Err("LaTeX fragment geometry exceeds the supported range".into());
    }
    Ok(block)
}
