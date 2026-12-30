//! Size and position built-in mathematical contours.
mod data;
use crate::types::PathCommand;
pub(crate) use data::delimiter;
use data::*;

/// Returns (commands, width, height, fill) for a KaTeX accent, or `None` if unhandled.
///
/// `group_len` is KaTeX’s `groupLength(base)` (`ordgroup.body.length`) for `\\widehat` /
/// `\\widecheck` / `\\widetilde` / `\\utilde` — variant choice uses this, not base width.
pub fn katex_accent_path(
    label: &str,
    base_width_em: f64,
    group_len: usize,
) -> Option<(Vec<PathCommand>, f64, f64, bool)> {
    match label {
        "\\vec" => {
            // KaTeX `svgGeometry.path.vec` (glyph U+20D7) + `svgData.vec` fixed size — not stretched to base width.
            const W_EM: f64 = 0.471;
            const H_EM: f64 = 0.714;
            let cmds = scale_to_em(KATEX_VEC_PATH);
            Some((cmds, W_EM, H_EM, true))
        }
        "\\widehat" | "\\widecheck" => {
            let is_hat = label == "\\widehat";
            let (path, vb_w, vb_h, h_em) = select_hat_check(is_hat, group_len);
            let cmds = fit_nonuniform(path, vb_w, vb_h, base_width_em, h_em);
            Some((cmds, base_width_em, h_em, true))
        }
        "\\widetilde" | "\\utilde" => {
            let (path, vb_w, vb_h, h_em) = select_tilde(group_len);
            let cmds = fit_nonuniform(path, vb_w, vb_h, base_width_em, h_em);
            Some((cmds, base_width_em, h_em, true))
        }
        "\\overgroup" => {
            // KaTeX: viewBoxHeight=342, height=0.342
            let h_em = 0.342;
            let cmds = build_overgroup(base_width_em, h_em, true);
            Some((cmds, base_width_em, h_em, true))
        }
        "\\undergroup" => {
            let h_em = 0.342;
            let cmds = build_overgroup(base_width_em, h_em, false);
            Some((cmds, base_width_em, h_em, true))
        }
        _ => None,
    }
}

/// Returns path commands for KaTeX stretchy arrows. Delegates to `katex_stretchy_path`.
/// Kept for backward compatibility with existing callers.
pub fn katex_stretchy_arrow_path(
    label: &str,
    width_em: f64,
    _height_em: f64,
) -> Option<Vec<PathCommand>> {
    katex_stretchy_path(label, width_em).map(|(cmds, _)| cmds)
}

fn scale_cmd_twohead_uniform(
    cmd: &PathCommand,
    s: f64,
    vb_cy: f64,
    x_shift: f64,
) -> PathCommand {
    match *cmd {
        PathCommand::MoveTo { x, y } => PathCommand::MoveTo {
            x: x * s + x_shift,
            y: (y - vb_cy) * s,
        },
        PathCommand::LineTo { x, y } => PathCommand::LineTo {
            x: x * s + x_shift,
            y: (y - vb_cy) * s,
        },
        PathCommand::CubicTo {
            x1,
            y1,
            x2,
            y2,
            x,
            y,
        } => PathCommand::CubicTo {
            x1: x1 * s + x_shift,
            y1: (y1 - vb_cy) * s,
            x2: x2 * s + x_shift,
            y2: (y2 - vb_cy) * s,
            x: x * s + x_shift,
            y: (y - vb_cy) * s,
        },
        PathCommand::QuadTo { x1, y1, x, y } => PathCommand::QuadTo {
            x1: x1 * s + x_shift,
            y1: (y1 - vb_cy) * s,
            x: x * s + x_shift,
            y: (y - vb_cy) * s,
        },
        PathCommand::Close => PathCommand::Close,
    }
}

/// Clip path to rectangle [x_min, x_max] x [y_min, y_max]. Curves are flattened then clipped.
/// For filled closed contours, the clip boundary edges are implicitly added by emitting
/// LineTo(a) whenever the start of a newly-visible segment doesn't match the current position.
fn clip_path_to_rect(
    commands: &[PathCommand],
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
) -> Vec<PathCommand> {
    let contours = flatten_path_to_contours(commands);
    let mut out = Vec::new();
    for contour in contours {
        if contour.len() < 2 {
            continue;
        }
        let mut need_move = true;
        let mut last_pt: (f64, f64) = (f64::NAN, f64::NAN);

        let n = contour.len();
        // Process all n edges: 0→1, 1→2, …, (n-1)→0 (closing edge).
        for i in 0..n {
            let p0 = contour[i];
            let p1 = contour[(i + 1) % n];
            let segments = clip_segment_to_rect(p0, p1, x_min, x_max, y_min, y_max);
            for (a, b) in segments {
                if need_move {
                    out.push(PathCommand::MoveTo { x: a.0, y: a.1 });
                    need_move = false;
                } else if (a.0 - last_pt.0).abs() > 1e-9
                    || (a.1 - last_pt.1).abs() > 1e-9
                {
                    // Gap due to clipped-away segments: emit the clip-boundary start point
                    // so the contour remains closed and the clip edge is explicitly drawn.
                    out.push(PathCommand::LineTo { x: a.0, y: a.1 });
                }
                out.push(PathCommand::LineTo { x: b.0, y: b.1 });
                last_pt = b;
            }
        }
    }
    out
}

