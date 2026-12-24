//! Drawing modifiers use ordinary host calls. A flag has just the implicit
//! receiver. A modifier with two arguments stores them together in an array.

use super::{
    Graphic, Key, RangeInclusive, Text, Value, ast, coordinates, entry, eval, kind,
    pairs, slots,
};
use crate::syntax::parse::diagnostic::MAX_NESTING_DEPTH;

pub(super) fn key_name(name: &str) -> &str {
    ast::MODIFIER_NAMES
        .iter()
        .find_map(|&(word, key)| (word == name).then_some(key))
        .unwrap_or(name)
}

fn flag(key: &str) -> bool {
    matches!(
        key,
        "absolute"
            | "along"
            | "autorotate"
            | "categorical"
            | "close"
            | "coil"
            | "cull"
            | "dashexpand"
            | "dot"
            | "draw"
            | "fit"
            | "floating"
            | "grid"
            | "inline"
            | "logarithmic"
            | "matrix"
            | "merge"
            | "sloped"
            | "square"
            | "stacked"
            | "upsidedown"
            | "zigzag"
    )
}

fn optional_second(key: &str) -> bool {
    matches!(
        key,
        "pattern"
            | "shading"
            | "fading"
            | "double"
            | "dash"
            | "join"
            | "support"
            | "gap"
    )
}

pub(super) fn arity(name: &str) -> Option<RangeInclusive<usize>> {
    if name == "draw" {
        return None;
    }
    let key = key_name(name);
    Some(match key {
        "bg" | "wave" | "tips" | "shadow" | "snake" => 1..=2,
        _ if optional_second(key) => 2..=3,
        _ if flag(key) => 1..=1,
        _ if crate::KEY_NAMES.contains(&key) => 2..=2,
        _ => return None,
    })
}

// Singleton keys can be replaced in place. Preserve cross-key order for
// annotations, series and projected objects, including interleaved kinds.
fn repeated(owner: &str, key: &str) -> bool {
    matches!(key, "label" | "pin" | "mark" | "collapse" | "branch" | "p")
        || (owner == "chart" && matches!(key, "line" | "scatter" | "bar" | "histogram"))
        || (owner == "project" && matches!(key, "line" | "point" | "face" | "text"))
}

impl<'a> Graphic<'a> {
    pub(super) fn set(&mut self, name: &'a str, args: &[Value]) -> Result<(), String> {
        let key = key_name(name);
        let value = match args {
            // TikZ's circular drop shadow (tikzlibraryshadows.code.tex:73).
            [] if key == "shadow" => Value::Float(1.1),
            [] if key == "snake" => Value::Float(0.),
            [] if key == "bg" => Text("bg".into()),
            [] if flag(key) || matches!(key, "wave" | "tips") => Value::Bool(true),
            [v] if !flag(key) => v.clone(),
            [first, _]
                if key == "dash" && !matches!(first, Text(_) | Value::List(_)) =>
            {
                return Err(
                    "`dash` requires a pattern such as `[4,2]` before its phase.".into(),
                );
            }
            [first, second] if optional_second(key) => {
                Value::List([first.clone(), second.clone()].into())
            }
            _ => return Err(format!("Invalid arguments for `{name}`")),
        };
        if super::required(self.kind)?.contains(&key) {
            self.fields.insert(key, value);
            return self.check_position();
        }
        option(self.kind, key, &value, 0, 0, 0)?;
        if repeated(self.kind, key) {
            let mut items = match self.fields.remove("items") {
                Some(Value::List(list)) => list.to_vec(),
                None => vec![],
                _ => return Err("Expected an array of drawing options".into()),
            };
            items.push(entry(key, value));
            self.fields.insert("items", Value::List(items.into()));
        } else {
            match key {
                "fill" => {
                    self.fields.remove("pattern");
                }
                "pattern" => {
                    self.fields.remove("fill");
                }
                _ => {}
            }
            self.fields.insert(key, value);
        }
        Ok(())
    }

    pub(super) fn keys(&self, line: u32, col: u32) -> Result<Vec<Key>, String> {
        self.options(line, col, 0)
    }

