//! Numeric expressions with UTF-8 byte ranges and reusable positional bindings.
#![forbid(unsafe_code)]

use chumsky::prelude::*;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Number {
    Int(i64),
    Float(f64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Syntax,
    Overflow,
    NonFinite,
    UnknownName,
    Arity,
    DivisionByZero,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: Kind,
    pub span: Range<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Open,
    Plus,
    Neg,
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    fn precedence(self) -> u8 {
        match self {
            Self::Open => 0,
            Self::Add | Self::Sub => 1,
            Self::Mul | Self::Div => 2,
            Self::Plus | Self::Neg => 3,
        }
    }

    fn apply(self, stack: &mut Vec<Number>) -> Result<Number, Kind> {
        use Number::*;
        let b = stack.pop().unwrap();
        match self {
            Self::Plus => return Ok(b),
            Self::Neg => {
                return match b {
                    Int(n) => n.checked_neg().map(Int).ok_or(Kind::Overflow),
                    Float(n) => Ok(Float(-n)),
                };
            }
            _ => {}
        }
        let a = stack.pop().unwrap();
        if let (Int(x), Int(y)) = (a, b) {
            let result = match self {
                Self::Add => x.checked_add(y),
                Self::Sub => x.checked_sub(y),
                Self::Mul => x.checked_mul(y),
                Self::Div => return divide(x as f64, y as f64),
                _ => unreachable!(),
            };
            return result.map(Int).ok_or(Kind::Overflow);
        }
        let float = |v| match v {
            Int(n) => n as f64,
            Float(x) => x,
        };
        let (x, y) = (float(a), float(b));
        match self {
            Self::Add => finite(x + y),
            Self::Sub => finite(x - y),
            Self::Mul => finite(x * y),
            Self::Div => divide(x, y),
            _ => unreachable!(),
        }
    }
}

fn finite(x: f64) -> Result<Number, Kind> {
    x.is_finite()
        .then_some(Number::Float(x))
        .ok_or(Kind::NonFinite)
}

fn divide(x: f64, y: f64) -> Result<Number, Kind> {
    if y == 0.0 {
        Err(Kind::DivisionByZero)
    } else {
        finite(x / y)
    }
}

// Postorder keeps parsing, evaluation and destruction independent of nesting depth.
#[derive(Debug)]
enum Node<T> {
    Literal(Number),
    Input(T),
    Op(Op),
}
type Tree<T> = Vec<(Node<T>, Range<usize>)>;

#[derive(Debug)]
pub struct Expression<'a>(Tree<&'a str>);

#[derive(Debug)]
pub struct Program {
    tree: Tree<usize>,
    arity: usize,
    span: Range<usize>,
}

