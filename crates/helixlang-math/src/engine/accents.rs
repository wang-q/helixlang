use super::*;

// ============================================================================
// Accent layout
// ============================================================================

/// `\vec` KaTeX SVG: nudge slightly right to match KaTeX reference.
const VEC_SKEW_EXTRA_RIGHT_EM: f64 = 0.018;

/// Extract the italic correction only when this box itself is a glyph.
///
/// This distinction mirrors KaTeX's `base instanceof SymbolNode` check.  Recursing through an
/// `HBox` would incorrectly treat text/group spans as symbols and pull their subscripts left.
pub(super) fn direct_glyph_italic(lb: &LayoutBox) -> Option<f64> {
    match &lb.content {
        BoxContent::Glyph { font_id, char_code } => {
            get_char_metrics(*font_id, *char_code).map(|m| m.italic)
        }
        _ => None,
    }
}

/// Find the first glyph inside a box.
///
/// KaTeX special-cases `\oiint` and `\oiiint`: their overlay makes the base a span rather than a
/// `SymbolNode`, but the underlying integral glyph's italic correction still applies.
pub(super) fn first_glyph_italic(lb: &LayoutBox) -> Option<f64> {
    match &lb.content {
        BoxContent::Glyph { .. } => direct_glyph_italic(lb),
        BoxContent::HBox(children) => children.iter().find_map(first_glyph_italic),
        _ => None,
    }
}

/// Extract the skew (italic correction) of the innermost/last glyph in a box.
/// Used by shifty accents (\hat, \tilde…) to horizontally centre the mark
/// over italic math letters (e.g. M in MathItalic has skew ≈ 0.083em).
/// KaTeX `groupLength` for wide SVG accents: `ordgroup.body.length`, else 1.
fn accent_ordgroup_len(base: &ParseNode) -> usize {
    match base {
        ParseNode::OrdGroup { body, .. } => body.len().max(1),
        _ => 1,
    }
}

