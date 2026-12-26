//! Bind the entry before evaluating any imported program.
use super::{
    Drawing, Program, SourceIndex,
    eval::{self, Fault},
    graphic,
};
use crate::{
    Diag, Font, Vars,
    expr::{
        self,
        imports::{Failure, Graph},
    },
};
use std::sync::Arc;

/// A diagnostic in a named project source.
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

pub(crate) fn failure(error: Failure, source: &str) -> Vec<FileDiag> {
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
    profile: Option<&mut super::WorkProfile>,
) -> Result<Program, Vec<FileDiag>> {
    let report = |e| graph_failure(graph, e, font);
    let mut drawing = Drawing::new(graph.entry_text(), vars, font, None);
    graph
        .check_inputs(
            &drawing
                .inputs
                .keys()
                .map(String::as_str)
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
    let work = std::cell::RefCell::new(if profile.is_some() {
        expr::WorkBudget::profiled()
    } else {
        expr::WorkBudget::default()
    });
    drawing.work = Some(&work);
    let result = Drawing::run_body(drawing, 0, graph.entry().body.start, tree)
        .and_then(|drawing| super::finish(drawing, None));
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
                    eval::host_call(self.font, name, args).map_err(|reason| {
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