fn flatten_path_to_contours(commands: &[PathCommand]) -> Vec<Vec<(f64, f64)>> {
    let mut contours = Vec::new();
    let mut current = Vec::new();
    let mut last = (0.0_f64, 0.0_f64);
    const N: usize = 16; // steps per curve

    for cmd in commands {
        match *cmd {
            PathCommand::MoveTo { x, y } => {
                if !current.is_empty() {
                    contours.push(std::mem::take(&mut current));
                }
                last = (x, y);
                current.push(last);
            }
            PathCommand::LineTo { x, y } => {
                last = (x, y);
                current.push(last);
            }
            PathCommand::CubicTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                let (x0, y0) = last;
                for k in 1..=N {
                    let t = k as f64 / N as f64;
                    let u = 1.0 - t;
                    let x = u * u * u * x0
                        + 3.0 * u * u * t * x1
                        + 3.0 * u * t * t * x2
                        + t * t * t * x;
                    let y = u * u * u * y0
                        + 3.0 * u * u * t * y1
                        + 3.0 * u * t * t * y2
                        + t * t * t * y;
                    last = (x, y);
                    current.push(last);
                }
            }
            PathCommand::QuadTo { x1, y1, x, y } => {
                let (x0, y0) = last;
                for k in 1..=N {
                    let t = k as f64 / N as f64;
                    let u = 1.0 - t;
                    let x = u * u * x0 + 2.0 * u * t * x1 + t * t * x;
                    let y = u * u * y0 + 2.0 * u * t * y1 + t * t * y;
                    last = (x, y);
                    current.push(last);
                }
            }
            PathCommand::Close => {
                if !current.is_empty() {
                    contours.push(std::mem::take(&mut current));
                }
            }
        }
    }
    if !current.is_empty() {
        contours.push(current);
    }
    contours
}

/// Clip line segment (p0,p1) to rectangle. Returns 0 or 1 segment (as (start,end)) inside the rect.
/// Uses Liang-Barsky.
fn clip_segment_to_rect(
    p0: (f64, f64),
    p1: (f64, f64),
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,
) -> Vec<((f64, f64), (f64, f64))> {
    let (x0, y0) = p0;
    let (x1, y1) = p1;
    let dx = x1 - x0;
    let dy = y1 - y0;
    let mut t0 = 0.0_f64;
    let mut t1 = 1.0_f64;

    let mut clip = |p: f64, q: f64| -> bool {
        if p.abs() < 1e-12 {
            return q >= 0.0;
        }
        let t = q / p;
        if p < 0.0 {
            if t > t1 {
                return false;
            }
            if t > t0 {
                t0 = t;
            }
        } else {
            if t < t0 {
                return false;
            }
            if t < t1 {
                t1 = t;
            }
        }
        true
    };

    if !clip(-dx, x0 - x_min) {
        return vec![];
    }
    if !clip(dx, x_max - x0) {
        return vec![];
    }
    if !clip(-dy, y0 - y_min) {
        return vec![];
    }
    if !clip(dy, y_max - y0) {
        return vec![];
    }

    if t0 >= t1 - 1e-9 {
        return vec![];
    }
    let a = (x0 + t0 * dx, y0 + t0 * dy);
    let b = (x0 + t1 * dx, y0 + t1 * dy);
    vec![(a, b)]
}

pub(crate) fn scale_to_em(cmds: &[PathCommand]) -> Vec<PathCommand> {
    cmds.iter()
        .map(|cmd| scale_cmd_xy(cmd, 0.001, 0.001))
        .collect()
}

/// KaTeX `svgSpan` / `svgGeometry.js`: `imgIndex = [1,1,2,2,3,3][numChars]` for `numChars` ≤ 5;
/// `numChars > 5` uses the fourth (widest/tallest) asset.
fn wide_accent_img_index(group_len: usize) -> usize {
    if group_len > 5 {
        4
    } else {
        [1, 1, 2, 2, 3, 3][group_len]
    }
}

