//! Resolve semantic text commands and formula nodes before layout.
use super::tex;
use crate::font::Face;
use crate::ir::{Anchor, MathStyle, layout::table::Column};
use helixdraw_typeset::{
    fragment::{Baseline, FontChange, Part, TableRow},
    node::Measurement,
};
use helixlang_syntax::tex::{fragment as ast, parse_node};

fn baseline(b: ast::Baseline) -> Baseline {
    match b {
        ast::Baseline::Top => Baseline::Top,
        ast::Baseline::Center => Baseline::Center,
        ast::Baseline::Bottom => Baseline::Bottom,
    }
}

fn change(font: ast::FontChange) -> FontChange {
    use ast::FontChange as F;
    match font {
        F::Bold => FontChange::Bold,
        F::Medium => FontChange::Medium,
        F::Italic => FontChange::Italic,
        F::Upright => FontChange::Upright,
        F::Emphasis => FontChange::Emphasis,
        F::Normal => FontChange::Normal,
        F::Monospace => FontChange::Family(Face::Mono),
        F::Serif => FontChange::Family(Face::Serif),
        F::SansSerif => FontChange::Family(Face::Ui),
    }
}

fn column(spec: &ast::Column) -> Column {
    let anchor = match spec {
        ast::Column::Left => Anchor::West,
        ast::Column::Center => Anchor::Center,
        ast::Column::Right => Anchor::East,
        ast::Column::Rule => return Column::Rule { dashed: false },
    };
    Column::Cell {
        anchor,
        before: None,
        after: None,
    }
}

// The fragment uses the same 10 pt base size and absolute units as formulas.
fn em(m: &parse_node::Measurement) -> Result<f32, String> {
    let n = match tex::measurement(m)? {
        Measurement::Em(n) => n,
        Measurement::Pt(n) => n / 10.,
        _ => return Err(format!("Unsupported text length unit `{}`", m.unit)),
    } as f32;
    if !n.is_finite() {
        return Err("LaTeX length is too large".into());
    }
    Ok(n)
}

pub(super) fn lower(
    tree: &ast::Fragment,
    style: MathStyle,
) -> Result<Vec<Part<'_>>, String> {
    parts(tree.parts(), tree.source(), style)
}

fn parts<'a>(
    input: &'a [ast::Part],
    source: &'a str,
    style: MathStyle,
) -> Result<Vec<Part<'a>>, String> {
    use ast::Part as T;
    let children = |list: &'a [T]| parts(list, source, style);
    let gap = |m: &Option<parse_node::Measurement>| m.as_ref().map_or(Ok(0.), em);
    input
        .iter()
        .map(|p| {
            Ok(match p {
                T::Text(s) => Part::Text(s),
                T::Math {
                    range,
                    style: requested,
                    body,
                } => Part::Math {
                    source: &source[range.clone()],
                    style: match requested {
                        ast::MathStyle::Inherit => style,
                        ast::MathStyle::Inline => MathStyle::Inline,
                        ast::MathStyle::Display => MathStyle::Display,
                    },
                    body: tex::nodes(body)?,
                },
                T::Styled(font, body) => Part::Styled(change(*font), children(body)?),
                T::Mbox(body) => Part::Mbox(children(body)?),
                T::List { numbered, items } => Part::List {
                    numbered: *numbered,
                    items: items
                        .iter()
                        .map(|item| children(item))
                        .collect::<Result<_, _>>()?,
                },
                T::Tabular {
                    columns,
                    rows,
                    rules,
                    baseline: base,
                } => Part::Tabular {
                    columns: columns.iter().map(column).collect(),
                    rows: rows
                        .iter()
                        .map(|r| {
                            Ok::<_, String>(TableRow {
                                cells: r
                                    .cells
                                    .iter()
                                    .map(|c| children(c))
                                    .collect::<Result<_, _>>()?,
                                gap: gap(&r.gap)?,
                            })
                        })
                        .collect::<Result<_, _>>()?,
                    rules,
                    baseline: baseline(*base),
                },
                T::Parbox {
                    baseline: base,
                    width,
                    body,
                } => Part::Parbox {
                    baseline: baseline(*base),
                    width: em(width)?,
                    body: children(body)?,
                },
                T::Break(m) => Part::Break(gap(m)?),
                T::Paragraph => Part::Paragraph,
            })
        })
        .collect()
}
