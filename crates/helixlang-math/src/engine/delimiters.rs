use super::*;

// ============================================================================
// Left/Right stretchy delimiters
// ============================================================================

/// Returns true if the node (or any descendant in the current `\left...\right`
/// scope) is a Middle node.  A nested LeftRight starts its own scope, so its
/// `\middle`s are handled by that nested layout pass.
fn node_contains_middle(node: &ParseNode, style: MathStyle) -> bool {
    let mut pending = vec![(node, style)];
    while let Some((current, current_style)) = pending.pop() {
        match current {
            ParseNode::Middle { .. } => return true,
            ParseNode::OrdGroup { body, .. } | ParseNode::MClass { body, .. } => {
                pending.extend(body.iter().map(|node| (node, current_style)));
            }
            ParseNode::SupSub { base, sup, sub, .. } => {
                if let Some(base) = base {
                    pending.push((base, current_style));
                }
                if let Some(sup) = sup {
                    pending.push((sup, current_style.superscript()));
                }
                if let Some(sub) = sub {
                    pending.push((sub, current_style.subscript()));
                }
            }
            ParseNode::GenFrac { numer, denom, .. } => {
                pending.push((numer, current_style.numerator()));
                pending.push((denom, current_style.denominator()));
            }
            ParseNode::Sqrt { body, index, .. } => {
                pending.push((body, current_style.cramped()));
                if let Some(index) = index {
                    pending.push((index, current_style.superscript().superscript()));
                }
            }
            ParseNode::Accent { base, .. } | ParseNode::AccentUnder { base, .. } => {
                pending.push((base, current_style));
            }
            ParseNode::Op {
                body: Some(body), ..
            }
            | ParseNode::OperatorName { body, .. }
            | ParseNode::Phantom { body, .. }
            | ParseNode::Pmb { body, .. } => {
                pending.extend(body.iter().map(|node| (node, current_style)));
            }
            // A nested LeftRight starts a new \middle scope.
            ParseNode::LeftRight { .. } => {}
            ParseNode::Font { body, .. }
            | ParseNode::Overline { body, .. }
            | ParseNode::Underline { body, .. }
            | ParseNode::VPhantom { body, .. }
            | ParseNode::Smash { body, .. }
            | ParseNode::Enclose { body, .. }
            | ParseNode::Lap { body, .. }
            | ParseNode::RaiseBox { body, .. }
            | ParseNode::VCenter { body, .. }
            | ParseNode::HorizBrace { base: body, .. } => {
                pending.push((body, current_style));
            }
            ParseNode::Text { body, .. } | ParseNode::Sizing { body, .. } => {
                pending.extend(body.iter().map(|node| (node, current_style.text())));
            }
            ParseNode::Styling {
                style: node_style,
                body,
                ..
            } => {
                let new_style = style_str_to_math_style(node_style);
                pending.extend(body.iter().map(|node| (node, new_style)));
            }
            ParseNode::Array { body, .. } => {
                pending.extend(
                    body.iter()
                        .flat_map(|row| row.iter())
                        .map(|node| (node, current_style)),
                );
            }
            ParseNode::XArrow { body, below, .. } => {
                pending.push((body, current_style.superscript()));
                if let Some(below) = below {
                    pending.push((below, current_style.subscript()));
                }
            }
            ParseNode::MathChoice {
                display,
                text,
                script,
                scriptscript,
                ..
            } => {
                let branch = match current_style {
                    MathStyle::Display | MathStyle::DisplayCramped => display,
                    MathStyle::Text | MathStyle::TextCramped => text,
                    MathStyle::Script | MathStyle::ScriptCramped => script,
                    MathStyle::ScriptScript | MathStyle::ScriptScriptCramped => {
                        scriptscript
                    }
                };
                pending.extend(branch.iter().map(|node| (node, current_style)));
            }
            ParseNode::HtmlMathMl { html, .. } => {
                pending.extend(html.iter().map(|node| (node, current_style)));
            }
            _ => {}
        }
    }
    false
}

