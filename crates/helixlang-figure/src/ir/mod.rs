//! Drawing instructions plus named places and final expression bindings.
use crate::font::Font;
use crate::shape::Shape;
pub use helixlang_ir::*;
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
    /// Frame shared by SVG `viewBox` and `Figure::size()`. It starts
    /// with the measured ink or the frame fixed by `bbox`. The page
    /// limits `left` and `right` can reduce its width.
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
    /// Final top-level bindings, excluding caller inputs and nested scopes.
    pub bindings: BTreeMap<String, crate::expr::Value>,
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
            bindings: BTreeMap::new(),
            font: Font::builtin_arc(),
        }
    }
}

impl Figure {
    /// Wide and tall the figure is, in logical pixels.
    pub fn size(&self) -> (f32, f32) {
        self.bounds.size()
    }

    /// Read a numeric drawing binding as an `f64`.
    /// Use [Self::bindings] for the exact integer or a nonnumeric value.
    pub fn number(&self, name: &str) -> Option<f64> {
        self.bindings.get(name)?.as_f64()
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

/// What one name in a figure stands for.
///
/// A point and a closed shape share a namespace. The reference `"frame"`
/// selects one object (`docs/HELIXLANG.md` §2.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// A `point`, or the center of a shape asked for by its bare name.
    Point(P),
    /// A named shape or group box, reduced to what its anchors need.
    Shape(Shape),
}

impl Place {
    /// The point position or shape center. For a shape, `"frame"` and
    /// `anchor("frame","center")` coincide here. Path endpoints using
    /// a shape name can still be trimmed to the border.
    pub fn at(&self) -> P {
        match self {
            Place::Point(p) => *p,
            Place::Shape(s) => s.center,
        }
    }
}

/// Drawing text must be representable in XML 1.0, including host-supplied labels.
pub fn check_text(text: &str) -> Result<(), String> {
    if let Some(ch) = text.chars().find(|&ch| {
        !matches!(ch, '\t' | '\n' | '\r' | ' '..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
    }) {
        return Err(format!(
            "Drawing text cannot contain U+{:04X} (invalid XML character)",
            ch as u32
        ));
    }
    Ok(())
}
