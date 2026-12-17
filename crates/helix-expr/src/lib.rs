//! Expressions with UTF-8 byte ranges and reusable positional bindings.
#![forbid(unsafe_code)]
use std::borrow::Cow;
use std::ops::Range;
mod parser;
mod value;
pub use parser::{parse, parse_with_functions};
pub use value::Value;
pub use value::Value as Number;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Syntax,
    Overflow,
    NonFinite,
    UnknownName,
    Arity,
    DivisionByZero,
    Type,
    Domain,
    Duplicate,
    Bounds,
    Limit,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: Kind,
    pub span: Range<usize>,
}

type Id = usize;
#[derive(Clone, Debug)]
enum Node<'s> {
    Literal(Value),
    Name(&'s str),
    Slot(usize),
    Call(&'s str, Vec<Id>),
    Host(&'s str, Vec<Id>),
    Lambda(usize, Id),
}

#[derive(Clone, Debug)]
struct Term<'s> {
    node: Node<'s>,
    span: Range<usize>,
    depth: usize,
    folded: Option<(Value, usize)>,
}
impl Term<'_> {
    fn error(&self, kind: Kind) -> Error {
        Error {
            kind,
            span: self.span.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Expression<'s> {
    terms: Vec<Term<'s>>,
    bindings: Vec<(usize, Id)>,
    result: Id,
    locals: usize,
    len: usize,
}

#[derive(Clone, Debug)]
pub struct Program<'s> {
    expr: Expression<'s>,
    arity: usize,
    used: Vec<usize>,
}

impl<'s> Expression<'s> {
    /// Resolve all input names, including references in unselected branches.
    pub fn bind(&self, names: &[&str]) -> Result<Program<'s>, Error> {
        let mut expr = self.clone();
        let mut used = vec![false; names.len()];
        for term in &mut expr.terms {
            if let Node::Name(name) = term.node {
                let slot = names
                    .iter()
                    .position(|&n| n == name)
                    .ok_or_else(|| term.error(Kind::UnknownName))?;
                used[slot] = true;
                term.node = Node::Slot(expr.locals + slot);
            }
        }
        Ok(Program {
            expr,
            arity: names.len(),
            used: used
                .iter()
                .enumerate()
                .filter_map(|(i, &yes)| yes.then_some(i))
                .collect(),
        })
    }
}

fn charge(v: &Value, depth: usize, budget: &mut usize) -> Result<(), Kind> {
    if depth > 96 {
        return Err(Kind::Limit);
    }
    let cost = match v {
        Value::List(items) => {
            for item in items {
                charge(item, depth + 1, budget)?;
            }
            1
        }
        Value::Text(s) => s.len() + 1,
        Value::Float(x) if !x.is_finite() => return Err(Kind::NonFinite),
        _ => 1,
    };
    *budget = budget.checked_sub(cost).ok_or(Kind::Limit)?;
    Ok(())
}

pub type Host<'a> = dyn FnMut(&str, &[Value]) -> Result<Value, Kind> + 'a;

fn no_host(_: &str, _: &[Value]) -> Result<Value, Kind> {
    Err(Kind::UnknownName)
}

const LIMIT: usize = 1_000_000;

/// A stored one-argument lambda with an immutable snapshot of the defining row.
pub struct Closure<'a> {
    terms: &'a [Term<'a>],
    slot: usize,
    body: Id,
    slots: Vec<Value>,
}
impl Closure<'_> {
    pub fn call(&self, arg: Value) -> Result<Value, Error> {
        self.call_with(arg, &mut no_host)
    }

    pub fn call_with(&self, arg: Value, host: &mut Host<'_>) -> Result<Value, Error> {
        let mut slots: Vec<_> = self.slots.iter().map(Cow::Borrowed).collect();
        slots[self.slot] = Cow::Owned(arg);
        let mut budget = LIMIT;
        evaluate(self.terms, self.body, &mut slots, &mut budget, host)
    }
}

