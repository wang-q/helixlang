use std::collections::HashMap;

use crate::error::{ParseError, ParseResult};
use crate::parse_node::{AlignSpec, AlignType, Measurement, Mode, ParseNode, StyleStr};
use crate::parser::Parser;

// ── Environment registry ─────────────────────────────────────────────────

pub struct EnvContext<'a, 'b> {
    pub mode: Mode,
    pub env_name: String,
    pub parser: &'a mut Parser<'b>,
}

pub type EnvHandler = fn(ctx: &mut EnvContext) -> ParseResult<ParseNode>;

pub static ENVIRONMENTS: std::sync::LazyLock<HashMap<&'static str, EnvHandler>> =
    std::sync::LazyLock::new(|| {
        let mut map: HashMap<_, EnvHandler> = HashMap::new();
        for name in [
            "matrix", "pmatrix", "bmatrix", "Bmatrix", "vmatrix", "Vmatrix", "matrix*",
            "pmatrix*", "bmatrix*", "Bmatrix*", "vmatrix*", "Vmatrix*",
        ] {
            map.insert(name, handle_matrix);
        }
        map.insert("cases", handle_cases);
        map.insert("aligned", handle_aligned);
        map.insert("smallmatrix", handle_smallmatrix);
        map
    });

#[derive(Default)]
struct ArrayConfig {
    pub hskip_before_and_after: Option<bool>,
    pub add_jot: Option<bool>,
    pub cols: Option<Vec<AlignSpec>>,
    pub arraystretch: Option<f64>,
    pub col_separation_type: Option<String>,
    pub empty_single_row: bool,
}

// ── parseArray ───────────────────────────────────────────────────────────

fn get_hlines(parser: &mut Parser) -> ParseResult<Vec<bool>> {
    let mut hline_info = Vec::new();
    parser.consume_spaces()?;

    let mut nxt = parser.fetch()?.text.clone();
    if nxt == "\\relax" {
        parser.consume();
        parser.consume_spaces()?;
        nxt = parser.fetch()?.text.clone();
    }
    while nxt == "\\hline" || nxt == "\\hdashline" {
        parser.consume();
        hline_info.push(nxt == "\\hdashline");
        parser.consume_spaces()?;
        nxt = parser.fetch()?.text.clone();
    }
    Ok(hline_info)
}

fn parse_array(
    parser: &mut Parser,
    config: ArrayConfig,
    style: StyleStr,
) -> ParseResult<ParseNode> {
    let arraystretch = config.arraystretch.unwrap_or(1.0);

    let mut row: Vec<ParseNode> = Vec::new();
    let mut body: Vec<Vec<ParseNode>> = Vec::new();
    let mut row_gaps: Vec<Option<Measurement>> = Vec::new();
    let mut hlines_before_row: Vec<Vec<bool>> = Vec::new();

    hlines_before_row.push(get_hlines(parser)?);

    loop {
        let break_token = "\\\\";
        let cell_body = parser.parse_expression(false, Some(break_token))?;

        let empty = cell_body.is_empty();
        row.push(ParseNode::Styling {
            mode: parser.mode,
            style,
            body: vec![ParseNode::OrdGroup {
                mode: parser.mode,
                body: cell_body,
                semisimple: None,
                loc: None,
            }],
            loc: None,
        });
        let next = parser.fetch()?.text.clone();

        if next == "&" {
            parser.consume();
        } else if next == "\\end" {
            // Keep the historical trailing-row behavior for each style.
            if !empty
                || style == StyleStr::Script
                || (body.is_empty() && config.empty_single_row)
            {
                body.push(row);
            }

            if hlines_before_row.len() < body.len() + 1 {
                hlines_before_row.push(vec![]);
            }
            break;
        } else if next == "\\\\" {
            parser.consume();
            let size = if parser.gullet.future().text != " " {
                parser.parse_size_group(true)?
            } else {
                None
            };
            let gap = size.and_then(|s| {
                if let ParseNode::Size { value, .. } = s {
                    Some(value)
                } else {
                    None
                }
            });
            row_gaps.push(gap);

            body.push(row);
            hlines_before_row.push(get_hlines(parser)?);
            row = Vec::new();
        } else {
            return Err(ParseError::msg(format!(
                "Expected & or \\\\ or \\cr or \\end, got '{}'",
                next
            )));
        }
    }

    Ok(ParseNode::Array {
        mode: parser.mode,
        body,
        row_gaps,
        hlines_before_row,
        cols: config.cols,
        col_separation_type: config.col_separation_type,
        hskip_before_and_after: config.hskip_before_and_after,
        add_jot: config.add_jot,
        arraystretch,
        loc: None,
    })
}

