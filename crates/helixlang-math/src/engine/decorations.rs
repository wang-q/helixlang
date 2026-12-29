use super::*;

pub(super) fn layout_enclose(
    label: &str,
    body: &ParseNode,
    options: &LayoutOptions,
) -> LayoutBox {
    if label == "\\slashed" {
        return layout_slashed(body, options, None);
    }

    if label == "\\centernot" {
        return layout_centernot(body, options, None);
    }

    // \phase: angle mark (diagonal line) below the body with underline
    if label == "\\phase" {
        return layout_phase(body, options);
    }

    // \angl: actuarial angle — arc/roof above the body (KaTeX actuarialangle-style)
    if label == "\\angl" {
        return layout_angl(body, options);
    }

    layout_cancel(label, body, options)
}

/// Centered relation negation, following centernot.sty v1.4.
/// The zero-advance \not glyph is designed to overlay `=`. Shift it by
/// half the difference between the argument and equals-sign widths, keeping
/// its baseline and the argument's advance unchanged (including narrow bodies).
pub(super) fn layout_centernot(
    body: &ParseNode,
    options: &LayoutOptions,
    body_font: Option<FontId>,
) -> LayoutBox {
    let inner = match body_font {
        Some(font_id) => layout_with_font(body, font_id, options),
        None => layout_node(body, options),
    };
    let overlay = layout_symbol("\\@not", Mode::Math, options);
    let equals = layout_symbol("=", Mode::Math, options);
    let overlay_x = (inner.width - equals.width) / 2.0;
    let overlay_end = overlay_x + overlay.width;
    LayoutBox {
        width: inner.width,
        height: inner.height.max(overlay.height),
        depth: inner.depth.max(overlay.depth),
        content: BoxContent::HBox(vec![
            LayoutBox::new_kern(overlay_x),
            overlay,
            LayoutBox::new_kern(-overlay_end),
            inner,
        ]),
        color: options.color,
    }
}

/// Feynman slash notation, following carlisle/slashed.sty v0.01.
/// Both glyph boxes are centered in the larger width; their vertical centers
/// coincide. The package's built-in optical corrections are argument-specific.
pub(super) fn layout_slashed(
    body: &ParseNode,
    options: &LayoutOptions,
    body_font: Option<FontId>,
) -> LayoutBox {
    let token = match body {
        ParseNode::OrdGroup { body, .. } if body.len() == 1 => &body[0],
        _ => body,
    };
    let (slash, dx, dy) = match token {
        ParseNode::MathOrd { text, .. } | ParseNode::TextOrd { text, .. } => {
            match text.as_str() {
                "D" => ("/", 0.08, 0.0),
                "A" => ("/", 0.1, 0.0),
                "k" => ("/", 0.0, -0.05),
                "\\partial" => ("/", 0.1, 0.0),
                "f" => ("\\@not", -0.6, 0.0),
                _ => ("/", 0.0, 0.0),
            }
        }
        _ => ("/", 0.0, 0.0),
    };
    let inner = match body_font {
        Some(font_id) => layout_with_font(body, font_id, options),
        None => layout_node(body, options),
    };
    // The slash keeps its math font even when a font command wraps the body.
    let overlay = layout_symbol(slash, Mode::Math, options);
    // LaTeX's \not has zero advance; keep the glyph box unchanged for rendering.
    let overlay_advance = if slash == "\\@not" {
        0.0
    } else {
        overlay.width
    };
    let width = inner.width.max(overlay_advance);
    // The implementation in slashed.sty uses slash height + depth for dy
    // (despite the older prose comment describing a width-relative shift).
    let shift = (inner.height - inner.depth - overlay.height + overlay.depth) / 2.0
        + dy * (overlay.height + overlay.depth);
    let height = inner.height.max(overlay.height + shift);
    let depth = inner.depth.max(overlay.depth - shift);
    let overlay_x = (width - overlay_advance) / 2.0 + dx * inner.width;
    let inner_x = (width - inner.width) / 2.0;
    let overlay_end = overlay_x + overlay.width;
    let raised = LayoutBox {
        width: overlay.width,
        height: overlay.height + shift,
        depth: overlay.depth - shift,
        content: BoxContent::RaiseBox {
            body: Box::new(overlay),
            shift,
        },
        color: options.color,
    };
    LayoutBox {
        width,
        height,
        depth,
        content: BoxContent::HBox(vec![
            LayoutBox::new_kern(overlay_x),
            raised,
            LayoutBox::new_kern(inner_x - overlay_end),
            inner,
        ]),
        color: options.color,
    }
}

