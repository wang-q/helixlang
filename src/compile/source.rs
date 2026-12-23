//! Preserve source origins across drawing blocks and loop iterations.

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

pub(super) struct SourceTables(pub Vec<crate::parse::SourceLine>);

impl SourceTables {
    fn get(&self, line: u32) -> Option<&crate::parse::SourceLine> {
        self.0.get(line.checked_sub(1)? as usize)
    }

    pub(super) fn remap(&self, mut diags: Vec<Diag>) -> Vec<Diag> {
        for diag in &mut diags {
            if let Some(origin) = self.get(diag.line) {
                diag.line = origin.line;
                diag.col += origin.col - 1;
                if let Some(n) = origin.copy {
                    diag.msg.push_str(&format!(" in `each` item {n}"));
                }
            }
        }
        diags
    }

    pub(super) fn at_line(&self, line: u32) -> SourceOrigin {
        match self.get(line) {
            Some(origin) => SourceOrigin::leaf(origin.line, origin.copy),
            None => SourceOrigin::leaf(line, None),
        }
    }
}

#[cfg(test)]
mod source_trace_tests {
    use crate::compile::*;

    fn traced(source: &str) -> (Figure, Vec<SourceOrigin>) {
        let font = Font::builtin();
        let parsed =
            crate::parse::prepare(source, &vars::Vars::new(), font, BTreeMap::new())
                .expect("source should parse");
        compile_stmts(source, parsed, font, &vars::Vars::new(), true)
            .expect("source should compile")
    }

    #[test]
    fn each_copy_and_shadow_items_keep_their_source_origin() {
        let (figure, sources) =
            traced("each [10, 20] as @x {\n  circle (@x, 0) r=2 shadow;\n}");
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
            traced("10 as @radius;\ncircle (0, 0) r=@radius shadow;");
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
