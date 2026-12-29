//! Read-only queries for the manual and its runnable examples.

use super::{eval, graphic, tokens};
use crate::expr::embed;
use std::collections::BTreeSet;
use std::ops::RangeInclusive;

pub fn constructors() -> &'static [&'static str] {
    &crate::ast::CONSTRUCTORS
}

pub fn named_arguments(name: &str) -> Option<&'static [&'static str]> {
    graphic::named_arguments(name)
}

pub fn arity(name: &str) -> Option<RangeInclusive<usize>> {
    eval::arity(name)
}

pub fn words<'a>(source: &embed::Source<'a>) -> Vec<&'a str> {
    tokens::lex(source)
        .unwrap()
        .into_iter()
        .map(|token| token.word)
        .collect()
}

pub fn host_functions() -> BTreeSet<&'static str> {
    // The registry answers one name at a time. Probe every dispatcher's literals.
    [
        include_str!("eval.rs"),
        include_str!("coordinates.rs"),
        include_str!("graphic/mod.rs"),
    ]
    .into_iter()
    .flat_map(|src| src.split('"'))
    .filter(|name| eval::arity(name).is_some())
    .collect()
}
