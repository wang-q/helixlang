use super::{
    Keys, RADIAL_NAMES, SHADOW_SCALE, color_of, dash_names, named_dash, paint_of,
    radial_fading, shading_of, tile_of, width_of,
};
use crate::ast::{Coord, Diag, Value};
use crate::compile::fmt_num;
use crate::ir::{
    Arrow, Cap, Dash, Fading, FillRule, Join, Paint, Rgba, Side, Style, TipFill, Tips,
};
use crate::{palette, tips};

fn style_paint(style: &mut Style, keys: &mut Keys, diags: &mut Vec<Diag>) {
    if let Some(k) = keys.take("stroke")
        && let Some(c) = color_of(&k, diags)
    {
        style.stroke = c;
    }
    // `fill=` and `pattern=` answer one question — what covers this shape — so
    // they are read together and the first one written wins, the way every key
    // here treats a repeat; a style's keys are spliced in after the statement's
    // own, so a statement's paint overrides the style's.
    let mut paint = keys.marks(&["fill", "pattern"]).into_iter();
    // `fill=none` written out loud, so that a `shading=` in the same sentence
    // is refused instead of quietly filling a face that was just taken away.
    let mut bare = false;
    if let Some(k) = paint.next() {
        if k.name == "fill" {
            if let Some(c) = paint_of(&k, diags) {
                bare = c.is_none();
                style.fill = c;
            }
        } else if let Some(tile) = tile_of(&k, diags) {
            style.fill = Some(Paint::Pattern {
                tile,
                // TikZ's `pattern color` starts out black; here it starts out
                // as the ink a statement that writes none of its own gets, or a
                // pattern on the dark background would be invisible.
                color: palette::text(),
            });
        }
    }
    if let Some(k) = keys.take("patterncolor") {
        // TikZ stores the colour and hands it to the pattern when the options
        // run, so it does not matter which side of `pattern=` it is written on;
        // here both orders land in the same place for the same reason.
        match color_of(&k, diags) {
            Some(Some(c)) => match &mut style.fill {
                Some(Paint::Pattern { tile, .. }) if tile.backdrop().is_some() => {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "This tile has its own color (the library's `inherently colored` tiles), so `patterncolor=` cannot change it; use `dots` or `bricks` for a single-color pattern"
                            .to_string(),
                    });
                }
                Some(Paint::Pattern { color, .. }) => *color = c,
                _ => diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`patterncolor=` sets a pattern color, so this statement must have `pattern=`"
                        .to_string(),
                }),
            },
            Some(None) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`patterncolor=` requires a color; for no pattern, write `fill=none`".to_string(),
            }),
            // `color_of` has already said what is wrong with the value.
            None => {}
        }
    }
    if let Some(k) = keys.take("shading") {
        shading_of(&k, style, bare, diags);
    }
    if let Some(k) = keys.take("shadeangle") {
        // TikZ's `shading angle` turns the shading, not the shape. It only
        // means something under a gradient that has a direction, so a solid
        // fill, and a ramp that runs outwards, are refused rather than left
        // looking set.
        match k.value {
            Some(Value::Num(n)) => match &mut style.fill {
                Some(Paint::Shade { angle, .. }) => *angle = n as f32,
                Some(Paint::Radial { .. } | Paint::Ball(_)) => diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg:
                        "`shadeangle=` describes the direction of a linear shade: a radial shade is the same in every direction and has none to turn"
                            .to_string(),
                }),
                _ => diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`shadeangle=` requires a gradient `fill=`: it says which way this shade runs"
                        .to_string(),
                }),
            },
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`shadeangle=` requires an angle in degrees; 90 runs from left to right".to_string(),
            }),
        }
    }
    if let Some(k) = keys.take("double")
        && let Some(c) = color_of(&k, diags)
    {
        style.double = c;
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
                    msg: "`fillrule=` requires `nonzero` or `evenodd`".to_string(),
                });
                FillRule::NonZero
            }
        };
    }
    // A width is a number of pixels or one of TikZ's seven names. The names
    // exist because 0.4pt and 1.2pt are the two ends of a range nobody wants to
    // remember; here they are kept as names that resolve through `PT`, so a
    // figure that says `width=thick` and a figure that says `width=1.68695`
    // draw the same line.
    if let Some(k) = keys.take("width")
        && let Some(w) = width_of(&k, diags)
    {
        style.width = w;
    }
    // The core has two ways of being said: its own thickness, or the distance
    // between the centres of the two lines, which TikZ calls `double distance
    // between line centers`. They are one number apart — the centre distance
    // holds the core plus one border — so both at once is a contradiction, not
    // an order of precedence.
    let core_key = keys.take("core");
    let centers_key = keys.take("centers");
    let both = core_key.is_some() && centers_key.is_some();
    if both {
        let line = core_key.as_ref().map(|k| k.line).unwrap_or(0);
        diags.push(Diag {
            line,
            col: 1,
            msg: "`core=` and `centers=` are two ways to write the same thickness; write only one"
                .to_string(),
        });
    }
    if let Some(k) = core_key.filter(|_| !both) {
        // TikZ's `double distance` is the thickness of the second pass, not the
        // gap between the two lines, so it is a width and it only means
        // anything under a doubled stroke. Saying it without `double=` would
        // otherwise change nothing at all.
        match k.value {
            Some(Value::Num(n)) if n >= 0.0 => {
                if style.double.is_some() {
                    style.core = Some(n as f32);
                } else {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`core=` requires `double=`: it is the width of the core between the two lines"
                            .to_string(),
                    });
                }
            }
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`core=` requires a number not less than 0".to_string(),
            }),
        }
    }
    if let Some(k) = centers_key.filter(|_| !both) {
        // `double distance between line centers` counts from the middle of one
        // line to the middle of the other (`pgfmanual-en-tikz-actions.tex:563`).
        // A centre distance holds one border and the core, so the core is it
        // minus the width; the first pass is `2 * width + core`, which is the
        // manual's `width + distance`.
        match k.value {
            Some(Value::Num(_)) if style.double.is_none() => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`centers=` requires `double=`: it is the distance between the centers of the two lines".to_string(),
            }),
            Some(Value::Num(n)) if (n as f32) <= style.width => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "`centers=` is the center distance between the two lines and must exceed the line width {}: subtracting the line width leaves only {}",
                    fmt_num(style.width),
                    fmt_num(n as f32 - style.width)
                ),
            }),
            Some(Value::Num(n)) => style.core = Some(n as f32 - style.width),
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`centers=` requires a number: the distance between the centers of the two lines".to_string(),
            }),
        }
    }
    // A pattern is a list of lengths, on and off in turn, or one of TikZ's
    // thirteen names. `solid` is a name for having no pattern at all, which is
    // why it comes back as the inner `None`. The named patterns that begin with
    // a dot measure their dots by the line width, so this has to be read after
    // `width=` — the same order the `centers=` block depends on, and for the
    // same reason: one key is written in terms of another.
    if let Some(k) = keys.take("dash") {
        let (line, col) = (k.line, k.col);
        let mut bad = false;
        match k.value {
            Some(Value::Pair(a, b)) => match Dash::of(&[a, b]) {
                Some(p) => style.dash = Some(p),
                None => bad = true,
            },
            // `(2, 3, 4, 4)`: three or more numbers in parentheses come in as a
            // list, and two as a coordinate, which is the same two numbers.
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
                Some(p) => style.dash = p,
                None => {
                    diags.push(Diag {
                        line,
                        col,
                        msg: format!(
                            "Unknown `dash={s}`: write a list of lengths or one of {}",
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
                msg: "`dash=` requires `length,gap`, an even number of lengths in parentheses (`(2, 1, 4, 1)`, alternating drawn and blank), or a name: `dashed` is `3pt` and `3pt`"
                    .to_string(),
            });
        }
    }
    if let Some(n) = keys.num("dashphase", diags) {
        style.dashphase = n;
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
                msg: "`dashexpand` is a bare flag and takes no value".to_string(),
            });
        }
        match style.dash {
            Some(d) if d.parts().len() == 2 => style.dashexpand = true,
            Some(_) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg:
                    "`dashexpand` only works for a pattern with one drawn and one blank segment: it rewrites the pattern as those two segments, and the second drawn segment of `dash=(20, 10, 4, 10)` would be swallowed"
                        .to_string(),
            }),
            None => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`dashexpand` requires `dash=`: it says how the gaps of that pattern are divided"
                    .to_string(),
            }),
        }
    }
}

