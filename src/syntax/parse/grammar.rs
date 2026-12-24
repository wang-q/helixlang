//! Chumsky combinators for a complete drawing.
use super::{
    DEFAULT_SPACING, ParseError,
    diagnostic::{self, SourceIndex},
    drawing::{Drawing, Stage},
    eval::{self, Fault},
    project, slots,
    spacing::resolve_spacing,
    svg_path, tokens,
};
use crate::ast::{Coord, Key, Leg, Op, RowPiece, Step, Stmt, Value, Walk};
use crate::expr::Value as ExprValue;
use chumsky::{input::InputRef, prelude::*};

// Chumsky runs try_map in both check and emit mode. The shape of a
// statement depends on its syntax, but converting its values and building
// geometry belongs to emission only. Keep token guards in both modes.
trait Build<'s, T>: Parser<'s, &'s str, T, ParseError<'s>> + Sized + 's {
    fn build_with<U: 's>(
        self,
        check: bool,
        f: impl Fn(
            T,
            &mut chumsky::input::MapExtra<'s, '_, &'s str, ParseError<'s>>,
        ) -> Result<U, Rich<'s, char>>
        + 's,
    ) -> Boxed<'s, 's, &'s str, U, ParseError<'s>>
    where
        T: 's,
    {
        if check {
            self.map(|_| unreachable!("syntax checks produce no AST"))
                .boxed()
        } else {
            self.try_map_with(f).boxed()
        }
    }

    fn build<U: 's>(
        self,
        check: bool,
        f: impl Fn(T, SimpleSpan) -> Result<U, Rich<'s, char>> + 's,
    ) -> Boxed<'s, 's, &'s str, U, ParseError<'s>>
    where
        T: 's,
    {
        self.build_with(check, move |value, extra| f(value, extra.span()))
    }
}

impl<'s, T, P: Parser<'s, &'s str, T, ParseError<'s>> + 's> Build<'s, T> for P {}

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

enum TextPart {
    Body(ExprValue),
    Key(Key),
}

