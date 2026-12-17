use super::*;
use chumsky::prelude::*;

pub fn parse(source: &str) -> Result<Expression<'_>, Error> {
    parse_with_functions(source, &[])
}

/// Register host call signatures. Implementations are supplied at evaluation time.
pub fn parse_with_functions<'s>(
    source: &'s str,
    functions: &[(&str, usize)],
) -> Result<Expression<'s>, Error> {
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
    let token = choice((
        decimal,
        just("q(")
            .then(none_of("()").repeated())
            .then(just(')'))
            .to_slice(),
        just("'")
            .then(none_of("'").repeated())
            .then(just("'"))
            .to_slice(),
        just("//").then(none_of("\n").repeated()).to_slice(),
        name,
        just('"')
            .then(none_of("\"").repeated())
            .then(just('"'))
            .to_slice(),
        choice((
            just("++"),
            just("**"),
            just("=="),
            just("!="),
            just("<="),
            just(">="),
            just("=>"),
        ))
        .to_slice(),
        one_of("().%+-*/<>=;,[]|").to_slice(),
    ))
    .map_with(
        |s, e: &mut chumsky::input::MapExtra<'_, '_, &str, extra::Err<Simple<char>>>| {
            let span: SimpleSpan = e.span();
            (s, span.start..span.end)
        },
    )
    .padded();
    let mut tokens = token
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
    tokens.retain(|(word, _)| !word.starts_with("//"));
    let mut pairs = vec![0; tokens.len()];
    let mut opens = Vec::new();
    for (i, (word, _)) in tokens.iter().enumerate() {
        match *word {
            "(" => opens.push(i),
            ")" => {
                if let Some(start) = opens.pop() {
                    pairs[start] = i
                }
            }
            _ => {}
        }
    }
    let mut p = Reader {
        functions,
        tokens,
        pairs,
        i: 0,
        scope: Vec::new(),
        expr: Expression {
            terms: vec![],
            bindings: vec![],
            result: 0,
            locals: 0,
            len: source.len(),
        },
    };
    while p.word() == "let" {
        p.i += 1;
        let name = p.word();
        if !ident(name) {
            return Err(p.err(Kind::Syntax));
        }
        if p.scope.iter().any(|&(n, _)| n == name) {
            return Err(p.err(Kind::Duplicate));
        }
        p.i += 1;
        p.expect("=")?;
        let root = p.read(0, 0)?;
        p.expect(";")?;
        let slot = p.expr.locals;
        p.expr.locals += 1;
        p.expr.bindings.push((slot, root));
        p.scope.push((name, slot));
    }
    p.expr.result = p.read(0, 0)?;
    if !p.word().is_empty() {
        return Err(p.err(Kind::Syntax));
    }
    Ok(p.expr)
}

fn ident(s: &str) -> bool {
    !matches!(s, "true" | "false" | "null" | "and" | "or" | "not" | "let")
        && s.starts_with(|c: char| c.is_alphabetic() || c == '_')
}

