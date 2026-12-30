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
    eval::FUNCTIONS
        .iter()
        .chain(super::coordinates::FUNCTIONS)
        .chain(graphic::FUNCTIONS)
        .copied()
        .filter(|name| eval::arity(name).is_some())
        .collect()
}