    fn options(&self, line: u32, col: u32, depth: usize) -> Result<Vec<Key>, String> {
        if depth > MAX_NESTING_DEPTH {
            return Err(format!(
                "Drawing options nested more than {MAX_NESTING_DEPTH} levels deep"
            ));
        }
        let skip = super::required(self.kind)?;
        let mut keys = vec![];
        for (&key, value) in &self.fields {
            if skip.contains(&key) {
                continue;
            }
            if key == "items" {
                for pair in pairs(value)? {
                    let (name, v) = pair?;
                    if !repeated(self.kind, name) {
                        return Err(format!(
                            "Unexpected repeated option `{name}` on `{}`",
                            self.kind
                        ));
                    }
                    keys.push(option(self.kind, name, v, line, col, depth)?);
                }
            } else if repeated(self.kind, key) {
                // Sorting singleton fields would reorder these relative to `items`.
                return Err(format!(
                    "Store `{key}` on `{}` in `items` as a [name,value] pair.",
                    self.kind
                ));
            } else {
                keys.push(option(self.kind, key, value, line, col, depth)?);
            }
        }
        Ok(keys)
    }
}

// An unpositioned text or math call is an options record. Validate records
// from the host just like records returned by those calls.
pub(super) fn content(
    value: &Value,
    line: u32,
    col: u32,
    depth: usize,
) -> Result<(Key, Vec<Key>), String> {
    if let Text(s) = value {
        return Ok((
            Key {
                name: "text".into(),
                value: Some(ast::Value::Str(s.to_string())),
                line,
                col,
            },
            vec![],
        ));
    }
    if kind(value) != Some("options") {
        return Err("Expected a `text` or `math` value without a position.".into());
    }
    let mut keys = Graphic::read(value)?.options(line, col, depth)?;
    let body = match (
        super::take_key(&mut keys, "text"),
        super::take_key(&mut keys, "math"),
    ) {
        (Some(body), None) | (None, Some(body)) => body,
        _ => return Err("Expected exactly one of `text` and `math`.".into()),
    };
    if !matches!(body.value, Some(ast::Value::Str(_))) {
        return Err(format!("`{}` requires a string.", body.name));
    }
    Ok((body, keys))
}

// Position belongs to the annotation. The content can be reused elsewhere.
fn placed_content(
    key: &str,
    value: &Value,
    line: u32,
    col: u32,
    depth: usize,
) -> Result<ast::Value, String> {
    let (at, value) = match value {
        Value::List(items) if key != "split" && kind(value).is_none() => {
            let [at, body] = items.as_slice() else {
                return Err(format!(
                    "`{key}` requires [position,text] or [position,math(...)]."
                ));
            };
            let at = match at {
                Text(word) => ast::Value::Ident(word.to_string()),
                v if v.as_f64().is_some() => ast::Value::Num(eval::number(v)?),
                _ => {
                    return Err(format!(
                        "`{key}` requires an angle or anchor name as its first item."
                    ));
                }
            };
            (Some(at), body)
        }
        _ => (None, value),
    };
    let (body, mut opts) = content(value, line, col, depth).map_err(|why| {
        if key == "split" {
            format!("Invalid `split_node` content. {why}")
        } else {
            format!("`{key}` requires text, math or [position,text] such as `[\"north\",\"A\"]`. {why}")
        }
    })?;
    if key == "split"
        && let Some(k) = opts
            .iter()
            .find(|k| !matches!(k.name.as_str(), "size" | "cut" | "face" | "color"))
    {
        return Err(format!(
            "`split_node` does not accept `{}` on its lower part.",
            ast::modifier_name(&k.name)
        ));
    }
    opts.insert(0, body);
    let content = ast::Value::Keys(opts);
    Ok(match at {
        Some(at) => ast::Value::Beside(Box::new(at), Box::new(content)),
        None => content,
    })
}

fn number_or_pair(key: &str, value: &Value) -> Result<ast::Value, String> {
    if value.as_f64().is_some() {
        let n = eval::number(value)?;
        coordinates::narrow(n)?;
        return Ok(ast::Value::Num(n));
    }
    let (a, b) = coordinates::pair(value)
        .map_err(|why| format!("`{key}` requires a number or a numeric pair. {why}"))?;
    Ok(ast::Value::Coord(ast::Coord::Abs(a, b)))
}