fn handle_matrix(ctx: &mut EnvContext) -> ParseResult<ParseNode> {
    let base_name = ctx.env_name.replace('*', "");
    let delimiters: Option<(&str, &str)> = match base_name.as_str() {
        "matrix" => None,
        "pmatrix" => Some(("(", ")")),
        "bmatrix" => Some(("[", "]")),
        "Bmatrix" => Some(("\\{", "\\}")),
        "vmatrix" => Some(("|", "|")),
        "Vmatrix" => Some(("\\Vert", "\\Vert")),
        _ => None,
    };

    let mut col_align = "c".to_string();

    // mathtools starred matrix: parse optional [l|c|r] alignment
    if ctx.env_name.ends_with('*') {
        ctx.parser.gullet.consume_spaces();
        if ctx.parser.gullet.future().text == "[" {
            ctx.parser.gullet.pop_token();
            ctx.parser.gullet.consume_spaces();
            let align_tok = ctx.parser.gullet.pop_token();
            if !"lcr".contains(align_tok.text.as_str()) {
                return Err(ParseError::new(
                    "Expected l or c or r".to_string(),
                    Some(&align_tok),
                ));
            }
            col_align = align_tok.text.clone();
            ctx.parser.gullet.consume_spaces();
            let close = ctx.parser.gullet.pop_token();
            if close.text != "]" {
                return Err(ParseError::new("Expected ]".to_string(), Some(&close)));
            }
        }
    }

    let config = ArrayConfig {
        hskip_before_and_after: Some(false),
        cols: Some(vec![AlignSpec {
            align_type: AlignType::Align,
            align: Some(col_align.clone()),
            pregap: None,
            postgap: None,
        }]),
        ..Default::default()
    };

    let mut res = parse_array(ctx.parser, config, StyleStr::Text)?;

    // Fix cols to match actual number of columns
    if let ParseNode::Array {
        ref body,
        ref mut cols,
        ..
    } = res
    {
        let num_cols = body.iter().map(|r| r.len()).max().unwrap_or(0);
        *cols = Some(
            (0..num_cols)
                .map(|_| AlignSpec {
                    align_type: AlignType::Align,
                    align: Some(col_align.to_string()),
                    pregap: None,
                    postgap: None,
                })
                .collect(),
        );
    }

    match delimiters {
        Some((left, right)) => Ok(ParseNode::LeftRight {
            mode: ctx.mode,
            body: vec![res],
            left: left.to_string(),
            right: right.to_string(),
            loc: None,
        }),
        None => Ok(res),
    }
}

fn handle_cases(ctx: &mut EnvContext) -> ParseResult<ParseNode> {
    let config = ArrayConfig {
        arraystretch: Some(1.2),
        cols: Some(vec![
            AlignSpec {
                align_type: AlignType::Align,
                align: Some("l".to_string()),
                pregap: Some(0.0),
                postgap: Some(1.0),
            },
            AlignSpec {
                align_type: AlignType::Align,
                align: Some("l".to_string()),
                pregap: Some(0.0),
                postgap: Some(0.0),
            },
        ]),
        ..Default::default()
    };

    let res = parse_array(ctx.parser, config, StyleStr::Text)?;

    let (left, right) = (r"\{", ".");
    Ok(ParseNode::LeftRight {
        mode: ctx.mode,
        body: vec![res],
        left: left.to_string(),
        right: right.to_string(),
        loc: None,
    })
}

fn handle_aligned(ctx: &mut EnvContext) -> ParseResult<ParseNode> {
    let config = ArrayConfig {
        add_jot: Some(true),
        empty_single_row: true,
        col_separation_type: Some("align".to_string()),
        ..Default::default()
    };

    let mut res = parse_array(ctx.parser, config, StyleStr::Display)?;

    // Determine actual number of columns
    let num_cols = if let ParseNode::Array { ref body, .. } = res {
        body.iter().map(|r| r.len()).max().unwrap_or(0)
    } else {
        0
    };

    if let ParseNode::Array {
        body: ref mut array_body,
        ..
    } = res
    {
        for row in array_body.iter_mut() {
            // Prepend empty group at every even-indexed cell (2nd, 4th, ...)
            let mut i = 1;
            while i < row.len() {
                if let ParseNode::Styling {
                    body: ref mut styling_body,
                    ..
                } = row[i]
                    && let Some(ParseNode::OrdGroup { body: og_body, .. }) =
                        styling_body.first_mut()
                {
                    og_body.insert(
                        0,
                        ParseNode::OrdGroup {
                            mode: ctx.mode,
                            body: vec![],
                            semisimple: None,
                            loc: None,
                        },
                    );
                }
                i += 2;
            }
        }
    }
    let mut cols = Vec::new();
    for i in 0..num_cols {
        let (align, pregap) = if i % 2 == 1 {
            ("l", 0.0)
        } else if i > 0 {
            ("r", 1.0)
        } else {
            ("r", 0.0)
        };
        cols.push(AlignSpec {
            align_type: AlignType::Align,
            align: Some(align.to_string()),
            pregap: Some(pregap),
            postgap: Some(0.0),
        });
    }

    if let ParseNode::Array {
        cols: ref mut array_cols,
        ..
    } = res
    {
        *array_cols = Some(cols);
    }

    Ok(res)
}

fn handle_smallmatrix(ctx: &mut EnvContext) -> ParseResult<ParseNode> {
    let config = ArrayConfig {
        arraystretch: Some(0.5),
        ..Default::default()
    };
    let mut res = parse_array(ctx.parser, config, StyleStr::Script)?;
    if let ParseNode::Array {
        ref mut col_separation_type,
        ..
    } = res
    {
        *col_separation_type = Some("small".to_string());
    }
    Ok(res)
}

// Only the built-in substack template can request this single centered column.
pub fn handle_substack(ctx: &mut EnvContext) -> ParseResult<ParseNode> {
    let config = ArrayConfig {
        cols: Some(vec![AlignSpec {
            align_type: AlignType::Align,
            align: Some("c".into()),
            pregap: None,
            postgap: None,
        }]),
        hskip_before_and_after: Some(false),
        arraystretch: Some(0.5),
        ..Default::default()
    };
    let res = parse_array(ctx.parser, config, StyleStr::Script)?;
    if let ParseNode::Array { body, .. } = &res
        && body.iter().any(|row| row.len() > 1)
    {
        return Err(ParseError::msg("{subarray} can contain only one column"));
    }
    Ok(res)
}