struct Reader<'s, 'f> {
    functions: &'f [(&'f str, usize)],
    tokens: Vec<(&'s str, Range<usize>)>,
    pairs: Vec<usize>,
    i: usize,
    scope: Vec<(&'s str, usize)>,
    expr: Expression<'s>,
}
impl<'s> Reader<'s, '_> {
    fn word(&self) -> &'s str {
        self.tokens.get(self.i).map_or("", |x| x.0)
    }
    fn span(&self) -> Range<usize> {
        self.tokens
            .get(self.i)
            .map_or(self.expr.len..self.expr.len, |x| x.1.clone())
    }
    fn err(&self, kind: Kind) -> Error {
        Error {
            kind,
            span: self.span(),
        }
    }
    fn expect(&mut self, s: &str) -> Result<(), Error> {
        if self.word() != s {
            return Err(self.err(Kind::Syntax));
        }
        self.i += 1;
        Ok(())
    }
    fn push(&mut self, node: Node<'s>, span: Range<usize>) -> Result<Id, Error> {
        let depth = match &node {
            Node::Call(_, args) | Node::Host(_, args) => {
                args.iter()
                    .map(|&i| self.expr.terms[i].depth)
                    .max()
                    .unwrap_or(0)
                    + 1
            }
            Node::Lambda(_, i) => self.expr.terms[*i].depth + 1,
            _ => 0,
        };
        if depth > 96 {
            return Err(Error {
                kind: Kind::Limit,
                span,
            });
        }
        let id = self.expr.terms.len();
        self.expr.terms.push(Term {
            node,
            span,
            depth,
            folded: None,
        });
        Ok(id)
    }
    fn call(
        &mut self,
        name: &'s str,
        span: Range<usize>,
        mut args: Vec<Id>,
        depth: usize,
    ) -> Result<Id, Error> {
        let close = if name == "[" {
            "]"
        } else {
            self.expect("(")?;
            ")"
        };
        if self.word() != close {
            loop {
                args.push(self.read(0, depth + 1)?);
                if self.word() != "," {
                    break;
                }
                self.i += 1;
            }
        }
        self.expect(close)?;
        if let Some(id) = self.lambda(name) {
            if args.len() != 1 {
                return Err(Error {
                    kind: Kind::Arity,
                    span,
                });
            }
            return self.push(Node::Call("apply", vec![id, args[0]]), span);
        }
        let arity = match name {
            "[" => return self.push(Node::Call("list", args), span),
            "if" => 3,
            "sort_by" | "map" | "filter" | "item" | "min" | "max" => 2,
            "abs" | "sqrt" | "count" | "len" | "sort" | "first" | "last" | "sin_deg"
            | "sin_rad" => 1,
            _ => {
                let Some((_, arity)) = self.functions.iter().find(|(n, _)| *n == name)
                else {
                    return Err(Error {
                        kind: Kind::UnknownName,
                        span,
                    });
                };
                if args.len() != *arity {
                    return Err(Error {
                        kind: Kind::Arity,
                        span,
                    });
                }
                return self.push(Node::Host(name, args), span);
            }
        };
        if args.len() != arity {
            return Err(Error {
                kind: Kind::Arity,
                span,
            });
        }
        self.push(Node::Call(name, args), span)
    }

    fn lambda(&self, name: &str) -> Option<Id> {
        let &(_, slot) = self.scope.iter().rev().find(|&&(n, _)| n == name)?;
        let &(_, root) = self.expr.bindings.iter().find(|&&(i, _)| i == slot)?;
        matches!(self.expr.terms[root].node, Node::Lambda(..)).then_some(root)
    }
    fn read(&mut self, min: u8, depth: usize) -> Result<Id, Error> {
        if depth > 96 {
            return Err(self.err(Kind::Limit));
        }
        let word = self.word();
        let span = self.span();
        if word.is_empty() {
            return Err(self.err(Kind::Syntax));
        }
        self.i += 1;
        let mut left = match word {
            "(" => {
                // Collapse redundant parentheses without recursing once per pair.
                let mut n = 1;
                while self.word() == "("
                    && self.pairs[self.i] + 1 == self.pairs[self.i - 1]
                {
                    n += 1;
                    self.i += 1
                }
                let inner = self.read(0, depth + 1)?;
                for _ in 0..n {
                    self.expect(")")?
                }
                inner
            }
            "[" => self.call(word, span, vec![], depth)?,
            "-" if self.word().trim_start_matches('0') == "9223372036854775808" => {
                let end = self.span().end;
                self.i += 1;
                self.push(Node::Literal(Value::Int(i64::MIN)), span.start..end)?
            }
            "-" | "+" | "not" => {
                let x = self.read(if word == "not" { 4 } else { 8 }, depth + 1)?;
                self.push(Node::Call(word, vec![x]), span)?
            }
            "true" | "false" => {
                self.push(Node::Literal(Value::Bool(word == "true")), span)?
            }
            "null" => self.push(Node::Literal(Value::Null), span)?,
            _ if word.starts_with('"') || word.starts_with("'") => self.push(
                Node::Literal(Value::Text(word[1..word.len() - 1].into())),
                span,
            )?,
            _ if word.starts_with("q(") => self.push(
                Node::Literal(Value::Text(word[2..word.len() - 1].into())),
                span,
            )?,
            _ if word.as_bytes()[0].is_ascii_digit() => {
                let v = if word.contains(['.', 'e', 'E']) {
                    let x = word.parse().map_err(|_| Error {
                        kind: Kind::Syntax,
                        span: span.clone(),
                    })?;
                    value::finite(x).map_err(|kind| Error {
                        kind,
                        span: span.clone(),
                    })?
                } else {
                    Value::Int(word.parse().map_err(|_| Error {
                        kind: Kind::Overflow,
                        span: span.clone(),
                    })?)
                };
                self.push(Node::Literal(v), span)?
            }
            _ if ident(word) => match self.word() {
                "(" => self.call(word, span, vec![], depth)?,
                "=>" => {
                    self.i += 1;
                    let slot = self.expr.locals;
                    self.expr.locals += 1;
                    self.scope.push((word, slot));
                    let body = self.read(0, depth + 1)?;
                    self.scope.pop();
                    self.push(Node::Lambda(slot, body), span)?
                }
                _ if self.lambda(word).is_some() => self.lambda(word).unwrap(),
                _ => {
                    let node = self
                        .scope
                        .iter()
                        .rev()
                        .find(|&&(n, _)| n == word)
                        .map_or(Node::Name(word), |&(_, i)| Node::Slot(i));
                    self.push(node, span)?
                }
            },
            _ => {
                return Err(Error {
                    kind: Kind::Syntax,
                    span,
                });
            }
        };
        let mut compared = false;
        loop {
            let op = self.word();
            let prec = match op {
                "|" => 1,
                "or" => 2,
                "and" => 3,
                "eq" | "ne" | "lt" | "le" | "gt" | "ge" | "==" | "!=" | "<" | ">"
                | "<=" | ">=" => 4,
                "++" => 5,
                "+" | "-" => 6,
                "*" | "/" | "%" => 7,
                "**" => 9,
                "." => 10,
                _ => break,
            };
            if prec < min {
                break;
            }
            if prec == 4 && compared {
                return Err(self.err(Kind::Syntax));
            }
            compared = prec == 4;
            let at = self.span();
            self.i += 1;
            if matches!(op, "|" | ".") {
                let name = self.word();
                let loc = self.span();
                if !ident(name) {
                    return Err(self.err(Kind::Syntax));
                }
                self.i += 1;
                left = self.call(name, loc, vec![left], depth)?;
            } else {
                let rhs =
                    self.read(if op == "**" { prec } else { prec + 1 }, depth + 1)?;
                left = self.push(Node::Call(op, vec![left, rhs]), at)?;
            }
        }
        Ok(left)
    }
}
