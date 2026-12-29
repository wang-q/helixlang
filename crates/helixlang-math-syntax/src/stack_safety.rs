use crate::parse_node::ParseNode;
use std::{cell::Cell, rc::Rc};
pub(crate) const MAX_INPUT_DEPTH: usize = 32;
/// Bound AST, padded array cells, and rules after expanding bold shadow layers.
const MAX_LAYOUT_WORK: usize = 65_536;

#[derive(Debug, Clone, Copy)]
pub(crate) struct DepthExceeded;

#[derive(Clone)]
pub(crate) struct DepthBudget {
    inner: Rc<DepthState>,
}

struct DepthState {
    current: Cell<usize>,
    limit: usize,
}

pub(crate) struct DepthGuard {
    state: Rc<DepthState>,
}

impl DepthBudget {
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            inner: Rc::new(DepthState {
                current: Cell::new(0),
                limit,
            }),
        }
    }

    pub(crate) fn enter(&self) -> Result<DepthGuard, DepthExceeded> {
        self.ensure_additional(1)?;
        self.inner.current.set(self.current() + 1);
        Ok(DepthGuard {
            state: self.inner.clone(),
        })
    }

    pub(crate) fn ensure_additional(
        &self,
        additional: usize,
    ) -> Result<(), DepthExceeded> {
        if self.current().saturating_add(additional) > self.inner.limit {
            Err(DepthExceeded)
        } else {
            Ok(())
        }
    }

    pub(crate) fn current(&self) -> usize {
        self.inner.current.get()
    }
}

impl Drop for DepthGuard {
    fn drop(&mut self) {
        let old = self.state.current.get();
        debug_assert!(old > 0);
        self.state.current.set(old - 1);
    }
}

pub(crate) fn validate_parse_nodes(
    nodes: &[ParseNode],
    limit: usize,
) -> crate::error::ParseResult<()> {
    let (depth, work) = analyze_nodes(nodes)?;
    if depth > limit {
        return Err(crate::error::ParseError::recursion_limit_exceeded());
    }
    if work > MAX_LAYOUT_WORK {
        return Err(crate::error::ParseError::msg(
            "Layout resource limit exceeded",
        ));
    }
    Ok(())
}