fn select_hat_check(
    is_hat: bool,
    group_len: usize,
) -> (&'static [PathCommand], f64, f64, f64) {
    let img_index = wide_accent_img_index(group_len);
    let prefix = if is_hat { &WIDEHAT } else { &WIDECHECK };
    let vb_w = [0.0, 1062.0, 2364.0, 2364.0, 2364.0][img_index];
    let vb_h = [0.0, 239.0, 300.0, 360.0, 420.0][img_index];
    // KaTeX: `_height = [0, 0.24, 0.3, 0.3, 0.36, 0.42][imgIndex]`; `numChars > 5` forces 0.42.
    let h_em = if group_len > 5 {
        0.42
    } else {
        [0.0, 0.24, 0.3, 0.3, 0.36, 0.42][img_index]
    };
    (prefix[img_index - 1], vb_w, vb_h, h_em)
}

fn select_tilde(group_len: usize) -> (&'static [PathCommand], f64, f64, f64) {
    let img_index = wide_accent_img_index(group_len);
    let vb_w = [0.0, 600.0, 1033.0, 2339.0, 2340.0][img_index];
    let vb_h = [0.0, 260.0, 286.0, 306.0, 312.0][img_index];
    let h_em = if group_len > 5 {
        0.34
    } else {
        [0.0, 0.26, 0.286, 0.3, 0.306, 0.34][img_index]
    };
    (TILDE[img_index - 1], vb_w, vb_h, h_em)
}

/// Fit the outline with independent horizontal and vertical scales.
fn fit_nonuniform(
    raw: &[PathCommand],
    vb_width: f64,
    vb_height: f64,
    target_width_em: f64,
    target_height_em: f64,
) -> Vec<PathCommand> {
    let sx = target_width_em / vb_width;
    let sy = target_height_em / vb_height;
    raw.iter().map(|c| scale_cmd_xy(c, sx, sy)).collect()
}

