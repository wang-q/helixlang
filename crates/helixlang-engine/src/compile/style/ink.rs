use super::{
    Keys, RADIAL_NAMES, color_of, dash_names, named_dash, paint_of, radial_fading,
    shading_of, tile_of, width_of,
};
use crate::ast::{Coord, Diag, Value};
use crate::compile::fmt_num;
use crate::compile::style::KeyExt;
use crate::ir::{
    Arrow, Cap, Dash, Fading, FillRule, Join, Paint, Rgba, Side, Style, Tip, TipFill,
    Tips,
};
use crate::palette;

fn style_paint(style: &mut Style, keys: &mut Keys, diags: &mut Vec<Diag>) {
    if let Some(k) = keys.take("stroke")
        && let Some(c) = color_of(&k, diags)
    {
        style.stroke = c;
    }
    // The last `fill` or `pattern` call survives in each value. After style
    // expansion the local paint comes first, ahead of inherited defaults.
    let mut paint = keys.marks(&["fill", "pattern"]).into_iter();
    // `fill="none"` written out loud, so that a `shading` in the same sentence
    // is refused instead of quietly filling a face that was just taken away.
    let mut bare = false;
    if let Some(k) = paint.next() {
        if k.name == "fill" {
            if let Some(c) = paint_of(&k, diags) {
                bare = c.is_none();
                style.fill = c;
            }
        } else {
            let (k, color) = k.arguments();
            if let Some(tile) = tile_of(&k, diags) {
                let color = match color {
                    None => palette::text(),
                    Some(Value::Color(c)) if tile.backdrop().is_none() => c,
                    _ => {
                        diags.push(Diag {
                            line: k.line,
                            col: k.col,
                            msg: if tile.backdrop().is_some() {
                                "This tile has its own color. Omit the second argument to `pattern`."
                            } else {
                                "The second argument to `pattern` must be a color."
                            }.into(),
                        });
                        palette::text()
                    }
                };
                style.fill = Some(Paint::Pattern { tile, color });
            }
        }
    }
    if let Some((k, angle)) = keys.with_number("shading", diags) {
        shading_of(&k, angle, style, bare, diags);
    }
}

/// Applies the style keys a statement carries, in the order they were written.
///
/// The order matters: it is the order the diagnostics come out in, so the four
/// halves below are called in the same sequence as the keys are read.
pub(in crate::compile) fn apply_style_keys(
    style: &mut Style,
    keys: &mut Keys,
    diags: &mut Vec<Diag>,
) {
    style_paint(style, keys, diags);
    style_line(style, keys, diags);
    style_heads(style, keys, diags);
    style_effects(style, keys, diags);
}

