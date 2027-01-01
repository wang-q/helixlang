use super::*;
use crate::node::{AlignSpec, AlignType};
use helixdraw_ir::layout::LineExtents;
use helixdraw_ir::{
    Anchor,
    layout::table::{Column, Table},
};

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

    let specs = cols
        .unwrap_or_default()
        .iter()
        .map(|spec| match spec.align_type {
            AlignType::Separator => Column::Rule {
                dashed: spec.align.as_deref() == Some(":"),
            },
            AlignType::Align => Column::Cell {
                anchor: match spec.align.as_deref() {
                    Some("l") => Anchor::West,
                    Some("r") => Anchor::East,
                    _ => Anchor::Center,
                },
                before: spec.pregap,
                after: spec.postgap,
            },
        });
    let mut table = Table::new(&widths, specs, default_gap, hskip, rule_step);
    let mut cells = Vec::new();
    if let Some(lines) = hlines.first() {
        table.rules(lines.iter().copied(), rule_thickness);
    }
    for (r, (row, line)) in rows.into_iter().enumerate() {
        let gap = row_gaps
            .get(r)
            .and_then(Option::as_ref)
            .map_or(0., |m| measurement_to_em(m, options) * scale);
        let extra = if add_jot && r + 1 < body.len() {
            3.0 * pt
        } else {
            0.
        };
        let baseline_y = table.row(row.len(), line, 0.3 * strut, gap, extra);
        for (i, cell) in row.into_iter().enumerate() {
            cells.push(PlacedBox {
                x: table.cell_x(i, cell.width),
                box_: cell,
                baseline_y,
            });
        }
        if let Some(lines) = hlines.get(r + 1) {
            table.rules(lines.iter().copied(), rule_thickness);
        }
    }
    let height = table.height / 2.0 + metrics.axis_height;
    LayoutBox {
        width: table.width,
        height,
        depth: table.height - height,
        content: BoxContent::Array {
            cells,
            horizontal: table.horizontal,
            vertical: table.vertical,
            rule_thickness,
        },
        color: options.color,
    }
}