/// Build the overgroup/undergroup filled path from KaTeX leftgroup/rightgroup data.
fn build_overgroup(width_em: f64, h_em: f64, is_over: bool) -> Vec<PathCommand> {
    // KaTeX overgroup: left half = leftgroup, right half = rightgroup
    // viewBox: 400000 × 342, height = 0.342em
    // We combine both halves into a single filled path.
    //
    // leftgroup outer curve (in viewBox units):
    //   (435, 80) → C(64,80)(168.3,229.4)(21,260) → small curves → (0,257) → V(0,219)
    //   Inner: (0,219) → C(76,61)(257,0)(435,0) → H to right → close
    //
    // rightgroup: mirror at the right end.
    let vb_h = 342.0;
    let sy = h_em / vb_h;

    // KaTeX's curves span 0..435 viewBox units at each end.
    // At 1000:1 scale, 435 units = 0.435em. Keep this natural size.
    // If the target is too narrow, shrink corners proportionally.
    let natural_corner: f64 = 0.435;
    let corner_em = natural_corner.min(width_em / 2.0);
    // cx converts curve x-coordinates (0..435) to em
    let cx = corner_em / 435.0;

    let ly = |y: f64| y * sy;

    if is_over {
        vec![
            // Start at top-left, after corner
            PathCommand::MoveTo {
                x: corner_em,
                y: ly(80.0),
            },
            // Left outer curve down
            PathCommand::CubicTo {
                x1: 64.0 * cx,
                y1: ly(80.0),
                x2: 168.3 * cx,
                y2: ly(229.4),
                x: 21.0 * cx,
                y: ly(260.0),
            },
            PathCommand::CubicTo {
                x1: 15.1 * cx,
                y1: ly(261.2),
                x2: 3.0 * cx,
                y2: ly(260.0),
                x: 3.0 * cx,
                y: ly(260.0),
            },
            PathCommand::CubicTo {
                x1: 1.0 * cx,
                y1: ly(260.0),
                x2: 0.0,
                y2: ly(259.0),
                x: 0.0,
                y: ly(257.0),
            },
            PathCommand::LineTo {
                x: 0.0,
                y: ly(219.0),
            },
            // Left inner curve up
            PathCommand::CubicTo {
                x1: 76.0 * cx,
                y1: ly(61.0),
                x2: 257.0 * cx,
                y2: ly(0.0),
                x: corner_em,
                y: ly(0.0),
            },
            // Bottom flat section
            PathCommand::LineTo {
                x: width_em - corner_em,
                y: ly(0.0),
            },
            // Right inner curve down
            PathCommand::CubicTo {
                x1: width_em - 257.0 * cx,
                y1: ly(0.0),
                x2: width_em - 76.0 * cx,
                y2: ly(61.0),
                x: width_em,
                y: ly(219.0),
            },
            PathCommand::LineTo {
                x: width_em,
                y: ly(257.0),
            },
            // Right outer curves up
            PathCommand::CubicTo {
                x1: width_em,
                y1: ly(259.0),
                x2: width_em - 1.0 * cx,
                y2: ly(260.0),
                x: width_em - 3.0 * cx,
                y: ly(260.0),
            },
            PathCommand::CubicTo {
                x1: width_em - 3.0 * cx,
                y1: ly(260.0),
                x2: width_em - 15.1 * cx,
                y2: ly(261.2),
                x: width_em - 21.0 * cx,
                y: ly(260.0),
            },
            PathCommand::CubicTo {
                x1: width_em - 168.3 * cx,
                y1: ly(229.4),
                x2: width_em - 64.0 * cx,
                y2: ly(80.0),
                x: width_em - corner_em,
                y: ly(80.0),
            },
            PathCommand::Close,
        ]
    } else {
        // undergroup: KaTeX leftgroupunder / rightgroupunder
        // leftgroupunder:
        //   (435, 262) → C(64,262)(168.3,112.6)(21,82) → curves → (0,85) → V(0,123)
        //   Inner: (0,123) → C(76,281)(257,342)(435,342) → H → close
        vec![
            PathCommand::MoveTo {
                x: corner_em,
                y: ly(262.0),
            },
            PathCommand::CubicTo {
                x1: 64.0 * cx,
                y1: ly(262.0),
                x2: 168.3 * cx,
                y2: ly(112.6),
                x: 21.0 * cx,
                y: ly(82.0),
            },
            PathCommand::CubicTo {
                x1: 15.1 * cx,
                y1: ly(80.8),
                x2: 3.0 * cx,
                y2: ly(82.0),
                x: 3.0 * cx,
                y: ly(82.0),
            },
            PathCommand::CubicTo {
                x1: 1.0 * cx,
                y1: ly(82.0),
                x2: 0.0,
                y2: ly(83.0),
                x: 0.0,
                y: ly(85.0),
            },
            PathCommand::LineTo {
                x: 0.0,
                y: ly(123.0),
            },
            PathCommand::CubicTo {
                x1: 76.0 * cx,
                y1: ly(281.0),
                x2: 257.0 * cx,
                y2: ly(342.0),
                x: corner_em,
                y: ly(342.0),
            },
            PathCommand::LineTo {
                x: width_em - corner_em,
                y: ly(342.0),
            },
            PathCommand::CubicTo {
                x1: width_em - 257.0 * cx,
                y1: ly(342.0),
                x2: width_em - 76.0 * cx,
                y2: ly(281.0),
                x: width_em,
                y: ly(123.0),
            },
            PathCommand::LineTo {
                x: width_em,
                y: ly(85.0),
            },
            PathCommand::CubicTo {
                x1: width_em,
                y1: ly(83.0),
                x2: width_em - 1.0 * cx,
                y2: ly(82.0),
                x: width_em - 3.0 * cx,
                y: ly(82.0),
            },
            PathCommand::CubicTo {
                x1: width_em - 3.0 * cx,
                y1: ly(82.0),
                x2: width_em - 15.1 * cx,
                y2: ly(80.8),
                x: width_em - 21.0 * cx,
                y: ly(82.0),
            },
            PathCommand::CubicTo {
                x1: width_em - 168.3 * cx,
                y1: ly(112.6),
                x2: width_em - 64.0 * cx,
                y2: ly(262.0),
                x: width_em - corner_em,
                y: ly(262.0),
            },
            PathCommand::Close,
        ]
    }
}

fn scale_cmd_xy(cmd: &PathCommand, sx: f64, sy: f64) -> PathCommand {
    match *cmd {
        PathCommand::MoveTo { x, y } => PathCommand::MoveTo {
            x: x * sx,
            y: y * sy,
        },
        PathCommand::LineTo { x, y } => PathCommand::LineTo {
            x: x * sx,
            y: y * sy,
        },
        PathCommand::CubicTo {
            x1,
            y1,
            x2,
            y2,
            x,
            y,
        } => PathCommand::CubicTo {
            x1: x1 * sx,
            y1: y1 * sy,
            x2: x2 * sx,
            y2: y2 * sy,
            x: x * sx,
            y: y * sy,
        },
        PathCommand::QuadTo { x1, y1, x, y } => PathCommand::QuadTo {
            x1: x1 * sx,
            y1: y1 * sy,
            x: x * sx,
            y: y * sy,
        },
        PathCommand::Close => PathCommand::Close,
    }
}