fn style_line(style: &mut Style, keys: &mut Keys, diags: &mut Vec<Diag>) {
    if let Some(k) = keys.take("fillrule") {
        style.fillrule = match k.value {
            Some(Value::Ident(ref s)) if s == "evenodd" => FillRule::EvenOdd,
            Some(Value::Ident(ref s)) if s == "nonzero" => FillRule::NonZero,
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`fillrule` requires `nonzero` or `evenodd`".to_string(),
                });
                FillRule::NonZero
            }
        };
    }
    if let Some(k) = keys.take("width")
        && let Some(w) = width_of(&k, diags)
    {
        style.width = w;
    }
    let centers = keys.take("centers");
    if let Some((k, core)) = keys.with_number("double", diags)
        && let Some(color) = color_of(&k, diags)
    {
        if core.is_some() && color.is_none() {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`double` requires a color when a core width is given.".into(),
            });
        }
        if core.is_some() && centers.is_some() {
            diags.push(Diag {
                line:k.line, col:k.col,
                msg:"The `double` width and `centers` both specify the core thickness. Please write only one.".into(),
            });
        }
        style.double = color;
        style.core = core;
    }
    if let Some(k) = centers {
        // `double distance between line centers` counts from the middle of one
        // line to the middle of the other (`pgfmanual-en-tikz-actions.tex:563`).
        // A centre distance holds one border and the core, so the core is it
        // minus the width; the first pass is `2 * width + core`, which is the
        // manual's `width + distance`.
        match k.value {
            Some(Value::Num(_)) if style.double.is_none() => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`centers` requires `double`: it is the distance between the centers of the two lines".to_string(),
            }),
            Some(Value::Num(n)) if (n as f32) <= style.width => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "`centers` is the center distance between the two lines and must exceed the line width {}: subtracting the line width leaves only {}",
                    fmt_num(style.width),
                    fmt_num(n as f32 - style.width)
                ),
            }),
            Some(Value::Num(n)) => style.core = Some(n as f32 - style.width),
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`centers` requires a number: the distance between the centers of the two lines".to_string(),
            }),
        }
    }
    // A pattern is a list of lengths, on and off in turn, or one of TikZ's
    // thirteen names. `solid` is a name for having no pattern at all, which is
    // why it comes back as the inner `None`. The named patterns that begin with
    // a dot measure their dots by the line width, so this has to be read after
    // `width` — the same order the `centers` block depends on, and for the
    // same reason: one key is written in terms of another.
    if let Some((k, phase)) = keys.with_number("dash", diags) {
        style.dashphase = phase.unwrap_or(0.);
        let (line, col) = (k.line, k.col);
        let mut bad = false;
        match k.value {
            Some(Value::List(ref v)) => match Dash::of(v) {
                Some(p) => style.dash = Some(p),
                None => bad = true,
            },
            Some(Value::Coord(Coord::Abs(a, b))) => match Dash::of(&[a, b]) {
                Some(p) => style.dash = Some(p),
                None => bad = true,
            },
            Some(Value::Ident(ref s)) => match named_dash(s, style.width) {
                // `solid` comes back as `Some(None)`: a name for no pattern.
                Some(None) if phase.is_some() => diags.push(Diag {
                    line,
                    col,
                    msg: "A solid stroke has no dash phase. Use `dash='solid'`.".into(),
                }),
                Some(p) => style.dash = p,
                None => {
                    diags.push(Diag {
                        line,
                        col,
                        msg: format!(
                            "Unknown `dash='{s}'`: write a list of lengths or one of {}",
                            dash_names()
                        ),
                    });
                }
            },
            _ => bad = true,
        }
        if bad {
            diags.push(Diag {
                line,
                col,
                msg: "`dash` requires an array of alternating lengths and gaps such as `[2,1,4,1]` or a name such as `dashed`"
                    .to_string(),
            });
        }
    }
    // `dashexpand` is TikZ's `dash expand off`: the gaps stretch so that the
    // pattern fills the path. The arithmetic wants one on and one off, so a
    // pattern of more parts, or none at all, is refused here rather than
    // quietly drawn as if the key were not there.
    if let Some(k) = keys.take("dashexpand") {
        if k.value.is_some() {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`dashexpand` takes no argument after the receiver".to_string(),
            });
        }
        match style.dash {
            Some(d) if d.parts().len() == 2 => style.dashexpand = true,
            Some(_) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg:
                    "`dashexpand` only works for a pattern with one drawn and one blank segment: it rewrites the pattern as those two segments, and the second drawn segment of `dash=[20,10,4,10]` would be swallowed"
                        .to_string(),
            }),
            None => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`dashexpand` requires `dash`: it says how the gaps of that pattern are divided"
                    .to_string(),
            }),
        }
    }
}

fn style_heads(style: &mut Style, keys: &mut Keys, diags: &mut Vec<Diag>) {
    if let Some(k) = keys.take("arrow") {
        match k.value {
            Some(Value::Tips(ref spec)) => match crate::tips::resolve(spec, style) {
                Ok((arrow, heads)) => {
                    style.arrow = arrow;
                    style.heads = heads;
                }
                Err(msg) => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg,
                    });
                    style.arrow = Arrow::No;
                }
            },
            Some(Value::Ident(ref s)) => {
                style.arrow = match s.as_str() {
                    "start" => Arrow::Start,
                    "end" => Arrow::End,
                    "both" => Arrow::Both,
                    "none" => Arrow::No,
                    _ => unreachable!("validated arrow placement"),
                }
            }
            _ => unreachable!("validated arrow value"),
        };
        // `fill='path'` hands the tips the path's own fill, so a fill that
        // is a ramp has to be refused here: a ramp shows a different colour at
        // every place on the shape, and a tip is one colour.
        if matches!(
            style.fill,
            Some(Paint::Shade { .. } | Paint::Radial { .. } | Paint::Ball(_))
        ) && style
            .heads
            .at(Arrow::Start)
            .iter()
            .chain(style.heads.at(Arrow::End))
            .any(|t| t.fill == TipFill::Path)
        {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg:
                    "`fill='path'` requires a solid path `fill`: a gradient has a different color everywhere and cannot give a tip one color"
                        .to_string(),
            });
        }
    }
    if let Some(k) = keys.take("tips") {
        style.tips = match k.value {
            None => Tips::Always,
            Some(Value::Ident(ref s)) => match s.as_str() {
                "true" => Tips::Always,
                "proper" => Tips::Proper,
                "never" | "false" => Tips::Never,
                _ => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "Unknown `tips='{s}'`: use `true`, `proper`, `never`, or `false`. TikZ's `on draw` and `on proper draw` are the first two; tips here are already drawn on strokes"
                        ),
                    });
                    Tips::Always
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg:
                        "`tips` requires one word: `true`, `proper`, `never`, or `false`"
                            .to_string(),
                });
                Tips::Always
            }
        };
    }
    if let Some(k) = keys.take("cap") {
        style.cap = match k.value {
            Some(Value::Ident(ref s)) if s == "round" => Cap::Round,
            Some(Value::Ident(ref s)) if s == "rect" => Cap::Rect,
            Some(Value::Ident(ref s)) if s == "butt" => Cap::Butt,
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`cap` requires `butt`, `rect`, or `round`".to_string(),
                });
                Cap::Butt
            }
        };
    }
    if let Some((k, limit)) = keys.with_number("join", diags) {
        style.join = match k.value {
            Some(Value::Ident(ref s)) if s == "miter" => Join::Miter,
            Some(Value::Ident(ref s)) if s == "round" => Join::Round,
            Some(Value::Ident(ref s)) if s == "bevel" => Join::Bevel,
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`join` requires `miter`, `round`, or `bevel`".to_string(),
                });
                Join::Miter
            }
        };
        if limit.is_some() && style.join != Join::Miter {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "Only a miter join takes a limit. Use `join=['miter',limit]`."
                    .into(),
            });
        }
        style.miterlimit = limit.unwrap_or_else(|| Style::default().miterlimit);
    }
}

