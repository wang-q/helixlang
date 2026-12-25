//! Arrowhead records use their own named arguments. Keep the evaluated values
//! in the record so a later `with` or a different path can reuse the same tip.

use super::{
    CallError, Graphic, List, Text, Value, ast, coordinates, eval, kind, pair, string,
};
use crate::{
    ir::{Arrow, MAX_TIPS, TipFill, TipKind, TipMode},
    tips::{ArrowSpec, Size, Stop, TipSpec},
};

pub(super) const FIELDS: &[&str] = &[
    "at",
    "stop",
    "length",
    "width",
    "width_ratio",
    "inset",
    "inset_ratio",
    "angle",
    "side",
    "line_width",
    "line_ratio",
    "sep",
    "scale",
    "stroke",
    "fill",
    "cap",
    "join",
    "reversed",
    "harpoon",
    "swap",
    "slant",
    "arc",
    "mode",
    "factor",
];

fn error(key: &str, msg: impl std::fmt::Display) -> CallError {
    CallError {
        key: Some(key.into()),
        msg: format!("Invalid `tip` argument `{key}`. {msg}"),
    }
}

pub(super) fn call<'a>(
    mut tip: Graphic<'a>,
    named: &'a [Value],
) -> Result<Value, CallError> {
    for item in named {
        let (key, value) = pair(item)?;
        tip.fields.insert(key, value.clone());
    }
    specification(&tip)?;
    Ok(tip.value())
}

const EXPECTED: &str = "`arrow` requires 'start', 'end', 'both', 'none', a tip such as `tip('Stealth')` or a nonempty array of tips";

pub(super) fn arrow(value: &Value) -> Result<ast::Value, String> {
    if let Text(name) = value {
        return match name.as_str() {
            "start" | "end" | "both" | "none" => Ok(ast::Value::Ident(name.to_string())),
            _ => Err(EXPECTED.into()),
        };
    }
    let List(items) = value else {
        return Err(EXPECTED.into());
    };
    let values = if kind(value) == Some("tip") {
        std::slice::from_ref(value)
    } else {
        items.as_slice()
    };
    if values.is_empty() {
        return Err(EXPECTED.into());
    }
    if values.len() > 2 * MAX_TIPS {
        return Err(format!("An end can stack at most {MAX_TIPS} arrows"));
    }
    let mut heads = ArrowSpec::default();
    for v in values {
        if kind(v) != Some("tip") {
            return Err(EXPECTED.into());
        }
        let tip = Graphic::read(v)?;
        let (at, spec, stop) = specification(&tip).map_err(|e| e.msg)?;
        heads.push(at, spec, stop)?;
    }
    Ok(ast::Value::Tips(Box::new(heads)))
}

fn number(key: &str, value: &Value) -> Result<f32, CallError> {
    eval::number(value)
        .and_then(coordinates::narrow)
        .map_err(|msg| error(key, msg))
}

fn size(key: &str, v: &Value, ratio: bool) -> Result<Size, CallError> {
    let n = |v| number(key, v);
    let (a, b, c) = match v {
        List(terms) => match terms.as_slice() {
            [a, b] => (n(a)?, n(b)?, 0.),
            [a, b, c] => (n(a)?, n(b)?, n(c)?),
            _ => {
                return Err(error(
                    key,
                    "Expected a number or an array of two or three numbers",
                ));
            }
        },
        _ => {
            let x = n(v)?;
            if x < 0. && !matches!(key, "inset" | "inset_ratio" | "sep") {
                return Err(error(key, "A dimension cannot be negative"));
            }
            if ratio { (0., x, 0.) } else { (x, 0., 0.) }
        }
    };
    Ok(if ratio {
        Size::Length {
            dim: a,
            lf: b,
            lwf: c,
        }
    } else {
        Size::Stroke {
            dim: a,
            lwf: b,
            outer: c,
        }
    })
}

