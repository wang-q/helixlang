//! Evaluation at a drawing boundary. Only pure drawing calls extend the registry.

use super::drawing::Drawing;
use crate::{
    Cut, Face, Font, Rgba, ast,
    expr::{self, Kind, Value, Value::*},
    palette,
};
use std::{
    borrow::Cow,
    cell::RefCell,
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
    let range = match name {
        "cos_deg" | "tan_deg" => 1..=1,
        "width" | "atan2_deg" | "row_by_key" => 2..=2,
        "mix" | "clamp" => 3..=3,
        "zip_strict" => 2..=usize::MAX,
        _ => return None,
    };
    // A newly published built-in takes priority over a drawing extension.
    expr::builtin_arity(name).is_none().then_some(range)
}

/// HelixExpr closures retain their original source label. Text alone cannot
/// identify a drawing: an input function may also have been labelled "0".
#[derive(Default)]
pub(super) struct Sources(RefCell<Vec<(Arc<str>, Origin)>>);

#[derive(Clone)]
struct Origin {
    span: Range<usize>,
    // A quoted column in a mixed scope may use an alias of a different length.
    // Record the end of each alias and the corresponding original end.
    aliases: Vec<(usize, usize)>,
}

impl Origin {
    fn original(&self, at: usize) -> usize {
        let n = self.aliases.partition_point(|(end, _)| *end <= at);
        if n == 0 {
            return at;
        }
        let (end, original) = self.aliases[n - 1];
        original + (at - end)
    }

    fn range(&self, span: Range<usize>) -> Range<usize> {
        self.original(span.start)..self.original(span.end)
    }
}

impl Sources {
    fn register(&self, origin: Origin) -> Arc<str> {
        let mut sources = self.0.borrow_mut();
        let id: Arc<str> = sources.len().to_string().into();
        sources.push((id.clone(), origin));
        id
    }

    fn origin(&self, id: Option<&Arc<str>>) -> Option<Origin> {
        let id = id?;
        let sources = self.0.borrow();
        let (known, origin) = sources.get(id.parse::<usize>().ok()?)?;
        Arc::ptr_eq(id, known).then(|| origin.clone())
    }
}

/// A lexical expression site has the same free names in every loop iteration.
/// Its inputs, including captured functions, are always read from the current scope.
pub(super) struct Plan<'s> {
    program: Code<'s>,
    names: Vec<String>,
    offset: usize,
}

enum Code<'s> {
    Direct(expr::Program<'s>),
    // Program borrows the source. Only a fragment that needs both versions
    // of a shadowed stream name requires its own spelling.
    Aliased {
        source: String,
        id: Arc<str>,
        columns: Vec<(String, Value)>,
    },
}

