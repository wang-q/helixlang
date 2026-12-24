//! Read directives from the token ranges selected by the statement splitter.
//! Expressions, including constructor arguments, are parsed only by HelixExpr.

use super::{
    DEFAULT_SPACING, SourceIndex, coordinates,
    diagnostic::unknown_statement,
    drawing::{Drawing, Fragment, Stage},
    eval::{self, Fault},
    graphic,
    slots::Plans,
    spacing::resolve_spacing,
};
use crate::{STATEMENTS, ast::Stmt, expr::Value};

pub(super) fn parse(
    drawing: &Drawing,
    index: &mut SourceIndex,
) -> (Vec<Stmt>, Vec<Fault>) {
    let mut parser = Parser {
        drawing,
        index,
        plans: Plans::default(),
        fragments: drawing.fragments.iter(),
        errors: Vec::new(),
    };
    let mut output = parser.block(true);
    resolve_spacing(&mut output, DEFAULT_SPACING);
    (output, parser.errors)
}

struct Parser<'a, 's> {
    drawing: &'a Drawing<'s>,
    index: &'a mut SourceIndex,
    plans: Plans<'s>,
    fragments: std::slice::Iter<'a, Fragment>,
    errors: Vec<Fault>,
}

impl<'s> Parser<'_, 's> {
    fn block(&mut self, mut definitions: bool) -> Vec<Stmt> {
        let mut output = Vec::new();
        while let Some(f) = self.fragments.next() {
            let tokens = &self.drawing.tokens[f.tokens.clone()];
            let head = tokens[0].word;
            if head == "}"
                && tokens.len() == 1
                && tokens[0]
                    .parent
                    .is_some_and(|open| self.drawing.tokens[open].drawing_body)
            {
                break;
            }
            let block = tokens.last().unwrap().drawing_body;
            let result = self.statement(f, head, block, definitions);
            if head != "pic" {
                definitions = false;
            }
            match result {
                Ok(stmts) => output.extend(stmts),
                Err(mut fault) => {
                    if let Some(n) = f.copy {
                        fault.msg.push_str(&format!(" in `each` item {n}"));
                    }
                    self.errors.push(fault);
                }
            }
        }
        output
    }

    fn statement(
        &mut self,
        f: &Fragment,
        head: &str,
        block: bool,
        definitions: bool,
    ) -> Result<Vec<Stmt>, Fault> {
        let source = self.drawing;
        let last = source.tokens[f.tokens.end - 1];
        if !STATEMENTS.contains(&head) {
            return Err(Fault::new(f.original, unknown_statement(head)));
        }
        let mut args = f.tokens.start + 1..f.tokens.end - 1;
        if head == "pic" {
            if !block {
                return Err(Fault::new(f.original, "Expected `pic name { ... }`."));
            }
            let body = self.block(false);
            if !definitions {
                return Err(Fault::new(
                    f.original,
                    "Declare pictures before drawing statements at file scope.",
                ));
            }
            let name = self.identifier(args, false)?;
            if source.stage == Stage::Run {
                if self.index.registered.contains_key(name)
                    || self.index.pics.contains_key(name)
                {
                    return Err(Fault::new(
                        f.original,
                        format!("Repeated pic `{name}`"),
                    ));
                }
                self.index.pics.insert(name.to_owned(), body);
            }
            return Ok(Vec::new());
        }
        if !block && last.word != ";" {
            return Err(Fault::new(
                last.end(),
                "Expected `;` after statement (Syntax)",
            ));
        }
        let mut style = "";
        if head == "style" {
            let Some(equal) = args.clone().find(|&i| source.tokens[i].word == "=")
            else {
                return Err(Fault::new(
                    f.original,
                    "Expected `style name = expression;`.",
                ));
            };
            style = self.identifier(args.start..equal, true)?;
            args.start = equal + 1;
        }
        let argument = source.tokens[args.start].start;
        let value = source.argument(f, args.clone(), &mut self.plans);
        // A failed header still owns its body. Parse it to recover at the
        // next sibling without ever promoting nested statements to the file.
        let previous = self.errors.len();
        let body = block.then(|| self.block(false));
        let Some(value) = value? else {
            return Ok(Vec::new());
        };
        if f.incomplete || previous != self.errors.len() {
            return Ok(Vec::new());
        }
        let (line, col) = self.index.position(f.start);
        let site = graphic::Site::new(source, f, args);
        if head == "draw" {
            return graphic::draw(
                &value,
                body,
                self.index,
                (line, col),
                f.depth,
                Some(&site),
            )
            .map_err(|error| {
                let (byte, msg) = error.location(&site, f.start);
                Fault::new(source.original(byte), msg)
            });
        }
        let stmt = if head == "style" {
            let mut keys = graphic::options(&value, line, col)
                .map_err(|msg| Fault::new(f.original, msg))?;
            site.keys(self.index, &mut keys);
            Stmt::Style {
                name: style.to_owned(),
                keys,
                line,
            }
        } else {
            directive(head, value, line, col).map_err(|msg| Fault::new(argument, msg))?
        };
        Ok(vec![stmt])
    }

    fn identifier(
        &self,
        range: std::ops::Range<usize>,
        style: bool,
    ) -> Result<&'s str, Fault> {
        let t = &self.drawing.tokens;
        let at = t[range.start].start;
        let invalid = || {
            Fault::new(
                at,
                if style {
                    "Expected a style name."
                } else {
                    "Expected a picture name."
                },
            )
        };
        if range.is_empty() {
            return Err(invalid());
        }
        let name = &self.drawing.source[at..t[range.end - 1].end()];
        let mut parts = name.split('.');
        let stem = parts.next().unwrap();
        if !stem.split('-').all(|s| {
            let mut chars = s.chars();
            chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
                && chars.all(|c| c.is_alphanumeric() || c == '_')
        }) || (style && matches!(stem, "true" | "false" | "null" | "NaN" | "Inf"))
        {
            return Err(invalid());
        }
        if let Some(suffix) = parts.next()
            && (!style
                || suffix.is_empty()
                || !suffix.chars().all(|c| c.is_alphanumeric() || c == '_')
                || parts.next().is_some())
        {
            return Err(invalid());
        }
        Ok(name)
    }
}

fn directive(head: &str, value: Value, line: u32, col: u32) -> Result<Stmt, String> {
    Ok(match head {
        "layer" => {
            let n = eval::number(&value)?;
            if n < 0.0 || n.fract() != 0.0 || n > u32::MAX as f64 {
                return Err("Layer number must be a nonnegative integer.".into());
            }
            Stmt::Layer { n: n as u32, line }
        }
        "spacing" => {
            let walk = coordinates::distance(&value)?;
            let (x, y) = walk.pair();
            if x < 0. || y < 0. {
                return Err("`spacing` cannot be negative.".into());
            }
            Stmt::Spacing { walk, line }
        }
        "clip" => {
            let Value::Text(name) = value else {
                return Err("`clip` requires the name of a shape or path.".into());
            };
            if name.is_empty() {
                return Err("`clip` requires the name of a shape or path.".into());
            }
            Stmt::Clip {
                name: name.to_string(),
                line,
            }
        }
        "bbox" => {
            let Value::List(pair) = value else {
                return Err("`bbox` requires two corner coordinates.".into());
            };
            let [a, b] = pair.as_slice() else {
                return Err("`bbox` requires two corner coordinates.".into());
            };
            Stmt::Bbox {
                a: coordinates::position(a)?,
                b: coordinates::position(b)?,
                line,
            }
        }
        "trim" => graphic::trim(&value, line, col)?,
        _ => unreachable!("the splitter handles each"),
    })
}