/// Layout \raisebox{dy}{body} — shift content vertically.
pub(super) fn layout_raisebox(
    shift: f64,
    body: &ParseNode,
    options: &LayoutOptions,
) -> LayoutBox {
    use crate::layout_box::BoxContent;
    let inner = layout_node(body, options);
    // Positive shift moves content up → height increases, depth decreases
    let height = inner.height + shift;
    let depth = (inner.depth - shift).max(0.0);
    let width = inner.width;
    LayoutBox {
        width,
        height,
        depth,
        content: BoxContent::RaiseBox {
            body: Box::new(inner),
            shift,
        },
        color: options.color,
    }
}

/// Returns true if the parse node is a single character box (atom / mathord / textord),
/// mirroring KaTeX's `isCharacterBox` + `getBaseElem` logic.
fn is_single_char_body(node: &ParseNode) -> bool {
    use helixlang_math_syntax::parse_node::ParseNode as PN;
    match node {
        // Unwrap single-element ord-groups and styling nodes.
        PN::OrdGroup { body, .. } if body.len() == 1 => is_single_char_body(&body[0]),
        PN::Styling { body, .. } if body.len() == 1 => is_single_char_body(&body[0]),
        // Bare character nodes.
        PN::Atom { .. } | PN::MathOrd { .. } | PN::TextOrd { .. } => true,
        _ => false,
    }
}

/// Layout \cancel, \bcancel, \xcancel, \sout — body with strike-through line(s) overlay.
///
/// Matches KaTeX `enclose.ts` + `stretchy.ts` geometry:
///   • single char  → v_pad = 0.2em, h_pad = 0   (line corner-to-corner of w × (h+d+0.4) box)
///   • multi char   → v_pad = 0,     h_pad = 0.2em (cancel-pad: line extends 0.2em each side)
fn layout_cancel(label: &str, body: &ParseNode, options: &LayoutOptions) -> LayoutBox {
    use crate::layout_box::BoxContent;
    let inner = layout_node(body, options);
    let w = inner.width.max(0.01);
    let h = inner.height;
    let d = inner.depth;

    // \sout uses no padding — the line spans exactly the content width/height.
    // KaTeX cancel padding: single character gets vertical extension, multi-char gets horizontal.
    let single = is_single_char_body(body);
    let (v_pad, h_pad) = if label == "\\sout" {
        (0.0, 0.0)
    } else if single {
        (0.2, 0.0)
    } else {
        (0.0, 0.2)
    };

    // Path coordinates: y=0 at baseline, y<0 above (height), y>0 below (depth).
    // \cancel  = "/" diagonal: bottom-left → top-right
    // \bcancel = "\" diagonal: top-left → bottom-right
    let commands: Vec<PathCommand> = match label {
        "\\cancel" => vec![
            PathCommand::MoveTo {
                x: -h_pad,
                y: d + v_pad,
            }, // bottom-left
            PathCommand::LineTo {
                x: w + h_pad,
                y: -h - v_pad,
            }, // top-right
        ],
        "\\bcancel" => vec![
            PathCommand::MoveTo {
                x: -h_pad,
                y: -h - v_pad,
            }, // top-left
            PathCommand::LineTo {
                x: w + h_pad,
                y: d + v_pad,
            }, // bottom-right
        ],
        "\\xcancel" => vec![
            PathCommand::MoveTo {
                x: -h_pad,
                y: d + v_pad,
            },
            PathCommand::LineTo {
                x: w + h_pad,
                y: -h - v_pad,
            },
            PathCommand::MoveTo {
                x: -h_pad,
                y: -h - v_pad,
            },
            PathCommand::LineTo {
                x: w + h_pad,
                y: d + v_pad,
            },
        ],
        "\\sout" => {
            // Horizontal line at –0.5× x-height, extended to content edges.
            let mid_y = -0.5 * options.metrics().x_height;
            vec![
                PathCommand::MoveTo { x: 0.0, y: mid_y },
                PathCommand::LineTo { x: w, y: mid_y },
            ]
        }
        _ => vec![],
    };

    let line_w = w + 2.0 * h_pad;
    let line_h = h + v_pad;
    let line_d = d + v_pad;
    let line_box = LayoutBox {
        width: line_w,
        height: line_h,
        depth: line_d,
        content: BoxContent::SvgPath {
            commands,
            fill: false,
        },
        color: options.color,
    };

    // For multi-char the body is inset by h_pad from the line-box's left edge.
    let body_kern = -(line_w - h_pad);
    let body_shifted = make_hbox(vec![LayoutBox::new_kern(body_kern), inner]);
    LayoutBox {
        width: w,
        height: h,
        depth: d,
        content: BoxContent::HBox(vec![line_box, body_shifted]),
        color: options.color,
    }
}

