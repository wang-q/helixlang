//! The token-pattern subset used by the bundled definitions. Patterns match
//! control sequences and group boundaries without stringifying the input.
use super::{Fuel, Kind, List, ParseError, Result, Tok, tokens::string};

#[derive(Clone, Debug)]
enum Class {
    Any,
    Char(char),
    Control(Vec<String>),
    Ranges(bool, Vec<(char, char)>),
}

impl Class {
    fn accepts(&self, t: &Tok) -> bool {
        match self {
            Self::Any => true,
            Self::Char(c) => t.is(*c),
            Self::Control(names) => {
                matches!(&t.kind, Kind::Control(s) if names.iter().any(|n| n == s.as_ref()))
            }
            Self::Ranges(neg, ranges) => {
                *neg != matches!(t.kind, Kind::Char(c) if ranges.iter().any(|&(lo, hi)| lo <= c && c <= hi))
            }
        }
    }
}

#[derive(Debug)]
enum Expr {
    Start,
    End,
    Token(Class),
    Either(Vec<Expr>),
    Sequence(Vec<Expr>),
    Capture(usize, Box<Expr>),
    Repeat(Box<Expr>, usize, Option<usize>, bool),
}

struct Compiler<'a> {
    input: &'a [Tok],
    captures: usize,
}

fn invalid() -> ParseError {
    ParseError::msg("Unsupported token regular expression")
}

impl<'a> Compiler<'a> {
    fn take(&mut self, c: char) -> bool {
        if self.input.first().is_some_and(|t| t.is(c)) {
            self.input = &self.input[1..];
            true
        } else {
            false
        }
    }

    fn next(&mut self) -> Result<&'a Tok> {
        let (head, rest) = self.input.split_first().ok_or_else(invalid)?;
        self.input = rest;
        Ok(head)
    }

    fn escaped(&mut self) -> Result<char> {
        match &self.next()?.kind {
            Kind::Char(c) => Ok(*c),
            Kind::Control(s) => match s.as_ref() {
                "cB" | "cE" => {
                    self.next()?;
                    Ok(if s.as_ref() == "cB" { '{' } else { '}' })
                }
                word if word.len() == 1 && !word.as_bytes()[0].is_ascii_alphabetic() => {
                    Ok(word.as_bytes()[0] as char)
                }
                _ => Err(invalid()),
            },
            _ => Err(invalid()),
        }
    }

    fn atom(&mut self) -> Result<Expr> {
        if self.take('(') {
            if self.take('?') {
                return Err(invalid());
            }
            self.captures += 1;
            if self.captures > 9 {
                return Err(invalid());
            }
            let n = self.captures;
            let item = self.expression()?;
            if !self.take(')') {
                return Err(invalid());
            }
            return Ok(Expr::Capture(n, Box::new(item)));
        }
        if self.take('[') {
            let neg = self.take('^');
            let mut ranges = Vec::new();
            let mut options = Vec::new();
            while !self.take(']') {
                if self.input.first().and_then(|t| t.name().ok()) == Some("c") {
                    if neg {
                        return Err(invalid());
                    }
                    options.push(self.atom()?);
                    continue;
                }
                let lo = self.escaped()?;
                let hi = if self.take('-') { self.escaped()? } else { lo };
                if hi < lo {
                    return Err(invalid());
                }
                ranges.push((lo, hi));
            }
            options.push(Expr::Token(Class::Ranges(neg, ranges)));
            return Ok(Expr::Either(options));
        }
        if self.take('.') {
            return Ok(Expr::Token(Class::Any));
        }
        match self.input.first().and_then(|t| t.name().ok()) {
            Some("A") => {
                self.next()?;
                Ok(Expr::Start)
            }
            Some("Z") => {
                self.next()?;
                Ok(Expr::End)
            }
            Some("c") => {
                self.next()?;
                let Kind::Group(names, _) = &self.next()?.kind else {
                    return Err(invalid());
                };
                let names = string(names).replace(r"\\", r"\");
                Ok(Expr::Token(Class::Control(
                    names.split('|').map(str::to_owned).collect(),
                )))
            }
            _ => Ok(Expr::Token(Class::Char(self.escaped()?))),
        }
    }

    fn expression(&mut self) -> Result<Expr> {
        let mut options = Vec::new();
        loop {
            let mut terms = Vec::new();
            while self.input.first().is_some_and(|t| !t.is(')') && !t.is('|')) {
                let atom = self.atom()?;
                let (min, max) = if self.take('*') {
                    (0, None)
                } else if self.take('+') {
                    (1, None)
                } else if self.take('?') {
                    (0, Some(1))
                } else if let Some(Tok {
                    kind: Kind::Group(g, _),
                    ..
                }) = self.input.first()
                {
                    let bounds = string(g);
                    let (lo, hi) = bounds.split_once(',').unwrap_or((&bounds, &bounds));
                    let lo = lo.parse::<usize>().map_err(|_| invalid())?;
                    let hi = hi.parse::<usize>().map_err(|_| invalid())?;
                    if hi < lo || hi > 64 {
                        return Err(invalid());
                    }
                    self.next()?;
                    (lo, Some(hi))
                } else {
                    terms.push(atom);
                    continue;
                };
                terms.push(Expr::Repeat(Box::new(atom), min, max, self.take('?')));
            }
            options.push(Expr::Sequence(terms));
            if !self.take('|') {
                break;
            }
        }
        Ok(Expr::Either(options))
    }
}

