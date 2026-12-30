//! Stacked stretchy delimiters for `\left`/`\right` when a single Size4 glyph is too short.
//! Mirrors KaTeX `delimiter.ts`: `stackLargeDelimiters` use `makeStackedDelim` past the large-font stage.

use crate::font::{CharMetrics, FontId, get_char_metrics};
use crate::types::PathCommand;

use crate::layout_box::{BoxContent, LayoutBox, VBoxChild, VBoxChildKind};
use crate::layout_options::LayoutOptions;
use crate::vbox::make_vbox;

const LAP: f64 = 0.008;

#[derive(Clone, Copy)]
enum StackDelimKind {
    Brace { open: bool },
    Bracket { open: bool },
    Paren { open: bool },
    LFloor,
    RFloor,
    LCeil,
    RCeil,
    Group { open: bool },
}

fn classify_stackable(delim: &str) -> Option<StackDelimKind> {
    match delim {
        "{" => Some(StackDelimKind::Brace { open: true }),
        "}" => Some(StackDelimKind::Brace { open: false }),
        "[" => Some(StackDelimKind::Bracket { open: true }),
        "]" => Some(StackDelimKind::Bracket { open: false }),
        "(" => Some(StackDelimKind::Paren { open: true }),
        ")" => Some(StackDelimKind::Paren { open: false }),
        "⌊" => Some(StackDelimKind::LFloor),
        "⌋" => Some(StackDelimKind::RFloor),
        "⌈" => Some(StackDelimKind::LCeil),
        "⌉" => Some(StackDelimKind::RCeil),
        "⟮" => Some(StackDelimKind::Group { open: true }),
        "⟯" => Some(StackDelimKind::Group { open: false }),
        _ => None,
    }
}

fn size4_glyph(char_code: u32, options: &LayoutOptions) -> LayoutBox {
    let m =
        get_char_metrics(FontId::Size4Regular, char_code).expect("stacked delim piece");
    LayoutBox {
        width: m.width,
        height: m.height,
        depth: m.depth,
        content: BoxContent::Glyph {
            font_id: FontId::Size4Regular,
            char_code,
        },
        color: options.color,
    }
}

fn height_depth(m: &CharMetrics) -> f64 {
    m.height + m.depth
}

fn brace_repeat_outline(inner_height_em: f64, options: &LayoutOptions) -> LayoutBox {
    let m = get_char_metrics(FontId::Size4Regular, 0x23aa).expect("brace repeat");
    let x0 = 384.0 / 1000.0;
    let x1 = 504.0 / 1000.0;
    let cmds = vec![
        PathCommand::MoveTo {
            x: x0,
            y: -inner_height_em,
        },
        PathCommand::LineTo {
            x: x1,
            y: -inner_height_em,
        },
        PathCommand::LineTo { x: x1, y: 0.0 },
        PathCommand::LineTo { x: x0, y: 0.0 },
        PathCommand::Close,
    ];
    LayoutBox {
        width: m.width,
        height: inner_height_em,
        depth: 0.0,
        content: BoxContent::Outline {
            commands: cmds,
            fill: true,
        },
        color: options.color,
    }
}

fn axis_center_stacked_vbox(body: LayoutBox, options: &LayoutOptions) -> LayoutBox {
    let h_vis = body.height + body.depth;
    let axis = options.metrics().axis_height * options.size_multiplier();
    let shift = axis - h_vis / 2.0;
    let depth = (h_vis / 2.0 - axis).max(0.0);
    LayoutBox {
        width: body.width,
        height: h_vis / 2.0 + axis,
        depth,
        content: BoxContent::RaiseBox {
            body: Box::new(body),
            shift,
        },
        color: options.color,
    }
}

fn label_for(kind: StackDelimKind) -> &'static str {
    match kind {
        StackDelimKind::Bracket { open: true } => "lbrack",
        StackDelimKind::Bracket { open: false } => "rbrack",
        StackDelimKind::Paren { open: true } => "lparen",
        StackDelimKind::Paren { open: false } => "rparen",
        StackDelimKind::LFloor => "lfloor",
        StackDelimKind::RFloor => "rfloor",
        StackDelimKind::LCeil => "lceil",
        StackDelimKind::RCeil => "rceil",
        _ => "",
    }
}