/// Returns true if any node in the slice contains a Middle node governed by the
/// current `\left...\right` pass.
fn body_contains_middle(nodes: &[ParseNode], style: MathStyle) -> bool {
    nodes.iter().any(|n| node_contains_middle(n, style))
}

/// KaTeX genfrac HTML Rule 15e: `\binom`, `\brace`, `\brack`, `\atop` use `delim1`/`delim2`
/// from font metrics, not the `\left`/`\right` height formula (`makeLeftRightDelim` vs genfrac).
pub(super) fn genfrac_delim_target_height(options: &LayoutOptions) -> f64 {
    let m = options.metrics();
    if options.style.is_display() {
        m.delim1
    } else if matches!(
        options.style,
        MathStyle::ScriptScript | MathStyle::ScriptScriptCramped
    ) {
        options.with_style(MathStyle::Script).metrics().delim2
    } else {
        m.delim2
    }
}

/// Required total height for `\left`/`\right` stretchy delimiters (TeX `\sigma_4` rule).
fn left_right_delim_total_height(inner: &LayoutBox, options: &LayoutOptions) -> f64 {
    let metrics = options.metrics();
    let inner_height = inner.height;
    let inner_depth = inner.depth;
    let axis = metrics.axis_height;
    let max_dist = (inner_height - axis).max(inner_depth + axis);
    let delim_factor = 901.0;
    let delim_extend = 5.0 / metrics.pt_per_em;
    let from_formula =
        (max_dist / 500.0 * delim_factor).max(2.0 * max_dist - delim_extend);
    // Ensure delimiter is at least as tall as inner content
    from_formula.max(inner_height + inner_depth)
}

pub(super) fn layout_left_right(
    body: &[ParseNode],
    left_delim: &str,
    right_delim: &str,
    options: &LayoutOptions,
) -> LayoutBox {
    let (inner, total_height) = if body_contains_middle(body, options.style) {
        let cache_key = options.delimiter_key(body, left_delim, right_delim);
        let total_height =
            options
                .cached_delimiter_height(&cache_key)
                .unwrap_or_else(|| {
                    // Measure without inherited middle height. Drop this temporary
                    // owned tree before building the second-pass result.
                    let opts_first = options.with_middle_height(None);
                    let inner_first = layout_expression(body, &opts_first, true);
                    let height = left_right_delim_total_height(&inner_first, options);
                    options.cache_delimiter_height(cache_key, height);
                    height
                });
        // Second pass: layout with total_height so \middle stretches to match \left and \right.
        let opts_second = options.with_middle_height(Some(total_height));
        let inner_second = layout_expression(body, &opts_second, true);
        (inner_second, total_height)
    } else {
        let inner = layout_expression(body, options, true);
        let total_height = left_right_delim_total_height(&inner, options);
        (inner, total_height)
    };

    let inner_height = inner.height;
    let inner_depth = inner.depth;

    let left_box = make_stretchy_delim(left_delim, total_height, options);
    let right_box = make_stretchy_delim(right_delim, total_height, options);

    let width = left_box.width + inner.width + right_box.width;
    let height = left_box.height.max(right_box.height).max(inner_height);
    let depth = left_box.depth.max(right_box.depth).max(inner_depth);

    LayoutBox {
        width,
        height,
        depth,
        content: BoxContent::LeftRight {
            left: Box::new(left_box),
            right: Box::new(right_box),
            inner: Box::new(inner),
        },
        color: options.color,
    }
}

const DELIM_FONT_SEQUENCE: [FontId; 5] = [
    FontId::MainRegular,
    FontId::Size1Regular,
    FontId::Size2Regular,
    FontId::Size3Regular,
    FontId::Size4Regular,
];

/// Normalize angle-bracket delimiter aliases to \langle / \rangle.
fn normalize_delim(delim: &str) -> &str {
    match delim {
        "<" | "\\lt" | "\u{27E8}" => "\\langle",
        ">" | "\\gt" | "\u{27E9}" => "\\rangle",
        _ => delim,
    }
}

/// Return true if delimiter should be rendered as a single vertical bar SVG path.
fn is_vert_delim(delim: &str) -> bool {
    matches!(delim, "|" | "\\vert" | "\\lvert" | "\\rvert")
}

