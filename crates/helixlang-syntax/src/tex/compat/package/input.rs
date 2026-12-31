//! Only the package entry points named here can receive untrusted input.
//! A formula with no such call goes straight to the regular parser.
use super::super::ParseNode;
use super::{
    BUNDLED, Fuel, Kind, List, Machine, ParseError, Reader, Result, SourceLocation, Tok, limit,
    positions::Expansion, string,
};
use std::{collections::HashSet, sync::LazyLock};

const WORDS: &str = include_str!("../commands.txt");

pub(crate) static COMMANDS: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    WORDS
        .split_once("[text]")
        .unwrap()
        .0
        .split_ascii_whitespace()
        .collect()
});

pub(crate) fn allowed(word: &str) -> bool {
    matches!(
        word,
        "\\" | " " | "!" | "," | ":" | ";" | ">" | "#" | "$" | "%" | "&" | "_" | "{" | "}" | "|"
    ) || COMMANDS.contains(word)
}

pub(crate) fn command_arity(word: &str) -> Option<usize> {
    match word {
        "ce" => Some(1),
        "cesplit" => Some(2),
        _ => None,
    }
}

fn forbidden(t: &Tok) -> ParseError {
    t.error(format!(
        "Undefined control sequence: `\\{}` is not allowed in a formula",
        t.name().unwrap_or_default()
    ))
}

fn check(tokens: &[Tok]) -> Result<()> {
    let mut math = None;
    for (i, t) in tokens.iter().enumerate() {
        match &t.kind {
            Kind::Group(list, _) => check(list)?,
            Kind::Char('$') => {
                if math.is_some() {
                    math = None;
                } else {
                    math = Some(t);
                }
            }
            Kind::Control(name) => {
                if name.as_ref() == "cesplit" {
                    return Err(t.error("Nested split commands are not allowed"));
                }
                if !allowed(name)
                    && !WORDS
                        .split_once("[argument]")
                        .unwrap()
                        .1
                        .split_ascii_whitespace()
                        .any(|s| s == name.as_ref())
                {
                    return Err(forbidden(t));
                }
                if (command_arity(name).is_some() || matches!(name.as_ref(), "bond" | "text"))
                    && !matches!(tokens.get(i + 1).map(|t| &t.kind), Some(Kind::Group(..)))
                {
                    return Err(t.error("Expected a braced macro argument"));
                }
            }
            _ => {}
        }
    }
    if let Some(t) = math {
        return Err(t.error("Unclosed math delimiter in macro argument"));
    }
    Ok(())
}

// The first argument of a split command contains l3regex pairs. In
// particular, a replacement may request a control sequence by name.
// Check that name before executing even a rule that would never match.
fn rules(tokens: &[Tok]) -> Result<()> {
    let mut count = 0;
    for part in tokens.iter().filter(|t| !t.is(' ')) {
        let Kind::Group(list, _) = &part.kind else {
            return Err(part.error("Expected a braced pattern or replacement"));
        };
        if count >= 64 || list.len() > 256 {
            return Err(limit());
        }
        let replacement = count % 2 == 1;
        let mut iter = list.iter();
        while let Some(t) = iter.next() {
            match &t.kind {
                Kind::Control(s) if s.as_ref() == "c" => {
                    let Some(Tok {
                        kind: Kind::Group(name, _),
                        ..
                    }) = iter.next()
                    else {
                        return Err(forbidden(t));
                    };
                    let word = string(name);
                    if !(allowed(&word) || (!replacement && word == r"\\"))
                        || command_arity(&word).is_some()
                    {
                        return Err(forbidden(t));
                    }
                }
                Kind::Control(s)
                    if replacement && s.len() == 1 && s.as_bytes()[0].is_ascii_digit() => {}
                Kind::Control(s)
                    if !replacement
                        && (s.len() == 1 && !s.as_bytes()[0].is_ascii_alphabetic()
                            || matches!(s.as_ref(), "A" | "Z")) => {}
                Kind::Control(s) if replacement && allowed(s) && command_arity(s).is_none() => {}
                Kind::Control(_) => return Err(forbidden(t)),
                Kind::Group(..) => return Err(t.error("Unexpected group in split rule")),
                _ => {}
            }
        }
        count += 1;
    }
    if count % 2 != 0 {
        return Err(ParseError::msg("Missing replacement for split pattern"));
    }
    Ok(())
}

pub(crate) fn argument_range(
    input: &str,
    pos: usize,
    arity: usize,
) -> Result<std::ops::Range<usize>> {
    let (args, end) = arguments(input, pos, arity)?;
    Ok(args[0].loc.as_ref().unwrap().start..end)
}

fn arguments(input: &str, pos: usize, arity: usize) -> Result<(List, usize)> {
    let mut reader = Reader::input(input, pos);
    let mut args = vec![];
    for _ in 0..arity {
        args.push(reader.argument()?);
    }
    Ok((args, reader.pos))
}

fn invoke(
    command: &str,
    args: List,
    call: SourceLocation,
    fuel: &mut Fuel,
    out: &mut Expansion,
) -> Result<()> {
    for (i, arg) in args.iter().rev().enumerate() {
        let Kind::Group(body, _) = &arg.kind else {
            return Err(arg.error("Expected a braced macro argument"));
        };
        if i == 0 {
            check(body)?;
        } else {
            rules(body)?;
        }
    }
    let program = BUNDLED.as_ref().map_err(Clone::clone)?;
    let mut machine = Machine::new(program, std::mem::take(fuel));
    let mut t = Tok::cs(command);
    t.loc = Some(call.clone());
    machine.push(args)?;
    machine.execute(vec![t]).map_err(|mut err| {
        if err.loc.is_none() {
            err.loc = machine.current.or_else(|| Some(call.clone()));
        }
        err
    })?;
    *fuel = machine.fuel;
    out.append(machine.output, call)
}

pub(crate) fn parse_math(
    input: &str,
    command: Option<&str>,
    fuel: &mut Fuel,
) -> Result<(Vec<ParseNode>, usize)> {
    if command.is_none() && !input.contains(r"\ce") {
        return super::super::parse_raw(input);
    }
    let mut out = Expansion::default();
    let mut start = 0;
    if let Some(command) = command {
        if input.len() > 65_536 {
            return Err(limit());
        }
        if command_arity(command) != Some(1) {
            return Err(ParseError::msg(
                "Expected a single-argument package command",
            ));
        }
        let args = vec![Tok::group(Reader::input(input, 0).list(0)?)];
        invoke(
            command,
            args,
            SourceLocation {
                start: 0,
                end: input.len(),
            },
            fuel,
            &mut out,
        )?;
        start = input.len();
    } else {
        let mut reader = Reader::input(input, 0);
        while let Some(c) = reader.advance() {
            match c {
                '%' => reader.comment(),
                '\\' => {
                    let at = reader.pos - 1;
                    let name = reader.control();
                    if let Some(arity) = command_arity(name) {
                        if input.len() > 65_536 {
                            return Err(limit());
                        }
                        let (args, end) = arguments(input, reader.pos, arity)?;
                        out.copy(input, start, at);
                        invoke(
                            name,
                            args,
                            SourceLocation { start: at, end },
                            fuel,
                            &mut out,
                        )?;
                        start = end;
                        reader.pos = end;
                    }
                }
                _ => {}
            }
        }
        if start == 0 {
            return super::super::parse_raw(input);
        }
    }
    out.copy(input, start, input.len());
    out.parse()
}
