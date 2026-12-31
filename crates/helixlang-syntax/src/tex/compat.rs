//! Bridge for the published formula-only API. Remove this module when the
//! registry provides the fragment and package APIs. The child modules and
//! command list are copied verbatim from HelixTeX and checked there.
use helixtex::{Mode, ParseError, ParseNode, ParseResult, SourceLocation, parse_node};

#[rustfmt::skip]
pub mod fragment;

#[rustfmt::skip]
mod package;

pub fn parse(input: &str) -> Result<Vec<ParseNode>, String> {
    package::input::parse_math(input, None, &mut package::Fuel::default())
        .map(|(nodes, _)| nodes)
        .map_err(|e| format!("Cannot typeset this formula: {e}"))
}

fn parse_raw(input: &str) -> ParseResult<(Vec<ParseNode>, usize)> {
    let nodes = helixtex::parse(input).map_err(|message| {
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