/// Layout \phase{body} — angle notation: body with a diagonal angle mark + underline.
/// Matches KaTeX `enclose.ts` + `phasePath(y)` (steinmetz): dynamic viewBox height, `x = y/2` at the peak.
fn layout_phase(body: &ParseNode, options: &LayoutOptions) -> LayoutBox {
    use crate::layout_box::BoxContent;
    let metrics = options.metrics();
    let inner = layout_node(body, options);
    // KaTeX: lineWeight = 0.6pt, clearance = 0.35ex; angleHeight = inner.h + inner.d + both
    let line_weight = 0.6_f64 / metrics.pt_per_em;
    let clearance = 0.35_f64 * metrics.x_height;
    let angle_height = inner.height + inner.depth + line_weight + clearance;
    let left_pad = angle_height / 2.0 + line_weight;
    let width = inner.width + left_pad;

    // KaTeX: viewBoxHeight = floor(1000 * angleHeight * scale); base sizing uses scale → 1 here.
    let y_svg = (1000.0 * angle_height).floor().max(80.0);

    // Vertical: viewBox height y_svg → angle_height em (baseline mapping below).
    let sy = angle_height / y_svg;
    // Horizontal: KaTeX SVG uses preserveAspectRatio xMinYMin slice — scale follows viewBox height,
    // so x grows ~sy per SVG unit (not width/400000). That keeps the left angle visible; clip to `width`.
    let sx = sy;
    let right_x = (400_000.0_f64 * sx).min(width);

    // Baseline: peak at svg y=0 → -inner.height; bottom at y=y_svg → inner.depth + line_weight + clearance
    let bottom_y = inner.depth + line_weight + clearance;
    let vy = |y_sv: f64| -> f64 { bottom_y - (y_svg - y_sv) * sy };

    // phasePath(y): M400000 y H0 L y/2 0 l65 45 L145 y-80 H400000z
    let x_peak = y_svg / 2.0;
    let commands = vec![
        PathCommand::MoveTo {
            x: right_x,
            y: vy(y_svg),
        },
        PathCommand::LineTo {
            x: 0.0,
            y: vy(y_svg),
        },
        PathCommand::LineTo {
            x: x_peak * sx,
            y: vy(0.0),
        },
        PathCommand::LineTo {
            x: (x_peak + 65.0) * sx,
            y: vy(45.0),
        },
        PathCommand::LineTo {
            x: 145.0 * sx,
            y: vy(y_svg - 80.0),
        },
        PathCommand::LineTo {
            x: right_x,
            y: vy(y_svg - 80.0),
        },
        PathCommand::Close,
    ];

    let body_shifted = make_hbox(vec![LayoutBox::new_kern(left_pad), inner.clone()]);

    let path_height = inner.height;
    let path_depth = bottom_y;

    LayoutBox {
        width,
        height: path_height,
        depth: path_depth,
        content: BoxContent::HBox(vec![
            LayoutBox {
                width,
                height: path_height,
                depth: path_depth,
                content: BoxContent::SvgPath {
                    commands,
                    fill: true,
                },
                color: options.color,
            },
            LayoutBox::new_kern(-width),
            body_shifted,
        ]),
        color: options.color,
    }
}