struct KatexImageData {
    paths: &'static [&'static str],
    /// KaTeX `katexImagesData` minimum arrow shaft width (em).
    min_width: f64,
    vb_height: f64,
    align: Option<&'static str>,
}

fn katex_image_data(label: &str) -> Option<KatexImageData> {
    let key = label.trim_start_matches('\\');
    match key {
        "overrightarrow" => Some(KatexImageData {
            paths: &["rightarrow"],
            min_width: 0.888,
            vb_height: 522.0,
            align: Some("xMaxYMin"),
        }),
        "overleftarrow" => Some(KatexImageData {
            paths: &["leftarrow"],
            min_width: 0.888,
            vb_height: 522.0,
            align: Some("xMinYMin"),
        }),
        "underrightarrow" => Some(KatexImageData {
            paths: &["rightarrow"],
            min_width: 0.888,
            vb_height: 522.0,
            align: Some("xMaxYMin"),
        }),
        "underleftarrow" => Some(KatexImageData {
            paths: &["leftarrow"],
            min_width: 0.888,
            vb_height: 522.0,
            align: Some("xMinYMin"),
        }),
        "xrightarrow" => Some(KatexImageData {
            paths: &["rightarrow"],
            min_width: 1.469,
            vb_height: 522.0,
            align: Some("xMaxYMin"),
        }),
        // KaTeX `stretchy.js` `katexImagesData`: `\\cdrightarrow` / `\\cdlongequal` use minWidth 3.0em
        // (comment “CD minwwidth2.5pc” — amscd `\minCDarrowwidth`, ~2.5pc ≈ 3em at 10pt).
        "cdrightarrow" => Some(KatexImageData {
            paths: &["rightarrow"],
            min_width: 3.0,
            vb_height: 522.0,
            align: Some("xMaxYMin"),
        }),
        "cdleftarrow" => Some(KatexImageData {
            paths: &["leftarrow"],
            min_width: 3.0,
            vb_height: 522.0,
            align: Some("xMinYMin"),
        }),
        "xleftarrow" => Some(KatexImageData {
            paths: &["leftarrow"],
            min_width: 1.469,
            vb_height: 522.0,
            align: Some("xMinYMin"),
        }),
        "Overrightarrow" => Some(KatexImageData {
            paths: &["doublerightarrow"],
            min_width: 0.888,
            vb_height: 560.0,
            align: Some("xMaxYMin"),
        }),
        "xRightarrow" => Some(KatexImageData {
            paths: &["doublerightarrow"],
            min_width: 1.526,
            vb_height: 560.0,
            align: Some("xMaxYMin"),
        }),
        "xLeftarrow" => Some(KatexImageData {
            paths: &["doubleleftarrow"],
            min_width: 1.526,
            vb_height: 560.0,
            align: Some("xMinYMin"),
        }),
        "overleftharpoon" | "xleftharpoonup" => Some(KatexImageData {
            paths: &["leftharpoon"],
            min_width: 0.888,
            vb_height: 522.0,
            align: Some("xMinYMin"),
        }),
        "xleftharpoondown" => Some(KatexImageData {
            paths: &["leftharpoondown"],
            min_width: 0.888,
            vb_height: 522.0,
            align: Some("xMinYMin"),
        }),
        "overrightharpoon" | "xrightharpoonup" => Some(KatexImageData {
            paths: &["rightharpoon"],
            min_width: 0.888,
            vb_height: 522.0,
            align: Some("xMaxYMin"),
        }),
        "xrightharpoondown" => Some(KatexImageData {
            paths: &["rightharpoondown"],
            min_width: 0.888,
            vb_height: 522.0,
            align: Some("xMaxYMin"),
        }),
        "xlongequal" => Some(KatexImageData {
            paths: &["longequal"],
            min_width: 0.888,
            vb_height: 334.0,
            align: Some("xMinYMin"),
        }),
        "cdlongequal" => Some(KatexImageData {
            paths: &["longequal"],
            min_width: 3.0,
            vb_height: 334.0,
            align: Some("xMinYMin"),
        }),
        "xtwoheadleftarrow" => Some(KatexImageData {
            paths: &["twoheadleftarrow"],
            min_width: 0.888,
            vb_height: 334.0,
            align: Some("xMinYMin"),
        }),
        "xtwoheadrightarrow" => Some(KatexImageData {
            paths: &["twoheadrightarrow"],
            min_width: 0.888,
            vb_height: 334.0,
            align: Some("xMaxYMin"),
        }),
        "overleftrightarrow" => Some(KatexImageData {
            paths: &["leftarrow", "rightarrow"],
            min_width: 0.888,
            vb_height: 522.0,
            align: None,
        }),
        "underleftrightarrow" => Some(KatexImageData {
            paths: &["leftarrow", "rightarrow"],
            min_width: 0.888,
            vb_height: 522.0,
            align: None,
        }),
        "xleftrightarrow" => Some(KatexImageData {
            paths: &["leftarrow", "rightarrow"],
            min_width: 1.75,
            vb_height: 522.0,
            align: None,
        }),
        "xLeftrightarrow" => Some(KatexImageData {
            paths: &["doubleleftarrow", "doublerightarrow"],
            min_width: 1.75,
            vb_height: 560.0,
            align: None,
        }),
        "xrightleftharpoons" => Some(KatexImageData {
            paths: &["leftharpoondownplus", "rightharpoonplus"],
            min_width: 1.75,
            vb_height: 716.0,
            align: None,
        }),
        "xleftrightharpoons" => Some(KatexImageData {
            paths: &["leftharpoonplus", "rightharpoondownplus"],
            min_width: 1.75,
            vb_height: 716.0,
            align: None,
        }),
        "xrightequilibrium" => Some(KatexImageData {
            paths: &["baraboveshortleftharpoon", "rightharpoonaboveshortbar"],
            min_width: 1.75,
            vb_height: 716.0,
            align: None,
        }),
        "xleftequilibrium" => Some(KatexImageData {
            paths: &["shortbaraboveleftharpoon", "shortrightharpoonabovebar"],
            min_width: 1.75,
            vb_height: 716.0,
            align: None,
        }),
        "xhookleftarrow" => Some(KatexImageData {
            paths: &["leftarrow", "righthook"],
            min_width: 1.08,
            vb_height: 522.0,
            align: None,
        }),
        "xhookrightarrow" => Some(KatexImageData {
            paths: &["lefthook", "rightarrow"],
            min_width: 1.08,
            vb_height: 522.0,
            align: None,
        }),
        "overlinesegment" => Some(KatexImageData {
            paths: &["leftlinesegment", "rightlinesegment"],
            min_width: 0.888,
            vb_height: 522.0,
            align: None,
        }),
        "underlinesegment" => Some(KatexImageData {
            paths: &["leftlinesegment", "rightlinesegment"],
            min_width: 0.888,
            vb_height: 522.0,
            align: None,
        }),
        "overgroup" => Some(KatexImageData {
            paths: &["leftgroup", "rightgroup"],
            min_width: 0.888,
            vb_height: 342.0,
            align: None,
        }),
        "undergroup" => Some(KatexImageData {
            paths: &["leftgroupunder", "rightgroupunder"],
            min_width: 0.888,
            vb_height: 342.0,
            align: None,
        }),
        "xmapsto" => Some(KatexImageData {
            paths: &["leftmapsto", "rightarrow"],
            min_width: 1.5,
            vb_height: 522.0,
            align: None,
        }),
        "xtofrom" => Some(KatexImageData {
            paths: &["leftToFrom", "rightToFrom"],
            min_width: 1.75,
            vb_height: 528.0,
            align: None,
        }),
        "xrightleftarrows" => Some(KatexImageData {
            paths: &["baraboveleftarrow", "rightarrowabovebar"],
            min_width: 1.75,
            vb_height: 901.0,
            align: None,
        }),
        // Overbrace/underbrace: KaTeX Size4 glyphs (viewBox 400000×548), same 3-piece horizontal joining as stretchy arrows.
        "overbrace" => Some(KatexImageData {
            paths: &["leftbrace", "midbrace", "rightbrace"],
            min_width: 1.6,
            vb_height: 548.0,
            align: None,
        }),
        "underbrace" => Some(KatexImageData {
            paths: &["leftbraceunder", "midbraceunder", "rightbraceunder"],
            min_width: 1.6,
            vb_height: 548.0,
            align: None,
        }),
        // mathtools `\overbracket` / `\underbracket`: 2-piece KaTeX SVG (same minWidth/height as KaTeX `stretchy.ts`).
        "overbracket" => Some(KatexImageData {
            paths: &["leftbracketover", "rightbracketover"],
            min_width: 1.6,
            vb_height: 440.0,
            align: None,
        }),
        "underbracket" => Some(KatexImageData {
            paths: &["leftbracketunder", "rightbracketunder"],
            min_width: 1.6,
            vb_height: 410.0,
            align: None,
        }),
        _ => None,
    }
}