fn width_em_for_label(label: &str) -> f64 {
    match label {
        "lparen" | "rparen" => 0.875,
        _ => 0.667,
    }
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

fn make_tall_delim(
    kind: StackDelimKind,
    height_total: f64,
    options: &LayoutOptions,
) -> Option<LayoutBox> {
    let label = label_for(kind);
    if label.is_empty() {
        return None;
    }

    let (top_c, bot_c) = match kind {
        StackDelimKind::Bracket { open: true } => (0x23a1u32, 0x23a3),
        StackDelimKind::Bracket { open: false } => (0x23a4, 0x23a6),
        StackDelimKind::Paren { open: true } => (0x239b, 0x239d),
        StackDelimKind::Paren { open: false } => (0x239e, 0x23a0),
        StackDelimKind::LFloor => (0x23a2, 0x23a3),
        StackDelimKind::RFloor => (0x23a5, 0x23a6),
        StackDelimKind::LCeil => (0x23a1, 0x23a2),
        StackDelimKind::RCeil => (0x23a4, 0x23a5),
        _ => return None,
    };

    let top_m = get_char_metrics(FontId::Size4Regular, top_c)
        .map(|m| height_depth(&m))
        .unwrap_or(0.0);
    let bot_m = get_char_metrics(FontId::Size4Regular, bot_c)
        .map(|m| height_depth(&m))
        .unwrap_or(0.0);
    let min_h = top_m + bot_m;
    let mid_em = (height_total - min_h).max(0.0);
    let mid_th = (mid_em * 1000.0).round() as i64;

    let raw = crate::contours::delimiter(label, mid_th);
    // Translate the top-origin outline to the box baseline.
    let cmds_raw = crate::contours::scale_to_em(&raw);
    let cmds = shift_path_y(cmds_raw, -height_total);
    let w = width_em_for_label(label);
    let inner = LayoutBox {
        width: w,
        height: height_total,
        depth: 0.0,
        content: BoxContent::Outline {
            commands: cmds,
            fill: true,
        },
        color: options.color,
    };
    Some(axis_center_stacked_vbox(inner, options))
}

fn make_glyph_stack_delim(
    kind: StackDelimKind,
    height_total: f64,
    options: &LayoutOptions,
) -> Option<LayoutBox> {
    let lap_kern = |k: f64| VBoxChild {
        kind: VBoxChildKind::Kern(-k),
        shift: 0.0,
    };
    let bx = |lb: LayoutBox| VBoxChild {
        kind: VBoxChildKind::Box(Box::new(lb)),
        shift: 0.0,
    };

    match kind {
        StackDelimKind::Brace { open } => {
            let (top_c, mid_c, bot_c, _rep_c) = if open {
                (0x23a7u32, 0x23a8, 0x23a9, 0x23aa)
            } else {
                (0x23abu32, 0x23ac, 0x23ad, 0x23aa)
            };
            let top = get_char_metrics(FontId::Size4Regular, top_c)?;
            let mid = get_char_metrics(FontId::Size4Regular, mid_c)?;
            let bot = get_char_metrics(FontId::Size4Regular, bot_c)?;
            let top_ht = height_depth(&top);
            let mid_ht = height_depth(&mid);
            let bot_ht = height_depth(&bot);
            let min_h = top_ht + mid_ht + bot_ht;
            let inner_h = ((height_total - min_h) / 2.0).max(0.0) + 2.0 * LAP;

            let ch: Vec<VBoxChild> = vec![
                bx(size4_glyph(top_c, options)),
                lap_kern(LAP),
                bx(brace_repeat_outline(inner_h, options)),
                lap_kern(LAP),
                bx(size4_glyph(mid_c, options)),
                lap_kern(LAP),
                bx(brace_repeat_outline(inner_h, options)),
                lap_kern(LAP),
                bx(size4_glyph(bot_c, options)),
            ];

            Some(axis_center_stacked_vbox(make_vbox(ch), options))
        }
        StackDelimKind::Group { open } => {
            let (top_c, bot_c, _) = if open {
                (0x23a7u32, 0x23a9, 0x23aa)
            } else {
                (0x23abu32, 0x23ad, 0x23aa)
            };
            let top = get_char_metrics(FontId::Size4Regular, top_c)?;
            let bot = get_char_metrics(FontId::Size4Regular, bot_c)?;
            let top_ht = height_depth(&top);
            let bot_ht = height_depth(&bot);
            let min_h = top_ht + bot_ht;
            let inner_h = (height_total - min_h).max(0.0) + 2.0 * LAP;

            let ch: Vec<VBoxChild> = vec![
                bx(size4_glyph(top_c, options)),
                lap_kern(LAP),
                bx(brace_repeat_outline(inner_h, options)),
                lap_kern(LAP),
                bx(size4_glyph(bot_c, options)),
            ];

            Some(axis_center_stacked_vbox(make_vbox(ch), options))
        }
        _ => None,
    }
}

/// If fixed-size glyphs cannot reach `total_height`, build a stacked / SVG delimiter.
pub(crate) fn make_stacked_delim_if_needed(
    delim: &str,
    total_height: f64,
    best_glyph_total: f64,
    options: &LayoutOptions,
) -> Option<LayoutBox> {
    if best_glyph_total + 1e-6 >= total_height {
        return None;
    }
    let kind = classify_stackable(delim)?;

    match kind {
        StackDelimKind::Brace { .. } | StackDelimKind::Group { .. } => {
            make_glyph_stack_delim(kind, total_height, options)
        }
        StackDelimKind::Bracket { .. }
        | StackDelimKind::Paren { .. }
        | StackDelimKind::LFloor
        | StackDelimKind::RFloor
        | StackDelimKind::LCeil
        | StackDelimKind::RCeil => make_tall_delim(kind, total_height, options),
    }
}
