//! Style keys, and the tables that turn a value into ink.

use super::{Compiler, fmt_num};
use crate::ast::{Coord, Diag, Key, Value, nearest};
use crate::ir::{
    Arrow, Cap, Dash, Fading, FillRule, Join, Paint, Rgba, Side, Style, Tile, TipFill,
    Tips,
};
use crate::{palette, runs, tips, units::PT};

/// The ink a statement takes when it writes none of its own.
///
/// Two kinds, one row each, in one place — `docs/HELIXLANG.md` §2.3 keeps the
/// rule, this keeps the two colours. A statement that outlines something takes
/// `Stroke`, which is TikZ's `\draw`: the verb itself carries a 0.4pt black.
/// `point … dot` is the ink rather than an outline of it, so it takes `Fill`,
/// the way `\fill` does.
///
/// CeTZ keeps the same pair in a table (`ref/cetz-0.5.3/src/styles.typ:3`:
/// `fill: none, stroke: (paint: black, …)`), and `docs/DESIGN.md`「墨」says why
/// this language needs the statement rather than the key to carry it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ink {
    /// A line in the body ink.
    Stroke,
    /// A patch of the body ink.
    Fill,
}

impl Ink {
    pub(super) fn apply(self, style: &mut Style) {
        let ink = palette::text();
        match self {
            Ink::Stroke => style.stroke = Some(ink),
            Ink::Fill => style.fill = Some(Paint::Solid(ink)),
        }
    }
}

pub(super) struct Keys {
    pub(super) items: Vec<Key>,
    /// Whether the statement said anything about ink at all: `stroke=`,
    /// `fill=`, any `style=` reference, or the words a shape holds
    /// (`text=` / `math=`, which draws itself).
    ///
    /// Read once, when the list is built, because resolving the keys takes them
    /// out: by the time the style exists, the evidence is gone. It decides one
    /// thing — whether the statement's default ink applies
    /// (`docs/HELIXLANG.md` §2.3, 默认墨).
    pub(super) wrote_ink: bool,
}

/// Splits `name@opacity` in two; a bare name carries no opacity.
pub(super) fn split_alpha(name: &str) -> (&str, Option<&str>) {
    match name.split_once('@') {
        Some((base, spec)) => (base, Some(spec)),
        None => (name, None),
    }
}

pub(super) fn color_of(k: &Key, diags: &mut Vec<Diag>) -> Option<Option<Rgba>> {
    match &k.value {
        Some(Value::Color(c)) => Some(Some(*c)),
        Some(Value::Ident(name)) => {
            if name == "none" {
                return Some(None);
            }
            ink_named(name, k.line, diags).map(Some)
        }
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("Key `{}` requires a color", k.name),
            });
            None
        }
    }
}

/// One end of a shade: a colour literal or a palette word, never `none`.
///
/// `fill=none` means "no face at all"; a shade with one end missing is not a
/// fainter shade, it is a question the figure did not answer, so it is refused
/// rather than guessed.
pub(super) fn shade_end(v: &Value, k: &Key, diags: &mut Vec<Diag>) -> Option<Rgba> {
    match v {
        Value::Color(c) => Some(*c),
        Value::Ident(name) if name == "none" => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "Both ends of a gradient must be colors, not `none`".into(),
            });
            None
        }
        Value::Ident(name) => ink_named(name, k.line, diags),
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "Both sides of `..` must be colors".into(),
            });
            None
        }
    }
}

/// `fill=` is a paint: one colour, or two ends joined by `..`.
pub(super) fn paint_of(k: &Key, diags: &mut Vec<Diag>) -> Option<Option<Paint>> {
    if let Some(Value::Range(top, bottom)) = &k.value {
        let top = shade_end(top, k, diags)?;
        let bottom = shade_end(bottom, k, diags)?;
        // The direction is `shadeangle=`'s business, read after this key;
        // straight down is the way a shade runs when nothing says otherwise.
        return Some(Some(Paint::Shade {
            top,
            bottom,
            angle: 0.0,
        }));
    }
    color_of(k, diags).map(|c| c.map(Paint::Solid))
}

