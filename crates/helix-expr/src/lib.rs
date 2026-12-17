//! Expressions with UTF-8 byte ranges and reusable positional bindings.
#![forbid(unsafe_code)]
use std::ops::Range;
mod parser;
mod value;
pub use parser::parse;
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
}

impl<'s> Expression<'s> {
    /// Resolve all input names, including references in unselected branches.
    pub fn bind(&self, names: &[&str]) -> Result<Program<'s>, Error> {
        let mut expr = self.clone();
        for term in &mut expr.terms {
            if let Node::Name(name) = term.node {
                let slot = names
                    .iter()
                    .position(|&n| n == name)
                    .ok_or_else(|| term.error(Kind::UnknownName))?;
                term.node = Node::Slot(expr.locals + slot);
            }
        }
        Ok(Program {
            expr,
            arity: names.len(),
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
        let mut slots = self.slots.clone();
        slots[self.slot] = arg;
        let mut budget = LIMIT;
        evaluate(self.terms, self.body, &mut slots, &mut budget)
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
                && !matches!(*name, "list" | "map" | "filter")
                && args.iter().all(|&a| {
                    matches!(terms[a].node, Node::Literal(_))
                        || terms[a].folded.is_some()
                })
                && let Ok(v) = evaluate(terms, i, &mut [], &mut budget)
            {
                terms[i].folded = Some((v, LIMIT - budget));
            }
        }
        copy
    }

    pub fn eval(&self, inputs: &[Value]) -> Result<Value, Error> {
        let (mut slots, mut budget) = self.prepare(inputs)?;
        evaluate(&self.expr.terms, self.expr.result, &mut slots, &mut budget)
    }

    pub fn capture(&self, inputs: &[Value]) -> Result<Closure<'_>, Error> {
        let (slots, _) = self.prepare(inputs)?;
        let t = &self.expr.terms[self.expr.result];
        let Node::Lambda(slot, body) = t.node else {
            return Err(t.error(Kind::Type));
        };
        Ok(Closure {
            terms: &self.expr.terms,
            slot,
            body,
            slots,
        })
    }

    fn prepare(&self, inputs: &[Value]) -> Result<(Vec<Value>, usize), Error> {
        let e = &self.expr;
        if inputs.len() != self.arity {
            return Err(Error {
                kind: Kind::Arity,
                span: 0..e.len,
            });
        }
        let mut slots = vec![Value::Null; e.locals];
        let mut budget = LIMIT;
        for input in inputs {
            charge(input, 0, &mut budget)
                .map_err(|kind| self.expr.terms[e.result].error(kind))?;
            slots.push(input.clone());
        }

        for &(slot, root) in &e.bindings {
            if matches!(e.terms[root].node, Node::Lambda(..)) {
                continue;
            }
            slots[slot] = evaluate(&e.terms, root, &mut slots, &mut budget)?;
        }
        Ok((slots, budget))
    }
}

fn evaluate(
    terms: &[Term<'_>],
    id: Id,
    slots: &mut [Value],
    budget: &mut usize,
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
            let v = &slots[*i];
            charge(v, 0, budget).map_err(|kind| t.error(kind))?;
            return Ok(v.clone());
        }
        Node::Lambda(..) => return Err(t.error(Kind::Type)),
        Node::Name(_) => unreachable!(),
        Node::Call(name, args) => (*name, args),
    };
    let mut arg = |i: usize| evaluate(terms, args[i], slots, budget);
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
            slots[slot] = arg(1)?;
            evaluate(terms, body, slots, budget)
        }
        "map" | "filter" => {
            let List(items) = arg(0)? else {
                return Err(t.error(Kind::Type));
            };
            let Node::Lambda(slot, body) = terms[args[1]].node else {
                return Err(t.error(Kind::Type));
            };
            let mut out = Vec::new();
            for v in items {
                slots[slot] = v;
                let result = evaluate(terms, body, slots, budget)?;
                if name == "map" {
                    out.push(result)
                } else {
                    match result {
                        Bool(true) => {
                            out.push(std::mem::replace(&mut slots[slot], Null))
                        }
                        Bool(false) => {}
                        _ => return Err(t.error(Kind::Type)),
                    }
                }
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
