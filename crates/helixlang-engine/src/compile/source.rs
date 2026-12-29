//! Preserve source origins across drawing blocks and loop iterations.

use super::Execution;
use crate::{Diag, Figure};

/// A compiled figure with an origin for each top-level IR item.
#[derive(Clone, Debug)]
pub struct SourceMappedFigure {
    pub(super) execution: Execution,
    pub(super) origins: Vec<SourceOrigin>,
}

impl SourceMappedFigure {
    /// Discard source origins and take ownership of the execution.
    pub fn into_execution(self) -> Execution {
        self.execution
    }

    /// Returns the compiled figure.
    pub fn figure(&self) -> &Figure {
        &self.execution.figure
    }

    /// Access the program result and figure from the same traced run.
    pub fn execution(&self) -> &Execution {
        &self.execution
    }

    /// Returns the source location of each top-level IR item, in item order.
    pub fn origins(&self) -> &[SourceOrigin] {
        &self.origins
    }
}

/// An invocation of a picture, possibly inside a drawing loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PicCall {
    /// One-based source line of the `draw` that placed the registered picture.
    pub line: u32,
    /// One-based copy of the loop containing the call.
    pub each_copy: Option<usize>,
}

/// The source statement and optional `each` copy that produced an IR item.
///
/// Clips and opacity groups also have one child origin per enclosed item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceOrigin {
    /// One-based line number in the original source.
    pub line: u32,
    /// One-based `each` body copy, if the item came from an `each` statement.
    pub each_copy: Option<usize>,
    /// For a picture body, `line` and `each_copy` describe its definition.
    /// This field identifies the corresponding call in the drawing.
    pub usepic: Option<PicCall>,
    /// Origins of items inside a clip or opacity group, in item order.
    pub children: Vec<SourceOrigin>,
}

impl SourceOrigin {
    /// Builds a leaf origin for an item that contains no other items.
    pub fn leaf(line: u32, each_copy: Option<usize>) -> Self {
        SourceOrigin {
            line,
            each_copy,
            usepic: None,
            children: Vec::new(),
        }
    }
}

pub(super) struct SourceTables(pub Vec<crate::parse::SourceLine>);

impl SourceTables {
    fn get(&self, line: u32) -> Option<&crate::parse::SourceLine> {
        self.0.get(line.checked_sub(1)? as usize)
    }

    fn context(&self, source: &crate::parse::SourceLine) -> String {
        let mut context = String::new();
        if let Some(n) = source.copy {
            context.push_str(&format!(" in `each` item {n}"));
        }
        if let Some(call) = source.call.and_then(|line| self.get(line)) {
            context.push_str(&format!(" from `usepic` on line {}", call.line));
            if let Some(n) = call.copy {
                context.push_str(&format!(" in `each` item {n}"));
            }
        }
        context
    }

    pub(super) fn remap(&self, mut diags: Vec<Diag>) -> Vec<Diag> {
        for diag in &mut diags {
            if let Some(origin) = self.get(diag.line) {
                if let Some(call) = origin.call.and_then(|line| self.get(line)) {
                    diag.line = call.line;
                    diag.col = call.col;
                    diag.msg.push_str(&format!(
                        " in registered pic on line {}",
                        origin.line
                    ));
                    if let Some(n) = origin.copy {
                        diag.msg.push_str(&format!(" in `each` item {n}"));
                    }
                    if let Some(n) = call.copy {
                        diag.msg.push_str(&format!(", call in `each` item {n}"));
                    }
                } else {
                    diag.line = origin.line;
                    diag.col += origin.col - 1;
                    diag.msg.push_str(&self.context(origin));
                }
            }
        }
        diags
    }

    pub(super) fn at_line(&self, line: u32) -> SourceOrigin {
        let Some(origin) = self.get(line) else {
            return SourceOrigin::leaf(line, None);
        };
        let mut item = SourceOrigin::leaf(origin.line, origin.copy);
        if let Some(call) = origin.call.and_then(|line| self.get(line)) {
            item.usepic = Some(PicCall {
                line: call.line,
                each_copy: call.copy,
            });
        }
        item
    }
}

impl super::Compiler<'_> {
    /// Diagnostics that quote an earlier declaration need its original location
    /// before the message is built, independently of the current error location.
    pub(super) fn declaration_line(&self, line: u32) -> String {
        if let Some(sources) = self.source_tables
            && let Some(origin) = sources.get(line)
        {
            let context = sources.context(origin);
            let line = origin.line;
            if origin.call.is_some() {
                return format!("{line} in registered pic{context}");
            }
            format!("{line}{context}")
        } else {
            line.to_string()
        }
    }
}

#[cfg(test)]
mod source_trace_tests {
    use crate::compile::*;

    fn traced(source: &str) -> (Figure, Vec<SourceOrigin>) {
        let font = Font::builtin();
        let parsed = crate::parse::prepare(source, &vars::Vars::new(), font, None, None)
            .expect("source should parse");
        let (execution, origins) =
            compile_stmts(parsed, &vars::Vars::new(), font, true, false, None)
                .expect("source should compile");
        (execution.figure, origins)
    }

    #[test]
    fn each_copy_and_shadow_items_keep_their_source_origin() {
        let (figure, sources) =
            traced("each [10, 20] as @x {\n  draw circle([@x, 0],2, shadow=true);\n}");
        assert_eq!(figure.items.len(), 4);
        assert_eq!(
            sources,
            [
                SourceOrigin::leaf(2, Some(1)),
                SourceOrigin::leaf(2, Some(1)),
                SourceOrigin::leaf(2, Some(2)),
                SourceOrigin::leaf(2, Some(2)),
            ]
        );
    }

    #[test]
    fn binding_keeps_the_original_statement_line() {
        let (figure, sources) =
            traced("10 as @radius;\ndraw circle([0, 0],@radius, shadow=true);");
        assert_eq!(figure.items.len(), 2);
        assert_eq!(sources.len(), figure.items.len());
        assert!(
            sources
                .iter()
                .all(|source| *source == SourceOrigin::leaf(2, None))
        );
    }

    #[test]
    fn clip_wrappers_keep_their_own_source_line() {
        let (figure, sources) = traced(
            "draw rect([0,0],[20,20], name='window', fill='paper');
 draw group(clip='window') { draw circle([10,10],2); }",
        );
        assert_eq!(figure.items.len(), 2);
        assert_eq!(sources.len(), figure.items.len());
        assert_eq!(sources[0].line, 1);
        assert_eq!(sources[1].line, 2);
    }
}
