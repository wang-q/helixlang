//! Exercise the same public interface in the checkout and the packaged crate.
use helixtex::{ParseNode, parse};

#[test]
fn fraction_keeps_the_radical_and_script() {
    let nodes = parse(r"\frac{a_i}{\sqrt{b}}").unwrap();
    let [ParseNode::GenFrac { numer, denom, .. }] = nodes.as_slice() else {
        panic!("Expected a fraction")
    };
    let children = |node: &ParseNode| ParseNode::ord_argument(node.clone());
    assert!(matches!(
        children(numer).as_slice(),
        [ParseNode::SupSub { sub: Some(_), .. }]
    ));
    assert!(matches!(
        children(denom).as_slice(),
        [ParseNode::Sqrt { .. }]
    ));
}

#[test]
fn unknown_commands_use_utf8_offsets() {
    let err = parse(r"α+\unknown").unwrap_err();
    assert!(err.contains("position 3"), "{err}");
}

#[test]
fn matrix_rows_and_columns_survive_parsing() {
    let nodes = parse(r"\begin{matrix}a&b\\c&d\end{matrix}").unwrap();
    let [ParseNode::Array { body, .. }] = nodes.as_slice() else {
        panic!("Expected a matrix")
    };
    assert_eq!(body.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2]);
}
