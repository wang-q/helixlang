//! Evaluation at a drawing boundary. Only pure drawing calls extend the registry.

use super::{
    drawing::{Drawing, Scope},
    graphic,
};
use crate::{
    Cut, Face, Font, Rgba, ast,
    expr::{self, Kind, Value, Value::*},
    palette,
};
use std::{
    borrow::Cow,
    collections::BTreeMap,
    ops::{Range, RangeInclusive},
    sync::Arc,
};

pub(crate) type Bindings = BTreeMap<String, Value>;

#[derive(Clone, Debug)]
pub(super) struct Fault {
    pub span: Range<usize>,
    pub msg: String,
}

pub(super) fn replacement(name: &str) -> Option<&'static str> {
    Some(match name {
        "mono" => "Use `face('mono')`.",
        "display" => "Use `math` without `display()` for display style.",
        "center" => "Use `at(point)` or pass the center to `arc` or `wedge`.",
        "amp" | "mirror" => {
            "Use `amplitude(height)` on a brace. A negative height flips the tip."
        }
        "hobby" => "Use `via('hobby')`.",
        "from" | "to" => "Use `angle([start,end])` on an arc or wedge.",
        "inner" | "outer" => "Use `r([inner,outer])`.",
        "out" | "in" => "Use `angle([out,in])` or `angle(out)` on a bend.",
        "inloose" | "outloose" => "Use `looseness([out,in])`.",
        "minw" | "minh" => {
            "Use `minimum([width,height])`. Set an unconstrained side to zero."
        }
        "labelmath" => "Use `label(math(value))` or `label([position,math(value)])`.",
        "pinmath" => "Use `pin(math(value))` or `pin([position,math(value)])`.",
        "position" => "Use `label([position,content])` or `pin([position,content])`.",
        "lower_text" => "Use `split_node(value)`.",
        "lowermath" => "Use `split_node(math(value))`.",
        "lowerfont" | "lowerface" | "lowercut" | "lowercolor" => {
            "Use `size`, `face`, `cut` or `color` on the content of `split_node`."
        }
        "span" => "Use `text(value)` for a styled text fragment.",
        "formula" => "Use `math(value)` for an inline formula.",
        "newline" => "Use `'\\n'` as a separate item in `row`.",
        "above" => "Use `offset(d)` on the text or sloped group.",
        "below" => "Use `offset(-d)` on the text or sloped group.",
        "bendpos" => "Use `aspect(t)` on a parabola.",
        "prelength" => "Use `snake(length)` in `pinedge`.",
        "patterncolor" => "Use `pattern(name,color)`.",
        "shadeangle" => "Use `shading('axis',angle)`.",
        "fadingangle" => "Use `fading(side,angle)`.",
        "miterlimit" => "Use `line_join('miter',limit)`.",
        "dashphase" => "Use `dash(pattern,phase)`.",
        "core" => "Use `double(color,width)`.",
        "supportpos" => "Use `support(size,position)` on a rectangular tree.",
        "labeldistance" | "pindistance" => {
            "Use `gap(d)` on the shape or on the content of a single label or pin."
        }
        "rowsep" => {
            "Use `gap(horizontal,vertical)` on the row. The default horizontal gap is 6."
        }
        "segment_length" => "Use `step(length)` in `decorate`.",
        "shadowscale" => "Use `shadow(scale)`.",
        _ => return None,
    })
}

impl Fault {
    pub fn new(byte: usize, msg: impl Into<String>) -> Self {
        Self {
            span: byte..byte,
            msg: msg.into(),
        }
    }