// Validate the complete record, independent of the order of named arguments.
// External association lists go through the same checks as constructor calls.
pub(super) fn specification(
    tip: &Graphic,
) -> Result<(Arrow, TipSpec, Option<Stop>), CallError> {
    let fields = &tip.fields;
    for &key in fields.keys() {
        if key != "shape" && !FIELDS.contains(&key) {
            return Err(error(key, "Unknown arrowhead field"));
        }
    }
    let name = string(&fields["shape"]).map_err(|msg| error("shape", msg))?;
    let kind = kind_of(name)
        .ok_or_else(|| error("shape", format!("Unknown arrowhead shape `{name}`")))?;
    let word = |key: &str| {
        fields
            .get(key)
            .map(string)
            .transpose()
            .map_err(|why| error(key, why))
    };
    let scalar = |key: &str| fields.get(key).map(|v| number(key, v)).transpose();
    let flag = |key: &str| match fields.get(key) {
        None => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(error(key, "Expected a boolean")),
    };
    let dim = |key: &str| fields.get(key).map(|v| size(key, v, false)).transpose();
    let relative = |key: &str, ratio: &str| match fields.get(ratio) {
        Some(_) if fields.contains_key(key) => {
            Err(error(ratio, format!("Cannot be combined with `{key}`")))
        }
        Some(v) => size(ratio, v, true).map(Some),
        None => dim(key),
    };

    let at = match word("at")? {
        None | Some("end") => Arrow::End,
        Some("start") => Arrow::Start,
        Some("both") => Arrow::Both,
        _ => return Err(error("at", "Expected 'start', 'end' or 'both'")),
    };
    let stop = match word("stop")? {
        None => None,
        Some("tip") => Some(Stop::Tip),
        Some("base") => Some(Stop::Base),
        _ => return Err(error("stop", "Expected 'tip' or 'base'")),
    };
    let length = dim("length")?;
    let width = relative("width", "width_ratio")?;
    let angle = scalar("angle")?;
    let side = dim("side")?;
    if let Some(deg) = angle {
        if deg <= 0. || deg >= 180. {
            return Err(error(
                "angle",
                "The apex angle must be greater than 0 and less than 180 degrees",
            ));
        }
        if width.is_some() {
            return Err(error("angle", "Use either an angle or a width"));
        }
        if side.is_some() && length.is_some() {
            return Err(error("side", "Use either `side` or `length` with an angle"));
        }
    } else if side.is_some() {
        return Err(error("side", "A side length requires `angle`"));
    }
    let scale = match fields.get("scale") {
        None => (1., 1.),
        Some(v @ List(_)) => coordinates::pair(v).map_err(|msg| error("scale", msg))?,
        Some(v) => {
            let s = number("scale", v)?;
            (s, s)
        }
    };
    if scale.0 <= 0. || scale.1 <= 0. {
        return Err(error("scale", "Scale factors must be positive"));
    }
    let arc = scalar("arc")?;
    if let Some(deg) = arc {
        if kind != TipKind::Hook {
            return Err(error("arc", "Only Hooks accepts an arc angle"));
        }
        if deg <= 0. || deg > 360. {
            return Err(error(
                "arc",
                "The arc must be greater than 0 and at most 360 degrees",
            ));
        }
    }
    let mode = word("mode")?;
    let factor = scalar("factor")?;
    if factor.is_some() && !matches!(mode, Some("flex" | "flex_full")) {
        return Err(error(
            "factor",
            "Expected `mode='flex'` or `mode='flex_full'`",
        ));
    }
    let mode = match mode {
        None => None,
        Some("quick") => Some(TipMode::Quick),
        Some("flex") => Some(TipMode::Flex(factor.unwrap_or(1.))),
        Some("flex_full") => Some(TipMode::FlexPrime(factor.unwrap_or(1.))),
        Some("bend") => Some(TipMode::Bend),
        _ => {
            return Err(error(
                "mode",
                "Expected 'quick', 'flex', 'flex_full' or 'bend'",
            ));
        }
    };
    let cap = match word("cap")? {
        None => None,
        Some("butt") => Some(false),
        Some("round") => Some(true),
        _ => return Err(error("cap", "Expected 'butt' or 'round'")),
    };
    let join = match word("join")? {
        None => None,
        Some("miter") => Some(false),
        Some("round") => Some(true),
        _ => return Err(error("join", "Expected 'miter' or 'round'")),
    };
    let ink = fields
        .get("stroke")
        .map(eval::ink)
        .transpose()
        .map_err(|why| error("stroke", why))?;
    let fill = match fields.get("fill") {
        None => TipFill::Ink,
        Some(Text(s)) if s.as_str() == "stroke" => TipFill::Ink,
        Some(Text(s)) if s.as_str() == "none" => TipFill::Open,
        Some(Text(s)) if s.as_str() == "path" => TipFill::Path,
        Some(v) => TipFill::Colour(eval::ink(v).map_err(|why| error("fill", why))?),
    };
    let spec = TipSpec {
        kind,
        length,
        width,
        angle,
        side,
        inset: relative("inset", "inset_ratio")?,
        line: relative("line_width", "line_ratio")?,
        sep: dim("sep")?,
        fill,
        ink,
        scale,
        slant: scalar("slant")?.unwrap_or(0.),
        arc,
        reversed: flag("reversed")?,
        harpoon: flag("harpoon")?,
        swap: flag("swap")?,
        cap,
        join,
        mode,
    };
    Ok((at, spec, stop))
}

// Case distinguishes the basic layer's barb (`to`) from the modern
// right arrow (`To`) in the PGF arrow library.
fn kind_of(name: &str) -> Option<TipKind> {
    Some(match name {
        "to" => TipKind::To,
        "To" | "Computer Modern Rightarrow" | "computer modern rightarrow" => {
            TipKind::CmRight
        }
        "Stealth" | "stealth" => TipKind::Stealth,
        "Latex" | "latex" => TipKind::Latex,
        "Triangle" | "triangle" => TipKind::Triangle,
        "Kite" => TipKind::Kite,
        "Bar" | "bar" => TipKind::Bar,
        "Circle" => TipKind::Circle,
        "Bracket" => TipKind::Bracket,
        "Hooks" | "Hook" => TipKind::Hook,
        "Space" => TipKind::Space,
        "Implies" => TipKind::Implies,
        "Classical TikZ Rightarrow" | "classical tikz rightarrow" => {
            TipKind::ClassicalRight
        }
        "Butt Cap" | "butt cap" => TipKind::ButtCap,
        "Round Cap" | "round cap" => TipKind::RoundCap,
        "Triangle Cap" | "triangle cap" => TipKind::TriangleCap,
        "Fast Round" | "fast round" => TipKind::FastRound,
        "Fast Triangle" | "fast triangle" => TipKind::FastTriangle,
        _ => return None,
    })
}
