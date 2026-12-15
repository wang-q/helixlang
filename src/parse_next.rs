//! A Chumsky parser slice that constructs the existing statement AST.
//!
//! This parser accepts a growing statement slice and constructs the existing
//! AST so its grammar can be compared with the recursive-descent parser.

use chumsky::prelude::*;

use crate::parse::{Coord, Diag, Key, Leg, Op, RowPiece, Step, Stmt, Value, Walk};

type ParseError<'src> = extra::Err<Rich<'src, char>>;

const DEFAULT_SPACING: Walk = Walk::Axes(crate::parse::ASIDE, crate::parse::ASIDE);

enum LinePart {
    Coord(Coord),
    Leg(Leg),
    Key(Key),
}

struct EdgeArm {
    to: Coord,
    keys: Vec<Key>,
    line: u32,
}

enum TextBody {
    String(String),
    Number { value: f64, byte: usize },
}

enum TextPart {
    Body(TextBody),
    Key(Key),
}

/// Parse the currently supported statement slice and return existing `Stmt`s.
pub fn parse_subset(source: &str) -> Result<Vec<Stmt>, Vec<Diag>> {
    let (output, errors) = grammar(source).parse(source).into_output_errors();
    if errors.is_empty() {
        return output.ok_or_else(|| {
            let prefix = source;
            vec![Diag {
                line: prefix.chars().filter(|ch| *ch == '\n').count() as u32 + 1,
                col: prefix
                    .rsplit('\n')
                    .next()
                    .map_or(1, |tail| tail.chars().count() as u32 + 1),
                msg: "The parser produced no syntax tree.".to_owned(),
            }]
        });
    }
    Err(errors
        .into_iter()
        .map(|error| {
                    let byte = error.span().start;
                    let prefix = source.get(..byte).unwrap_or(source);
                    let line = prefix.chars().filter(|ch| *ch == '\n').count() as u32 + 1;
                    let col = prefix
                        .rsplit('\n')
                        .next()
                        .map_or(1, |tail| tail.chars().count() as u32 + 1);
                    let found = error
                        .found()
                        .map_or_else(|| "end of input".to_owned(), |ch| format!("`{ch}`"));
                    let message = match error.reason() {
                        chumsky::error::RichReason::Custom(message) => message.clone(),
                        _ if error.found().is_none() => {
                            "Unexpected end of input; check for an incomplete statement or an unclosed block."
                                .to_owned()
                        }
                        _ => unknown_statement_at(source, byte).unwrap_or_else(|| {
                            let total = error.expected().len();
                            let mut expected = Vec::new();
                            for pattern in error.expected().take(5) {
                                let item = match pattern {
                                    chumsky::error::RichPattern::Token(token) => {
                                        format!("`{}`", **token)
                                    }
                                    chumsky::error::RichPattern::Label(label) => label.to_string(),
                                    chumsky::error::RichPattern::Identifier(name) => {
                                        format!("`{name}`")
                                    }
                                    chumsky::error::RichPattern::Any => "any character".to_owned(),
                                    chumsky::error::RichPattern::SomethingElse => {
                                        "something else".to_owned()
                                    }
                                    chumsky::error::RichPattern::EndOfInput => {
                                        "end of input".to_owned()
                                    }
                                    _ => "valid syntax".to_owned(),
                                };
                                if !expected.contains(&item) {
                                    expected.push(item);
                                }
                            }
                            let choices = match expected.as_slice() {
                                [] => "valid syntax".to_owned(),
                                [one] => one.clone(),
                                _ => expected.join(", "),
                            };
                            let more = if total > expected.len() {
                                ", or another valid token"
                            } else {
                                ""
                            };
                            format!("Invalid syntax here: expected {choices}{more}, but found {found}.")
                        }),
                    };
                    Diag {
                        line,
                        col,
                        msg: message,
                    }
        })
        .collect())
}

fn unknown_statement_at(source: &str, byte: usize) -> Option<String> {
    let before = source.get(..byte)?.trim_end();
    if before
        .chars()
        .next_back()
        .is_some_and(|ch| !matches!(ch, ';' | '{' | '}'))
    {
        return None;
    }
    let word: String = source
        .get(byte..)?
        .chars()
        .take_while(|ch| ch.is_alphanumeric() || *ch == '_' || *ch == '-')
        .collect();
    if word.is_empty()
        || [
            "line", "rect", "circle", "ellipse", "spline", "curve", "bend", "parabola",
            "brace", "arc", "wedge", "bbox", "clip", "trim", "meet", "tree", "row",
            "spacing", "style", "layer", "point", "grid", "text", "math", "group",
            "paths", "edges",
        ]
        .contains(&word.as_str())
    {
        return None;
    }
    Some(format!(
        "Unknown statement `{word}`; expected a supported statement name such as `line`, `rect`, `point`, `text`, or `group`."
    ))
}

fn keep_first_keys(keys: &mut Vec<Key>, names: &[&str]) {
    // The legacy parser consumes these keys before the compiler sees the AST.
    let mut seen: Vec<String> = Vec::new();
    keys.retain(|key| {
        if !names.contains(&key.name.as_str()) {
            return true;
        }
        if seen.contains(&key.name) {
            return false;
        }
        seen.push(key.name.clone());
        true
    });
}