/// The tile `pattern=` names.
///
/// Five of the library's tiles, and no more: those five are what the manual's own
/// examples pave a shape with, and a tile nobody has drawn against would be a
/// shape made up here rather than read (`docs/DESIGN.md`「图案」). A name outside
/// them is an error rather than an empty pavement, because a pattern that
/// silently drew nothing would look like a shape that was never filled.
pub(super) fn tile_of(k: &Key, diags: &mut Vec<Diag>) -> Option<Tile> {
    let name = match &k.value {
        Some(Value::Ident(name)) => name.as_str(),
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`pattern=` requires a name: `dots`, `fivepointed-stars`, `bricks`, `horizontal-lines-light-blue`, or `crosshatch-dots-light-steel-blue`"
                    .to_string(),
            });
            return None;
        }
    };
    let tile = match name {
        "dots" => Tile::Dots,
        "fivepointed-stars" => Tile::Stars,
        "bricks" => Tile::Bricks,
        // The library's two inherently coloured tiles, whose own pictures paint
        // a backdrop as well as their marks.
        "horizontal-lines-light-blue" => Tile::LinesLightBlue,
        "crosshatch-dots-light-steel-blue" => Tile::DotsLightSteelBlue,
        "none" => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "For no pattern, leave the key out; to leave this face empty, write `fill=none`"
                    .to_string(),
            });
            return None;
        }
        // The names are also what a typo is measured against, so a near miss gets
        // the same "did you mean" a colour name does.
        _ => {
            let names = [
                "dots",
                "fivepointed-stars",
                "bricks",
                "horizontal-lines-light-blue",
                "crosshatch-dots-light-steel-blue",
            ];
            let hint = nearest(name, &names)
                .map(|n| format!(" (did you mean `{n}`?)"))
                .unwrap_or_default();
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "No pattern named `{name}`{hint}: the supported names are `dots`, `fivepointed-stars`, `bricks`, `horizontal-lines-light-blue`, and `crosshatch-dots-light-steel-blue`"
                ),
            });
            return None;
        }
    };
    Some(tile)
}

/// `shading=` picks how the fill's colours sweep: `axis` is the straight ramp
/// `fill=a..b` already draws, `radial` runs the same two colours from the middle
/// of the box outwards, and `ball` lights one colour from one corner.
///
/// The colours stay `fill=`'s business — one face, one answer — so this key
/// rewrites the paint it finds rather than carrying colours of its own. Written
/// alone, each ramp falls back to the one PGF ships (`tikz.code.tex:628-650`:
/// grey to white from the top, grey in the middle out to white, and a blue
/// ball), which is what lets `shading=` mean "shade this shape" the way TikZ's
/// own key does without a second set of colour keys.
pub(super) fn shading_of(k: &Key, style: &mut Style, bare: bool, diags: &mut Vec<Diag>) {
    let name = match &k.value {
        Some(Value::Ident(name)) => name.as_str(),
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`shading=` requires a name: `axis`, `radial`, or `ball`"
                    .to_string(),
            });
            return;
        }
    };
    if bare {
        diags.push(Diag {
            line: k.line,
            col: k.col,
            msg: "`shading=` requires a face: `fill=none` in the same statement removed it".to_string(),
        });
        return;
    }
    let two_colours = |what: &str| {
        format!(
            "`shading={what}` requires a two-color `fill=a..b`: {what} takes one color at each end"
        )
    };
    match name {
        "axis" => match style.fill {
            None => {
                style.fill = Some(Paint::Shade {
                    top: SHADE_GREY,
                    bottom: SHADE_WHITE,
                    angle: 0.0,
                });
            }
            // The two colours of `fill=a..b` are already this ramp; the word only
            // names it, which is what TikZ writes when it means the default one.
            Some(Paint::Shade { .. }) => {}
            Some(_) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: two_colours("axis"),
            }),
        },
        "radial" => match style.fill {
            None => {
                style.fill = Some(Paint::Radial {
                    center: SHADE_GREY,
                    edge: SHADE_WHITE,
                });
            }
            Some(Paint::Shade { top, bottom, .. }) => {
                style.fill = Some(Paint::Radial {
                    center: top,
                    edge: bottom,
                });
            }
            Some(_) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: two_colours("radial"),
            }),
        },
        "ball" => match style.fill {
            None => style.fill = Some(Paint::Ball(SHADE_BLUE)),
            Some(Paint::Solid(c)) => style.fill = Some(Paint::Ball(c)),
            Some(_) => diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`shading=ball` requires a single-color `fill=`: all five stops are derived from it"
                    .to_string(),
            }),
        },
        _ => {
            let names = ["axis", "radial", "ball"];
            let hint = nearest(name, &names)
                .map(|n| format!(" (did you mean `{n}`?)"))
                .unwrap_or_default();
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "No shading named `{name}`{hint}: only `axis`, `radial`, and `ball` are supported"
                ),
            });
        }
    }
}

