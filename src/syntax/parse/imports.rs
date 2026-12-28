//! Bind the entry before evaluating any imported program.
use super::{
    Drawing, Pictures, Program, SourceIndex,
    eval::{self, Fault},
    graphic,
};
use crate::{
    Diag, Font, Vars,
    expr::{
        self,
        imports::{Failure, Graph, Limits},
    },
};
use std::{borrow::Cow, collections::BTreeMap, sync::Arc};

/// A diagnostic in a project file or an embedded library.
#[derive(Debug, Clone)]
pub struct FileDiag {
    pub file: String,
    pub diag: Diag,
}
impl std::fmt::Display for FileDiag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.file, self.diag)
    }
}

pub(super) fn plain(errors: Vec<FileDiag>) -> Vec<Diag> {
    errors.into_iter().map(|e| e.diag).collect()
}

// A colon is never valid in a project identity, including a resolver result.
const STANDARD: &str = "std:";

// Share the source bytes across all instantiations of the project loader.
static LIBRARIES: &[(&str, &str)] = &[
    ("marks.hxs", include_str!("../../../library/marks.hxs")),
    ("themes.hxs", include_str!("../../../library/themes.hxs")),
    ("panels.hxs", include_str!("../../../library/panels.hxs")),
    ("groups.hxs", include_str!("../../../library/groups.hxs")),
    ("lines.hxs", include_str!("../../../library/lines.hxs")),
    ("areas.hxs", include_str!("../../../library/areas.hxs")),
    ("bins.hxs", include_str!("../../../library/bins.hxs")),
    (
        "distributions.hxs",
        include_str!("../../../library/distributions.hxs"),
    ),
    ("points.hxs", include_str!("../../../library/points.hxs")),
    ("scales.hxs", include_str!("../../../library/scales.hxs")),
    ("sectors.hxs", include_str!("../../../library/sectors.hxs")),
    ("radial.hxs", include_str!("../../../library/radial.hxs")),
    (
        "parallel.hxs",
        include_str!("../../../library/parallel.hxs"),
    ),
    ("stages.hxs", include_str!("../../../library/stages.hxs")),
    ("micro.hxs", include_str!("../../../library/micro.hxs")),
    ("stocks.hxs", include_str!("../../../library/stocks.hxs")),
    ("vectors.hxs", include_str!("../../../library/vectors.hxs")),
    ("sets.hxs", include_str!("../../../library/sets.hxs")),
    (
        "contours.hxs",
        include_str!("../../../library/contours.hxs"),
    ),
    ("flows.hxs", include_str!("../../../library/flows.hxs")),
    ("ranges.hxs", include_str!("../../../library/ranges.hxs")),
    ("ridges.hxs", include_str!("../../../library/ridges.hxs")),
    ("signals.hxs", include_str!("../../../library/signals.hxs")),
    (
        "quantiles.hxs",
        include_str!("../../../library/quantiles.hxs"),
    ),
    ("matrix.hxs", include_str!("../../../library/matrix.hxs")),
    (
        "regression.hxs",
        include_str!("../../../library/regression.hxs"),
    ),
    (
        "agreement.hxs",
        include_str!("../../../library/agreement.hxs"),
    ),
    ("hexbin.hxs", include_str!("../../../library/hexbin.hxs")),
    (
        "raincloud.hxs",
        include_str!("../../../library/raincloud.hxs"),
    ),
    (
        "survival.hxs",
        include_str!("../../../library/survival.hxs"),
    ),
    ("table.hxs", include_str!("../../../library/table.hxs")),
];