fn style_heads(style: &mut Style, keys: &mut Keys, diags: &mut Vec<Diag>) {
    if let Some(k) = keys.take("arrow") {
        match k.value {
            Some(Value::Str(ref spec)) => {
                match tips::read(spec, style.width, style.core) {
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
                }
            }
            Some(Value::Ident(ref s)) => {
                style.arrow = match s.as_str() {
                    "start" => Arrow::Start,
                    "end" => Arrow::End,
                    "both" => Arrow::Both,
                    "none" => Arrow::No,
                    _ => {
                        diags.push(Diag {
                            line: k.line,
                            col: k.col,
                            msg: format!(
                                "Unknown `arrow={s}`: use `start`, `end`, `both`, `none`, or a quoted arrow style (`arrow=\"-Stealth\"`)"
                            ),
                        });
                        Arrow::No
                    }
                }
            }
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`arrow=` requires `start`, `end`, `both`, `none`, or a quoted arrow style (`arrow=\"-Stealth\"`)"
                        .to_string(),
                });
                style.arrow = Arrow::No;
            }
        };
        // `fill=pgffillcolor` hands the tips the path's own fill, so a fill that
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
                    "`fill=pgffillcolor` requires a solid path `fill=`: a gradient has a different color everywhere and cannot give a tip one color"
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
                            "Unknown `tips={s}`: use `true`, `proper`, `never`, or `false`. TikZ's `on draw` and `on proper draw` are the first two; tips here are already drawn on strokes"
                        ),
                    });
                    Tips::Always
                }
            },
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`tips=` requires one word: `true`, `proper`, `never`, or `false`"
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
                    msg: "`cap=` requires `butt`, `rect`, or `round`".to_string(),
                });
                Cap::Butt
            }
        };
    }
    if let Some(k) = keys.take("join") {
        style.join = match k.value {
            Some(Value::Ident(ref s)) if s == "miter" => Join::Miter,
            Some(Value::Ident(ref s)) if s == "round" => Join::Round,
            Some(Value::Ident(ref s)) if s == "bevel" => Join::Bevel,
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`join=` requires `miter`, `round`, or `bevel`".to_string(),
                });
                Join::Miter
            }
        };
    }
    if let Some(k) = keys.take("miterlimit") {
        // TikZ's `miter limit`, initially 10: how far a spike may run past the
        // vertex, in multiples of the line width, before the join turns into a
        // bevel. SVG measures the same ratio, but its own floor is 1 and its
        // own default 4, so this number is always written out under `miter`.
        match k.value {
            Some(Value::Num(n)) if n >= 1.0 => {
                if style.join == Join::Miter {
                    style.miterlimit = n as f32;
                } else {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`miterlimit=` is meaningful only with `join=miter`".to_string(),
                    });
                }
            }
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`miterlimit=` requires a number not less than 1; SVG's limit starts at 1".to_string(),
            }),
        }
    }
    // `zigzag` is TikZ's `decorate, decoration=zigzag` without the two keys it
    // takes to say it: the path is walked with the decoration's own starting
    // numbers, 10pt of segment and 2.5pt of amplitude. Everything the flag
    // changes is geometry, so it is read here and applied in `push`.
}

