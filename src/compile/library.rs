//! Data-only definitions local to one host-provided library.
use super::{Execution, SourceMappedFigure, compile_stmts};
use crate::{
    Figure, Font, Vars,
    ast::{Coord, Diag, Stmt},
    parse,
};
use std::collections::BTreeMap;

/// Reusable shapes, path marks and named coordinate expressions.
/// Instances use `usepic` and coordinates use the ordinary name table.
#[derive(Default)]
pub struct Library {
    pics: parse::Pictures,
    coordinates: BTreeMap<String, Coord>,
}

fn is_name_segment(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && chars.all(|c| c.is_alphanumeric() || c == '_')
}

fn invalid_name(name: &str) -> Vec<Diag> {
    vec![Diag {
        line: 1,
        col: 1,
        msg: format!("Invalid or repeated library name `{name}`"),
    }]
}

impl Library {
    /// Register a picture body for `draw usepic("name");`. Its name can
    /// contain hyphen-separated identifiers. Each expression statement in
    /// the body must end with a semicolon.
    pub fn register_pic(&mut self, name: &str, body: &str) -> Result<(), Vec<Diag>> {
        self.register_pic_with(name, body, &Vars::new(), Font::builtin())
    }

    /// Evaluate a reusable drawing with its own inputs and font at registration.
    /// Repeated instances share the parsed body. Give the outer group a
    /// unique name at each call if it needs to be referenced.
    pub fn register_pic_with(
        &mut self,
        name: &str,
        body: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<(), Vec<Diag>> {
        if !name.split('-').all(is_name_segment) || self.pics.contains_key(name) {
            return Err(invalid_name(name));
        }
        self.pics
            .insert(name.into(), parse::picture_body(body, vars, font)?);
        Ok(())
    }
    /// Resolve an expression against each drawing's names, including forward references.
    pub fn register_coordinate(
        &mut self,
        name: &str,
        at: Coord,
    ) -> Result<(), Vec<Diag>> {
        if !is_name_segment(name) || self.coordinates.contains_key(name) {
            return Err(invalid_name(name));
        }
        self.coordinates.insert(name.into(), at);
        Ok(())
    }
    /// Compile with these definitions in scope for this drawing only.
    pub fn compile(
        &self,
        src: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<Figure, Vec<Diag>> {
        self.execute(src, vars, font).map(|out| out.figure)
    }

    /// Run a program with these definitions and keep its optional result.
    pub fn execute(
        &self,
        src: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<Execution, Vec<Diag>> {
        let program = self.prepare(src, vars, font)?;
        compile_stmts(program, vars, font, false, None).map(|(execution, _)| execution)
    }

    /// Compile with the library and trace every item to its drawing statement.
    /// For registered pictures, [`super::SourceOrigin::usepic`] records the
    /// call site separately from the definition line and loop iteration.
    ///
    /// ```
    /// use helixlang::{Font, Library, Vars};
    ///
    /// let mut library = Library::default();
    /// library.register_pic("dot", "3 as @r;\ndraw circle([0,0],@r);").unwrap();
    /// let mapped = library.compile_with_source_map(
    ///     "draw usepic('dot', at=[12,8]);", &Vars::new(), Font::builtin()
    /// ).unwrap();
    /// let origin = &mapped.origins()[0];
    /// assert_eq!(origin.line, 2);
    /// assert_eq!(origin.usepic.unwrap().line, 1);
    /// ```
    pub fn compile_with_source_map(
        &self,
        src: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<SourceMappedFigure, Vec<Diag>> {
        let program = self.prepare(src, vars, font)?;
        let (execution, origins) = compile_stmts(program, vars, font, true, None)?;
        Ok(SourceMappedFigure { execution, origins })
    }

    fn prepare(
        &self,
        src: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<parse::Program, Vec<Diag>> {
        let mut program = parse::prepare(src, vars, font, Some(&self.pics), None)?;
        program
            .stmts
            .extend(self.coordinates.iter().map(|(name, at)| Stmt::Point {
                at: at.clone(),
                name: name.clone(),
                dot: false,
                keys: Vec::new(),
                line: 1,
            }));
        Ok(program)
    }
}
