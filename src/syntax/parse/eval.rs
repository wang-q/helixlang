//! Evaluation at a drawing boundary. Only pure drawing calls extend the registry.

use crate::{
    Cut, Face, Font, Rgba, ast,
    expr::{self, Kind, Value, Value::*},
    palette,
};
use std::{collections::BTreeMap, ops::RangeInclusive};

pub(crate) type Bindings = BTreeMap<String, Value>;

#[derive(Clone, Debug)]
pub(super) struct Fault {
    pub span: std::ops::Range<usize>,
    pub msg: String,
}

impl Fault {
    pub fn new(byte: usize, msg: impl Into<String>) -> Self {
        Self {
            span: byte..byte,
            msg: msg.into(),
        }
    }

    pub fn expression(offset: usize, source: &str, e: expr::Error) -> Self {
        let at = source.get(e.span.clone()).unwrap_or("");
        let hint = match e.kind {
            Kind::UnknownName => "Unknown name or function",
            Kind::Bounds => "Index, field or destructuring pattern out of bounds",
            Kind::Syntax => "Invalid expression syntax",
            Kind::Type => "Wrong operand type",
            Kind::Arity => "Wrong number of arguments",
            Kind::Limit => "Expression resource limit exceeded",
            _ => "Expression error",
        };
        let token = if at.is_empty() {
            String::new()
        } else {
            format!(" at `{at}`")
        };
        let mut message = format!("{hint}{token} ({:?})", e.kind);
        if e.kind == Kind::Type && !at.is_empty() && source != at {
            let start = source[..e.span.start]
                .char_indices()
                .rev()
                .nth(31)
                .map_or(0, |(i, _)| i);
            let excerpt: String = source[start..].chars().take(64).collect();
            message.push_str(&format!(" in `{}`", excerpt.trim()));
        }
        Self {
            span: offset + e.span.start.min(source.len())
                ..offset + e.span.end.min(source.len()),
            msg: message,
        }
    }
}

pub(super) fn arity(name: &str) -> Option<RangeInclusive<usize>> {
    Some(match name {
        "cos_deg" | "tan_deg" => 1..=1,
        "width" | "atan2_deg" | "row_by_key" => 2..=2,
        "mix" | "clamp" => 3..=3,
        "zip_strict" => 2..=usize::MAX,
        _ => return None,
    })
}

/// A lexical expression site has the same free names in every loop iteration.
/// Its inputs, including captured functions, are always read from the current scope.
pub(super) struct Plan<'s> {
    program: expr::Program<'s>,
    names: Vec<String>,
    source: &'s str,
    offset: usize,
}

impl<'s> Plan<'s> {
    pub fn parse(
        source: &'s str,
        offset: usize,
        vars: &Bindings,
    ) -> Result<Self, Fault> {
        let tree = expr::parse_with_registry(source, arity)
            .map_err(|e| Fault::expression(offset, source, e))?;
        Self::bind(tree, source, offset, vars)
    }

    pub fn bind(
        tree: expr::Expression<'s>,
        source: &'s str,
        offset: usize,
        vars: &Bindings,
    ) -> Result<Self, Fault> {
        use expr::ReferenceKind::{Name, QuotedColumn};
        // Let the public binder report missing names and row references in its
        // own order. Unrelated table inputs need no slot in this expression.
        let tree = tree.with_source_id(offset.to_string());
        let mut names = tree
            .references()
            .into_iter()
            .filter_map(|r| match r.kind {
                Name(n) | QuotedColumn(n) if vars.contains_key(n) => Some(n),
                _ => None,
            })
            .collect::<Vec<_>>();
        names.sort_unstable();
        names.dedup();
        let program = tree
            .bind(&names)
            .map_err(|e| Fault::expression(offset, source, e))?;
        let names = names.into_iter().map(str::to_owned).collect();
        Ok(Self {
            program,
            names,
            source,
            offset,
        })
    }

    pub fn value(&self, vars: &Bindings, font: &Font) -> Result<Value, Fault> {
        self.run(vars, font)?.ok_or_else(|| {
            Fault::new(self.offset, "A drawing expression must return a value")
        })
    }

    pub fn run(&self, vars: &Bindings, font: &Font) -> Result<Option<Value>, Fault> {
        let source = self.source;
        let offset = self.offset;
        let values: Vec<_> = self.names.iter().map(|name| vars[name].clone()).collect();
        let mut message = None;
        self.program
            .eval_detailed_with(&values, &mut |name, args| {
                call(font, name, args).map_err(|msg| {
                    message = Some(msg);
                    Kind::Domain
                })
            })
            .map_err(|e| {
                let origin = e
                    .source_id
                    .as_deref()
                    .and_then(|id| id.parse::<usize>().ok())
                    .unwrap_or(offset);
                let mut fault = if origin == offset {
                    Fault::expression(offset, source, e.error)
                } else {
                    Fault::new(
                        origin.saturating_add(e.error.span.start),
                        format!("Expression error in function ({:?})", e.error.kind),
                    )
                };
                if let Some(msg) = message {
                    fault.msg = msg;
                }
                for frame in &e.frames {
                    if let Some(cb) = &frame.callback {
                        fault.msg.push_str(&format!(
                            " in `{}` item {}",
                            cb.name,
                            cb.index + 1
                        ));
                    }
                }
                fault
            })
    }
}

