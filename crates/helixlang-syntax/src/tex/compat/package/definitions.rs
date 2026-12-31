//! Trusted declarations, scopes, argument scanning and package options.
use super::{
    Definition, Kind, List, Machine, Origin, ParseError, Result, SourceLocation, Tok, Value, bind,
    string, tokens::inherit,
};
use std::sync::Arc;

impl Machine<'_> {
    fn until(&mut self, sep: &[Tok]) -> Result<List> {
        let mut list = vec![];
        while !self.pending.iter().rev().take(sep.len()).eq(sep) {
            list.push(self.pop().map_err(|_| {
                ParseError::msg(format!("Missing macro delimiter {}", string(sep)))
            })?);
        }
        self.pending.truncate(self.pending.len() - sep.len());
        if list.len() == 1 {
            Ok(list.pop().unwrap().contents())
        } else {
            Ok(list)
        }
    }

    fn optional(&mut self) -> Result<Option<List>> {
        if self.take('[') {
            self.until(&[Tok::ch(']')]).map(Some)
        } else {
            Ok(None)
        }
    }

    pub(super) fn invoke(
        &mut self,
        definition: &Definition,
        spec: &str,
        call: Option<&SourceLocation>,
    ) -> Result<()> {
        let mut args = Vec::with_capacity(definition.delimiters.len());
        for (i, separator) in definition.delimiters.iter().enumerate() {
            let value = if i == 0
                && let Some(default) = &definition.default
            {
                self.optional()?.unwrap_or_else(|| default.clone())
            } else if !separator.is_empty() {
                self.until(separator)?
            } else {
                match spec.as_bytes().get(i) {
                    Some(b'c') => vec![Tok::cs(&string(&self.arg()?))],
                    Some(b'V' | b'o') => self.read(spec.as_bytes()[i])?,
                    _ => self.arg()?,
                }
            };
            self.fuel.spend(value.len())?;
            args.push(value);
        }
        self.push(inherit(bind(&definition.body, &args)?, call))
    }

    fn define(&mut self, name: String, delimiters: Vec<List>, default: Option<List>, body: List) {
        self.set(
            name,
            Value::Definition(Arc::new(Definition {
                delimiters,
                default,
                body,
            })),
        );
    }

    fn definition(&mut self) -> Result<()> {
        let name = self.name()?;
        let mut delimiters: Vec<List> = vec![];
        loop {
            let t = self.pop()?;
            if matches!(t.kind, Kind::Group(..)) {
                self.define(name, delimiters, None, t.contents());
                return Ok(());
            }
            if t.is('#') {
                let index = self.pop()?;
                if delimiters.len() >= 9 || !index.is((b'1' + delimiters.len() as u8) as char) {
                    return Err(index.error("Invalid parameter number"));
                }
                delimiters.push(vec![]);
            } else {
                delimiters
                    .last_mut()
                    .ok_or_else(|| t.error("Expected a parameter number"))?
                    .push(t);
            }
        }
    }

    fn new_command(&mut self) -> Result<()> {
        self.take('*');
        let list = self.arg()?;
        let [cmd] = list.as_slice() else {
            return Err(ParseError::msg("Expected a command name"));
        };
        let count = match self.optional()? {
            Some(tokens) => self.integer(&tokens)?,
            None => 0,
        };
        if !(0..=9).contains(&count) {
            return Err(cmd.error("Invalid macro argument count"));
        }
        let default = self.optional()?;
        let body = self.arg()?;
        self.define(
            cmd.name()?.into(),
            vec![vec![]; count as usize],
            default,
            body,
        );
        Ok(())
    }

    fn variant(&mut self) -> Result<()> {
        let base = self.name()?;
        let spec = string(&self.arg()?);
        let (name, original) = base
            .split_once(':')
            .ok_or_else(|| ParseError::msg("Missing argument specification"))?;
        if let Some(Value::Definition(_)) = self.get(&base) {
            let variant = format!("{name}:{spec}");
            self.set(variant, Value::Variant(base, spec));
        } else if !matches!(
            name,
            "regex_match" | "regex_replace_all" | "str_if_eq" | "str_case"
        ) || spec.len() > original.len()
        {
            return Err(ParseError::msg(format!(
                "Unsupported command variant for \\{base}"
            )));
        }
        Ok(())
    }

    fn constructed_name(&mut self) -> Result<()> {
        let mut list = self.until(&[Tok::cs("endcsname")])?;
        list.retain(|t| t.name().ok() != Some("expandafter"));
        let mut command = Tok::cs(&string(&list));
        if let Some(loc) = list.first().and_then(|t| t.origin.span()) {
            command.origin = Origin::Generated(loc.clone());
        }
        self.pending.push(command);
        Ok(())
    }

    fn ifx(&mut self) -> Result<()> {
        let a = self.pop()?;
        let b = self.pop()?;
        let same = a == b
            || matches!((self.get(a.name()?),self.get(b.name()?)),
            (Some(Value::Definition(x)),Some(Value::Definition(y))) if Arc::ptr_eq(x,y));
        let mut depth = 0;
        let mut active = same;
        let mut out = vec![];
        loop {
            let t = self.pop()?;
            match t.name().ok() {
                Some("ifx") => depth += 1,
                Some("fi") if depth == 0 => break,
                Some("fi") => depth -= 1,
                Some("else") if depth == 0 => {
                    active = !active;
                    continue;
                }
                _ => {}
            }
            if active {
                out.push(t);
            }
        }
        self.push(out)
    }

    fn keys(&mut self, namespace: &str, list: &[Tok], define: bool) -> Result<()> {
        let mut instructions = vec![];
        for pair in list.split(|t| t.is(',')).filter(|p| !p.is_empty()) {
            let index = pair.iter().position(|t| t.is('=')).unwrap_or(pair.len());
            let field = string(&pair[..index]);
            let value = match pair.get(index + 1..).unwrap_or_default() {
                [v] => v.clone().contents(),
                values => values.to_vec(),
            };
            let (key, kind) = if define {
                field
                    .split_once('.')
                    .ok_or_else(|| ParseError::msg("Invalid key declaration"))?
            } else {
                (field.as_str(), "set")
            };
            let name = format!("key/{namespace}/{key}");
            match kind {
                "int_set:N" | "tl_set:N" | "dim_set:N" => {
                    let mut body = vec![Tok::cs(if kind == "int_set:N" {
                        "int_set:Nn"
                    } else {
                        "tl_set:Nn"
                    })];
                    body.extend(value);
                    body.push(Tok::group(vec![Tok::ch('#'), Tok::ch('1')]));
                    self.define(name, vec![vec![]], None, body);
                }
                "code:n" => self.define(name, vec![vec![]], None, value),
                "initial:n" | "set" => {
                    let name = if self.get(&name).is_some() {
                        name
                    } else {
                        format!("{name}/{}", string(&value))
                    };
                    if self.get(&name).is_none() {
                        return Err(ParseError::msg(format!("Unknown package option {name}")));
                    }
                    instructions.push(Tok::cs(&name));
                    instructions.push(Tok::group(value));
                }
                "value_required:n" | "default:n" | "choice:" => {}
                _ => return Err(ParseError::msg(format!("Unsupported key property {kind}"))),
            }
        }
        self.push(instructions)
    }

    pub(super) fn declaration(&mut self, command: &str) -> Result<bool> {
        match command {
            "def" | "cs_new:Npn" | "cs_new_protected:Npn" | "cs_set_protected:Npn" => {
                self.definition()?
            }
            "newcommand" => self.new_command()?,
            "cs_generate_variant:Nn" => self.variant()?,
            "cs_set_eq:NN" => {
                let key = self.name()?;
                let t = self.pop()?;
                let value = self.get(t.name()?).cloned().unwrap_or(Value::Symbol(t));
                self.set(key, value);
            }
            "csname" => self.constructed_name()?,
            "ifx" => self.ifx()?,
            "expandafter" | "exp_after:wN" => {
                let delayed = self.pop()?;
                let t = self.pop()?;
                if t.name()? == "csname" {
                    self.constructed_name()?;
                } else if let Some(Value::Tokens(list)) = self.get(t.name()?) {
                    self.push(list.clone())?;
                } else {
                    return Err(t.error("Expected an expandable token list"));
                }
                self.pending.push(delayed);
            }
            "ProvidesPackage" | "RequirePackage" => {
                let package = string(&self.arg()?);
                self.optional()?;
                if command == "RequirePackage"
                    && !matches!(
                        package.as_str(),
                        "expl3" | "l3keys2e" | "calc" | "amsmath" | "chemgreek" | "graphics"
                    )
                {
                    return Err(ParseError::msg(format!(
                        "Unknown package dependency {package}"
                    )));
                }
            }
            "DeclareMathSymbol" => {
                let symbol = self.arg()?;
                let class = self.arg()?;
                let font = self.arg()?;
                let code = self.arg()?;
                let [t] = symbol.as_slice() else {
                    return Err(ParseError::msg("Expected a math symbol"));
                };
                if string(&class) != "0" || string(&font) != "operators" {
                    return Err(t.error("Unsupported symbol font"));
                }
                let c = char::from_u32(self.integer(&code)? as u32)
                    .ok_or_else(|| t.error("Invalid symbol code"))?;
                let glyph = Tok {
                    kind: Kind::TextGlyph(c),
                    origin: Origin::Definition,
                };
                self.set(t.name()?.into(), Value::Symbol(glyph));
            }
            "keys_define:nn" | "keys_set:nn" => {
                let namespace = string(&self.arg()?);
                let list = self.arg()?;
                self.keys(&namespace, &list, command == "keys_define:nn")?;
            }
            "PassOptionsToPackage" => {
                let list = self.arg()?;
                let key = string(&self.arg()?);
                self.set(format!("options/{key}"), Value::Tokens(list));
            }
            "ProcessKeysPackageOptions" => {
                let key = string(&self.arg()?);
                if let Some(Value::Tokens(list)) = self.get(&format!("options/{key}")).cloned() {
                    self.keys(&key, &list, false)?;
                }
            }
            // A fragment has no document hooks.
            "AtBeginDocument" => {
                self.arg()?;
            }
            "msg_new:nnn" => {
                self.arg()?;
                self.arg()?;
                self.arg()?;
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