    pub fn expression(source: &str, e: expr::Error) -> Self {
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
        if e.kind == Kind::UnknownName
            && let Some(help) = replacement(at)
        {
            message.push_str(". ");
            message.push_str(help);
        } else if e.kind == Kind::Arity && at == "split_node" {
            message.push_str(
                ". Use `split_node('B')` or `split_node(math('x'))` for the lower half.",
            );
        } else if e.kind == Kind::UnknownName && at == "valign" {
            message.push_str(". Use `anchor('base')`, `anchor('center')`, `anchor('north')` or `anchor('south')` for base, middle, top or bottom.");
        } else if e.kind == Kind::UnknownName
            && !at.is_empty()
            && !at.starts_with('@')
            && source[..e.span.start].trim_end().ends_with('|')
            && let Some(name) =
                ast::nearest(at, &crate::KEY_NAMES.map(ast::modifier_name))
        {
            message.push_str(&format!(", did you mean `{name}`?"));
        }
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
            span: e.span,
            msg: message,
        }
    }
}

pub(super) fn arity(name: &str) -> Option<RangeInclusive<usize>> {
    let range = match name {
        "cos_deg" | "tan_deg" => 1..=1,
        "width" | "atan2_deg" | "row_by_key" | "alpha" => 2..=2,
        "mix" | "clamp" => 3..=3,
        "zip_strict" => 2..=usize::MAX,
        _ => super::coordinates::arity(name).or_else(|| graphic::arity(name))?,
    };
    // A newly published built-in takes priority over a drawing extension.
    expr::builtin_arity(name).is_none().then_some(range)
}

/// A lexical expression site has the same free names in every loop iteration.
/// Its inputs, including captured functions, are always read from the current scope.
pub(super) struct Plan<'s> {
    program: expr::Program<'s>,
    inputs: Vec<String>,
    locals: Vec<String>,
    offset: usize,
}

impl<'s> Drawing<'s> {
    pub fn bind(
        &self,
        tree: expr::Expression<'s>,
        offset: usize,
        vars: &Scope,
    ) -> Result<Plan<'s>, Fault> {
        use expr::ReferenceKind::{Name, QuotedColumn};
        let tree = tree.with_source_id(self.source_id.clone());
        let mut inputs = Vec::new();
        let mut locals = Vec::new();
        for r in tree.references() {
            match r.kind {
                Name(n) if vars.names.contains_key(n) => locals.push(n),
                QuotedColumn(_) if self.row.is_some() => {}
                Name(n) | QuotedColumn(n) if self.inputs.contains_key(n) => {
                    inputs.push(n)
                }
                _ => {}
            }
        }
        for names in [&mut inputs, &mut locals] {
            names.sort_unstable();
            names.dedup();
        }
        let program = tree
            .bind_scoped(self.row.map(|r| r.headers), &inputs, &locals)
            .map_err(|e| Fault::expression(self.source, e))?;
        Ok(Plan {
            program,
            inputs: inputs.into_iter().map(str::to_owned).collect(),
            locals: locals.into_iter().map(str::to_owned).collect(),
            offset,
        })
    }

    fn expression_fault(
        &self,
        offset: usize,
        error: expr::DetailedError,
        message: Option<String>,
    ) -> Fault {
        // A foreign closure may use the same label. Only this drawing's
        // allocation identifies a frame whose spans address our source.
        let local = |id: &Option<Arc<str>>| {
            id.as_ref()
                .is_some_and(|id| Arc::ptr_eq(id, &self.source_id))
        };
        let mut callers = error
            .frames
            .iter()
            .filter(|frame| local(&frame.source_id))
            .map(|frame| frame.span.clone());
        let mut fault = if local(&error.source_id) {
            let mut fault = Fault::expression(self.source, error.error);
            if let Some(msg) = message {
                fault.msg = msg;
            }
            fault
        } else {
            // For foreign code only the nearest local call is meaningful,
            // even if the old byte offset would fit this source.
            let mut msg = format!("Error in external function ({:?})", error.error.kind);
            if let Some(reason) = message {
                msg.push_str(&format!(". {reason}"));
            }
            Fault {
                span: callers.next().unwrap_or(offset..offset),
                msg,
            }
        };
        if let Some(call) = callers.next_back()
            && !fault.span.contains(&call.start)
        {
            let (line, col) = self.index.position(call.start);
            fault
                .msg
                .push_str(&format!(" called on line {line}, column {col}"));
        }
        for frame in &error.frames {
            if let Some(cb) = &frame.callback {
                fault
                    .msg
                    .push_str(&format!(" in `{}` item {}", cb.name, cb.index + 1));
            }
        }
        fault
    }
}

