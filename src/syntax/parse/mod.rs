//! Parse HXS statements and evaluate value positions with HelixExpr.

mod diagnostic;
mod drawing;
mod eval;
mod grammar;
pub(crate) mod project;
mod slots;
mod spacing;
mod svg_path;
#[cfg(test)]
mod tests;
mod tokens;

use crate::{
    Font, Vars,
    ast::{Diag, Stmt, Walk},
};
use chumsky::prelude::*;
use diagnostic::{
    MAX_NESTING_DEPTH, SourceIndex, nesting_limit_exceeded, unknown_statement_at,
};
use drawing::Drawing;
use grammar::grammar;
use std::collections::BTreeMap;

type ParseError<'src> =
    extra::Full<Rich<'src, char>, extra::SimpleState<SourceIndex>, ()>;

const DEFAULT_SPACING: Walk = Walk::Axes(crate::ast::ASIDE, crate::ast::ASIDE);

/// Parse a drawing using the built-in font and no external inputs.
pub fn parse_subset(source: &str) -> Result<Vec<Stmt>, Vec<Diag>> {
    parse_with(source, &Vars::new(), Font::builtin())
}

/// Parse a drawing with typed inputs and return statements in source coordinates.
pub fn parse_with(
    source: &str,
    vars: &Vars,
    font: &Font,
) -> Result<Vec<Stmt>, Vec<Diag>> {
    let drawing = Drawing::prepare(source, vars, font)?;
    let mut index = SourceIndex::new(&drawing.text);
    index.origins = index.origins_of(&drawing);
    read(&drawing, index)
}

/// A virtual line is unique for each statement and each loop iteration.
/// Its text is an unchanged substring of one original line.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SourceLine {
    pub line: u32,
    pub col: u32,
    pub copy: Option<usize>,
}

pub(crate) struct Program {
    pub stmts: Vec<Stmt>,
    pub bindings: eval::Bindings,
    pub lines: Vec<SourceLine>,
}

pub(crate) fn prepare(
    source: &str,
    vars: &Vars,
    font: &Font,
    pics: BTreeMap<String, Vec<Stmt>>,
) -> Result<Program, Vec<Diag>> {
    let drawing = Drawing::prepare(source, vars, font)?;
    let mut index = SourceIndex::new(&drawing.text);
    index.pics = pics;
    let lines = index.origins_of(&drawing);
    let stmts = read(&drawing, index)?;
    Ok(Program {
        stmts,
        bindings: drawing.bindings,
        lines,
    })
}

fn read(drawing: &Drawing, index: SourceIndex) -> Result<Vec<Stmt>, Vec<Diag>> {
    let source = drawing.text.as_str();
    if let Some((line, col)) = nesting_limit_exceeded(source) {
        return Err(vec![Diag {
            line,
            col,
            msg: format!(
                "Source nesting exceeds the maximum depth of {MAX_NESTING_DEPTH}."
            ),
        }]);
    }
    let mut source_index = extra::SimpleState(index);
    let (output, errors) = grammar(drawing)
        .parse_with_state(source, &mut source_index)
        .into_output_errors();
    if errors.is_empty() {
        return output.ok_or_else(|| {
            vec![Diag {
                line: source_index.position(source.len()).0,
                col: source_index.position(source.len()).1,
                msg: "The parser produced no syntax tree.".to_owned(),
            }]
        });
    }
    Err(errors
        .into_iter()
        .map(|error| {
                    let byte = error.span().start;
                    let (line, col) = drawing.index.position(drawing.original(byte));
                    if let Some(Some((_, Err(fault)))) = source_index.slots.get(&byte)
                        && let chumsky::error::RichReason::Custom(msg) = error.reason()
                        && msg == &fault.msg {
                        let mut diag = drawing.diag(fault.clone());
                        if let Some(n) = drawing.fragment(byte).and_then(|f| f.copy) {
                            diag.msg.push_str(&format!(" in `each` item {n}"));
                        }
                        return diag;
                    }
                    let found = error
                        .found()
                        .map_or_else(|| "end of input".to_owned(), |ch| format!("`{ch}`"));
                    let message = match error.reason() {
                        chumsky::error::RichReason::Custom(message) => message.clone(),
                        _ if error.found().is_none() => {
                            "Unexpected end of input; check for an incomplete statement or an unclosed block."
                                .to_owned()
                        }
                        _ => unknown_statement_at(source, byte).unwrap_or_else(|| {
                            let total = error.expected().len();
                            let mut expected = Vec::new();
                            for pattern in error.expected().take(5) {
                                let item = match pattern {
                                    chumsky::error::RichPattern::Token(token) => {
                                        format!("`{}`", **token)
                                    }
                                    chumsky::error::RichPattern::Label(label) => label.to_string(),
                                    chumsky::error::RichPattern::Identifier(name) => {
                                        format!("`{name}`")
                                    }
                                    chumsky::error::RichPattern::Any => "any character".to_owned(),
                                    chumsky::error::RichPattern::SomethingElse => {
                                        "something else".to_owned()
                                    }
                                    chumsky::error::RichPattern::EndOfInput => {
                                        "end of input".to_owned()
                                    }
                                    // `RichPattern` is `#[non_exhaustive]`, so a
                                    // future variant needs this fallback phrase.
                                    _ => "valid syntax".to_owned(),
                                };
                                if !expected.contains(&item) {
                                    expected.push(item);
                                }
                            }
                            let choices = match expected.as_slice() {
                                [] => "valid syntax".to_owned(),
                                [one] => one.clone(),
                                _ => expected.join(", "),
                            };
                            let more = if total > expected.len() {
                                ", or another valid token"
                            } else {
                                ""
                            };
                            format!("Invalid syntax here: expected {choices}{more}, but found {found}.")
                        }),
                    };
                    Diag {
                        line,
                        col,
                        msg: message,
                    }
        })
        .collect())
}