/// KaTeX [`katexImagesData`](https://github.com/KaTeX/KaTeX/blob/main/src/katexImagesData.js) `minWidth`
/// for `\\xrightarrow`, `\\xleftrightarrow`, mhchem `\\xrightequilibrium`, etc.
pub(crate) fn katex_stretchy_min_width_em(label: &str) -> Option<f64> {
    katex_image_data(label).map(|d| d.min_width)
}

/// Look up the contour data for a named path key.
fn path_for_name(name: &str) -> Option<&'static [PathCommand]> {
    match name {
        "rightarrow" => Some(RIGHTARROW),
        "leftarrow" => Some(LEFTARROW),
        "doubleleftarrow" => Some(DOUBLELEFTARROW),
        "doublerightarrow" => Some(DOUBLERIGHTARROW),
        "leftharpoon" => Some(LEFTHARPOON),
        "leftharpoonplus" => Some(LEFTHARPOONPLUS),
        "leftharpoondown" => Some(LEFTHARPOONDOWN),
        "leftharpoondownplus" => Some(LEFTHARPOONDOWNPLUS),
        "rightharpoon" => Some(RIGHTHARPOON),
        "rightharpoonplus" => Some(RIGHTHARPOONPLUS),
        "rightharpoondown" => Some(RIGHTHARPOONDOWN),
        "rightharpoondownplus" => Some(RIGHTHARPOONDOWNPLUS),
        "baraboveshortleftharpoon" => Some(BARABOVESHORTLEFTHARPOON),
        "rightharpoonaboveshortbar" => Some(RIGHTHARPOONABOVESHORTBAR),
        "shortbaraboveleftharpoon" => Some(SHORTBARABOVELEFTHARPOON),
        "shortrightharpoonabovebar" => Some(SHORTRIGHTHARPOONABOVEBAR),
        "lefthook" => Some(LEFTHOOK),
        "righthook" => Some(RIGHTHOOK),
        "leftbrace" => Some(LEFTBRACE),
        "midbrace" => Some(MIDBRACE),
        "rightbrace" => Some(RIGHTBRACE),
        "leftbraceunder" => Some(LEFTBRACEUNDER),
        "midbraceunder" => Some(MIDBRACEUNDER),
        "rightbraceunder" => Some(RIGHTBRACEUNDER),
        "leftToFrom" => Some(LEFTTOFROM),
        "rightToFrom" => Some(RIGHTTOFROM),
        "baraboveleftarrow" => Some(BARABOVELEFTARROW),
        "rightarrowabovebar" => Some(RIGHTARROWABOVEBAR),
        "longequal" => Some(LONGEQUAL),
        "leftlinesegment" => Some(LEFTLINESEGMENT),
        "rightlinesegment" => Some(RIGHTLINESEGMENT),
        "leftmapsto" => Some(LEFTMAPSTO),
        "twoheadleftarrow" => Some(TWOHEADLEFTARROW),
        "twoheadrightarrow" => Some(TWOHEADRIGHTARROW),
        "leftgroup" => Some(LEFTGROUP),
        "leftgroupunder" => Some(LEFTGROUPUNDER),
        "rightgroup" => Some(RIGHTGROUP),
        "rightgroupunder" => Some(RIGHTGROUPUNDER),
        "leftbracketover" => Some(LEFTBRACKETOVER),
        "rightbracketover" => Some(RIGHTBRACKETOVER),
        "leftbracketunder" => Some(LEFTBRACKETUNDER),
        "rightbracketunder" => Some(RIGHTBRACKETUNDER),
        _ => None,
    }
}