pub(crate) fn normalize(from: &str, path: &str) -> Result<String, String> {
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

pub(crate) fn load(
    entry: &str,
    text: &str,
    mut resolve: impl FnMut(&str) -> Result<String, String>,
    mut read: impl FnMut(&str) -> Result<String, String>,
) -> Result<Graph, Vec<FileDiag>> {
    // Keep sources for invalid nested headers. Embedded bytes are already static.
    let mut loaded = BTreeMap::new();
    Graph::load(
        entry,
        text,
        Limits::default(),
        |from, path| {
            // Select the source before normalization can discard the leading "./".
            if !path.contains('/') {
                let name = normalize("", path)?;
                return Ok(format!("{STANDARD}{name}"));
            }
            if from.starts_with(STANDARD) {
                return Err("Standard libraries cannot import project files".into());
            }
            let id = normalize(from, path)?;
            normalize("", &resolve(&id)?)
        },
        |id| {
            let source = if let Some(name) = id.strip_prefix(STANDARD) {
                let Some((_, source)) = LIBRARIES.iter().find(|(key, _)| *key == name)
                else {
                    return Err(format!(
                        "Unknown standard library `{name}`. For a local file use `./{name}`"
                    ));
                };
                Cow::Borrowed(*source)
            } else {
                Cow::Owned(read(id)?)
            };
            loaded.insert(id.to_owned(), source.clone());
            Ok(source.into_owned())
        },
    )
    .map_err(|e| {
        let source = loaded.get(&e.source).map_or(text, AsRef::as_ref);
        failure(e, source)
    })
}

fn failure(error: Failure, source: &str) -> Vec<FileDiag> {
    let (line, col) =
        SourceIndex::new(source).position(error.error.span.start.min(source.len()));
    let msg = format!(
        "{} ({:?}) [{}]",
        error.message,
        error.error.kind,
        error.chain.join(" -> ")
    );
    vec![FileDiag {
        file: error.source,
        diag: Diag { line, col, msg },
    }]
}

fn import_sites(graph: &Graph, file: &str, message: &mut String) {
    let mut parent = file;
    while let Some((name, decl)) = graph.parent(parent) {
        let (line, col) =
            SourceIndex::new(graph.source(name).unwrap()).position(decl.path_span.start);
        message.push_str(&format!(" imported at {name}:{line}:{col}"));
        parent = name;
    }
}

fn graph_failure(graph: &Graph, e: Failure, font: &Font) -> Vec<FileDiag> {
    let source = graph.source(&e.source).unwrap();
    let origin = Drawing::new(source, &Vars::new(), font, None);
    let word = source.get(e.error.span.clone()).unwrap_or("");
    let mut fault = if e.error.kind == expr::Kind::Syntax
        && crate::STATEMENTS.contains(&word)
    {
        Fault::new(
            e.error.span.start,
            format!("Unexpected drawing statement `{word}` in a library (Syntax)"),
        )
    } else if e.message.starts_with("library has no result") {
        Fault::new(
            source.len(),
            "Library has no result. End with an expression without a semicolon (Syntax)",
        )
    } else if e.error.kind == expr::Kind::Limit {
        Fault::new(
            e.error.span.start,
            "Library exceeds the project budget (Limit)",
        )
    } else {
        Fault::expression(&origin, e.error)
    };
    import_sites(graph, &e.source, &mut fault.msg);
    vec![FileDiag {
        file: e.source,
        diag: origin.diag(fault),
    }]
}

pub(crate) fn prepare(
    graph: &Graph,
    vars: &Vars,
    font: &Font,
    limit: usize,
    profile: Option<&mut super::WorkProfile>,
) -> Result<Program, Vec<FileDiag>> {
    let mut drawing = Drawing::new(graph.entry_text(), vars, font, None);
    drawing.work_limit = limit;
    evaluate(graph, drawing, None, true, profile)
}

pub(super) fn standalone(
    drawing: Drawing<'_>,
    pics: Option<&Pictures>,
    virtual_lines: bool,
    profile: Option<&mut super::WorkProfile>,
) -> Result<Program, Vec<Diag>> {
    let no_files = |path: &str| {
        Err(format!(
            "Local import `{path}` requires a file source. Use compile_files or the hxs CLI."
        ))
    };
    let graph =
        load(&drawing.source_id, drawing.source, no_files, no_files).map_err(plain)?;
    evaluate(&graph, drawing, pics, virtual_lines, profile).map_err(|errors| {
        // A string caller can highlight only the entry. Keep the full definition
        // location in the message and point to the corresponding import.
        errors
            .into_iter()
            .map(|e| {
                let mut file = e.file.as_str();
                while let Some((parent, decl)) = graph.parent(file) {
                    if parent == graph.entry_id() {
                        let (line, col) = SourceIndex::new(graph.entry_text())
                            .position(decl.path_span.start);
                        return Diag {
                            line,
                            col,
                            msg: e.to_string(),
                        };
                    }
                    file = parent;
                }
                e.diag
            })
            .collect()
    })
}

fn evaluate(
    graph: &Graph,
    drawing: Drawing<'_>,
    pics: Option<&Pictures>,
    virtual_lines: bool,
    profile: Option<&mut super::WorkProfile>,
) -> Result<Program, Vec<FileDiag>> {
    let font = drawing.font;
    let report = |e| graph_failure(graph, e, font);
    let mut drawing = drawing;
    graph
        .check_inputs(
            &drawing
                .inputs
                .keys()
                .map(String::as_str)
                .chain(
                    drawing
                        .row
                        .into_iter()
                        .flat_map(|row| row.headers.iter().copied()),
                )
                .collect::<Vec<_>>(),
        )
        .map_err(report)?;
    let plan = graph
        .check(eval::arity, graphic::named_arguments)
        .map_err(report)?;
    let tree = graph
        .entry_program(eval::arity, graphic::named_arguments)
        .ok()
        .map(|(tree, _)| tree);
    drawing.source_id = graph.source_id(graph.entry_id()).unwrap().clone();
    drawing.imports = Some(&plan);
    for name in graph.aliases() {
        drawing.inputs.insert(name.into(), expr::Value::Null);
    }
    let work = expr::WorkBudget::new(drawing.work_limit);
    let work = std::cell::RefCell::new(if profile.is_some() {
        work.with_profile()
    } else {
        work
    });
    drawing.work = Some(&work);
    let result = Drawing::run_body(drawing, 0, graph.entry().body.start, tree)
        .and_then(|drawing| super::finish(drawing, pics, virtual_lines));
    if let Some(profile) = profile {
        profile.project(&work.into_inner(), graph);
    }
    result
}

impl Drawing<'_> {
    pub(super) fn initialize(&mut self) -> Result<(), Vec<FileDiag>> {
        let Some(plan) = self.imports else {
            return Ok(());
        };
        let graph = plan.graph();
        let mut work = self.work.unwrap().borrow_mut();
        let mut message = None;
        let values = plan
            .initialize(
                &mut |name, args| {
                    eval::host_call(self, name, args).map_err(|reason| {
                        message = Some(reason);
                        expr::Kind::Domain
                    })
                },
                &mut work,
            )
            .map_err(|mut e| {
                if let Some(detail) = e.detail.take() {
                    let mut diag =
                        self.file_diag(self.expression_fault(0, *detail, message));
                    if let Some(file) = e.chain.last() {
                        import_sites(graph, file, &mut diag.diag.msg);
                    }
                    return vec![diag];
                }
                graph_failure(graph, e, self.font)
            })?;
        for (name, value) in graph.aliases().into_iter().zip(values) {
            self.inputs.insert(name.into(), value);
        }
        Ok(())
    }

    pub(super) fn file_diag(&self, fault: Fault) -> FileDiag {
        if let Some(id) = &fault.file {
            let source = self.imports.unwrap().graph().source(id).unwrap();
            let (line, col) = SourceIndex::new(source).position(fault.span.start);
            return FileDiag {
                file: id.to_string(),
                diag: Diag {
                    line,
                    col,
                    msg: fault.msg,
                },
            };
        }
        FileDiag {
            file: self.source_id.to_string(),
            diag: self.diag(fault),
        }
    }

    pub(super) fn import_fault(
        &self,
        graph: &Graph,
        offset: usize,
        mut error: expr::DetailedError,
        message: Option<graphic::CallError>,
    ) -> Fault {
        let known = |id: &Arc<str>| {
            graph
                .source_id(id)
                .is_some_and(|other| Arc::ptr_eq(other, id))
        };
        let frames = std::mem::take(&mut error.frames);
        let mut fault = if let Some(id) = error.source_id.clone().filter(known) {
            let mut origin =
                Drawing::new(graph.source(&id).unwrap(), &Vars::new(), self.font, None);
            origin.source_id = id.clone();
            let mut fault = origin.expression_fault(offset, error, message);
            fault.file = Some(id);
            fault
        } else {
            let mut fault = Fault::new(
                offset,
                format!("Error in external function ({:?})", error.error.kind),
            );
            if let Some(frame) = frames
                .iter()
                .find(|f| f.source_id.as_ref().is_some_and(known))
            {
                fault.file = frame.source_id.clone();
                fault.span = frame.span.clone();
            }
            fault
        };
        for frame in frames {
            if let Some(id) = frame.source_id.filter(known) {
                let (line, col) = SourceIndex::new(graph.source(&id).unwrap())
                    .position(frame.span.start);
                fault.msg.push_str(&format!(" called at {id}:{line}:{col}"));
            }
            if let Some(cb) = frame.callback {
                fault
                    .msg
                    .push_str(&format!(" in `{}` item {}", cb.name, cb.index + 1));
            }
        }
        fault
    }
}