fn grammar<'src>(
    source: &'src str,
) -> impl Parser<'src, &'src str, Vec<Stmt>, ParseError<'src>> {
    let space = choice((
        one_of(" \t\r\n").ignored(),
        just("//").ignore_then(none_of('\n').repeated()).ignored(),
    ))
    .repeated()
    .ignored();
    let statement_word = |word: &'static str| {
        just(word)
            .then_ignore(
                any()
                    .filter(|ch: &char| ch.is_alphanumeric() || *ch == '_')
                    .not(),
            )
            .ignored()
            .padded_by(space)
            .boxed()
    };
    let ident_base = any()
        .filter(|ch: &char| ch.is_alphabetic() || *ch == '_')
        .then(
            any()
                .filter(|ch: &char| ch.is_alphanumeric() || *ch == '_')
                .repeated(),
        )
        .to_slice()
        .then(
            just('-')
                .then_ignore(
                    any()
                        .filter(|ch: &char| ch.is_alphabetic() || *ch == '_')
                        .rewind(),
                )
                .ignore_then(
                    any()
                        .filter(|ch: &char| ch.is_alphabetic() || *ch == '_')
                        .then(
                            any()
                                .filter(|ch: &char| ch.is_alphanumeric() || *ch == '_')
                                .repeated(),
                        )
                        .to_slice(),
                )
                .repeated()
                .collect::<Vec<_>>(),
        )
        .map(|(head, tails): (&str, Vec<&str>)| {
            tails
                .into_iter()
                .fold(head.to_owned(), |name, tail| format!("{name}-{tail}"))
        });
    let opacity = just('@').ignore_then(
        one_of('0'..='9')
            .repeated()
            .at_least(1)
            .then(
                just('.')
                    .then(one_of('0'..='9').repeated().at_least(1))
                    .or_not(),
            )
            .to_slice(),
    );
    let ident = ident_base.then(opacity.or_not()).map(
        |(word, opacity): (String, Option<&str>)| {
            format!(
                "{word}{}{}",
                if opacity.is_some() { "@" } else { "" },
                opacity.unwrap_or_default()
            )
        },
    );
    let statement_guard = |word: &'static str| {
        ident
            .clone()
            .filter(move |actual| actual == word)
            .rewind()
            .ignored()
            .padded_by(space)
    };
    let dotted_ident = ident
        .clone()
        .then(
            just('.')
                .ignore_then(
                    any()
                        .filter(|ch: &char| ch.is_alphanumeric() || *ch == '_')
                        .repeated()
                        .at_least(1)
                        .to_slice(),
                )
                .or_not(),
        )
        .map(|(name, suffix): (String, Option<&str>)| match suffix {
            Some(suffix) => format!("{name}.{suffix}"),
            None => name,
        });
    let number_raw = {
        let digits = one_of('0'..='9').repeated();
        let magnitude = one_of('0'..='9')
            .repeated()
            .at_least(1)
            .then(just('.').then(digits).or_not())
            .to_slice();
        just('-').or_not().then(magnitude).to_slice().try_map_with(
            |text: &str, extra| {
                let value = text.parse::<f64>().map_err(|_| {
                    Rich::custom(extra.span(), "Number is outside the supported range.")
                })?;
                if !value.is_finite() || !(value as f32).is_finite() {
                    return Err(Rich::custom(
                        extra.span(),
                        "Number is outside the drawable range.",
                    ));
                }
                Ok(value)
            },
        )
    };
    let number = number_raw.clone().padded_by(space);
    let coord = recursive(|coord| {
        let pair = number
            .clone()
            .then_ignore(just(',').padded_by(space))
            .then(number.clone())
            .map(|(x, y)| Coord::Abs(x as f32, y as f32));
        let polar = number
            .clone()
            .then_ignore(just(':').padded_by(space))
            .then(number.clone())
            .try_map_with(|(angle, radius), extra| {
                if radius < 0.0 {
                    return Err(Rich::custom(extra.span(), "Polar radius cannot be negative."));
                }
                Ok(Coord::Polar {
                    angle: angle as f32,
                    radius: radius as f32,
                })
            });
        let on_path = ident
            .clone()
            .then_ignore(just(',').padded_by(space))
            .then(number.clone())
            .map(|(name, t)| Coord::OnPath { name, t: t as f32 });
        let anchor_component = ident.clone().or(
            one_of('0'..='9')
                .repeated()
                .at_least(1)
                .to_slice()
                .map(str::to_owned),
        );
        let direction = ident.clone().filter(|name| {
            matches!(name.as_str(), "above" | "below" | "left" | "right")
        });
        let aside_name = ident
            .clone()
            .then(just('.').ignore_then(anchor_component.clone()).or_not())
            .map(|(base, anchor)| match anchor {
                Some(anchor) => format!("{base}.{anchor}"),
                None => base,
            });
        let aside = aside_name
            .padded_by(space)
            .then(direction.clone().padded_by(space))
            .then(direction.clone().padded_by(space).or_not())
            .then(
                number
                    .clone()
                    .then(
                        just(',')
                            .padded_by(space)
                            .ignore_then(number.clone())
                            .or_not(),
                    )
                    .or_not(),
            )
            .try_map_with(|(((name, first_word), second_word), written), extra| {
                let first =
                    direction_of_name_str(&first_word).expect("filtered direction");
                let second = second_word.as_deref().and_then(direction_of_name_str);
                let dir = match (first, second) {
                    (dir, None) => dir,
                    ((x1, y1), Some((x2, y2))) if (x1 == 0) != (x2 == 0) => {
                        (x1 + x2, y1 + y2)
                    }
                    _ => {
                        return Err(Rich::custom(
                            extra.span(),
                            "A corner needs one horizontal direction and one vertical direction.",
                        ));
                    }
                };
                let dist = match written {
                    Some((distance, None)) => Walk::Along(distance as f32),
                    Some((distance, Some(other))) if dir.0 != 0 && dir.1 != 0 => {
                        Walk::Axes(distance as f32, other as f32)
                    }
                    Some(_) => {
                        return Err(Rich::custom(
                            extra.span(),
                            "A single direction uses one axis and cannot take a pair of distances.",
                        ));
                    }
                    None => Walk::Along(-1.0),
                };
                let default_distance =
                    matches!(dist, Walk::Along(distance) if distance == -1.0);
                let (base, anchor) = match name.split_once('.') {
                    Some((base, anchor)) => (base.to_owned(), Some(anchor.to_owned())),
                    None => (name, None),
                };
                let (x, y) = dist.pair();
                if !default_distance && (x < 0.0 || y < 0.0) {
                    return Err(Rich::custom(extra.span(), "Relative placement distance cannot be negative."));
                }
                Ok(Coord::Aside {
                    base,
                    anchor,
                    dir,
                    dist,
                })
            })
            .boxed();
        let anchor = ident
            .clone()
            .then_ignore(just('.'))
            .then(anchor_component)
            .map(|(name, anchor)| Coord::Anchor { name, anchor });
        let turn_step = number
            .clone()
            .then(
                just(':')
                    .padded_by(space)
                    .ignore_then(number.clone())
                    .map(|radius| (true, radius))
                    .or(just(',')
                        .padded_by(space)
                        .ignore_then(number.clone())
                        .map(|y| (false, y))),
            )
            .map(|(x, (polar, y))| {
                if polar {
                    Coord::Polar {
                        angle: x as f32,
                        radius: y as f32,
                    }
                } else {
                    Coord::Abs(x as f32, y as f32)
                }
            });
        let turn = just("turn")
            .padded_by(space)
            .ignore_then(turn_step)
            .map(|step| Coord::Turn {
                step: Box::new(step),
            });
        let atom = choice((
            turn,
            pair.clone(),
            polar,
            on_path,
            aside,
            anchor,
            ident.clone().map(Coord::Named),
        ));
        let nested = coord
            .clone()
            .delimited_by(just('(').padded_by(space), just(')').padded_by(space));
        let coord_options = choice((
            just("shift")
                .padded_by(space)
                .ignore_then(just('=').padded_by(space))
                .ignore_then(nested.clone()),
            just("xshift")
                .padded_by(space)
                .ignore_then(just('=').padded_by(space))
                .ignore_then(number.clone())
                .map(|x| Coord::Abs(x as f32, 0.0)),
            just("yshift")
                .padded_by(space)
                .ignore_then(just('=').padded_by(space))
                .ignore_then(number.clone())
                .map(|y| Coord::Abs(0.0, y as f32)),
        ))
        .separated_by(just(',').padded_by(space))
        .at_least(1)
        .collect::<Vec<_>>()
        .delimited_by(just('[').padded_by(space), just(']').padded_by(space))
        .try_map_with(|mut moves, extra| {
            if moves.len() != 1 {
                return Err(Rich::custom(extra.span(), "A coordinate can have only one shift option."));
            }
            Ok(moves.remove(0))
        })
        .boxed();
        let shifted_atom =
            coord_options
                .or_not()
                .then(atom.clone())
                .map(|(by, at)| match by {
                    Some(by) => Coord::Shift {
                        by: Box::new(by),
                        at: Box::new(at),
                    },
                    None => at,
                });
        let offset =
            just('+')
                .padded_by(space)
                .ignore_then(pair.clone().delimited_by(
                    just('(').padded_by(space),
                    just(')').padded_by(space),
                ))
                .map(|coord| match coord {
                    Coord::Abs(dx, dy) => Op::Offset(dx, dy),
                    _ => unreachable!("pair grammar produces absolute coordinates"),
                });
        let across = just("-|")
            .padded_by(space)
            .ignore_then(choice((atom.clone(), nested.clone())))
            .map(Op::Across);
        let down = just("|-")
            .padded_by(space)
            .ignore_then(choice((atom.clone(), nested.clone())))
            .map(Op::Down);
        let foot = just('!')
            .padded_by(space)
            .ignore_then(nested.clone())
            .then_ignore(just('!').padded_by(space))
            .then(nested)
            .map(|(through, onto)| Op::Foot { through, onto });
        let along = just('!')
            .padded_by(space)
            .ignore_then(number.clone())
            .then(just("cm").padded_by(space).or_not())
            .then_ignore(just('!').padded_by(space))
            .then(
                number
                    .clone()
                    .then_ignore(just(':').padded_by(space))
                    .or_not(),
            )
            .then(atom.clone())
            .map(|(((amount, unit), turn), to)| Op::Along {
                step: if unit.is_some() {
                    Step::Length((amount * 60.0) as f32)
                } else {
                    Step::Part(amount as f32)
                },
                turn: turn.map(|angle| angle as f32),
                to,
            });
        let op = choice((offset, across, down, foot, along)).boxed();
        shifted_atom
            .then(op.repeated().collect::<Vec<_>>())
            .map(|(base, ops)| {
                if ops.is_empty() {
                    base
                } else {
                    Coord::Derived {
                        base: Box::new(base),
                        ops,
                    }
                }
            })
    })
    .delimited_by(just('(').padded_by(space), just(')').padded_by(space));
    let relative_coord = choice((just("++").to(true), just('+').to(false)))
        .then(coord.clone())
        .map(|(advance, step)| Coord::Rel {
            step: Box::new(step),
            advance,
        })
        .boxed();
    let coord_or_relative = choice((relative_coord, coord.clone())).boxed();
    let quoted = just('"')
        .ignore_then(none_of('"').repeated().to_slice())
        .then_ignore(just('"'))
        .map(|text: &str| text.to_owned());
    let string = quoted.map(Value::Str);
    let color = just('#')
        .ignore_then(
            one_of("0123456789abcdefABCDEF")
                .repeated()
                .at_least(6)
                .at_most(8)
                .to_slice(),
        )
        .try_map_with(|digits: &str, extra| {
            crate::parse::parse_hex(digits)
                .map(Value::Color)
                .ok_or_else(|| {
                    Rich::custom(
                        extra.span(),
                        "Color must use `#rrggbb` or `#rrggbbaa`.",
                    )
                })
        });
    let list = number
        .clone()
        .separated_by(just(',').padded_by(space))
        .at_least(3)
        .collect::<Vec<_>>()
        .delimited_by(just('(').padded_by(space), just(')').padded_by(space))
        .map(|items| Value::List(items.into_iter().map(|item| item as f32).collect()));
    let text_body = choice((
        quoted.map(TextBody::String),
        number_raw.map_with(
            |value,
             extra: &mut chumsky::input::MapExtra<
                '_,
                '_,
                &'src str,
                ParseError<'src>,
            >| {
                TextBody::Number {
                    value,
                    byte: extra.span().start,
                }
            },
        ),
    ));
    let value = recursive(|value| {
        let nested_key = dotted_ident
            .clone()
            .map_with(
                |name,
                 extra: &mut chumsky::input::MapExtra<
                    '_,
                    '_,
                    &'src str,
                    ParseError<'src>,
                >| { (name, extra.span().start) },
            )
            .then(
                just('=')
                    .padded_by(space)
                    .ignore_then(value.clone())
                    .or_not(),
            )
            .map_with(|((name, start), value), _| {
                let prefix = source.get(..start).unwrap_or(source);
                let line = prefix.chars().filter(|ch| *ch == '\n').count() as u32 + 1;
                let col = prefix
                    .rsplit('\n')
                    .next()
                    .map_or(1, |tail| tail.chars().count() as u32 + 1);
                Key {
                    name,
                    value,
                    line,
                    col,
                }
            })
            .padded_by(space)
            .boxed();
        let nested_color_key = color.map_with(
            |value,
             extra: &mut chumsky::input::MapExtra<
                '_,
                '_,
                &'src str,
                ParseError<'src>,
            >| {
                let prefix = source.get(..extra.span().start).unwrap_or(source);
                let line = prefix.chars().filter(|ch| *ch == '\n').count() as u32 + 1;
                let col = prefix
                    .rsplit('\n')
                    .next()
                    .map_or(1, |tail| tail.chars().count() as u32 + 1);
                Key {
                    name: "color".to_owned(),
                    value: Some(value),
                    line,
                    col,
                }
            },
        );
        let nested_keys = choice((nested_key, nested_color_key))
            .padded_by(space)
            .repeated()
            .collect::<Vec<_>>();
        let grouped = nested_keys
            .clone()
            .delimited_by(just('{').padded_by(space), just('}').padded_by(space))
            .map(Value::Keys)
            .boxed();
        let opts = nested_keys
            .delimited_by(just('[').padded_by(space), just(']').padded_by(space))
            .then(value.clone())
            .map(|(keys, value)| Value::Opts(keys, Box::new(value)))
            .boxed();
        let scalar = choice((
            list.clone(),
            number
                .clone()
                .then_ignore(just(',').padded_by(space))
                .then(number.clone())
                .map(|(a, b)| Value::Pair(a as f32, b as f32)),
            coord.clone().map(Value::Coord),
            color,
            string,
            number.clone().map(Value::Num),
            dotted_ident.clone().map(Value::Ident),
        ))
        .boxed();
        let composite = scalar
            .clone()
            .then(
                choice((
                    just("..")
                        .padded_by(space)
                        .ignore_then(scalar.clone())
                        .map(|end| (true, end)),
                    just(':')
                        .padded_by(space)
                        .ignore_then(scalar.clone())
                        .map(|end| (false, end)),
                ))
                .or_not(),
            )
            .map(|(start, tail)| match tail {
                Some((true, end)) => Value::Range(Box::new(start), Box::new(end)),
                Some((false, end)) => Value::Beside(Box::new(start), Box::new(end)),
                None => start,
            })
            .boxed();
        choice((opts, grouped, composite))
    })
    .boxed();
    let named_key = dotted_ident
        .clone()
        .map_with(
            |name,
             extra: &mut chumsky::input::MapExtra<
                '_,
                '_,
                &'src str,
                ParseError<'src>,
            >| { (name, extra.span().start) },
        )
        .then(just('=').padded_by(space).ignore_then(value).or_not())
        .map_with(|((name, start), value), _| {
            let prefix = source.get(..start).unwrap_or(source);
            let line = prefix.chars().filter(|ch| *ch == '\n').count() as u32 + 1;
            let col = prefix
                .rsplit('\n')
                .next()
                .map_or(1, |tail| tail.chars().count() as u32 + 1);
            Key {
                name,
                value,
                line,
                col,
            }
        });
    let color_key = color.map_with(|value, extra| {
        let prefix = source.get(..extra.span().start).unwrap_or(source);
        let line = prefix.chars().filter(|ch| *ch == '\n').count() as u32 + 1;
        let col = prefix
            .rsplit('\n')
            .next()
            .map_or(1, |tail| tail.chars().count() as u32 + 1);
        Key {
            name: "__color".to_owned(),
            value: Some(value),
            line,
            col,
        }
    });
    let number_key = number.clone().map_with(|value, extra| {
        let prefix = source.get(..extra.span().start).unwrap_or(source);
        let line = prefix.chars().filter(|ch| *ch == '\n').count() as u32 + 1;
        let col = prefix
            .rsplit('\n')
            .next()
            .map_or(1, |tail| tail.chars().count() as u32 + 1);
        Key {
            name: "__num".to_owned(),
            value: Some(Value::Num(value)),
            line,
            col,
        }
    });
    let key = choice((named_key, color_key, number_key)).padded_by(space);
    let shape_parts = choice((
        coord_or_relative.clone().map(LinePart::Coord),
        key.clone().map(LinePart::Key),
    ))
    .repeated()
    .collect::<Vec<_>>();
    let path_leg = choice((
        ident
            .clone()
            .filter(|name| matches!(name.as_str(), "sin" | "cos"))
            .map(|name| if name == "sin" { Leg::Sin } else { Leg::Cos }),
        just("-|").padded_by(space).to(Leg::Across),
        just("|-").padded_by(space).to(Leg::Down),
    ))
    .padded_by(space);

    let statement = recursive(|statement| {
        let line_stmt = statement_word("line")
            .ignore_then(
                choice((
                    coord_or_relative.clone().map(LinePart::Coord),
                    path_leg.map(LinePart::Leg),
                    key.clone().map(LinePart::Key),
                ))
                .repeated()
                .at_least(1)
                .collect::<Vec<_>>(),
            )
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|parts, extra| {
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                let mut pts = Vec::new();
                let mut steps = Vec::new();
                let mut keys = Vec::new();
                let mut next = Leg::Line;
                let mut step_was_set = false;
                for part in parts {
                    match part {
                        LinePart::Coord(coord) => {
                            if !pts.is_empty() {
                                steps.push(next);
                            }
                            pts.push(coord);
                            next = Leg::Line;
                            step_was_set = false;
                        }
                        LinePart::Leg(leg) => {
                            if pts.is_empty() {
                                return Err(Rich::custom(
                                    extra.span(),
                                    format!(
                                        "`{}` has no preceding coordinate.",
                                        leg_name(leg)
                                    ),
                                ));
                            }
                            if step_was_set {
                                return Err(Rich::custom(
                                    extra.span(),
                                    format!(
                                        "A path segment cannot use both `{}` and `{}`.",
                                        leg_name(next),
                                        leg_name(leg)
                                    ),
                                ));
                            }
                            next = leg;
                            step_was_set = true;
                        }
                        LinePart::Key(key) => keys.push(key),
                    }
                }
                if step_was_set {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`{}` must be followed by a coordinate.",
                            leg_name(next)
                        ),
                    ));
                }
                if pts.len() < 2 && !matches!(pts.first(), Some(Coord::Turn { .. })) {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`line` requires at least two coordinates; found {}.",
                            pts.len()
                        ),
                    ));
                }
                let closed = keys
                    .iter()
                    .any(|key| key.name == "close" && key.value.is_none());
                keys.retain(|key| !(key.name == "close" && key.value.is_none()));
                Ok(vec![Stmt::Line {
                    steps,
                    pts,
                    closed,
                    keys,
                    line,
                }])
            })
            .boxed();
        let rect_stmt = statement_word("rect")
            .ignore_then(shape_parts.clone())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|parts, extra| {
                let (mut pts, mut keys) = (Vec::new(), Vec::new());
                for part in parts {
                    match part {
                        LinePart::Coord(coord) => pts.push(coord),
                        LinePart::Key(key) => keys.push(key),
                        LinePart::Leg(_) => {
                            unreachable!("shape parts exclude path legs")
                        }
                    }
                }
                if pts.is_empty() {
                    return Err(Rich::custom(
                        extra.span(),
                        "`rect` requires at least one coordinate.",
                    ));
                }
                let fit = keys
                    .iter()
                    .any(|key| key.name == "fit" && key.value.is_none());
                keys.retain(|key| !(key.name == "fit" && key.value.is_none()));
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Rect {
                    pts,
                    fit,
                    keys,
                    line,
                }])
            })
            .boxed();
        let circle_stmt = statement_word("circle")
            .ignore_then(shape_parts.clone())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|parts, extra| {
                let (mut pts, mut keys) = (Vec::new(), Vec::new());
                for part in parts {
                    match part {
                        LinePart::Coord(coord) => pts.push(coord),
                        LinePart::Key(key) => keys.push(key),
                        LinePart::Leg(_) => {
                            unreachable!("shape parts exclude path legs")
                        }
                    }
                }
                if pts.is_empty() {
                    return Err(Rich::custom(
                        extra.span(),
                        "`circle` requires at least one coordinate.",
                    ));
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                keep_first_keys(&mut keys, &["r", "through"]);
                let fit = keys
                    .iter()
                    .any(|key| key.name == "fit" && key.value.is_none());
                let r = keys.iter().find_map(|key| {
                    if key.name != "r" {
                        return None;
                    }
                    match key.value {
                        Some(Value::Num(radius)) => Some(radius as f32),
                        _ => None,
                    }
                });
                let through = keys.iter().find_map(|key| {
                    if key.name != "through" {
                        return None;
                    }
                    match &key.value {
                        Some(Value::Ident(name)) => Some(name.clone()),
                        _ => None,
                    }
                });
                let has_radius_key = keys.iter().any(|key| key.name == "r");
                let has_through_key = keys.iter().any(|key| key.name == "through");
                let has_invalid_radius = keys.iter().any(|key| {
                    key.name == "r" && !matches!(&key.value, Some(Value::Num(_)))
                });
                let has_invalid_through = keys.iter().any(|key| {
                    key.name == "through"
                        && !matches!(&key.value, Some(Value::Ident(_)))
                });
                let has_words = keys
                    .iter()
                    .any(|key| matches!(key.name.as_str(), "text" | "math"));
                if has_invalid_radius || (has_radius_key && r.is_none()) {
                    return Err(Rich::custom(
                        extra.span(),
                        "`circle` key `r=` requires a number.",
                    ));
                }
                if has_invalid_through || (has_through_key && through.is_none()) {
                    return Err(Rich::custom(
                        extra.span(),
                        "`circle` key `through=` requires a name.",
                    ));
                }
                if !fit && r.is_none() && through.is_none() && !has_words {
                    return Err(Rich::custom(
                        extra.span(),
                        if has_radius_key || has_through_key {
                            "`circle` requires a numeric `r=` or a named `through=` value."
                        } else {
                            "`circle` requires `r=`, `through=`, `fit`, or a `text=` / `math=` key."
                        },
                    ));
                }
                if r.is_some() && through.is_some() {
                    return Err(Rich::custom(
                        extra.span(),
                        "`circle` cannot use both `r=` and `through=`.",
                    ));
                }
                keys.retain(|key| {
                    !(key.name == "fit" && key.value.is_none())
                        && key.name != "r"
                        && key.name != "through"
                });
                Ok(vec![Stmt::Circle {
                    pts,
                    r,
                    through,
                    fit,
                    keys,
                    line,
                }])
            })
            .boxed();
        let ellipse_stmt = statement_word("ellipse")
            .ignore_then(shape_parts.clone())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|parts, extra| {
                let (mut pts, mut keys) = (Vec::new(), Vec::new());
                for part in parts {
                    match part {
                        LinePart::Coord(coord) => pts.push(coord),
                        LinePart::Key(key) => keys.push(key),
                        LinePart::Leg(_) => {
                            unreachable!("shape parts exclude path legs")
                        }
                    }
                }
                if pts.is_empty() {
                    return Err(Rich::custom(
                        extra.span(),
                        "`ellipse` requires at least one coordinate.",
                    ));
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                let fit = keys
                    .iter()
                    .any(|key| key.name == "fit" && key.value.is_none());
                keys.retain(|key| !(key.name == "fit" && key.value.is_none()));
                Ok(vec![Stmt::Ellipse {
                    pts,
                    fit,
                    keys,
                    line,
                }])
            })
            .boxed();
        let spline_stmt = statement_word("spline")
            .ignore_then(
                coord_or_relative
                    .clone()
                    .repeated()
                    .at_least(2)
                    .collect::<Vec<_>>(),
            )
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|(pts, mut keys), extra| {
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                if let Some(key) = keys
                    .iter()
                    .find(|key| key.name == "corner" || key.name == "wave")
                {
                    let reason = if key.name == "corner" {
                        "`spline` has no straight corner to round."
                    } else {
                        "`spline` has no straight chord for `wave=`."
                    };
                    return Err(Rich::custom(
                        extra.span(),
                        format!("`{}` cannot be used with `spline`: {reason}", key.name),
                    ));
                }
                let closed = keys
                    .iter()
                    .any(|key| key.name == "close" && key.value.is_none());
                keys.retain(|key| !(key.name == "close" && key.value.is_none()));
                Ok(vec![Stmt::Spline {
                    pts,
                    closed,
                    keys,
                    line,
                }])
            })
            .boxed();
        let curve_stmt = statement_word("curve")
            .ignore_then(coord_or_relative.clone().repeated().at_least(1).collect::<Vec<_>>())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|(pts, keys), extra| {
                if pts.len() < 4 || (pts.len() - 1) % 3 != 0 {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`curve` requires four coordinates, then three more per segment; found {}.",
                            pts.len()
                        ),
                    ));
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Curve { pts, keys, line }])
            })
            .boxed();
        let bend_stmt = statement_word("bend")
            .ignore_then(
                coord_or_relative
                    .clone()
                    .repeated()
                    .at_least(1)
                    .collect::<Vec<_>>(),
            )
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|(coords, mut keys), extra| {
                if coords.len() != 2 {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`bend` requires two coordinates (start and end); found {}.",
                            coords.len()
                        ),
                    ));
                }
                let mut coords = coords.into_iter();
                let from = coords.next().expect("two coordinates checked");
                let to = coords.next().expect("two coordinates checked");
                keep_first_keys(
                    &mut keys,
                    &[
                        "angle",
                        "out",
                        "in",
                        "looseness",
                        "outloose",
                        "inloose",
                        "mindist",
                    ],
                );
                let (
                    mut angle,
                    mut out,
                    mut far,
                    mut loose,
                    mut loose_out,
                    mut loose_in,
                    mut min_dist,
                ) = (None, None, None, None, None, None, None);
                let mut bad_key = None;
                keys.retain(|key| {
                    let slot = match key.name.as_str() {
                        "angle" => &mut angle,
                        "out" => &mut out,
                        "in" => &mut far,
                        "looseness" => &mut loose,
                        "outloose" => &mut loose_out,
                        "inloose" => &mut loose_in,
                        "mindist" => &mut min_dist,
                        _ => return true,
                    };
                    match &key.value {
                        Some(Value::Num(number)) => *slot = Some(*number as f32),
                        _ => bad_key = Some((key.line, key.col, key.name.clone())),
                    }
                    false
                });
                if let Some((line, col, name)) = bad_key {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`bend` key `{name}=` must be a number (at {line}:{col})."
                        ),
                    ));
                }
                if angle.is_some() && (out.is_some() || far.is_some()) {
                    return Err(Rich::custom(
                        extra.span(),
                        "`bend` accepts either `angle=` or `out=` / `in=`, not both.",
                    ));
                }
                let out = out.or(angle).unwrap_or(30.0);
                let far = far.unwrap_or(180.0 - out);
                let loose = loose.unwrap_or(1.0);
                let loose_out = loose_out.unwrap_or(loose);
                let loose_in = loose_in.unwrap_or(loose);
                let min_dist = min_dist.unwrap_or(0.0);
                for (number, key) in [
                    (loose, "looseness"),
                    (loose_out, "outloose"),
                    (loose_in, "inloose"),
                    (min_dist, "mindist"),
                ] {
                    if number < 0.0 {
                        return Err(Rich::custom(
                            extra.span(),
                            format!("`bend` `{key}=` cannot be negative."),
                        ));
                    }
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Bend {
                    from,
                    to,
                    out_deg: out,
                    in_deg: far,
                    loose_out,
                    loose_in,
                    min_dist,
                    keys,
                    line,
                }])
            })
            .boxed();
        let parabola_stmt = statement_word("parabola")
            .ignore_then(coord_or_relative.clone().repeated().at_least(1).collect::<Vec<_>>())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|(coords, mut keys), extra| {
                if coords.len() != 2 {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`parabola` requires two coordinates (start and end); found {}.",
                            coords.len()
                        ),
                    ));
                }
                let mut coords = coords.into_iter();
                let from = coords.next().expect("two coordinates checked");
                let to = coords.next().expect("two coordinates checked");
                let mut apex = None;
                let mut at = None;
                let mut height = None;
                let mut bad_key = None;
                keep_first_keys(&mut keys, &["apex", "bendpos", "height"]);
                keys.retain(|key| match (key.name.as_str(), &key.value) {
                    ("apex", Some(Value::Coord(coord))) => {
                        apex = Some(coord.clone());
                        false
                    }
                    ("bendpos", Some(Value::Num(number))) => {
                        at = Some(*number as f32);
                        false
                    }
                    ("height", Some(Value::Num(number))) => {
                        height = Some(*number as f32);
                        false
                    }
                    ("apex" | "bendpos" | "height", _) => {
                        bad_key = Some((key.line, key.col, key.name.clone()));
                        false
                    }
                    _ => true,
                });
                if let Some((line, col, name)) = bad_key {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`parabola` key `{name}=` has an invalid value (at {line}:{col})."
                        ),
                    ));
                }
                if apex.is_some() && (at.is_some() || height.is_some()) {
                    return Err(Rich::custom(
                        extra.span(),
                        "`parabola` cannot combine `apex=` with `bendpos=` or `height=`.",
                    ));
                }
                let at = at.unwrap_or(if height.is_some() { 0.5 } else { 0.0 });
                if !(0.0..=1.0).contains(&at) {
                    return Err(Rich::custom(
                        extra.span(),
                        format!("`parabola` `bendpos=` must be in `0..=1`; found {at}."),
                    ));
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Parabola {
                    from,
                    to,
                    apex,
                    at,
                    height: height.unwrap_or(0.0),
                    keys,
                    line,
                }])
            })
            .boxed();
        let brace_stmt = statement_word("brace")
            .ignore_then(
                coord_or_relative
                    .clone()
                    .repeated()
                    .at_least(1)
                    .collect::<Vec<_>>(),
            )
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|(coords, mut keys), extra| {
                if coords.len() != 2 {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`brace` requires two coordinates; found {}.",
                            coords.len()
                        ),
                    ));
                }
                let mut coords = coords.into_iter();
                let from = coords.next().expect("two coordinates checked");
                let to = coords.next().expect("two coordinates checked");
                let mirror = keys
                    .iter()
                    .any(|key| key.name == "mirror" && key.value.is_none());
                let mut amp = None;
                let mut aspect = None;
                let mut bad_key = None;
                keep_first_keys(&mut keys, &["amp", "aspect"]);
                keys.retain(|key| {
                    let slot = match key.name.as_str() {
                        "amp" => &mut amp,
                        "aspect" => &mut aspect,
                        _ => return !(key.name == "mirror" && key.value.is_none()),
                    };
                    match &key.value {
                        Some(Value::Num(number)) => *slot = Some(*number as f32),
                        _ => bad_key = Some((key.line, key.col, key.name.clone())),
                    }
                    false
                });
                if let Some((line, col, name)) = bad_key {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`brace` key `{name}=` must be a number (at {line}:{col})."
                        ),
                    ));
                }
                let amp = amp.unwrap_or(10.0);
                let aspect = aspect.unwrap_or(0.5);
                if amp <= 0.0 {
                    return Err(Rich::custom(
                        extra.span(),
                        "`brace` `amp=` must be greater than zero.",
                    ));
                }
                if !(0.0..=1.0).contains(&aspect) {
                    return Err(Rich::custom(
                        extra.span(),
                        "`brace` `aspect=` must be in `0..=1`.",
                    ));
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Brace {
                    from,
                    to,
                    amp,
                    aspect,
                    mirror,
                    keys,
                    line,
                }])
            })
            .boxed();
        let arc_stmt = statement_word("arc")
            .ignore_then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|mut keys, extra| {
                let mut center = None;
                let mut radius = None;
                let mut from = None;
                let mut to = None;
                let mut bad_key = None;
                keep_first_keys(&mut keys, &["center", "r", "from", "to"]);
                keys.retain(|key| match (key.name.as_str(), &key.value) {
                    ("center", Some(Value::Coord(coord))) => {
                        center = Some(coord.clone());
                        false
                    }
                    ("r", Some(Value::Num(value))) => {
                        radius = Some(*value as f32);
                        false
                    }
                    ("from", Some(Value::Num(value))) => {
                        from = Some(*value as f32);
                        false
                    }
                    ("to", Some(Value::Num(value))) => {
                        to = Some(*value as f32);
                        false
                    }
                    ("center" | "r" | "from" | "to", _) => {
                        bad_key = Some(key.name.clone());
                        true
                    }
                    _ => true,
                });
                if let Some(name) = bad_key {
                    return Err(Rich::custom(
                        extra.span(),
                        format!("`arc` key `{name}=` has an invalid value."),
                    ));
                }
                let (Some(r), Some(from), Some(to)) = (radius, from, to) else {
                    return Err(Rich::custom(
                        extra.span(),
                        "`arc` requires numeric `r=`, `from=`, and `to=`; `center=` is optional.",
                    ));
                };
                if !(r > 0.0 && r.is_finite()) {
                    return Err(Rich::custom(extra.span(), "`arc` `r=` must be positive."));
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Arc {
                    center,
                    r,
                    from,
                    to,
                    keys,
                    line,
                }])
            })
            .boxed();
        let wedge_stmt = statement_word("wedge")
            .ignore_then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|mut keys, extra| {
                let mut center = None;
                let mut inner = None;
                let mut outer = None;
                let mut from = None;
                let mut to = None;
                let mut bad_key = None;
                keep_first_keys(&mut keys, &["center", "inner", "outer", "from", "to"]);
                keys.retain(|key| match (key.name.as_str(), &key.value) {
                    ("center", Some(Value::Coord(coord))) => {
                        center = Some(coord.clone());
                        false
                    }
                    ("inner", Some(Value::Num(value))) => {
                        inner = Some(*value as f32);
                        false
                    }
                    ("outer", Some(Value::Num(value))) => {
                        outer = Some(*value as f32);
                        false
                    }
                    ("from", Some(Value::Num(value))) => {
                        from = Some(*value as f32);
                        false
                    }
                    ("to", Some(Value::Num(value))) => {
                        to = Some(*value as f32);
                        false
                    }
                    ("center" | "inner" | "outer" | "from" | "to", _) => {
                        bad_key = Some(key.name.clone());
                        true
                    }
                    _ => true,
                });
                if let Some(name) = bad_key {
                    return Err(Rich::custom(
                        extra.span(),
                        format!("`wedge` key `{name}=` has an invalid value."),
                    ));
                }
                let (Some(center), Some(inner), Some(outer), Some(from), Some(to)) =
                    (center, inner, outer, from, to)
                else {
                    return Err(Rich::custom(
                        extra.span(),
                        "`wedge` requires `center=`, `inner=`, `outer=`, `from=`, and `to=`.",
                    ));
                };
                if inner < 0.0 {
                    return Err(Rich::custom(
                        extra.span(),
                        "`wedge` `inner=` cannot be negative.",
                    ));
                }
                if inner >= outer {
                    return Err(Rich::custom(
                        extra.span(),
                        "`wedge` `inner=` must be smaller than `outer=`.",
                    ));
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Wedge {
                    center,
                    inner,
                    outer,
                    from,
                    to,
                    keys,
                    line,
                }])
            })
            .boxed();
        let bbox_stmt = statement_word("bbox")
            .ignore_then(coord_or_relative.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|coords, extra| {
                if coords.len() != 2 {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`bbox` requires two corner coordinates; found {}.",
                            coords.len()
                        ),
                    ));
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Bbox {
                    a: coords[0].clone(),
                    b: coords[1].clone(),
                    line,
                }])
            })
            .boxed();
        let clip_stmt = statement_word("clip")
            .ignore_then(coord_or_relative.clone())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|coord, extra| {
                let Coord::Named(name) = coord else {
                    return Err(Rich::custom(
                        extra.span(),
                        "`clip` requires the name of a shape or path.",
                    ));
                };
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Clip { name, line }])
            })
            .boxed();
        let trim_stmt = statement_word("trim")
            .ignore_then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|mut keys, extra| {
                let (mut left, mut right) = (None, None);
                let mut wrong = None;
                keep_first_keys(&mut keys, &["left", "right"]);
                keys.retain(|key| {
                    let slot = match key.name.as_str() {
                        "left" => &mut left,
                        "right" => &mut right,
                        _ => return true,
                    };
                    match &key.value {
                        Some(Value::Num(number)) => *slot = Some(*number as f32),
                        _ => wrong = Some((key.line, key.col, key.name.clone())),
                    }
                    false
                });
                if let Some((line, col, name)) = wrong {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`trim` key `{name}=` must be a number (at {line}:{col})."
                        ),
                    ));
                }
                if let Some(key) = keys.first() {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`trim` accepts only `left=` and `right=`; `{}` is unknown.",
                            key.name
                        ),
                    ));
                }
                if left.is_none() && right.is_none() {
                    return Err(Rich::custom(
                        extra.span(),
                        "`trim` requires `left=` or `right=`.",
                    ));
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Trim { left, right, line }])
            })
            .boxed();
        let meet_stmt = statement_word("meet")
            .ignore_then(coord_or_relative.clone())
            .then(coord_or_relative.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|((a, b), mut keys), extra| {
                let (mut take, mut name) = (None, None);
                keep_first_keys(&mut keys, &["name", "take"]);
                for key in &keys {
                    match (key.name.as_str(), &key.value) {
                        ("name", Some(Value::Ident(value))) => name = Some(value.clone()),
                        ("name", _) => {
                            return Err(Rich::custom(
                                extra.span(),
                                format!("`name=` must be a name (line {}).", key.line),
                            ));
                        }
                        ("take", Some(Value::Ident(word))) => {
                            let Some(direction) = direction_of_name_str(word) else {
                                return Err(Rich::custom(
                                    extra.span(),
                                    format!("`take=` must be `above`, `below`, `left`, or `right`; found `{word}`."),
                                ));
                            };
                            take = Some(direction);
                        }
                        ("take", _) => {
                            return Err(Rich::custom(
                                extra.span(),
                                "`take=` requires `above`, `below`, `left`, or `right`.",
                            ));
                        }
                        _ => {
                            return Err(Rich::custom(
                                extra.span(),
                                format!("`meet` accepts only `take=` and `name=`; `{}` is unknown.", key.name),
                            ));
                        }
                    }
                }
                let Some(name) = name else {
                    return Err(Rich::custom(extra.span(), "`meet` requires `name=`."));
                };
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Meet {
                    a,
                    b,
                    take,
                    name,
                    line,
                }])
            })
            .boxed();
        let tree_stmt = statement_word("tree")
            .ignore_then(coord_or_relative.clone())
            .then(quoted)
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .map_with(|((at, newick), keys), extra| {
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                vec![Stmt::Tree {
                    at,
                    newick,
                    keys,
                    line,
                }]
            })
            .boxed();
        let row_piece = choice((
            just("math")
                .padded_by(space)
                .ignore_then(quoted.padded_by(space))
                .map(RowPiece::Math),
            quoted.padded_by(space).map(RowPiece::Text),
        ))
        .padded_by(space)
        .then_ignore(just(';').padded_by(space).repeated())
        .map(Some)
        .recover_with(skip_until(
            choice((
                quoted.ignored(),
                nested_delimiters('{', '}', [('(', ')'), ('[', ']')], |_| ()).ignored(),
                nested_delimiters('(', ')', [('{', '}'), ('[', ']')], |_| ()).ignored(),
                nested_delimiters('[', ']', [('{', '}'), ('(', ')')], |_| ()).ignored(),
                any().and_is(none_of(";{}")).ignored(),
            ))
            .boxed(),
            just(';').ignored(),
            || None,
        ));
        let row_stmt = statement_word("row")
            .ignore_then(coord_or_relative.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('{').padded_by(space))
            .then(
                row_piece
                    .repeated()
                    .collect::<Vec<_>>()
                    .map(|pieces| pieces.into_iter().flatten().collect::<Vec<_>>())
                    .try_map_with(|pieces, extra| {
                        if pieces.is_empty() {
                            Err(Rich::custom(
                                extra.span(),
                                "A `row` block requires at least one text or math piece.",
                            ))
                        } else {
                            Ok(pieces)
                        }
                    }),
            )
            .then_ignore(just('}').padded_by(space))
            .then_ignore(just(';').padded_by(space).repeated())
            .map_with(|((at, keys), pieces), extra| {
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                vec![Stmt::Row {
                    at,
                    pieces,
                    keys,
                    line,
                }]
            })
            .boxed();
        let spacing_stmt = statement_word("spacing")
            .ignore_then(number.clone())
            .then(
                just(',')
                    .padded_by(space)
                    .ignore_then(number.clone())
                    .or_not(),
            )
            .then_ignore(just(';').padded_by(space).or_not())
            .try_map_with(|(x, y), extra| {
                if x < 0.0 || y.is_some_and(|y| y < 0.0) {
                    return Err(Rich::custom(
                        extra.span(),
                        "`spacing` cannot be negative.",
                    ));
                }
                let walk =
                    y.map_or(Walk::Along(x as f32), |y| Walk::Axes(x as f32, y as f32));
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Spacing { walk, line }])
            })
            .boxed();
        let style_stmt = statement_word("style")
            .ignore_then(dotted_ident.clone().padded_by(space))
            .then_ignore(just('=').padded_by(space))
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .map_with(|(name, keys), extra| {
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                vec![Stmt::Style { name, keys, line }]
            })
            .boxed();
        let layer_stmt = statement_word("layer")
            .ignore_then(number.clone())
            .then_ignore(just(';').padded_by(space).or_not())
            .try_map_with(|n, extra| {
                if n < 0.0 || n.fract() != 0.0 || n > u32::MAX as f64 {
                    return Err(Rich::custom(
                        extra.span(),
                        "Layer number must be a nonnegative integer.",
                    ));
                }
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Layer { n: n as u32, line }])
            })
            .boxed();
        let point_stmt = statement_word("point")
            .ignore_then(coord_or_relative.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|(at, mut keys), extra| {
                keep_first_keys(&mut keys, &["name"]);
                let name = keys.iter().find_map(|key| {
                    if key.name == "name" {
                        match &key.value {
                            Some(Value::Ident(name)) => Some(name.clone()),
                            _ => None,
                        }
                    } else {
                        None
                    }
                });
                if name.is_none() {
                    return Err(Rich::custom(extra.span(), "`point` requires `name=`."));
                }
                let dot = keys
                    .iter()
                    .any(|key| key.name == "dot" && key.value.is_none());
                keys.retain(|key| {
                    !(key.name == "dot" && key.value.is_none()) && key.name != "name"
                });
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Point {
                    at,
                    name: name.expect("checked above"),
                    dot,
                    keys,
                    line,
                }])
            })
            .boxed();
        let grid_stmt = statement_word("grid")
            .ignore_then(coord_or_relative.clone().repeated().at_least(1).collect::<Vec<_>>())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|(coords, mut keys), extra| {
                let mut step = None;
                let mut wrong = None;
                keep_first_keys(&mut keys, &["step"]);
                keys.retain(|key| {
                    if key.name != "step" {
                        return true;
                    }
                    step = match key.value {
                        Some(Value::Num(n)) => Some((n as f32, n as f32)),
                        Some(Value::Pair(x, y)) | Some(Value::Coord(Coord::Abs(x, y))) => {
                            Some((x, y))
                        }
                        _ => {
                            wrong = Some((key.line, key.col));
                            None
                        }
                    };
                    false
                });
                if let Some((line, col)) = wrong {
                    return Err(Rich::custom(
                        extra.span(),
                        format!("`step=` must be a number or a pair (at {line}:{col})."),
                    ));
                }
                if coords.len() != 2 {
                    return Err(Rich::custom(
                        extra.span(),
                        format!("`grid` requires two corner coordinates; found {}.", coords.len()),
                    ));
                }
                let Some(step) = step else {
                    return Err(Rich::custom(
                        extra.span(),
                        "`grid` requires `step=` as a number or pair: `step=40`, `step=40,60`, or `step=(40,60)`.",
                    ));
                };
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                Ok(vec![Stmt::Grid {
                    a: coords[0].clone(),
                    b: coords[1].clone(),
                    step,
                    keys,
                    line,
                }])
            })
            .boxed();
        let text_parts = choice((
            text_body.clone().map(TextPart::Body),
            key.clone().map(TextPart::Key),
        ))
        .repeated()
        .at_least(1)
        .collect::<Vec<_>>();
        let text_or_math = choice((
            statement_guard("text").ignore_then(statement_word("text").to(true)),
            statement_guard("math").ignore_then(statement_word("math").to(false)),
        ))
            .then(coord.clone())
            .then(text_parts)
            .then_ignore(just(';').padded_by(space))
            .try_map_with(|((is_text, at), parts), extra| {
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                let mut body = None;
                let mut keys = Vec::new();
                for part in parts {
                    match part {
                        TextPart::Body(part) if body.is_none() => body = Some(part),
                        TextPart::Body(_) => {
                            return Err(Rich::custom(
                                extra.span(),
                                "A text or math statement can contain only one string or number.",
                            ));
                        }
                        TextPart::Key(key) => keys.push(key),
                    }
                }
                let Some(body) = body else {
                    return Err(Rich::custom(
                        extra.span(),
                        "A text or math statement requires one string or number.",
                    ));
                };
                let body = match body {
                    TextBody::String(text) => {
                        match crate::parse::printed_number(&mut keys) {
                            Ok(None) => text,
                            Ok(Some(_)) => {
                                return Err(Rich::custom(
                                    extra.span(),
                                    "A text statement cannot contain both a string and a number.",
                                ));
                            }
                            Err(message) => {
                                return Err(Rich::custom(extra.span(), message));
                            }
                        }
                    }
                    TextBody::Number { value, byte } => {
                        let prefix = source.get(..byte).unwrap_or(source);
                        let number_line =
                            prefix.chars().filter(|ch| *ch == '\n').count() as u32 + 1;
                        let number_col = prefix
                            .rsplit('\n')
                            .next()
                            .map_or(1, |tail| tail.chars().count() as u32 + 1);
                        keys.insert(
                            0,
                            Key {
                                name: "__num".to_owned(),
                                value: Some(Value::Num(value)),
                                line: number_line,
                                col: number_col,
                            },
                        );
                        match crate::parse::printed_number(&mut keys) {
                            Ok(Some(text)) => text,
                            Ok(None) => {
                                return Err(Rich::custom(
                                    extra.span(),
                                    "The numeric text value could not be formatted.",
                                ));
                            }
                            Err(message) => {
                                return Err(Rich::custom(extra.span(), message));
                            }
                        }
                    }
                };
                if keys.iter().any(|key| key.name == "opacity") {
                    return Err(Rich::custom(
                        extra.span(),
                        "Text and math labels do not accept `opacity=`; put transparency on the color value.",
                    ));
                }
                let statement = if is_text {
                    Stmt::Text {
                        at,
                        text: body,
                        keys,
                        line,
                    }
                } else {
                    Stmt::Math {
                        at,
                        latex: body,
                        keys,
                        line,
                    }
                };
                Ok(vec![statement])
            })
            .boxed();
        let group_stmt = statement_word("group")
            .ignore_then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('{').padded_by(space))
            .then(statement.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('}').padded_by(space))
            .then_ignore(just(';').padded_by(space).repeated())
            .map_with(|(keys, nested), extra| {
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                let body = nested.into_iter().flatten().collect();
                vec![Stmt::Group { keys, body, line }]
            })
            .boxed();
        let paths_stmt = statement_word("paths")
            .ignore_then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('{').padded_by(space))
            .then(statement.clone().repeated().at_least(1).collect::<Vec<_>>())
            .then_ignore(just('}').padded_by(space))
            .then_ignore(just(';').padded_by(space).repeated())
            .map_with(|(keys, nested), extra| {
                let byte = extra.span().start;
                let line = source
                    .get(..byte)
                    .unwrap_or(source)
                    .chars()
                    .filter(|ch| *ch == '\n')
                    .count() as u32
                    + 1;
                let body = nested.into_iter().flatten().collect();
                vec![Stmt::Paths { body, keys, line }]
            })
            .boxed();
        let edges_stmt = statement_word("edges")
            .ignore_then(coord.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('{').padded_by(space))
            .then(
                just(';')
                    .padded_by(space)
                    .repeated()
                    .ignore_then(choice((
                    just("++")
                        .to(true)
                        .or(just('+').to(false))
                        .then(coord.clone())
                        .map(|(advance, step)| Coord::Rel {
                            step: Box::new(step),
                            advance,
                        }),
                    coord.clone(),
                )))
                .then(key.clone().repeated().collect::<Vec<_>>())
                .then_ignore(just(';').padded_by(space))
                .map_with(|(to, keys), extra| {
                    let byte = extra.span().start;
                    let line = source
                        .get(..byte)
                        .unwrap_or(source)
                        .chars()
                        .filter(|ch| *ch == '\n')
                        .count() as u32
                        + 1;
                    Some(EdgeArm { to, keys, line })
                })
                .recover_with(skip_until(
                    choice((
                        quoted.ignored(),
                        nested_delimiters('{', '}', [('(', ')'), ('[', ']')], |_| ()).ignored(),
                        nested_delimiters('(', ')', [('{', '}'), ('[', ']')], |_| ()).ignored(),
                        nested_delimiters('[', ']', [('{', '}'), ('(', ')')], |_| ()).ignored(),
                        any().and_is(none_of(";{}")).ignored(),
                    ))
                    .boxed(),
                    just(';').ignored(),
                    || None,
                ))
                .repeated()
                .collect::<Vec<_>>()
                .map(|arms| arms.into_iter().flatten().collect::<Vec<_>>())
                .try_map_with(|arms, extra| {
                    if arms.is_empty() {
                        Err(Rich::custom(
                            extra.span(),
                            "An `edges` block requires at least one valid arm.",
                        ))
                    } else {
                        Ok(arms)
                    }
                }),
            )
            .then_ignore(just('}').padded_by(space))
            .then_ignore(just(';').padded_by(space).repeated())
            .try_map_with(|((from, shared), arms), extra| {
                if shared.iter().any(|key| key.name == "name") {
                    return Err(Rich::custom(
                        extra.span(),
                        "`edges` cannot share `name=` in the block header; put each name on its arm.",
                    ));
                }
                let mut expanded = Vec::new();
                for mut arm in arms {
                    let mut angle = None;
                    for key in &arm.keys {
                        if key.name != "angle" {
                            continue;
                        }
                        if angle.is_some() {
                            continue;
                        }
                        match key.value {
                            Some(Value::Num(value)) => angle = Some(value as f32),
                            _ => {
                                return Err(Rich::custom(
                                    extra.span(),
                                    format!(
                                        "`angle=` on edge {} must be a number in degrees.",
                                        arm.line
                                    ),
                                ));
                            }
                        }
                    }
                    arm.keys.retain(|key| key.name != "angle");
                    arm.keys.extend(shared.iter().cloned());
                    expanded.push(match angle {
                        Some(angle) => Stmt::Bend {
                            from: from.clone(),
                            to: arm.to,
                            out_deg: angle,
                            in_deg: 180.0 - angle,
                            loose_out: 1.0,
                            loose_in: 1.0,
                            min_dist: 0.0,
                            keys: arm.keys,
                            line: arm.line,
                        },
                        None => Stmt::Line {
                            pts: vec![from.clone(), arm.to],
                            steps: vec![Leg::Line],
                            closed: false,
                            keys: arm.keys,
                            line: arm.line,
                        },
                    });
                }
                Ok(expanded)
            })
            .boxed();
        choice((
            statement_guard("line").ignore_then(line_stmt),
            statement_guard("rect").ignore_then(rect_stmt),
            statement_guard("circle").ignore_then(circle_stmt),
            statement_guard("ellipse").ignore_then(ellipse_stmt),
            statement_guard("spline").ignore_then(spline_stmt),
            statement_guard("curve").ignore_then(curve_stmt),
            statement_guard("bend").ignore_then(bend_stmt),
            statement_guard("parabola").ignore_then(parabola_stmt),
            statement_guard("brace").ignore_then(brace_stmt),
            statement_guard("arc").ignore_then(arc_stmt),
            statement_guard("wedge").ignore_then(wedge_stmt),
            statement_guard("bbox").ignore_then(bbox_stmt),
            statement_guard("clip").ignore_then(clip_stmt),
            statement_guard("trim").ignore_then(trim_stmt),
            statement_guard("meet").ignore_then(meet_stmt),
            statement_guard("tree").ignore_then(tree_stmt),
            statement_guard("row").ignore_then(row_stmt),
            statement_guard("spacing").ignore_then(spacing_stmt),
            statement_guard("style").ignore_then(style_stmt),
            statement_guard("layer").ignore_then(layer_stmt),
            statement_guard("point").ignore_then(point_stmt),
            statement_guard("grid").ignore_then(grid_stmt),
            text_or_math,
            statement_guard("group").ignore_then(group_stmt),
            statement_guard("paths").ignore_then(paths_stmt),
            statement_guard("edges").ignore_then(edges_stmt),
        ))
        .recover_with(skip_until(
            choice((
                quoted.ignored(),
                nested_delimiters('{', '}', [('(', ')'), ('[', ']')], |_| ()).ignored(),
                nested_delimiters('(', ')', [('{', '}'), ('[', ']')], |_| ()).ignored(),
                nested_delimiters('[', ']', [('{', '}'), ('(', ')')], |_| ()).ignored(),
                any().and_is(none_of(";{}")).ignored(),
            ))
            .boxed(),
            just(';').ignored(),
            Vec::<Stmt>::new,
        ))
        .boxed()
    });

    space
        .ignore_then(
            statement
                .repeated()
                .collect::<Vec<_>>()
                .map(|nested| nested.into_iter().flatten().collect::<Vec<_>>()),
        )
        .then_ignore(space)
        .then_ignore(end())
        .map(|mut statements| {
            resolve_spacing(&mut statements, DEFAULT_SPACING);
            statements
        })
}

