//! Branch selection, lookahead and register tests for the bundled code.
use super::{Kind, Machine, ParseError, Pattern, Result, Tok, Value, limit, string};
use std::sync::Arc;

impl Machine<'_> {
    pub(super) fn choose(&mut self, spec: &str, value: bool) -> Result<()> {
        if spec.contains('T') {
            let yes = self.arg()?;
            if value {
                if spec.ends_with('F') {
                    self.pop()?;
                }
                return self.push(yes);
            }
        }
        if spec.ends_with('F') {
            let no = self.arg()?;
            if !value {
                self.push(no)?;
            }
        }
        Ok(())
    }

    pub(super) fn cases(&mut self, spec: &str) -> Result<()> {
        let key = self.read(spec.as_bytes()[0])?;
        let pairs = self.pop()?;
        let Kind::Group(table, _) = &pairs.kind else {
            return Err(pairs.error("Missing case table"));
        };
        let default = self.pop()?;
        let (cases, rest) = table.as_chunks::<2>();
        if !rest.is_empty() {
            return Err(pairs.error("Incomplete case table"));
        }
        for pair in cases {
            let Kind::Group(test, _) = &pair[0].kind else {
                return Err(pair[0].error("Missing case value"));
            };
            if key == test.as_ref() {
                let trigger = match key.as_slice() {
                    [t] => t.origin.span(),
                    _ => None,
                };
                return self.push(pair[1].clone().contents_at(trigger));
            }
        }
        self.push(default.contents())
    }

    pub(super) fn peek(&mut self, name: &str) -> Result<()> {
        let pattern = self.pop()?;
        let yes = self.pop()?;
        let no = self.pop()?;
        let t = self
            .pending
            .last()
            .ok_or_else(|| ParseError::msg("Missing lookahead token"))?;
        let value = match pattern.name().ok() {
            Some("c_group_begin_token") => matches!(t.kind, Kind::Group(..)),
            Some("c_math_toggle_token") => t.is('$'),
            Some("c_space_token") => t.is(' '),
            Some(_) if name.starts_with("peek_catcode") => matches!(t.kind, Kind::Control(_)),
            _ => pattern == *t,
        };
        self.peeked = Some(t.clone());
        if let Some(loc) = t.origin.input() {
            self.current = Some(loc.clone());
        }
        let branch = if value {
            yes.contents_at(t.origin.span())
        } else {
            no.contents()
        };
        if value && name.ends_with("_remove") {
            self.pop()?;
        }
        self.push(branch)
    }

    pub(super) fn integer(&self, value: &[Tok]) -> Result<i32> {
        if let [t] = value
            && let Ok(key) = t.name()
            && let Some(Value::Integer(i)) = self.get(key)
        {
            return Ok(*i);
        }
        string(value)
            .parse()
            .map_err(|_| ParseError::msg("Expected an integer register or value"))
    }

    pub(super) fn test(&mut self, name: &str, spec: &str) -> Result<bool> {
        let types = spec.as_bytes();
        match name {
            "mode_if_math" => Ok(true),
            "bool_if" if spec.starts_with('n') => self.boolean(),
            "bool_if" => {
                let key = self.name()?;
                if let Some(Value::Boolean(b)) = self.get(&key) {
                    Ok(*b)
                } else {
                    Err(ParseError::msg(format!(
                        "Expected a boolean register: \\{key}"
                    )))
                }
            }
            "tl_if_empty" => Ok(self.read(types[0])?.is_empty()),
            "str_if_eq" => Ok(self.read(types[0])? == self.read(types[1])?),
            "int_compare" => {
                let list = self.arg()?;
                let i = list
                    .iter()
                    .position(|t| matches!(t.kind, Kind::Char('<' | '=' | '>')))
                    .ok_or_else(|| ParseError::msg("Expected an integer comparison"))?;
                let a = self.integer(&list[..i])?;
                let b = self.integer(&list[i + 1..])?;
                Ok(if list[i].is('=') {
                    a == b
                } else if list[i].is('>') {
                    a > b
                } else {
                    a < b
                })
            }
            _ => Err(ParseError::msg("Unsupported predicate")),
        }
    }

    pub(super) fn boolean(&mut self) -> Result<bool> {
        let mut input = self.arg()?;
        input.reverse();
        let saved = std::mem::replace(&mut self.pending, input);
        let result = self.expression(0)?;
        if !self.pending.is_empty() {
            return Err(ParseError::msg("Trailing boolean expression tokens"));
        }
        self.pending = saved;
        Ok(result)
    }

    fn expression(&mut self, depth: usize) -> Result<bool> {
        if depth > 32 {
            return Err(limit());
        }
        let mut disjunction = false;
        let mut conjunction = true;
        loop {
            let negate = self.take('!');
            let value = if self.take('(') {
                let value = self.expression(depth + 1)?;
                if !self.take(')') {
                    return Err(ParseError::msg("Unclosed boolean expression"));
                }
                value
            } else {
                let name = self.name()?;
                if let Some((name, spec)) = name.split_once("_p:") {
                    self.test(name, spec)?
                } else if let Some(Value::Boolean(b)) = self.get(&name) {
                    *b
                } else {
                    return Err(ParseError::msg(format!("Expected a predicate: \\{name}")));
                }
            };
            conjunction &= value != negate;
            if self.take('&') && self.take('&') {
                continue;
            }
            disjunction |= conjunction;
            if !(self.take('|') && self.take('|')) {
                return Ok(disjunction);
            }
            conjunction = true;
        }
    }

    pub(super) fn regex(&mut self, name: &str, spec: &str) -> Result<()> {
        if name == "regex_const" {
            let key = self.name()?;
            let expr = self.arg()?;
            let pattern = Pattern::new(expr)
                .map_err(|_| ParseError::msg(format!("Unsupported token pattern: \\{key}")))?;
            self.set(key, Value::Pattern(Arc::new(pattern)));
            return Ok(());
        }
        let pattern = if spec.starts_with('N') {
            let key = self.name()?;
            let Some(Value::Pattern(p)) = self.get(&key) else {
                return Err(ParseError::msg("Missing regular expression"));
            };
            p.clone()
        } else {
            let tokens = self.read(spec.as_bytes()[0])?;
            Arc::new(Pattern::new(tokens)?)
        };
        let data = self.read(spec.as_bytes()[1])?;
        let success = match name {
            "regex_match" => pattern.matches(&data, &mut self.fuel)?,
            "regex_replace_all" | "regex_replace_once" => {
                let key = self.name()?;
                let Some(Value::Tokens(mut tokens)) = self.get(&key).cloned() else {
                    return Err(ParseError::msg("Missing regular expression subject"));
                };
                let matched = pattern.replace(
                    &mut tokens,
                    &data,
                    name == "regex_replace_all",
                    &mut self.fuel,
                )?;
                if matched {
                    self.set(key, Value::Tokens(tokens));
                }
                matched
            }
            _ => return Err(ParseError::msg("Unsupported regular expression operation")),
        };
        self.choose(spec, success)
    }
}