impl Program<'_> {
    /// Fold only successful constant scalar calls. Keep failing operations lazy.
    pub fn optimized(&self) -> Self {
        let mut copy = self.clone();
        let terms = &mut copy.expr.terms;
        for i in 0..terms.len() {
            let mut budget = LIMIT;
            if let Node::Call(name, args) = &terms[i].node
                && !matches!(*name, "list" | "map" | "filter" | "sort_by")
                && args.iter().all(|&a| {
                    matches!(terms[a].node, Node::Literal(_))
                        || terms[a].folded.is_some()
                })
                && let Ok(v) = evaluate(terms, i, &mut [], &mut budget, &mut no_host)
            {
                terms[i].folded = Some((v, LIMIT - budget));
            }
        }
        copy
    }

    pub fn eval(&self, inputs: &[Value]) -> Result<Value, Error> {
        self.eval_with(inputs, &mut no_host)
    }

    pub fn eval_with(
        &self,
        inputs: &[Value],
        host: &mut Host<'_>,
    ) -> Result<Value, Error> {
        let (mut slots, mut budget) = self.prepare(inputs, host)?;
        evaluate(
            &self.expr.terms,
            self.expr.result,
            &mut slots,
            &mut budget,
            host,
        )
    }

    pub fn capture(&self, inputs: &[Value]) -> Result<Closure<'_>, Error> {
        let (slots, _) = self.prepare(inputs, &mut no_host)?;
        let t = &self.expr.terms[self.expr.result];
        let Node::Lambda(slot, body) = t.node else {
            return Err(t.error(Kind::Type));
        };
        // Walk only the result lambda, excluding inputs used by completed lets.
        let mut keep = vec![false; slots.len()];
        let mut seen = vec![false; self.expr.terms.len()];
        let mut todo = vec![body];
        while let Some(i) = todo.pop() {
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            match &self.expr.terms[i].node {
                Node::Slot(i) => keep[*i] = true,
                Node::Call(_, args) | Node::Host(_, args) => todo.extend(args),
                Node::Lambda(_, body) => todo.push(*body),
                _ => {}
            }
        }
        let slots = slots
            .into_iter()
            .zip(keep)
            .map(|(v, retain)| if retain { v.into_owned() } else { Value::Null })
            .collect();
        Ok(Closure {
            terms: &self.expr.terms,
            slot,
            body,
            slots,
        })
    }

    fn prepare<'a>(
        &self,
        inputs: &'a [Value],
        host: &mut Host<'_>,
    ) -> Result<(Vec<Cow<'a, Value>>, usize), Error> {
        let e = &self.expr;
        if inputs.len() != self.arity {
            return Err(Error {
                kind: Kind::Arity,
                span: 0..e.len,
            });
        }
        let mut slots = vec![Cow::Owned(Value::Null); e.locals + self.arity];
        let mut budget = LIMIT;
        for &i in &self.used {
            let input = &inputs[i];
            charge(input, 0, &mut budget)
                .map_err(|kind| self.expr.terms[e.result].error(kind))?;
            slots[e.locals + i] = Cow::Borrowed(input);
        }

        for &(slot, root) in &e.bindings {
            if matches!(e.terms[root].node, Node::Lambda(..)) {
                continue;
            }
            slots[slot] =
                Cow::Owned(evaluate(&e.terms, root, &mut slots, &mut budget, host)?);
        }
        Ok((slots, budget))
    }
}

