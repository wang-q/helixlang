//! Shared line breaking, advances and measured rows for text and formulas.
use super::{LineExtents, Measure};
use crate::{
    Anchor, Item, P, Rgba,
    font::{Cut, Face, Font},
};

/// Which edge of a box's ink the lines are set against — TikZ's `align`, without
/// the values that only change how a *broken* right border looks (`flush left`
/// and its two siblings say the same thing here: the breaks are the same, and
/// the border left over is ragged either way).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
    /// Both edges flush: the gaps between words grow until the line reaches the
    /// column. TikZ's `justify` — `pgfmanual-en-tikz-shapes.tex:1057-1067`.
    Justify,
}

/// Tolerance in logical pixels for both shape text and mixed captions.
pub const COLUMN_EPSILON: f32 = 1e-3;

/// A non-text neighbor such as a formula has no edge character. Dropping
/// a gap must not strand punctuation at either edge of the line.
pub fn break_at(left: Option<char>, right: Option<char>, space: bool) -> bool {
    if left.is_some_and(|c| NO_BREAK_AFTER.contains(&c))
        || right.is_some_and(|c| NO_BREAK_BEFORE.contains(&c))
    {
        return false;
    }
    space
        || (left == Some('-') && right != Some('-'))
        || left.is_some_and(is_cjk)
        || right.is_some_and(is_cjk)
}

/// A character Chinese type sets without spaces between its neighbours.
fn is_cjk(ch: char) -> bool {
    matches!(
        ch as u32,
        0x2E80..=0x9FFF | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFFEF
    )
}

/// Punctuation that may not start a line.
const NO_BREAK_BEFORE: &[char] = &[
    '，', '。', '、', '；', '：', '？', '！', '）', '」', '』', '》', '〉', '】', '”',
    '’', ',', '.', ';', ':', '?', '!', ')', ']', '}', '%',
];

/// Punctuation that may not end a line.
const NO_BREAK_AFTER: &[char] =
    &['（', '「', '『', '《', '〈', '【', '“', '‘', '(', '[', '{'];

/// Distance between the baselines of two lines of one block, in pixels —
/// TeX's `\baselineskip`, 1.2 em.
pub fn line_gap(size: f32) -> f32 {
    size * 1.2
}

/// Half a lower-case `x` at this size, in pixels: how far `mid` sits above the
/// baseline.
///
/// One expression for both readers — a line of type and a shape's box — so the
/// two cannot disagree about what `mid` means.
pub fn half_ex(face: Face, font: &Font, size: f32) -> f32 {
    0.5 * face.x_height(font) * size
}

/// Keep the unrounded advance independent of the visible, pixel-aligned run.
pub struct MeasuredRun<'a> {
    pub words: &'a str,
    pub lead: f32,
    pub width: f32,
    pub advance: f32,
    face: Face,
    cut: Cut,
    size: f32,
}

impl<'a> MeasuredRun<'a> {
    pub fn new(text: &'a str, face: Face, cut: Cut, size: f32, font: &Font) -> Self {
        let words = text.trim();
        let advance = face.width(font, cut, text, size);
        let lead = &text[..text.len() - text.trim_start().len()];
        Self {
            words,
            advance,
            lead: if lead.is_empty() {
                0.
            } else {
                face.width(font, cut, lead, size)
            },
            width: if words.len() == text.len() {
                advance
            } else {
                face.width(font, cut, words, size)
            },
            face,
            cut,
            size,
        }
    }

    pub fn place(&self, pos: P, color: Rgba, rotate: f32, keep_width: bool) -> Item {
        Item::Text {
            pos,
            anchor: Anchor::West,
            text: self.words.to_owned(),
            size: self.size,
            color,
            face: self.face,
            cut: self.cut,
            rotate,
            text_length: keep_width.then_some(self.width),
        }
    }
}

/// A baseline and its measured pieces before a shared rotation.
#[derive(Default)]
pub struct MeasuredRow {
    // Text and formulas rotate around their own boxes. Table rules and list
    // markers follow the same transform directly in drawing coordinates.
    pub items: Vec<(Item, Option<Measure>)>,
    pub extents: LineExtents<f32>,
}

impl MeasuredRow {
    pub fn push_run(
        &mut self,
        run: &MeasuredRun<'_>,
        start: P,
        color: Rgba,
        font: &Font,
        more: bool,
    ) {
        if !run.words.is_empty() {
            self.push(
                run.place(start.shifted(run.lead, 0.), color, 0., more),
                Measure::text(run.width, run.face, font, run.size),
            );
        }
    }

    pub fn push(&mut self, item: Item, measure: Measure) {
        self.extents.include(measure.up, measure.down);
        self.items.push((item, Some(measure)));
    }
}

/// Transform one of the text, math, rule or bullet items of a measured row.
pub fn map_row_points(item: &mut Item, f: impl Fn(P) -> P) {
    match item {
        Item::Text { pos, .. }
        | Item::Math { pos, .. }
        | Item::Circle { center: pos, .. } => *pos = f(*pos),
        Item::Line { pts, .. } => {
            for p in pts {
                *p = f(*p);
            }
        }
        _ => unreachable!("unexpected item in a measured row"),
    }
}
