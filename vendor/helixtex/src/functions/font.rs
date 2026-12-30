use std::collections::HashMap;

use crate::error::ParseResult;
use crate::functions::{FunctionContext, FunctionSpec, define_function_full};
use crate::parse_node::ParseNode;

pub fn register(map: &mut HashMap<&'static str, FunctionSpec>) {
    define_function_full(
        map,
        &[
            "\\mathrm",
            "\\mathit",
            "\\mathbf",
            "\\mathnormal",
            "\\mathsfit",
            "\\mathbb",
            "\\mathcal",
            "\\mathfrak",
            "\\mathscr",
            "\\mathsf",
            "\\mathtt",
            "\\Bbb",
            "\\bold",
            "\\frak",
        ],
        "font",
        1,
        0,
        None,
        true, // allowed_in_argument
        false,
        true,
        false,
        false,
        handle_font,
    );

    // \boldsymbol and \bm produce mclass nodes
    define_function_full(
        map,
        &["\\boldsymbol", "\\bm"],
        "mclass",
        1,
        0,
        None,
        false,
        false,
        true,
        false,
        false,
        handle_boldsymbol,
    );
}

fn handle_font(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let body = ParseNode::normalize_argument(args.into_iter().next().unwrap());

    let font_aliases: &[(&str, &str)] = &[
        ("\\Bbb", "\\mathbb"),
        ("\\bold", "\\mathbf"),
        ("\\frak", "\\mathfrak"),
        ("\\bm", "\\boldsymbol"),
    ];

    let mut func = ctx.func_name.clone();
    for &(alias, target) in font_aliases {
        if func == alias {
            func = target.to_string();
            break;
        }
    }

    let font_name = func.strip_prefix('\\').unwrap_or(func.as_str()).to_string();

    Ok(ParseNode::Font {
        mode: ctx.parser.mode,
        font: font_name,
        body: Box::new(body),
        loc: None,
    })
}

fn handle_boldsymbol(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let body = args.into_iter().next().unwrap();

    Ok(ParseNode::MClass {
        mode: ctx.parser.mode,
        mclass: "mord".to_string(),
        body: vec![ParseNode::Font {
            mode: ctx.parser.mode,
            font: "boldsymbol".to_string(),
            body: Box::new(body),
            loc: None,
        }],
        is_character_box: false,
        loc: None,
    })
}