/// Layout \angl{body} — actuarial angle: horizontal roof line above body + vertical bar on the right (KaTeX/fixture style).
/// Path and body share the same baseline; vertical bar runs from roof down through baseline to bottom of body.
fn layout_angl(body: &ParseNode, options: &LayoutOptions) -> LayoutBox {
    use crate::layout_box::BoxContent;
    let inner = layout_node(body, options);
    let w = inner.width.max(0.3);
    // Roof line a bit higher: body_height + clearance
    let clearance = 0.1_f64;
    let arc_h = inner.height + clearance;

    // Path: horizontal roof (0,-arc_h) to (w,-arc_h), then vertical (w,-arc_h) down to (w, depth) so bar extends below baseline
    let path_commands = vec![
        PathCommand::MoveTo { x: 0.0, y: -arc_h },
        PathCommand::LineTo { x: w, y: -arc_h },
        PathCommand::LineTo {
            x: w,
            y: inner.depth + 0.3_f64,
        },
    ];

    let height = arc_h;
    LayoutBox {
        width: w,
        height,
        depth: inner.depth,
        content: BoxContent::Angl {
            path_commands,
            body: Box::new(inner),
        },
        color: options.color,
    }
}

// ============================================================================
// Overline / Underline
// ============================================================================

#[derive(Debug, Clone, Copy)]
struct RuleGeometry {
    thickness: f64,
    line_center_offset: f64,
    total_extent: f64,
}

impl RuleGeometry {
    fn overline(options: &LayoutOptions) -> Self {
        let thickness = options.metrics().default_rule_thickness;
        Self {
            thickness,
            // KaTeX vlist: 3r clearance, then the r-thick rule.
            line_center_offset: 3.5 * thickness,
            // One additional rule unit is retained at the outer edge.
            total_extent: 5.0 * thickness,
        }
    }

    fn underline(options: &LayoutOptions) -> Self {
        let thickness = options.metrics().default_rule_thickness;
        Self {
            thickness,
            line_center_offset: 4.0 * thickness,
            total_extent: 4.5 * thickness,
        }
    }
}

pub(super) fn layout_overline(body: &ParseNode, options: &LayoutOptions) -> LayoutBox {
    let cramped = options.with_style(options.style.cramped());
    let body_box = layout_node(body, &cramped);
    let rule = RuleGeometry::overline(options);

    let height = body_box.height + rule.total_extent;
    LayoutBox {
        width: body_box.width,
        height,
        depth: body_box.depth,
        content: BoxContent::Overline {
            body: Box::new(body_box),
            rule_thickness: rule.thickness,
            offset: rule.line_center_offset,
        },
        color: options.color,
    }
}

pub(super) fn layout_underline(body: &ParseNode, options: &LayoutOptions) -> LayoutBox {
    let body_box = layout_node(body, options);
    let rule = RuleGeometry::underline(options);

    let depth = body_box.depth + rule.total_extent;
    LayoutBox {
        width: body_box.width,
        height: body_box.height,
        depth,
        content: BoxContent::Underline {
            body: Box::new(body_box),
            rule_thickness: rule.thickness,
            offset: rule.line_center_offset,
        },
        color: options.color,
    }
}
