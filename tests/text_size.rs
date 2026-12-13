//! Textual statement sizes are nonnegative; zero keeps the documented empty output.

use helixlang::compile;

#[test]
fn negative_sizes_are_rejected_for_text_math_and_rows() {
    for source in [
        "text (0, 0) \"x\" size=-1;",
        "math (0, 0) \"x\" size=-1;",
        "row (0, 0) size=-1 { \"x\"; }",
    ] {
        let message = match compile(source) {
            Ok(_) => panic!("负字号应该报错：{source}"),
            Err(diags) => diags
                .iter()
                .map(|diag| diag.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(message.contains("`size=` 不能是负数"), "{message}");
    }
}

#[test]
fn zero_sizes_remain_valid_for_text_math_and_rows() {
    for source in [
        "text (0, 0) \"x\" size=0;",
        "math (0, 0) \"x\" size=0;",
        "row (0, 0) size=0 { \"x\"; }",
    ] {
        compile(source)
            .unwrap_or_else(|diags| panic!("零字号应保持空输出行为：{diags:?}"));
    }
}
