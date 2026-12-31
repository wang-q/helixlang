//! Expansion of bundled macro definitions. Only trusted definitions are
//! executable. The front end checks user control sequences before expansion.
mod condition;
mod definitions;
pub(super) mod input;
mod pattern;
mod positions;
#[cfg(test)]
mod tests;
mod tokens;

use super::{ParseError, ParseResult as Result, SourceLocation};
use pattern::Pattern;
use std::{collections::HashMap, sync::Arc};
use tokens::{Kind, List, Origin, Reader, Tok, bind, characters, string};

fn limit() -> ParseError {
    ParseError::msg("Macro expansion resource limit exceeded")
}

pub(super) struct Fuel(usize);

impl Default for Fuel {
    fn default() -> Self {
        Self(2_000_000)
    }
}

const HEADER: &str = r"\PassOptionsToPackage{version=4}{mhchem}
    \def\protect{}\def\ensuremath#1{#1}
    \ExplSyntaxOn \cs_set_eq:NN \@typeset@protect \protect \ExplSyntaxOff";
const SOURCE: &str = include_str!("assets/mhchem.sty");
const DRIVER: &str = include_str!("assets/helixtex.tex");

fn bundled(source: &str) -> Result<Program> {
    Program::load(&format!("{HEADER}\n{source}\n{DRIVER}"))
}

static BUNDLED: std::sync::LazyLock<Result<Program>> = std::sync::LazyLock::new(|| bundled(SOURCE));

impl Fuel {
    fn spend(&mut self, n: usize) -> Result<()> {
        self.0 = self.0.checked_sub(n).ok_or_else(limit)?;
        Ok(())
    }
}

#[derive(Clone)]
enum Value {
    Definition(Arc<Definition>),
    Variant(String, String),
    Symbol(Tok),
    Tokens(List),
    Integer(i32),
    Boolean(bool),
    Pattern(Arc<Pattern>),
}

struct Definition {
    delimiters: Vec<List>,
    default: Option<List>,
    body: List,
}

type Scope = HashMap<String, Value>;

#[derive(Default)]
struct Program(Scope);

impl Program {
    fn load(source: &str) -> Result<Self> {
        let base = Self::default();
        let mut machine = Machine::new(&base, Fuel(2_000_000));
        machine.execute(Reader::definitions(source)?)?;
        if !machine.output.is_empty() {
            return Err(ParseError::msg(format!(
                "Unexpected package output: {}",
                string(&machine.output)
            )));
        }
        Ok(Self(machine.scopes.pop().unwrap()))
    }

    #[cfg(test)]
    fn run(&self, input: &str) -> Result<String> {
        let mut machine = Machine::new(self, Fuel(2_000_000));
        machine.execute(Reader::input(input, 0).list(0)?)?;
        Ok(string(&machine.output))
    }
}

struct Machine<'a> {
    base: &'a Program,
    scopes: Vec<Scope>,
    pending: List,
    output: List,
    peeked: Option<Tok>,
    current: Option<SourceLocation>,
    fuel: Fuel,
}

impl<'a> Machine<'a> {
    fn new(base: &'a Program, fuel: Fuel) -> Self {
        Self {
            base,
            scopes: vec![Scope::new()],
            pending: vec![],
            output: vec![],
            peeked: None,
            current: None,
            fuel,
        }
    }

    fn get(&self, name: &str) -> Option<&Value> {
        self.scopes
            .iter()
            .rev()
            .find_map(|s| s.get(name))
            .or_else(|| self.base.0.get(name))
    }

    fn set(&mut self, name: String, value: Value) {
        self.scopes.last_mut().unwrap().insert(name, value);
    }

    fn push(&mut self, list: List) -> Result<()> {
        self.fuel.spend(list.len())?;
        if self.pending.len() + list.len() > 65536 {
            return Err(limit());
        }
        self.pending.extend(list.into_iter().rev());
        Ok(())
    }

    fn pop(&mut self) -> Result<Tok> {
        let t = self
            .pending
            .pop()
            .ok_or_else(|| ParseError::msg("Missing macro argument"))?;
        if let Some(loc) = t.origin.input() {
            self.current = Some(loc.clone());
        }
        Ok(t)
    }

    fn take(&mut self, c: char) -> bool {
        if self.pending.last().is_some_and(|t| t.is(c)) {
            self.pending.pop();
            true
        } else {
            false
        }
    }

    fn arg(&mut self) -> Result<List> {
        while self.take(' ') {}
        Ok(self.pop()?.contents())
    }

