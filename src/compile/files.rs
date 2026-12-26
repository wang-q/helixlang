//! Project-relative source names and per-compilation file loading.
use super::{SourceMappedFigure, compile_stmts};
use crate::{
    Diag, Font, Vars,
    expr::imports::{Graph, Limits},
    parse::imports,
};
pub use imports::FileDiag;
use std::collections::BTreeMap;

fn normalize(from: &str, path: &str) -> Result<String, String> {
    if path.starts_with('/')
        || path.contains(['\\', ':', '\0'])
        || !path.ends_with(".hxs")
    {
        return Err(format!("Expected a relative .hxs file, got `{path}`"));
    }
    let mut parts: Vec<_> = from.split('/').collect();
    parts.pop();
    for part in path.split('/') {
        match part {
            "" | "." => (),
            ".." => {
                parts
                    .pop()
                    .ok_or_else(|| format!("Import outside project: {path}"))?;
            }
            name => parts.push(name),
        }
    }
    Ok(parts.join("/"))
}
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
    mut resolve: impl FnMut(&str) -> Result<String, String>,
    mut read: impl FnMut(&str) -> Result<String, String>,
    mut profile: Option<&mut crate::WorkProfile>,
) -> Result<SourceMappedFigure, Vec<FileDiag>> {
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
    let mut loaded = BTreeMap::new();
    let graph = Graph::load(
        &entry,
        text,
        Limits::default(),
        |from, path| {
            let id = normalize(from, path)?;
            normalize("", &resolve(&id)?)
        },
        |id| {
            let source = read(id)?;
            loaded.insert(id.to_owned(), source.clone());
            Ok(source)
        },
    )
    .map_err(|e| {
        let source = loaded.get(&e.source).map_or(text, String::as_str);
        imports::failure(e, source)
    })?;
    drop(loaded);
    let program = if graph.entry().declarations.is_empty() {
        let Some(profile) = profile else {
            return super::compile_with_source_map(text, vars, font).map_err(wrap);
        };
        crate::parse::profiled(text, vars, font, profile).map_err(wrap)?
    } else {
        imports::prepare(&graph, vars, font, profile)?
    };
    let (execution, origins) = compile_stmts(program, vars, font, true).map_err(wrap)?;
    Ok(SourceMappedFigure { execution, origins })
}