/// Return true if delimiter should be rendered as a double vertical bar SVG path.
fn is_double_vert_delim(delim: &str) -> bool {
    matches!(delim, "\\|" | "\\Vert" | "\\lVert" | "\\rVert")
}

#[derive(Debug, Clone, Copy)]
struct VertDelimGeometry {
    width: f64,
    height: f64,
    depth: f64,
    view_box_height: i64,
    middle_height: i64,
}

#[derive(Debug, Clone, Copy)]
enum VertDelimKind {
    Stretchy,
    Sized,
}

/// Fixed em scale of the locked KaTeX reference wrapper (`.katex` is 1.21em).
///
/// The golden renderer uses a 40px base em while the browser SVG is rasterized
/// through that wrapper. Apply one suite-wide scale to sized paths instead of
/// the previous height-dependent per-command multipliers.
const KATEX_SIZED_DELIM_SCALE: f64 = 1.2;

/// KaTeX `delimiter.makeStackedDelim`: total span of one repeat piece (U+2223 / U+2225) in Size1-Regular.
fn vert_repeat_piece_height(is_double: bool) -> f64 {
    let code = if is_double { 8741_u32 } else { 8739 };
    get_char_metrics(FontId::Size1Regular, code)
        .map(|m| m.height + m.depth)
        .unwrap_or(0.5)
}

/// Match KaTeX `makeStackedDelim` for stack-always `|` / `\Vert` delimiters.
///
/// This object is the single source of truth for the SVG viewBox, TeX box
/// bounds, and axis split. Keeping those values together avoids scaling the
/// path independently from the box that contains it.
fn stacked_vert_geometry(
    requested_total: f64,
    is_double: bool,
    kind: VertDelimKind,
    options: &LayoutOptions,
) -> VertDelimGeometry {
    let piece = vert_repeat_piece_height(is_double);
    let minimum_total = 2.0 * piece;
    let repeat_count = ((requested_total - minimum_total) / piece).ceil().max(0.0);
    let logical_total = minimum_total + repeat_count * piece;
    let axis = options.metrics().axis_height;
    let logical_depth = logical_total / 2.0 - axis;
    let logical_height = logical_total - logical_depth;
    let scale = match kind {
        VertDelimKind::Stretchy => 1.0,
        VertDelimKind::Sized => KATEX_SIZED_DELIM_SCALE,
    };

    VertDelimGeometry {
        width: if is_double { 0.556 } else { 0.333 },
        height: logical_height * scale,
        depth: logical_depth * scale,
        view_box_height: (logical_total * 1000.0).round() as i64,
        middle_height: ((logical_total - minimum_total) * 1000.0).round() as i64,
    }
}

/// KaTeX `svgGeometry.tallDelim` paths for `"vert"` / `"doublevert"` (viewBox units per em width).
fn tall_vert_svg_path_data(mid_th: i64, is_double: bool) -> String {
    let neg = -mid_th;
    if !is_double {
        format!(
            "M145 15 v585 v{mid_th} v585 c2.667,10,9.667,15,21,15 c10,0,16.667,-5,20,-15 v-585 v{neg} v-585 c-2.667,-10,-9.667,-15,-21,-15 c-10,0,-16.667,5,-20,15z M188 15 H145 v585 v{mid_th} v585 h43z"
        )
    } else {
        format!(
            "M145 15 v585 v{mid_th} v585 c2.667,10,9.667,15,21,15 c10,0,16.667,-5,20,-15 v-585 v{neg} v-585 c-2.667,-10,-9.667,-15,-21,-15 c-10,0,-16.667,5,-20,15z M188 15 H145 v585 v{mid_th} v585 h43z M367 15 v585 v{mid_th} v585 c2.667,10,9.667,15,21,15 c10,0,16.667,-5,20,-15 v-585 v{neg} v-585 c-2.667,-10,-9.667,-15,-21,-15 c-10,0,-16.667,5,-20,15z M410 15 H367 v585 v{mid_th} v585 h43z"
        )
    }
}

