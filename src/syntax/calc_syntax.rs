//! Chumsky grammar for arithmetic expressions.
//!
//! This module checks syntax and builds an expression AST. Evaluation and
//! variable lookup stay in `calc` and `vars`.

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

// Keep byte offsets internal so the public AST stays independent of the source.
pub(crate) enum Located<'a> {
    Number(usize, &'a str),
    Variable(usize, &'a str),
    Unary(char, Box<Self>),
    Chain(usize, Box<Self>, Vec<((usize, &'static str), Self)>),
    Call(usize, &'a str, Vec<Self>),
    Width(usize, usize, &'a str, Box<Self>),
}

impl Located<'_> {
    fn into_expr(self) -> Expr {
        match self {
            Self::Number(_, n) => Expr::Number(n.to_owned()),
            Self::Variable(_, v) => Expr::Variable(v.to_owned()),
            Self::Unary(op, v) => Expr::Unary {
                op,
                value: Box::new(v.into_expr()),
            },
            Self::Chain(_, first, rest) => {
                rest.into_iter()
                    .fold(first.into_expr(), |left, ((_, op), r)| Expr::Binary {
                        op: op.to_owned(),
                        left: Box::new(left),
                        right: Box::new(r.into_expr()),
                    })
            }
            Self::Call(_, name, args) => Expr::Call {
                name: name.to_owned(),
                args: args.into_iter().map(Self::into_expr).collect(),
            },
            Self::Width(_, _, variable, size) => Expr::Width {
                variable: variable.to_owned(),
                size: Box::new(size.into_expr()),
            },
        }
    }
}

/// A parser error with a zero-based character position and an English message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub at: usize,
    pub message: String,
}

/// Parse one expression and require the input to end after it.
pub fn parse(source: &str) -> Result<Expr, Vec<Diagnostic>> {
    located(source).map(Located::into_expr)
}

pub(crate) fn located(source: &str) -> Result<Located<'_>, Vec<Diagnostic>> {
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

type Level<'a> = Boxed<'a, 'a, &'a str, Located<'a>, ParseError<'a>>;

// A chain is left-associative. Keep the whole level together so that the
// evaluator checks the drawing range after the last product or sum.
fn level<'a>(
    operand: Level<'a>,
    operator: impl Parser<'a, &'a str, &'static str, ParseError<'a>> + 'a,
    limit: usize,
) -> Level<'a> {
    let space = one_of(" \t\r\n").repeated().ignored();
    operand
        .clone()
        .then(
            operator
                .map_with(|op, e| (e.span().start, op))
                .padded_by(space)
                .then(operand)
                .repeated()
                .at_most(limit)
                .collect::<Vec<_>>(),
        )
        .map_with(|(first, rest), e| {
            if rest.is_empty() {
                first
            } else {
                Located::Chain(e.span().start, Box::new(first), rest)
            }
        })
        .boxed()
}

fn start(span: SimpleSpan) -> usize {
    span.start
}

fn grammar<'src>() -> impl Parser<'src, &'src str, Located<'src>, ParseError<'src>> {
    let space = one_of(" \t\r\n").repeated().ignored();
    let name = any()
        .filter(|ch: &char| ch.is_alphabetic() || *ch == '_')
        .then(
            any()
                .filter(|ch: &char| ch.is_alphanumeric() || *ch == '_')
                .repeated(),
        )
        .to_slice();
    let variable_name = name.then(just(':').ignore_then(name).or_not()).to_slice();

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
            .map_with(|text, e| Located::Number(start(e.span()), text));

            let variable = just('$')
                .ignore_then(variable_name)
                .map_with(|name, e| Located::Variable(start(e.span()), name))
                .padded_by(space);
            let group = expr
                .clone()
                .delimited_by(just('(').padded_by(space), just(')').padded_by(space))
                .or(just("$(")
                    .ignore_then(expr.clone())
                    .then_ignore(just(')').padded_by(space)));

            let width =
                just("width")
                    .ignore_then(just('(').padded_by(space))
                    .ignore_then(just('$').padded_by(space).ignore_then(
                        variable_name.map_with(|v, e| (start(e.span()), v)),
                    ))
                    .then_ignore(just(',').padded_by(space))
                    .then(expr.clone())
                    .then_ignore(just(')').padded_by(space))
                    .map_with(|((pos, variable), size), e| {
                        Located::Width(start(e.span()), pos, variable, Box::new(size))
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
                .filter(|(name, _)| *name != "width")
                .map_with(|(name, args), e| Located::Call(start(e.span()), name, args));

            let atom = choice((number, width, variable, call, group)).boxed();
            let unary = choice((
                just('-').padded_by(space).to('-'),
                just('+').padded_by(space).to('+'),
            ))
            .repeated()
            .foldr(atom, |op, value| Located::Unary(op, Box::new(value)))
            .boxed();

            let product = level(
                unary,
                choice((just('*').to("*"), just('/').to("/"))),
                usize::MAX,
            );
            let sum = level(
                product,
                choice((just('+').to("+"), just('-').to("-"))),
                usize::MAX,
            );
            let compare = level(
                sum,
                choice((
                    just("<=").to("<="),
                    just(">=").to(">="),
                    just("==").to("=="),
                    just("!=").to("!="),
                    just('<').to("<"),
                    just('>').to(">"),
                )),
                1,
            );
            let and = level(compare, just("&&").to("&&"), usize::MAX);
            level(and, just("||").to("||"), usize::MAX)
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
            "$rows:1",
            "$1",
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
