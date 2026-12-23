//! Chumsky adapters for expression values in drawing positions.

use super::{ParseError, drawing::Drawing, eval, tokens};
use crate::{
    ast::{self, Coord},
    expr::Value,
};
use chumsky::{label::LabelError, prelude::*};
use std::{cell::RefCell, collections::HashMap};

type Plans<'s> = HashMap<(usize, usize), Result<eval::Plan<'s>, eval::Fault>>;

pub(super) type Slot = (usize, Result<Value, eval::Fault>);

impl<'s> Drawing<'s> {
    fn slot(&self, byte: usize, plans: &mut Plans<'s>) -> Option<Slot> {
        let f = self.fragment(byte)?;
        let offset = self.original(byte);
        let i = self
            .tokens
            .binary_search_by_key(&offset, |t| t.start)
            .ok()?;
        // A list immediately before a separate drawing point is already a
        // complete coordinate. A function reference may still take arguments.
        let first = self.tokens[i];
        let end = if let Some(name) = first.word.strip_prefix('@')
            && matches!(f.scope.get(name), Some(Value::List(_)))
            && self
                .tokens
                .get(i + 1)
                .is_some_and(|t| t.word == "(" && t.start > first.end())
        {
            first.end()
        } else {
            tokens::expression_end(&self.tokens, i)?
        };
        let src = &self.source[offset..end];
        if !self.text[byte..].starts_with(src) {
            return None;
        }
        let result = if let Some(n) = direct_number(src) {
            Ok(n)
        } else if let Some(text) = direct_string(src) {
            Ok(Value::Text(text.into()))
        } else if let Some(name) = src.strip_prefix('@')
            && self.tokens[i].end() == end
            && tokens::name(name)
            && let Some(value) = f.scope.get(name)
        {
            Ok(value.clone())
        } else if f.copy.is_some() {
            plans
                .entry((offset, end))
                .or_insert_with(|| eval::Plan::parse(src, offset, &f.scope))
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|plan| plan.value(&f.scope, self.font))
        } else {
            eval::Plan::parse(src, offset, &f.scope)
                .and_then(|plan| plan.value(&f.scope, self.font))
        };
        Some((src.len(), result))
    }
}

/// Options and grouped drawing keys start with a bare name, a color or the
/// closing delimiter. Avoid consuming the opener of a public list or block
/// on a speculative parse, which would hide its inner expression diagnostic.
pub(super) fn key_opener<'s>(
    drawing: &'s Drawing<'s>,
    delimiter: char,
) -> impl Parser<'s, &'s str, char, ParseError<'s>> + Clone {
    just(delimiter).try_map(move |ch, span: SimpleSpan| {
        let at = drawing.original(span.start);
        let i = drawing.tokens.partition_point(|t| t.start <= at);
        let first = drawing.tokens.get(i).map_or("", |t| t.word);
        let next = drawing.tokens.get(i + 1).map_or("", |t| t.word);
        if matches!(first, "#" | "}")
            || (matches!(first, "[" | "]")
                && matches!(
                    key_name(drawing, span.start),
                    "label" | "labelmath" | "pin" | "pinmath"
                ))
            || (tokens::name(first)
                && !tokens::literal(first)
                && first != "not"
                && !matches!(next, "(" | "=>"))
        {
            Ok(ch)
        } else {
            Err(<Rich<char> as LabelError<&str, _>>::expected_found(
                ["drawing options"],
                Some(ch.into()),
                span,
            ))
        }
    })
}

// Common, exact literals do not need a program or a copy of the input table.
fn direct_number(src: &str) -> Option<Value> {
    let magnitude = src.strip_prefix('-').unwrap_or(src);
    if !magnitude.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    if magnitude.bytes().all(|b| b.is_ascii_digit()) {
        return src.parse().ok().map(Value::Int);
    }
    src.parse().ok().map(Value::Float)
}

fn direct_string(src: &str) -> Option<&str> {
    if src.len() < 2 || !src.starts_with(['\'', '"']) {
        return None;
    }
    let inner = src[1..].strip_suffix(&src[..1])?;
    (!inner.contains('\\') && !inner.contains(&src[..1])).then_some(inner)
}

