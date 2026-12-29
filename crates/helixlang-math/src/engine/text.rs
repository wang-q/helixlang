use super::*;

// ============================================================================
// Sizing / Text / Font
// ============================================================================

pub(super) fn layout_sizing(
    size: u8,
    body: &[ParseNode],
    options: &LayoutOptions,
) -> LayoutBox {
    // KaTeX sizing: size 1-11, maps to multipliers
    let multiplier = match size {
        1 => 0.5,
        2 => 0.6,
        3 => 0.7,
        4 => 0.8,
        5 => 0.9,
        6 => 1.0,
        7 => 1.2,
        8 => 1.44,
        9 => 1.728,
        10 => 2.074,
        11 => 2.488,
        _ => 1.0,
    };

    // KaTeX `Options.havingSize`: inner is built in `this.style.text()` (≥ textstyle).
    // Keep the requested size as absolute layout state so nested sizing resets
    // replace, rather than compound with, the surrounding explicit size.
    let current_multiplier =
        options.size_multiplier() * options.explicit_size_multiplier;
    let inner_opts = options
        .with_style(options.style.text())
        .with_explicit_size_multiplier(multiplier);
    let inner = layout_expression(body, &inner_opts, true);
    let ratio = multiplier / current_multiplier;
    if (ratio - 1.0).abs() < 0.001 {
        inner
    } else {
        LayoutBox {
            width: inner.width * ratio,
            height: inner.height * ratio,
            depth: inner.depth * ratio,
            content: BoxContent::Scaled {
                body: Box::new(inner),
                child_scale: ratio,
            },
            color: options.color,
        }
    }
}

pub(super) fn layout_verb(body: &str, star: bool, options: &LayoutOptions) -> LayoutBox {
    let metrics = options.metrics();
    let mut children = Vec::new();
    for c in body.chars() {
        let ch = if star && c == ' ' {
            '\u{2423}' // OPEN BOX, visible space
        } else {
            c
        };
        let code = ch as u32;
        let (font_id, w, h, d) = match get_char_metrics(FontId::TypewriterRegular, code)
        {
            Some(m) => (FontId::TypewriterRegular, m.width, m.height, m.depth),
            None => match get_char_metrics(FontId::MainRegular, code) {
                Some(m) => (FontId::MainRegular, m.width, m.height, m.depth),
                None => (FontId::TypewriterRegular, 0.5, metrics.x_height, 0.0),
            },
        };
        children.push(LayoutBox {
            width: w,
            height: h,
            depth: d,
            content: BoxContent::Glyph {
                font_id,
                char_code: code,
            },
            color: options.color,
        });
    }
    let mut hbox = make_hbox(children);
    hbox.color = options.color;
    hbox
}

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

/// Lay out `\text{…}` / `HBox` contents as positioned glyph runs.
pub(super) fn layout_text(body: &[ParseNode], options: &LayoutOptions) -> LayoutBox {
    let mut children = Vec::new();
    for node in body {
        match node {
            ParseNode::TextOrd { text, mode, .. }
            | ParseNode::MathOrd { text, mode, .. } => {
                children.push(layout_symbol(text, *mode, options));
            }
            ParseNode::SpacingNode { text, .. } => {
                children.push(layout_spacing_command(text, options));
            }
            _ => {
                children.push(layout_node(node, options));
            }
        }
    }
    make_text_runs(children, options.color, 0.0)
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
    if matches!(font, "text" | "\\text") {
        return match body {
            ParseNode::OrdGroup { body, .. } => layout_text(body, options),
            _ => layout_node(body, options),
        };
    }

    let font_id = match font {
        "textnormal" | "\\textnormal" | "textmd" | "\\textmd" | "textup"
        | "\\textup" | "mathrm" | "\\mathrm" | "textrm" | "\\textrm" | "rm" | "\\rm" => {
            Some(FontId::MainRegular)
        }
        "mathbf" | "\\mathbf" | "textbf" | "\\textbf" | "bf" | "\\bf" => {
            Some(FontId::MainBold)
        }
        "mathit" | "\\mathit" | "it" | "\\it" => Some(FontId::MathItalic),
        "textit" | "\\textit" | "\\emph" => Some(FontId::MainItalic),
        "mathsf" | "\\mathsf" | "textsf" | "\\textsf" => Some(FontId::SansSerifRegular),
        "mathtt" | "\\mathtt" | "texttt" | "\\texttt" => Some(FontId::TypewriterRegular),
        "mathcal" | "\\mathcal" | "cal" | "\\cal" => Some(FontId::CaligraphicRegular),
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
