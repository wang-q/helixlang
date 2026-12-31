//! Named drawing options and ordered annotations, series and projected objects.

use super::{
    Graphic, Key, Text, Value, ast, coordinates, entry, eval, kind, pairs, slots,
};
use crate::syntax::parse::diagnostic::MAX_NESTING_DEPTH;

const EXPECTED_OPTIONS: &str = "Expected an array of drawing options";

fn flag(key: &str) -> bool {
    matches!(
        key,
        "absolute"
            | "along"
            | "autorotate"
            | "axes_only"
            | "categorical"
            | "close"
            | "coil"
            | "cull"
            | "dashexpand"
            | "dot"
            | "outline"
            | "fit"
            | "floating"
            | "grid"
            | "inner"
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
            | "min_step"
    )
}

// Singleton keys can be replaced in place. Preserve cross-key order for
// annotations, series and projected objects, including interleaved kinds.
pub(super) fn repeated(owner: &str, key: &str) -> bool {
    matches!(key, "label" | "pin" | "collapse" | "branch" | "p")
        || (owner == "chart"
            && matches!(
                key,
                "line" | "scatter" | "bar" | "histogram" | "tile" | "area"
            ))
        || (owner == "project" && matches!(key, "line" | "point" | "face" | "text"))
}

// A projected point can be a single field on options. Calls to p() append vertices.
fn ordered_only(owner: &str, key: &str) -> bool {
    repeated(owner, key) && !(owner == "options" && key == "p")
}

pub(super) fn normalize(key: &str, value: &Value) -> Value {
    match (key, value) {
        // TikZ's circular drop shadow (tikzlibraryshadows.code.tex:73).
        ("shadow", Value::Bool(true)) => Value::Float(1.1),
        ("snake", Value::Bool(true)) => Value::Float(0.),
        ("bg", Value::Bool(true)) => Text("bg".into()),
        _ => value.clone(),
    }
}

impl<'a> Graphic<'a> {
    pub(super) fn apply(
        &mut self,
        named: &'a [Value],
        replace: bool,
    ) -> Result<(), super::CallError> {
        for item in named {
            let (key, value) = super::pair(item)?;
            self.set(key, value, replace)
                .map_err(|msg| super::CallError::named(key, msg))?;
        }
        Ok(())
    }