fn style_effects(style: &mut Style, keys: &mut Keys, diags: &mut Vec<Diag>) {
    if keys.flag("zigzag", diags) {
        style.zigzag = true;
    }
    // `shadow` is TikZ's `circular drop shadow`, and `shadowscale=` the one key
    // of it worth writing: the copy is otherwise the style's own numbers
    // (`libraries/tikzlibraryshadows.code.tex:69-81`). Both are read together so
    // that either order is the same statement, the way `pattern` and
    // `patterncolor` are.
    let scale_key = keys.take("shadowscale");
    let mut scale = None;
    let mut bad = false;
    if let Some(k) = &scale_key {
        match k.value {
            Some(Value::Num(n)) if (n as f32) > 0.0 => scale = Some(n as f32),
            Some(Value::Num(_)) => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`shadowscale=` requires a positive number: how much larger the shadow is than the original".to_string(),
                });
                bad = true;
            }
            _ => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`shadowscale=` requires a number: how much larger the shadow is than the original".to_string(),
                });
                bad = true;
            }
        }
    }
    let wants = keys.flag("shadow", diags);
    if wants {
        style.shadow = Some(scale.unwrap_or(SHADOW_SCALE));
    } else if let Some(k) = scale_key.filter(|_| !bad) {
        // TikZ keeps `shadow scale` as a value the style reads when it runs, so
        // writing it alone leaves the path unshadowed and says nothing. Here it
        // is refused: a number that changes no drawing is a mistake.
        diags.push(Diag {
            line: k.line,
            col: k.col,
            msg: "`shadowscale=` requires `shadow`: it only says how much larger the shadow is than the original".to_string(),
        });
    }
    // `fading=` is TikZ's `path fading`: the four straight names of the fadings
    // library, the four circular ones, or `none`; `fadingangle=` is its `fading
    // angle`. Both are read here and both are refused where they would change
    // nothing: a ramp needs a shape to be fitted over, and an angle needs a
    // straight ramp to turn.
    let angle_key = keys.take("fadingangle");
    let mut angle = 0.0;
    let mut angle_ok = false;
    if let Some(k) = &angle_key {
        match k.value {
            Some(Value::Num(n)) => {
                angle = n as f32;
                angle_ok = true;
            }
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`fadingangle=` requires an angle in degrees, measured counterclockwise like `rotate=`"
                    .to_string(),
            }),
        }
    }
    match keys.take("fading") {
        Some(k) => match k.value {
            Some(Value::Ident(ref word)) if word == "none" => {
                if let Some(k) = angle_key.filter(|_| angle_ok) {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`fadingangle=` only applies to a directional `fading=`: `none` has no fade to rotate"
                            .to_string(),
                    });
                }
            }
            Some(Value::Ident(ref word)) => {
                if let Some(side) = Side::of(word) {
                    style.fading = Some(Fading::Side { side, angle });
                } else {
                    diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: format!(
                            "Unknown `fading={word}`; the four directions are `south`, `north`, `east`, `west` (that side fades), and the four radial names must be quoted and match the library name: {}; `none` means no fade",
                            RADIAL_NAMES.join("、")
                        ),
                    });
                }
            }
            // The circular names of the fadings library hold spaces and end in
            // a number, so they are written the way the library spells them,
            // inside quotes — the same treatment an arrow style gets.
            Some(Value::Str(ref name)) => match radial_fading(name) {
                Some(fade) => {
                    // A circular ramp is fitted to the box's two half-axes; a
                    // turned one would want another ellipse, and no example
                    // asks for it, so the key is refused instead of ignored.
                    if let Some(k) = angle_key.filter(|_| angle_ok) {
                        diags.push(Diag {
                            line: k.line,
                            col: k.col,
                            msg: "`fadingangle=` only turns the linear ramp written with the four direction words; a radial fading fills the box's inscribed ellipse and has no turn here"
                                .to_string(),
                        });
                    }
                    style.fading = Some(fade);
                }
                None => diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "Unknown `fading=\"{name}\"`; the four radial names are {}",
                        RADIAL_NAMES.join("、")
                    ),
                }),
            },
            _ => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`fading=` requires a name: a bare word `south`, `north`, `east`, `west`, or `none`, or one of the four radial names quoted as the library spells them (\"circle with fuzzy edge 15 percent\", \"fuzzy ring 15 percent\")"
                    .to_string(),
            }),
        },
        None => {
            if let Some(k) = angle_key.filter(|_| angle_ok) {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: "`fadingangle=` requires `fading=`: it only says which way that fade turns"
                        .to_string(),
                });
            }
        }
    }
    if let Some(k) = keys.take("opacity") {
        if let Some(Value::Num(n)) = k.value {
            let a = n.clamp(0.0, 1.0) as f32;
            if let Some(c) = style.stroke {
                style.stroke = Some(Rgba::with_alpha(c.r, c.g, c.b, c.a * a));
            }
            if let Some(c) = style.double {
                style.double = Some(Rgba::with_alpha(c.r, c.g, c.b, c.a * a));
            }
            if let Some(p) = style.fill {
                style.fill = Some(p.fade(a));
            }
        } else {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`opacity=` requires a number between 0 and 1".to_string(),
            });
        }
    }
}
