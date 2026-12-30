//! Prepare HXS inputs for layout without retaining the import graph.
use crate::{
    Diag, Font, Vars,
    parse::{
        self, InputRow, Program, WorkProfile,
        imports::{self, FileDiag, normalize},
    },
};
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

impl FileDiag {
    /// Attach the entry path to diagnostics produced outside a library.
    pub fn in_file(entry: &str, errors: Vec<Diag>) -> Vec<Self> {
        errors
            .into_iter()
            .map(|diag| Self {
                file: entry.into(),
                diag,
            })
            .collect()
    }
}

/// Evaluation inputs and budget for one compilation.
pub struct Frontend<'a> {
    vars: &'a Vars,
    font: &'a Font,
    limit: usize,
    profile: Option<&'a mut WorkProfile>,
}

impl<'a> Frontend<'a> {
    /// Start a fresh report even if input validation fails before evaluation.
    pub fn new(
        vars: &'a Vars,
        font: &'a Font,
        limit: usize,
        mut profile: Option<&'a mut WorkProfile>,
    ) -> Self {
        if let Some(p) = profile.as_deref_mut() {
            *p = WorkProfile::default();
        }
        Self {
            vars,
            font,
            limit,
            profile,
        }
    }

    /// Evaluate one source with an optional physical row.
    pub fn source(
        self,
        text: &str,
        row: Option<InputRow<'_>>,
    ) -> Result<Program, Vec<Diag>> {
        if let Some(InputRow { headers, values }) = row
            && values.len() != headers.len() + 1
        {
            return Err(vec![Diag {
                line: 1,
                col: 1,
                msg: format!(
                    "Expected the original row and {} fields, got {} values 'Arity'",
                    headers.len(),
                    values.len()
                ),
            }]);
        }
        parse::with_work(text, self.vars, self.font, self.limit, self.profile, row)
    }

    /// Return the normalized entry name and program for a virtual project.
    pub fn files(
        self,
        entry: &str,
        files: &BTreeMap<String, String>,
    ) -> Result<(String, Program), Vec<FileDiag>> {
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
        self.with_loader(
            &entry,
            text,
            |id| Ok(id.into()),
            |id| {
                sources
                    .get(id)
                    .map(|(_, s)| (*s).clone())
                    .ok_or_else(|| format!("Missing file {id}"))
            },
        )
    }

    /// Resolve local imports through the host and bare imports from the bundle.
    pub fn with_loader(
        self,
        entry: &str,
        text: &str,
        resolve: impl FnMut(&str) -> Result<String, String>,
        read: impl FnMut(&str) -> Result<String, String>,
    ) -> Result<(String, Program), Vec<FileDiag>> {
        let entry = normalize("", entry).map_err(|msg| invalid(entry, msg))?;
        let graph = imports::load(&entry, text, resolve, read)?;
        let program = if graph.entry().declarations.is_empty() {
            self.source(text, None)
                .map_err(|errors| FileDiag::in_file(&entry, errors))?
        } else {
            imports::prepare(&graph, self.vars, self.font, self.limit, self.profile)?
        };
        Ok((entry, program))
    }
}