/// Parse one complete expression. Prefix signs bind more tightly than products.
pub fn parse(source: &str) -> Result<Expression<'_>, Error> {
    let digits = one_of('0'..='9').repeated().at_least(1);
    let decimal = digits
        .clone()
        .then(just('.').then(digits.clone()).or_not())
        .then(
            one_of("eE")
                .then(one_of("+-").or_not())
                .then(digits)
                .or_not(),
        )
        .to_slice();
    let name = any()
        .filter(|c: &char| c.is_alphabetic() || *c == '_')
        .then(
            any()
                .filter(|c: &char| c.is_alphanumeric() || *c == '_')
                .repeated(),
        )
        .to_slice();
    let token = choice((decimal, name, one_of("()+-*/").to_slice()))
        .map_with(
            |s,
             e: &mut chumsky::input::MapExtra<
                '_,
                '_,
                &str,
                extra::Err<Simple<char>>,
            >| {
                let span: SimpleSpan = e.span();
                (s, span.start..span.end)
            },
        )
        .padded();
    let tokens = token
        .repeated()
        .collect::<Vec<_>>()
        .then_ignore(end())
        .parse(source)
        .into_result()
        .map_err(|errors| {
            let span = errors[0].span();
            Error {
                kind: Kind::Syntax,
                span: span.start..span.end,
            }
        })?;
    let mut tree = Vec::new();
    let mut ops: Vec<(Op, Range<usize>)> = Vec::new();
    let mut operand = true;
    for (word, span) in tokens {
        let error = |kind| Error {
            kind,
            span: span.clone(),
        };
        if operand {
            match word {
                "(" => ops.push((Op::Open, span)),
                "-" => ops.push((Op::Neg, span)),
                "+" => ops.push((Op::Plus, span)),
                ")" | "*" | "/" => return Err(error(Kind::Syntax)),
                _ => {
                    let node = if word.as_bytes()[0].is_ascii_digit() {
                        let n = if word.contains(['.', 'e', 'E']) {
                            finite(word.parse().map_err(|_| error(Kind::Syntax))?)
                                .map_err(error)?
                        } else if word.trim_start_matches('0') == "9223372036854775808"
                            && matches!(ops.last(), Some((Op::Neg, _)))
                        {
                            let (_, sign) = ops.pop().unwrap();
                            tree.push((
                                Node::Literal(Number::Int(i64::MIN)),
                                sign.start..span.end,
                            ));
                            operand = false;
                            continue;
                        } else {
                            Number::Int(word.parse().map_err(|_| error(Kind::Overflow))?)
                        };
                        Node::Literal(n)
                    } else {
                        Node::Input(word)
                    };
                    tree.push((node, span));
                    operand = false;
                }
            }
        } else {
            let op = match word {
                "+" => Op::Add,
                "-" => Op::Sub,
                "*" => Op::Mul,
                "/" => Op::Div,
                ")" => Op::Open,
                _ => return Err(error(Kind::Syntax)),
            };
            while ops.last().is_some_and(|(top, _)| {
                *top != Op::Open && top.precedence() >= op.precedence()
            }) {
                let (top, at) = ops.pop().unwrap();
                tree.push((Node::Op(top), at));
            }
            if word == ")" {
                ops.pop().ok_or_else(|| error(Kind::Syntax))?;
            } else {
                ops.push((op, span));
                operand = true;
            }
        }
    }
    if operand || ops.iter().any(|(op, _)| *op == Op::Open) {
        return Err(Error {
            kind: Kind::Syntax,
            span: source.len()..source.len(),
        });
    }
    tree.extend(ops.into_iter().rev().map(|(op, span)| (Node::Op(op), span)));
    Ok(Expression(tree))
}

impl Expression<'_> {
    /// Bind each reference to the first matching input, retaining the original tree.
    pub fn bind(&self, names: &[&str]) -> Result<Program, Error> {
        let mut tree = Vec::with_capacity(self.0.len());
        let mut bounds = self.0[0].1.clone();
        for (node, span) in &self.0 {
            bounds.start = bounds.start.min(span.start);
            bounds.end = bounds.end.max(span.end);
            let bound = match node {
                Node::Input(name) => Node::Input(
                    names.iter().position(|n| n == name).ok_or_else(|| Error {
                        kind: Kind::UnknownName,
                        span: span.clone(),
                    })?,
                ),
                Node::Literal(n) => Node::Literal(*n),
                Node::Op(op) => Node::Op(*op),
            };
            tree.push((bound, span.clone()));
        }
        Ok(Program {
            tree,
            arity: names.len(),
            span: bounds,
        })
    }
}

impl Program {
    /// Evaluate with inputs in binding order.
    pub fn eval(&self, inputs: &[Number]) -> Result<Number, Error> {
        if inputs.len() != self.arity {
            return Err(Error {
                kind: Kind::Arity,
                span: self.span.clone(),
            });
        }
        let mut stack = Vec::new();
        for (node, span) in &self.tree {
            let result = match *node {
                Node::Literal(n) => Ok(n),
                Node::Input(i) => match inputs[i] {
                    Number::Float(x) => finite(x),
                    n => Ok(n),
                },
                Node::Op(op) => op.apply(&mut stack),
            };
            stack.push(result.map_err(|kind| Error {
                kind,
                span: span.clone(),
            })?);
        }
        Ok(stack.pop().unwrap())
    }
}
