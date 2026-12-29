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

impl super::Options<'_> {
    /// Compile a virtual project using the embedded libraries for bare imports.
    pub fn compile_files(
        self,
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
        self.compile_with_loader(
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
        let Self {
            limit,
            mut profile,
            png_enabled,
            raster_scatter,
        } = self;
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
            crate::parse::with_work(text, vars, font, limit, profile, None)
                .map_err(wrap)?
        } else {
            imports::prepare(&graph, vars, font, limit, profile)?
        };
        let (execution, origins) =
            compile_stmts(program, vars, font, true, png_enabled, raster_scatter)
                .map_err(wrap)?;
        Ok(SourceMappedFigure { execution, origins })
    }
}
