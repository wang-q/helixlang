//! Parse HXS statements and evaluate value positions with HelixExpr.

mod coordinates;
mod diagnostic;
mod drawing;
mod eval;
mod grammar;
pub(crate) mod imports;
use imports::FileDiag;
#[cfg(test)]
mod bundled;
mod graphic;
#[cfg(test)]
mod libraries;
mod pictures;
mod profile;
pub use profile::{SiteWork, WorkProfile};
pub(crate) mod project;
#[cfg(feature = "test-support")]
pub(crate) mod registry;
mod slots;
mod spacing;
mod statistics;
mod svg_path;
#[cfg(test)]
mod tests;
mod tokens;

use crate::{
    Font, Vars,
    ast::{Diag, Stmt, Walk},
};
pub(crate) use diagnostic::MAX_COPIES;
use diagnostic::SourceIndex;
use drawing::Drawing;
use eval::Bindings;
pub(crate) use eval::ink;
use std::collections::BTreeMap;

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
    let drawing = Drawing::new(source, vars, font, None);
    file(drawing, None, false, None).map(|program| program.stmts)
}

/// Lower one evaluated scatter mark group into its restricted local drawing statements.
pub(crate) fn symbol(
    value: &crate::expr::Value,
    line: u32,
    col: u32,
) -> Result<Vec<Stmt>, String> {
    graphic::symbol(value, line, col)
}

pub(crate) type Pictures = BTreeMap<String, Picture>;

pub(crate) struct Picture {
    stmts: Vec<Stmt>,
    lines: Vec<SourceLine>,
}

pub(crate) fn picture_body(
    source: &str,
    vars: &Vars,
    font: &Font,
) -> Result<Picture, Vec<Diag>> {
    let drawing = Drawing::new(source, vars, font, None);
    if let Some(at) = drawing.import_start() {
        return Err(vec![drawing.diag(eval::Fault::new(
            at,
            "Imports are only allowed at the start of a file, not in a picture",
        ))]);
    }
    // A registered picture is always placed inside an instance group.
    let drawing = drawing.run_plain(1)?;
    // An instance inherits spacing at the call site, after expansion.
    let (stmts, lines) = read_files(&drawing, None, true).map_err(imports::plain)?;
    Ok(Picture { stmts, lines })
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
    pub lines: Vec<SourceLine>,
}

pub(crate) fn prepare(
    source: &str,
    vars: &Vars,
    font: &Font,
    pics: Option<&Pictures>,
    row: Option<InputRow<'_>>,
) -> Result<Program, Vec<Diag>> {
    file(Drawing::new(source, vars, font, row), pics, true, None)
}

pub(crate) fn with_work(
    source: &str,
    vars: &Vars,
    font: &Font,
    limit: usize,
    profile: Option<&mut WorkProfile>,
    row: Option<InputRow<'_>>,
) -> Result<Program, Vec<Diag>> {
    let mut drawing = Drawing::new(source, vars, font, row);
    drawing.work_limit = limit;
    file(drawing, None, true, profile)
}

fn file(
    drawing: Drawing<'_>,
    pics: Option<&Pictures>,
    virtual_lines: bool,
    profile: Option<&mut WorkProfile>,
) -> Result<Program, Vec<Diag>> {
    if drawing.import_start().is_some() {
        return imports::standalone(drawing, pics, virtual_lines, profile);
    }
    let report = std::cell::RefCell::default();
    let mut drawing = drawing;
    drawing.profile = profile.as_ref().map(|_| &report);
    let result = drawing.run_plain(0).and_then(|drawing| {
        finish(drawing, pics, virtual_lines).map_err(imports::plain)
    });
    if let Some(profile) = profile {
        *profile = report.into_inner();
    }
    result
}

fn finish(
    drawing: Drawing,
    pics: Option<&Pictures>,
    virtual_lines: bool,
) -> Result<Program, Vec<FileDiag>> {
    let (mut stmts, lines) = read_files(&drawing, pics, virtual_lines)?;
    spacing::resolve_spacing(&mut stmts, DEFAULT_SPACING);
    Ok(Program {
        stmts,
        bindings: drawing.bindings,
        result: drawing.result,
        has_drawing: drawing.has_drawing,
        lines,
    })
}

fn read_files(
    drawing: &Drawing,
    pics: Option<&Pictures>,
    virtual_lines: bool,
) -> Result<(Vec<Stmt>, Vec<SourceLine>), Vec<FileDiag>> {
    let mut index = SourceIndex::new(&drawing.text);
    index.registered = pics;
    index.origins = index.origins_of(drawing);
    index.virtual_lines = virtual_lines;
    if drawing.text.is_empty() {
        if let Some(diag) = &drawing.pending {
            return Err(vec![diag.clone()]);
        }
        return Ok((Vec::new(), index.origins));
    }
    let (output, errors) = grammar::parse(drawing, &mut index);
    if errors.is_empty() {
        if let Some(diag) = &drawing.pending {
            return Err(vec![diag.clone()]);
        }
        return Ok((output, index.origins));
    }
    Err(errors
        .into_iter()
        .map(|fault| drawing.file_diag(fault))
        .chain(drawing.pending.clone())
        .collect())
}
