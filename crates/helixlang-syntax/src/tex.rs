//! TeX inputs shared by drawing statements, cells and annotations.
pub use helixtex::{Mode, ParseNode, parse_node, symbols};

#[cfg(helixtex_next)]
pub use helixtex::{fragment, parse};
#[cfg(not(helixtex_next))]
mod compat;
#[cfg(not(helixtex_next))]
pub use compat::{fragment, parse};

use crate::ast::Formula;
use fragment::{MathStyle, Part};

impl Formula {
    /// Parse the evaluated string, keeping the byte offset for the HXS call site.
    pub fn tex(input: &str, mode: Mode) -> Result<Self, (usize, String)> {
        fragment::parse(input, mode)
            .map(|tree| Self(tree.into()))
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

    /// A shorthand takes the command argument verbatim, including its byte offsets.
    pub fn command(name: &str, input: &str) -> Result<Self, (usize, String)> {
        fragment::parse_argument(name, input)
            .map(|tree| Self(tree.into()))
            .map_err(|error| {
                let at = error.loc.as_ref().map_or(0, |loc| loc.start);
                (
                    at,
                    format!("LaTeX fragment at byte {at}: {}", error.message),
                )
            })
    }

    /// A lone package command uses the caller's math style, even in text mode.
    pub fn text_mode(&self) -> bool {
        self.0.mode() == Mode::Text
            && !matches!(
                self.0.parts(),
                [Part::Math {
                    style: MathStyle::Inherit,
                    ..
                }]
            )
    }
}
