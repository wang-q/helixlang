//! TeX inputs shared by drawing statements, cells and annotations.
pub use helixtex::{Mode, ParseNode, parse, parse_node, symbols};

#[cfg(helixtex_next)]
pub use helixtex::fragment;
#[cfg(not(helixtex_next))]
mod compat;
#[cfg(not(helixtex_next))]
pub use compat::fragment;

use crate::ast::Formula;

impl Formula {
    /// Parse the evaluated string, keeping the byte offset for the HXS call site.
    pub fn tex(input: &str, mode: Mode) -> Result<Self, (usize, String)> {
        fragment::parse(input, mode)
            .map(|tree| Self::Tex(tree.into()))
            .map_err(|error| {
                let at = error.loc.as_ref().map_or(0, |loc| loc.start);
                let msg = match mode {
                    Mode::Text => {
                        format!("LaTeX fragment at byte {at}: {}", error.message)
                    }
                    Mode::Math => format!("Formula typesetting failed: {error}"),
                };
                (at, msg)
            })
    }

    /// Only text-mode fragments accept a text font and a wrapping column.
    pub fn text_mode(&self) -> bool {
        matches!(self, Self::Tex(tree) if tree.mode() == Mode::Text)
    }
}
