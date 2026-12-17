//! Source origins and remapping after variable expansion.

use crate::{Diag, Figure};

/// A compiled figure with an origin for each top-level IR item.
#[derive(Clone, Debug)]
pub struct SourceMappedFigure {
    pub(super) figure: Figure,
    pub(super) origins: Vec<SourceOrigin>,
}

impl SourceMappedFigure {
    /// Returns the compiled figure.
    pub fn figure(&self) -> &Figure {
        &self.figure
    }

    /// Returns the source location of each top-level IR item, in item order.
    pub fn origins(&self) -> &[SourceOrigin] {
        &self.origins
    }
}

/// The source statement and optional `each` copy that produced an IR item.
///
/// A clip owns a nested origin for each item inside it; every other item has
/// `children` empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceOrigin {
    /// One-based line number in the original source.
    pub line: u32,
    /// One-based `each` body copy, if the item came from an `each` statement.
    pub each_copy: Option<usize>,
    /// Origins of the items inside a clip, in item order.
    pub children: Vec<SourceOrigin>,
}

impl SourceOrigin {
    /// Builds a leaf origin for an item that contains no other items.
    pub fn leaf(line: u32, each_copy: Option<usize>) -> Self {
        SourceOrigin {
            line,
            each_copy,
            children: Vec::new(),
        }
    }
}

/// Puts diagnostics back on the lines the author wrote.
///
/// `each` copies a body, so the text the parser sees is longer than the file.
/// The expansion pass keeps a line table; this walks the diagnostics through it.
/// An empty table means nothing was copied, and the numbers are already right.
pub(super) fn remap(
    diags: Vec<Diag>,
    map: &[u32],
    columns: &[Option<Vec<(u32, u32)>>],
) -> Vec<Diag> {
    if map.is_empty() {
        return diags;
    }
    diags
        .into_iter()
        .map(|d| {
            let at = (d.line as usize).checked_sub(1);
            let line = at.and_then(|i| map.get(i)).copied().unwrap_or(d.line);
            let pos = at
                .and_then(|i| columns.get(i))
                .and_then(Option::as_ref)
                .and_then(|cols| {
                    d.col.checked_sub(1).and_then(|col| cols.get(col as usize))
                })
                .copied()
                .unwrap_or((line, d.col));
            Diag {
                line: pos.0,
                col: pos.1,
                ..d
            }
        })
        .collect()
}
pub(super) struct SourceTables {
    pub(super) lines: Vec<u32>,
    pub(super) each_copies: Vec<Option<usize>>,
}

impl SourceTables {
    pub(super) fn at_line(&self, expanded_line: u32) -> SourceOrigin {
        let index = expanded_line.saturating_sub(1) as usize;
        SourceOrigin::leaf(
            self.lines.get(index).copied().unwrap_or(expanded_line),
            self.each_copies.get(index).copied().flatten(),
        )
    }
}

#[cfg(test)]
mod source_trace_tests {
    use crate::compile::*;

    fn traced(source: &str) -> (Figure, Vec<SourceOrigin>) {
        let font = Font::builtin();
        let expanded = crate::vars::substitute_lets_mapped_columns(
            source,
            &vars::Vars::new(),
            font,
        )
        .expect("source expansion should succeed");
        let stmts =
            crate::parse::parse_subset(&expanded.0).expect("source should parse");
        compile_stmts(expanded, stmts, font, &vars::Vars::new(), true)
            .expect("source should compile")
    }

    #[test]
    fn each_copy_and_shadow_items_keep_their_source_origin() {
        let (figure, sources) =
            traced("each $x in (10, 20) {\n  circle ($x, 0) r=2 shadow;\n}");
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
    fn scalar_substitution_keeps_the_original_statement_line() {
        let (figure, sources) =
            traced("let radius = 10;\ncircle (0, 0) r=$radius shadow;");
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
            "rect (0,0) (20,20) name=window fill=paper;\n\
             group clip=window { circle (10,10) r=2; }",
        );
        assert_eq!(figure.items.len(), 2);
        assert_eq!(sources.len(), figure.items.len());
        assert_eq!(sources[0].line, 1);
        assert_eq!(sources[1].line, 2);
    }
}
