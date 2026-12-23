//! Host access to the final lexical scope of a terminated HelixExpr statement.
//! The sync script attaches this module next to the upstream parser's scope.
use super::{Binding, read_program};
use crate::expr::{
    DetailedError, Error, Expression, Host, Program, Value, diagnostic::EvalState, eval,
};
use std::{collections::BTreeMap, ops::RangeInclusive};

pub(crate) struct Exports<'s>(BTreeMap<&'s str, Binding>);

impl<'s> Exports<'s> {
    pub(crate) fn parse(
        source: &'s str,
        lookup: impl Fn(&str) -> Option<RangeInclusive<usize>>,
    ) -> Result<(Expression<'s>, Self), Error> {
        let (code, scope) = read_program(source, Some(&lookup), None)?;
        debug_assert!(code.result.is_none());
        let mut visible = BTreeMap::new();
        for (name, binding) in scope.stack {
            visible.insert(name, binding);
        }
        Ok((Expression::new(source, code), Self(visible)))
    }

    pub(crate) fn eval(
        &self,
        program: &Program<'s>,
        inputs: &[Value],
        host: &mut Host<'_>,
    ) -> Result<BTreeMap<String, Value>, DetailedError> {
        EvalState::detailed(&program.code, |state| {
            let mut slots = program.eval_statements(inputs, host, state)?;
            let mut values = BTreeMap::new();
            for (&name, binding) in &self.0 {
                let value = match *binding {
                    Binding::Slot(i) => slots[i].clone(),
                    // The parser can inline a named lambda. Materialize the
                    // escaping closure with the same captures and work budget.
                    Binding::Lambda(id) => {
                        eval::run(&program.code, id, &mut slots, state, host, 0)?
                    }
                    Binding::Parameter(_) => unreachable!("a lambda parameter escaped"),
                };
                values.insert(name.to_owned(), value);
            }
            Ok(values)
        })
    }
}