    fn name(&mut self) -> Result<String> {
        Ok(self.pop()?.name()?.to_owned())
    }

    fn variable(&mut self) -> Result<List> {
        let key = self.name()?;
        let Some(Value::Tokens(v)) = self.get(&key) else {
            return Err(ParseError::msg(format!("Expected a token list: \\{key}")));
        };
        let value = v.clone();
        self.fuel.spend(value.len())?;
        Ok(value)
    }

    fn read(&mut self, spec: u8) -> Result<List> {
        match spec {
            b'n' => self.arg(),
            b'V' | b'N' => self.variable(),
            b'x' => {
                let list = self.arg()?;
                self.expand_list(&list)
            }
            b'o' => {
                let mut list = self.arg()?;
                if let Some(first) = list.first() {
                    match first.name().ok() {
                        Some("token_to_meaning:N") => {
                            let tok = self
                                .peeked
                                .as_ref()
                                .ok_or_else(|| ParseError::msg("Missing lookahead token"))?;
                            let text = match &tok.kind {
                                Kind::Char(c) if c.is_ascii_alphabetic() => {
                                    format!("the letter {c}")
                                }
                                Kind::Char(' ') => "blank space  ".into(),
                                Kind::Char(c) | Kind::TextGlyph(c) => format!("the character {c}"),
                                Kind::Group(..) => "begin-group character {".into(),
                                Kind::Control(_) => "macro:".into(),
                            };
                            return Ok(characters(&text));
                        }
                        Some(name) => {
                            if let Some(Value::Tokens(tokens)) = self.get(name) {
                                list.splice(..1, tokens.iter().cloned());
                            }
                        }
                        _ => {}
                    }
                }
                Ok(list)
            }
            _ => Err(ParseError::msg("Unsupported parameter expansion")),
        }
    }

    fn expand_list(&mut self, list: &[Tok]) -> Result<List> {
        let mut out = vec![];
        let mut rest = list.iter();
        while let Some(t) = rest.next() {
            match t.name().ok() {
                Some("exp_not:N") => {
                    out.push(rest.next().ok_or_else(|| t.error("Missing token"))?.clone())
                }
                Some("exp_not:V") => {
                    let key = rest
                        .next()
                        .ok_or_else(|| t.error("Missing token list"))?
                        .name()?;
                    let Some(Value::Tokens(value)) = self.get(key) else {
                        return Err(t.error(format!("Expected a token list: \\{key}")));
                    };
                    out.extend_from_slice(value);
                }
                Some(name) => match self.get(name) {
                    Some(Value::Tokens(value)) => out.extend_from_slice(value),
                    _ => out.push(t.clone()),
                },
                None => {
                    if let Kind::Group(body, _) = &t.kind {
                        out.push(Tok::group(self.expand_list(body)?));
                    } else {
                        out.push(t.clone());
                    }
                }
            }
        }
        self.fuel.spend(out.len())?;
        Ok(out)
    }

    fn assign(&mut self, name: &str, spec: &str) -> Result<()> {
        let key = self.name()?;
        let mut list = self.read(spec.as_bytes()[1])?;
        if name == "tl_put_right" {
            let local = self.scopes.last_mut().unwrap();
            if let Some(Value::Tokens(value)) = local.get_mut(&key) {
                if value.len() + list.len() > 65536 {
                    return Err(limit());
                }
                value.append(&mut list);
                return Ok(());
            }
            if let Some(Value::Tokens(previous)) = self.get(&key) {
                list.splice(..0, previous.iter().cloned());
            }
        }
        self.set(key, Value::Tokens(list));
        Ok(())
    }

    fn group_begin(&mut self) -> Result<()> {
        if self.scopes.len() > 128 {
            return Err(limit());
        }
        self.scopes.push(Scope::new());
        Ok(())
    }

    fn group_end(&mut self) -> Result<()> {
        if self.scopes.len() == 1 {
            return Err(ParseError::msg("Unexpected end of macro group"));
        }
        self.scopes.pop();
        Ok(())
    }

