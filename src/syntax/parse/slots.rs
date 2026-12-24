//! Chumsky adapters for expression values in drawing positions.

use super::{
    ParseError,
    drawing::{Drawing, Stage},
    eval, tokens,
};
use crate::{
    ast,
    expr::{Value, embed},
};
use chumsky::{input::MapExtra, label::LabelError, prelude::*};
use std::{cell::RefCell, collections::HashMap};

#[derive(Default)]
struct Plans<'s> {
    // A point and a callable can occupy the same loop variable on different
    // iterations. Reuse a parsed extent only if no value decided its end.
    fixed: HashMap<usize, usize>,
    bound: HashMap<(usize, usize), Result<eval::Plan<'s>, eval::Fault>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Site {
    Point,
    Component,
    Value,
}

pub(super) type Slot = (usize, Result<Option<Value>, eval::Fault>);

impl<'s> Drawing<'s> {
    fn slot(&self, byte: usize, site: Site, plans: &mut Plans<'s>) -> Option<Slot> {
        let f = self.fragment(byte)?;
        let offset = f.original + (byte - f.start);
        let mut evaluate = |end, tree: Option<crate::expr::Expression<'s>>| {
            let bind = || {
                let tree = match tree {
                    Some(tree) => tree,
                    None => self
                        .expressions
                        .sequence_in(
                            std::slice::from_ref(&(offset..end)),
                            |n| f.scope.arity(n),
                            eval::arity,
                        )
                        .map_err(|e| eval::Fault::expression(self.source, e))?,
                };
                self.bind(tree, offset, &f.scope)
            };
            if f.copy.is_some() {
                plans
                    .bound
                    .entry((offset, end))
                    .or_insert_with(bind)
                    .as_ref()
                    .map_err(Clone::clone)
                    .and_then(|plan| plan.value(&f.scope.values, self))
            } else {
                bind().and_then(|plan| plan.value(&f.scope.values, self))
            }
        };
        if let Some(&end) = plans.fixed.get(&offset) {
            return Some((end - offset, evaluate(end, None).map(Some)));
        }
        let i = self
            .tokens
            .binary_search_by_key(&offset, |t| t.start)
            .ok()?;
        let key = key_name(self, byte);
        if !tokens::candidate(&self.tokens, i, numeric_key(key)) {
            return None;
        }
        let mut separator = None;
        let mut dynamic = false;
        let mut prefix = None;
        let parsed = self.expressions.prefix_in(
            offset,
            |n| f.scope.arity(n),
            eval::arity,
            |at| {
                tokens::boundary(&self.tokens, i, at, |j| {
                    let check = self.stage != Stage::Run;
                    match (site, self.tokens[j].word) {
                        (Site::Component, ":") => {
                            if let Some(k) = *separator.get_or_insert_with(|| {
                                tokens::component_separator(
                                    &self.tokens,
                                    i,
                                    j,
                                    check.then_some(&self.expressions),
                                )
                            }) {
                                return k == j;
                            }
                        }
                        (Site::Value, ":") if annotation(key) => {
                            let next = self.tokens.get(j + 1).map_or("", |t| t.word);
                            if tokens::literal_angle(&self.tokens, i)
                                || embed::field_key(next).is_none()
                            {
                                return true;
                            }
                        }
                        (_, ":") => return false,
                        (Site::Point, _) => {}
                        _ => return false,
                    }
                    if check {
                        return site == Site::Point
                            && tokens::starts_step(&self.tokens, j);
                    }
                    dynamic = true;
                    let Ok(v) = evaluate(self.tokens[j - 1].end(), None) else {
                        return false;
                    };
                    let finished = match site {
                        Site::Component => v.as_f64().is_some(),
                        Site::Value => {
                            v.as_f64().is_some() || matches!(v, Value::Text(_))
                        }
                        Site::Point => {
                            matches!(v, Value::List(_))
                                || (self.tokens[i].word == "("
                                    && self.tokens[i].after == j
                                    && matches!(v, Value::Text(_)))
                        }
                    };
                    if finished {
                        prefix = Some(v);
                    }
                    finished
                })
            },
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
            Stage::Run => {
                if !dynamic && f.copy.is_some() {
                    plans.fixed.insert(offset, end);
                }
                prefix
                    .map_or_else(|| evaluate(end, Some(tree)), Ok)
                    .map(Some)
            }
            Stage::Syntax => Ok(None),
            Stage::Bind => self.bind(tree, offset, &f.scope).map(|_| None),
        };
        Some((end - offset, result))
    }
}

/// A grouped expression can continue with a call or a pipe. A shorter
/// coordinate fallback would discard its result or its diagnostic.
pub(super) fn coord_opener<'s>(
    drawing: &'s Drawing<'s>,
) -> impl Parser<'s, &'s str, char, ParseError<'s>> + Clone {
    just('(').try_map_with(
        move |ch, extra: &mut MapExtra<'s, '_, &'s str, ParseError<'s>>| {
            let span = extra.span();
            let at = drawing.original(span.start);
            let i = drawing.tokens.partition_point(|t| t.start < at);
            if let Some(open) = drawing.tokens.get(i)
                && open.after > i + 1
                && extra
                    .state()
                    .slots_at(span.start)
                    .any(|(len, _)| at + len > drawing.tokens[open.after - 1].end())
            {
                return Err(<Rich<char> as LabelError<&str, _>>::expected_found(
                    ["expression"],
                    Some(ch.into()),
                    span,
                ));
            }
            Ok(ch)
        },
    )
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
            || (matches!(first, "[" | "]") && annotation(key_name(drawing, span.start)))
            || tokens::bare_name(first, next)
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

pub(super) fn expression<'s>(
    drawing: &'s Drawing<'s>,
    site: Site,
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
                .entry((byte, site))
                .or_insert_with(|| drawing.slot(byte, site, &mut plans.borrow_mut()))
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

pub(super) use super::coordinates::{point, points};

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
    let key = key_name(drawing, start);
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
                        | "math"
                        | "mark"
                        | "lower"
                        | "lowermath"
                        | "prefix"
                        | "suffix"
                        | ":"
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
                value => ast::Value::Num(eval::number(value)?),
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
            let text = format!("// 字节\n  circle ({source}, 0) r=1;");
            let drawing =
                Drawing::prepare(&text, &Vars::new(), Font::builtin(), Root::File(None))
                    .unwrap();
            let at = drawing.text.find('(').unwrap() + 1;
            let (length, value) = drawing
                .slot(at, Site::Value, &mut Plans::default())
                .unwrap();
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
            let text = format!("// 字节\n  circle ({source}, 0) r=1;");
            let drawing =
                Drawing::prepare(&text, &Vars::new(), Font::builtin(), Root::File(None))
                    .unwrap();
            let at = drawing.text.find('(').unwrap() + 1;
            let (_, result) = drawing
                .slot(at, Site::Value, &mut Plans::default())
                .unwrap();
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
