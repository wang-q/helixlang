use super::*;

// ============================================================================
// Array / Matrix layout
// ============================================================================

/// Shared row/column measurement for table-like layouts.
///
/// Each column owns one maximum width and each row owns one ascent/depth pair.
#[derive(Debug, Clone)]
struct GridMetrics {
    col_widths: Vec<f64>,
    row_heights: Vec<f64>,
    row_depths: Vec<f64>,
}

#[derive(Debug, Clone, Copy)]
struct GridDimensions {
    width: f64,
    total_height: f64,
    offset: f64,
}

impl GridMetrics {
    fn measure(
        cells: &[Vec<LayoutBox>],
        num_cols: usize,
        min_row_height: f64,
        min_row_depth: f64,
    ) -> Self {
        let mut col_widths = vec![0.0_f64; num_cols];
        let mut row_heights = Vec::with_capacity(cells.len());
        let mut row_depths = Vec::with_capacity(cells.len());

        for row in cells {
            let mut row_height = min_row_height;
            let mut row_depth = min_row_depth;
            for (column, cell) in row.iter().take(num_cols).enumerate() {
                col_widths[column] = col_widths[column].max(cell.width);
                row_height = row_height.max(cell.height);
                row_depth = row_depth.max(cell.depth);
            }
            row_heights.push(row_height);
            row_depths.push(row_depth);
        }

        Self {
            col_widths,
            row_heights,
            row_depths,
        }
    }