// Validate both direct calls and arrays supplied by the host.
fn arguments(key: &str, value: &Value) -> Result<ast::Value, String> {
    let Value::List(items) = value else {
        return slots::option_value(key, value.clone());
    };
    // A flat dash array and an RGBA color are single arguments.
    if (key == "dash" && !matches!(items.first(), Some(Text(_) | Value::List(_))))
        || (key == "double" && items.len() != 2)
    {
        return slots::option_value(key, value.clone());
    }
    let name = ast::modifier_name(key);
    let [first, second] = items.as_slice() else {
        return Err(format!("`{name}` requires a value or a pair of arguments."));
    };
    let first = slots::option_value(key, first.clone())?;
    let second = match key {
        "pattern" => ast::Value::Color(
            eval::ink(second)
                .map_err(|why| format!("Invalid `pattern` color. {why}"))?,
        ),
        "shading" | "fading" => {
            let angle = eval::number(second).map_err(|why| {
                format!("`{name}` requires a numeric angle in degrees. {why}")
            })?;
            ast::Value::Num(angle)
        }
        _ => {
            let n = eval::number(second).map_err(|why| {
                format!("`{name}` requires a numeric second argument. {why}")
            })?;
            match key {
                "double" if n < 0. => {
                    return Err("`double` width cannot be negative.".into());
                }
                "join" if n < 1. => {
                    return Err("The `line_join` miter limit must be at least 1.".into());
                }
                "gap" if n < 0. => {
                    return Err("The vertical `gap` cannot be negative.".into());
                }
                "support" if !(0.0..=1.0).contains(&n) => {
                    return Err("The `support` position must be between 0 and 1.".into());
                }
                _ => {}
            }
            ast::Value::Num(n)
        }
    };
    Ok(ast::Value::Args(Box::new(first), Box::new(second)))
}