/// The circular names of the fadings library, and where their ramp starts.
///
/// Each is declared with its stops in `bp` over a 25bp disc, and PGF fits that
/// disc onto the box's inscribed ellipse, so a stop's fraction of the way out is
/// the number of `bp` over 25 (`libraries/pgflibraryfadings.code.tex:39-57`).
/// The ring's three stops are `solid`, then the middle of the short gap inwards,
/// then the edge, which is where the writer puts them.
///
/// The spellings are the library's, spaces and all: `fading=` takes them inside
/// quotes because a bare word here has no spaces and no trailing number.
pub(super) fn radial_fading(name: &str) -> Option<Fading> {
    Some(match name {
        "circle with fuzzy edge 10 percent" => Fading::Circle { solid: 0.90 },
        "circle with fuzzy edge 15 percent" => Fading::Circle { solid: 0.85 },
        "circle with fuzzy edge 20 percent" => Fading::Circle { solid: 0.80 },
        "fuzzy ring 15 percent" => Fading::Ring { solid: 0.85 },
        _ => return None,
    })
}

/// The four radial names, as `fading=` wants them and as an error lists them.
pub(super) const RADIAL_NAMES: [&str; 4] = [
    "\"circle with fuzzy edge 10 percent\"",
    "\"circle with fuzzy edge 15 percent\"",
    "\"circle with fuzzy edge 20 percent\"",
    "\"fuzzy ring 15 percent\"",
];

/// One colour by name, with `@alpha` allowed — the reading `color=` gets,
/// factored out for the inks a string may name inside itself.
pub(super) fn ink_named(name: &str, line: u32, diags: &mut Vec<Diag>) -> Option<Rgba> {
    let (base, opacity) = split_alpha(name);
    let Some(c) = palette::get(base) else {
        let hint = nearest(base, &palette::NAMES)
            .map(|n| format!(" (did you mean `{n}`?)"))
            .unwrap_or_default();
        diags.push(Diag {
            line,
            col: 1,
            msg: format!("No color named `{base}`{hint}"),
        });
        return None;
    };
    let Some(spec) = opacity else {
        return Some(c);
    };
    match spec.parse::<f32>() {
        Ok(a) if (0.0..=1.0).contains(&a) => Some(Rgba::with_alpha(c.r, c.g, c.b, a)),
        _ => {
            diags.push(Diag {
                line,
                col: 1,
                msg: format!("`@{spec}` must be an opacity between 0 and 1"),
            });
            None
        }
    }
}

/// How long one tooth of a `zigzag` is, and how far it stands off the path.
///
/// The two numbers PGF declares for every decoration before a library changes
/// them (`pgfmoduledecorations.code.tex:41-42`): 10pt of segment and 2.5pt of
/// amplitude. The manual's figure on page 189 is drawn with them.
pub(super) const ZIGZAG_SEG: f32 = 10.0 * PT;

/// Half the peak-to-peak height of one `zigzag` tooth, in pixels.
pub(super) const ZIGZAG_AMP: f32 = 2.5 * PT;

/// Segment and amplitude of the `snake` decoration on a pin's hairline, in
/// pixels. They are the same two PGF decoration defaults the zigzag uses
/// (`pgfmoduledecorations.code.tex:41-42`); the manual's pin example writes
/// only `pre length=4pt` and leaves these two alone.
pub(super) const SNAKE_SEG: f32 = 10.0 * PT;

pub(super) const SNAKE_AMP: f32 = 2.5 * PT;

/// How much bigger than the shape a `shadow`'s copy is, before `shadowscale=`.
///
/// TikZ's `shadow scale` inside `circular drop shadow`
/// (`libraries/tikzlibraryshadows.code.tex:73`); the manual's one figure on page
/// 189 writes 1.05 over it.
pub(super) const SHADOW_SCALE: f32 = 1.1;

/// What a shadow's copy is filled with: TikZ's `black!50`, which is half of
/// black and half of white (`libraries/tikzlibraryshadows.code.tex:76`).
pub(super) const SHADOW_GREY: Rgba = Rgba::rgb(0.5, 0.5, 0.5);

/// What the style keys a line of type cannot use are asking for, by family.
///
/// Three answers for three different drawings: a pen (`width=`, `dash=`), a
/// face (`fill=`, `pattern=`) and the two ends of a path (`tips=`). A line of
/// type has none of the three — its ink is `color=`, and the patch behind it is
/// `bg=` — so the key has nowhere to land. The rest of the style keys never
/// reach this table: `opacity`, `zigzag`, `shadow`, `fading`, `fadingangle` and
/// `shading` are taken by their own refusals before the style is read, and
/// `arrow` is the one a line of type answers.
const WORD_WANTS: [(&str, &[&str]); 3] = [
    (
        "has no stroke",
        &[
            "stroke",
            "double",
            "core",
            "centers",
            "width",
            "dash",
            "dashphase",
            "dashexpand",
            "cap",
            "join",
            "miterlimit",
        ],
    ),
    (
        "has no face",
        &["fill", "fillrule", "pattern", "patterncolor", "shadeangle"],
    ),
    ("has no path", &["tips"]),
];