/// Generalized KaTeX stretchy element renderer.
///
/// Returns `(commands, height_em)` where commands are centered at y=0
/// (shaft/midline at y≈0, extending ±height_em/2 above/below), or `None` if
/// the label is not in the lookup table.
pub fn katex_stretchy_path(
    label: &str,
    width_em: f64,
) -> Option<(Vec<PathCommand>, f64)> {
    let data = katex_image_data(label)?;
    let s = 1.0 / 1000.0;
    let height_em = data.vb_height * s;
    let vb_cy = data.vb_height / 2.0;
    let y_min = -height_em / 2.0;
    let y_max = height_em / 2.0;

    let make_cmds = |path_name: &str, x_shift: f64| -> Option<Vec<PathCommand>> {
        let raw = path_for_name(path_name)?;
        Some(
            raw.iter()
                .map(|c| scale_cmd_twohead_uniform(c, s, vb_cy, x_shift))
                .collect(),
        )
    };

    match data.paths.len() {
        1 => {
            let x_shift = if data.align == Some("xMaxYMin") {
                width_em - 400_000.0 * s
            } else {
                0.0
            };
            let cmds = make_cmds(data.paths[0], x_shift)?;
            Some((
                clip_path_to_rect(&cmds, 0.0, width_em, y_min, y_max),
                height_em,
            ))
        }
        2 => {
            let x_r = width_em - 400_000.0 * s;
            let lc = make_cmds(data.paths[0], 0.0)?;
            let rc = make_cmds(data.paths[1], x_r)?;
            let is_xmapsto =
                data.paths[0] == "leftmapsto" && data.paths[1] == "rightarrow";
            let out = if is_xmapsto {
                // xmapsto: draw as one path so the horizontal shaft is guaranteed. KaTeX LEFTMAPSTO
                // has vertical bar at x=0..40 and shaft 40..400000; we draw left bar only, then
                // explicit shaft rect (from KaTeX viewBox 400000×522: y 241–281), then right arrow.
                // Shaft must not extend left of the vertical bar: use shaft_x_end >= left_bar_x_max.
                // Start the shaft slightly left of left_bar_x_max (~1px) so the intersection pixel
                // with the vertical bar is not clipped away by the boundary.
                let left_bar_x_max = 40.0 * s; // 0.04 em, right edge of left vertical bar
                let shaft_overlap = 0.1_f64; // ~1px in em to keep the corner pixel
                let shaft_x_start = (left_bar_x_max - shaft_overlap).max(0.0);
                let shaft_y_top = (241.0 - vb_cy) * s;
                let shaft_y_bot = (281.0 - vb_cy) * s;
                let shaft_x_end = x_r.max(left_bar_x_max);
                let mut cmds = clip_path_to_rect(&lc, 0.0, left_bar_x_max, y_min, y_max);
                if shaft_x_end > shaft_x_start {
                    cmds.push(PathCommand::MoveTo {
                        x: shaft_x_start,
                        y: shaft_y_top,
                    });
                    cmds.push(PathCommand::LineTo {
                        x: shaft_x_end,
                        y: shaft_y_top,
                    });
                    cmds.push(PathCommand::LineTo {
                        x: shaft_x_end,
                        y: shaft_y_bot,
                    });
                    cmds.push(PathCommand::LineTo {
                        x: shaft_x_start,
                        y: shaft_y_bot,
                    });
                    cmds.push(PathCommand::Close);
                }
                cmds.extend(clip_path_to_rect(&rc, 0.0, width_em, y_min, y_max));
                cmds
            } else {
                // Split at the midpoint so each half-arrow's shaft bars don't extend
                // into the opposite arrowhead region.  The left path owns [0, mid]
                // and the right path owns [mid, width_em].  This prevents shaft bar
                // rectangles from covering the opposite arrowhead (e.g. doubleleftarrow
                // shaft bars covering the doublerightarrow arrowhead area).
                let mid = width_em / 2.0;
                let mut cmds = clip_path_to_rect(&lc, 0.0, mid, y_min, y_max);
                cmds.extend(clip_path_to_rect(&rc, mid, width_em, y_min, y_max));
                cmds
            };
            Some((out, height_em))
        }
        3 => {
            let x_m = width_em / 2.0 - 200_000.0 * s;
            let x_r = width_em - 400_000.0 * s;
            let lc = make_cmds(data.paths[0], 0.0)?;
            let mc = make_cmds(data.paths[1], x_m)?;
            let rc = make_cmds(data.paths[2], x_r)?;
            // KaTeX `stretchy.ts` + `katex.scss`: three stacked spans with overflow hidden —
            // `.brace-left` 25.1%, `.brace-center` 50% at left 25%, `.brace-right` 25.1% from the
            // right. Each child SVG is 400em wide with `preserveAspectRatio` slice so only the
            // correct horizontal band shows. Clipping all three to `[0, width]` exposes the
            // middle glyph’s full 400-unit shaft on the entire width → thick bar past the curls.
            let key = label.trim_start_matches('\\');
            let w = width_em;
            let out = if key == "overbrace" || key == "underbrace" {
                let left_max = w * 0.251;
                let center_min = w * 0.25;
                let center_max = w * 0.75;
                let right_min = w * (1.0 - 0.251);
                let mut o = clip_path_to_rect(&lc, 0.0, left_max, y_min, y_max);
                o.extend(clip_path_to_rect(&mc, center_min, center_max, y_min, y_max));
                o.extend(clip_path_to_rect(&rc, right_min, w, y_min, y_max));
                o
            } else {
                let mut o = clip_path_to_rect(&lc, 0.0, w, y_min, y_max);
                o.extend(clip_path_to_rect(&mc, 0.0, w, y_min, y_max));
                o.extend(clip_path_to_rect(&rc, 0.0, w, y_min, y_max));
                o
            };
            Some((out, height_em))
        }
        _ => None,
    }
}