fn analyze_nodes(nodes: &[ParseNode]) -> crate::ParseResult<(usize, usize)> {
    #[derive(Clone, Copy)]
    struct Visit<'a> {
        node: &'a ParseNode,
        depth: usize,
        suppress_group_cost: bool,
        weight: usize,
    }

    fn push_node<'a>(
        stack: &mut Vec<Visit<'a>>,
        node: &'a ParseNode,
        depth: usize,
        suppress_group_cost: bool,
        weight: usize,
    ) {
        stack.push(Visit {
            node,
            depth,
            suppress_group_cost,
            weight,
        });
    }

    fn push_nodes<'a>(
        stack: &mut Vec<Visit<'a>>,
        nodes: &'a [ParseNode],
        depth: usize,
        weight: usize,
    ) {
        for node in nodes.iter().rev() {
            push_node(stack, node, depth, false, weight);
        }
    }

    let mut max_depth = 0usize;
    let mut work = 0usize;
    let mut stack = Vec::new();
    push_nodes(&mut stack, nodes, 0, 1);

    while let Some(visit) = stack.pop() {
        let own_work = match visit.node {
            ParseNode::Size { .. }
            | ParseNode::LeftRightRight { .. }
            | ParseNode::Environment { .. }
            | ParseNode::Infix { .. }
            | ParseNode::AccentToken { .. } => {
                return Err(crate::ParseError::msg("Unexpected token in formula"));
            }
            ParseNode::Verb { body, .. } => body.chars().count().max(1),
            ParseNode::MathOrd { text, .. }
            | ParseNode::TextOrd { text, .. }
            | ParseNode::Atom { text, .. }
            | ParseNode::OpToken { text, .. } => text.chars().count().max(1),
            ParseNode::Op {
                name: Some(name), ..
            } => name.chars().count().max(1),
            // Supplied cells are charged by the child AST walk. Charge missing
            // cells here too, before layout allocates the rectangular array
            // grid. Summing row deficits avoids overflowing rows * columns.
            // Both padding and horizontal rules inherit enclosing bold weight.
            ParseNode::Array {
                body,
                hlines_before_row,
                ..
            } => {
                let columns = body.iter().map(Vec::len).max().unwrap_or(0);
                let padded_work = body
                    .iter()
                    .fold(1usize, |work, row| work.saturating_add(columns - row.len()));
                hlines_before_row
                    .iter()
                    .fold(padded_work, |work, rules| work.saturating_add(rules.len()))
            }
            _ => 1,
        };
        work = work.saturating_add(visit.weight.saturating_mul(own_work));
        let child_weight = visit.weight.saturating_mul(
            if matches!(visit.node, ParseNode::Pmb { .. }) {
                2
            } else {
                1
            },
        );
        max_depth = max_depth.max(visit.depth);
        match visit.node {
            ParseNode::Atom { .. }
            | ParseNode::MathOrd { .. }
            | ParseNode::TextOrd { .. }
            | ParseNode::OpToken { .. }
            | ParseNode::AccentToken { .. }
            | ParseNode::SpacingNode { .. }
            | ParseNode::Size { .. }
            | ParseNode::DelimSizing { .. }
            | ParseNode::LeftRightRight { .. }
            | ParseNode::Middle { .. }
            | ParseNode::Rule { .. }
            | ParseNode::Kern { .. }
            | ParseNode::Environment { .. }
            | ParseNode::Cr { .. }
            | ParseNode::Infix { .. }
            | ParseNode::Internal { .. }
            | ParseNode::Verb { .. } => {}

            ParseNode::OrdGroup { body, .. } => {
                let child_depth = if visit.suppress_group_cost {
                    visit.depth
                } else {
                    visit.depth + 1
                };
                max_depth = max_depth.max(child_depth);
                push_nodes(&mut stack, body, child_depth, child_weight);
            }
            ParseNode::SupSub { base, sup, sub, .. } => {
                if let Some(base) = base.as_deref() {
                    push_node(&mut stack, base, visit.depth, false, child_weight);
                }
                if let Some(sup) = sup.as_deref() {
                    push_node(&mut stack, sup, visit.depth + 1, true, child_weight);
                }
                if let Some(sub) = sub.as_deref() {
                    push_node(&mut stack, sub, visit.depth + 1, true, child_weight);
                }
            }
            ParseNode::GenFrac { numer, denom, .. } => {
                push_node(&mut stack, numer, visit.depth + 1, true, child_weight);
                push_node(&mut stack, denom, visit.depth + 1, true, child_weight);
            }
            ParseNode::Sqrt { body, index, .. } => {
                push_node(&mut stack, body, visit.depth + 1, true, child_weight);
                if let Some(index) = index.as_deref() {
                    push_node(&mut stack, index, visit.depth + 1, true, child_weight);
                }
            }
            ParseNode::Accent { base, .. } | ParseNode::AccentUnder { base, .. } => {
                push_node(&mut stack, base, visit.depth + 1, true, child_weight);
            }
            ParseNode::Op { body, .. } => {
                if let Some(body) = body {
                    push_nodes(&mut stack, body, visit.depth + 1, child_weight);
                }
            }
            ParseNode::OperatorName { body, .. }
            | ParseNode::Text { body, .. }
            | ParseNode::Styling { body, .. }
            | ParseNode::Sizing { body, .. }
            | ParseNode::LeftRight { body, .. }
            | ParseNode::Phantom { body, .. }
            | ParseNode::MClass { body, .. }
            | ParseNode::HBox { body, .. }
            | ParseNode::Pmb { body, .. } => {
                push_nodes(&mut stack, body, visit.depth + 1, child_weight);
            }
            ParseNode::Font { body, .. }
            | ParseNode::Overline { body, .. }
            | ParseNode::Underline { body, .. }
            | ParseNode::VPhantom { body, .. }
            | ParseNode::Smash { body, .. }
            | ParseNode::HorizBrace { base: body, .. }
            | ParseNode::Enclose { body, .. }
            | ParseNode::Lap { body, .. }
            | ParseNode::RaiseBox { body, .. }
            | ParseNode::VCenter { body, .. } => {
                push_node(&mut stack, body, visit.depth + 1, true, child_weight);
            }
            ParseNode::Array { body, .. } => {
                for row in body.iter().rev() {
                    push_nodes(&mut stack, row, visit.depth + 1, child_weight);
                }
            }
            ParseNode::MathChoice {
                display,
                text,
                script,
                scriptscript,
                ..
            } => {
                push_nodes(&mut stack, scriptscript, visit.depth + 1, child_weight);
                push_nodes(&mut stack, script, visit.depth + 1, child_weight);
                push_nodes(&mut stack, text, visit.depth + 1, child_weight);
                push_nodes(&mut stack, display, visit.depth + 1, child_weight);
            }
            ParseNode::XArrow { body, below, .. } => {
                push_node(&mut stack, body, visit.depth + 1, true, child_weight);
                if let Some(below) = below.as_deref() {
                    push_node(&mut stack, below, visit.depth + 1, true, child_weight);
                }
            }
            ParseNode::HtmlMathMl { html, mathml, .. } => {
                push_nodes(&mut stack, mathml, visit.depth + 1, child_weight);
                push_nodes(&mut stack, html, visit.depth + 1, child_weight);
            }
        }
    }

    Ok((max_depth, work))
}