/// The colours PGF's three shadings start from, before any `fill=` says
/// otherwise: `gray` at the light end of the axis ramp and at the middle of the
/// radial one, `white` at the other end of both, and the ball's `blue`
/// (`tikz.code.tex:646-650`).
pub(super) const SHADE_GREY: Rgba = Rgba::rgb(0.5, 0.5, 0.5);

pub(super) const SHADE_WHITE: Rgba = Rgba::rgb(1.0, 1.0, 1.0);

pub(super) const SHADE_BLUE: Rgba = Rgba::rgb(0.0, 0.0, 1.0);

/// TikZ's seven named line widths (`tikz.code.tex:1577-1583`), in points.
///
/// A name here is a width, not a style, so it is written `width=thin` instead
/// of `thin`: every option in this language says what it sets. A name that TikZ
/// spells with a space is spelled with a hyphen here, because a space is what
/// separates one key from the next.
pub(super) const WIDTHS: [(&str, f32); 7] = [
    ("ultra-thin", 0.1),
    ("very-thin", 0.2),
    ("thin", 0.4),
    ("semithick", 0.6),
    ("thick", 0.8),
    ("very-thick", 1.2),
    ("ultra-thick", 1.6),
];

pub(super) fn named_width(name: &str) -> Option<f32> {
    WIDTHS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, pt)| pt * PT)
}

