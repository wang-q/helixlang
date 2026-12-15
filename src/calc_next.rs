//! Experimental Chumsky grammar for arithmetic expressions.
//!
//! This module checks syntax and builds an expression AST. Evaluation and
//! variable lookup remain in `calc` and `vars` while parser behavior is compared.

use chumsky::prelude::*;

type ParseError<'src> = extra::Err<Rich<'src, char>>;

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Number(String),
    Variable(String),
    Unary {
        op: char,
        value: Box<Self>,
    },
    Binary {
        op: String,
        left: Box<Self>,
        right: Box<Self>,
    },
    Call {
        name: String,
        args: Vec<Self>,
    },
    Width {
        variable: String,
        size: Box<Self>,
    },
}

/// A parser error with a zero-based character position and an English message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub at: usize,
    pub message: String,
}

/// Parse one expression and require the input to end after it.
pub fn parse(source: &str) -> Result<Expr, Vec<Diagnostic>> {
    grammar().parse(source).into_result().map_err(|errors| {
        errors
            .into_iter()
            .map(|error| {
                let prefix = source.get(..error.span().start).unwrap_or(source);
                let at = prefix.chars().count();
                let expected = error
                    .expected()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>();
                let expected = if expected.is_empty() {
                    "a complete expression".to_owned()
                } else {
                    expected.join(", ")
                };
                let found = error
                    .found()
                    .map_or_else(|| "end of input".to_owned(), |ch| format!("`{ch}`"));
                Diagnostic {
                    at,
                    message: format!("Expected {expected}, but found {found}."),
                }
            })
            .collect()
    })
}

fn grammar<'src>() -> impl Parser<'src, &'src str, Expr, ParseError<'src>> {
    let space = one_of(" \t\r\n").repeated().ignored();
    let name = any()
        .filter(|ch: &char| ch.is_alphabetic() || *ch == '_')
        .then(
            any()
                .filter(|ch: &char| ch.is_alphanumeric() || *ch == '_')
                .repeated(),
        )
        .to_slice()
        .map(str::to_owned);
    let variable_name = name.then(just(':').ignore_then(name).or_not()).map(
        |(base, field)| match field {
            Some(field) => format!("{base}:{field}"),
            None => base,
        },
    );

    space
        .ignore_then(recursive(|expr| {
            let expr = space.ignore_then(expr);
            let digits = one_of('0'..='9').repeated();
            let number = choice((
                one_of('0'..='9')
                    .repeated()
                    .at_least(1)
                    .then(just('.').then(digits).or_not())
                    .to_slice(),
                just('.')
                    .then(one_of('0'..='9').repeated().at_least(1))
                    .to_slice(),
            ))
            .map(|text: &str| Expr::Number(text.to_owned()));

            let variable = just('$')
                .ignore_then(variable_name)
                .map(Expr::Variable)
                .padded_by(space);
            let group = expr
                .clone()
                .delimited_by(just('(').padded_by(space), just(')').padded_by(space))
                .or(just("$(")
                    .ignore_then(expr.clone())
                    .then_ignore(just(')').padded_by(space)));

            let width = just("width")
                .ignore_then(just('(').padded_by(space))
                .ignore_then(just('$').padded_by(space).ignore_then(variable_name))
                .then_ignore(just(',').padded_by(space))
                .then(expr.clone())
                .then_ignore(just(')').padded_by(space))
                .map(|(variable, size)| Expr::Width {
                    variable,
                    size: Box::new(size),
                });

            let call = name
                .then(
                    expr.clone()
                        .separated_by(just(',').padded_by(space))
                        .at_least(1)
                        .collect::<Vec<_>>()
                        .delimited_by(
                            just('(').padded_by(space),
                            just(')').padded_by(space),
                        ),
                )
                .filter(|(name, _)| name != "width")
                .map(|(name, args)| Expr::Call { name, args });

            let atom = choice((number, width, variable, call, group)).boxed();
            let unary = choice((
                just('-').padded_by(space).to('-'),
                just('+').padded_by(space).to('+'),
            ))
            .repeated()
            .foldr(atom, |op, value| Expr::Unary {
                op,
                value: Box::new(value),
            })
            .boxed();

            let product = unary
                .clone()
                .foldl(
                    choice((
                        just('*').padded_by(space).to("*"),
                        just('/').padded_by(space).to("/"),
                    ))
                    .then(unary)
                    .repeated(),
                    |left, (op, right)| Expr::Binary {
                        op: op.to_owned(),
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                )
                .boxed();
            let sum = product
                .clone()
                .foldl(
                    choice((
                        just('+').padded_by(space).to("+"),
                        just('-').padded_by(space).to("-"),
                    ))
                    .then(product)
                    .repeated(),
                    |left, (op, right)| Expr::Binary {
                        op: op.to_owned(),
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                )
                .boxed();
            let compare_op = choice((
                just("<=").to("<="),
                just(">=").to(">="),
                just("==").to("=="),
                just("!=").to("!="),
                just('<').to("<"),
                just('>').to(">"),
            ));
            let compare = sum
                .clone()
                .then(compare_op.padded_by(space).then(sum).or_not())
                .map(|(left, rest)| match rest {
                    Some((op, right)) => Expr::Binary {
                        op: op.to_owned(),
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                    None => left,
                })
                .boxed();
            let and = compare
                .clone()
                .foldl(
                    just("&&").padded_by(space).ignore_then(compare).repeated(),
                    |left, right| Expr::Binary {
                        op: "&&".to_owned(),
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                )
                .boxed();
            and.clone()
                .foldl(
                    just("||").padded_by(space).ignore_then(and).repeated(),
                    |left, right| Expr::Binary {
                        op: "||".to_owned(),
                        left: Box::new(left),
                        right: Box::new(right),
                    },
                )
                .boxed()
        }))
        .then_ignore(space)
        .then_ignore(end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_current_expression_forms() {
        for source in [
            "2 + 3 * 4",
            "(1600 - 62 - 74 - 92) / 2",
            "1 < 2 && 2 < 3 || 0",
            "atan2(1, 1) + clamp(4, 0, 10)",
            "width( $copy:label, 12 )",
            "1.",
            ".5",
            "2 - -3",
            "$( $bar_w * ( $items:value + 1 ) )",
            "\n  $宽度 + 1  ",
        ] {
            assert!(parse(source).is_ok(), "{source}");
        }
    }

    #[test]
    fn rejects_incomplete_or_unsupported_syntax() {
        for source in [
            "2 +",
            "(2 + 3",
            "2 3",
            "1 < 2 < 3",
            "1e3",
            "2 # 3",
            "width(13, 12)",
            "width($copy, 12, 2)",
            "sin()",
        ] {
            assert!(parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn reports_a_source_position_and_english_expectation() {
        let errors = parse("1 +").unwrap_err();
        assert_eq!(errors[0].at, 3);
        assert!(errors[0].message.contains("Expected"));
        assert!(errors[0].message.contains("end of input"));

        let unicode_errors = parse("$宽 +").unwrap_err();
        assert_eq!(unicode_errors[0].at, 4);
    }
}
