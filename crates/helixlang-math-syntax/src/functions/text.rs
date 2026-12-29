use std::collections::HashMap;

use crate::error::ParseResult;
use crate::functions::{ArgType, FunctionContext, FunctionSpec, define_function_full};
use crate::parse_node::ParseNode;

pub fn register(map: &mut HashMap<&'static str, FunctionSpec>) {
    define_function_full(
        map,
        &["roman text", "\\textmd", "\\textup", "\\textsl", "\\textsc"],
        "text",
        1,
        0,
        Some(vec![ArgType::Text]),
        true, // allowed_in_argument
        true, // allowed_in_text
        true,
        false,
        false,
        handle_text,
    );
}

fn handle_text(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    let body = args.into_iter().next().unwrap();
    let body_vec = ParseNode::ord_argument(body);

    let font = Some(if ctx.func_name == "roman text" {
        "mathrm".into()
    } else {
        ctx.func_name.clone()
    });

    Ok(ParseNode::Text {
        mode: ctx.parser.mode,
        body: body_vec,
        font,
        loc: None,
    })
}