fn scale_svg_path_to_em(cmds: &[PathCommand]) -> Vec<PathCommand> {
    let s = 0.001_f64;
    cmds.iter()
        .map(|c| match *c {
            PathCommand::MoveTo { x, y } => PathCommand::MoveTo { x: x * s, y: y * s },
            PathCommand::LineTo { x, y } => PathCommand::LineTo { x: x * s, y: y * s },
            PathCommand::CubicTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => PathCommand::CubicTo {
                x1: x1 * s,
                y1: y1 * s,
                x2: x2 * s,
                y2: y2 * s,
                x: x * s,
                y: y * s,
            },
            PathCommand::QuadTo { x1, y1, x, y } => PathCommand::QuadTo {
                x1: x1 * s,
                y1: y1 * s,
                x: x * s,
                y: y * s,
            },
            PathCommand::Close => PathCommand::Close,
        })
        .collect()
}

/// Map KaTeX top-origin SVG y (after ×0.001) to layout baseline coords (top −height, bottom +depth).
fn map_vert_path_y_to_baseline(
    cmds: Vec<PathCommand>,
    height: f64,
    depth: f64,
    view_box_height: i64,
) -> Vec<PathCommand> {
    let span_em = view_box_height as f64 / 1000.0;
    let total = height + depth;
    let scale_y = if span_em > 0.0 { total / span_em } else { 1.0 };
    cmds.into_iter()
        .map(|c| match c {
            PathCommand::MoveTo { x, y } => PathCommand::MoveTo {
                x,
                y: -height + y * scale_y,
            },
            PathCommand::LineTo { x, y } => PathCommand::LineTo {
                x,
                y: -height + y * scale_y,
            },
            PathCommand::CubicTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => PathCommand::CubicTo {
                x1,
                y1: -height + y1 * scale_y,
                x2,
                y2: -height + y2 * scale_y,
                x,
                y: -height + y * scale_y,
            },
            PathCommand::QuadTo { x1, y1, x, y } => PathCommand::QuadTo {
                x1,
                y1: -height + y1 * scale_y,
                x,
                y: -height + y * scale_y,
            },
            PathCommand::Close => PathCommand::Close,
        })
        .collect()
}

pub(super) fn make_shortmid_box(options: &LayoutOptions) -> LayoutBox {
    let total = 0.675_f64;
    let axis = options.metrics().axis_height;
    let depth = (total / 2.0 - axis).max(0.0);
    let height = total - depth;
    let raw = parse_svg_path_data(&tall_vert_svg_path_data(0, false));
    let scaled = scale_svg_path_to_em(&raw);
    let commands = map_vert_path_y_to_baseline(scaled, height, depth, 1170);
    LayoutBox {
        width: 0.22222,
        height,
        depth,
        content: BoxContent::SvgPath {
            commands,
            fill: true,
        },
        color: options.color,
    }
}

/// Natural Main-Regular U+2223/U+2225 delimiter.
///
/// KaTeX traverses the small-glyph sequence before choosing a stacked SVG.
/// Keeping the natural form as a glyph preserves its font hinting; only the
/// stacked form needs path geometry.
fn make_natural_vert_delim_box(is_double: bool, options: &LayoutOptions) -> LayoutBox {
    let char_code = if is_double { 8741 } else { 8739 };
    let metrics = get_char_metrics(FontId::MainRegular, char_code)
        .expect("KaTeX Main-Regular vertical delimiter metrics");

    LayoutBox {
        width: metrics.width,
        height: metrics.height,
        depth: metrics.depth,
        content: BoxContent::Glyph {
            font_id: FontId::MainRegular,
            char_code,
        },
        color: options.color,
    }
}

pub(super) fn make_textunderscore_box(options: &LayoutOptions) -> LayoutBox {
    LayoutBox {
        width: 0.65,
        height: 0.0,
        depth: 0.31,
        content: BoxContent::Rule {
            thickness: 0.08,
            raise: -0.31,
        },
        color: options.color,
    }
}

