//! Data-only definitions local to one host-provided library.
use super::{compile_stmts, remap};
use crate::{
    Figure, Font, Vars,
    ast::{Coord, Diag, Stmt},
    parse, vars,
};
use std::collections::BTreeMap;

/// Reusable shapes, path marks and named coordinate expressions.
/// Instances use `usepic` and coordinates use the ordinary name table.
#[derive(Default)]
pub struct Library {
    pics: BTreeMap<String, Vec<Stmt>>,
    coordinates: BTreeMap<String, Coord>,
}

fn check(name: &str, duplicate: bool) -> Result<(), Vec<Diag>> {
    let valid = name.starts_with(|c: char| c == '_' || c.is_alphabetic())
        && name.chars().all(|c| c == '_' || c.is_alphanumeric());
    if valid && !duplicate {
        return Ok(());
    }
    Err(vec![Diag {
        line: 1,
        col: 1,
        msg: format!("Invalid or repeated library name `{name}`"),
    }])
}

impl Library {
    /// Register a literal group body, parsed once. The host supplies no callbacks.
    pub fn register_pic(&mut self, name: &str, body: &str) -> Result<(), Vec<Diag>> {
        check(name, self.pics.contains_key(name))?;
        self.pics.insert(name.into(), parse::parse_subset(body)?);
        Ok(())
    }
    /// Resolve an expression against each drawing's names, including forward references.
    pub fn register_coordinate(
        &mut self,
        name: &str,
        at: Coord,
    ) -> Result<(), Vec<Diag>> {
        check(name, self.coordinates.contains_key(name))?;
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
        let expanded = vars::substitute_lets_mapped_columns(src, vars, font)?;
        let mut stmts = parse::with_pics(&expanded.0, self.pics.clone())
            .map_err(|diags| remap(diags, &expanded.2, &expanded.3))?;
        stmts.extend(self.coordinates.iter().map(|(name, at)| Stmt::Point {
            at: at.clone(),
            name: name.clone(),
            dot: false,
            keys: Vec::new(),
            line: 1,
        }));
        compile_stmts(expanded, stmts, font, vars, false).map(|(figure, _)| figure)
    }
}
