//! Validation of output work in completed layouts, without creating drawing items.
use crate::layout_box::{BoxContent, LayoutBox, VBoxChildKind};

/// Maximum estimated drawing items accepted by [`validate_layout`].
pub const MAX_LAYOUT_OUTPUT_ITEMS: usize = 65_536;

/// The count is independent of translation and uniform scaling. DisplayList
/// conversion uses this same count, avoiding an unbounded floating-point loop.
/// Layout validation checks dimensions before using it; conversion itself
/// does not enforce an output budget.
pub(crate) fn vertical_dash_count(height: f64, thickness: f64) -> usize {
    (height / (8.0 * thickness)).ceil().max(0.0) as usize
}

fn own_cost(box_: &LayoutBox) -> Result<usize, String> {
    Ok(match &box_.content {
        BoxContent::Glyph { .. }
        | BoxContent::Rule { .. }
        | BoxContent::Outline { .. } => 1,
        BoxContent::GlyphRun { glyphs } => glyphs.len(),
        BoxContent::Fraction { bar_thickness, .. } => usize::from(*bar_thickness > 0.0),
        BoxContent::Radical { .. } => 2, // Surd glyph and overbar.
        BoxContent::Angl { .. }
        | BoxContent::Overline { .. }
        | BoxContent::Underline { .. } => 1,
        BoxContent::Composite { rules, .. } => rules.len(),
        BoxContent::Array {
            col_separators,
            hlines_before_row,
            rule_thickness,
            ..
        } => {
            let mut cost = hlines_before_row
                .iter()
                .fold(0usize, |sum, row| sum.saturating_add(row.len()));
            let dashed = col_separators
                .iter()
                .filter(|sep| **sep == Some(true))
                .count();
            let solid = col_separators
                .iter()
                .filter(|sep| **sep == Some(false))
                .count();
            cost = cost.saturating_add(solid);
            if dashed > 0 {
                let height = box_.height + box_.depth;
                let period = 8.0 * rule_thickness;
                if !height.is_finite()
                    || height < 0.0
                    || !period.is_finite()
                    || period <= 0.0
                {
                    return Err("Invalid dashed separator geometry".into());
                }
                cost = cost.saturating_add(
                    vertical_dash_count(height, *rule_thickness).saturating_mul(dashed),
                );
            }
            cost
        }
        BoxContent::HBox(_)
        | BoxContent::VBox(_)
        | BoxContent::SupSub { .. }
        | BoxContent::OpLimits { .. }
        | BoxContent::Accent { .. }
        | BoxContent::LeftRight { .. }
        | BoxContent::RaiseBox { .. }
        | BoxContent::Scaled { .. }
        | BoxContent::Kern
        | BoxContent::Empty => 0,
    })
}

// Exhaustive traversal: new box variants must explicitly define their children
// and own cost. The input tree stays alive and immutable throughout the walk.
fn children<'a>(box_: &'a LayoutBox, mut visit: impl FnMut(&'a LayoutBox)) {
    match &box_.content {
        BoxContent::HBox(boxes) => boxes.iter().for_each(visit),
        BoxContent::VBox(boxes) => {
            for child in boxes {
                if let VBoxChildKind::Box(body) = &child.kind {
                    visit(body);
                }
            }
        }
        BoxContent::Fraction { numer, denom, .. } => {
            visit(numer);
            visit(denom);
        }
        BoxContent::SupSub { base, sup, sub, .. }
        | BoxContent::OpLimits { base, sup, sub, .. } => {
            visit(base);
            if let Some(sup) = sup {
                visit(sup);
            }
            if let Some(sub) = sub {
                visit(sub);
            }
        }
        BoxContent::Radical { body, index, .. } => {
            visit(body);
            if let Some(index) = index {
                visit(index);
            }
        }
        BoxContent::Accent { base, accent, .. } => {
            visit(base);
            visit(accent);
        }
        BoxContent::LeftRight { left, right, inner } => {
            visit(left);
            visit(right);
            visit(inner);
        }
        BoxContent::Array { cells, .. } => {
            for row in cells {
                for cell in row {
                    visit(cell);
                }
            }
        }
        BoxContent::RaiseBox { body, .. }
        | BoxContent::Scaled { body, .. }
        | BoxContent::Angl { body, .. }
        | BoxContent::Overline { body, .. }
        | BoxContent::Underline { body, .. } => visit(body),
        BoxContent::Composite { children, .. } => {
            for child in children {
                visit(&child.box_);
            }
        }
        BoxContent::Glyph { .. }
        | BoxContent::GlyphRun { .. }
        | BoxContent::Rule { .. }
        | BoxContent::Outline { .. }
        | BoxContent::Kern
        | BoxContent::Empty => {}
    }
}

