use super::*;
use crate::layout_box::VerticalRule;
use crate::node::{AlignSpec, AlignType};
use helixlang_ir::layout::LineExtents;

/// A shared column starts after its left padding. Rules sit in the gaps.
struct Column {
    left: f64,
    width: f64,
    /// Fraction of the spare width before a cell.
    align: f64,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn layout_array(
    body: &[Vec<Node>],
    cols: Option<&[AlignSpec]>,
    arraystretch: f64,
    add_jot: bool,
    row_gaps: &[Option<Measurement>],
    hlines: &[Vec<bool>],
    col_sep_type: Option<&str>,
    hskip: bool,
    options: &LayoutOptions,
) -> LayoutBox {
    if body.is_empty() && !hskip {
        return LayoutBox::new_empty();
    }
    let metrics = options.metrics();
    // Explicit arrays keep text-sized struts and padding inside scripts.
    let scale = if hskip {
        1.0 / options.size_multiplier()
    } else {
        1.0
    };
    let pt = scale / metrics.pt_per_em;
    let strut = arraystretch * 12.0 * pt;
    let default_gap = match col_sep_type {
        Some("small") => {
            mu_to_em(5.0, metrics.quad) * MathStyle::Script.size_multiplier()
                / options.size_multiplier()
        }
        Some("align") | Some("alignat") => 0.0,
        _ => 5.0 * pt,
    };
    let rule_thickness = 0.4 * pt;
    let rule_step = metrics.double_rule_sep * scale;
    let num_cols = body.iter().map(Vec::len).max().unwrap_or(0);
    let mut widths = vec![0.0_f64; num_cols];
    let mut rows = Vec::with_capacity(body.len());

    for row in body {
        let mut line = LineExtents {
            up: 0.7 * strut,
            down: 0.3 * strut,
        };
        let mut boxes = Vec::with_capacity(row.len());
        for (cell, width) in row.iter().zip(&mut widths) {
            let nodes = match cell {
                Node::OrdGroup { body } => body.as_slice(),
                other => std::slice::from_ref(other),
            };
            let b = layout_expression(nodes, options, true);
            *width = width.max(b.width);
            line.include(b.height, b.depth);
            boxes.push(b);
        }
        rows.push((boxes, line));
    }

    let mut columns = Vec::with_capacity(num_cols);
    let mut separators = Vec::new();
    let mut specs = cols
        .filter(|_| num_cols > 0)
        .unwrap_or_default()
        .iter()
        .peekable();
    let mut x = 0.;
    for boundary in 0..=num_cols {
        let mut first = true;
        while let Some(spec) =
            specs.next_if(|s| matches!(s.align_type, AlignType::Separator))
        {
            if !first {
                x += rule_step;
            }
            separators.push((boundary, x, spec.align.as_deref() == Some(":")));
            first = false;
        }
        let Some(&width) = widths.get(boundary) else {
            break;
        };
        let spec = specs.next();
        if hskip || boundary > 0 {
            x += spec.and_then(|s| s.pregap).unwrap_or(default_gap);
        }
        let align = match spec.and_then(|s| s.align.as_deref()) {
            Some("l") => 0.,
            Some("r") => 1.,
            _ => 0.5,
        };
        columns.push(Column {
            left: x,
            width,
            align,
        });
        x += width;
        if hskip || boundary + 1 < num_cols {
            x += spec.and_then(|s| s.postgap).unwrap_or(default_gap);
        }
    }

    let mut cells = Vec::new();
    let mut horizontal = Vec::new();
    let mut vertical = Vec::new();
    let mut y = 0.;
    // Each horizontal rule group takes one stroke plus the center distances.
    let add_rules = |r: usize, y: &mut f64, rules: &mut Vec<(f64, bool)>| {
        if let Some(lines) = hlines.get(r).filter(|lines| !lines.is_empty()) {
            for (i, &dashed) in lines.iter().enumerate() {
                rules.push((*y + rule_thickness / 2.0 + i as f64 * rule_step, dashed));
            }
            *y += rule_thickness + (lines.len() - 1) as f64 * rule_step;
        }
    };
    add_rules(0, &mut y, &mut horizontal);
    for (r, (row, line)) in rows.into_iter().enumerate() {
        let gap = row_gaps
            .get(r)
            .and_then(Option::as_ref)
            .map_or(0., |m| measurement_to_em(m, options) * scale);
        let mut depth = line.down.max(0.3 * strut + gap);
        if add_jot && r + 1 < body.len() {
            depth += 3.0 * pt;
        }
        // A short row ends at its last explicit cell, including an empty one.
        for &(boundary, x, dashed) in &separators {
            if boundary > row.len() {
                break;
            }
            vertical.push(VerticalRule {
                x,
                y,
                height: line.up + depth,
                dashed,
            });
        }
        let baseline_y = y + line.up;
        for (cell, column) in row.into_iter().zip(&columns) {
            let slack = column.width - cell.width;
            cells.push(PlacedBox {
                box_: cell,
                x: column.left + slack * column.align,
                baseline_y,
            });
        }
        y += line.up + depth + gap.min(0.);
        add_rules(r + 1, &mut y, &mut horizontal);
    }
    let height = y / 2.0 + metrics.axis_height;
    LayoutBox {
        width: x,
        height,
        depth: y - height,
        content: BoxContent::Array {
            cells,
            horizontal,
            vertical,
            rule_thickness,
        },
        color: options.color,
    }
}