fn evaluate(
    terms: &[Term<'_>],
    id: Id,
    slots: &mut [Cow<'_, Value>],
    budget: &mut usize,
    host: &mut Host<'_>,
) -> Result<Value, Error> {
    use Value::*;
    let t = &terms[id];
    // Replay the original subtree near exhaustion to preserve the failing span.
    if let Some((v, cost)) = &t.folded
        && *budget >= *cost
    {
        *budget -= *cost;
        return Ok(v.clone());
    }
    *budget = budget.checked_sub(1).ok_or_else(|| t.error(Kind::Limit))?;
    let (name, args) = match &t.node {
        Node::Literal(v) => return Ok(v.clone()),
        Node::Slot(i) => {
            let v = slots[*i].as_ref();
            charge(v, 0, budget).map_err(|kind| t.error(kind))?;
            return Ok(v.clone());
        }
        Node::Lambda(..) => return Err(t.error(Kind::Type)),
        Node::Host(name, args) => {
            let values = args
                .iter()
                .map(|&i| evaluate(terms, i, slots, budget, host))
                .collect::<Result<Vec<_>, _>>()?;
            let result = host(name, &values).map_err(|kind| t.error(kind))?;
            charge(&result, 0, budget).map_err(|kind| t.error(kind))?;
            return Ok(result);
        }
        Node::Name(_) => unreachable!(),
        Node::Call(name, args) => (*name, args),
    };
    // A row lookup should copy one value, not the entire column per row.
    if name == "item"
        && let Node::Slot(slot) = terms[args[0]].node
    {
        *budget = budget
            .checked_sub(1)
            .ok_or_else(|| terms[args[0]].error(Kind::Limit))?;
        let i = evaluate(terms, args[1], slots, budget, host)?;
        let (List(list), Int(index)) = (slots[slot].as_ref(), i) else {
            return Err(t.error(Kind::Type));
        };
        let selected = value::item(list, index).map_err(|kind| t.error(kind))?;
        charge(selected, 0, budget).map_err(|kind| t.error(kind))?;
        return Ok(selected.clone());
    }
    let mut arg = |i: usize| evaluate(terms, args[i], slots, budget, host);
    match name {
        "if" | "and" | "or" => {
            let Bool(b) = arg(0)? else {
                return Err(t.error(Kind::Type));
            };
            if name == "if" {
                return arg(if b { 1 } else { 2 });
            }
            if b == (name == "or") {
                return Ok(Bool(b));
            }
            let Bool(rhs) = arg(1)? else {
                return Err(t.error(Kind::Type));
            };
            Ok(Bool(rhs))
        }
        "apply" => {
            let Node::Lambda(slot, body) = terms[args[0]].node else {
                return Err(t.error(Kind::Type));
            };
            slots[slot] = Cow::Owned(arg(1)?);
            evaluate(terms, body, slots, budget, host)
        }
        "map" | "filter" | "sort_by" => {
            let List(items) = arg(0)? else {
                return Err(t.error(Kind::Type));
            };
            let Node::Lambda(slot, body) = terms[args[1]].node else {
                return Err(t.error(Kind::Type));
            };
            let mut out = Vec::new();
            let mut keyed: Vec<(Value, Value)> = Vec::new();
            for v in items {
                slots[slot] = Cow::Owned(v);
                let result = evaluate(terms, body, slots, budget, host)?;
                if name == "sort_by" {
                    let first = keyed.first().map_or(&result, |pair| &pair.0);
                    value::compare(first, &result).map_err(|k| t.error(k))?;
                    keyed.push((
                        result,
                        std::mem::replace(&mut slots[slot], Cow::Owned(Null))
                            .into_owned(),
                    ));
                } else if name == "map" {
                    out.push(result)
                } else {
                    match result {
                        Bool(true) => out.push(
                            std::mem::replace(&mut slots[slot], Cow::Owned(Null))
                                .into_owned(),
                        ),
                        Bool(false) => {}
                        _ => return Err(t.error(Kind::Type)),
                    }
                }
            }
            if name == "sort_by" {
                // All keys were checked against the first key before sorting.
                keyed.sort_by(|a, b| value::compare(&a.0, &b.0).unwrap());
                out.extend(keyed.into_iter().map(|(_, v)| v));
            }
            Ok(List(out))
        }
        _ => {
            let values = (0..args.len())
                .map(&mut arg)
                .collect::<Result<Vec<_>, _>>()?;
            value::apply(name, values).map_err(|k| t.error(k))
        }
    }
}