    fn execute(&mut self, input: List) -> Result<()> {
        self.push(input)?;
        let mut groups = vec![];
        while let Some(t) = self.pending.pop() {
            self.fuel.spend(1)?;
            if self.output.len() >= 65536 {
                return Err(limit());
            }
            if let Some(loc) = t.origin.input() {
                self.current = Some(loc.clone());
            }
            match &t.kind {
                Kind::Group(body, _) => {
                    self.group_begin()?;
                    groups.push((self.output.len(), body.is_empty()));
                    let mut brace = Tok::ch('{');
                    brace.origin = t.origin.clone();
                    self.output.push(brace);
                    self.pending.push(Tok::ch('}'));
                    self.push(t.contents())?;
                }
                Kind::Char('}') => {
                    self.group_end()?;
                    let Some((start, empty)) = groups.pop() else {
                        return Err(t.error("Unexpected closing brace in macro expansion"));
                    };
                    if !empty && self.output.len() == start + 1 {
                        self.output.pop();
                    } else {
                        self.output.push(t);
                    }
                }
                Kind::Char(_) | Kind::TextGlyph(_) => self.output.push(t),
                Kind::Control(name) => match self.get(name).cloned() {
                    Some(Value::Definition(d)) => self.invoke(&d, "", t.origin.span())?,
                    Some(Value::Variant(base, spec)) => {
                        let Some(Value::Definition(d)) = self.get(&base).cloned() else {
                            return Err(t.error("Missing base command"));
                        };
                        self.invoke(&d, &spec, t.origin.span())?;
                    }
                    Some(Value::Tokens(v)) => self.push(v)?,
                    Some(Value::Symbol(mut s)) => {
                        s.origin = t.origin;
                        self.output.push(s);
                    }
                    Some(_) => return Err(t.error("Unexpected register in macro output")),
                    None => self.primitive(t)?,
                },
            }
        }
        if self.scopes.len() != 1 || !groups.is_empty() {
            return Err(ParseError::msg("Unbalanced macro groups"));
        }
        Ok(())
    }

    fn primitive(&mut self, t: Tok) -> Result<()> {
        let command = t.name()?;
        let (name, spec) = command.split_once(':').unwrap_or((command, ""));
        match name {
            "group_begin" => self.group_begin()?,
            "group_end" => self.group_end()?,
            "tl_new" | "tl_clear" | "skip_new" | "newlength" => {
                let key = self.name()?;
                self.set(key, Value::Tokens(vec![]));
            }
            "tl_put_right" | "tl_set" | "tl_set_eq" => self.assign(name, spec)?,
            "tl_use" => {
                let value = self.variable()?;
                self.push(value)?;
            }
            "tl_map_inline" => {
                let list = self.arg()?;
                let body = self.arg()?;
                for item in list.into_iter().rev().filter(|t| !t.is(' ')) {
                    self.push(bind(&body, &[item.contents()])?)?;
                }
            }
            "int_new" | "int_set" | "int_incr" => {
                let key = self.name()?;
                let n = match name {
                    "int_set" => {
                        let list = self.arg()?;
                        self.integer(&list)?
                    }
                    "int_incr" => self
                        .integer(&[Tok::cs(&key)])?
                        .checked_add(1)
                        .ok_or_else(limit)?,
                    _ => 0,
                };
                self.set(key, Value::Integer(n));
            }
            "bool_new" | "bool_set_true" | "bool_set_false" => {
                let key = self.name()?;
                self.set(key, Value::Boolean(name == "bool_set_true"));
            }
            "bool_gset" => {
                let key = self.name()?;
                let value = self.boolean()?;
                self.scopes[0].insert(key, Value::Boolean(value));
            }
            "str_case" => self.cases(spec)?,
            "bool_if" | "tl_if_empty" | "str_if_eq" | "int_compare" | "mode_if_math" => {
                let value = self.test(name, spec)?;
                self.choose(spec, value)?;
            }
            s if s.starts_with("peek_") => self.peek(name)?,
            s if s.starts_with("regex_") => self.regex(name, spec)?,
            "msg_error" => {
                let package = string(&self.arg()?);
                let reason = string(&self.arg()?);
                let detail = if spec.len() > 2 { self.arg()? } else { vec![] };
                let supplied = detail.first().and_then(|t| t.origin.input()).cloned();
                let mut message = format!("{package} error ({reason})");
                if supplied.is_some() {
                    message.push_str(&format!(": {}", string(&detail)));
                }
                let loc = supplied
                    .or_else(|| self.peeked.as_ref()?.origin.input().cloned())
                    .or_else(|| self.current.clone());
                return Err(ParseError { message, loc });
            }
            "use_none" => {
                self.arg()?;
            }
            "c_math_subscript_token" => self.output.push(Tok::ch('_')),
            _ => {
                if !self.declaration(command)? {
                    self.output.push(t);
                }
            }
        }
        Ok(())
    }
}