pub(super) fn width_names() -> String {
    WIDTHS
        .iter()
        .map(|(n, _)| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// TikZ's named dash patterns (`tikz.code.tex:1584-1601`), as lengths in pixels.
///
/// The patterns that begin with a dot take their "on" length from the line
/// width — `dotted` is `on \pgflinewidth off 2pt` — so the width has to be read
/// before this, which it is: the dash block sits below `width=`. `w` below
/// stands for that width.
///
/// `None` for `solid`, which is the absence of a pattern rather than a pattern
/// of zeroes; `Err` for a word that is not one of the thirteen.
pub(super) fn named_dash(name: &str, w: f32) -> Option<Option<Dash>> {
    let pt = |n: f32| n * PT;
    let parts: Vec<f32> = match name {
        "solid" => return Some(None),
        "dotted" => vec![w, pt(2.0)],
        "densely-dotted" => vec![w, pt(1.0)],
        "loosely-dotted" => vec![w, pt(4.0)],
        "dashed" => vec![pt(3.0), pt(3.0)],
        "densely-dashed" => vec![pt(3.0), pt(2.0)],
        "loosely-dashed" => vec![pt(3.0), pt(6.0)],
        "dash-dot" => vec![pt(3.0), pt(2.0), w, pt(2.0)],
        "densely-dash-dot" => vec![pt(3.0), pt(1.0), w, pt(1.0)],
        "loosely-dash-dot" => vec![pt(3.0), pt(4.0), w, pt(4.0)],
        "dash-dot-dot" => vec![pt(3.0), pt(2.0), w, pt(2.0), w, pt(2.0)],
        "densely-dash-dot-dot" => vec![pt(3.0), pt(1.0), w, pt(1.0), w, pt(1.0)],
        "loosely-dash-dot-dot" => vec![pt(3.0), pt(4.0), w, pt(4.0), w, pt(4.0)],
        _ => return None,
    };
    Dash::of(&parts).map(Some)
}

pub(super) fn dash_names() -> String {
    [
        "solid",
        "dotted",
        "densely-dotted",
        "loosely-dotted",
        "dashed",
        "densely-dashed",
        "loosely-dashed",
        "dash-dot",
        "densely-dash-dot",
        "loosely-dash-dot",
        "dash-dot-dot",
        "densely-dash-dot-dot",
        "loosely-dash-dot-dot",
    ]
    .iter()
    .map(|n| format!("`{n}`"))
    .collect::<Vec<_>>()
    .join(" ")
}

/// `width=`: a number of pixels, or one of TikZ's seven names.
///
/// The names exist because 0.4pt and 1.2pt are the two ends of a range nobody
/// wants to remember; here they are kept as names that resolve through `PT`, so
/// a figure that says `width=thick` and a figure that says `width=1.68695` draw
/// the same line. `None` when the key says neither — the sentence has been said.
pub(super) fn width_of(k: &Key, diags: &mut Vec<Diag>) -> Option<f32> {
    match k.value {
        Some(Value::Num(n)) if n >= 0.0 => Some(n as f32),
        Some(Value::Num(_)) => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`width=` cannot be negative".to_string(),
            });
            None
        }
        Some(Value::Ident(ref s)) => match named_width(s) {
            Some(px) => Some(px),
            None => {
                diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "Unknown `width={s}`: write a number or one of {}",
                        width_names()
                    ),
                });
                None
            }
        },
        _ => {
            diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`width=` requires a number in pixels or a name; `thin` is 0.4pt"
                    .to_string(),
            });
            None
        }
    }
}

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
pub(super) fn apply_style_keys(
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

/// Keys that change a path body's geometry rather than the shared path style.
/// A `paths` statement keeps every body's geometry but draws all of it with one
/// paint and one set of line effects.
const PATH_GEOMETRY_KEYS: [&str; 11] = [
    "size",
    "anchor",
    "fit",
    "pad",
    "shape",
    "corner",
    "borderrotate",
    "startborder",
    "endborder",
    "rotate",
    "wave",
];

impl Compiler<'_> {
    /// One key, read through `style=` chains, without a word about a bad value.
    pub(super) fn num_in(&self, keys: &[Key], name: &str, depth: usize) -> Option<f32> {
        self.key_in(keys, name, depth).and_then(|k| match k.value {
            Some(Value::Num(n)) => Some(n as f32),
            _ => None,
        })
    }

    pub(super) fn pair_in(
        &self,
        keys: &[Key],
        name: &str,
        depth: usize,
    ) -> Option<(f32, f32)> {
        self.key_in(keys, name, depth).and_then(|k| match k.value {
            Some(Value::Num(n)) => Some((n as f32, n as f32)),
            Some(Value::Pair(a, b)) => Some((a, b)),
            Some(Value::Coord(Coord::Abs(a, b))) => Some((a, b)),
            _ => None,
        })
    }

    pub(super) fn ident_in(
        &self,
        keys: &[Key],
        name: &str,
        depth: usize,
    ) -> Option<String> {
        self.key_in(keys, name, depth).and_then(|k| match k.value {
            Some(Value::Ident(word)) => Some(word),
            _ => None,
        })
    }

    /// The first key of this name, here or inside a referenced style.
    ///
    /// A style is spliced in *after* the statement's own keys, so first match
    /// wins in both readers — this one and `Keys::take` — and a statement key
    /// therefore overrides a style's.
    pub(super) fn key_in(&self, keys: &[Key], name: &str, depth: usize) -> Option<Key> {
        if let Some(k) = keys.iter().find(|k| k.name == name) {
            return Some(k.clone());
        }
        if depth > 8 {
            return None;
        }
        let style = keys.iter().find(|key| key.name == "style")?;
        match &style.value {
            Some(Value::Ident(style)) => self
                .lookup_style(style)
                .and_then(|def| self.key_in(def, name, depth + 1)),
            _ => None,
        }
    }

    /// The ink one run wears: its own `[…]{color=ink}`, or the statement's `color=`.
    pub(super) fn ink(
        &mut self,
        run: Option<&runs::Run>,
        color: Rgba,
        line: u32,
    ) -> Option<Rgba> {
        match run.and_then(|r| r.ink.as_deref()) {
            None => Some(color),
            Some(name) => ink_named(name, line, &mut self.diags),
        }
    }

    /// The style of a statement that sets words: `text`, `math` and `row`.
    ///
    /// Such a statement draws ink of its own (`color=`) and, on `text` and
    /// `math`, a patch behind the words (`bg=`). It has no stroke for `width=`
    /// to thicken, no border for `fill=` to cover and no path for a tip to sit
    /// on, so every style key it can write is one it has no reader for. They are
    /// real keys, so `apply_style_keys` would carry them into a `Style` nothing
    /// looks at and they would vanish; this names them instead
    /// (`docs/DESIGN.md`, 不静默降级).
    ///
    /// A key whose value was refused has already said what is wrong with this
    /// statement — naming the key too would be the same mistake twice — so the
    /// sweep runs only when the style itself came out quiet, the rule a `point`
    /// follows.
    pub(super) fn resolve_words(&mut self, keys: &mut Keys, subject: &str) -> Style {
        let written = keys.items.clone();
        let quiet = self.diags.len();
        let mut style = Style::default();
        apply_style_keys(&mut style, keys, &mut self.diags);
        if self.diags.len() == quiet {
            self.no_reader(&written, keys, subject);
        }
        self.report_leftovers(keys);
        style
    }

    /// Names every written key a line of type has no reader for, with what the
    /// key was asking for: a pen, a face, or a path with two ends.
    ///
    /// `left` is what the statement itself did not take: those are unknown names
    /// or keys another statement owns, and [`Compiler::report_leftovers`] has
    /// already answered for them. `arrow` is the one style key a line of type
    /// answers — [`Compiler::no_ends`] speaks for every value but `none`, and
    /// `none` is the honest way to say this line has no ends.
    fn no_reader(&mut self, written: &[Key], left: &Keys, subject: &str) {
        for k in written {
            let name = k.name.as_str();
            if name == "arrow" || left.items.iter().any(|l| l.name == name) {
                continue;
            }
            let why = WORD_WANTS
                .iter()
                .find(|(_, names)| names.contains(&name))
                .map(|(why, _)| *why)
                .unwrap_or("does not use it");
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("{subject} {why}: `{name}` has nowhere to apply"),
            });
        }
    }

    /// The style of a statement that draws something, with the default ink of
    /// its kind filled in when the statement wrote none of its own.
    ///
    /// `docs/HELIXLANG.md` §2.3, 默认墨: a `line` or a `rect` with no ink key is
    /// still a line or a box, and draws in the body ink — TikZ's `\draw`, whose
    /// verb carries the 0.4pt black. `fill=` alone stays a fill with no
    /// outline, which is `\fill`.
    pub(super) fn resolve_ink(&mut self, keys: &mut Keys, kind: Ink) -> Style {
        // The default goes in first, then the keys: `opacity=` fades whatever
        // colour is already there, so a default added afterwards would come out
        // at full strength. With `wrote_ink` false there is no `stroke=` /
        // `fill=` / `style=` / words in the list, so the two cannot collide.
        let mut style = Style::default();
        if !keys.wrote_ink {
            kind.apply(&mut style);
        }
        apply_style_keys(&mut style, keys, &mut self.diags);
        style
    }

    /// Builds a key list, splicing the referenced styles in at the end so this
    /// statement's own keys win: `take` always finds the first match.
    pub(super) fn keys(&mut self, items: Vec<Key>) -> Keys {
        if self.held.is_some() {
            let mut keys = Keys::new(items);
            if let Some(first) = keys
                .items
                .iter()
                .find(|key| !PATH_GEOMETRY_KEYS.contains(&key.name.as_str()))
            {
                self.diags.push(Diag {
                    line: first.line,
                    col: first.col,
                    msg: "A statement inside `paths` writes only shapes, coordinates, and geometry keys: styles go on `paths`, which applies to the whole path"
                        .into(),
                });
                keys.items
                    .retain(|key| PATH_GEOMETRY_KEYS.contains(&key.name.as_str()));
            }
            return keys;
        }
        let mut keys = Keys::new(items);
        self.expand_style(&mut keys, 0);
        keys
    }

    pub(super) fn expand_style(&mut self, keys: &mut Keys, depth: usize) {
        let Some(k) = keys.take("style") else {
            return;
        };
        let Some(Value::Ident(name)) = k.value else {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: "`style=` requires the name of a style".to_string(),
            });
            return;
        };
        if depth > 8 {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("Style `{name}` references itself"),
            });
            return;
        }
        match self.lookup_style(&name).cloned() {
            Some(def) => {
                let mut inner = Keys::new(def);
                self.expand_style(&mut inner, depth + 1);
                while let Some(k) = inner.take("name") {
                    self.diags.push(Diag {
                        line: k.line,
                        col: k.col,
                        msg: "`name=` cannot be written inside `style=`: a name belongs to the statement that uses the style"
                            .into(),
                    });
                }
                keys.items.extend(inner.items);
            }
            None => self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!("No style named `{name}`"),
            }),
        }
    }

    pub(super) fn lookup_style(&self, name: &str) -> Option<&Vec<Key>> {
        self.styles.iter().rev().find_map(|scope| scope.get(name))
    }

    pub(super) fn report_leftovers(&mut self, keys: &Keys) {
        for k in &keys.items {
            // Two different mistakes, two different sentences: a misspelling
            // wants the nearest name, while a real key that this statement does
            // not take wants to be told it is real. Without the split,
            // `line … color=border` answered "未知的键 `color`，是不是 `color`？"
            // -- the hint pointing at the word itself.
            let msg = if KEY_NAMES.contains(&k.name.as_str()) {
                format!("Key `{}` cannot be used on this statement", k.name)
            } else {
                let hint = nearest(&k.name, &KEY_NAMES)
                    .map(|n| format!(" (did you mean `{n}`?)"))
                    .unwrap_or_default();
                format!("Unknown key `{}`{}", k.name, hint)
            };
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg,
            });
        }
    }

    /// Rejects `arrow` on a statement whose shape has no ends. The accepted
    /// shapes are open strokes: `line` and `spline` (not closed), `curve`,
    /// `bend`, `parabola`, `brace` and `arc`.
    /// This is checked after the style is resolved, so an `arrow` inherited
    /// through `style=` is caught too; `line` is this statement's own line even
    /// when the key itself came from the style.
    pub(super) fn no_ends(&mut self, style: &Style, line: u32, subject: &str) {
        if !matches!(style.arrow, Arrow::No) {
            self.diags.push(Diag {
                line,
                col: 1,
                msg: format!("{subject} has no endpoints to draw an arrow"),
            });
        }
    }

    /// Rejects `opacity` where the statement already carries alpha in its
    /// colour: `text`, `math` and `row`. The key is real, so it would otherwise
    /// be resolved into a `Style` the statement never reads and silently vanish.
    pub(super) fn no_opacity(&mut self, keys: &mut Keys, subject: &str) {
        if let Some(k) = keys.take("opacity") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "{subject} has no `opacity`: fade with `color=name@0.4`, or pass an empty string to omit it"
                ),
            });
        }
    }

    /// Rejects `zigzag` on the statements that draw no stroke to walk: a run of
    /// text, a formula, a row of them. The key is real, so it would otherwise
    /// reach a `Style` whose only reader is the geometry and vanish there.
    pub(super) fn no_zigzag(&mut self, keys: &mut Keys, subject: &str) {
        if let Some(k) = keys.take("zigzag") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "{subject} has no path, and `zigzag` changes how a path is walked"
                ),
            });
        }
    }

    /// Rejects `shadow` where there is no shape to cast one.
    ///
    /// The key is real, so a `Style` would carry it away and the geometry would
    /// never ask: a run of text has no box of its own to grow, and a `point`
    /// marks a place rather than drawing a shape.
    pub(super) fn no_shadow(&mut self, keys: &mut Keys, subject: &str) {
        if let Some(k) = keys.take("shadow") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "{subject} has no shape to cast a shadow, and `shadow` is for a copy beneath it"
                ),
            });
        }
    }

    /// Rejects `fading` and `shading` where there is no shape to fit a ramp
    /// over.
    ///
    /// Same argument as [`Compiler::no_shadow`]: the keys are real, so a `Style`
    /// would carry them to an item that draws its ink some other way and the
    /// ramp would be dropped without a word.
    pub(super) fn no_fading(&mut self, keys: &mut Keys, subject: &str) {
        for name in ["fading", "fadingangle"] {
            if let Some(k) = keys.take(name) {
                self.diags.push(Diag {
                    line: k.line,
                    col: k.col,
                    msg: format!(
                        "{subject} has no shape to cover; `fading=` fills this statement's own border"
                    ),
                });
            }
        }
        if let Some(k) = keys.take("shading") {
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "{subject} has no face for a ramp; `shading=` fills this statement's own fill"
                ),
            });
        }
    }

    /// Names the keys a `point`'s ink cannot use, and returns whether it named
    /// any.
    ///
    /// [`Compiler::resolve_ink`] reads every style key it knows into the
    /// `Style`, and a dot's ink is one colour: a pen width, a dash pattern, a
    /// tile or a fill rule is read there and then drawn as nothing, which
    /// leaves the picture quietly different from what was written — the one
    /// thing this compiler never does (`AGENTS.md`, 不静默降级). A key that is
    /// still in the list afterwards is not one of those: it is either a name
    /// this compiler does not know or one this statement has no place for, and
    /// [`Compiler::report_leftovers`] already answers for both.
    ///
    /// `arrow` is left out for [`Compiler::no_ends`] to answer for in its own
    /// words. The return value is for the caller: when a key written as ink
    /// (`pattern=`) has just been named, the dot's missing colour is the same
    /// mistake twice.
    ///
    /// `color=` is not in the list: here it is the ink of the *words* (`text`,
    /// `math`, `row`, a shape's `text=`), and a point has none — its dot is
    /// coloured by `fill=`. TikZ's `color=` is a different key, the current
    /// colour for fill, draw and text (`pgfmanual-en-tikz-actions.tex:99-103`),
    /// and CeTZ has no such key at all: it splits into `fill` and `stroke`.
    pub(super) fn only_colour(
        &mut self,
        written: &[Key],
        left: &Keys,
        subject: &str,
    ) -> bool {
        const INK: [&str; 4] = ["fill", "stroke", "opacity", "arrow"];
        let mut named = false;
        for k in written {
            if INK.contains(&k.name.as_str())
                || left.items.iter().any(|l| l.name == k.name)
            {
                continue;
            }
            named = true;
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "{subject} only takes the ink of a dot: `{}` has nowhere to apply",
                    k.name
                ),
            });
        }
        named
    }

    /// Names the inks written on a `point` that has no `dot`: there is no dot
    /// to colour, and the `Style` those keys were read into is dropped.
    ///
    /// The two references answer a bare point in two ways, and neither of them
    /// is "say nothing, then draw nothing quietly". TikZ's `coordinate` shape
    /// declares no background path, so `\coordinate[fill=red]` is read and then
    /// skipped without a word (`modules/pgfmoduleshapes.code.tex:80-84` is the
    /// skip, `:841-875` the shape — "It is only used to reference a point for
    /// later usage. Nothing is drawn"). CeTZ has no narrow form at all: its
    /// `anchor("p", (1, 1))` takes a name and a position and no style
    /// (`src/draw/grouping.typ:392`), so `fill:` on one does not compile.
    ///
    /// Here the key is real — it is the dot's key — so the third way is open and
    /// it is the one this compiler takes: `fill=` without `dot` is how a
    /// dot gets lost, and `fill=none` is the honest way to say a point has no
    /// ink.
    pub(super) fn no_dot_ink(&mut self, written: &[Key], left: &Keys, subject: &str) {
        for k in written {
            let name = k.name.as_str();
            if !["fill", "stroke", "opacity"].contains(&name)
                || left.items.iter().any(|l| l.name == name)
                || matches!(&k.value, Some(Value::Ident(word)) if word == "none")
            {
                continue;
            }
            self.diags.push(Diag {
                line: k.line,
                col: k.col,
                msg: format!(
                    "{subject} without `dot` has no dot: `{name}` has nowhere to apply"
                ),
            });
        }
    }
}

