//! Parse HXS statements and evaluate value positions with HelixExpr.

mod diagnostic;
mod drawing;
mod eval;
mod grammar;
mod pictures;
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
use diagnostic::SourceIndex;
use drawing::{Drawing, Root};
pub(crate) use eval::Bindings;
use grammar::grammar;
use std::collections::BTreeMap;

type ParseError<'src> =
    extra::Full<Rich<'src, char>, extra::SimpleState<SourceIndex>, ()>;

const DEFAULT_SPACING: Walk = Walk::Axes(crate::ast::ASIDE, crate::ast::ASIDE);

/// Run a file with the built-in font and no external inputs, returning its
/// drawing statements. Use [crate::execute] to keep the final expression.
pub fn parse_subset(source: &str) -> Result<Vec<Stmt>, Vec<Diag>> {
    parse_with(source, &Vars::new(), Font::builtin())
}

/// Run a file with typed inputs and return statements in source coordinates.
pub fn parse_with(
    source: &str,
    vars: &Vars,
    font: &Font,
) -> Result<Vec<Stmt>, Vec<Diag>> {
    statements(Drawing::prepare(source, vars, font, Root::File(None))?)
}

pub(crate) fn picture_body(
    source: &str,
    vars: &Vars,
    font: &Font,
) -> Result<Vec<Stmt>, Vec<Diag>> {
    statements(Drawing::prepare(source, vars, font, Root::Picture)?)
}

fn statements(drawing: Drawing<'_>) -> Result<Vec<Stmt>, Vec<Diag>> {
    let mut index = SourceIndex::new(&drawing.text);
    index.origins = index.origins_of(&drawing);
    read(&drawing, index).map(|(stmts, _)| stmts)
}

/// A virtual line is unique for each statement and each loop iteration.
/// Its text is an unchanged substring of one original line.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SourceLine {
    pub line: u32,
    pub col: u32,
    pub copy: Option<usize>,
    /// Virtual line of the invocation, if this line comes from a picture.
    pub call: Option<u32>,
    pub registered: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct InputRow<'a> {
    pub headers: &'a [&'a str],
    pub values: &'a [crate::expr::Value],
}

pub(crate) struct Program {
    pub stmts: Vec<Stmt>,
    pub bindings: Bindings,
    pub result: Option<crate::expr::Value>,
    pub has_drawing: bool,
    pub inputs: std::rc::Rc<Bindings>,
    pub lines: Vec<SourceLine>,
}

pub(crate) fn prepare(
    source: &str,
    vars: &Vars,
    font: &Font,
    pics: BTreeMap<String, Vec<Stmt>>,
    row: Option<InputRow<'_>>,
) -> Result<Program, Vec<Diag>> {
    let drawing = Drawing::prepare(source, vars, font, Root::File(row))?;
    let mut index = SourceIndex::new(&drawing.text);
    index.registered = pics;
    index.origins = index.origins_of(&drawing);
    index.virtual_lines = true;
    let (stmts, lines) = read(&drawing, index)?;
    Ok(Program {
        stmts,
        bindings: drawing.bindings,
        result: drawing.result,
        has_drawing: drawing.has_drawing,
        inputs: drawing.inputs,
        lines,
    })
}

fn read(
    drawing: &Drawing,
    index: SourceIndex,
) -> Result<(Vec<Stmt>, Vec<SourceLine>), Vec<Diag>> {
    if drawing.text.is_empty() {
        if let Some(diag) = &drawing.pending {
            return Err(vec![diag.clone()]);
        }
        return Ok((Vec::new(), index.origins));
    }
    let source = drawing.text.as_str();
    let mut source_index = extra::SimpleState(index);
    let (output, errors) = grammar(drawing)
        .parse_with_state(source, &mut source_index)
        .into_output_errors();
    if errors.is_empty() {
        if let Some(diag) = &drawing.pending {
            return Err(vec![diag.clone()]);
        }
        let stmts = output.ok_or_else(|| {
            vec![Diag {
                line: source_index.position(source.len()).0,
                col: source_index.position(source.len()).1,
                msg: "The parser produced no syntax tree.".to_owned(),
            }]
        })?;
        return Ok((stmts, source_index.0.origins));
    }
    Err(errors
        .into_iter()
        .map(|error| diagnostic::render(&error, drawing, &source_index))
        .chain(drawing.pending.clone())
        .collect())
}
