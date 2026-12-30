//! Compile prepared project statements and attach the entry name to layout errors.
use super::{SourceMappedFigure, compile_stmts};
use crate::{
    Font, Vars,
    parse::{Frontend, Program},
};
pub use helixlang_syntax::compiler::FileDiag;
use std::collections::BTreeMap;

impl super::Options<'_> {
    /// Compile a virtual project using the embedded libraries for bare imports.
    pub fn compile_files(
        self,
        entry: &str,
        files: &BTreeMap<String, String>,
        vars: &Vars,
        font: &Font,
    ) -> Result<SourceMappedFigure, Vec<FileDiag>> {
        let host = self.host(vars);
        let input =
            Frontend::new(vars, font, self.limit, self.profile).files(entry, files)?;
        compile_project(input, host, font)
    }

    /// Apply the same output and work settings to the entry and its imports.
    pub fn compile_with_loader(
        self,
        entry: &str,
        text: &str,
        vars: &Vars,
        font: &Font,
        resolve: impl FnMut(&str) -> Result<String, String>,
        read: impl FnMut(&str) -> Result<String, String>,
    ) -> Result<SourceMappedFigure, Vec<FileDiag>> {
        let host = self.host(vars);
        let input = Frontend::new(vars, font, self.limit, self.profile)
            .with_loader(entry, text, resolve, read)?;
        compile_project(input, host, font)
    }
}

fn compile_project(
    (entry, program): (String, Program),
    host: super::Host<'_>,
    font: &Font,
) -> Result<SourceMappedFigure, Vec<FileDiag>> {
    let (execution, origins) = compile_stmts(program, host, font, true)
        .map_err(|errors| FileDiag::in_file(&entry, errors))?;
    Ok(SourceMappedFigure { execution, origins })
}