pub(super) fn make_corresponds_symbol(options: &LayoutOptions) -> LayoutBox {
    let width = 1.16;
    let height = 0.55;
    let depth = 0.24;
    let rule_thickness = 0.055;
    let arc = LayoutBox {
        width,
        height: 0.36,
        depth: 0.0,
        content: BoxContent::SvgPath {
            commands: vec![
                PathCommand::MoveTo { x: 0.02, y: 0.0 },
                PathCommand::CubicTo {
                    x1: 0.18,
                    y1: -0.34,
                    x2: 0.64,
                    y2: -0.34,
                    x: 0.80,
                    y: 0.0,
                },
            ],
            fill: false,
        },
        color: options.color,
    };

    LayoutBox {
        width,
        height,
        depth,
        content: BoxContent::Composite {
            children: vec![PlacedBox {
                box_: arc,
                x: 0.0,
                baseline_y: 0.36,
            }],
            rules: vec![
                PlacedRule {
                    x: 0.28,
                    y: 0.48,
                    width: 0.86,
                    thickness: rule_thickness,
                    dashed: false,
                },
                PlacedRule {
                    x: 0.28,
                    y: 0.68,
                    width: 0.86,
                    thickness: rule_thickness,
                    dashed: false,
                },
            ],
        },
        color: options.color,
    }
}

pub(super) fn make_measured_by_symbol(options: &LayoutOptions) -> LayoutBox {
    let width = 0.98;
    let height = 0.56;
    let depth = 0.30;
    let rule_thickness = 0.055;
    let m_metrics = get_char_metrics(FontId::MainRegular, 'm' as u32);
    let (m_width, m_height, m_depth) = m_metrics
        .map(|m| (m.width, m.height, m.depth))
        .unwrap_or((0.78, 0.43, 0.0));
    let m_scale = 0.61;
    let m_glyph = LayoutBox {
        width: m_width,
        height: m_height,
        depth: m_depth,
        content: BoxContent::Glyph {
            font_id: FontId::MainRegular,
            char_code: 'm' as u32,
        },
        color: options.color,
    };
    let m_box = LayoutBox {
        width: m_width * m_scale,
        height: m_height * m_scale,
        depth: m_depth * m_scale,
        content: BoxContent::Scaled {
            body: Box::new(m_glyph),
            child_scale: m_scale,
        },
        color: options.color,
    };

    LayoutBox {
        width,
        height,
        depth,
        content: BoxContent::Composite {
            children: vec![PlacedBox {
                box_: m_box,
                x: (width - m_width * m_scale) / 2.0,
                baseline_y: 0.02 + m_height * m_scale,
            }],
            rules: vec![
                PlacedRule {
                    x: 0.06,
                    y: 0.55,
                    width: 0.86,
                    thickness: rule_thickness,
                    dashed: false,
                },
                PlacedRule {
                    x: 0.06,
                    y: 0.78,
                    width: 0.86,
                    thickness: rule_thickness,
                    dashed: false,
                },
            ],
        },
        color: options.color,
    }
}

/// Build a vertical-bar delimiter LayoutBox using the same SVG as KaTeX `tallDelim` (`vert` / `doublevert`).
/// `total_height` is the requested full span in em (`sizeToMaxHeight` for `\big`/`\Big`/…).
fn make_vert_delim_box(
    total_height: f64,
    is_double: bool,
    kind: VertDelimKind,
    options: &LayoutOptions,
) -> LayoutBox {
    let geometry = stacked_vert_geometry(total_height, is_double, kind, options);
    let d = tall_vert_svg_path_data(geometry.middle_height, is_double);
    let raw = parse_svg_path_data(&d);
    let scaled = scale_svg_path_to_em(&raw);
    let commands = map_vert_path_y_to_baseline(
        scaled,
        geometry.height,
        geometry.depth,
        geometry.view_box_height,
    );

    LayoutBox {
        width: geometry.width,
        height: geometry.height,
        depth: geometry.depth,
        content: BoxContent::SvgPath {
            commands,
            fill: true,
        },
        color: options.color,
    }
}