/// Validate the output-work budget of a completed layout without creating drawing items.
///
/// Call after [`crate::layout`] and before [`crate::to_display_list`] when handling
/// untrusted input. This does not modify the layout. The check covers drawing-item
/// costs and dashed separator dimensions, not arbitrary hand-built tree validity.
pub fn validate_layout(root: &LayoutBox) -> Result<(), String> {
    output_cost(root).map(|_| ())
}

fn output_cost(root: &LayoutBox) -> Result<usize, String> {
    let mut pending = vec![root];
    let mut cost = 0usize;
    while let Some(box_) = pending.pop() {
        cost = cost.saturating_add(own_cost(box_)?);
        if cost > MAX_LAYOUT_OUTPUT_ITEMS {
            return Err("Layout resource limit exceeded".into());
        }
        children(box_, |child| pending.push(child));
    }
    Ok(cost)
}

/// Check input before recursion, rectangular padding and shadow cloning.
/// Group wrappers count as real levels here, unlike source nesting in TeX.
pub(crate) fn validate_input(nodes: &[crate::Node]) -> Result<(), String> {
    use crate::Node;
    const LIMIT: &str = "Layout resource limit exceeded";
    fn visit(
        n: &Node,
        depth: usize,
        weight: usize,
        remaining: &mut usize,
    ) -> Result<(), String> {
        if depth > 96 {
            return Err(LIMIT.into());
        }
        let cost = match n {
            Node::Array {
                body,
                hlines_before_row,
                ..
            } => {
                let cols = body.iter().map(Vec::len).max().unwrap_or(0).max(1);
                let gaps = body
                    .iter()
                    .fold(1usize, |cost, row| cost.saturating_add(cols - row.len()));
                hlines_before_row
                    .iter()
                    .fold(gaps, |cost, rules| cost.saturating_add(rules.len()))
            }
            Node::Op {
                name: Some(name), ..
            } => name.chars().count().max(1),
            _ => 1,
        };
        *remaining = remaining
            .checked_sub(cost.saturating_mul(weight))
            .ok_or(LIMIT)?;
        let child_weight = if matches!(n, Node::Pmb { .. }) {
            weight * 2
        } else {
            weight
        };
        let mut child = |item: &Node| visit(item, depth + 1, child_weight, remaining);
        match n {
            Node::OrdGroup { body }
            | Node::OperatorName { body, .. }
            | Node::Styling { body, .. }
            | Node::LeftRight { body, .. }
            | Node::Phantom { body }
            | Node::MClass { body, .. }
            | Node::Pmb { body, .. }
            | Node::Op {
                body: Some(body), ..
            } => body.iter().try_for_each(child)?,
            Node::SupSub { base, sup, sub } => {
                for part in [base, sup, sub].into_iter().flatten() {
                    child(part)?;
                }
            }
            Node::GenFrac { numer, denom, .. } => {
                child(numer)?;
                child(denom)?;
            }
            Node::XArrow { label, .. } if crate::contours::stretch(label).is_none() => {
                return Err(format!("Unknown formula arrow `{label}`"));
            }
            Node::Sqrt { body, index, .. }
            | Node::XArrow {
                body, below: index, ..
            } => {
                child(body)?;
                if let Some(item) = index {
                    child(item)?;
                }
            }
            Node::Accent { base: body, .. }
            | Node::AccentUnder { base: body, .. }
            | Node::HorizBrace { base: body, .. }
            | Node::Font { body, .. }
            | Node::Overline { body }
            | Node::Underline { body }
            | Node::VPhantom { body }
            | Node::Smash { body, .. }
            | Node::Enclose { body, .. }
            | Node::Lap { body, .. }
            | Node::VCenter { body } => child(body)?,
            Node::Array { body, .. } => body.iter().flatten().try_for_each(child)?,
            Node::MathChoice {
                display,
                text,
                script,
                scriptscript,
            } => {
                for list in [display, text, script, scriptscript] {
                    list.iter().try_for_each(&mut child)?;
                }
            }
            Node::Atom { .. }
            | Node::Ord { .. }
            | Node::OpToken { .. }
            | Node::SpacingNode { .. }
            | Node::Op { body: None, .. }
            | Node::DelimSizing { .. }
            | Node::Middle { .. }
            | Node::Rule { .. }
            | Node::Kern { .. }
            | Node::Cr { .. }
            | Node::Internal {} => {}
        }
        Ok(())
    }
    let mut remaining = MAX_LAYOUT_OUTPUT_ITEMS;
    nodes
        .iter()
        .try_for_each(|n| visit(n, 1, 1, &mut remaining))
}
