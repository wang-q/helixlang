//! Figure IR: a flat list of items in absolute, y-up logical pixels.
//!
//! Everything the renderer and the SVG writer see goes through this module.
//! Nothing here knows about a renderer, about the DSL, or about LaTeX — a `Math`
//! item carries both the source string and its first-pass drawing parts. Writers
//! may use those parts directly or ask the typesetter for an SVG fragment.

mod geometry;
mod item;
mod math;
mod style;
mod tips;

pub use geometry::{Bounds, P, Place, Seg, Subpath};
pub use item::Item;
pub use math::{MathBox, MathPart, MathStyle, PathCmd};
pub use style::{
    Anchor, Cap, Dash, Fading, FillRule, Join, Paint, Rgba, Side, Style, Tile,
};
pub use tips::{Arrow, Heads, MAX_TIPS, Tip, TipFill, TipKind, TipMode, Tips};

use crate::font::Font;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A compiled figure.
#[derive(Clone, Debug)]
pub struct Figure {
    /// Drawing order: later items sit on top.
    pub items: Vec<Item>,
    /// Named places — points and the shapes that carry anchors — kept for tests
    /// and for callers that need to line things up.
    pub names: BTreeMap<String, Place>,
    /// The picture's frame: the geometric bounds of painted items, or the box a
    /// `bbox` statement wrote down, cut on the sides a `trim` statement names.
    ///
    /// Usually just the ink. The two exceptions are the author's, so this is
    /// the field the SVG `viewBox` and `Figure::size()` both read.
    pub bounds: Bounds,
    /// Where a new layer begins, as indices into `items`. Ascending, never 0.
    ///
    /// A layer is a stack of items that has to be drawn as a unit against
    /// everything outside it — a grid under the bars, a rule over them. The
    /// figure does not say at what depth each layer sits: that is the caller's
    /// knowledge, because only the caller knows what shares the figure with the
    /// drawing. Empty for a file that never says `layer`, which is
    /// almost every file.
    pub splits: Vec<usize>,
    /// The numbers the file defined for itself, by the name it gave them.
    ///
    /// `let ring0_in = $( 0.100 * $radius );` is a decision the *drawing* made:
    /// where a band starts, how tall a row is. A caller that has to agree with
    /// the picture — a hit test on a wheel, say — should ask the picture rather
    /// than keep a second copy of the number, so the table comes back with the
    /// figure. Only this file's own `let`s are here: the font's metrics and the
    /// caller's bag are not the page's, and a caller reading one back would be
    /// reading its own handwriting.
    pub lets: BTreeMap<String, crate::vars::Var>,
    /// The UI face, including optional bold and italic siblings.
    ///
    /// UI text widths use the requested cut; UI vertical metrics use the plain
    /// face. Serif, mono and math have their own metrics. SVG viewers can select
    /// different fonts from their system stacks.
    pub font: Arc<Font>,
}

impl Default for Figure {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            names: BTreeMap::new(),
            bounds: Bounds::default(),
            splits: Vec::new(),
            lets: BTreeMap::new(),
            font: Font::builtin_arc(),
        }
    }
}

impl Figure {
    /// Wide and tall the figure is, in logical pixels.
    pub fn size(&self) -> (f32, f32) {
        self.bounds.size()
    }

    /// The number the file bound to `name` for itself, if it bound one.
    ///
    /// A caller that asks for a name the file never defined — or defined as a
    /// run of them, or as a word — gets `None` and has to decide what that
    /// means. It is deliberately not a panic and not a zero: a missing number
    /// is the caller's assumption being wrong, and only the caller can say
    /// whether that is a build bug or a state the figure may be in.
    pub fn number(&self, name: &str) -> Option<f64> {
        match self.lets.get(name) {
            Some(crate::vars::Var::Num(n)) => Some(*n),
            _ => None,
        }
    }

    /// The drawing cut into layers, back to front.
    ///
    /// One slice for a file with no `layer` statements, so a caller that does
    /// not care about layers can keep treating the figure as one stack.
    pub fn layers(&self) -> Vec<&[Item]> {
        let mut out = Vec::with_capacity(self.splits.len() + 1);
        let mut from = 0;
        for &at in &self.splits {
            out.push(&self.items[from..at]);
            from = at;
        }
        out.push(&self.items[from..]);
        out
    }
}
