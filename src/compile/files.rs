//! Project-relative source names and per-compilation file loading.
use super::{SourceMappedFigure, compile_stmts};
use crate::{
    Diag, Font, Vars,
    parse::imports::{self, normalize},
};
pub use imports::FileDiag;
use std::collections::BTreeMap;

fn invalid(file: &str, msg: String) -> Vec<FileDiag> {
    vec![FileDiag {
        file: file.into(),
        diag: Diag {
            line: 1,
            col: 1,
            msg,
        },
    }]
}

/// Compile an entry and its libraries from a virtual project.
/// Bare imports use the embedded standard library. Project files with the
/// same names remain accessible through relative paths such as `./plot.hxs`.
pub fn compile_files(
    entry: &str,
    files: &BTreeMap<String, String>,
    vars: &Vars,
    font: &Font,
) -> Result<SourceMappedFigure, Vec<FileDiag>> {
    let entry = normalize("", entry).map_err(|msg| invalid(entry, msg))?;
    let mut sources = BTreeMap::new();
    for (name, source) in files {
        let id = normalize("", name).map_err(|msg| invalid(name, msg))?;
        if let Some((previous, _)) = sources.insert(id, (name, source)) {
            return Err(invalid(
                name,
                format!("Duplicate project files: {previous} and {name}"),
            ));
        }
    }
    let (_, text) = sources
        .get(&entry)
        .ok_or_else(|| invalid(&entry, "Missing entry".into()))?;
    compile_with_loader(
        &entry,
        text,
        vars,
        font,
        |id| Ok(id.into()),
        |id| {
            sources
                .get(id)
                .map(|(_, s)| (*s).clone())
                .ok_or_else(|| format!("Missing file {id}"))
        },
    )
}

/// Resolve normalized project paths to canonical identities and read each once.
/// The resolver must enforce the physical project boundary when following links.
/// Neither callback is invoked for standard libraries.
pub fn compile_with_loader(
    entry: &str,
    text: &str,
    vars: &Vars,
    font: &Font,
    resolve: impl FnMut(&str) -> Result<String, String>,
    read: impl FnMut(&str) -> Result<String, String>,
) -> Result<SourceMappedFigure, Vec<FileDiag>> {
    compile_with_loader_and_profile(entry, text, vars, font, resolve, read, None)
}

/// Like [compile_with_loader], optionally collecting work even on evaluation errors.
pub fn compile_with_loader_and_profile(
    entry: &str,
    text: &str,
    vars: &Vars,
    font: &Font,
    resolve: impl FnMut(&str) -> Result<String, String>,
    read: impl FnMut(&str) -> Result<String, String>,
    profile: Option<&mut crate::WorkProfile>,
) -> Result<SourceMappedFigure, Vec<FileDiag>> {
    super::WorkOptions {
        profile,
        ..Default::default()
    }
    .compile_with_loader(entry, text, vars, font, resolve, read)
}

impl super::WorkOptions<'_> {
    /// Like [compile_with_loader], with the supplied work limit and optional report.
    pub fn compile_with_loader(
        self,
        entry: &str,
        text: &str,
        vars: &Vars,
        font: &Font,
        resolve: impl FnMut(&str) -> Result<String, String>,
        read: impl FnMut(&str) -> Result<String, String>,
    ) -> Result<SourceMappedFigure, Vec<FileDiag>> {
        super::CompileOptions {
            work: self,
            ..Default::default()
        }
        .compile_with_loader(entry, text, vars, font, resolve, read)
    }
}

impl super::CompileOptions<'_> {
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
        let super::WorkOptions { limit, mut profile } = self.work;
        if let Some(p) = profile.as_deref_mut() {
            *p = crate::WorkProfile::default();
        }
        let entry = normalize("", entry).map_err(|msg| invalid(entry, msg))?;
        let wrap = |errors: Vec<Diag>| {
            errors
                .into_iter()
                .map(|diag| FileDiag {
                    file: entry.clone(),
                    diag,
                })
                .collect::<Vec<_>>()
        };
        let graph = imports::load(&entry, text, resolve, read)?;
        let program = if graph.entry().declarations.is_empty() {
            crate::parse::with_work(text, vars, font, limit, profile).map_err(wrap)?
        } else {
            imports::prepare(&graph, vars, font, limit, profile)?
        };
        let (execution, origins) =
            compile_stmts(program, vars, font, true, self.raster_scatter)
                .map_err(wrap)?;
        Ok(SourceMappedFigure { execution, origins })
    }
}
