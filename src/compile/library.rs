//! Data-only definitions local to one host-provided library.
use super::{Execution, compile_stmts};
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
    pics: BTreeMap<String, Vec<Stmt>>,
    coordinates: BTreeMap<String, Coord>,
}

fn invalid_name(name: &str) -> Vec<Diag> {
    vec![Diag {
        line: 1,
        col: 1,
        msg: format!("Invalid or repeated library name `{name}`"),
    }]
}

impl Library {
    /// Register a literal picture body, parsed once. The name follows the same
    /// rules as `pic name { ... }`, including hyphenated segments. Every
    /// expression statement in the body must end with a semicolon.
    pub fn register_pic(&mut self, name: &str, body: &str) -> Result<(), Vec<Diag>> {
        self.register_pic_with(name, body, &Vars::new(), Font::builtin())
    }

    /// Evaluate a reusable drawing with its own inputs and font at registration.
    /// Subsequent instances share the parsed statements and have separate names.
    pub fn register_pic_with(
        &mut self,
        name: &str,
        body: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<(), Vec<Diag>> {
        if !parse::is_picture_name(name) || self.pics.contains_key(name) {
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
        if !parse::is_name_segment(name) || self.coordinates.contains_key(name) {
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
        let mut program = parse::prepare(src, vars, font, self.pics.clone(), None)?;
        program
            .stmts
            .extend(self.coordinates.iter().map(|(name, at)| Stmt::Point {
                at: at.clone(),
                name: name.clone(),
                dot: false,
                keys: Vec::new(),
                line: 1,
            }));
        compile_stmts(program, font, false).map(|(execution, _)| execution)
    }
}