fn leg_name(leg: Leg) -> &'static str {
    match leg {
        Leg::Line => "straight",
        Leg::Sin => "sin",
        Leg::Cos => "cos",
        Leg::Across => "-|",
        Leg::Down => "|-",
    }
}

fn direction_of_name_str(direction: &str) -> Option<(i8, i8)> {
    match direction {
        "above" => Some((0, 1)),
        "below" => Some((0, -1)),
        "left" => Some((-1, 0)),
        "right" => Some((1, 0)),
        _ => None,
    }
}

fn resolve_spacing(statements: &mut [Stmt], spacing: Walk) -> Walk {
    let mut spacing = spacing;
    for statement in statements {
        match statement {
            Stmt::Spacing { walk, .. } => spacing = *walk,
            Stmt::Group { body, .. } => {
                resolve_spacing(body, spacing);
            }
            Stmt::Paths { body, .. } => {
                spacing = resolve_spacing(body, spacing);
            }
            statement => resolve_stmt_coords(statement, spacing),
        }
    }
    spacing
}

fn resolve_stmt_coords(statement: &mut Stmt, spacing: Walk) {
    match statement {
        Stmt::Line { pts, .. }
        | Stmt::Curve { pts, .. }
        | Stmt::Spline { pts, .. }
        | Stmt::Rect { pts, .. }
        | Stmt::Ellipse { pts, .. }
        | Stmt::Circle { pts, .. } => {
            for point in pts {
                resolve_coord(point, spacing);
            }
        }
        Stmt::Bend { from, to, .. }
        | Stmt::Parabola { from, to, .. }
        | Stmt::Brace { from, to, .. } => {
            resolve_coord(from, spacing);
            resolve_coord(to, spacing);
            if let Stmt::Parabola {
                apex: Some(apex), ..
            } = statement
            {
                resolve_coord(apex, spacing);
            }
        }
        Stmt::Row { at, .. }
        | Stmt::Text { at, .. }
        | Stmt::Math { at, .. }
        | Stmt::Point { at, .. }
        | Stmt::Tree { at, .. } => resolve_coord(at, spacing),
        Stmt::Grid { a, b, .. } | Stmt::Bbox { a, b, .. } => {
            resolve_coord(a, spacing);
            resolve_coord(b, spacing);
        }
        Stmt::Arc {
            center: Some(center),
            ..
        } => resolve_coord(center, spacing),
        Stmt::Wedge { center, .. } => resolve_coord(center, spacing),
        Stmt::Meet { a, b, .. } => {
            resolve_coord(a, spacing);
            resolve_coord(b, spacing);
        }
        Stmt::Group { .. } | Stmt::Paths { .. } | Stmt::Spacing { .. } => {}
        _ => {}
    }
}

