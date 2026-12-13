//! Textual statement sizes are nonnegative; zero keeps the documented empty output.

use helixlang::{compile, svg};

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

#[test]
fn zero_size_text_and_math_do_not_emit_backdrops() {
    for source in [
        "text (0, 0) \"x\" size=0 bg=warm;",
        "math (0, 0) \"x\" size=0 bg=warm;",
    ] {
        let figure = compile(source).unwrap_or_else(|diags| panic!("{diags:?}"));
        assert!(figure.items.is_empty(), "{source}");
        let output = svg::to_svg(&figure);
        assert!(!output.contains("<rect"), "{output}");
        assert!(!output.contains("<text"), "{output}");
    }
}

#[test]
fn zero_size_text_still_checks_run_colours() {
    let message = match compile(r#"text (0, 0) "[x]{color=nosuch}" size=0;"#) {
        Ok(_) => panic!("未知的行内颜色仍应报错"),
        Err(diags) => diags
            .iter()
            .map(|diag| diag.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    };
    assert!(message.contains("nosuch"), "{message}");
}

#[test]
fn zero_size_text_still_rejects_a_rotated_backdrop() {
    let message = match compile("text (0, 0) \"x\" size=0 rotate=30 bg=warm;") {
        Ok(_) => panic!("旋转文字仍不能配 `bg=`"),
        Err(diags) => diags
            .iter()
            .map(|diag| diag.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    };
    assert!(message.contains("`bg=` 只配不转的文字"), "{message}");
}