/// Select a delimiter glyph large enough for the given total height.
pub(super) fn make_stretchy_delim(
    delim: &str,
    total_height: f64,
    options: &LayoutOptions,
) -> LayoutBox {
    if delim == "." || delim.is_empty() {
        return LayoutBox::new_kern(0.0);
    }

    // stackAlwaysDelimiters: use SVG path only when the required height exceeds
    // the natural font-glyph height (1.0em for single vert, same for double).
    // Natural bars keep font hinting; stacked bars use the unified path/box
    // geometry above.
    const VERT_NATURAL_HEIGHT: f64 = 1.0; // MainRegular |: 0.75+0.25
    if is_vert_delim(delim) {
        return if total_height > VERT_NATURAL_HEIGHT {
            make_vert_delim_box(total_height, false, VertDelimKind::Stretchy, options)
        } else {
            make_natural_vert_delim_box(false, options)
        };
    }
    if is_double_vert_delim(delim) {
        return if total_height > VERT_NATURAL_HEIGHT {
            make_vert_delim_box(total_height, true, VertDelimKind::Stretchy, options)
        } else {
            make_natural_vert_delim_box(true, options)
        };
    }

    // Normalize < > to \langle \rangle for proper angle bracket glyphs
    let delim = normalize_delim(delim);

    let ch = resolve_symbol_char(delim, Mode::Math);
    let char_code = ch as u32;

    let mut best_font = FontId::MainRegular;
    let mut best_w = 0.4;
    let mut best_h = 0.7;
    let mut best_d = 0.2;

    for &font_id in &DELIM_FONT_SEQUENCE {
        if let Some(m) = get_char_metrics(font_id, char_code) {
            best_font = font_id;
            best_w = m.width;
            best_h = m.height;
            best_d = m.depth;
            if best_h + best_d >= total_height {
                break;
            }
        }
    }

    let best_total = best_h + best_d;
    if let Some(stacked) =
        make_stacked_delim_if_needed(delim, total_height, best_total, options)
    {
        return stacked;
    }

    LayoutBox {
        width: best_w,
        height: best_h,
        depth: best_d,
        content: BoxContent::Glyph {
            font_id: best_font,
            char_code,
        },
        color: options.color,
    }
}

/// Fixed total heights for \big/\Big/\bigg/\Bigg (sizeToMaxHeight from KaTeX).
const SIZE_TO_MAX_HEIGHT: [f64; 5] = [0.0, 1.2, 1.8, 2.4, 3.0];

/// Layout \big, \Big, \bigg, \Bigg delimiters.
pub(super) fn layout_delim_sizing(
    size: u8,
    delim: &str,
    options: &LayoutOptions,
) -> LayoutBox {
    if delim == "." || delim.is_empty() {
        return LayoutBox::new_kern(0.0);
    }

    // stackAlwaysDelimiters: render as SVG path at the fixed size height
    if is_vert_delim(delim) {
        let total = SIZE_TO_MAX_HEIGHT[size.min(4) as usize];
        return make_vert_delim_box(total, false, VertDelimKind::Sized, options);
    }
    if is_double_vert_delim(delim) {
        let total = SIZE_TO_MAX_HEIGHT[size.min(4) as usize];
        return make_vert_delim_box(total, true, VertDelimKind::Sized, options);
    }

    // Normalize angle brackets to proper math angle bracket glyphs
    let delim = normalize_delim(delim);

    let ch = resolve_symbol_char(delim, Mode::Math);
    let char_code = ch as u32;

    let font_id = match size {
        1 => FontId::Size1Regular,
        2 => FontId::Size2Regular,
        3 => FontId::Size3Regular,
        4 => FontId::Size4Regular,
        _ => FontId::Size1Regular,
    };

    let metrics = get_char_metrics(font_id, char_code);
    let (width, height, depth, actual_font) = match metrics {
        Some(m) => (m.width, m.height, m.depth, font_id),
        None => {
            let m = get_char_metrics(FontId::MainRegular, char_code);
            match m {
                Some(m) => (m.width, m.height, m.depth, FontId::MainRegular),
                None => (0.4, 0.7, 0.2, FontId::MainRegular),
            }
        }
    };

    LayoutBox {
        width,
        height,
        depth,
        content: BoxContent::Glyph {
            font_id: actual_font,
            char_code,
        },
        color: options.color,
    }
}