fn style_effects(style: &mut Style, keys: &mut Keys, diags: &mut Vec<Diag>) {
    if keys.flag("zigzag", diags) {
        style.zigzag = true;
    }
    if let Some(scale) = keys.num("shadow", diags) {
        style.shadow = Some(scale);
    }
    if let Some((k, angle)) = keys.with_number("fading", diags) {
        match k.value {
            Some(Value::Ident(ref word)) if word == "none" => {
                if angle.is_some() {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`fading='none'` has no fade to rotate.".into(),
                    });
                }
            }
            Some(Value::Ident(ref word)) => {
                if let Some(side) = Side::of(word) {
                    style.fading = Some(Fading::Side { side, angle: angle.unwrap_or(0.) });
                } else {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "Unknown `fading='{word}'`; the four directions are `south`, `north`, `east`, `west` (that side fades), and the four radial names must be quoted and match the library name: {}; `none` means no fade",
                            RADIAL_NAMES.join("、")
                        ),
                    });
                }
            }
            // The circular names of the fadings library hold spaces and end in
            // a number, so they are written the way the library spells them,
            // inside quotes.
            Some(Value::Str(ref name)) => match radial_fading(name) {
                Some(fade) => {
                    // A circular ramp is fitted to the box's two half-axes; a
                    // turned one would want another ellipse, and no example
                    // asks for it, so the key is refused instead of ignored.
                    if angle.is_some() {
                        diags.push(Diag {
                            line: k.line,
                            col: k.col,
                            msg: "Only a directional `fading` takes an angle."
                                .to_string(),
                        });
                    }
                    style.fading = Some(fade);
                }
                None => diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "Unknown `fading='{name}'`; the four radial names are {}",
                        RADIAL_NAMES.join("、")
                    ),
                }),
            },
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`fading` requires a text name, one of `south`, `north`, `east`, `west`, or `none`, or one of the four radial names quoted as the library spells them (\"circle with fuzzy edge 15 percent\", \"fuzzy ring 15 percent\")"
                    .to_string(),
            }),
        }
    }
    if let Some(a) = keys.num("opacity", diags) {
        let fade = |c: Rgba| Rgba { a: c.a * a, ..c };
        style.stroke = style.stroke.map(fade);
        style.double = style.double.map(fade);
        style.fill = style.fill.map(|p| p.fade(a));

        // Inherited ink and path fills already carry opacity. Without a
        // stroke, even the default triangle needs a place to keep its ink.
        let heads = &mut style.heads;
        let fallback = (style.stroke.is_none() && a != 1.).then(palette::text);
        if fallback.is_some() && heads.is_none() {
            if matches!(style.arrow, Arrow::Start | Arrow::Both) {
                heads.start[0] = Tip::head(style.width);
                heads.nstart = 1;
            }
            if matches!(style.arrow, Arrow::End | Arrow::Both) {
                heads.end[0] = Tip::head(style.width);
                heads.nend = 1;
            }
        }
        for (stack, count) in [
            (&mut heads.start, heads.nstart),
            (&mut heads.end, heads.nend),
        ] {
            // Even a mutable empty slice would allocate the backing array.
            if count == 0 {
                continue;
            }
            for tip in &mut stack[..count] {
                tip.ink = tip.ink.or(fallback).map(fade);
                if let TipFill::Colour(c) = &mut tip.fill {
                    *c = fade(*c);
                }
            }
        }
    }
}
