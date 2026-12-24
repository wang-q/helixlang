//! Chumsky combinators for a complete drawing.
use super::{
    DEFAULT_SPACING, ParseError,
    diagnostic::{self, SourceIndex},
    drawing::{Drawing, Stage},
    eval::{self, Fault},
    graphic, project, slots,
    spacing::resolve_spacing,
    svg_path, tokens,
};
use crate::ast::{Coord, Key, Leg, RowPiece, Stmt, Value};
use crate::expr::Value as ExprValue;
use chumsky::{input::InputRef, prelude::*};

// Chumsky runs try_map in both check and emit mode. The shape of a
// statement depends on its syntax, but converting its values and building
// geometry belongs to emission only. Keep token guards in both modes.
trait Build<'s, T>: Parser<'s, &'s str, T, ParseError<'s>> + Sized + 's {
    // Structural checks need to count a parsed item even when the item
    // itself (a coordinate or a key value) has no value yet.
    fn when_run(self, check: bool) -> Boxed<'s, 's, &'s str, Option<T>, ParseError<'s>>
    where
        T: 's,
    {
        if check {
            self.ignored().map(|()| None).boxed()
        } else {
            self.map(Some).boxed()
        }
    }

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
    Points(Option<Vec<Coord>>),
    Leg(Leg),
    Key(Key),
}

struct EdgeArm {
    to: Coord,
    keys: Vec<Key>,
    line: u32,
}

enum Argument<T> {
    Value(Option<T>),
    Key(Key),
}

// The first occurrence wins, including for keys handled before compilation.
// A present key has a source location even when we skip its value.
pub(super) fn take_key(keys: &mut Vec<Key>, name: &str) -> Option<Key> {
    let i = keys.iter().position(|k| k.name == name)?;
    let first = keys.remove(i);
    keys.retain(|k| k.name != name);
    Some(first)
}