fn option(
    owner: &str,
    key: &str,
    value: &Value,
    line: u32,
    col: u32,
    depth: usize,
) -> Result<Key, String> {
    if !crate::KEY_NAMES.contains(&key) {
        let name = match key {
            "lower" => "lower_text",
            "segment-length" => "segment_length",
            _ => key,
        };
        let mut message = format!("Unknown drawing field `{key}`");
        if let Some(hint) = eval::replacement(name) {
            message.push_str(". ");
            message.push_str(hint);
        }
        return Err(message);
    }
    let label = matches!(owner, "text" | "math");
    let val = match key {
        _ if flag(key) || (key == "wave" && matches!(value, Value::Bool(true))) => {
            if !matches!(value, Value::Bool(true)) {
                return Err(format!("`{key}` is a flag and takes no argument"));
            }
            None
        }
        _ if optional_second(key) => Some(arguments(key, value)?),
        "label" | "pin" | "split" => {
            Some(placed_content(key, value, line, col, depth + 1)?)
        }
        "angle" if matches!(owner, "arc" | "wedge") => {
            let (start, end) = coordinates::pair(value).map_err(|_| {
                format!("`{owner}` requires `angle([start,end])` with two numbers.")
            })?;
            Some(ast::Value::Coord(ast::Coord::Abs(start, end)))
        }
        "angle" if matches!(owner, "bend" | "arm") => Some(number_or_pair(key, value)?),
        "r" if matches!(owner, "paths" | "wedge" | "options") => {
            Some(number_or_pair(key, value)?)
        }
        "looseness" => Some(number_or_pair(key, value)?),
        "aspect" => {
            let n = eval::number(value).map_err(|_| "`aspect` requires a number.")?;
            if !(0.0..=1.0).contains(&n) {
                return Err(format!("`aspect` must be in `0..=1`. Found {n}."));
            }
            coordinates::narrow(n)?;
            Some(ast::Value::Num(n))
        }
        "shadow" => {
            let scale =
                eval::number(value).map_err(|_| "`shadow` requires a number.")?;
            if (scale as f32) <= 0. {
                return Err("`shadow` requires a positive number.".into());
            }
            Some(ast::Value::Num(scale))
        }
        "amplitude" if owner == "brace" => {
            let n = eval::number(value)
                .map_err(|_| "`amplitude` on a brace requires a number.")?;
            if coordinates::narrow(n)? == 0. {
                return Err("`brace` requires a nonzero `amplitude`.".into());
            }
            Some(ast::Value::Num(n))
        }
        "opacity" if label => {
            return Err("Text and math do not accept `opacity`. Set transparency with `color(alpha('warm',0.4))`.".into());
        }
        "size" | "inset" if label => {
            let n = eval::number(value)?;
            if key == "size" && n < 0. {
                return Err("Text size cannot be negative".into());
            }
            Some(ast::Value::Num(n))
        }
        "take" if !matches!(value,Text(s) if ast::dir_of(s).is_some()) => {
            return Err(
                "`take_side` requires `above`, `below`, `left`, or `right`.".into()
            );
        }
        "bbox" => {
            if owner != "options" {
                return Err(
                    "Use `bbox` in `page options() | bbox([[0,0],[120,80]]);`.".into()
                );
            }
            let message = "`bbox` requires two corner coordinates.";
            let Value::List(pair) = value else {
                return Err(message.into());
            };
            let [a, b] = pair.as_slice() else {
                return Err(message.into());
            };
            Some(ast::Value::Corners(Box::new([
                coordinates::position(a)?,
                coordinates::position(b)?,
            ])))
        }
        "spacing" => {
            if !matches!(owner, "group" | "usepic" | "options") {
                return Err(
                    "`spacing` sets the default `beside` distance on a group.".into()
                );
            }
            let walk = coordinates::distance(value)
                .map_err(|msg| format!("Invalid `spacing` value. {msg}"))?;
            let (x, y) = walk.pair();
            if x < 0. || y < 0. {
                return Err("`spacing` cannot be negative.".into());
            }
            Some(ast::Value::Walk(walk))
        }
        "step" if owner == "grid" => {
            let step = slots::option_value(key, value.clone())?;
            if !matches!(
                step,
                ast::Value::Num(_) | ast::Value::Coord(ast::Coord::Abs(..))
            ) {
                return Err(super::paths::GRID_STEP.into());
            }
            Some(step)
        }
        "style" if kind(value) != Some("options") => {
            return Err(r#"`style` requires an options value. Use `style(@edge)` for a bound value or `style(options() | stroke("accent"))`."#.into());
        }
        "pinedge" if kind(value) != Some("options") => {
            return Err("`pinedge` requires an options value.".into());
        }
        "anchor" => match value {
            Text(s) if ast::ANCHORS_TEXT.contains(&s.as_str()) => {
                Some(ast::Value::Ident(s.to_string()))
            }
            Text(s) => {
                return Err(format!(
                    "Unknown text anchor `{s}`. Expected one of {}.",
                    ast::ANCHORS_TEXT.join(" ")
                ));
            }
            _ => {
                return Err(format!(
                    "Expected a text anchor from {}",
                    ast::ANCHORS_TEXT.join(" ")
                ));
            }
        },
        "anchors" => {
            let mut anchors = vec![];
            for pair in pairs(value)? {
                let (name, v) = pair?;
                anchors.push(Key {
                    name: name.to_owned(),
                    value: Some(ast::Value::Coord(coordinates::point(v)?)),
                    line,
                    col,
                });
            }
            Some(ast::Value::Keys(anchors))
        }
        "bg" | "color" | "stroke" | "fill" if matches!(value, Text(s) if s.as_str()=="none") =>
        {
            if key == "color" {
                return Err(
                    "Text needs a color. Only its background can be `none`.".into()
                );
            }
            Some(ast::Value::Ident("none".into()))
        }
        "fill" if matches!(value,Value::List(v) if v.len()==2) => {
            Some(slots::option_value(key, value.clone())?)
        }
        "bg" | "color" | "stroke" | "fill" => Some(ast::Value::Color(eval::ink(value)?)),
        "line" | "point" | "face" | "text" | "scatter" | "bar" | "histogram"
        | "x-axis" | "y-axis" | "ticks" | "pinedge" | "decorate" | "branch"
        | "collapse" | "style"
            if kind(value) == Some("options") =>
        {
            Some(ast::Value::Keys(Graphic::read(value)?.options(
                line,
                col,
                depth + 1,
            )?))
        }
        _ => Some(slots::option_value(key, value.clone())?),
    };
    Ok(Key {
        name: key.into(),
        value: val,
        line,
        col,
    })
}