impl Drawing<'_> {
    pub fn plan<'s>(
        &self,
        source: &'s str,
        offset: usize,
        vars: &Bindings,
    ) -> Result<Plan<'s>, Fault> {
        let tree = expr::parse_with_registry(source, arity)
            .map_err(|e| Fault::expression(offset, source, e))?;
        self.bind(tree, source, offset, vars)
    }

    pub fn bind<'s>(
        &self,
        tree: expr::Expression<'s>,
        source: &'s str,
        offset: usize,
        vars: &Bindings,
    ) -> Result<Plan<'s>, Fault> {
        use expr::ReferenceKind::{Name, QuotedColumn};
        let origin = Origin {
            span: offset..offset + source.len(),
            aliases: Vec::new(),
        };
        let refs = tree.references();
        let initial = std::ptr::eq(vars, self.inputs.as_ref());
        let mut names = Vec::new();
        let mut quoted = Vec::new();
        for r in &refs {
            match r.kind {
                Name(n) if vars.contains_key(n) => names.push(n),
                QuotedColumn(n) if !initial && vars.contains_key(n) => {
                    quoted.push((r.span.clone(), n))
                }
                QuotedColumn(n) if self.row.is_none() && self.inputs.contains_key(n) => {
                    names.push(n)
                }
                _ => {}
            }
        }
        names.sort_unstable();
        names.dedup();
        // Resolve the ordinary case once, including every standalone program.
        // The binder decides which missing input to report first.
        let program = if quoted.is_empty() {
            let id = self.sources.register(origin);
            Code::Direct(
                self.bind_slots(tree.clone().with_source_id(id), &names, vars)
                    .map_err(|e| Fault::expression(offset, source, e))?,
            )
        } else {
            self.quoted_columns(source, origin, &refs, quoted)
        };
        let names = names.into_iter().map(str::to_owned).collect();
        Ok(Plan {
            program,
            names,
            offset,
        })
    }

    fn quoted_columns<'s>(
        &self,
        source: &str,
        mut origin: Origin,
        refs: &[expr::Reference<'_>],
        quoted: Vec<(Range<usize>, &str)>,
    ) -> Code<'s> {
        // A prior HXS binding makes @__x and @"__x" distinct inputs.
        // Give the physical references private slots, retaining each
        // original span for diagnostics. Values never enter the source.
        let mut reserved = std::collections::BTreeSet::new();
        if let Some(row) = self.row {
            reserved.extend(row.headers.iter().copied());
        }
        for r in refs {
            if let expr::ReferenceKind::Name(n) = r.kind {
                reserved.insert(n);
            }
        }
        let aliases = (0usize..)
            .map(|i| format!(":{i}"))
            .filter(|n| !reserved.contains(n.as_str()));
        let mut columns = Vec::new();
        let mut rewritten = String::new();
        let mut copied = 0;
        for ((span, name), alias) in quoted.into_iter().zip(aliases) {
            rewritten.push_str(&source[copied..span.start]);
            rewritten.push_str(&format!("@'{alias}'"));
            copied = span.end;
            origin.aliases.push((rewritten.len(), copied));
            let value = match self.row {
                Some(row) => row
                    .headers
                    .iter()
                    .position(|&n| n == name)
                    .map(|i| &row.values[i + 1]),
                None => self.inputs.get(name),
            };
            if let Some(value) = value {
                columns.push((alias, value.clone()));
            }
        }
        rewritten.push_str(&source[copied..]);
        Code::Aliased {
            source: rewritten,
            id: self.sources.register(origin),
            columns,
        }
    }

    fn bind_slots<'s>(
        &self,
        tree: expr::Expression<'s>,
        names: &[&str],
        vars: &Bindings,
    ) -> Result<expr::Program<'s>, expr::Error> {
        let Some(row) = self.row else {
            return tree.bind(names);
        };
        let mut headers = Cow::Borrowed(row.headers);
        if !std::ptr::eq(vars, self.inputs.as_ref()) {
            // A local can shadow the column name but never its position.
            // No quoted or bare reference can name both quotes together.
            for (i, &name) in row.headers.iter().enumerate() {
                if vars.contains_key(name) {
                    headers.to_mut()[i] = "'\"";
                }
            }
        }
        tree.bind_row(&headers, names)
    }

    fn expression_fault(
        &self,
        offset: usize,
        error: expr::DetailedError,
        message: Option<String>,
    ) -> Fault {
        let definition = self.sources.origin(error.source_id.as_ref());
        let mut callers = error.frames.iter().filter_map(|frame| {
            let origin = self.sources.origin(frame.source_id.as_ref())?;
            let span = origin.range(frame.span.clone());
            Some(origin.span.start + span.start..origin.span.start + span.end)
        });
        let mut fault = if let Some(origin) = definition {
            let mut e = error.error;
            e.span = origin.range(e.span);
            let mut fault =
                Fault::expression(origin.span.start, &self.source[origin.span], e);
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
        if !self.names.is_empty() {
            values
                .to_mut()
                .extend(self.names.iter().map(|name| vars[name].clone()));
        }
        let alias_program;
        let program = match &self.program {
            Code::Direct(program) => program,
            Code::Aliased {
                source,
                id,
                columns,
            } => {
                let mut names: Vec<_> = self.names.iter().map(String::as_str).collect();
                for (name, value) in columns {
                    names.push(name);
                    values.to_mut().push(value.clone());
                }
                alias_program = expr::parse_with_registry(source, arity)
                    .and_then(|tree| {
                        drawing.bind_slots(tree.with_source_id(id.clone()), &names, vars)
                    })
                    .map_err(|mut e| {
                        let origin = drawing
                            .sources
                            .origin(Some(id))
                            .expect("registered fragment");
                        e.span = origin.range(e.span);
                        Fault::expression(self.offset, &drawing.source[origin.span], e)
                    })?;
                &alias_program
            }
        };
        let mut message = None;
        eval(program, &values, &mut |name, args| {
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