fn declared_name<'s>(
    keys: &mut Vec<Key>,
    stmt: &str,
    span: SimpleSpan,
) -> Result<Option<String>, Rich<'s, char>> {
    let Some(key) = take_key(keys, "name") else {
        return Err(Rich::custom(span, format!("`{stmt}` requires `name=`.")));
    };
    // The key parser has already checked the text in executed statements.
    Ok(match key.value {
        Some(Value::Ident(name)) => Some(name),
        _ => None,
    })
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
    let ident = ident_base
        .filter(|word| {
            !matches!(word.as_str(), "null" | "true" | "false" | "Inf" | "NaN")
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
                    .slot_at(span.start)
                    .is_some_and(|(len, _)| *len > name.len())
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
    let expression = slots::expression(drawing);
    let number = expression
        .clone()
        .build(check, |v, span| {
            eval::number(&v).map_err(|msg| Rich::custom(span, msg))
        })
        .padded_by(space)
        .boxed();
    let coord = expression
        .clone()
        .build(check, |v, span| {
            super::coordinates::point(&v).map_err(|msg| Rich::custom(span, msg))
        })
        .padded_by(space)
        .boxed();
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
    let object_name = |message: &'static str| {
        expression
            .clone()
            .map_err(|error| match error.reason() {
                chumsky::error::RichReason::Custom(_) => error,
                _ => Rich::custom(
                    *error.span(),
                    "Invalid syntax here. Expected a quoted name or a text expression.",
                ),
            })
            .build(check, move |value, span| match value {
                ExprValue::Text(name) if !name.is_empty() => Ok(name.to_string()),
                _ => Err(Rich::custom(span, message)),
            })
            .padded_by(space)
            .boxed()
    };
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
    let text_body = expression
        .clone()
        .build(check, |v, span| {
            graphic::check_body(&v).map_err(|msg| Rich::custom(span, msg))?;
            Ok(v)
        })
        .padded_by(space)
        .boxed();
    let named_key = recursive(|nested_key| {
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
        let nested_keys = choice((nested_key.map(|(key, _)| key), nested_color_key))
            .padded_by(space)
            .repeated()
            .collect::<Vec<_>>();
        let grouped = nested_keys
            .delimited_by(
                slots::key_opener(drawing).padded_by(space),
                just('}').padded_by(space),
            )
            .map(Value::Keys)
            .boxed();
        let value = choice((
            grouped,
            color,
            computed.clone(),
            dotted_ident.clone().map(Value::Ident),
        ));
        // Once an equals sign is present, retain any error from its value.
        let equals = just('=').padded_by(space);
        dotted_ident
            .clone()
            .then(
                equals
                    .ignore_then(value.when_run(check))
                    .map(Some)
                    .or(equals.not().to(None)),
            )
            .try_map_with(move |(name, assigned), extra| {
                let span = extra.span();
                let flag = assigned.is_none();
                let value = assigned.flatten();
                // Literal colors and key groups bypass key_value. Anchor
                // declarations use arbitrary names, including option names.
                let error = match (name.as_str(), &value) {
                    ("opacity", Some(Value::Num(_))) => None,
                    ("opacity", _) => {
                        Some("`opacity=` requires a number between 0 and 1.")
                    }
                    (_, Some(Value::Ident(_))) => None,
                    _ => slots::name_requirement(&name),
                };
                if (flag || !check)
                    && let Some(message) = error
                    && slots::key_name(drawing, span.start) != "anchors"
                {
                    return Err(Rich::custom(span, message));
                }
                let (line, col) = extra.state().position(span.start);
                Ok((
                    Key {
                        name,
                        value,
                        line,
                        col,
                    },
                    flag,
                ))
            })
    })
    .boxed();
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
    let written_key = choice((named_key, color_key.map(|k| (k, false))))
        .padded_by(space)
        .boxed();
    let key = written_key.clone().map(|(key, _)| key).boxed();
    // A flag and an unevaluated assignment both lack a value. Distinguish
    // them here, in the statement that requires the assignment.
    let key_for = |stmt: &'static str| {
        written_key
            .clone()
            .try_map(move |(key, flag), span| {
                let name = key.name.as_str();
                if flag
                    && matches!(
                        (stmt, name),
                        ("circle", "r" | "text" | "math")
                            | ("arc", "center" | "r" | "from" | "to")
                            | ("wedge", "center" | "inner" | "outer" | "from" | "to")
                            | ("grid", "step")
                            | ("paths", "sides")
                            | ("trim", "left" | "right")
                    )
                {
                    return Err(Rich::custom(
                        span,
                        format!("`{name}=` requires a value."),
                    ));
                }
                if !flag
                    && name == "fit"
                    && matches!(stmt, "circle" | "rect" | "ellipse")
                {
                    return Err(Rich::custom(
                        span,
                        "`fit` is a bare flag and takes no value.",
                    ));
                }
                Ok(key)
            })
            .boxed()
    };
    let shape = |name: &'static str| {
        statement_word(name)
            .ignore_then(
                choice((
                    coord.clone().when_run(check).map(Argument::Value),
                    key_for(name).map(Argument::Key),
                ))
                .repeated()
                .collect::<Vec<_>>(),
            )
            .then_ignore(just(';').padded_by(space))
            .try_map(move |parts, span| {
                let (mut pts, mut keys) = (Vec::new(), Vec::new());
                for part in parts {
                    match part {
                        Argument::Value(coord) => pts.push(coord),
                        Argument::Key(key) => keys.push(key),
                    }
                }
                if pts.is_empty() {
                    return Err(Rich::custom(
                        span,
                        format!("`{name}` requires at least one coordinate."),
                    ));
                }
                let fit = take_key(&mut keys, "fit").is_some();
                if name == "circle" {
                    let has = |name: &str| keys.iter().any(|k| k.name == name);
                    if !fit && !has("r") && !has("through") && !has("text") && !has("math") {
                        return Err(Rich::custom(
                            span,
                            "`circle` requires `r=`, `through=`, `fit`, or a `text=` / `math=` key.",
                        ));
                    }
                    if has("r") && has("through") {
                        return Err(Rich::custom(span, "`circle` cannot use both `r=` and `through=`."));
                    }
                }
                Ok((pts.into_iter().flatten().collect::<Vec<_>>(), fit, keys))
            })
            .boxed()
    };
    let pair = |name: &'static str| {
        let keys = if name == "bbox" {
            empty().to(Vec::new()).boxed()
        } else {
            key_for(name).repeated().collect::<Vec<_>>().boxed()
        };
        statement_word(name)
            .ignore_then(coord.clone().when_run(check).repeated().collect::<Vec<_>>())
            .then(keys)
            .then_ignore(just(';').padded_by(space))
            .try_map(move |(coords, keys), span| {
                let pair: [_; 2] = coords.try_into().map_err(|coords: Vec<_>| {
                    let expected = match name {
                        "bbox" | "grid" => "corner coordinates",
                        "bend" | "parabola" => "coordinates (start and end)",
                        _ => "coordinates",
                    };
                    Rich::custom(
                        span,
                        format!(
                            "`{name}` requires two {expected}; found {}.",
                            coords.len()
                        ),
                    )
                })?;
                let has = |name: &str| keys.iter().any(|k| k.name == name);
                if name == "bend" && has("angle") && (has("out") || has("in")) {
                    return Err(Rich::custom(
                        span,
                        "`bend` accepts either `angle=` or `out=` / `in=`, not both.",
                    ));
                }
                if name == "parabola" && has("apex") && (has("bendpos") || has("height")) {
                    return Err(Rich::custom(
                        span,
                        "`parabola` cannot combine `apex=` with `bendpos=` or `height=`.",
                    ));
                }
                if name == "grid" && !has("step") {
                    return Err(Rich::custom(
                        span,
                        "`grid` requires `step=` as a number or pair: `step=40` or `step=[40,60]`.",
                    ));
                }
                Ok((pair, keys))
            })
            .map(|(pair, keys)| (pair.map(|p| p.expect("executed coordinate")), keys))
            .boxed()
    };
    let path_leg = ident
        .clone()
        .filter(|word| matches!(word.as_str(), "hv" | "vh" | "sine" | "cosine"))
        .map(|word| match word.as_str() {
            "sine" => Leg::Sin,
            "cosine" => Leg::Cos,
            "hv" => Leg::Across,
            "vh" => Leg::Down,
            _ => unreachable!(),
        })
        .padded_by(space);
    let point_array = expression
        .clone()
        .build(check, |value, span| {
            super::coordinates::points(value).map_err(|msg| Rich::custom(span, msg))
        })
        .padded_by(space)
        .boxed();
    let curve_points = point_array
        .clone()
        .foldl(point_array.clone().repeated(), |mut pts, more| {
            pts.extend(more);
            pts
        })
        .boxed();
    let line_points = point_array.when_run(check).map(LinePart::Points);
    let statement = recursive(|statement| {
        let line_stmt = statement_word("line")
            .ignore_then(
                choice((
                    // Try calls first. Only a bare word can select a path leg.
                    line_points.clone(),
                    path_leg.map(LinePart::Leg),
                    key.clone().map(LinePart::Key),
                ))
                .repeated()
                .at_least(1)
                .collect::<Vec<_>>(),
            )
            .then_ignore(just(';').padded_by(space))
            .try_map(move |parts, span| {
                let mut pts = Vec::new();
                let mut steps = Vec::new();
                let mut keys = Vec::new();
                let mut next = None;
                let mut has_point = false;
                for part in parts {
                    match part {
                        LinePart::Points(coords) => {
                            has_point = true;
                            let mut leg = next.take().unwrap_or(Leg::Line);
                            for coord in coords.into_iter().flatten() {
                                if !pts.is_empty() {
                                    steps.push(leg);
                                }
                                pts.push(coord);
                                leg = Leg::Line;
                            }
                        }
                        LinePart::Leg(leg) => {
                            if !has_point {
                                return Err(Rich::custom(
                                    span,
                                    format!(
                                        "`{}` has no preceding coordinate.",
                                        leg_name(leg)
                                    ),
                                ));
                            }
                            if let Some(next) = next {
                                return Err(Rich::custom(
                                    span,
                                    format!(
                                        "A path segment cannot use both `{}` and `{}`.",
                                        leg_name(next),
                                        leg_name(leg)
                                    ),
                                ));
                            }
                            next = Some(leg);
                        }
                        LinePart::Key(key) => keys.push(key),
                    }
                }
                if let Some(next) = next {
                    return Err(Rich::custom(
                        span,
                        format!(
                            "`{}` must be followed by a coordinate.",
                            leg_name(next)
                        ),
                    ));
                }
                if !has_point
                    || (!check
                        && pts.len() < 2
                        && !matches!(pts.first(), Some(Coord::Turn { .. })))
                {
                    return Err(Rich::custom(
                        span,
                        format!(
                            "`line` requires at least two coordinates; found {}.",
                            pts.len()
                        ),
                    ));
                }
                Ok((pts, steps, keys))
            })
            .map_with(|(pts, steps, mut keys), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                let closed = keys
                    .iter()
                    .any(|key| key.name == "close" && key.value.is_none());
                keys.retain(|key| !(key.name == "close" && key.value.is_none()));
                vec![Stmt::Line {
                    steps,
                    pts,
                    closed,
                    keys,
                    line,
                }]
            })
            .boxed();
        let rect_stmt = shape("rect")
            .map_with(|(pts, fit, keys), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Rect {
                    pts,
                    fit,
                    keys,
                    line,
                }]
            })
            .boxed();
        let circle_stmt = shape("circle")
            .build_with(check, |(pts, fit, mut keys), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                let r = match take_key(&mut keys, "r").map(|key| key.value) {
                    Some(Some(Value::Num(radius))) => Some(radius as f32),
                    None => None,
                    _ => {
                        return Err(Rich::custom(
                            extra.span(),
                            "`circle` key `r=` requires a number.",
                        ));
                    }
                };
                let through = take_key(&mut keys, "through").map(|key| {
                    let Some(Value::Ident(name)) = key.value else {
                        unreachable!("through was checked by the key parser")
                    };
                    name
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
        let ellipse_stmt = shape("ellipse")
            .map_with(|(pts, fit, keys), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Ellipse {
                    pts,
                    fit,
                    keys,
                    line,
                }]
            })
            .boxed();
        let spline_stmt = statement_word("spline")
            .ignore_then(curve_points.clone().when_run(check))
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map(|(pts, keys), span| {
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
                        span,
                        format!("`{}` cannot be used with `spline`: {reason}", key.name),
                    ));
                }
                Ok((pts, keys))
            })
            .build_with(check, |(pts, mut keys), extra| {
                let pts = pts.expect("executed point list");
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
        let bend_stmt = pair("bend")
            .build_with(check, |([from, to], mut keys), extra| {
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
        let parabola_stmt = pair("parabola")
            .build_with(check, |([from, to], mut keys), extra| {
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
        let brace_stmt = pair("brace")
            .build_with(check, |([from, to], mut keys), extra| {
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
        let arc_number = |stmt, key: Key, span| match key.value {
            Some(Value::Num(n)) => Ok(n as f32),
            _ => Err(Rich::custom(
                span,
                format!("`{stmt}` key `{}=` has an invalid value.", key.name),
            )),
        };
        let arc_center = |stmt, key: Key, span| match key.value {
            Some(Value::Coord(p)) => Ok(p),
            _ => Err(Rich::custom(
                span,
                format!("`{stmt}` key `center=` has an invalid value."),
            )),
        };
        let arc_stmt = statement_word("arc")
            .ignore_then(key_for("arc").repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map(|mut keys, span| {
                let [Some(r), Some(from), Some(to)] =
                    ["r", "from", "to"].map(|k| take_key(&mut keys, k))
                else {
                    return Err(Rich::custom(
                        span,
                        "`arc` requires numeric `r=`, `from=`, and `to=`; `center=` is optional.",
                    ));
                };
                let center = take_key(&mut keys, "center");
                Ok((center, r, from, to, keys))
            })
            .build_with(check, move |(center, r, from, to, keys), extra| {
                let span = extra.span();
                let center = center.map(|k| arc_center("arc", k, span)).transpose()?;
                let r = arc_number("arc", r, span)?;
                let from = arc_number("arc", from, span)?;
                let to = arc_number("arc", to, span)?;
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
            .ignore_then(key_for("wedge").repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map(|mut keys, span| {
                let [Some(center), Some(inner), Some(outer), Some(from), Some(to)] =
                    ["center", "inner", "outer", "from", "to"].map(|k| take_key(&mut keys, k))
                else {
                    return Err(Rich::custom(
                        span,
                        "`wedge` requires `center=`, `inner=`, `outer=`, `from=`, and `to=`.",
                    ));
                };
                Ok((center, inner, outer, from, to, keys))
            })
            .build_with(check, move |(center, inner, outer, from, to, keys), extra| {
                let span = extra.span();
                let center = arc_center("wedge", center, span)?;
                let inner = arc_number("wedge", inner, span)?;
                let outer = arc_number("wedge", outer, span)?;
                let from = arc_number("wedge", from, span)?;
                let to = arc_number("wedge", to, span)?;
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
        let bbox_value = statement_word("bbox")
            .ignore_then(expression.clone().padded_by(space))
            .then_ignore(just(';').padded_by(space))
            .map_with(|value, extra| {
                let span = extra.span();
                let line = extra.state().position(span.start).0;
                let ExprValue::List(pair) = value else {
                    return Err(Rich::custom(
                        span,
                        "`bbox` requires two corner coordinates.",
                    ));
                };
                let [a, b] = pair.as_slice() else {
                    return Err(Rich::custom(
                        span,
                        "`bbox` requires two corner coordinates.",
                    ));
                };
                let a = super::coordinates::position(a)
                    .map_err(|e| Rich::custom(span, e))?;
                let b = super::coordinates::position(b)
                    .map_err(|e| Rich::custom(span, e))?;
                Ok(vec![Stmt::Bbox { a, b, line }])
            });
        let bbox_stmt = pair("bbox")
            .map_with(|([a, b], _), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Bbox { a, b, line }]
            })
            .boxed();
        let clip_stmt = statement_word("clip")
            .ignore_then(object_name("`clip` requires the name of a shape or path."))
            .then_ignore(just(';').padded_by(space))
            .map_with(|name, extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Clip { name, line }]
            })
            .boxed();
        let trim_value = statement_word("trim")
            .ignore_then(expression.clone().padded_by(space))
            .then_ignore(just(';').padded_by(space))
            .map_with(|value, extra| {
                let span = extra.span();
                let (line, col) = extra.state().position(span.start);
                graphic::trim(&value, line, col)
                    .map(|s| vec![s])
                    .map_err(|e| Rich::custom(span, e))
            });
        let trim_stmt = statement_word("trim")
            .ignore_then(key_for("trim").repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map(|mut keys, span| {
                let [left, right] =
                    ["left", "right"].map(|name| take_key(&mut keys, name));
                if let Some(key) = keys.first() {
                    return Err(Rich::custom(
                        span,
                        format!(
                            "`trim` accepts only `left=` and `right=`; `{}` is unknown.",
                            key.name
                        ),
                    ));
                }
                if left.is_none() && right.is_none() {
                    return Err(Rich::custom(
                        span,
                        "`trim` requires `left=` or `right=`.",
                    ));
                }
                Ok((left, right))
            })
            .build_with(check, |(left, right), extra| {
                let span = extra.span();
                let side = |key: Key| match key.value {
                    Some(Value::Num(n)) => Ok(n as f32),
                    _ => Err(Rich::custom(
                        span,
                        format!(
                            "`trim` key `{}=` must be a number (at {}:{}).",
                            key.name, key.line, key.col
                        ),
                    )),
                };
                let left = left.map(side).transpose()?;
                let right = right.map(side).transpose()?;
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                Ok(vec![Stmt::Trim { left, right, line }])
            })
            .boxed();
        let crossable =
            object_name("`meet` takes two names. Each must be nonempty text.")
                .map(Coord::Named)
                .when_run(check);
        let meet_stmt = statement_word("meet")
            .ignore_then(crossable.clone())
            .then(crossable)
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map(|((a, b), mut keys), span| {
                let name = declared_name(&mut keys, "meet", span)?;
                let take = take_key(&mut keys, "take");
                if let Some(key) = keys.first() {
                    return Err(Rich::custom(
                        span,
                        format!("`meet` accepts only `take=` and `name=`; `{}` is unknown.", key.name),
                    ));
                }
                Ok((a, b, name, take))
            })
            .build_with(check, |(a, b, name, take), extra| {
                let a = a.expect("executed coordinate");
                let b = b.expect("executed coordinate");
                let name = name.expect("executed name");
                let take = match take.map(|key| key.value) {
                    Some(Some(Value::Ident(word))) => {
                        let Some(direction) = crate::ast::dir_of(&word) else {
                            return Err(Rich::custom(
                                extra.span(),
                                format!("`take=` must be `above`, `below`, `left`, or `right`; found `{word}`."),
                            ));
                        };
                        Some(direction)
                    }
                    Some(_) => return Err(Rich::custom(
                        extra.span(),
                        "`take=` requires `above`, `below`, `left`, or `right`.",
                    )),
                    None => None,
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
            .ignore_then(coord.clone())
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
            quoted
                .clone()
                .padded_by(space)
                .then(piece_keys.clone())
                .map(|(s, k)| RowPiece::Text(s, k)),
            ident
                .clone()
                .filter(|word| word == "math")
                .padded_by(space)
                .ignore_then(quoted.clone().padded_by(space))
                .then(piece_keys)
                .map(|(s, k)| RowPiece::Math(s, k)),
        ))
        .padded_by(space)
        .then_ignore(just(';').padded_by(space).or_not())
        .when_run(check)
        .recover_with(via_parser(failed_item.clone().map(|_| None)));
        let row_stmt = statement_word("row")
            .ignore_then(coord.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('{').padded_by(space))
            .then(
                row_piece
                    .repeated()
                    .collect::<Vec<_>>()
                    .then_ignore(just('}').padded_by(space))
                    .try_map_with(|pieces, extra| {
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
            .then_ignore(just(';').padded_by(space))
            .build_with(check, |value, extra| {
                let walk = super::coordinates::distance(&value)
                    .map_err(|msg| Rich::custom(extra.span(), msg))?;
                let (x, y) = walk.pair();
                if x < 0. || y < 0. {
                    return Err(Rich::custom(
                        extra.span(),
                        "`spacing` cannot be negative.",
                    ));
                }
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                Ok(vec![Stmt::Spacing { walk, line }])
            })
            .boxed();
        let style_value = statement_word("style")
            .ignore_then(dotted_ident.clone().padded_by(space))
            .then_ignore(just('=').padded_by(space))
            .then(expression.clone().padded_by(space))
            .then_ignore(just(';').padded_by(space))
            .map_with(|(name, value), extra| {
                let span = extra.span();
                let (line, col) = extra.state().position(span.start);
                let mut keys = graphic::options(&value, line, col)
                    .map_err(|e| Rich::custom(span, e))?;
                graphic::Site::new(drawing, span.start).keys(extra.state(), &mut keys);
                Ok(vec![Stmt::Style { name, keys, line }])
            });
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
            .then_ignore(just(';').padded_by(space))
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
            .ignore_then(coord.clone().when_run(check))
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .try_map(|(at, mut keys), span| {
                let name = declared_name(&mut keys, "point", span)?;
                Ok((at, name, keys))
            })
            .map_with(|(at, name, mut keys), extra| {
                let dot = keys.iter().any(|k| k.name == "dot" && k.value.is_none());
                keys.retain(|k| !(k.name == "dot" && k.value.is_none()));
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Point {
                    at: at.expect("executed coordinate"),
                    name: name.expect("executed name"),
                    dot,
                    keys,
                    line,
                }]
            })
            .boxed();
        let chart_stmt = statement_word("chart")
            .ignore_then(coord.clone())
            .then(coord.clone())
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just(';').padded_by(space))
            .map_with(|((a, b), keys), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Chart { a, b, keys, line }]
            })
            .boxed();
        let grid_stmt = pair("grid")
            .build_with(check, |([a, b], mut keys), extra| {
                let key = take_key(&mut keys, "step").expect("grid step checked");
                let step = match key.value {
                    Some(Value::Num(n)) => (n as f32, n as f32),
                    Some(Value::Coord(Coord::Abs(x, y))) => (x, y),
                    _ => {
                        return Err(Rich::custom(
                            extra.span(),
                            format!(
                                "`step=` must be a number or a pair (at {}:{}).",
                                key.line, key.col
                            ),
                        ));
                    }
                };
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                Ok(vec![Stmt::Grid {
                    a,
                    b,
                    step,
                    keys,
                    line,
                }])
            })
            .boxed();
        let draw_stmt = statement_guard("draw")
            .ignore_then(statement_word("draw"))
            .ignore_then(expression.clone().padded_by(space))
            .then(choice((
                just(';').padded_by(space).to(None),
                statement
                    .clone()
                    .repeated()
                    .collect::<Vec<Vec<Stmt>>>()
                    .delimited_by(just('{').padded_by(space), just('}').padded_by(space))
                    .map(|body| Some(body.into_iter().flatten().collect::<Vec<_>>())),
            )));
        let draw_stmt = if check {
            draw_stmt.map(|_| Vec::<Stmt>::new()).boxed()
        } else {
            draw_stmt
                .validate(|(value, block), extra, emitter| {
                    let span = extra.span();
                    let at = extra.state().position(span.start);
                    let depth = drawing.fragment(span.start).map_or(0, |f| f.depth);
                    let site = graphic::Site::new(drawing, span.start);
                    graphic::draw(&value, block, extra.state(), at, depth, Some(&site))
                        .unwrap_or_else(|error| {
                            let (pos, msg) = error.location(&site, span.start);
                            emitter.emit(Rich::custom((pos..pos).into(), msg));
                            vec![]
                        })
                })
                .boxed()
        };
        let text_parts = choice((
            text_body.clone().when_run(check).map(Argument::Value),
            key.clone().map(Argument::Key),
        ))
        .repeated()
        .at_least(1)
        .collect::<Vec<_>>();
        let text_or_math = choice((
            statement_guard("text").ignore_then(statement_word("text").to(true)),
            statement_guard("math").ignore_then(statement_word("math").to(false)),
        ))
            .then(coord.clone().when_run(check))
            .then(text_parts)
            .then_ignore(just(';').padded_by(space))
            .try_map(|((is_text, at), parts), span| {
                let mut body = None;
                let mut keys = Vec::new();
                for part in parts {
                    match part {
                        Argument::Value(part) if body.is_none() => body = Some(part),
                        Argument::Value(part) => {
                            let mixed = matches!(body, Some(Some(ExprValue::Text(_)))) != matches!(part, Some(ExprValue::Text(_)));
                            let msg = if mixed {
                                "A text statement cannot contain both a string and a number."
                            } else {
                                "A text or math statement can contain only one string or number."
                            };
                            return Err(Rich::custom(span, msg));
                        }
                        Argument::Key(key) => keys.push(key),
                    }
                }
                let Some(body) = body else {
                    return Err(Rich::custom(
                        span,
                        "A text or math statement requires one string or number.",
                    ));
                };
                if keys.iter().any(|key| key.name == "opacity") {
                    return Err(Rich::custom(
                        span,
                        "Text and math labels do not accept `opacity=`; put transparency on the color value.",
                    ));
                }
                Ok((is_text, at, body, keys))
            })
            .build_with(check, |(is_text, at, body, mut keys), extra| {
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                let at = at.expect("executed coordinate");
                let body = body.expect("executed text");
                let body = crate::ast::printed_label(body, &mut keys)
                    .map_err(|msg| Rich::custom(extra.span(), msg))?;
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
        let region = object_name("`boolean` requires two nonempty text region names.");
        let operation = ident_base.try_map(|op, span| {
            crate::ast::boolean_operation(&op)
                .map(|_| op)
                .map_err(|msg| Rich::custom(span, msg))
        });
        let boolean_stmt = statement_word("boolean")
            .ignore_then(operation.padded_by(space))
            .then(region.clone())
            .then(region)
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
            .then_ignore(just('}').padded_by(space))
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
            .ignore_then(key_for("paths").repeated().collect::<Vec<_>>())
            .then_ignore(just('{').padded_by(space))
            .try_map(move |keys, span: SimpleSpan| {
                if drawing.fragment(span.start).is_some_and(|f| f.empty_body)
                    && !keys.iter().any(|k| k.name == "sides")
                {
                    return Err(Rich::custom(
                        span,
                        "`paths` requires at least one path inside its braces.",
                    ));
                }
                Ok(keys)
            })
            .then(statement.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('}').padded_by(space))
            .map_with(|(keys, nested), extra| {
                let body = nested.into_iter().flatten().collect();
                let byte = extra.span().start;
                let line = extra.state().position(byte).0;
                vec![Stmt::Paths { body, keys, line }]
            })
            .boxed();
        let edges_stmt = statement_word("edges")
            .ignore_then(coord.clone().when_run(check))
            .then(key.clone().repeated().collect::<Vec<_>>())
            .then_ignore(just('{').padded_by(space))
            .then(
                coord.clone()
                .then(key.clone().repeated().collect::<Vec<_>>())
                .then_ignore(just(';').padded_by(space))
                .map_with(|(to, keys), extra| {
                    let byte = extra.span().start;
                    let line = extra.state().position(byte).0;
                    EdgeArm { to, keys, line }
                })
                .when_run(check)
                .recover_with(via_parser(failed_item.clone().map(|_| None)))
                .repeated()
                .collect::<Vec<_>>()
                .then_ignore(just('}').padded_by(space))
                .try_map_with(|arms, extra| {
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
            .try_map(|((from, shared), arms), span| {
                if shared.iter().any(|key| key.name == "name") {
                    return Err(Rich::custom(
                        span,
                        "`edges` cannot share `name=` in the block header; put each name on its arm.",
                    ));
                }
                Ok((from, shared, arms))
            })
            .build_with(check, |(from, shared, arms), extra| {
                let from = from.expect("executed coordinate");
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
            statement_guard("bbox").ignore_then(
                bbox_value
                    .or(bbox_stmt.map(Ok))
                    .build(check, |result, _| result),
            ),
            statement_guard("clip").ignore_then(clip_stmt),
            statement_guard("trim").ignore_then(
                trim_value
                    .or(trim_stmt.map(Ok))
                    .build(check, |result, _| result),
            ),
            statement_guard("meet").ignore_then(meet_stmt),
            statement_guard("tree").ignore_then(tree_stmt),
            statement_guard("row").ignore_then(row_stmt),
            statement_guard("spacing").ignore_then(spacing_stmt),
            statement_guard("style").ignore_then(
                style_value
                    .or(style_stmt.map(Ok))
                    .build(check, |result, _| result),
            ),
            statement_guard("layer").ignore_then(layer_stmt),
            statement_guard("point").ignore_then(point_stmt),
            statement_guard("grid")
                .ignore_then(grid_stmt)
                .or(statement_guard("chart").ignore_then(chart_stmt)),
            text_or_math.or(draw_stmt),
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
        Leg::Sin => "sine",
        Leg::Cos => "cosine",
        Leg::Across => "hv",
        Leg::Down => "vh",
    }
}