fn keep_first_keys(keys: &mut Vec<Key>, names: &[&str]) {
    // Consume the first occurrence of these keys before the compiler sees the AST.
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

/// Keep the grammar's value conversions and the parser mode in sync.
pub(super) fn parse(
    drawing: &Drawing,
    state: &mut extra::SimpleState<SourceIndex>,
) -> (Option<Vec<Stmt>>, Vec<Fault>) {
    let parser = grammar(drawing);
    let (output, errors) = if drawing.stage == Stage::Run {
        parser
            .parse_with_state(&drawing.text, state)
            .into_output_errors()
    } else {
        let (_, errors) = parser
            .check_with_state(&drawing.text, state)
            .into_output_errors();
        (None, errors)
    };
    let faults = errors
        .iter()
        .map(|error| diagnostic::fault(error, drawing, state))
        .collect();
    (output, faults)
}

fn grammar<'src>(
    drawing: &'src Drawing<'src>,
) -> impl Parser<'src, &'src str, Vec<Stmt>, ParseError<'src>> {
    let check = drawing.stage != Stage::Run;
    let space = choice((
        any().filter(|c: &char| c.is_whitespace()).ignored(),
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
    let ident = ident_base
        .filter(|word| {
            !matches!(word.as_str(), "null" | "true" | "false" | "Inf" | "NaN")
        })
        .then(opacity.or_not())
        .map(|(word, opacity): (String, Option<&str>)| {
            format!(
                "{word}{}{}",
                if opacity.is_some() { "@" } else { "" },
                opacity.unwrap_or_default()
            )
        })
        .try_map_with(
            |name: String,
             extra: &mut chumsky::input::MapExtra<
                '_,
                '_,
                &'src str,
                ParseError<'src>,
            >| {
                let span = extra.span();
                if extra
                    .state()
                    .slots_at(span.start)
                    .any(|(len, _)| *len > name.len())
                {
                    return Err(
                    <Rich<char> as chumsky::label::LabelError<&str, _>>::expected_found(
                        ["expression"],
                        name.chars().next().map(Into::into),
                        span,
                    ),
                );
                }
                Ok(name)
            },
        )
        .boxed();
    let statement_guard = |word: &'static str| {
        ident
            .clone()
            .filter(move |actual| actual == word)
            .rewind()
            .ignored()
            .padded_by(space)
            .boxed()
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
    let expression = slots::expression(drawing, slots::Site::Value);
    let point_expression = slots::expression(drawing, slots::Site::Point);
    let numeric = |site| {
        slots::expression(drawing, site)
            .build(check, |v, span| {
                eval::number(&v).map_err(|msg| Rich::custom(span, msg))
            })
            .padded_by(space)
            .boxed()
    };
    let number = numeric(slots::Site::Value);
    let component = numeric(slots::Site::Component);
    let shift_opener = just('[')
        .try_map(move |_, span: SimpleSpan| {
            let offset = drawing.original(span.start);
            let i = drawing.tokens.partition_point(|t| t.start <= offset);
            if drawing
                .tokens
                .get(i)
                .is_some_and(|t| super::tokens::name(t.word))
                && drawing.tokens.get(i + 1).is_some_and(|t| t.word == "=")
            {
                Ok('[')
            } else {
                Err(
                    <Rich<char> as chumsky::label::LabelError<&str, _>>::expected_found(
                        ["shift option"],
                        Some('['.into()),
                        span,
                    ),
                )
            }
        })
        .boxed();
    let coord = recursive(|coord| {
        let coordinates = component
            .clone()
            .then(one_of(",:").padded_by(space))
            .then(number.clone())
            .build(check, |((first, separator), second), span| {
                if separator == ',' {
                    return Ok(Coord::Abs(first as f32, second as f32));
                }
                if second < 0.0 {
                    return Err(Rich::custom(
                        span,
                        "Polar radius cannot be negative. To reverse direction, \
                         add 180 degrees to the angle and use a positive radius.",
                    ));
                }
                Ok(Coord::Polar {
                    angle: first as f32,
                    radius: second as f32,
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
            .build_with(check, |(((name, first_word), second_word), written), extra| {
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
                let (dist, inherited) = match written {
                    Some((distance, None)) => (Walk::Along(distance as f32), false),
                    Some((distance, Some(other))) if dir.0 != 0 && dir.1 != 0 => {
                        (Walk::Axes(distance as f32, other as f32), false)
                    }
                    Some(_) => {
                        return Err(Rich::custom(
                            extra.span(),
                            "A single direction uses one axis and cannot take a pair of distances.",
                        ));
                    }
                    // Filled from the active `spacing` by `resolve_spacing`.
                    None => (Walk::Along(0.0), true),
                };
                let (base, anchor) = match name.split_once('.') {
                    Some((base, anchor)) => (base.to_owned(), Some(anchor.to_owned())),
                    None => (name, None),
                };
                let (x, y) = dist.pair();
                if !inherited && (x < 0.0 || y < 0.0) {
                    return Err(Rich::custom(extra.span(), "Relative placement distance cannot be negative."));
                }
                Ok(Coord::Aside {
                    base,
                    anchor,
                    dir,
                    dist,
                    inherited,
                })
            })
            .boxed();
        let anchor = ident
            .clone()
            .then_ignore(just('.'))
            .then(anchor_component)
            .map(|(name, anchor)| Coord::Anchor { name, anchor });
        let turn = ident.clone().filter(|word| word == "turn")
            .padded_by(space)
            .ignore_then(coordinates.clone())
            .map(|step| Coord::Turn {
                step: Box::new(step),
            });
        let named_value = slots::expression(drawing, slots::Site::Component).build(check, |v, span| {
            match v {
                crate::expr::Value::Text(text) if !text.is_empty() => Ok(Coord::Named(text.to_string())),
                _ => Err(Rich::custom(span, "Expected a point name")),
            }
        });
        let atom = choice((
            turn,
            coordinates,
            on_path,
            aside,
            anchor,
            ident.clone().map(Coord::Named),
            named_value,
        )).boxed();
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
        .delimited_by(shift_opener.clone().padded_by(space), just(']').padded_by(space))
        .build_with(check, |mut moves, extra| {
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
        let offset = just('+')
            .padded_by(space)
            .ignore_then(
                number.clone()
                    .then_ignore(just(',').padded_by(space))
                    .then(number.clone())
                    .delimited_by(just('(').padded_by(space), just(')').padded_by(space)),
            )
            .map(|(dx, dy)| Op::Offset(dx as f32, dy as f32));
        let across = just("-|")
            .padded_by(space)
            .ignore_then(atom.clone())
            .map(Op::Across);
        let down = just("|-")
            .padded_by(space)
            .ignore_then(atom.clone())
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
                component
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
    .delimited_by(slots::coord_opener(drawing).padded_by(space), just(')').padded_by(space))
    .boxed();
    let point = point_expression
        .clone()
        .build(check, |v, span| {
            slots::point(&v).map_err(|msg| Rich::custom(span, msg))
        })
        .padded_by(space)
        .boxed();
    let drawing_coord = coord.clone();
    let coord = point.or(coord).boxed();
    let relative_coord = choice((just("++").to(true), just('+').to(false)))
        .then(coord.clone())
        .map(|(advance, step)| Coord::Rel {
            step: Box::new(step),
            advance,
        })
        .boxed();
    let coord_or_relative = choice((relative_coord.clone(), coord.clone())).boxed();
    let failed_item = custom(
        move |input: &mut InputRef<'src, '_, &'src str, ParseError<'src>>| {
            let byte = input.span_since(&input.cursor()).start;
            for _ in drawing.recovery_prefix(byte).chars() {
                input.skip();
            }
            Ok(())
        },
    )
    .then_ignore(just(';'))
    .padded_by(space)
    .boxed();
    let quoted = expression
        .clone()
        .build(check, |v, span| match v {
            crate::expr::Value::Text(text) => Ok(text.to_string()),
            _ => Err(Rich::custom(
                span,
                format!("Expected text, got {}", v.type_name()),
            )),
        })
        .boxed();
    let computed = expression
        .clone()
        .build(check, move |value, span: SimpleSpan| {
            slots::key_value(value, drawing, span.start)
                .map_err(|msg| Rich::custom(span, msg))
        })
        .boxed();
    let color = just('#')
        .ignore_then(
            one_of("0123456789abcdefABCDEF")
                .repeated()
                .at_least(6)
                .at_most(8)
                .to_slice(),
        )
        .try_map_with(|digits: &str, extra| {
            crate::ast::parse_hex(digits)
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
    let text_body = expression
        .clone()
        .build(check, |v, span| match v {
            ExprValue::Text(_) | ExprValue::Int(_) => Ok(v),
            ExprValue::Float(n) if n.is_finite() => Ok(v),
            _ => Err(Rich::custom(
                span,
                format!("Expected text or a finite number, got {}", v.type_name()),
            )),
        })
        .padded_by(space)
        .boxed();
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
            .map_with(|((name, start), value), extra| {
                let (line, col) = extra.state().position(start);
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
                let byte = extra.span().start;
                let (line, col) = extra.state().position(byte);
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
            .delimited_by(
                slots::key_opener(drawing, '{').padded_by(space),
                just('}').padded_by(space),
            )
            .map(Value::Keys)
            .boxed();
        let opts = nested_keys
            .delimited_by(
                slots::key_opener(drawing, '[').padded_by(space),
                just(']').padded_by(space),
            )
            .then(value.clone())
            .map(|(keys, value)| Value::Opts(keys, Box::new(value)))
            .boxed();
        let numeric_pair = computed
            .clone()
            .then_ignore(just(',').padded_by(space))
            .then(number.clone())
            .build(check, |(first, second), span| match first {
                Value::Num(first) => Ok(Value::Pair(first as f32, second as f32)),
                _ => Err(Rich::custom(span, "Expected a pair of numbers")),
            });
        let scalar = choice((
            list.clone(),
            numeric_pair,
            color,
            computed.clone(),
            drawing_coord.clone().map(Value::Coord),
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
        .map_with(|((name, start), value), extra| {
            let (line, col) = extra.state().position(start);
            Key {
                name,
                value,
                line,
                col,
            }
        });
    let color_key = color.map_with(|value, extra| {
        let byte = extra.span().start;
        let (line, col) = extra.state().position(byte);
        Key {
            name: "__color".to_owned(),
            value: Some(value),
            line,
            col,
        }
    });
    let key = choice((named_key, color_key)).padded_by(space).boxed();
    let shape_parts = choice((
        coord_or_relative.clone().map(LinePart::Coord),
        key.clone().map(LinePart::Key),
    ))
    .repeated()
    .collect::<Vec<_>>()
    .boxed();
    let path_leg = choice((
        ident
            .clone()
            .filter(|name| {
                matches!(
                    name.as_str(),
                    "hv" | "vh" | "sine" | "cosine" | "sin" | "cos"
                )
            })
            .map_with(|name, extra| (name, extra.span().start))
            .filter(move |(name, byte)| {
                let at = drawing.original(*byte);
                let open = drawing.tokens.partition_point(|t| t.start <= at);
                !matches!(name.as_str(), "sin" | "cos")
                    || !tokens::continues_call(&drawing.tokens, open)
            })
            .map(|(name, _)| match name.as_str() {
                "sine" | "sin" => Leg::Sin,
                "cosine" | "cos" => Leg::Cos,
                "hv" => Leg::Across,
                "vh" => Leg::Down,
                _ => unreachable!(),
            }),
        just("-|").padded_by(space).to(Leg::Across),
        just("|-").padded_by(space).to(Leg::Down),
    ))
    .padded_by(space);

    let point_array = point_expression
        .build(check, |value, span| {
            slots::points(value).map_err(|msg| Rich::custom(span, msg))
        })
        .padded_by(space)
        .boxed();
    let curve_group = choice((
        relative_coord.clone().map(|c| vec![c]),
        point_array.clone(),
        drawing_coord.clone().map(|c| vec![c]),
    ));
    let curve_points = curve_group
        .clone()
        .foldl(curve_group.repeated(), |mut pts, more| {
            pts.extend(more);
            pts
        })
        .boxed();
    let line_points =
        point_array.map(|pts| pts.into_iter().map(LinePart::Coord).collect::<Vec<_>>());
    let statement = recursive(|statement| {
        let line_stmt = statement_word("line")
            .ignore_then(
                choice((
                    relative_coord.clone().map(|c| vec![LinePart::Coord(c)]),
                    path_leg.map(|leg| vec![LinePart::Leg(leg)]),
                    line_points.clone(),
                    drawing_coord.clone().map(|c| vec![LinePart::Coord(c)]),
                    key.clone().map(|key| vec![LinePart::Key(key)]),
                ))
                .repeated()
                .at_least(1)
                .collect::<Vec<_>>(),
            )
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |parts, extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                let mut pts = Vec::new();
                let mut steps = Vec::new();
                let mut keys = Vec::new();
                let mut next = Leg::Line;
                let mut step_was_set = false;
                for part in parts.into_iter().flatten() {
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
            .build_with(check, |parts, extra| {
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
                let line = extra.state().position(byte).0;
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
            .build_with(check, |parts, extra| {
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
                let line = extra.state().position(byte).0;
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
            .build_with(check, |parts, extra| {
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
                let line = extra.state().position(byte).0;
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
            .ignore_then(curve_points.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |(pts, mut keys), extra| {
                if pts.len() < 2 {
                    return Err(Rich::custom(
                        extra.span(),
                        format!(
                            "`spline` requires at least two coordinates; found {}.",
                            pts.len()
                        ),
                    ));
                }
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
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
            .ignore_then(curve_points.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |(pts, keys), extra| {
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
                let line = extra.state().position(byte).0;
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
            .build_with(check, |(coords, mut keys), extra| {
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
                let line = extra.state().position(byte).0;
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
            .build_with(check, |(coords, mut keys), extra| {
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
                let line = extra.state().position(byte).0;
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
            .build_with(check, |(coords, mut keys), extra| {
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
                let line = extra.state().position(byte).0;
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
            .build_with(check, |mut keys, extra| {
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
                let line = extra.state().position(byte).0;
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
            .build_with(check, |mut keys, extra| {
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
                let line = extra.state().position(byte).0;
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
            .build_with(check, |coords, extra| {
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
                let line = extra.state().position(byte).0;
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
            .build_with(check, |coord, extra| {
                let Coord::Named(name) = coord else {
                    return Err(Rich::custom(
                        extra.span(),
                        "`clip` requires the name of a shape or path.",
                    ));
                };
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                Ok(vec![Stmt::Clip { name, line }])
            })
            .boxed();
        let trim_stmt = statement_word("trim")
            .ignore_then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |mut keys, extra| {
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
                let line = extra.state().position(byte).0;
                Ok(vec![Stmt::Trim { left, right, line }])
            })
            .boxed();
        let meet_stmt = statement_word("meet")
            .ignore_then(coord_or_relative.clone())
            .then(coord_or_relative.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |((a, b), mut keys), extra| {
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
                let line = extra.state().position(byte).0;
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
            .then(quoted.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .map_with(|((at, newick), keys), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Tree {
                    at,
                    newick,
                    keys,
                    line,
                }]
            })
            .boxed();
        let piece_keys = key
            .clone()
            .repeated()
            .at_least(1)
            .collect::<Vec<_>>()
            .delimited_by(just('{').padded_by(space), just('}').padded_by(space))
            .or_not()
            .map(Option::unwrap_or_default)
            .boxed();
        let row_piece = choice((
            just(r"\\").to(RowPiece::Break),
            just("math")
                .padded_by(space)
                .ignore_then(quoted.clone().padded_by(space))
                .then(piece_keys.clone())
                .map(|(s, k)| RowPiece::Math(s, k)),
            quoted
                .clone()
                .padded_by(space)
                .then(piece_keys)
                .map(|(s, k)| RowPiece::Text(s, k)),
        ))
        .padded_by(space)
        .then_ignore(just(';').padded_by(space).repeated())
        .map(Some)
        .recover_with(via_parser(failed_item.clone().map(|_| None)));
        let row_stmt = statement_word("row")
            .ignore_then(coord_or_relative.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('{').padded_by(space))
            .then(
                row_piece
                    .repeated()
                    .collect::<Vec<_>>()
                    .then_ignore(just('}').padded_by(space))
                    .build_with(check, |pieces, extra| {
                        // A recovered piece already has a diagnostic.
                        if pieces.is_empty() {
                            Err(Rich::custom(
                                extra.span(),
                                "A `row` block requires at least one text or math piece.",
                            ))
                        } else {
                            Ok(pieces.into_iter().flatten().collect())
                        }
                    }),
            )
            .then_ignore(just(';').padded_by(space).repeated())
            .map_with(|((at, keys), pieces), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Row {
                    at,
                    pieces,
                    keys,
                    line,
                }]
            })
            .boxed();
        let spacing_stmt = statement_word("spacing")
            .ignore_then(expression.clone().padded_by(space))
            .then(
                just(',')
                    .padded_by(space)
                    .ignore_then(number.clone())
                    .or_not(),
            )
            .then_ignore(just(';').padded_by(space).or_not())
            .build_with(check, |(value, y), extra| {
                let (x, y) = match &value {
                    ExprValue::List(items) if items.len() == 2 && y.is_none() => (
                        eval::number(&items[0])
                            .map_err(|e| Rich::custom(extra.span(), e))?,
                        Some(
                            eval::number(&items[1])
                                .map_err(|e| Rich::custom(extra.span(), e))?,
                        ),
                    ),
                    _ => (
                        eval::number(&value)
                            .map_err(|e| Rich::custom(extra.span(), e))?,
                        y,
                    ),
                };
                if x < 0.0 || y.is_some_and(|y| y < 0.0) {
                    return Err(Rich::custom(
                        extra.span(),
                        "`spacing` cannot be negative.",
                    ));
                }
                let walk =
                    y.map_or(Walk::Along(x as f32), |y| Walk::Axes(x as f32, y as f32));
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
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
                let line = extra.state().position(byte).0;
                vec![Stmt::Style { name, keys, line }]
            })
            .boxed();
        let layer_stmt = statement_word("layer")
            .ignore_then(number.clone())
            .then_ignore(just(';').padded_by(space).or_not())
            .build_with(check, |n, extra| {
                if n < 0.0 || n.fract() != 0.0 || n > u32::MAX as f64 {
                    return Err(Rich::custom(
                        extra.span(),
                        "Layer number must be a nonnegative integer.",
                    ));
                }
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                Ok(vec![Stmt::Layer { n: n as u32, line }])
            })
            .boxed();
        let point_stmt = statement_word("point")
            .ignore_then(coord_or_relative.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |(at, mut keys), extra| {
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
                let line = extra.state().position(byte).0;
                Ok(vec![Stmt::Point {
                    at,
                    name: name.expect("checked above"),
                    dot,
                    keys,
                    line,
                }])
            })
            .boxed();
        let chart_stmt = statement_word("chart")
            .ignore_then(coord_or_relative.clone())
            .then(coord_or_relative.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .map_with(|((a, b), keys), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Chart { a, b, keys, line }]
            })
            .boxed();
        let grid_stmt = statement_word("grid")
            .ignore_then(coord_or_relative.clone().repeated().at_least(1).collect::<Vec<_>>())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |(coords, mut keys), extra| {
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
                let line = extra.state().position(byte).0;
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
            .then(coord_or_relative.clone())
            .then(text_parts)
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |((is_text, at), parts), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                let mut body = None;
                let mut keys = Vec::new();
                for part in parts {
                    match part {
                        TextPart::Body(part) if body.is_none() => body = Some(part),
                        TextPart::Body(part) => {
                            let mixed = matches!(body, Some(ExprValue::Text(_))) != matches!(part, ExprValue::Text(_));
                            let msg = if mixed {
                                "A text statement cannot contain both a string and a number."
                            } else {
                                "A text or math statement can contain only one string or number."
                            };
                            return Err(Rich::custom(extra.span(), msg));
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
                let body = crate::ast::printed_label(body, &mut keys)
                    .map_err(|msg| Rich::custom(extra.span(), msg))?;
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
        let word = ident_base.padded_by(space);
        let boolean_stmt = statement_word("boolean")
            .ignore_then(word)
            .then(word)
            .then(word)
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .map_with(|(((op, a), b), keys), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Boolean {
                    op,
                    a,
                    b,
                    keys,
                    line,
                }]
            })
            .boxed();
        let project_stmt = statement_word("project")
            .ignore_then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |keys, extra| {
                project::expand(keys).map_err(|msg| Rich::custom(extra.span(), msg))
            })
            .boxed();
        let usepic_stmt = statement_word("usepic")
            .ignore_then(ident_base.padded_by(space))
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |(name, keys), extra| {
                let span = extra.span();
                let line = extra.state().position(span.start).0;
                let body = extra.state().instance(&name, line).ok_or_else(|| {
                    Rich::custom(span, format!("Unknown pic `{name}`"))
                })?;
                Ok(vec![Stmt::Group { body, keys, line }])
            })
            .boxed();
        let group_stmt = statement_word("group")
            .ignore_then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('{').padded_by(space))
            .then(statement.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space).repeated())
            .then_ignore(just('}').padded_by(space))
            .then_ignore(just(';').padded_by(space).repeated())
            .map_with(|(keys, nested), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                let body = nested.into_iter().flatten().collect();
                vec![Stmt::Group { keys, body, line }]
            })
            .boxed();
        let svg_stmt = statement_word("svg")
            .ignore_then(if check {
                quoted.clone().to(Vec::new()).boxed()
            } else {
                quoted
                    .clone()
                    .validate(|data, extra, emitter| {
                        svg_path::parse(&data).unwrap_or_else(|(offset, message)| {
                            let at = extra.span().start
                                + tokens::svg_offset(extra.slice(), offset);
                            emitter.emit(Rich::custom(
                                (at..at).into(),
                                format!("SVG path: {message}"),
                            ));
                            Vec::new()
                        })
                    })
                    .boxed()
            })
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .map_with(|(subpaths, keys), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::SvgPath {
                    subpaths,
                    keys,
                    line,
                }]
            })
            .boxed();
        let paths_stmt = statement_word("paths")
            .ignore_then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('{').padded_by(space))
            .then(statement.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space).repeated())
            .then_ignore(just('}').padded_by(space))
            .then_ignore(just(';').padded_by(space).repeated())
            .build_with(check, |(keys, nested), extra| {
                if nested.is_empty() && !keys.iter().any(|k| k.name == "sides") {
                    return Err(Rich::custom(
                        extra.span(),
                        "`paths` requires at least one path inside its braces.",
                    ));
                }
                let body = nested.into_iter().flatten().collect();
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                Ok(vec![Stmt::Paths { body, keys, line }])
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
                    let line = extra.state().position(byte).0;
                    Some(EdgeArm { to, keys, line })
                })
                .recover_with(via_parser(failed_item.clone().map(|_| None)))
                .repeated()
                .collect::<Vec<_>>()
                .then_ignore(just('}').padded_by(space))
                .build_with(check, |arms, extra| {
                    if arms.is_empty() {
                        Err(Rich::custom(
                            extra.span(),
                            "An `edges` block requires at least one valid arm.",
                        ))
                    } else {
                        Ok(arms.into_iter().flatten().collect::<Vec<_>>())
                    }
                }),
            )
            .then_ignore(just(';').padded_by(space).repeated())
            .build_with(check, |((from, shared), arms), extra| {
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
        let one_statement = choice((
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
            statement_guard("grid")
                .ignore_then(grid_stmt)
                .or(statement_guard("chart").ignore_then(chart_stmt)),
            text_or_math,
            statement_guard("group")
                .ignore_then(group_stmt)
                .or(statement_guard("usepic").ignore_then(usepic_stmt))
                .or(statement_guard("project").ignore_then(project_stmt)),
            statement_guard("paths")
                .ignore_then(paths_stmt)
                .or(statement_guard("svg").ignore_then(svg_stmt))
                .or(statement_guard("boolean").ignore_then(boolean_stmt)),
            statement_guard("edges").ignore_then(edges_stmt),
        ))
        .recover_with(via_parser(failed_item.clone().map(|_| Vec::new())))
        .boxed();

        // An empty statement is just a stray `;`:
        // skip any number before the next statement. Trailing ones at the end
        // of a file or block are consumed by the callers' list ends.
        just(';')
            .padded_by(space)
            .repeated()
            .ignore_then(one_statement)
            .boxed()
    });

    let definitions = statement_guard("pic")
        .ignore_then(statement_word("pic"))
        .ignore_then(ident_base.padded_by(space))
        .then_ignore(just('{').padded_by(space))
        .then(statement.clone().repeated().collect::<Vec<_>>())
        .then_ignore(just('}').padded_by(space))
        .repeated()
        .collect::<Vec<_>>()
        .build_with(check, |defs, extra| {
            for (name, body) in defs {
                if extra.state().registered.contains_key(&name)
                    || extra
                        .state()
                        .pics
                        .insert(name.clone(), body.into_iter().flatten().collect())
                        .is_some()
                {
                    return Err(Rich::custom(
                        extra.span(),
                        format!("Repeated pic `{name}`"),
                    ));
                }
            }
            Ok(())
        });
    space
        .ignore_then(definitions)
        .ignore_then(
            statement
                .repeated()
                .collect::<Vec<_>>()
                .map(|nested| nested.into_iter().flatten().collect::<Vec<_>>()),
        )
        .then_ignore(just(';').padded_by(space).repeated())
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