pub(super) fn expression<'s>(
    drawing: &'s Drawing<'s>,
) -> impl Parser<'s, &'s str, Value, ParseError<'s>> + Clone {
    let plans = RefCell::new(Plans::new());
    custom(
        move |input: &mut chumsky::input::InputRef<'s, '_, &'s str, ParseError<'s>>| {
            let before = input.cursor();
            let span = input.span_since(&before);
            let byte = span.start;
            let slot = input
                .state()
                .slots
                .entry(byte)
                .or_insert_with(|| drawing.slot(byte, &mut plans.borrow_mut()))
                .clone();
            let Some((length, value)) = slot else {
                return Err(<Rich<char> as LabelError<&str, _>>::expected_found(
                    ["expression"],
                    input.peek_maybe(),
                    span,
                ));
            };
            for _ in drawing.text[byte..byte + length].chars() {
                input.skip();
            }
            Ok(value)
        },
    )
    .try_map(|result, span| result.map_err(|fault| Rich::custom(span, fault.msg)))
    .boxed()
}

pub(super) fn point(value: &Value) -> Result<Coord, String> {
    if let Value::List(items) = value
        && let [x, y] = items.as_slice()
    {
        return Ok(Coord::Abs(eval::number(x)? as f32, eval::number(y)? as f32));
    }
    Err("Expected a point [x,y]".into())
}

pub(super) fn points(value: Value) -> Result<Vec<Coord>, String> {
    if let Value::List(items) = &value
        && items.first().is_some_and(|v| matches!(v, Value::List(_)))
    {
        return items
            .iter()
            .enumerate()
            .map(|(i, v)| point(v).map_err(|e| format!("Point {}: {e}", i + 1)))
            .collect();
    }
    point(&value).map(|p| vec![p])
}

/// Find the owning key even when an annotation has its own option list.
fn key_name<'a>(drawing: &'a Drawing, start: usize) -> &'a str {
    let offset = drawing.original(start);
    let tokens = &drawing.tokens;
    let mut i = tokens.partition_point(|t| t.start < offset);
    if i > 0
        && tokens[i - 1].word == "]"
        && let Some(open) = tokens[i - 1].parent
    {
        i = open;
    }
    // Keys in `anchors={...}` are author-defined names, including names
    // that are numeric options elsewhere (such as `r`).
    if let Some(open) = tokens.get(i).and_then(|t| t.parent)
        && open >= 2
        && tokens[open - 2].word == "anchors"
        && tokens[open - 1].word == "="
    {
        return "anchors";
    }
    match i.checked_sub(1).map(|j| tokens[j].word) {
        Some(":") => ":",
        Some("=") if i >= 2 => tokens[i - 2].word,
        _ => "",
    }
}

pub(super) fn key_value(
    value: Value,
    drawing: &Drawing,
    start: usize,
) -> Result<ast::Value, String> {
    let key = key_name(drawing, start);
    if matches!(
        key,
        "r" | "inner"
            | "outer"
            | "from"
            | "to"
            | "rotate"
            | "opacity"
            | "scale"
            | "font"
    ) && value.as_f64().is_none()
    {
        return Err(format!(
            "`{key}=` requires a number, got {}",
            value.type_name()
        ));
    }
    match value {
        Value::Text(text) => {
            let words = matches!(
                key,
                "text"
                    | "math"
                    | "mark"
                    | "label"
                    | "labelmath"
                    | "pin"
                    | "pinmath"
                    | "lower"
                    | "lowermath"
                    | "prefix"
                    | "suffix"
                    | ":"
            ) || (key == "arrow"
                && !matches!(&text[..], "start" | "end" | "both" | "none"))
                || (key == "fading" && text.contains(' '));
            if words {
                Ok(ast::Value::Str(text.to_string()))
            } else if let Some(digits) = text.strip_prefix('#') {
                ast::parse_hex(digits)
                    .map(ast::Value::Color)
                    .ok_or_else(|| format!("Invalid color `{text}`"))
            } else {
                Ok(ast::Value::Ident(text.to_string()))
            }
        }
        Value::List(items) if matches!(key, "data" | "x" | "y" | "error" | "upper") => {
            Ok(ast::Value::Array(items))
        }
        Value::List(items)
            if items.len() != 2
                && matches!(
                    key,
                    "dash" | "corner" | "affine" | "viewport" | "p" | "view"
                ) =>
        {
            items
                .iter()
                .map(|item| eval::number(item).map(|n| n as f32))
                .collect::<Result<Vec<_>, _>>()
                .map(ast::Value::List)
        }
        Value::List(_) => point(&value).map(ast::Value::Coord),
        Value::Bool(b) => Ok(ast::Value::Ident(b.to_string())),
        _ => eval::number(&value).map(ast::Value::Num),
    }
}