fn glyph_skew(lb: &LayoutBox) -> f64 {
    let mut current = lb;
    loop {
        match &current.content {
            BoxContent::Glyph { font_id, char_code } => {
                return get_char_metrics(*font_id, *char_code)
                    .map(|m| m.skew)
                    .unwrap_or(0.0);
            }
            BoxContent::HBox(children) => match children.last() {
                Some(last) => current = last,
                None => return 0.0,
            },
            BoxContent::GlyphRun { glyphs } => {
                return glyphs
                    .last()
                    .and_then(|glyph| get_char_metrics(glyph.font_id, glyph.char_code))
                    .map(|metrics| metrics.skew)
                    .unwrap_or(0.0);
            }
            _ => return 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StretchyPlacement {
    Above,
    Below,
}

#[derive(Debug, Clone, Copy)]
struct StretchySpec {
    placement: StretchyPlacement,
    gap: f64,
}

impl StretchySpec {
    fn accent(label: &str, is_below: bool, options: &LayoutOptions) -> Self {
        Self {
            placement: if is_below {
                StretchyPlacement::Below
            } else {
                StretchyPlacement::Above
            },
            // KaTeX accentunder.ts assigns only \utilde a 0.12em kern.
            gap: if label == "\\utilde" {
                3.0 * options.metrics().default_rule_thickness
            } else {
                0.0
            },
        }
    }

    fn horizontal_brace(is_over: bool, options: &LayoutOptions) -> Self {
        Self {
            placement: if is_over {
                StretchyPlacement::Above
            } else {
                StretchyPlacement::Below
            },
            // KaTeX's 0.1em brace kern is 2.5 default rule units.
            gap: 2.5 * options.metrics().default_rule_thickness,
        }
    }
}

fn padded_to_width(body: LayoutBox, width: f64) -> LayoutBox {
    if width <= body.width + f64::EPSILON {
        return body;
    }
    let pad = (width - body.width) / 2.0;
    make_hbox(vec![
        LayoutBox::new_kern(pad),
        body,
        LayoutBox::new_kern(pad),
    ])
}

/// Dedicated geometry for AMSMath's triple/quadruple dot accents.
///
/// KaTeX exposes these commands through an `\overset` macro whose payload is a
/// run of text periods. Keeping that expansion in the AST makes the result
/// depend on text shaping, sizing resets, and operator-limit layout. Build the
/// actual dot disks here instead: their advance and clearance are stable math
/// geometry and no longer inherit text-run behavior.
fn layout_multidot_accent(
    body: LayoutBox,
    dot_count: usize,
    options: &LayoutOptions,
) -> LayoutBox {
    // The KaTeX macro wraps its dot payload in \normalsize. Math style and
    // explicit \tiny...\Huge sizing both scale this entire box later, so
    // compensate for both to keep only the mark at normal text size.
    let normal_size_scale =
        1.0 / (options.size_multiplier() * options.explicit_size_multiplier);
    let advance = get_char_metrics(FontId::MainRegular, '.' as u32)
        .map(|metrics| metrics.width)
        .unwrap_or(0.27778)
        * normal_size_scale;
    let radius = 0.07_f64 * normal_size_scale;
    let mark_width = advance * dot_count as f64;
    let mark_height = radius * 2.0;
    let bezier = 0.552_284_749_8_f64;
    let mut commands = Vec::with_capacity(dot_count * 6);

    for index in 0..dot_count {
        let cx = advance * (index as f64 + 0.5);
        let cy = -radius;
        commands.extend([
            PathCommand::MoveTo {
                x: cx + radius,
                y: cy,
            },
            PathCommand::CubicTo {
                x1: cx + radius,
                y1: cy - bezier * radius,
                x2: cx + bezier * radius,
                y2: cy - radius,
                x: cx,
                y: cy - radius,
            },
            PathCommand::CubicTo {
                x1: cx - bezier * radius,
                y1: cy - radius,
                x2: cx - radius,
                y2: cy - bezier * radius,
                x: cx - radius,
                y: cy,
            },
            PathCommand::CubicTo {
                x1: cx - radius,
                y1: cy + bezier * radius,
                x2: cx - bezier * radius,
                y2: cy + radius,
                x: cx,
                y: cy + radius,
            },
            PathCommand::CubicTo {
                x1: cx + bezier * radius,
                y1: cy + radius,
                x2: cx + radius,
                y2: cy + bezier * radius,
                x: cx + radius,
                y: cy,
            },
            PathCommand::Close,
        ]);
    }

    let body = padded_to_width(body, mark_width);
    let mark = LayoutBox {
        width: mark_width,
        height: mark_height,
        depth: 0.0,
        content: BoxContent::SvgPath {
            commands,
            fill: true,
        },
        color: options.color,
    };
    let clearance = body.height + 3.0 * options.metrics().default_rule_thickness;

    LayoutBox {
        width: body.width,
        height: clearance + mark_height,
        depth: body.depth,
        content: BoxContent::Accent {
            base: Box::new(body),
            accent: Box::new(mark),
            clearance,
            skew: 0.0,
            is_below: false,
            under_gap_em: 0.0,
        },
        color: options.color,
    }
}

/// Place a top-origin stretchy path with a shared clearance model.
fn compose_stretchy(
    base: LayoutBox,
    accent: LayoutBox,
    spec: StretchySpec,
    skew: f64,
    color: Color,
) -> LayoutBox {
    debug_assert!(accent.height.abs() <= 0.001);
    debug_assert!((base.width - accent.width).abs() <= 0.001);

    let is_below = spec.placement == StretchyPlacement::Below;
    let clearance = if is_below {
        base.height + base.depth + spec.gap
    } else {
        base.height + spec.gap
    };
    let (height, depth) = if is_below {
        (base.height, base.depth + spec.gap + accent.depth)
    } else {
        (base.height + spec.gap + accent.depth, base.depth)
    };

    LayoutBox {
        width: base.width,
        height,
        depth,
        content: BoxContent::Accent {
            base: Box::new(base),
            accent: Box::new(accent),
            clearance,
            skew,
            is_below,
            under_gap_em: if is_below { spec.gap } else { 0.0 },
        },
        color,
    }
}

pub(super) fn layout_accent(
    label: &str,
    base: &ParseNode,
    is_stretchy: bool,
    is_shifty: bool,
    is_below: bool,
    options: &LayoutOptions,
) -> LayoutBox {
    let body_box = layout_node(base, options);
    let base_w = body_box.width.max(0.5);

    // Special handling for \textcircled: draw a circle around the content
    if label == "\\textcircled" {
        return layout_textcircled(body_box, options);
    }

    if matches!(label, "\\dddot" | "\\ddddot") {
        return layout_multidot_accent(
            body_box,
            if label == "\\dddot" { 3 } else { 4 },
            options,
        );
    }

    // Try KaTeX exact SVG paths first (widehat, widetilde, overgroup, etc.).
    // The path width must stay inside the accent box; renderers size their canvas from
    // DisplayList.width, so drawing wider than the box clips in an enclosing HBox.
    let accent_target_w =
        base_w.max(crate::katex_svg::katex_stretchy_min_width_em(label).unwrap_or(0.0));
    if let Some((commands, w, h, fill)) = crate::katex_svg::katex_accent_path(
        label,
        accent_target_w,
        accent_ordgroup_len(base),
    ) {
        // KaTeX paths use SVG coords (y down): height=0, depth=h
        let accent_box = LayoutBox {
            width: w,
            height: 0.0,
            depth: h,
            content: BoxContent::SvgPath { commands, fill },
            color: options.color,
        };
        if label != "\\vec" {
            let body_box = padded_to_width(body_box, w);
            return compose_stretchy(
                body_box,
                accent_box,
                StretchySpec::accent(label, is_below, options),
                0.0,
                options.color,
            );
        }

        // KaTeX `accent.ts` uses `clearance = min(body.height, xHeight)` for ordinary accents.
        // KaTeX: clearance = min(body.height, xHeight) is used as *overlap* (kern down).
        // Equivalent layout position: vec bottom = body.height - overlap.
        let clearance = (body_box.height - options.metrics().x_height).max(0.0);
        let (height, depth) = (clearance + h, body_box.depth);
        let vec_skew = (if is_shifty {
            glyph_skew(&body_box)
        } else {
            0.0
        }) + VEC_SKEW_EXTRA_RIGHT_EM;
        return LayoutBox {
            width: body_box.width,
            height,
            depth,
            content: BoxContent::Accent {
                base: Box::new(body_box),
                accent: Box::new(accent_box),
                clearance,
                skew: vec_skew,
                is_below,
                under_gap_em: 0.0,
            },
            color: options.color,
        };
    }

    // Arrow-type stretchy accents (overrightarrow, etc.)
    let use_arrow_path = is_stretchy && is_arrow_accent(label);

    let accent_box = if use_arrow_path {
        let (commands, arrow_h, fill_arrow) =
            match crate::katex_svg::katex_stretchy_path(label, accent_target_w) {
                Some((c, h)) => (c, h, true),
                None => {
                    let h = 0.3_f64;
                    let c = stretchy_accent_path(label, accent_target_w, h);
                    let fill = label == "\\xtwoheadrightarrow"
                        || label == "\\xtwoheadleftarrow";
                    (c, h, fill)
                }
            };
        LayoutBox {
            width: accent_target_w,
            height: 0.0,
            depth: arrow_h,
            content: BoxContent::SvgPath {
                commands: shift_path_y(commands, arrow_h / 2.0),
                fill: fill_arrow,
            },
            color: options.color,
        }
    } else {
        // Try text mode first for text accents (\c, \', \`, etc.), fall back to math
        let accent_char = {
            let ch = resolve_symbol_char(label, Mode::Text);
            if ch == label.chars().next().unwrap_or('?') {
                // Text mode didn't resolve (returned first char of label, likely '\\')
                // so try math mode
                resolve_symbol_char(label, Mode::Math)
            } else {
                ch
            }
        };
        let accent_code = accent_char as u32;
        let accent_metrics = get_char_metrics(FontId::MainRegular, accent_code);
        let (accent_w, accent_h, accent_d) = match accent_metrics {
            Some(m) => (m.width, m.height, m.depth),
            None => (body_box.width, 0.25, 0.0),
        };
        LayoutBox {
            width: accent_w,
            height: accent_h,
            depth: accent_d,
            content: BoxContent::Glyph {
                font_id: FontId::MainRegular,
                char_code: accent_code,
            },
            color: options.color,
        }
    };

    if use_arrow_path {
        let body_box = padded_to_width(body_box, accent_box.width);
        return compose_stretchy(
            body_box,
            accent_box,
            StretchySpec::accent(label, is_below, options),
            0.0,
            options.color,
        );
    }

    let skew = if is_shifty {
        // For shifty accents (\hat, \tilde, etc.) shift by the BASE character's skew,
        // which encodes the italic correction in math-italic fonts (e.g. M → 0.083em).
        glyph_skew(&body_box)
    } else {
        0.0
    };

    let clearance = if is_below {
        body_box.height + body_box.depth + accent_box.depth
    } else {
        // Clearance = how high above baseline the accent is positioned.
        // - For simple letters (M, b, o): body_box.height is the letter top → use directly.
        // - For a body that is itself an above-accent (\r{a}, `\tilde{\tilde{x}}`, …):
        //   use the same kern basis as a plain base (`max(0, body.height - xHeight) +
        //   correction`, with `\bar`/`\=` exceptions) instead of `inner_clearance + ε`, which
        //   double-counted stacked accent depths and inflated nested spacing vs KaTeX.
        let base_clearance = match &body_box.content {
            BoxContent::Accent {
                clearance: inner_cl,
                is_below,
                accent: inner_accent,
                ..
            } if !is_below => {
                // For SVG accents (height≈0, e.g. \vec): body_box.height = clearance + H_EM,
                // which matches KaTeX's body.height. Use min(body.height, xHeight) exactly as
                // KaTeX does: clearance = min(body.height, xHeight).
                if inner_accent.height <= 0.001 {
                    // For SVG accents like \vec: KaTeX places the outer glyph accent with
                    // its baseline at body.height - min(body.height, xHeight) above formula
                    // baseline, i.e. max(0, body.height - xHeight).
                    // to_display.rs shifts the glyph DOWN by (accent_h - 0.35.min(accent_h))
                    // so we pre-add that correction to land at the right position.
                    let katex_pos =
                        (body_box.height - options.metrics().x_height).max(0.0);
                    let correction =
                        (accent_box.height - 0.35_f64.min(accent_box.height)).max(0.0);
                    katex_pos + correction
                } else {
                    // `inner_cl` already includes the inner accent glyph's depth. Using
                    // `inner_cl + ε` stacked another full kern on top (e.g. `\tilde{\tilde{x}}`
                    // blew up to ~1.32em vs KaTeX ~0.90em). KaTeX recomputes clearance from the
                    // built inner span via `min(body.height, xHeight)`; matching the non-nested
                    // glyph path (`max(0, body.height - xHeight) + correction`) tracks that.
                    if label == "\\bar" || label == "\\=" {
                        body_box.height
                    } else {
                        // `\hat{x}` / `\dot{x}` / … enforce a 0.78056em strut so `body_box.height`
                        // exceeds the ink top, while KaTeX's nested accent still uses the inner
                        // span height (~0.6944em) for clearance. `\tilde{x}` keeps body ≈ visual
                        // top, so we keep `body_box.height` when it is not strut-inflated.
                        let inner_visual_top =
                            inner_cl + 0.35_f64.min(inner_accent.height);
                        let h_for_kern = if body_box.height > inner_visual_top + 0.002 {
                            inner_visual_top
                        } else {
                            body_box.height
                        };
                        let katex_pos =
                            (h_for_kern - options.metrics().x_height).max(0.0);
                        let correction = (accent_box.height
                            - 0.35_f64.min(accent_box.height))
                        .max(0.0);
                        katex_pos + correction
                    }
                }
            }
            _ => {
                // KaTeX positions glyph accents by kerning DOWN by
                // min(body.height, xHeight), so the accent baseline sits at
                //   max(0, body.height - xHeight)
                // above the formula baseline.  This keeps the accent within the
                // body's height bounds for normal-height bases and produces a
                // formula height == body_height (accent adds no extra height),
                // matching KaTeX's VList.
                //
                // \bar / \= (macron) are an exception: for x-height bases (a, e, o, …)
                // body.height ≈ xHeight so katex_pos ≈ 0 and the bar sits on the letter
                // (golden \text{\={a}}).  Tie macron clearance to full body height like
                // the pre-62f7ba53 engine, then apply the same small kern as before.
                if label == "\\bar" || label == "\\=" {
                    body_box.height
                } else {
                    let katex_pos =
                        (body_box.height - options.metrics().x_height).max(0.0);
                    let correction =
                        (accent_box.height - 0.35_f64.min(accent_box.height)).max(0.0);
                    katex_pos + correction
                }
            }
        };
        // KaTeX VList places the accent so its depth-bottom edge sits at the kern
        // position.  The accent baseline is therefore depth higher than that edge.
        // Without this term, glyphs with non-zero depth (notably \tilde, depth=0.35)
        // are positioned too low, overlapping the base character.
        let base_clearance = base_clearance + accent_box.depth;
        if label == "\\bar" || label == "\\=" {
            (base_clearance - 0.12).max(0.0)
        } else {
            base_clearance
        }
    };

    let (height, depth) = if is_below {
        (
            body_box.height,
            body_box.depth + accent_box.height + accent_box.depth,
        )
    } else {
        // to_display.rs shifts every glyph accent DOWN by max(0, accent.height - 0.35),
        // so the actual visual top of the accent mark = clearance + min(0.35, accent.height).
        // Use this for the layout height so nested accents (e.g. \hat{\r{a}}) see the
        // correct base height instead of the over-estimated clearance + accent.height.
        // For \hat, \bar, \dot, \ddot: also enforce KaTeX's 0.78056em strut so that
        // short bases (x_height ≈ 0.43) produce consistent line spacing.
        const ACCENT_ABOVE_STRUT_HEIGHT_EM: f64 = 0.78056;
        let accent_visual_top = clearance + 0.35_f64.min(accent_box.height);
        let h = if matches!(label, "\\hat" | "\\bar" | "\\=" | "\\dot" | "\\ddot") {
            accent_visual_top.max(ACCENT_ABOVE_STRUT_HEIGHT_EM)
        } else {
            body_box.height.max(accent_visual_top)
        };
        (h, body_box.depth)
    };

    LayoutBox {
        width: body_box.width,
        height,
        depth,
        content: BoxContent::Accent {
            base: Box::new(body_box),
            accent: Box::new(accent_box),
            clearance,
            skew,
            is_below,
            under_gap_em: 0.0,
        },
        color: options.color,
    }
}

// ============================================================================
// Horizontal brace layout (\overbrace, \underbrace)
// ============================================================================

pub(super) fn layout_horiz_brace(
    base: &ParseNode,
    is_over: bool,
    func_label: &str,
    options: &LayoutOptions,
) -> LayoutBox {
    let body_box = layout_node(base, options);

    let is_bracket = func_label.trim_start_matches('\\').ends_with("bracket");

    // `\overbrace`/`\underbrace` and mathtools `\overbracket`/`\underbracket`: KaTeX stretchy SVG (filled paths).
    let stretch_key = if is_bracket {
        if is_over {
            "overbracket"
        } else {
            "underbracket"
        }
    } else if is_over {
        "overbrace"
    } else {
        "underbrace"
    };
    let w = body_box
        .width
        .max(crate::katex_svg::katex_stretchy_min_width_em(stretch_key).unwrap_or(0.5));

    let (raw_commands, brace_h, brace_fill) =
        match crate::katex_svg::katex_stretchy_path(stretch_key, w) {
            Some((c, h)) => (c, h, true),
            None => {
                let h = 0.35_f64;
                (horiz_brace_path(w, h, is_over), h, false)
            }
        };

    // Shift y-coordinates: centered commands → SVG-downward convention (height=0, depth=brace_h).
    // The raw path is centered at y=0 (range ±brace_h/2). Shift by +brace_h/2 so that:
    //   overbrace: peak at y=0 (top), feet at y=+brace_h (bottom)
    //   underbrace: feet at y=0 (top), peak at y=+brace_h (bottom)
    // Both use height=0, depth=brace_h so the rendering code's SVG accent path handles them.
    let y_shift = brace_h / 2.0;
    let commands = shift_path_y(raw_commands, y_shift);

    let brace_box = LayoutBox {
        width: w,
        height: 0.0,
        depth: brace_h,
        content: BoxContent::SvgPath {
            commands,
            fill: brace_fill,
        },
        color: options.color,
    };

    compose_stretchy(
        padded_to_width(body_box, w),
        brace_box,
        StretchySpec::horizontal_brace(is_over, options),
        0.0,
        options.color,
    )
}

// ============================================================================
// XArrow layout (\xrightarrow, \xleftarrow, etc.)
// ============================================================================

pub(super) fn layout_xarrow(
    label: &str,
    body: &ParseNode,
    below: Option<&ParseNode>,
    options: &LayoutOptions,
) -> LayoutBox {
    let sup_style = options.style.superscript();
    let sub_style = options.style.subscript();
    let sup_ratio = sup_style.size_multiplier() / options.style.size_multiplier();
    let sub_ratio = sub_style.size_multiplier() / options.style.size_multiplier();

    let sup_opts = options.with_style(sup_style);
    let body_box = layout_node(body, &sup_opts);
    let body_w = body_box.width * sup_ratio;

    let below_box = below.map(|b| {
        let sub_opts = options.with_style(sub_style);
        layout_node(b, &sub_opts)
    });
    let below_w = below_box
        .as_ref()
        .map(|b| b.width * sub_ratio)
        .unwrap_or(0.0);

    // KaTeX `katexImagesData` minWidth on the stretchy SVG, plus `.x-arrow-pad { padding: 0 0.5em }`
    // on each label row (em = that row's font). In parent em: +0.5·sup_ratio + 0.5·sup_ratio, etc.
    let min_w = crate::katex_svg::katex_stretchy_min_width_em(label).unwrap_or(1.0);
    let upper_w = body_w + sup_ratio;
    let lower_w = if below_box.is_some() {
        below_w + sub_ratio
    } else {
        0.0
    };
    let arrow_w = upper_w.max(lower_w).max(min_w);
    let arrow_h = 0.3;

    let (commands, actual_arrow_h, fill_arrow) =
        match crate::katex_svg::katex_stretchy_path(label, arrow_w) {
            Some((c, h)) => (c, h, true),
            None => (
                stretchy_accent_path(label, arrow_w, arrow_h),
                arrow_h,
                label == "\\xtwoheadrightarrow" || label == "\\xtwoheadleftarrow",
            ),
        };
    let arrow_box = LayoutBox {
        width: arrow_w,
        height: actual_arrow_h / 2.0,
        depth: actual_arrow_h / 2.0,
        content: BoxContent::SvgPath {
            commands,
            fill: fill_arrow,
        },
        color: options.color,
    };

    // KaTeX positions xarrows centered on the math axis, with a 0.111em (2mu) gap
    // between the arrow and the text above/below (see amsmath.dtx reference).
    let metrics = options.metrics();
    let axis = metrics.axis_height; // 0.25em
    let arrow_half = actual_arrow_h / 2.0;
    let gap = 0.111; // 2mu gap (KaTeX constant)

    // Center the arrow on the math axis by shifting it up.
    let base_shift = -axis;

    // sup_kern: gap between arrow top and text bottom.
    // In the OpLimits renderer:
    //   sup_y = y - (arrow_half - base_shift) - sup_kern - sup_box.depth * ratio
    //         = y - (arrow_half + axis) - sup_kern - sup_box.depth * ratio
    // KaTeX: text_baseline = -(axis + arrow_half + gap)
    //   (with extra -= depth when depth > 0.25, but that's rare for typical text)
    // Matching: sup_kern = gap
    let sup_kern = gap;
    let sub_kern = gap;

    let sup_h = body_box.height * sup_ratio;
    let sup_d = body_box.depth * sup_ratio;

    // Height: from baseline to top of upper text
    let height = axis + arrow_half + gap + sup_h + sup_d;
    // Depth: arrow bottom below baseline = arrow_half - axis
    let mut depth = (arrow_half - axis).max(0.0);

    if let Some(ref bel) = below_box {
        let sub_h = bel.height * sub_ratio;
        let sub_d = bel.depth * sub_ratio;
        // Lower text positioned symmetrically below the arrow
        depth = (arrow_half - axis) + gap + sub_h + sub_d;
    }

    LayoutBox {
        width: arrow_w,
        height,
        depth,
        content: BoxContent::OpLimits {
            base: Box::new(arrow_box),
            sup: Some(Box::new(body_box)),
            sub: below_box.map(Box::new),
            base_shift,
            sup_kern,
            sub_kern,
            slant: 0.0,
            sup_scale: sup_ratio,
            sub_scale: sub_ratio,
        },
        color: options.color,
    }
}

// ============================================================================
// \textcircled layout
// ============================================================================

fn layout_textcircled(body_box: LayoutBox, options: &LayoutOptions) -> LayoutBox {
    // Draw a circle around the content, similar to KaTeX's CSS-based approach
    let pad = 0.1_f64; // padding around the content
    let total_h = body_box.height + body_box.depth;
    let radius = (body_box.width.max(total_h) / 2.0 + pad).max(0.35);
    let diameter = radius * 2.0;

    // Build a circle path using cubic Bezier approximation
    let cx = radius;
    let cy = -(body_box.height - total_h / 2.0); // center at vertical center of content
    let k = 0.5523; // cubic Bezier approximation of circle: 4*(sqrt(2)-1)/3
    let r = radius;

    let circle_commands = vec![
        PathCommand::MoveTo { x: cx + r, y: cy },
        PathCommand::CubicTo {
            x1: cx + r,
            y1: cy - k * r,
            x2: cx + k * r,
            y2: cy - r,
            x: cx,
            y: cy - r,
        },
        PathCommand::CubicTo {
            x1: cx - k * r,
            y1: cy - r,
            x2: cx - r,
            y2: cy - k * r,
            x: cx - r,
            y: cy,
        },
        PathCommand::CubicTo {
            x1: cx - r,
            y1: cy + k * r,
            x2: cx - k * r,
            y2: cy + r,
            x: cx,
            y: cy + r,
        },
        PathCommand::CubicTo {
            x1: cx + k * r,
            y1: cy + r,
            x2: cx + r,
            y2: cy + k * r,
            x: cx + r,
            y: cy,
        },
        PathCommand::Close,
    ];

    let circle_box = LayoutBox {
        width: diameter,
        height: r - cy.min(0.0),
        depth: (r + cy).max(0.0),
        content: BoxContent::SvgPath {
            commands: circle_commands,
            fill: false,
        },
        color: options.color,
    };

    // Center the content inside the circle
    let content_shift = (diameter - body_box.width) / 2.0;
    // Shift content to the right to center it
    let children = vec![
        circle_box,
        LayoutBox::new_kern(-(diameter) + content_shift),
        body_box.clone(),
    ];

    let height = r - cy.min(0.0);
    let depth = (r + cy).max(0.0);

    LayoutBox {
        width: diameter,
        height,
        depth,
        content: BoxContent::HBox(children),
        color: options.color,
    }
}

// ============================================================================
// Path generation helpers
// ============================================================================

// ============================================================================
// \imageof / \origof  (U+22B7 / U+22B6)
// ============================================================================

/// Synthesise \imageof (•—○) or \origof (○—•).
///
/// Neither glyph exists in any KaTeX font.  We build each symbol as an HBox
/// of three pieces:
///   disk  : filled circle SVG path
///   bar   : Rule (horizontal segment at circle-centre height)
///   ring  : stroked circle SVG path
///
/// The ordering is reversed for \origof.
///
/// Dimensions are calibrated against the KaTeX reference PNG (DPR=2, 20px font):
///   ink bbox ≈ 0.700w × 0.225h em, centre ≈ 0.263em above baseline.
///
/// Coordinate convention in path commands:
///   origin = baseline-left of the box, x right, y positive → below baseline.
pub(super) fn layout_imageof_origof(
    imageof: bool,
    options: &LayoutOptions,
) -> LayoutBox {
    // Disk radius: filled circle ink height = 2·r = 0.225em  →  r = 0.1125em
    let r: f64 = 0.1125;
    // Circle centre above baseline (negative = above in path coords).
    // Calibrated to the math axis (≈0.25em) so both symbols sit at the same height
    // as the reference KaTeX rendering.
    let cy: f64 = -0.2625;
    // Cubic-Bezier circle approximation constant (4*(√2−1)/3)
    let k: f64 = 0.5523;
    // Each circle sub-box is 2r wide; the circle centre sits at x = r within it.
    let cx: f64 = r;

    // Box height/depth: symbol sits entirely above baseline.
    let h: f64 = r + cy.abs(); // 0.1125 + 0.2625 = 0.375
    let d: f64 = 0.0;

    // The renderer strokes rings with width = 1.5 × DPR pixels.
    // At the golden-test resolution (font=40px, DPR=1) that is 1.5 px = 0.0375em.
    // To keep the ring's outer ink edge coincident with the disk's outer edge,
    // draw the ring path at r_ring = r − stroke_half so the outer ink = r − stroke_half + stroke_half = r.
    let stroke_half: f64 = 0.01875; // 0.75px / 40px·em⁻¹
    let r_ring: f64 = r - stroke_half; // 0.09375em

    // Closed circle path (counter-clockwise) centred at (ox, cy) with radius rad.
    let circle_commands = |ox: f64, rad: f64| -> Vec<PathCommand> {
        vec![
            PathCommand::MoveTo { x: ox + rad, y: cy },
            PathCommand::CubicTo {
                x1: ox + rad,
                y1: cy - k * rad,
                x2: ox + k * rad,
                y2: cy - rad,
                x: ox,
                y: cy - rad,
            },
            PathCommand::CubicTo {
                x1: ox - k * rad,
                y1: cy - rad,
                x2: ox - rad,
                y2: cy - k * rad,
                x: ox - rad,
                y: cy,
            },
            PathCommand::CubicTo {
                x1: ox - rad,
                y1: cy + k * rad,
                x2: ox - k * rad,
                y2: cy + rad,
                x: ox,
                y: cy + rad,
            },
            PathCommand::CubicTo {
                x1: ox + k * rad,
                y1: cy + rad,
                x2: ox + rad,
                y2: cy + k * rad,
                x: ox + rad,
                y: cy,
            },
            PathCommand::Close,
        ]
    };

    let disk = LayoutBox {
        width: 2.0 * r,
        height: h,
        depth: d,
        content: BoxContent::SvgPath {
            commands: circle_commands(cx, r),
            fill: true,
        },
        color: options.color,
    };

    let ring = LayoutBox {
        width: 2.0 * r,
        height: h,
        depth: d,
        content: BoxContent::SvgPath {
            commands: circle_commands(cx, r_ring),
            fill: false,
        },
        color: options.color,
    };

    // Connecting bar centred on the same axis as the circles.
    // Rule.raise = distance from baseline to the bottom edge of the rule.
    // bar centre at |cy| = 0.2625em  →  raise = 0.2625 − bar_th/2
    let bar_len: f64 = 0.25;
    let bar_th: f64 = 0.04;
    let bar_raise: f64 = cy.abs() - bar_th / 2.0; // 0.2625 − 0.02 = 0.2425

    let bar =
        LayoutBox::new_rule(bar_len, h, d, bar_th, bar_raise).with_color(options.color);

    let children = if imageof {
        vec![disk, bar, ring]
    } else {
        vec![ring, bar, disk]
    };

    // Total width = 2r (disk) + bar_len + 2r (ring) = 0.225 + 0.25 + 0.225 = 0.700em
    let total_width = 4.0 * r + bar_len;
    LayoutBox {
        width: total_width,
        height: h,
        depth: d,
        content: BoxContent::HBox(children),
        color: options.color,
    }
}

/// Build path commands for a horizontal ellipse (circle overlay for \oiint, \oiiint).
/// Box-local coords: origin at baseline-left, x right, y down (positive = below baseline).
/// Ellipse is centered in the box and spans most of the integral width.
pub(super) fn ellipse_overlay_path(
    width: f64,
    height: f64,
    depth: f64,
) -> Vec<PathCommand> {
    let cx = width / 2.0;
    let cy = (depth - height) / 2.0; // vertical center
    let a = width * 0.402_f64; // horizontal semi-axis (0.36 * 1.2)
    let b = 0.3_f64; // vertical semi-axis (0.1 * 2)
    let k = 0.62_f64; // Bezier factor: larger = fuller ellipse (0.5523 ≈ exact circle)
    vec![
        PathCommand::MoveTo { x: cx + a, y: cy },
        PathCommand::CubicTo {
            x1: cx + a,
            y1: cy - k * b,
            x2: cx + k * a,
            y2: cy - b,
            x: cx,
            y: cy - b,
        },
        PathCommand::CubicTo {
            x1: cx - k * a,
            y1: cy - b,
            x2: cx - a,
            y2: cy - k * b,
            x: cx - a,
            y: cy,
        },
        PathCommand::CubicTo {
            x1: cx - a,
            y1: cy + k * b,
            x2: cx - k * a,
            y2: cy + b,
            x: cx,
            y: cy + b,
        },
        PathCommand::CubicTo {
            x1: cx + k * a,
            y1: cy + b,
            x2: cx + a,
            y2: cy + k * b,
            x: cx + a,
            y: cy,
        },
        PathCommand::Close,
    ]
}

fn shift_path_y(cmds: Vec<PathCommand>, dy: f64) -> Vec<PathCommand> {
    cmds.into_iter()
        .map(|c| match c {
            PathCommand::MoveTo { x, y } => PathCommand::MoveTo { x, y: y + dy },
            PathCommand::LineTo { x, y } => PathCommand::LineTo { x, y: y + dy },
            PathCommand::CubicTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => PathCommand::CubicTo {
                x1,
                y1: y1 + dy,
                x2,
                y2: y2 + dy,
                x,
                y: y + dy,
            },
            PathCommand::QuadTo { x1, y1, x, y } => PathCommand::QuadTo {
                x1,
                y1: y1 + dy,
                x,
                y: y + dy,
            },
            PathCommand::Close => PathCommand::Close,
        })
        .collect()
}

fn stretchy_accent_path(label: &str, width: f64, height: f64) -> Vec<PathCommand> {
    if let Some(commands) =
        crate::katex_svg::katex_stretchy_arrow_path(label, width, height)
    {
        return commands;
    }
    let ah = height * 0.35; // arrowhead size
    let mid_y = -height / 2.0;

    match label {
        "\\overleftarrow" | "\\underleftarrow" | "\\xleftarrow" | "\\xLeftarrow" => {
            vec![
                PathCommand::MoveTo {
                    x: ah,
                    y: mid_y - ah,
                },
                PathCommand::LineTo { x: 0.0, y: mid_y },
                PathCommand::LineTo {
                    x: ah,
                    y: mid_y + ah,
                },
                PathCommand::MoveTo { x: 0.0, y: mid_y },
                PathCommand::LineTo { x: width, y: mid_y },
            ]
        }
        "\\overleftrightarrow"
        | "\\underleftrightarrow"
        | "\\xleftrightarrow"
        | "\\xLeftrightarrow" => {
            vec![
                PathCommand::MoveTo {
                    x: ah,
                    y: mid_y - ah,
                },
                PathCommand::LineTo { x: 0.0, y: mid_y },
                PathCommand::LineTo {
                    x: ah,
                    y: mid_y + ah,
                },
                PathCommand::MoveTo { x: 0.0, y: mid_y },
                PathCommand::LineTo { x: width, y: mid_y },
                PathCommand::MoveTo {
                    x: width - ah,
                    y: mid_y - ah,
                },
                PathCommand::LineTo { x: width, y: mid_y },
                PathCommand::LineTo {
                    x: width - ah,
                    y: mid_y + ah,
                },
            ]
        }
        "\\xlongequal" => {
            let gap = 0.04;
            vec![
                PathCommand::MoveTo {
                    x: 0.0,
                    y: mid_y - gap,
                },
                PathCommand::LineTo {
                    x: width,
                    y: mid_y - gap,
                },
                PathCommand::MoveTo {
                    x: 0.0,
                    y: mid_y + gap,
                },
                PathCommand::LineTo {
                    x: width,
                    y: mid_y + gap,
                },
            ]
        }
        "\\xhookleftarrow" => {
            vec![
                PathCommand::MoveTo {
                    x: ah,
                    y: mid_y - ah,
                },
                PathCommand::LineTo { x: 0.0, y: mid_y },
                PathCommand::LineTo {
                    x: ah,
                    y: mid_y + ah,
                },
                PathCommand::MoveTo { x: 0.0, y: mid_y },
                PathCommand::LineTo { x: width, y: mid_y },
                PathCommand::QuadTo {
                    x1: width + ah,
                    y1: mid_y,
                    x: width + ah,
                    y: mid_y + ah,
                },
            ]
        }
        "\\xhookrightarrow" => {
            vec![
                PathCommand::MoveTo {
                    x: 0.0 - ah,
                    y: mid_y - ah,
                },
                PathCommand::QuadTo {
                    x1: 0.0 - ah,
                    y1: mid_y,
                    x: 0.0,
                    y: mid_y,
                },
                PathCommand::LineTo { x: width, y: mid_y },
                PathCommand::MoveTo {
                    x: width - ah,
                    y: mid_y - ah,
                },
                PathCommand::LineTo { x: width, y: mid_y },
                PathCommand::LineTo {
                    x: width - ah,
                    y: mid_y + ah,
                },
            ]
        }
        "\\xrightharpoonup" | "\\xleftharpoonup" => {
            let right = label.contains("right");
            if right {
                vec![
                    PathCommand::MoveTo { x: 0.0, y: mid_y },
                    PathCommand::LineTo { x: width, y: mid_y },
                    PathCommand::MoveTo {
                        x: width - ah,
                        y: mid_y - ah,
                    },
                    PathCommand::LineTo { x: width, y: mid_y },
                ]
            } else {
                vec![
                    PathCommand::MoveTo {
                        x: ah,
                        y: mid_y - ah,
                    },
                    PathCommand::LineTo { x: 0.0, y: mid_y },
                    PathCommand::LineTo { x: width, y: mid_y },
                ]
            }
        }
        "\\xrightharpoondown" | "\\xleftharpoondown" => {
            let right = label.contains("right");
            if right {
                vec![
                    PathCommand::MoveTo { x: 0.0, y: mid_y },
                    PathCommand::LineTo { x: width, y: mid_y },
                    PathCommand::MoveTo {
                        x: width - ah,
                        y: mid_y + ah,
                    },
                    PathCommand::LineTo { x: width, y: mid_y },
                ]
            } else {
                vec![
                    PathCommand::MoveTo {
                        x: ah,
                        y: mid_y + ah,
                    },
                    PathCommand::LineTo { x: 0.0, y: mid_y },
                    PathCommand::LineTo { x: width, y: mid_y },
                ]
            }
        }
        "\\xrightleftharpoons" | "\\xleftrightharpoons" => {
            let gap = 0.06;
            vec![
                PathCommand::MoveTo {
                    x: 0.0,
                    y: mid_y - gap,
                },
                PathCommand::LineTo {
                    x: width,
                    y: mid_y - gap,
                },
                PathCommand::MoveTo {
                    x: width - ah,
                    y: mid_y - gap - ah,
                },
                PathCommand::LineTo {
                    x: width,
                    y: mid_y - gap,
                },
                PathCommand::MoveTo {
                    x: width,
                    y: mid_y + gap,
                },
                PathCommand::LineTo {
                    x: 0.0,
                    y: mid_y + gap,
                },
                PathCommand::MoveTo {
                    x: ah,
                    y: mid_y + gap + ah,
                },
                PathCommand::LineTo {
                    x: 0.0,
                    y: mid_y + gap,
                },
            ]
        }
        "\\xtofrom" | "\\xrightleftarrows" => {
            let gap = 0.06;
            vec![
                PathCommand::MoveTo {
                    x: 0.0,
                    y: mid_y - gap,
                },
                PathCommand::LineTo {
                    x: width,
                    y: mid_y - gap,
                },
                PathCommand::MoveTo {
                    x: width - ah,
                    y: mid_y - gap - ah,
                },
                PathCommand::LineTo {
                    x: width,
                    y: mid_y - gap,
                },
                PathCommand::LineTo {
                    x: width - ah,
                    y: mid_y - gap + ah,
                },
                PathCommand::MoveTo {
                    x: width,
                    y: mid_y + gap,
                },
                PathCommand::LineTo {
                    x: 0.0,
                    y: mid_y + gap,
                },
                PathCommand::MoveTo {
                    x: ah,
                    y: mid_y + gap - ah,
                },
                PathCommand::LineTo {
                    x: 0.0,
                    y: mid_y + gap,
                },
                PathCommand::LineTo {
                    x: ah,
                    y: mid_y + gap + ah,
                },
            ]
        }
        "\\overlinesegment" | "\\underlinesegment" => {
            vec![
                PathCommand::MoveTo { x: 0.0, y: mid_y },
                PathCommand::LineTo { x: width, y: mid_y },
            ]
        }
        _ => {
            vec![
                PathCommand::MoveTo { x: 0.0, y: mid_y },
                PathCommand::LineTo { x: width, y: mid_y },
                PathCommand::MoveTo {
                    x: width - ah,
                    y: mid_y - ah,
                },
                PathCommand::LineTo { x: width, y: mid_y },
                PathCommand::LineTo {
                    x: width - ah,
                    y: mid_y + ah,
                },
            ]
        }
    }
}

fn horiz_brace_path(width: f64, height: f64, is_over: bool) -> Vec<PathCommand> {
    let mid = width / 2.0;
    let q = height * 0.6;
    if is_over {
        vec![
            PathCommand::MoveTo { x: 0.0, y: 0.0 },
            PathCommand::QuadTo {
                x1: 0.0,
                y1: -q,
                x: mid * 0.4,
                y: -q,
            },
            PathCommand::LineTo {
                x: mid - 0.05,
                y: -q,
            },
            PathCommand::LineTo { x: mid, y: -height },
            PathCommand::LineTo {
                x: mid + 0.05,
                y: -q,
            },
            PathCommand::LineTo {
                x: width - mid * 0.4,
                y: -q,
            },
            PathCommand::QuadTo {
                x1: width,
                y1: -q,
                x: width,
                y: 0.0,
            },
        ]
    } else {
        vec![
            PathCommand::MoveTo { x: 0.0, y: 0.0 },
            PathCommand::QuadTo {
                x1: 0.0,
                y1: q,
                x: mid * 0.4,
                y: q,
            },
            PathCommand::LineTo {
                x: mid - 0.05,
                y: q,
            },
            PathCommand::LineTo { x: mid, y: height },
            PathCommand::LineTo {
                x: mid + 0.05,
                y: q,
            },
            PathCommand::LineTo {
                x: width - mid * 0.4,
                y: q,
            },
            PathCommand::QuadTo {
                x1: width,
                y1: q,
                x: width,
                y: 0.0,
            },
        ]
    }
}
