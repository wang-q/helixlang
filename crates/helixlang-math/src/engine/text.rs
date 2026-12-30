use super::*;

fn glyph_run_box(
    children: Vec<LayoutBox>,
    color: Color,
    inter_glyph_kern: f64,
) -> LayoutBox {
    let inter_glyph_kern = if inter_glyph_kern > 0.0 {
        inter_glyph_kern
    } else {
        0.0
    };
    let gap_count = children.len().saturating_sub(1);
    let width = children.iter().map(|child| child.width).sum::<f64>()
        + gap_count as f64 * inter_glyph_kern;
    let height = children
        .iter()
        .map(|child| child.height)
        .fold(0.0_f64, f64::max);
    let depth = children
        .iter()
        .map(|child| child.depth)
        .fold(0.0_f64, f64::max);
    let mut x = 0.0;
    let glyph_count = children.len();
    let glyphs = children
        .into_iter()
        .enumerate()
        .map(|(index, child)| {
            let BoxContent::Glyph { font_id, char_code } = child.content else {
                unreachable!("glyph_run_box only accepts glyph boxes");
            };
            let glyph = RunGlyph {
                x,
                font_id,
                char_code,
            };
            x += child.width;
            if index + 1 < glyph_count {
                x += inter_glyph_kern;
            }
            glyph
        })
        .collect();

    LayoutBox {
        width,
        height,
        depth,
        content: BoxContent::GlyphRun { glyphs },
        color,
    }
}

/// Coalesce adjacent glyphs into internal text runs while retaining structural
/// boxes (accents, inline math, spacing commands, fallback images) as run
/// boundaries.
fn make_text_runs(
    children: Vec<LayoutBox>,
    color: Color,
    inter_glyph_kern: f64,
) -> LayoutBox {
    let inter_glyph_kern = if inter_glyph_kern > 0.0 {
        inter_glyph_kern
    } else {
        0.0
    };
    let mut output = Vec::new();
    let mut pending_glyphs = Vec::new();
    let mut has_previous_child = false;

    let flush = |pending: &mut Vec<LayoutBox>, output: &mut Vec<LayoutBox>| {
        if !pending.is_empty() {
            output.push(glyph_run_box(
                std::mem::take(pending),
                color,
                inter_glyph_kern,
            ));
        }
    };

    for child in children {
        if matches!(child.content, BoxContent::Glyph { .. }) && child.color == color {
            if pending_glyphs.is_empty() && has_previous_child && inter_glyph_kern > 0.0
            {
                output.push(LayoutBox::new_kern(inter_glyph_kern));
            }
            pending_glyphs.push(child);
        } else {
            flush(&mut pending_glyphs, &mut output);
            if has_previous_child && inter_glyph_kern > 0.0 {
                output.push(LayoutBox::new_kern(inter_glyph_kern));
            }
            output.push(child);
        }
        has_previous_child = true;
    }
    flush(&mut pending_glyphs, &mut output);
    make_hbox(output)
}

/// Layout \pmb — poor man's bold via CSS-style text shadow.
/// Preserves the existing two-layer horizontal placement.
pub(super) fn layout_pmb(body: &[ParseNode], options: &LayoutOptions) -> LayoutBox {
    let base = layout_expression(body, options, true);
    let (w, h, d) = (base.width, base.height, base.depth);
    // Preserve the public owned tree and the existing layer positions. Only
    // layout the body once; the parser's expanded-work budget bounds cloning.
    let shadow = base.clone();
    let hbox = make_hbox(vec![
        LayoutBox::new_kern(0.02),
        shadow,
        LayoutBox::new_kern(-w),
        base,
    ]);
    LayoutBox {
        width: w,
        height: h,
        depth: d,
        content: hbox.content,
        color: options.color,
    }
}

pub(super) fn layout_font(
    font: &str,
    body: &ParseNode,
    options: &LayoutOptions,
) -> LayoutBox {
    let font_id = match font {
        "mathrm" | "\\mathrm" => Some(FontId::MainRegular),
        "mathbf" | "\\mathbf" => Some(FontId::MainBold),
        "mathit" | "\\mathit" => Some(FontId::MathItalic),
        "mathsf" | "\\mathsf" => Some(FontId::SansSerifRegular),
        "mathtt" | "\\mathtt" => Some(FontId::TypewriterRegular),
        "mathcal" | "\\mathcal" => Some(FontId::CaligraphicRegular),
        "mathfrak" | "\\mathfrak" | "frak" | "\\frak" => Some(FontId::FrakturRegular),
        "mathscr" | "\\mathscr" => Some(FontId::ScriptRegular),
        "mathbb" | "\\mathbb" => Some(FontId::AmsRegular),
        "boldsymbol" | "\\boldsymbol" | "bm" | "\\bm" => Some(FontId::MathBoldItalic),
        _ => None,
    };

    if let Some(fid) = font_id {
        layout_with_font(body, fid, options)
    } else {
        layout_node(body, options)
    }
}

pub(super) fn layout_with_font(
    node: &ParseNode,
    font_id: FontId,
    options: &LayoutOptions,
) -> LayoutBox {
    match node {
        ParseNode::OrdGroup { body, .. } => {
            let children = body
                .iter()
                .map(|node| layout_with_font(node, font_id, options))
                .collect();
            make_text_runs(children, options.color, options.inter_glyph_kern_em)
        }
        ParseNode::SupSub { base, sup, sub, .. } => {
            if let Some(base_node) = base.as_deref()
                && should_use_op_limits(base_node, options)
            {
                return layout_op_with_limits(
                    base_node,
                    sup.as_deref(),
                    sub.as_deref(),
                    options,
                );
            }
            layout_supsub(
                base.as_deref(),
                sup.as_deref(),
                sub.as_deref(),
                options,
                Some(font_id),
            )
        }
        ParseNode::Enclose { label, body, .. } if label == "\\slashed" => {
            layout_slashed(body, options, Some(font_id))
        }
        ParseNode::Enclose { label, body, .. } if label == "\\centernot" => {
            layout_centernot(body, options, Some(font_id))
        }
        ParseNode::MathOrd { text, mode, .. }
        | ParseNode::TextOrd { text, mode, .. }
        | ParseNode::Atom { text, mode, .. } => {
            if let Some(fitted) =
                layout_symbol_from_render_spec(text, *mode, options, Some(font_id))
            {
                return fitted;
            }
            let ch = resolve_symbol_char(text, *mode);
            let char_code = ch as u32;
            let metric_cp =
                crate::font::font_and_metric_for_mathematical_alphanumeric(char_code)
                    .map(|(_, m)| m)
                    .unwrap_or(char_code);
            if let Some(m) = get_char_metrics(font_id, metric_cp) {
                LayoutBox {
                    // Text mode: no italic correction (it's a typographic hint for math sub/sup).
                    width: math_glyph_advance_em(&m, *mode),
                    height: m.height,
                    depth: m.depth,
                    content: BoxContent::Glyph { font_id, char_code },
                    color: options.color,
                }
            } else {
                // Glyph not in requested font — fall back to default math rendering
                layout_node(node, options)
            }
        }
        _ => layout_node(node, options),
    }
}
