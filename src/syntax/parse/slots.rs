//! The argument of a directive is a single HelixExpr expression. Loop
//! copies reuse its bound plan with the current values of local names.

use super::{
    coordinates::point,
    drawing::{Drawing, Fragment, Stage},
    eval::{self, Fault},
};
use crate::{ast, expr::Value};
use std::{collections::HashMap, ops::Range};

pub(super) type Plans<'s> = HashMap<usize, eval::Plan<'s>>;

impl<'s> Drawing<'s> {
    pub(super) fn argument(
        &self,
        fragment: &Fragment,
        range: Range<usize>,
        plans: &mut Plans<'s>,
    ) -> Result<Option<Value>, Fault> {
        let offset = self.tokens[range.start].start;
        if range.is_empty() {
            return Err(Fault::new(offset, "Expected an expression (Syntax)"));
        }
        let scope = &fragment.scope;
        if let Some(plan) = plans.get(&offset) {
            return plan.value(&scope.values, self).map(Some);
        }
        let (tree, end) = self
            .expressions
            .prefix_in(offset, |n| scope.arity(n), eval::arity, |_| false)
            .map_err(|e| Fault::expression(self.source, e))?;
        if end != self.tokens[range.end - 1].end() {
            let at = self.tokens[range.clone()].partition_point(|t| t.start < end);
            let extra = self.tokens[range.start + at];
            return Err(Fault::new(
                extra.start,
                format!(
                    "Unexpected `{}` after expression. Expected `;` or a drawing block (Syntax)",
                    extra.word
                ),
            ));
        }
        if self.stage == Stage::Syntax {
            return Ok(None);
        }
        let plan = self.bind(tree, offset, scope)?;
        if self.stage == Stage::Bind {
            return Ok(None);
        }
        let value = plan.value(&scope.values, self);
        if fragment.copy.is_some() {
            plans.insert(offset, plan);
        }
        value.map(Some)
    }
}

fn name_requirement(key: &str) -> Option<&'static str> {
    Some(match key {
        "name" => "`name` requires nonempty text",
        "through" => "`circle` key `through` requires a name",
        "clip" => "`clip` requires a name",
        _ => return None,
    })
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
            | "angle"
            | "out"
            | "in"
            | "looseness"
            | "inloose"
            | "outloose"
            | "mindist"
            | "bendpos"
            | "height"
            | "amp"
            | "aspect"
            | "left"
            | "right"
            | "shorten"
    )
}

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
            "`{key}` requires a number, got {}",
            value.type_name()
        ));
    }
    if matches!(key, "left" | "right") {
        let n = eval::number(&value)?;
        super::coordinates::narrow(n)?;
        return Ok(ast::Value::Num(n));
    }
    if matches!(key, "center" | "at" | "apex") {
        return point(&value)
            .map(ast::Value::Coord)
            .map_err(|why| format!("`{key}` requires a point. {why}"));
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
                return Err(format!("`{key}` requires [position,text]"));
            };
            let seat = match position {
                Value::Text(word) => ast::Value::Ident(word.to_string()),
                value if value.as_f64().is_some() => {
                    ast::Value::Num(eval::number(value)?)
                }
                _ => {
                    return Err(format!(
                        "`{key}` requires an angle or anchor name as its first item"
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
            let text = format!("// 字节\n  draw {source};");
            let drawing =
                Drawing::prepare(&text, &Vars::new(), Font::builtin(), Root::File(None))
                    .unwrap();
            let f = &drawing.fragments[0];
            let range = f.tokens.start + 1..f.tokens.end - 1;
            let value = drawing
                .argument(f, range.clone(), &mut Plans::default())
                .unwrap();
            let embedded = &text
                [drawing.tokens[range.start].start..drawing.tokens[range.end - 1].end()];
            assert_eq!(embedded, source);
            let (expr, tree) = expr::parse_with_result_ast(source, |_| None).unwrap();
            let (_, in_hxs) =
                expr::parse_with_result_ast(embedded, eval::arity).unwrap();
            assert_eq!(tree, in_hxs, "{source}");
            let plan = expr.bind(&[]).unwrap();
            let got = value;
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
            let text = format!("// 字节\n  draw {source};");
            let drawing =
                Drawing::prepare(&text, &Vars::new(), Font::builtin(), Root::File(None))
                    .unwrap();
            let f = &drawing.fragments[0];
            let range = f.tokens.start + 1..f.tokens.end - 1;
            let start = drawing.tokens[range.start].start;
            let fault = drawing
                .argument(f, range, &mut Plans::default())
                .unwrap_err();
            let e = expr::parse(source)
                .and_then(|tree| tree.bind(&[]))
                .and_then(|p| p.eval(&[]))
                .unwrap_err();
            assert_eq!(
                fault.span,
                start + e.span.start..start + e.span.end,
                "{source}"
            );
            assert_eq!(text[fault.span], source[e.span]);
        }
    }
}