pub(super) fn number(v: &Value) -> Result<f64, String> {
    let n = v
        .as_f64()
        .ok_or_else(|| format!("Expected a number, got {}", v.type_name()))?;
    if !n.is_finite() || !(n as f32).is_finite() {
        return Err(
            "Number is outside the drawable range. Expected a finite number.".into(),
        );
    }
    Ok(n)
}

fn call(font: &Font, name: &str, args: &[Value]) -> Result<Value, String> {
    let numeric = |v: &Value| {
        v.as_f64()
            .filter(|n| n.is_finite())
            .ok_or_else(|| format!("`{name}` requires finite numbers"))
    };
    let result = match (name, args) {
        ("cos_deg", [angle]) => numeric(angle)?.to_radians().cos(),
        ("tan_deg", [angle]) => {
            let rad = numeric(angle)?.to_radians();
            if rad.cos().abs() < 1e-6 {
                return Err(
                    "`tan_deg` is undefined at an odd multiple of 90 degrees".into()
                );
            }
            rad.tan()
        }
        ("atan2_deg", [y, x]) => {
            let (y, x) = (numeric(y)?, numeric(x)?);
            if x == 0. && y == 0. {
                return Err("`atan2_deg(0,0)` has no direction".into());
            }
            y.atan2(x).to_degrees()
        }
        ("clamp", [v, min, max]) => {
            let (v, min, max) = (numeric(v)?, numeric(min)?, numeric(max)?);
            if min > max {
                return Err("`clamp` lower bound exceeds upper bound".into());
            }
            v.clamp(min, max)
        }
        ("width", [Text(text), size]) => {
            let size = number(size)?;
            if size < 0. {
                return Err("`width` requires a nonnegative font size".into());
            }
            if text.contains(['\n', '\r']) {
                return Err("`width` measures a single line".into());
            }
            f64::from(Face::Ui.width(font, Cut::Plain, text, size as f32))
        }
        ("mix", [Text(a), Text(b), amount]) => {
            let a = ink(a).map_err(|e| format!("Invalid first color in `mix`. {e}"))?;
            let b = ink(b).map_err(|e| format!("Invalid second color in `mix`. {e}"))?;
            let t = numeric(amount)?.clamp(0., 1.) as f32;
            let at = |a: f32, b: f32| a + (b - a) * t;
            let rgba =
                Rgba::with_alpha(at(a.r, b.r), at(a.g, b.g), at(a.b, b.b), at(a.a, b.a));
            return Ok(Text(rgba.hex().into()));
        }
        ("zip_strict", [List(first), _, ..]) => {
            let cols = args
                .iter()
                .map(|v| match v {
                    List(values) => Ok(values.as_slice()),
                    _ => Err("`zip_strict` requires arrays"),
                })
                .collect::<Result<Vec<_>, _>>()?;
            if cols.iter().any(|c| c.len() != first.len()) {
                let sizes = cols.iter().map(|c| c.len().to_string()).collect::<Vec<_>>();
                return Err(format!(
                    "`zip_strict` requires equal lengths, got {}",
                    sizes.join(", ")
                ));
            }
            return Ok(List(
                (0..first.len())
                    .map(|i| List(cols.iter().map(|c| c[i].clone()).collect()))
                    .collect(),
            ));
        }
        ("row_by_key", [List(rows), Text(key)]) => return row_by_key(rows, key),
        _ => return Err(format!("Invalid arguments for drawing function `{name}`")),
    };
    Ok(Float(result))
}

fn row_by_key(rows: &[Value], key: &str) -> Result<Value, String> {
    let mut names = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let found = crate::vars::field(row, "key");
        let Some(Text(name)) = found else {
            return Err(format!("Row {} requires a text `key` field", i + 1));
        };
        if name.as_str() == key {
            return Ok(row.clone());
        }
        if names.len() < 8 {
            names.push(name.as_str());
        }
    }
    Err(format!(
        "Table has no row `{key}` (available: {})",
        names.join(", ")
    ))
}

fn ink(text: &str) -> Result<Rgba, String> {
    let (name, opacity) = text
        .split_once('@')
        .map_or((text, None), |(name, a)| (name, Some(a)));
    let mut color = if let Some(hex) = name.strip_prefix('#') {
        ast::parse_hex(hex).ok_or_else(|| format!("Invalid color `{name}`"))?
    } else {
        palette::get(name).ok_or_else(|| {
            let hint = ast::nearest(name, &palette::NAMES)
                .map(|s| format!(" (did you mean `{s}`?)"))
                .unwrap_or_default();
            format!("No color named `{name}`{hint}")
        })?
    };
    if let Some(a) = opacity {
        color.a = a
            .parse::<f32>()
            .ok()
            .filter(|a| (0.0..=1.0).contains(a))
            .ok_or_else(|| format!("`@{a}` must be an opacity between 0 and 1"))?;
    }
    Ok(color)
}
