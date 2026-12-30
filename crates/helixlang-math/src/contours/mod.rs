//! Size and position built-in mathematical contours.
mod data;
use crate::node::Arrow;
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

/// Move a contour from its local vertical origin to the box baseline.
pub(crate) fn shift_y(commands: Vec<PathCommand>, dy: f64) -> Vec<PathCommand> {
    commands
        .into_iter()
        .map(|cmd| cmd.map_points(|x, y| (x, y + dy)))
        .collect()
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
        .map(|cmd| cmd.map_points(|x, y| (x * 0.001, y * 0.001)))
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
    raw.iter()
        .map(|c| c.map_points(|x, y| (x * sx, y * sy)))
        .collect()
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

type Contour = &'static [PathCommand];

/// Which parts of the source contours survive horizontal stretching.
enum Parts {
    Left(Contour),
    Right(Contour),
    Pair(Contour, Contour),
    Brace(Contour, Contour, Contour),
}

pub(crate) struct Stretch {
    pub min_width: f64,
    height: f64,
    parts: Parts,
}

/// Minimum width in em, height in design units and contours from KaTeX.
pub(crate) fn stretch(label: &str) -> Option<Stretch> {
    use Parts::*;
    let (min_width, height, parts) = match label.trim_start_matches('\\') {
        "overrightarrow" | "underrightarrow" => (0.888, 522.0, Right(RIGHTARROW)),
        "overleftarrow" | "underleftarrow" => (0.888, 522.0, Left(LEFTARROW)),
        "Overrightarrow" => (0.888, 560.0, Right(DOUBLERIGHTARROW)),
        "overleftharpoon" => return Some(arrow(Arrow::LeftHarpoonUp)),
        "overrightharpoon" => return Some(arrow(Arrow::RightHarpoonUp)),
        "overleftrightarrow" | "underleftrightarrow" => {
            (0.888, 522.0, Pair(LEFTARROW, RIGHTARROW))
        }
        "overlinesegment" | "underlinesegment" => {
            (0.888, 522.0, Pair(LEFTLINESEGMENT, RIGHTLINESEGMENT))
        }
        "overgroup" => (0.888, 342.0, Pair(LEFTGROUP, RIGHTGROUP)),
        "undergroup" => (0.888, 342.0, Pair(LEFTGROUPUNDER, RIGHTGROUPUNDER)),
        "overbrace" => (1.6, 548.0, Brace(LEFTBRACE, MIDBRACE, RIGHTBRACE)),
        "underbrace" => (
            1.6,
            548.0,
            Brace(LEFTBRACEUNDER, MIDBRACEUNDER, RIGHTBRACEUNDER),
        ),
        "overbracket" => (1.6, 440.0, Pair(LEFTBRACKETOVER, RIGHTBRACKETOVER)),
        "underbracket" => (1.6, 410.0, Pair(LEFTBRACKETUNDER, RIGHTBRACKETUNDER)),
        _ => return None,
    };
    Some(Stretch {
        min_width,
        height,
        parts,
    })
}

/// Arrow shapes have already been resolved by the input language.
pub(crate) fn arrow(kind: Arrow) -> Stretch {
    use Parts::*;
    let (min_width, height, parts) = match kind {
        Arrow::Right => (1.469, 522.0, Right(RIGHTARROW)),
        Arrow::Left => (1.469, 522.0, Left(LEFTARROW)),
        Arrow::Both => (1.75, 522.0, Pair(LEFTARROW, RIGHTARROW)),
        Arrow::DoubleRight => (1.526, 560.0, Right(DOUBLERIGHTARROW)),
        Arrow::DoubleLeft => (1.526, 560.0, Left(DOUBLELEFTARROW)),
        Arrow::DoubleBoth => (1.75, 560.0, Pair(DOUBLELEFTARROW, DOUBLERIGHTARROW)),
        Arrow::LeftHarpoonUp => (0.888, 522.0, Left(LEFTHARPOON)),
        Arrow::LeftHarpoonDown => (0.888, 522.0, Left(LEFTHARPOONDOWN)),
        Arrow::RightHarpoonUp => (0.888, 522.0, Right(RIGHTHARPOON)),
        Arrow::RightHarpoonDown => (0.888, 522.0, Right(RIGHTHARPOONDOWN)),
        Arrow::Equal => (0.888, 334.0, Left(LONGEQUAL)),
        Arrow::TwoHeadLeft => (0.888, 334.0, Left(TWOHEADLEFTARROW)),
        Arrow::TwoHeadRight => (0.888, 334.0, Right(TWOHEADRIGHTARROW)),
        Arrow::RightLeftHarpoons => {
            (1.75, 716.0, Pair(LEFTHARPOONDOWNPLUS, RIGHTHARPOONPLUS))
        }
        Arrow::LeftRightHarpoons => {
            (1.75, 716.0, Pair(LEFTHARPOONPLUS, RIGHTHARPOONDOWNPLUS))
        }
        Arrow::RightEquilibrium => (
            1.75,
            716.0,
            Pair(BARABOVESHORTLEFTHARPOON, RIGHTHARPOONABOVESHORTBAR),
        ),
        Arrow::LeftEquilibrium => (
            1.75,
            716.0,
            Pair(SHORTBARABOVELEFTHARPOON, SHORTRIGHTHARPOONABOVEBAR),
        ),
        Arrow::HookLeft => (1.08, 522.0, Pair(LEFTARROW, RIGHTHOOK)),
        Arrow::HookRight => (1.08, 522.0, Pair(LEFTHOOK, RIGHTARROW)),
        Arrow::MapsTo => (1.5, 522.0, Pair(LEFTMAPSTO, RIGHTARROW)),
        Arrow::ToFrom => (1.75, 528.0, Pair(LEFTTOFROM, RIGHTTOFROM)),
        Arrow::RightLeft => (1.75, 901.0, Pair(BARABOVELEFTARROW, RIGHTARROWABOVEBAR)),
    };
    Stretch {
        min_width,
        height,
        parts,
    }
}

impl Stretch {
    /// Center the contour on the math axis and clip each part to its span.
    pub fn fit(&self, width: f64) -> (Vec<PathCommand>, f64) {
        const UNIT: f64 = 1. / 1000.;
        let height = self.height * UNIT;
        let right_shift = width - 400_000. * UNIT;
        let mid = width / 2.;
        let piece = |path: Contour, shift, from, to| {
            let commands: Vec<_> = path
                .iter()
                .map(|cmd| {
                    cmd.map_points(|x, y| {
                        (x * UNIT + shift, (y - self.height / 2.) * UNIT)
                    })
                })
                .collect();
            clip_path_to_rect(&commands, from, to, -height / 2., height / 2.)
        };
        let commands = match self.parts {
            Parts::Left(path) => piece(path, 0., 0., width),
            Parts::Right(path) => piece(path, right_shift, 0., width),
            Parts::Pair(left, right) => {
                // Clip both shafts at the midpoint so opposite
                // windings cannot cancel at the bar or the arrowhead.
                let mut out = piece(left, 0., 0., mid);
                out.extend(piece(right, right_shift, mid, width));
                out
            }
            Parts::Brace(left, center, right) => {
                // KaTeX overlaps each outer quarter with the middle by 0.1%.
                let mut out = piece(left, 0., 0., width * 0.251);
                out.extend(piece(
                    center,
                    mid - 200_000. * UNIT,
                    width * 0.25,
                    width * 0.75,
                ));
                out.extend(piece(right, right_shift, width * (1. - 0.251), width));
                out
            }
        };
        (commands, height)
    }
}
