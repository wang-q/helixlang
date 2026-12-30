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

pub type Bindings = BTreeMap<String, Value>;

#[derive(Clone, Debug)]
pub(super) struct Fault {
    pub file: Option<Arc<str>>,
    pub span: Range<usize>,
    pub msg: String,
}

impl Fault {
    pub fn new(byte: usize, msg: impl Into<String>) -> Self {
        Self {
            file: None,
            span: byte..byte,
            msg: msg.into(),
        }
    }

    pub fn expression(drawing: &Drawing, e: expr::Error) -> Self {
        let source = drawing.source;
        let at = source.get(e.span.clone()).unwrap_or("");
        // The shared token stream skips comments and distinguishes =, == and =>.
        let equals = drawing
            .tokens
            .get(drawing.tokens.partition_point(|t| t.start < e.span.end));
        let named = matches!(e.kind, Kind::UnknownName | Kind::Duplicate)
            && super::tokens::name(at)
            && if drawing.tokens.is_empty() {
                // Complete programs and imported libraries skip drawing token annotation.
                drawing
                    .expressions
                    .tokens()
                    .find(|(start, _)| *start >= e.span.end)
                    .is_some_and(|(_, word)| word == "=")
            } else {
                equals.is_some_and(|t| t.word == "=")
            };
        let hint = match e.kind {
            Kind::UnknownName if named => "Unknown named argument",
            Kind::Duplicate if named => "Duplicate named argument",
            Kind::UnknownName => "Unknown name or function",
            Kind::Duplicate => "Duplicate name",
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
            && named
            && let Some(open) = equals.and_then(|t| t.parent)
            && let Some(call) = open.checked_sub(1)
            && let Some(names) = graphic::named_arguments(drawing.tokens[call].word)
            && let Some(name) = ast::nearest(at, names)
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
            file: None,
            span: e.span,
            msg: message,
        }
    }
}

signatures! {
    local_arity,
    "rad" | "fail" => 1..=1,
    "width" | "atan2_deg" | "row_by_key" | "alpha" => 2..=2,
    "bin_counts" => 2..=5,
    "mix" | "clamp" => 3..=3,
    "bin_sums" | "gaussian_kde" => 3..=6,
    "zip_strict" => 2..=usize::MAX,
}

pub(super) fn arity(name: &str) -> Option<RangeInclusive<usize>> {
    let range = local_arity(name)
        .or_else(|| super::coordinates::arity(name))
        .or_else(|| graphic::arity(name))?;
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
            .map_err(|e| Fault::expression(self, e))?;
        Ok(Plan {
            program,
            inputs: inputs.into_iter().map(str::to_owned).collect(),
            locals: locals.into_iter().map(str::to_owned).collect(),
            offset,
        })
    }

    pub(super) fn expression_fault(
        &self,
        offset: usize,
        error: expr::DetailedError,
        message: Option<graphic::CallError>,
    ) -> Fault {
        if let Some(plan) = self.imports {
            return self.import_fault(plan.graph(), offset, error, message);
        }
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
            let mut fault = Fault::expression(self, error.error);
            if let Some(reason) = message {
                if let Some(argument) = reason.argument
                    && let Some(span) = self.argument_span(fault.span.start, argument)
                {
                    fault.span = span;
                }
                fault.msg = reason.msg;
            }
            fault
        } else {
            // For foreign code only the nearest local call is meaningful,
            // even if the old byte offset would fit this source.
            let mut msg = format!("Error in external function ({:?})", error.error.kind);
            if let Some(reason) = message {
                msg.push_str(&format!(". {}", reason.msg));
            }
            Fault {
                file: None,
                span: callers.next().unwrap_or(offset..offset),
                msg,
            }
        };
        match error.limit_reason {
            Some(expr::LimitReason::Work) => {
                fault.msg.push_str(": expression work budget exhausted");
            }
            Some(expr::LimitReason::Iterations) => {
                fault.msg.push_str(": numerical iteration limit exceeded");
            }
            _ => {}
        }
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

impl Drawing<'_> {
    fn with_work<T>(&self, run: impl FnOnce(&mut expr::WorkBudget) -> T) -> T {
        if let Some(work) = &self.work {
            return run(&mut work.borrow_mut());
        }
        let Some(profile) = self.profile else {
            return run(&mut expr::WorkBudget::new(self.work_limit));
        };
        let mut work = expr::WorkBudget::new(self.work_limit).with_profile();
        let result = run(&mut work);
        profile.borrow_mut().record(&work, |id, start| {
            Arc::ptr_eq(id, &self.source_id).then(|| self.index.position(start))
        });
        result
    }
}

impl Plan<'_> {
    pub fn value(&self, vars: &Bindings, drawing: &Drawing) -> Result<Value, Fault> {
        self.run(vars, drawing, |program, values, host| {
            drawing.with_work(|work| program.eval_detailed_in(values, host, work))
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
            drawing.with_work(|work| program.eval_bindings_in(values, host, work))
        })
    }

    pub fn segments(
        &self,
        vars: &Bindings,
        drawing: &Drawing,
        outputs: &mut Vec<expr::Evaluation>,
    ) -> Result<(), Fault> {
        self.run(vars, drawing, |program, values, host| {
            drawing.with_work(|work| {
                program.eval_segments_in(values, host, work, |part| outputs.push(part))
            })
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
        self.run_with(vars, drawing, eval, |e, message| {
            drawing.expression_fault(self.offset, e, message)
        })
    }

    pub(super) fn run_with<T, E>(
        &self,
        vars: &Bindings,
        drawing: &Drawing,
        eval: impl FnOnce(
            &expr::Program<'_>,
            &[Value],
            &mut expr::Host<'_>,
        ) -> Result<T, expr::DetailedError>,
        report: impl FnOnce(expr::DetailedError, Option<graphic::CallError>) -> E,
    ) -> Result<T, E> {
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
            host_call(drawing, name, args).map_err(|reason| {
                message = Some(reason);
                Kind::Domain
            })
        })
        .map_err(|e| report(e, message))
    }
}

pub(super) fn host_call(
    drawing: &Drawing,
    name: &str,
    args: &[Value],
) -> Result<Value, graphic::CallError> {
    if graphic::arity(name).is_some() {
        graphic::call(name, args)
    } else {
        match name {
            "bin_counts" => drawing.statistics.bins(args, None),
            "bin_sums" => {
                let (weights, axes) = args.split_last().expect("checked arity");
                drawing.statistics.bins(axes, Some(weights))
            }
            "gaussian_kde" => drawing.statistics.kde(args),
            _ => call(drawing.font, name, args),
        }
        .map_err(Into::into)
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
        ("fail", [Text(message)]) if !message.trim().is_empty() => {
            return Err(message.to_string());
        }
        ("fail", _) => return Err("`fail` requires nonempty text".into()),
        ("rad", [angle]) => numeric(angle)?.to_radians(),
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
            let rgba = crate::ir::mix(a, b, t);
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
        ("offset", [v, by]) if graphic::kind(v).is_some() => {
            return graphic::offset(v, by);
        }
        ("width", _) => return Err("`width` requires text and a font size.".into()),
        _ if super::coordinates::arity(name).is_some() => {
            return super::coordinates::call(name, args);
        }
        _ => return Err(format!("Invalid arguments for `{name}`")),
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

pub fn ink(value: &Value) -> Result<Rgba, String> {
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
