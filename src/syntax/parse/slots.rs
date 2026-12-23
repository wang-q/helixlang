//! Chumsky adapters for expression values in drawing positions.

use super::{ParseError, drawing::Drawing, eval, tokens};
use crate::{
    ast::{self, Coord},
    expr::Value,
};
use chumsky::{label::LabelError, prelude::*};

pub(super) type Slot = (usize, Result<Value, eval::Fault>);

impl Drawing<'_> {
    fn slot(&self, byte: usize) -> Option<Slot> {
        let f = self.fragment(byte)?;
        let offset = self.original(byte);
        let i = self
            .tokens
            .binary_search_by_key(&offset, |t| t.start)
            .ok()?;
        let end = tokens::expression_end(&self.tokens, i)?;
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
        } else {
            eval::value(src, offset, &f.scope, self.font)
        };
        Some((src.len(), result))
    }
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
    custom(
        move |input: &mut chumsky::input::InputRef<'s, '_, &'s str, ParseError<'s>>| {
            let before = input.cursor();
            let span = input.span_since(&before);
            let byte = span.start;
            let slot = input
                .state()
                .slots
                .entry(byte)
                .or_insert_with(|| drawing.slot(byte))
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

pub(super) fn key_value(
    value: Value,
    drawing: &Drawing,
    start: usize,
) -> Result<ast::Value, String> {
    match value {
        Value::Text(text) => {
            let offset = drawing.original(start);
            let i = drawing.tokens.partition_point(|t| t.start < offset);
            let prev = |n| i.checked_sub(n).map_or("", |j| drawing.tokens[j].word);
            if drawing.text[start..].starts_with(['\'', '"'])
                || prev(1) == ":"
                || matches!(
                    prev(2),
                    "text"
                        | "math"
                        | "mark"
                        | "label"
                        | "pin"
                        | "lower"
                        | "lowermath"
                        | "prefix"
                        | "suffix"
                )
            {
                Ok(ast::Value::Str(text.to_string()))
            } else if let Some(digits) = text.strip_prefix('#') {
                ast::parse_hex(digits)
                    .map(ast::Value::Color)
                    .ok_or_else(|| format!("Invalid color `{text}`"))
            } else {
                Ok(ast::Value::Ident(text.to_string()))
            }
        }
        Value::List(_) => point(&value).map(ast::Value::Coord),
        Value::Bool(b) => Ok(ast::Value::Ident(b.to_string())),
        _ => eval::number(&value).map(ast::Value::Num),
    }
}
