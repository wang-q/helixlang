//! Parse a mathematical subset of TeX into a syntax tree.
mod accents;
mod lexer;
pub mod symbols;
mod symbols_data;
mod token;
use lexer::Lexer;
pub use token::{SourceLocation, Token};
mod environments;
mod error;
pub(crate) mod expansion_budget;
mod functions;
mod macro_expander;
pub mod parse_node;
mod parser;
pub(crate) mod stack_safety;
mod unicode_sup_sub;

pub use error::{ParseError, ParseResult};
pub use parse_node::{Mode, ParseNode};
mod check;
/// Parse one formula, checking commands before expanding built-in macros.
///
/// Input excludes surrounding dollar signs. Positions are UTF-8 byte offsets.
///
/// ```
/// use helixtex::{parse, ParseNode};
///
/// let nodes = parse(r"\frac{a}{b}")?;
/// assert!(matches!(nodes.as_slice(), [ParseNode::GenFrac { .. }]));
/// assert!(parse(r"\unknown").is_err());
/// # Ok::<(), String>(())
/// ```
pub fn parse(input: &str) -> Result<Vec<ParseNode>, String> {
    check::check(input)?;
    parser::parse(input).map_err(|e| format!("Cannot typeset this formula: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_fractions_keep_source_positions() {
        let nodes = parse(r"\frac{x^2}{1+\sqrt{y}}").unwrap();
        assert!(matches!(nodes.as_slice(), [ParseNode::GenFrac { .. }]));
        let err = parse(r"x+\unknown").unwrap_err();
        assert!(err.contains("position 2"), "{err}");
    }
    #[test]
    fn limits_precede_layout() {
        let grouped = |n| format!("{}x{}", "{".repeat(n), "}".repeat(n));
        parse(&grouped(32)).unwrap();
        assert!(parse(&grouped(33)).unwrap_err().contains("Recursion limit"));
        let ragged = format!(
            r"\begin{{matrix}}{}x{}x\end{{matrix}}",
            "x&".repeat(300),
            r"\\".repeat(300)
        );
        assert!(parse(&ragged).unwrap_err().contains("resource limit"));
    }
    #[test]
    fn supported_accents_have_the_same_structure() {
        for s in ["é", "e\u{301}"] {
            assert!(
                matches!(parse(s).unwrap().as_slice(), [ParseNode::Accent { .. }]),
                "{s}"
            );
        }
    }
    #[test]
    fn chemistry_extensions_are_undefined() {
        for s in [r"\ce{H2O}", r"\pu{1 mol}", r"\tripledash"] {
            assert!(parse(s).unwrap_err().contains("Undefined control sequence"));
        }
    }
}

#[cfg(test)]
mod public_tests;