    fn dimensions(
        &self,
        col_gaps: &[f64],
        axis_height: f64,
        content_x_offset: f64,
        content_x_end_offset: f64,
    ) -> GridDimensions {
        debug_assert_eq!(col_gaps.len(), self.col_widths.len().saturating_sub(1));
        debug_assert_eq!(self.row_heights.len(), self.row_depths.len());

        let width = self.col_widths.iter().sum::<f64>()
            + col_gaps.iter().sum::<f64>()
            + content_x_offset
            + content_x_end_offset;
        let total_height = self
            .row_heights
            .iter()
            .zip(&self.row_depths)
            .map(|(height, depth)| height + depth)
            .sum::<f64>();

        GridDimensions {
            width,
            total_height,
            offset: total_height / 2.0 + axis_height,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn layout_array(
    body: &[Vec<ParseNode>],
    cols: Option<&[helixlang_math_syntax::parse_node::AlignSpec]>,
    arraystretch: f64,
    add_jot: bool,
    row_gaps: &[Option<helixlang_math_syntax::parse_node::Measurement>],
    hlines: &[Vec<bool>],
    col_sep_type: Option<&str>,
    hskip: bool,
    options: &LayoutOptions,
) -> LayoutBox {
    let metrics = options.metrics();
    let pt = 1.0 / metrics.pt_per_em;
    let baselineskip = 12.0 * pt;
    let jot = 3.0 * pt;
    let arrayskip = arraystretch * baselineskip;
    let arstrut_h = 0.7 * arrayskip;
    let arstrut_d = 0.3 * arrayskip;
    let default_side_gap = match col_sep_type {
        Some("small") => {
            // smallmatrix: thickspace × (script_multiplier / current_multiplier)
            // KaTeX: arraycolsep = 0.2778em × (scriptMultiplier / sizeMultiplier)
            mu_to_em(5.0, metrics.quad) * MathStyle::Script.size_multiplier()
                / options.size_multiplier()
        }
        Some("align") | Some("alignat") => 0.0,
        _ => 5.0 * pt, // arraycolsep
    };
    let cell_options = options.clone();

    let num_rows = body.len();
    if num_rows == 0 {
        return LayoutBox::new_empty();
    }

    let num_cols = body.iter().map(|r| r.len()).max().unwrap_or(0);

    // Extract per-column alignment and column separators from cols spec.
    use helixlang_math_syntax::parse_node::AlignType;
    let align_specs: Vec<&helixlang_math_syntax::parse_node::AlignSpec> = cols
        .map(|cs| {
            cs.iter()
                .filter(|s| matches!(s.align_type, AlignType::Align))
                .collect()
        })
        .unwrap_or_default();
    let col_aligns: Vec<u8> = {
        (0..num_cols)
            .map(|c| {
                align_specs
                    .get(c)
                    .and_then(|s| s.align.as_deref())
                    .and_then(|a| a.bytes().next())
                    .unwrap_or(b'c')
            })
            .collect()
    };
    let side_gaps: Vec<(f64, f64)> = (0..num_cols)
        .map(|c| {
            let spec = align_specs.get(c);
            (
                spec.and_then(|s| s.pregap).unwrap_or(default_side_gap),
                spec.and_then(|s| s.postgap).unwrap_or(default_side_gap),
            )
        })
        .collect();
    let col_gaps: Vec<f64> = (0..num_cols.saturating_sub(1))
        .map(|c| side_gaps[c].1 + side_gaps[c + 1].0)
        .collect();

    // Detect vertical separator positions in the column spec.
    // col_separators[i]: None = no rule, Some(false) = solid '|', Some(true) = dashed ':'.
    let col_separators: Vec<Option<bool>> = {
        let mut seps = vec![None; num_cols + 1];
        let mut align_count = 0usize;
        if let Some(cs) = cols {
            for spec in cs {
                match spec.align_type {
                    AlignType::Align => align_count += 1,
                    AlignType::Separator
                        if spec.align.as_deref() == Some("|")
                            && align_count <= num_cols =>
                    {
                        seps[align_count] = Some(false);
                    }
                    AlignType::Separator
                        if spec.align.as_deref() == Some(":")
                            && align_count <= num_cols =>
                    {
                        seps[align_count] = Some(true);
                    }
                    _ => {}
                }
            }
        }
        seps
    };

    let rule_thickness = 0.4 * pt;
    let double_rule_sep = metrics.double_rule_sep;

    // Layout all cells
    let mut cell_boxes: Vec<Vec<LayoutBox>> = Vec::with_capacity(num_rows);
    for row in body {
        let mut row_boxes = Vec::with_capacity(num_cols);

        for cell in row {
            let cell_nodes = match cell {
                ParseNode::OrdGroup { body, .. } => body.as_slice(),
                other => std::slice::from_ref(other),
            };
            let cell_box = layout_expression(cell_nodes, &cell_options, true);
            row_boxes.push(cell_box);
        }

        // The parser charges these padded cells before layout is entered.
        row_boxes.resize_with(num_cols, LayoutBox::new_empty);

        cell_boxes.push(row_boxes);
    }

    let GridMetrics {
        col_widths,
        mut row_heights,
        mut row_depths,
    } = GridMetrics::measure(&cell_boxes, num_cols, arstrut_h, arstrut_d);

    // KaTeX adds \jot between rows, never below the final row.
    if add_jot {
        for row_depth in row_depths.iter_mut().take(num_rows.saturating_sub(1)) {
            *row_depth += jot;
        }
    }

    // Apply row gaps
    for (r, gap) in row_gaps.iter().enumerate() {
        if r < row_depths.len()
            && let Some(m) = gap
        {
            let gap_em = measurement_to_em(m, options);
            if gap_em > 0.0 {
                row_depths[r] = row_depths[r].max(gap_em + arstrut_d);
            }
        }
    }

    // Ensure hlines_before_row has num_rows + 1 entries.
    let mut hlines_before_row: Vec<Vec<bool>> = hlines.to_vec();
    while hlines_before_row.len() < num_rows + 1 {
        hlines_before_row.push(vec![]);
    }

    // For n > 1 consecutive hlines before row r, add extra vertical space so the
    // lines don't overlap with content.  Each extra line needs (rule_thickness +
    // double_rule_sep) of room.
    //   - r == 0: extra hlines appear above the first row → add to row_heights[0].
    //   - r >= 1: extra hlines appear in the gap above row r → add to row_depths[r-1].
    for r in 0..=num_rows {
        let n = hlines_before_row[r].len();
        if n > 1 {
            let extra = (n - 1) as f64 * (rule_thickness + double_rule_sep);
            if r == 0 {
                if num_rows > 0 {
                    row_heights[0] += extra;
                }
            } else {
                row_depths[r - 1] += extra;
            }
        }
    }

    // Extra x padding before col 0 and after last col (hskip_before_and_after).
    let content_x_offset = if hskip {
        side_gaps.first().map(|g| g.0).unwrap_or(0.0)
    } else {
        0.0
    };
    let content_x_end_offset = if hskip {
        side_gaps.last().map(|g| g.1).unwrap_or(0.0)
    } else {
        0.0
    };

    // Width of the cell grid including horizontal padding (no tag column).
    let grid_dimensions = GridMetrics {
        col_widths: col_widths.clone(),
        row_heights: row_heights.clone(),
        row_depths: row_depths.clone(),
    }
    .dimensions(
        &col_gaps,
        metrics.axis_height,
        content_x_offset,
        content_x_end_offset,
    );
    let array_inner_width = grid_dimensions.width;

    let height = grid_dimensions.offset;
    let depth = grid_dimensions.total_height - grid_dimensions.offset;

    LayoutBox {
        width: array_inner_width,
        height,
        depth,
        content: BoxContent::Array {
            cells: cell_boxes,
            col_widths: col_widths.clone(),
            col_aligns,
            row_heights: row_heights.clone(),
            row_depths: row_depths.clone(),
            col_gaps: col_gaps.into_boxed_slice(),
            offset: grid_dimensions.offset,
            content_x_offset,
            content_x_end_offset,
            col_separators,
            hlines_before_row,
            rule_thickness,
            double_rule_sep,
            array_inner_width,
        },
        color: options.color,
    }
}