fn resolve_coord(coord: &mut Coord, spacing: Walk) {
    match coord {
        Coord::Aside { dist, .. } => {
            if matches!(*dist, Walk::Along(distance) if distance == -1.0) {
                *dist = spacing;
            }
        }
        Coord::Derived { base, ops } => {
            resolve_coord(base, spacing);
            for op in ops {
                match op {
                    Op::Across(coord) | Op::Down(coord) => resolve_coord(coord, spacing),
                    Op::Along { to, .. } => resolve_coord(to, spacing),
                    Op::Foot { through, onto } => {
                        resolve_coord(through, spacing);
                        resolve_coord(onto, spacing);
                    }
                    Op::Offset(..) => {}
                }
            }
        }
        Coord::Turn { step } => resolve_coord(step, spacing),
        Coord::Shift { by, at } => {
            resolve_coord(by, spacing);
            resolve_coord(at, spacing);
        }
        Coord::Rel { step, .. } => resolve_coord(step, spacing),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn produces_the_same_ast_as_the_current_parser_for_line_and_rect() {
        for source in [
            "line (0, 0) (40, 30) stroke=blue width=2;",
            "rect (-4.5, 2) (80, 60) fill=paper;",
            "circle (100, 50) r=30 fill=paper;",
            "ellipse (172, 45) size=(104, 58) fill=track stroke=text_dim;",
            "spline (24, 16) (76, 74) (132, 22) (200, 66) width=5 stroke=text;",
            "spline (62, 104) (96, 70) (62, 36) (28, 70) close width=5 stroke=text_dim;",
            "row (10, 50) gap=8 { \"半径\"; math \"r\"; \"是 5\"; }",
            "rect (0, 0) (80, 40) text=\"A label\" size=12 fill=paper..accent;",
            "rect (0, 0) (80, 40) size=30,20 label=60:\"north\";",
            "line (0, 0) (30:50) (origin -| 20, 40);",
            "circle (100, 100) r=20 name=a; spacing 90, 30; circle (a.center below right) r=5 name=b;",
            "line (16, 20) sin (96, 70) cos (176, 20) stroke=accent;",
            "line (a) -| (b) (c) |- (d);",
            "line (turn 0:60) stroke=accent;",
            "rect (path, 0.5) (frame.west + (3, -4)) fill=paper;",
            "line (0,0) (10,0);\nrect (1, 2) (3, 4) close;",
            "line (-60, 0) (0, 0) stroke=warm width=1 dash=3,3;",
            "group at=(290, 70) {\n  line (-60, 0) (0, 0) stroke=warm width=1 dash=3,3;\n}",
        ] {
            assert_eq!(parse_subset(source), crate::parse::parse(source));
        }
    }

    #[test]
    fn sized_and_fitted_shapes_accept_their_full_coordinate_lists() {
        let source = "rect (0, 0) size=(20, 10) name=seed fill=paper;\npoint (30, 30) name=a;\npoint (60, 40) name=b;\nrect fit (a) (b) pad=2 stroke=accent;\ncircle fit (seed) stroke=warm;\nellipse fit (a) (b) stroke=text;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        let source = include_str!("../figures/coverage.hxs");
        let vars: crate::Vars = [(
            "coverage".to_owned(),
            crate::Var::Records(vec![
                crate::record([
                    ("pos", crate::Var::Num(100.0)),
                    ("depth", crate::Var::Num(60.0)),
                ]),
                crate::record([
                    ("pos", crate::Var::Num(300.0)),
                    ("depth", crate::Var::Num(140.0)),
                ]),
                crate::record([
                    ("pos", crate::Var::Num(500.0)),
                    ("depth", crate::Var::Num(90.0)),
                ]),
            ]),
        )]
        .into_iter()
        .collect();
        let current = crate::compile_with(source, &vars).unwrap();
        let experimental = crate::compile_with_parser_experiment(source, &vars).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
    }

    #[test]
    fn parses_and_compiles_the_real_grammar_primer_identically() {
        for source in [
            include_str!("../figures/primer.hxs"),
            include_str!("../figures/callout.hxs"),
            include_str!("../figures/tree.hxs"),
            include_str!("../docs/tutorials/02-a-petri-net.hxs"),
            include_str!("../docs/tutorials/03-euclids-elements.hxs"),
            include_str!("../docs/tutorials/03b-euclids-second.hxs"),
            include_str!("../docs/tutorials/04-diagrams-as-simple-graphs.hxs"),
        ] {
            assert_eq!(parse_subset(source), crate::parse::parse(source));
            let current = crate::compile(source).unwrap();
            let experimental =
                crate::compile_with_parser_experiment(source, &crate::Vars::new())
                    .unwrap();
            assert_eq!(
                crate::svg::to_svg(&experimental),
                crate::svg::to_svg(&current)
            );
        }
        let source = include_str!("../figures/bars.hxs");
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        let source = include_str!("../docs/tutorials/01-a-unit-circle.hxs");
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
    }

    #[test]
    fn experimental_route_reaches_the_existing_compiler() {
        let source = "let right = 40; // bound before parsing\nrect (2, 3) ($( 20 + 20 ), 60) fill=paper name=frame label=60:\"Box\";\ngroup at=(10, 20) rotate=15 {\n  line (0, 0) ($right, 30) stroke=accent width=2;\n  group scale=0.5 { line (0, 0) (30:50) (frame.west -| 100, 100); }\n}";
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
    }

    #[test]
    fn reports_expected_syntax_at_the_source_location() {
        let errors = parse_subset("line (0, 0) (10, 10);\nunknown;").unwrap_err();
        assert_eq!(errors[0].line, 2);
        assert!(
            errors[0].msg.contains("Unknown statement `unknown`"),
            "{}",
            errors[0].msg
        );
        assert!(errors[0].msg.contains("`line`"), "{}", errors[0].msg);
    }

    #[test]
    fn punctuation_between_a_key_and_fraction_does_not_create_a_second_key() {
        for source in ["line (0, 0) (1, 1) opacity.0.5;", "point (p. 0.5) name=m;"] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn recovery_diagnostics_are_not_reported_as_a_successful_parse() {
        for source in [
            "line (0, 0) (10, 0); :\nrect (0, 0) (10, 10);",
            "line (0, 0) (10, 0); unknown; rect (0, 0) (10, 10);",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn a_trailing_beside_separator_is_not_accepted_as_a_complete_statement() {
        for source in [
            "arc center=(0, 0) r=60 from=0 to=30:\narc r=60 from=30 to=60;",
            "circle (0, 0) r=10:\ncircle (80, 40) r=20;",
        ] {
            assert!(
                crate::parse::parse(source).is_err(),
                "legacy should reject: {source}"
            );
            assert!(
                parse_subset(source).is_err(),
                "Chumsky accepted: {source}: {:?}",
                parse_subset(source)
            );
        }
    }

    #[test]
    fn experimental_diagnostics_map_back_through_each_expansion() {
        let source = "each $x in (\"a\", \"longer Unicode 中文\") {\n  text (0,0) \"$x\" size=;\n}";
        let errors = crate::compile_with_parser_experiment(source, &crate::Vars::new())
            .unwrap_err();
        let original_line = source.lines().nth(1).unwrap();
        let expected_col = original_line.find(';').unwrap() as u32 + 1;
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors.iter().all(|error| {
            (error.line, error.col) == (2, expected_col)
                && error.msg.starts_with("Invalid syntax here: expected")
        }));

        let source =
            "each $x in (\"a\nb\", \"longer 中文\") {\n  text (0,0) \"$x\" size=;\n}";
        let errors = crate::compile_with_parser_experiment(source, &crate::Vars::new())
            .unwrap_err();
        let original_line = source.lines().nth(2).unwrap();
        let expected_col = original_line.find(';').unwrap() as u32 + 1;
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors.iter().all(|error| {
            (error.line, error.col) == (3, expected_col)
                && error.msg.starts_with("Invalid syntax here: expected")
        }));

        let source = "each $x in (\"a\", \"longer 中文\") {\n  text (0,0) \"$x\";\n}\ntext (0,0) \"bad\" size=;";
        let errors = crate::compile_with_parser_experiment(source, &crate::Vars::new())
            .unwrap_err();
        let original_line = source.lines().nth(3).unwrap();
        let expected_col = original_line.find(';').unwrap() as u32 + 1;
        assert_eq!((errors[0].line, errors[0].col), (4, expected_col));
    }

    #[test]
    fn experimental_compilation_uses_chumsky_for_expression_diagnostics() {
        for (source, marker) in [
            ("let value = 2 +;", ';'),
            ("point ($(2 +), 0) name=p;", ')'),
        ] {
            let errors =
                crate::compile_with_parser_experiment(source, &crate::Vars::new())
                    .unwrap_err();
            let expected_col = source.find(marker).unwrap() as u32 + 1;
            assert_eq!((errors[0].line, errors[0].col), (1, expected_col));
            assert!(errors[0].msg.starts_with("Expected"), "{}", errors[0].msg);
        }
    }

    #[test]
    fn recovers_at_statement_boundaries_and_reports_later_errors() {
        let source = "curve (0, 0) (10, 0) (10, 10);\ntext (0, 0) \"a; b\";\nrect (0, 0) (10, 10);\npoint (5, 5);\ngrid (0, 0) (20, 20) step=bad;";
        let errors = parse_subset(source).unwrap_err();
        assert_eq!(
            errors.iter().map(|error| error.line).collect::<Vec<_>>(),
            vec![1, 4, 5]
        );
        assert!(errors.iter().all(|error| error.msg.is_ascii()));
    }

    #[test]
    fn recovers_inside_group_without_losing_the_outer_scope() {
        let source = "group {\ncurve (0, 0) (10, 0) (10, 10);\nrect (0, 0) (10, 10);\npoint (5, 5);\n}\nrect (20, 20) (30, 30);";
        let errors = parse_subset(source).unwrap_err();
        assert_eq!(
            errors.iter().map(|error| error.line).collect::<Vec<_>>(),
            vec![2, 4]
        );
    }

    #[test]
    fn recovery_positions_match_across_nested_statement_blocks() {
        let cases = [
            (
                "rect (0, 0) (10, 10) unknown=;\npoint (5, 5) dot;\ngrid (0, 0) (20, 20) step=bad;",
                vec![(1, 30), (2, 1), (3, 1)],
            ),
            (
                "group {\ncurve (0, 0) (10, 0) (10, 10);\npoint (5, 5) dot;\n}\nrect (0, 0) (10, 10);",
                vec![(2, 1), (3, 1)],
            ),
            (
                "paths {\ncurve (0, 0) (10, 0) (10, 10);\nline (0, 0) (10, 10);\n};\npoint (5, 5) dot;",
                vec![(2, 1), (5, 1)],
            ),
            (
                "edges (a) {\n(b) angle=;\n(c);\n}\npoint (5, 5) dot;",
                vec![(2, 11), (5, 1)],
            ),
            (
                "row (0, 0) {\n\"ok\";\n(1, 2);\n\"later\";\n}\npoint (5, 5) dot;",
                vec![(3, 1), (6, 1)],
            ),
            (
                "rect (0, 0) (10, 10) label={color=warm];\npoint (5, 5) dot;",
                vec![(1, 39)],
            ),
        ];
        for (source, expected) in cases {
            let new = parse_subset(source).unwrap_err();
            let positions = |errors: &[Diag]| {
                errors
                    .iter()
                    .map(|error| (error.line, error.col))
                    .collect::<Vec<_>>()
            };
            assert_eq!(positions(&new), expected, "{source}");
        }
    }

    #[test]
    fn structural_errors_point_to_the_boundary_or_unexpected_end() {
        let cases = [
            (
                "group {\nrect (0, 0) (10, 10)\n}\npoint (20, 20) dot;",
                (3, 1),
                false,
            ),
            (
                "group {\npoint (0, 0) dot;\npoint (10, 10) dot;",
                (3, 20),
                true,
            ),
            ("row (0, 0) {\n\"a\";\npoint (20, 20) dot;", (3, 20), true),
            (
                "edges (0, 0) {\n(10, 10);\npoint (20, 20) dot;",
                (3, 20),
                true,
            ),
            (
                "paths {\nline (0, 0) (10, 10)\n}\npoint (20, 20) dot;",
                (3, 1),
                false,
            ),
        ];
        for (source, expected_position, at_end) in cases {
            let errors = parse_subset(source).unwrap_err();
            assert_eq!(errors.len(), 1, "{source}");
            let error = &errors[0];
            assert_eq!((error.line, error.col), expected_position, "{source}");
            assert!(error.msg.is_ascii(), "{}", error.msg);
            assert_eq!(
                error.msg.starts_with("Unexpected end of input"),
                at_end,
                "{}",
                error.msg
            );
        }
    }

    #[test]
    fn reports_invalid_path_step_sequences_without_panicking() {
        for source in [
            "line sin (0, 0) (10, 10);",
            "line (0, 0) sin cos (10, 10);",
            "line (0, 0) -|;",
        ] {
            let parsed = parse_subset(source);
            assert!(parsed.is_err(), "{source}: {parsed:?}");
        }
    }

    #[test]
    fn rejects_spline_keys_that_have_no_meaning() {
        for source in [
            "spline (0, 0) (10, 10) (20, 0) corner=2;",
            "spline (0, 0) (10, 10) (20, 0) wave=4;",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn path_steps_render_the_same_as_the_current_parser() {
        let source = "line (16, 20) sin (96, 70) cos (176, 20) stroke=accent width=2;\nline (0, 0) -| (20, 10) (40, 20) |- (60, 30) stroke=text;";
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
    }

    #[test]
    fn parses_recursive_groups_into_the_existing_ast() {
        for source in [
            "group at=(20, 30) { rect (0, 0) (10, 20) fill=paper; }",
            "group rotate=30 { group scale=2 { line (0, 0) (10, 20); } }",
            "group name=outer { line (0, 0) (10, 10) close; rect (2, 3) (4, 5); }",
            "edges (a) style=edge { (b) arrow=end; (c) angle=45 arrow=start; }",
            "edges (a) { +(1, 0) arrow=end; ++(0, 2) angle=45; }",
            "paths fill=text@0.3 { rect (0, 0) (20, 10); line (0, 5) (20, 5); circle (10, 5) r=3; ellipse (10, 5) size=(4, 2); spline (0, 0) (5, 8) (10, 0); };",
        ] {
            assert_eq!(parse_subset(source), crate::parse::parse(source));
        }
    }

    #[test]
    fn compiles_paths_blocks_the_same_as_the_current_parser() {
        let source = "rect (0, 0) (270, 100) fill=bg;\npaths fill=text@0.3 { rect (20, 20) (100, 80); circle (100, 50) r=30; ellipse (180, 50) size=(30, 20); spline (140, 20) (150, 80) (160, 20); };\nrect (150, 20) (230, 80) fill=text@0.3;\ncircle (230, 50) r=30 fill=text@0.3;";
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
    }

    #[test]
    fn compiles_expanded_edges_the_same_as_the_current_parser() {
        let source = "rect (0, 0) (20, 20) name=a;\nrect (80, 0) (100, 20) name=b;\nrect (40, 60) (60, 80) name=c;\nedges (a.east) stroke=accent { (b.west) arrow=end; (c.south) angle=45 arrow=start; }";
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
    }

    #[test]
    fn compiles_relative_edges_the_same_as_the_current_parser() {
        let source = "rect (0, 0) (20, 20) name=a;\nedges (a.east) stroke=accent { +(10, 0) arrow=end; ++(0, 20) angle=45 arrow=start; }";
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
    }

    #[test]
    fn compiles_rows_with_text_and_math_the_same_as_the_current_parser() {
        let source = "row (10, 50) gap=8 { \"半径\"; math \"r\"; \"是 5\"; }";
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
    }

    #[test]
    fn parses_and_compiles_text_and_math_statements() {
        let source = "text (10, 20) \"A label\" size=12 color=accent anchor=center;\nmath (30, 40) \"x^2\" size=14 color=warm;\ntext (10, 50) 0.083333 decimals=2;\ntext (10, 30) 1 decimals=0 pad=2 prefix=\"L\";\nmath (10, 10) 3.14159 decimals=2;\ntext (0, 0) 1267650600228229401496703205376 format=tally;\ntext (0, 10) -1267650600228229401496703205376 format=tally;\ntext (0, 0) size=300 \"WWWWWWWWWW\";\nmath (0, 10) color=warm \"z\" size=12;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        let large_finite_size =
            "text (0, 0) size=300000000000000000000000000000000000000 \"WWWWWWWWWW\";";
        assert_eq!(
            parse_subset(large_finite_size),
            crate::parse::parse(large_finite_size)
        );
    }

    #[test]
    fn rejects_empty_or_non_text_row_pieces() {
        for source in [
            "row (0, 0) { }",
            "row (0, 0) { (1, 2); }",
            "row (0, 0) { math; }",
            "row (0, 0) { \"unclosed; }",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn rejects_numbers_without_an_integer_part_like_the_current_parser() {
        let source = "text (0, 0) .5;";
        assert!(parse_subset(source).is_err());
        assert!(crate::parse::parse(source).is_err());
    }

    #[test]
    fn rejects_numbers_outside_the_legacy_drawable_range() {
        for sign in ["", "-"] {
            let source = format!("text (0, 0) {sign}{} format=tally;", "9".repeat(50));
            assert!(parse_subset(&source).is_err(), "{source}");
            assert!(crate::parse::parse(&source).is_err(), "{source}");
        }
    }

    #[test]
    fn oversized_but_finite_f32_text_size_matches_the_old_parser() {
        let source = "bbox (0, 0) (100, 100); text (0, 0) size=300000000000000000000000000000000000000 \"WWWWWWWWWW\";";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
    }

    #[test]
    fn value_colors_and_number_lists_match_the_current_parser() {
        for source in [
            "rect (0, 0) (80, 40) fill=#ff0000 stroke=#00aabbcc;",
            "rect (0, 0) (80, 40) fill=#ff0000..#0000ff;",
            "line (0, 0) (10, 10) corner=(1, 2, 3);",
        ] {
            assert_eq!(parse_subset(source), crate::parse::parse(source));
        }
        for source in [
            "rect (0, 0) (80, 40) fill=#12345;",
            "rect (0, 0) (80, 40) fill=#1234567;",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn nested_key_groups_and_mark_options_match_the_current_parser() {
        for source in [
            "line (0, 0) (30, 20) label={color=warm pin={fill=paper}};",
            "line (0, 0) (30, 20) label=[color=warm]north:\"A\";",
            "circle (0, 0) r=20 label=[#ff0000]east:\"X\" stroke=none;",
        ] {
            assert_eq!(parse_subset(source), crate::parse::parse(source));
        }
        let source = "rect (0, 0) (80, 40) label=[color=warm]north:\"A\";";
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        let source = "line (0, 0) (30, 20) label={color=warm pin={fill=paper};";
        assert!(parse_subset(source).is_err());
        assert!(crate::parse::parse(source).is_err());
        for source in [
            "circle (0, 0) r=20 label={angle}:\"x\";",
            "circle (0, 0) r=20 label={equivalent}:\"x\";",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn text_and_math_reject_opacity_keys() {
        for source in [
            "math (0, 0) \"x\" opacity=0.5;",
            "text (0, 0) \"x\" opacity=0;",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn parses_styles_and_layers_like_the_current_parser() {
        let source = "style outline = stroke=warm width=2;\nrect (0, 0) (40, 40) style=outline fill=paper;\nlayer 1;\nrect (40, 0) (80, 40) style=outline fill=paper;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        for source in ["layer -1;", "layer 1.5;"] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn parses_grid_and_point_statements_like_the_current_parser() {
        let source = "grid (0, 0) (120, 90) step=30 stroke=border;\npoint (60, 60) name=a dot fill=warm;\npoint (90, 30) name=b;\nline (a) (b) stroke=accent;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        for source in [
            "grid (0, 0) (120, 90) stroke=border;",
            "grid (0, 0) (120, 90) (30, 30) step=30;",
            "grid (0, 0) (120, 90) step=warm;",
            "point (10, 10) dot;",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn parses_cubic_curves_like_the_current_parser() {
        let source = "curve (16, 24) (16, 130) (104, 130) (104, 24) stroke=accent width=2;\ncurve (0, 0) (20, 30) (40, 30) (60, 0) (80, -30) (100, -30) (120, 0) stroke=warm;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        for source in [
            "curve (0, 0) (10, 0) (10, 10);",
            "curve (0, 0) (10, 0) (10, 10) (20, 0) (20, 10);",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn parses_bends_like_the_current_parser() {
        let source = "bend (20, 45) (220, 45) angle=45 stroke=text width=2;\nbend (20, 45) (220, 45) out=45 in=-135 stroke=accent width=2;\nbend (16, 32) (90, 32) angle=45 outloose=2.2 inloose=0.2 stroke=accent width=2;\nbend (130, 32) (224, 32) angle=45 looseness=0.12 mindist=22 stroke=warm width=2;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        for source in [
            "bend (0, 0) (10, 0) angle=30 out=45;",
            "bend (0, 0) (10, 0) looseness=-1;",
            "bend (0, 0) angle=30;",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn parses_parabolas_and_braces_like_the_current_parser() {
        let source = "parabola (16, 20) (76, 56) stroke=text width=2;\nparabola (96, 20) (156, 20) height=42 stroke=accent;\nparabola (176, 20) (236, 56) apex=(200, 70) stroke=warm;\nbrace (20, 32) (110, 32) amp=18 stroke=accent;\nbrace (130, 32) (220, 32) amp=18 aspect=0.35 mirror stroke=warm;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        for source in [
            "parabola (0, 0) (10, 0) apex=(5, 5) height=2;",
            "parabola (0, 0) (10, 0) bendpos=1.5;",
            "brace (0, 0) (10, 0) amp=0;",
            "brace (0, 0) (10, 0) aspect=2;",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn parses_arcs_and_wedges_like_the_current_parser() {
        let source = "arc center=(72, 45) r=34 from=0 to=90 width=5 stroke=accent;\narc center=(176, 45) r=34 from=0 to=-90 width=5 stroke=hot;\nwedge center=(120, 60) inner=18 outer=30 from=200 to=290 fill=hot opacity=0.85;\nwedge center=(120, 60) inner=34 outer=38 from=0 to=270 stroke=text_dim width=1;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        for source in [
            "arc r=0 from=0 to=90;",
            "arc r=10 from=0;",
            "wedge center=(0, 0) inner=-1 outer=3 from=0 to=90;",
            "wedge center=(0, 0) inner=3 outer=3 from=0 to=90;",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn parses_picture_frame_statements_like_the_current_parser() {
        let source = "bbox (0, 0) (80, 60);\nrect (0, 0) (80, 60) name=window fill=paper;\nclip (window);\nrect (-10, -10) (90, 70) fill=accent;\ntrim left=0 right=80;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        for source in ["bbox (0, 0);", "clip (0, 0);", "trim;", "trim middle=20;"] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn parses_intersections_and_trees_like_the_current_parser() {
        let source = "circle (0, 0) r=20 name=a;\ncircle (20, 0) r=20 name=b;\nmeet (a) (b) take=above name=c;\ntree (120, 40) \"(A:1,B:1);\" depth=80 color=accent;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        for source in [
            "meet (a) (b) take=above;",
            "meet (a) (b) take=north name=c;",
            "meet (a) (b) name;",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn aside_coordinates_use_spacing_and_group_scope_like_the_current_parser() {
        let source = "circle (100, 100) r=20 name=a;\nspacing 90, 30;\ncircle (a.center below right) r=5 name=b;\ngroup { spacing 40; circle (a.center above) r=5 name=c; }\ncircle (a.center below) r=5 name=d;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
    }

    #[test]
    fn parses_shift_turn_interpolation_and_projection_coordinates() {
        let source = "point (0, 0) name=a;\npoint (100, 0) name=b;\npoint (50, 40) name=c;\nline (a ! 0.5 ! b) (a ! 1cm ! b) (a ! 1cm ! 90: b) stroke=accent;\nline (b ! (c) ! (a)) (c) stroke=warm;\nline (0, 0) (20, 0) (turn 45: 20) (turn 1, 1) stroke=text;\npoint ([shift=(10, 0)] 0, 0) name=s;\npoint ([xshift=10] 0, 0) name=x;\npoint ([yshift=10] 0, 0) name=y;";
        assert_eq!(parse_subset(source), crate::parse::parse(source));
        let current = crate::compile(source).unwrap();
        let experimental =
            crate::compile_with_parser_experiment(source, &crate::Vars::new()).unwrap();
        assert_eq!(
            crate::svg::to_svg(&experimental),
            crate::svg::to_svg(&current)
        );
        for source in [
            "point (30: -2) name=p;",
            "point ([shift=(1, 0), xshift=2] 0, 0) name=p;",
            "point ([scale=2] 0, 0) name=p;",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn rejects_invalid_aside_distances_like_the_current_parser() {
        for source in [
            "circle (a below 10, 20) r=2;",
            "circle (a below -10) r=2;",
            "circle (a above below) r=2;",
            "circle (0, 0) r-20 text=\"x\";",
        ] {
            assert!(parse_subset(source).is_err(), "{source}");
            assert!(crate::parse::parse(source).is_err(), "{source}");
        }
    }

    #[test]
    fn single_punctuation_edits_match_the_current_parser_acceptance() {
        let valid = [
            "line (0, 0) (40, 30) stroke=blue width=2;",
            "rect fit (a) (b) pad=2 stroke=accent;",
            "circle (30:40) r=12 fill=#ff000080;",
            "group rotate=15 { line (0, 0) (10, 20); }",
            "paths fill=text { rect (0, 0) (20, 10); circle (10, 5) r=3; }",
            "edges (a.east) { (b.west) arrow=end; ++(10, 0) angle=45; }",
            "row (10, 50) gap=8 { \"radius\"; math \"r\"; }",
            "row (0, 0) size=0 gap=100 { \"a\" \"b\"; }",
            "spacing 30 layer 1;",
            "layer 1",
            "line (a ! 0.5 ! b) (frame.west -| 20, 40) label=[color=warm]north:\"A\";",
            "line (0, 0) (10, 0) opacity0.5 prelength8.44;",
            "style outline = stroke=warm width=2;",
            "grid (0, 0) (120, 90) step=30 stroke=border;",
        ];
        let punctuation = [
            ';', '{', '}', '(', ')', '[', ']', ',', '=', '+', '-', '|', '#', ':',
        ];
        let mut mismatches = Vec::new();

        for source in valid {
            for (at, ch) in source.char_indices() {
                if !punctuation.contains(&ch) {
                    continue;
                }
                let mut edited = source.to_owned();
                edited.remove(at);
                compare_acceptance(source, &edited, &mut mismatches);

                for replacement in punctuation {
                    if replacement == ch {
                        continue;
                    }
                    let mut edited = source.to_owned();
                    edited
                        .replace_range(at..at + ch.len_utf8(), &replacement.to_string());
                    compare_acceptance(source, &edited, &mut mismatches);
                }
            }
        }

        assert!(
            mismatches.is_empty(),
            "parser acceptance mismatches:\n{}",
            mismatches.join("\n")
        );
    }

    #[test]
    #[ignore = "long differential audit over Rust test source literals"]
    fn reports_test_source_literal_punctuation_differences() {
        const PUNCTUATION: &[char] = &[
            ';', '{', '}', '(', ')', '[', ']', ',', '=', '+', '-', '|', '#', '.', ':',
        ];
        let mut sources = Vec::new();
        collect_hxs_literals(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"),
            &mut sources,
        );
        sources.sort();
        sources.dedup();

        let mut checked = 0usize;
        let mut baseline_differences = Vec::new();
        let mut mutation_sources = Vec::new();
        for source in sources {
            let old = crate::parse::parse(&source);
            let new = parse_subset(&source);
            match (old, new) {
                (Ok(old), Ok(new)) => {
                    checked += 1;
                    if old != new {
                        baseline_differences
                            .push(format!("AST differs: {}", short_source(&source)));
                    }
                    mutation_sources.push(source);
                }
                (Err(_), Ok(_)) => baseline_differences
                    .push(format!("old parser rejects: {}", short_source(&source))),
                (Ok(_), Err(_)) => baseline_differences
                    .push(format!("Chumsky rejects: {}", short_source(&source))),
                (Err(_), Err(_)) => continue,
            }
        }
        assert!(checked > 0, "no shared parser input literals were found");
        assert!(
            baseline_differences.is_empty(),
            "raw test-source inputs differ before mutation:\n{}",
            baseline_differences.join("\n")
        );

        let mut mismatches = Vec::new();
        'sources: for source in mutation_sources {
            for (at, ch) in source.char_indices() {
                if !PUNCTUATION.contains(&ch) {
                    continue;
                }
                let mut edited = source.clone();
                edited.remove(at);
                compare_acceptance(&source, &edited, &mut mismatches);
                for replacement in PUNCTUATION {
                    if *replacement == ch {
                        continue;
                    }
                    let mut edited = source.clone();
                    edited
                        .replace_range(at..at + ch.len_utf8(), &replacement.to_string());
                    compare_acceptance(&source, &edited, &mut mismatches);
                }
                if mismatches.len() >= 30 {
                    break 'sources;
                }
            }
        }
        println!(
            "Checked {checked} shared source literals; found {} baseline AST/acceptance differences and {} punctuation-mutant differences.",
            baseline_differences.len(),
            mismatches.len(),
        );
        let both_reject = mismatches
            .iter()
            .filter(|difference| difference.contains("both compile routes reject"))
            .count();
        let same_svg = mismatches
            .iter()
            .filter(|difference| difference.contains("both compile to the same SVG"))
            .count();
        let different_svg = mismatches
            .iter()
            .filter(|difference| difference.contains("both compile to different SVGs"))
            .count();
        let legacy_only = mismatches
            .iter()
            .filter(|difference| difference.contains("legacy compiles, Chumsky rejects"))
            .count();
        let chumsky_only = mismatches
            .iter()
            .filter(|difference| difference.contains("Chumsky compiles, legacy rejects"))
            .count();
        println!(
            "Complete compile outcomes for parser-different mutants: both reject={both_reject}, same SVG={same_svg}, different SVG={different_svg}, legacy-only={legacy_only}, Chumsky-only={chumsky_only}."
        );
        assert_eq!(
            both_reject + same_svg,
            mismatches.len(),
            "punctuation mutants changed complete compile behavior"
        );
        for difference in baseline_differences.iter().take(30) {
            println!("- {difference}");
        }
        for mismatch in mismatches.iter().take(30) {
            println!("- {mismatch}");
        }
    }

    fn short_source(source: &str) -> String {
        let compact = source.split_whitespace().collect::<Vec<_>>().join(" ");
        if compact.chars().count() <= 180 {
            compact
        } else {
            format!("{}…", compact.chars().take(180).collect::<String>())
        }
    }

    fn collect_hxs_literals(path: &std::path::Path, output: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_hxs_literals(&path, output);
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "rs") {
                continue;
            }
            let Ok(source) = std::fs::read_to_string(path) else {
                continue;
            };
            output.extend(rust_string_literals(&source));
        }
    }

    fn rust_string_literals(source: &str) -> Vec<String> {
        let chars: Vec<char> = source.chars().collect();
        let mut found = Vec::new();
        let mut at = 0;
        while at < chars.len() {
            let raw_start = if chars[at] == 'r' {
                let mut quote = at + 1;
                while chars.get(quote) == Some(&'#') {
                    quote += 1;
                }
                (chars.get(quote) == Some(&'"')).then_some((quote, quote - at - 1))
            } else {
                None
            };
            if let Some((quote, hashes)) = raw_start {
                let content_start = quote + 1;
                let mut end = content_start;
                while end < chars.len() {
                    if chars[end] == '"'
                        && (0..hashes)
                            .all(|offset| chars.get(end + 1 + offset) == Some(&'#'))
                    {
                        break;
                    }
                    end += 1;
                }
                if end < chars.len() {
                    found.push(chars[content_start..end].iter().collect());
                    at = end + hashes + 1;
                } else {
                    break;
                }
                continue;
            }
            if chars[at] != '"' {
                at += 1;
                continue;
            }
            at += 1;
            let mut value = String::new();
            while at < chars.len() {
                let ch = chars[at];
                at += 1;
                match ch {
                    '"' => break,
                    '\\' if at < chars.len() => {
                        let escaped = chars[at];
                        at += 1;
                        value.push(match escaped {
                            'n' => '\n',
                            'r' => '\r',
                            't' => '\t',
                            '0' => '\0',
                            other => other,
                        });
                    }
                    _ => value.push(ch),
                }
            }
            found.push(value);
        }
        found
    }

    fn compare_acceptance(seed: &str, edited: &str, mismatches: &mut Vec<String>) {
        let current = crate::parse::parse(edited);
        let experimental = parse_subset(edited);
        match (current, experimental) {
            (Ok(current), Ok(experimental)) if current != experimental => {
                mismatches.push(format!(
                    "AST differs for `{}` (seed `{}`); compile routes: {}",
                    short_source(edited),
                    short_source(seed),
                    compile_route_difference(edited)
                ));
            }
            (Err(_), Ok(_)) => mismatches.push(format!(
                "Old parser rejects and Chumsky accepts `{}` (seed `{}`); compile routes: {}",
                short_source(edited),
                short_source(seed),
                compile_route_difference(edited)
            )),
            (Ok(_), Err(_)) => mismatches.push(format!(
                "Old parser accepts and Chumsky rejects `{}` (seed `{}`); compile routes: {}",
                short_source(edited),
                short_source(seed),
                compile_route_difference(edited)
            )),
            (Err(_), Err(_)) | (Ok(_), Ok(_)) => {}
        }
    }

    fn compile_route_difference(source: &str) -> String {
        let vars = crate::Vars::new();
        let current = crate::compile_with(source, &vars);
        let experimental = crate::compile_with_parser_experiment(source, &vars);
        match (current, experimental) {
            (Ok(current), Ok(experimental)) => {
                if crate::svg::to_svg(&current) == crate::svg::to_svg(&experimental) {
                    "both compile to the same SVG".to_owned()
                } else {
                    "both compile to different SVGs".to_owned()
                }
            }
            (Ok(_), Err(errors)) => format!(
                "legacy compiles, Chumsky rejects: {}",
                errors
                    .first()
                    .map_or("unknown error", |error| error.msg.as_str())
            ),
            (Err(errors), Ok(_)) => format!(
                "Chumsky compiles, legacy rejects: {}",
                errors
                    .first()
                    .map_or("unknown error", |error| error.msg.as_str())
            ),
            (Err(_), Err(_)) => "both compile routes reject".to_owned(),
        }
    }
}
