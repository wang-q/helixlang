use std::collections::HashMap;

use crate::error::ParseResult;
use crate::functions::{ArgType, FunctionContext, FunctionSpec, define_function_full};
use crate::parse_node::ParseNode;

pub fn register(map: &mut HashMap<&'static str, FunctionSpec>) {
    define_function_full(
        map,
        &[
            "\\cancel",
            "\\bcancel",
            "\\xcancel",
            "\\phase",
            "\\slashed",
            "\\centernot",
        ],
        "enclose",
        1,
        0,
        None,
        false,
        false,
        true,
        false,
        false,
        handle_cancel,
    );

    // Strikeout inherits the surrounding math or text mode.
    define_function_full(
        map,
        &["\\sout"],
        "enclose",
        1,
        0,
        None,
        false,
        true,
        true,
        false,
        false,
        handle_cancel,
    );

    define_function_full(
        map,
        &["\\angl"],
        "enclose",
        1,
        0,
        Some(vec![ArgType::HBox]),
        false,
        false,
        true,
        false,
        false,
        handle_angl,
    );
}

fn handle_cancel(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    Ok(ParseNode::Enclose {
        mode: ctx.parser.mode,
        label: ctx.func_name.clone(),
        body: Box::new(args.into_iter().next().unwrap()),
        loc: None,
    })
}

fn handle_angl(
    ctx: &mut FunctionContext,
    args: Vec<ParseNode>,
    _opt_args: Vec<Option<ParseNode>>,
) -> ParseResult<ParseNode> {
    Ok(ParseNode::Enclose {
        mode: ctx.parser.mode,
        label: "\\angl".to_string(),
        body: Box::new(args.into_iter().next().unwrap()),
        loc: None,
    })
}
