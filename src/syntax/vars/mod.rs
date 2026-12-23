//! Typed host inputs and number formats. HXS bindings belong to [crate::parse].

mod format;
#[cfg(test)]
mod tests;
mod value;

pub use format::{FORMATS, interpolate, placed, printed, spell};
pub(crate) use value::field;
pub use value::{Record, Var, Vars, font_vars, font_vars_of, record};
