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
        let input =
            Frontend::new(vars, font, self.limit, self.profile).files(entry, files)?;
        compile_project(input, vars, font, self.png_enabled, self.raster_scatter)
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
        let input = Frontend::new(vars, font, self.limit, self.profile)
            .with_loader(entry, text, resolve, read)?;
        compile_project(input, vars, font, self.png_enabled, self.raster_scatter)
    }
}

fn compile_project(
    (entry, program): (String, Program),
    vars: &Vars,
    font: &Font,
    png_enabled: bool,
    raster_scatter: Option<std::num::NonZeroU32>,
) -> Result<SourceMappedFigure, Vec<FileDiag>> {
    let (execution, origins) =
        compile_stmts(program, vars, font, true, png_enabled, raster_scatter)
            .map_err(|errors| FileDiag::in_file(&entry, errors))?;
    Ok(SourceMappedFigure { execution, origins })
}
