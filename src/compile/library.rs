//! Definitions registered by a caller before compiling a program.
use super::{Execution, PNG, SourceMappedFigure};
use crate::{Diag, Figure, Font, Vars, ast::Coord};

/// Reusable shapes, path marks and named coordinate expressions.
/// Instances use `usepic` and coordinates use the ordinary name table.
pub struct Library {
    inner: helixlang_engine::Library,
}

impl Default for Library {
    fn default() -> Self {
        Self {
            inner: helixlang_engine::Library::new(PNG),
        }
    }
}

impl Library {
    /// Register a picture body for `draw usepic("name");`. Its name can
    /// contain hyphen-separated identifiers. Each expression statement in
    /// the body must end with a semicolon.
    pub fn register_pic(&mut self, name: &str, body: &str) -> Result<(), Vec<Diag>> {
        self.inner.register_pic(name, body)
    }

    /// Evaluate a reusable drawing with its own inputs and font at registration.
    /// Repeated instances share the parsed body. Give the outer group a
    /// unique name at each call if it needs to be referenced.
    pub fn register_pic_with(
        &mut self,
        name: &str,
        body: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<(), Vec<Diag>> {
        self.inner.register_pic_with(name, body, vars, font)
    }
    /// Resolve an expression against each drawing's names, including forward references.
    pub fn register_coordinate(
        &mut self,
        name: &str,
        at: Coord,
    ) -> Result<(), Vec<Diag>> {
        self.inner.register_coordinate(name, at)
    }
    /// Compile with these definitions in scope for this drawing only.
    pub fn compile(
        &self,
        src: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<Figure, Vec<Diag>> {
        self.inner.compile(src, vars, font)
    }

    /// Run a program with these definitions and keep its optional result.
    pub fn execute(
        &self,
        src: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<Execution, Vec<Diag>> {
        self.inner.execute(src, vars, font)
    }

    /// Compile with the library and trace every item to its drawing statement.
    /// For registered pictures, [`super::SourceOrigin::usepic`] records the
    /// call site separately from the definition line and loop iteration.
    ///
    /// ```
    /// use helixlang::{Font, Library, Vars};
    ///
    /// let mut library = Library::default();
    /// library.register_pic("dot", "3 as @r;\ndraw circle([0,0],@r);").unwrap();
    /// let mapped = library.compile_with_source_map(
    ///     "draw usepic('dot', at=[12,8]);", &Vars::new(), Font::builtin()
    /// ).unwrap();
    /// let origin = &mapped.origins()[0];
    /// assert_eq!(origin.line, 2);
    /// assert_eq!(origin.usepic.unwrap().line, 1);
    /// ```
    pub fn compile_with_source_map(
        &self,
        src: &str,
        vars: &Vars,
        font: &Font,
    ) -> Result<SourceMappedFigure, Vec<Diag>> {
        self.inner.compile_with_source_map(src, vars, font)
    }
}
