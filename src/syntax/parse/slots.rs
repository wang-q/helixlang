//! Chumsky adapters for expression values in drawing positions.

use super::coordinates::point;
use super::{
    ParseError,
    drawing::{Drawing, Stage},
    eval, tokens,
};
use crate::{ast, expr::Value};
use chumsky::{label::LabelError, prelude::*};
use std::{cell::RefCell, collections::HashMap};

// Every occurrence has a fixed extent and lexical environment. Loop
// iterations reuse the plan and supply their own parameter values.
type Plans<'s> = HashMap<usize, (usize, eval::Plan<'s>)>;

pub(super) type Slot = (usize, Result<Option<Value>, eval::Fault>);

impl<'s> Drawing<'s> {
    fn slot(&self, byte: usize, plans: &mut Plans<'s>) -> Option<Slot> {
        let f = self.fragment(byte)?;
        let offset = f.original + (byte - f.start);
        if let Some((length, plan)) = plans.get(&offset) {
            return Some((*length, plan.value(&f.scope.values, self).map(Some)));
        }
        let i = self
            .tokens
            .binary_search_by_key(&offset, |t| t.start)
            .ok()?;
        let key = key_name(self, byte);
        if !tokens::candidate(&self.tokens, i, numeric_key(key)) {
            return None;
        }
        let parsed = self.expressions.prefix_in(
            offset,
            |n| f.scope.arity(n),
            eval::arity,
            |_| false,
        );
        let (tree, end) = match parsed {
            Ok(parsed) => parsed,
            Err(e) => {
                // A diagnostic can point at the following delimiter. Consume
                // at least the first token and never cross a drawing fragment.
                let first = self.tokens[i];
                // A static call error points to its name. Include the call
                // so a bare drawing key cannot hide the expression error.
                let mut end = e.span.end.max(first.end());
                if tokens::name(first.word)
                    && let Some(args) = self.tokens.get(i + 1).filter(|t| t.word == "(")
                {
                    end = end.max(self.tokens[args.after - 1].end());
                }
                let len = if self.text[byte..].starts_with(&self.source[offset..end]) {
                    end - offset
                } else {
                    first.word.len()
                };
                return Some((len, Err(eval::Fault::expression(self.source, e))));
            }
        };
        if !self.text[byte..].starts_with(&self.source[offset..end]) {
            return None;
        }
        let result = match self.stage {
            Stage::Run => self.bind(tree, offset, &f.scope).and_then(|plan| {
                let value = plan.value(&f.scope.values, self);
                if f.copy.is_some() {
                    plans.insert(offset, (end - offset, plan));
                }
                value.map(Some)
            }),
            Stage::Syntax => Ok(None),
            Stage::Bind => self.bind(tree, offset, &f.scope).map(|_| None),
        };
        Some((end - offset, result))
    }
}

/// Leave a public expression block to HelixExpr, including its diagnostics.
pub(super) fn key_opener<'s>(
    drawing: &'s Drawing<'s>,
) -> impl Parser<'s, &'s str, char, ParseError<'s>> + Clone {
    just('{').try_map(move |ch, span: SimpleSpan| {
        let at = drawing.original(span.start);
        let i = drawing.tokens.partition_point(|t| t.start <= at);
        let first = drawing.tokens.get(i).map_or("", |t| t.word);
        let next = drawing.tokens.get(i + 1).map_or("", |t| t.word);
        if matches!(first, "#" | "}") || tokens::bare_name(first, next) {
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

pub(super) fn expression<'s>(
    drawing: &'s Drawing<'s>,
) -> impl Parser<'s, &'s str, Value, ParseError<'s>> + Clone {
    let plans = RefCell::new(Plans::default());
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
    .map(|value| value.expect("only executed slots produce values"))
    .boxed()
}

pub(super) fn name_requirement(key: &str) -> Option<&'static str> {
    Some(match key {
        "name" => "`name=` requires an identifier or nonempty text",
        "through" => "`circle` key `through=` requires a name",
        "clip" => "`clip=` requires a name",
        _ => return None,
    })
}

pub(super) fn key_name<'a>(drawing: &'a Drawing, start: usize) -> &'a str {
    let offset = drawing.original(start);
    let tokens = &drawing.tokens;
    let i = tokens.partition_point(|t| t.start < offset);
    // Keys in `anchors={...}` are author-defined names, including names
    // that are options elsewhere (such as `r` and `name`).
    if let Some(open) = tokens.get(i).and_then(|t| t.parent)
        && open >= 2
        && tokens[open - 2].word == "anchors"
        && tokens[open - 1].word == "="
    {
        return "anchors";
    }
    match i.checked_sub(1).map(|j| tokens[j].word) {
        Some("=") if i >= 2 => tokens[i - 2].word,
        _ => "",
    }
}

fn annotation(key: &str) -> bool {
    matches!(key, "label" | "labelmath" | "pin" | "pinmath")
}

fn numeric_key(key: &str) -> bool {
    matches!(
        key,
        "r" | "inner"
            | "outer"
            | "from"
            | "to"
            | "rotate"
            | "opacity"
            | "scale"
            | "font"
    )
}

pub(super) fn key_value(
    value: Value,
    drawing: &Drawing,
    start: usize,
) -> Result<ast::Value, String> {
    option_value(key_name(drawing, start), value)
}