#[derive(Debug)]
enum Op {
    Accept,
    Match(Class, usize),
    Split(usize, usize),
    Save(usize, usize),
    Start(usize),
    End(usize),
}

#[derive(Debug)]
pub(super) struct Pattern {
    captures: usize,
    code: Vec<Op>,
    start: usize,
}

type Captures = [usize; 20];
const UNSET: usize = usize::MAX;

impl Pattern {
    pub fn new(mut tokens: List) -> Result<Self> {
        // l3regex ignores literal spaces. An escaped space is a control token.
        tokens.retain(|t| !t.is(' '));
        Self::from_tokens(&tokens).map_err(|mut err| {
            err.loc = tokens.first().and_then(|t| t.origin.input()).cloned();
            err
        })
    }

    fn from_tokens(tokens: &[Tok]) -> Result<Self> {
        let mut c = Compiler {
            input: tokens,
            captures: 0,
        };
        let expr = c.expression()?;
        if !c.input.is_empty() {
            return Err(invalid());
        }
        let mut p = Self {
            captures: c.captures,
            code: vec![Op::Accept],
            start: 0,
        };
        p.start = p.compile(&expr, 0)?;
        Ok(p)
    }
    fn op(&mut self, op: Op) -> Result<usize> {
        if self.code.len() > 2048 {
            return Err(invalid());
        }
        self.code.push(op);
        Ok(self.code.len() - 1)
    }
    // Compile backwards, so that all branch targets except a loop back-edge
    // are known when the instruction is written.
    fn compile(&mut self, expr: &Expr, mut next: usize) -> Result<usize> {
        match expr {
            Expr::Token(class) => self.op(Op::Match(class.clone(), next)),
            Expr::Start => self.op(Op::Start(next)),
            Expr::End => self.op(Op::End(next)),
            Expr::Sequence(body) => body.iter().rev().try_fold(next, |n, e| self.compile(e, n)),
            Expr::Either(branches) => {
                let (last, rest) = branches.split_last().unwrap();
                let mut entry = self.compile(last, next)?;
                for x in rest.iter().rev() {
                    let start = self.compile(x, next)?;
                    entry = self.op(Op::Split(start, entry))?;
                }
                Ok(entry)
            }
            Expr::Capture(id, expr) => {
                let end = self.op(Op::Save(id * 2 + 1, next))?;
                let entry = self.compile(expr, end)?;
                self.op(Op::Save(id * 2, entry))
            }
            Expr::Repeat(body, min, max, lazy) => {
                let fork = |entry, exit| {
                    if *lazy {
                        Op::Split(exit, entry)
                    } else {
                        Op::Split(entry, exit)
                    }
                };
                if let Some(max) = max {
                    let exit = next;
                    for _ in *min..*max {
                        let start = self.compile(body, next)?;
                        next = self.op(fork(start, exit))?;
                    }
                } else {
                    let id = self.op(Op::Accept)?;
                    let start = self.compile(body, id)?;
                    self.code[id] = fork(start, next);
                    next = id;
                }
                for _ in 0..*min {
                    next = self.compile(body, next)?;
                }
                Ok(next)
            }
        }
    }

    // Prioritized NFA search. Each (instruction, position) is visited once.
    fn find(&self, data: &[Tok], from: usize, fuel: &mut Fuel) -> Result<Option<Captures>> {
        let mut seen = std::collections::HashSet::new();
        let mut pending = Vec::new();
        let mut caps = [UNSET; 20];
        for pos in from..=data.len() {
            caps[0] = pos;
            pending.push((self.start, pos, caps));
            while let Some((pc, i, mut c)) = pending.pop() {
                fuel.spend(1)?;
                if seen.len() > 100_000 || pending.len() > 32768 {
                    return Err(super::limit());
                }
                if !seen.insert((pc, i)) {
                    continue;
                }
                match &self.code[pc] {
                    Op::Accept => {
                        c[1] = i;
                        return Ok(Some(c));
                    }
                    Op::Match(class, n) if data.get(i).is_some_and(|t| class.accepts(t)) => {
                        pending.push((*n, i + 1, c))
                    }
                    Op::Start(n) if i == 0 => pending.push((*n, i, c)),
                    Op::End(n) if i == data.len() => pending.push((*n, i, c)),
                    Op::Split(a, b) => {
                        pending.push((*b, i, c));
                        pending.push((*a, i, c));
                    }
                    Op::Save(k, n) => {
                        c[*k] = i;
                        pending.push((*n, i, c));
                    }
                    _ => {}
                }
            }
            if matches!(self.code[self.start], Op::Start(_)) {
                break;
            }
        }
        Ok(None)
    }

