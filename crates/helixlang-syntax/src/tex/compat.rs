//! Bridge for the published formula-only API. Remove this module when the
//! registry provides helixtex::fragment. The child is an unmodified copy of
//! HelixTeX's src/fragment.rs, formatted and tested in its own repository.
use helixtex::{
    Mode, ParseError, ParseNode, ParseResult, SourceLocation, parse, parse_node,
};

#[rustfmt::skip]
pub mod fragment;

fn parse_math(input: &str) -> ParseResult<(Vec<ParseNode>, usize)> {
    let nodes = parse(input).map_err(|message| {
        // Version 0.1.0 exposes the original byte only through Display.
        let message = message
            .strip_prefix("Cannot typeset this formula: ")
            .unwrap_or(&message);
        if let Some(reason) = message.strip_prefix("ParseError: ") {
            return ParseError::msg(reason);
        }
        let Some((kind, tail)) = message.split_once(" at position ") else {
            return ParseError::msg(message);
        };
        let Some((byte, reason)) = tail.split_once(": ") else {
            return ParseError::msg(message);
        };
        let Ok(start) = byte.parse() else {
            return ParseError::msg(message);
        };
        let reason = if kind == "Undefined control sequence" {
            format!("{kind}: {reason}")
        } else {
            reason.to_owned()
        };
        ParseError::at(reason, SourceLocation { start, end: start })
    })?;
    // Each formula has already passed the parser's tree budget. The layout
    // engine charges the aggregate expanded geometry for the whole fragment.
    let work = nodes.len();
    Ok((nodes, work))
}