    fn set(&mut self, key: &'a str, v: &Value, replace: bool) -> Result<(), String> {
        if !replace && self.fields.contains_key(key) {
            return Err(format!(
                "Duplicate argument `{key}`. It was already supplied by position."
            ));
        }
        let value = normalize(key, v);
        if super::required(self.kind)?.contains(&key) {
            self.fields.insert(key, value);
            self.check_position()?;
        } else if ordered_only(self.kind, key) {
            return Err(format!("Append `{key}` with a call in the pipeline."));
        } else {
            option(self.kind, key, &value, 0, 0, 0)?;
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

    pub(super) fn append(&mut self, key: &str, value: Value) -> Result<(), String> {
        option(self.kind, key, &value, 0, 0, 0)?;
        let mut items = match self.fields.remove("items") {
            Some(Value::List(list)) => list.to_vec(),
            None => vec![],
            _ => return Err(EXPECTED_OPTIONS.into()),
        };
        items.push(entry(key, value));
        self.fields.insert("items", Value::List(items.into()));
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
        match self.kind {
            "tip" => return Err("A `tip` belongs in a path's `arrow` option.".into()),
            "mark" => return Err("A `mark` belongs in a path's `mark` option.".into()),
            _ => {}
        }
        let skip = super::required(self.kind)?;
        let mut keys = vec![];
        for (&key, value) in &self.fields {
            if skip.contains(&key) || key == "items" {
                continue;
            }
            if ordered_only(self.kind, key) {
                return Err(format!(
                    "Store `{key}` on `{}` in `items` as a [name,value] pair.",
                    self.kind
                ));
            }
            keys.push(option(self.kind, key, value, line, col, depth)?);
        }
        // A named p= is the first vertex, followed by any piped p() calls.
        if let Some(items) = self.fields.get("items") {
            for pair in pairs(items)? {
                let (name, v) = pair?;
                if !repeated(self.kind, name) {
                    return Err(format!(
                        "Unexpected repeated option `{name}` on `{}`",
                        self.kind
                    ));
                }
                keys.push(option(self.kind, name, v, line, col, depth)?);
            }
        }
        Ok(keys)
    }
}

// Unpositioned content is an options record. Validate records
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
    match kind(value) {
        Some("options") => {}
        Some(name @ ("text" | "math" | "chem" | "latex")) => {
            return Err(format!("Expected a `{name}` value without a position."));
        }
        _ => {
            return Err(
                "Expected a `text`, `math`, `chem` or `latex` value without a position."
                    .into(),
            );
        }
    }
    let mut keys = Graphic::read(value)?.options(line, col, depth)?;
    let body = match (
        super::take_key(&mut keys, "text"),
        super::take_key(&mut keys, "math"),
        super::take_key(&mut keys, "chem"),
        super::take_key(&mut keys, "latex"),
    ) {
        (Some(body), None, None, None) | (None, Some(body), None, None) => body,
        (None, None, Some(k), None) => {
            let Some(ast::Value::Str(text)) = k.value else {
                return Err("`chem` requires a string.".into());
            };
            let chemical = crate::chem::equation(&text).map_err(|(_, msg)| msg)?;
            Key {
                name: "math".into(),
                value: Some(ast::Value::Formula(ast::Formula::Chem(chemical.into()))),
                line,
                col,
            }
        }
        (None, None, None, Some(k)) => {
            let Some(ast::Value::Str(text)) = k.value else {
                return Err("`latex` requires a string.".into());
            };
            let fragment = crate::latex::parse(&text).map_err(|(_, msg)| msg)?;
            Key {
                name: "text".into(),
                value: Some(ast::Value::Latex(fragment.into())),
                line,
                col,
            }
        }
        _ => {
            return Err(
                "Expected exactly one of `text`, `math`, `chem` and `latex`.".into(),
            );
        }
    };
    if !matches!(
        body.value,
        Some(ast::Value::Str(_) | ast::Value::Formula(_) | ast::Value::Latex(_))
    ) {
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
                    "`{key}` requires [position,text], [position,math(...)], [position,chem(...)] or [position,latex(...)]."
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
            format!("Invalid `split` content. {why}")
        } else {
            format!("`{key}` requires text, a formula or [position,text] such as `[\"north\",\"A\"]`. {why}")
        }
    })?;
    if key == "split"
        && let Some(k) = opts
            .iter()
            .find(|k| !matches!(k.name.as_str(), "size" | "cut" | "face" | "color"))
    {
        return Err(format!(
            "`split` does not accept `{}` on its lower part.",
            k.name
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
    let [first, second] = items.as_slice() else {
        return Err(format!("`{key}` requires a value or a two-element array."));
    };
    let first = slots::option_value(key, first.clone())?;
    let second = match key {
        "pattern" => ast::Value::Color(
            eval::ink(second)
                .map_err(|why| format!("Invalid `pattern` color. {why}"))?,
        ),
        "shading" | "fading" => {
            let angle = eval::number(second).map_err(|why| {
                format!("`{key}` requires a numeric angle in degrees. {why}")
            })?;
            ast::Value::Num(angle)
        }
        _ => {
            let n = eval::number(second).map_err(|why| {
                format!("`{key}` requires a numeric second element. {why}")
            })?;
            match key {
                "double" if n < 0. => {
                    return Err("`double` width cannot be negative.".into());
                }
                "join" if n < 1. => {
                    return Err("The `join` miter limit must be at least 1.".into());
                }
                "gap" | "min_step" if n < 0. => {
                    return Err(format!("The vertical `{key}` cannot be negative."));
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

pub(super) fn option(
    owner: &str,
    key: &str,
    value: &Value,
    line: u32,
    col: u32,
    depth: usize,
) -> Result<Key, String> {
    // Inline formulas and fragments are record fields, not shape options.
    if owner == "options" && matches!(key, "chem" | "latex") {
        let Text(text) = value else {
            return Err(format!("`{key}` requires a string."));
        };
        return Ok(Key {
            name: key.into(),
            value: Some(ast::Value::Str(text.to_string())),
            line,
            col,
        });
    }
    if !super::NAMED_OPTIONS.contains(&key) && !repeated(owner, key) {
        return Err(format!("Unknown drawing field `{key}`"));
    }
    let label = matches!(owner, "text" | "math" | "chem" | "latex");
    let val = match key {
        "categorical" if matches!(value, Value::List(_)) => {
            Some(slots::option_value(key, value.clone())?)
        }
        _ if flag(key) => match value {
            Value::Bool(true) => None,
            Value::Bool(false) => Some(ast::Value::Disabled),
            _ => return Err(format!("`{key}` requires a boolean")),
        },
        "wave" | "bg" | "shadow" | "snake" if matches!(value, Value::Bool(false)) => {
            Some(ast::Value::Disabled)
        }
        "wave" if matches!(value, Value::Bool(true)) => None,
        _ if optional_second(key) => Some(arguments(key, value)?),
        "label" | "pin" | "split" => {
            Some(placed_content(key, value, line, col, depth + 1)?)
        }
        "arrow" => Some(super::tip::arrow(value)?),
        "mark" => Some(super::mark::marks(owner, value)?),
        "ticks" if kind(value) != Some("options") => {
            let Value::List(items) = value else {
                return Err(
                    "`ticks` requires options or an array of tick positions.".into()
                );
            };
            Some(ast::Value::Array(items.clone()))
        }
        "legend_key" => match value {
            Value::List(pair) if matches!(pair.as_slice(), [Text(_), Text(_)]) => {
                Some(ast::Value::Array(pair.clone()))
            }
            _ => {
                return Err(
                    "`legend_key` requires [mapping, key] with two text values.".into(),
                );
            }
        },
        "angle" if matches!(owner, "arc" | "wedge") => {
            let (start, end) = coordinates::pair(value).map_err(|_| {
                format!("`{owner}` requires `angle=[start,end]` with two numbers.")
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
            return Err("Text and formulas do not accept `opacity`. Set transparency with `color=alpha('warm',0.4)`.".into());
        }
        "size" | "inset" if label => {
            let n = eval::number(value)?;
            if key == "size" && n < 0. {
                return Err("Text size cannot be negative".into());
            }
            Some(ast::Value::Num(n))
        }
        "take" => match value {
            Text(word) if ast::dir_of(word).is_some() => {
                Some(ast::Value::Ident(word.to_string()))
            }
            _ => {
                let message = "`take` requires `above`, `below`, `left`, `right`, or a positive integer.";
                let n = value
                    .as_f64()
                    .filter(|n| {
                        (1.0..=f64::from(u32::MAX)).contains(n) && n.fract() == 0.
                    })
                    .ok_or(message)?;
                Some(ast::Value::Num(n))
            }
        },
        "crossings" => {
            let msg = "`crossings` requires a pair of nonempty names on a group.";
            if !matches!(owner, "group" | "usepic" | "options") {
                return Err(msg.into());
            }
            let Value::List(names) = value else {
                return Err(msg.into());
            };
            let [Text(a), Text(b)] = names.as_slice() else {
                return Err(msg.into());
            };
            if a.trim().is_empty() || b.trim().is_empty() {
                return Err(msg.into());
            }
            Some(ast::Value::Args(
                Box::new(ast::Value::Ident(a.to_string())),
                Box::new(ast::Value::Ident(b.to_string())),
            ))
        }
        "bbox" => {
            if owner != "options" {
                return Err(
                    "Use `bbox` in `page options(bbox=[[0,0],[120,80]]);`.".into()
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
        "raster" => {
            let message = "`raster` requires a positive integer on a scatter series.";
            let n = eval::number(value).map_err(|_| message)?;
            if !matches!(owner, "scatter" | "options")
                || !(1.0..=f64::from(u32::MAX)).contains(&n)
                || n.fract() != 0.
            {
                return Err(message.into());
            }
            Some(ast::Value::Num(n))
        }
        "columns" => {
            let message = "`columns` requires a positive integer on a group.";
            let n = eval::number(value).map_err(|_| message)?;
            if !matches!(owner, "group" | "usepic" | "options")
                || n < 1.
                || n.fract() != 0.
            {
                return Err(message.into());
            }
            Some(ast::Value::Num(n))
        }
        "ports" => {
            let message =
                "`ports` requires an array of nonempty position names on a group.";
            let Value::List(names) = value else {
                return Err(message.into());
            };
            if !matches!(owner, "group" | "usepic" | "options") {
                return Err(message.into());
            }
            let mut seen = std::collections::BTreeSet::new();
            for name in names.iter() {
                let Text(name) = name else {
                    return Err(message.into());
                };
                if name.trim().is_empty() {
                    return Err(message.into());
                }
                if name.as_str() == "ink" || !seen.insert(name.as_str()) {
                    return Err(format!(
                        "Reserved or duplicate position `{name}` in `ports`."
                    ));
                }
            }
            Some(ast::Value::Array(names.clone()))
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
        // Axis options use data units. Only the mapped position must fit f32.
        "min" | "max" | "step" if owner == "options" && value.as_f64().is_some() => {
            let n = value
                .as_f64()
                .filter(|n| n.is_finite())
                .ok_or_else(|| format!("`{key}` requires a finite number"))?;
            Some(ast::Value::Num(n))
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
            return Err(r#"`style` requires an options value. Use `style=@edge` for a bound value or `style=options(stroke="accent")`."#.into());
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
        | "tile" | "area" | "x_axis" | "y_axis" | "ticks" | "grid_style" | "pinedge"
        | "decorate" | "branch" | "collapse" | "style"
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