    pub fn matches(&self, data: &[Tok], fuel: &mut Fuel) -> Result<bool> {
        let data = flat(data, fuel)?;
        Ok(self.find(&data, 0, fuel)?.is_some())
    }

    pub fn replace(
        &self,
        data: &mut List,
        replacement: &[Tok],
        all: bool,
        fuel: &mut Fuel,
    ) -> Result<bool> {
        let input = flat(data, fuel)?;
        let mut out = List::new();
        let mut pos = 0;
        let mut matched = false;
        while let Some(cap) = self.find(&input, pos, fuel)? {
            let (start, end) = (cap[0], cap[1]);
            if start == end {
                return Err(ParseError::msg(
                    "A replacement must consume at least one token",
                ));
            }
            matched = true;
            append(&mut out, &input[pos..start], fuel)?;
            let origin = input[start].origin.clone();
            let mut parts = replacement.iter();
            while let Some(t) = parts.next() {
                let mut token = match &t.kind {
                    Kind::Control(s) if s.len() == 1 && s.as_bytes()[0].is_ascii_digit() => {
                        let index = (s.as_bytes()[0] - b'0') as usize;
                        if index > self.captures {
                            return Err(t.error(format!("Undefined capture group {index}")));
                        }
                        let k = 2 * index;
                        if cap[k] != UNSET {
                            append(&mut out, &input[cap[k]..cap[k + 1]], fuel)?;
                        }
                        continue;
                    }
                    Kind::Control(s) if s.as_ref() == "c" => {
                        let Kind::Group(name, _) = &parts.next().ok_or_else(invalid)?.kind else {
                            return Err(invalid());
                        };
                        Tok::cs(&string(name))
                    }
                    Kind::Control(s) if matches!(s.as_ref(), "cB" | "cE") => {
                        parts.next().ok_or_else(invalid)?;
                        Tok::ch(if s.as_ref() == "cB" { '{' } else { '}' })
                    }
                    _ => t.clone(),
                };
                token.origin = origin.clone();
                append(&mut out, std::slice::from_ref(&token), fuel)?;
            }
            pos = end;
            if !all {
                break;
            }
        }
        if matched {
            append(&mut out, &input[pos..], fuel)?;
            *data = regroup(out)?;
        }
        Ok(matched)
    }
}

fn append(out: &mut List, tokens: &[Tok], fuel: &mut Fuel) -> Result<()> {
    if out.len() + tokens.len() > 65_536 {
        return Err(super::limit());
    }
    fuel.spend(tokens.len())?;
    out.extend_from_slice(tokens);
    Ok(())
}

fn flat(data: &[Tok], fuel: &mut Fuel) -> Result<List> {
    fn flatten(data: &[Tok], out: &mut List, fuel: &mut Fuel) -> Result<()> {
        for t in data {
            if let Kind::Group(body, _) = &t.kind {
                let mut brace = Tok::ch('{');
                brace.origin = t.origin.clone();
                append(out, std::slice::from_ref(&brace), fuel)?;
                flatten(body, out, fuel)?;
                brace.kind = Kind::Char('}');
                append(out, &[brace], fuel)?;
            } else {
                append(out, std::slice::from_ref(t), fuel)?;
            }
        }
        Ok(())
    }
    let mut out = List::new();
    flatten(data, &mut out, fuel)?;
    Ok(out)
}

fn regroup(input: List) -> Result<List> {
    let mut stack = Vec::new();
    let mut current = List::new();
    for t in input {
        if t.is('{') {
            if stack.len() >= 48 {
                return Err(super::limit());
            }
            stack.push((std::mem::take(&mut current), t.origin));
        } else if t.is('}') {
            let Some((mut outer, origin)) = stack.pop() else {
                return Err(invalid());
            };
            let mut g = Tok::group(current);
            g.origin = origin;
            outer.push(g);
            current = outer;
        } else {
            current.push(t);
        }
    }
    if !stack.is_empty() {
        return Err(invalid());
    }
    Ok(current)
}