/// The expression result has the same type in a statement and a drawing value.
pub(super) fn option_value(key: &str, value: Value) -> Result<ast::Value, String> {
    // Interpret names before the generic conversions of hex strings and flags.
    if let Some(message) = name_requirement(key) {
        return match value {
            Value::Text(name) if !name.is_empty() => {
                Ok(ast::Value::Ident(name.to_string()))
            }
            _ => Err(message.into()),
        };
    }
    if key == "opacity" {
        return eval::channel_value(&value).map(ast::Value::Num);
    }
    if numeric_key(key) && value.as_f64().is_none() {
        return Err(format!(
            "`{key}=` requires a number, got {}",
            value.type_name()
        ));
    }
    if matches!(key, "center" | "at" | "apex" | "anchors")
        && matches!(&value, Value::Text(_) | Value::List(_))
    {
        return point(&value).map(ast::Value::Coord);
    }
    match value {
        Value::Text(text) => {
            let words = annotation(key)
                || matches!(
                    key,
                    "text"
                        | "data"
                        | "x"
                        | "y"
                        | "error"
                        | "upper"
                        | "math"
                        | "mark"
                        | "lower"
                        | "lowermath"
                        | "prefix"
                        | "suffix"
                )
                || (key == "arrow"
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
        Value::List(items) if annotation(key) => {
            let [position, Value::Text(label)] = items.as_slice() else {
                return Err(format!("`{key}=` requires [position,text]"));
            };
            let seat = match position {
                Value::Text(word) => ast::Value::Ident(word.to_string()),
                value if value.as_f64().is_some() => {
                    ast::Value::Num(eval::number(value)?)
                }
                _ => {
                    return Err(format!(
                        "`{key}=` requires an angle or anchor name as its first item"
                    ));
                }
            };
            Ok(ast::Value::Beside(
                Box::new(seat),
                Box::new(ast::Value::Str(label.to_string())),
            ))
        }
        Value::List(ref items) if key == "fill" && items.len() == 2 => {
            let stop = |v: &Value| match v {
                Value::Text(s) if !s.starts_with('#') => {
                    Ok(ast::Value::Ident(s.to_string()))
                }
                _ => eval::ink(v).map(ast::Value::Color),
            };
            Ok(ast::Value::Range(
                Box::new(stop(&items[0])?),
                Box::new(stop(&items[1])?),
            ))
        }
        Value::List(_)
            if matches!(
                key,
                "color"
                    | "stroke"
                    | "fill"
                    | "bg"
                    | "lowercolor"
                    | "patterncolor"
                    | "double"
            ) =>
        {
            eval::ink(&value).map(ast::Value::Color)
        }
        Value::List(items) if matches!(key, "data" | "x" | "y" | "error" | "upper") => {
            Ok(ast::Value::Array(items))
        }
        Value::List(items)
            if items.len() != 2
                && matches!(
                    key,
                    "dash"
                        | "corner"
                        | "amplitude"
                        | "affine"
                        | "viewport"
                        | "p"
                        | "view"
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::Root;
    use crate::{Font, Vars, expr};

    #[test]
    fn the_public_parser_receives_the_complete_written_expression() {
        for source in [
            "max(10, -2**2+7)",
            "(1 + 2) * -2**-3",
            "not (false or true) and 1 != 0",
            "true or 1:foo",
            "true or 1:\"a b\"",
            "true or 1 + (a,b)=>@a",
            "map([1,2], x => @x * 2)",
            "[1,2] | map(n => [@n, @n+1]) | item(-1)",
            "max(1, // ; ) }\r\n　2)",
            "{ [[\"键\",7]] as @行; @行:键 }",
            "([x,y] => @x - @y)([5,2])",
            "[[1,4],[5,3]] | map([x,y] => @x + @y)",
            "{ 1 as @n; [@n, 2] as [@a,@b]; @a + @b }",
            "concat(q(中 // ，;), '文')",
            "'a' lt 'b'",
        ] {
            let text = format!("// 字节\n  circle [{source}, 0] r=1;");
            let drawing =
                Drawing::prepare(&text, &Vars::new(), Font::builtin(), Root::File(None))
                    .unwrap();
            let at = drawing.text.find('[').unwrap() + 1;
            let (length, value) = drawing.slot(at, &mut Plans::default()).unwrap();
            let start = drawing.original(at);
            let embedded = &text[start..start + length];
            assert_eq!(embedded, source);
            let (expr, tree) = expr::parse_with_result_ast(source, |_| None).unwrap();
            let (_, in_hxs) =
                expr::parse_with_result_ast(embedded, eval::arity).unwrap();
            assert_eq!(tree, in_hxs, "{source}");
            let plan = expr.bind(&[]).unwrap();
            let got = value.unwrap();
            assert_eq!(got, plan.eval(&[]).unwrap(), "{source}");
            assert_eq!(got, plan.optimized().eval(&[]).unwrap(), "{source}");
        }
    }

    #[test]
    fn expression_errors_retain_the_range_quoted_by_the_public_evaluator() {
        for source in [
            "max(1,\n @缺失)",
            "1++2",
            "1--2",
            "item([1],3)",
            "if(true, 1, @unknown)",
            "1+int('bad')",
            "@1",
            "[1] as [@a,@b]",
        ] {
            let text = format!("// 字节\n  circle [{source}, 0] r=1;");
            let drawing =
                Drawing::prepare(&text, &Vars::new(), Font::builtin(), Root::File(None))
                    .unwrap();
            let at = drawing.text.find('[').unwrap() + 1;
            let (_, result) = drawing.slot(at, &mut Plans::default()).unwrap();
            let fault = result.unwrap_err();
            let e = expr::parse(source)
                .and_then(|tree| tree.bind(&[]))
                .and_then(|p| p.eval(&[]))
                .unwrap_err();
            let start = drawing.original(at);
            assert_eq!(
                fault.span,
                start + e.span.start..start + e.span.end,
                "{source}"
            );
            assert_eq!(text[fault.span], source[e.span]);
        }
    }
}