impl Plan<'_> {
    pub fn value(&self, vars: &Bindings, drawing: &Drawing) -> Result<Value, Fault> {
        self.run(vars, drawing, |program, values, host| {
            program.eval_detailed_with(values, host)
        })?
        .ok_or_else(|| {
            Fault::new(self.offset, "A drawing expression must return a value")
        })
    }

    pub fn evaluate(
        &self,
        vars: &Bindings,
        drawing: &Drawing,
    ) -> Result<expr::Evaluation, Fault> {
        self.run(vars, drawing, |program, values, host| {
            program.eval_bindings_with(values, host)
        })
    }

    pub fn segments(
        &self,
        vars: &Bindings,
        drawing: &Drawing,
        outputs: &mut Vec<expr::Evaluation>,
    ) -> Result<(), Fault> {
        self.run(vars, drawing, |program, values, host| {
            program.eval_segments_with(values, host, |part| outputs.push(part))
        })
    }

    fn run<T>(
        &self,
        vars: &Bindings,
        drawing: &Drawing,
        eval: impl FnOnce(
            &expr::Program<'_>,
            &[Value],
            &mut expr::Host<'_>,
        ) -> Result<T, expr::DetailedError>,
    ) -> Result<T, Fault> {
        let row = drawing.row.map_or(&[][..], |r| r.values);
        let mut values = Cow::Borrowed(row);
        if !self.inputs.is_empty() || !self.locals.is_empty() {
            values
                .to_mut()
                .extend(self.inputs.iter().map(|name| drawing.inputs[name].clone()));
            values
                .to_mut()
                .extend(self.locals.iter().map(|name| vars[name].clone()));
        }
        let mut message = None;
        eval(&self.program, &values, &mut |name, args| {
            call(drawing.font, name, args).map_err(|msg| {
                message = Some(msg);
                Kind::Domain
            })
        })
        .map_err(|e| drawing.expression_fault(self.offset, e, message))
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
        ("alpha", [color, amount]) => {
            let color = ink(color)?;
            let a = channel(amount)?;
            return Ok(List(
                [color.r, color.g, color.b, a]
                    .map(|x| Float(x.into()))
                    .into(),
            ));
        }
        ("mix", [a, b, amount]) => {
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
        ("anchor" | "offset", [v, _]) if graphic::kind(v).is_some() => {
            return graphic::call(name, args);
        }
        _ if super::coordinates::arity(name).is_some() => {
            return super::coordinates::call(name, args);
        }
        _ => return graphic::call(name, args),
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

pub(super) fn channel_value(v: &Value) -> Result<f64, String> {
    v.as_f64()
        .filter(|x| (0.0..=1.0).contains(x))
        .ok_or_else(|| "Color channels and opacity must be between 0 and 1".into())
}

fn channel(v: &Value) -> Result<f32, String> {
    channel_value(v).map(|x| x as f32)
}

pub(super) fn ink(value: &Value) -> Result<Rgba, String> {
    if let List(channels) = value
        && let [r, g, b, a] = channels.as_slice()
    {
        return Ok(Rgba::with_alpha(
            channel(r)?,
            channel(g)?,
            channel(b)?,
            channel(a)?,
        ));
    }
    let Text(text) = value else {
        return Err("Expected a color name, hex color or [r,g,b,a]".into());
    };
    let text = text.as_str();
    let name = text;
    if let Some(hex) = name.strip_prefix('#') {
        ast::parse_hex(hex).ok_or_else(|| format!("Invalid color `{name}`"))
    } else {
        palette::get(name).ok_or_else(|| {
            let hint = ast::nearest(name, &palette::NAMES)
                .map(|s| format!(" (did you mean `{s}`?)"))
                .unwrap_or_default();
            format!("No color named `{name}`{hint}")
        })
    }
}