/// Every key the language accepts, for the "did you mean" hint.
///
/// `report_leftovers` also uses this to tell a real key on the wrong statement
/// ("键 X 不能用在这条语句上") from a typo ("未知的键 X，是不是 Y？"). A key
/// that is accepted somewhere but absent here gets the wrong message and can
/// even pick a bogus neighbour, so the list has to cover every reader, including
/// the ones in `node_in` and the loops that drop shape keys after reading them.
pub const KEY_NAMES: [&str; 138] = [
    "view",
    "distance",
    "near",
    "cull",
    "p",
    "point",
    "x-axis",
    "y-axis",
    "line",
    "scatter",
    "data",
    "x",
    "y",
    "error",
    "legend",
    "ticks",
    "logarithmic",
    "max",
    "grid",
    "step",
    "minor",
    "about",
    "decimals",
    "prefix",
    "suffix",
    "stroke",
    "fill",
    "pattern",
    "patterncolor",
    "shading",
    "width",
    "dash",
    "arrow",
    "tips",
    "cap",
    "join",
    "miterlimit",
    "double",
    "core",
    "centers",
    "shadeangle",
    "fillrule",
    "opacity",
    "anchor",
    "valign",
    "size",
    "color",
    "mono",
    "name",
    "style",
    "at",
    "rotate",
    "borderrotate",
    "startborder",
    "endborder",
    "stop",
    "scale",
    "shape",
    "corner",
    "gap",
    "through",
    "phase",
    "depth",
    "mode",
    "support",
    "supportpos",
    "collapse",
    "branch",
    "inline",
    "display",
    "matrix",
    "rowsep",
    "sloped",
    "along",
    "upsidedown",
    "above",
    "below",
    "pad",
    "fit",
    "bg",
    "inset",
    "text",
    "math",
    "font",
    "format",
    "align",
    "cut",
    "face",
    "textwidth",
    "textheight",
    "textdepth",
    "lower",
    "lowermath",
    "lowerfont",
    "lowercut",
    "lowerface",
    "lowercolor",
    "min",
    "minw",
    "minh",
    "outersep",
    "split",
    "wave",
    "decorate",
    "zigzag",
    "angle",
    "out",
    "in",
    "looseness",
    "outloose",
    "inloose",
    "mindist",
    "take",
    "apex",
    "amp",
    "aspect",
    "bendpos",
    "height",
    "dashphase",
    "dashexpand",
    "clip",
    "label",
    "labelmath",
    "labeldistance",
    "mark",
    "pin",
    "pinmath",
    "pindistance",
    "pinedge",
    "snake",
    "prelength",
    "shorten",
    "shadow",
    "shadowscale",
    "fading",
    "fadingangle",
    "draw",
    "absolute",
];
