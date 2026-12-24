//! Textual statement sizes are nonnegative; zero keeps the documented empty output.

use helixlang::{compile, svg};

#[test]
fn negative_sizes_are_rejected_for_text_math_and_rows() {
    for source in [
        "draw text([0, 0],\"x\") | size(-1);",
        "draw math([0, 0],\"x\") | size(-1);",
        "draw row([0, 0],[\"x\"]) | size(-1);",
    ] {
        let message = match compile(source) {
            Ok(_) => panic!("负字号应该报错：{source}"),
            Err(diags) => diags
                .iter()
                .map(|diag| diag.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(
            message.contains("size") && message.contains("cannot be negative"),
            "{message}"
        );
    }
}

#[test]
fn a_positive_font_size_that_underflows_f32_is_rejected() {
    let tiny = format!("0.{}1", "0".repeat(100));
    let diags = compile(&format!("draw rect([0, 0]) | text(\"x\") | font({tiny});"))
        .expect_err("正数字号不能在写入 IR 时变成零");
    assert!(
        diags
            .iter()
            .any(|diag| diag.msg.contains("`font` requires a positive number")),
        "{diags:?}"
    );
}

#[test]
fn zero_sizes_remain_valid_for_text_math_and_rows() {
    for source in [
        "draw text([0, 0],\"x\") | size(0);",
        "draw math([0, 0],\"x\") | size(0);",
        "draw row([0, 0],[\"x\"]) | size(0);",
    ] {
        compile(source)
            .unwrap_or_else(|diags| panic!("零字号应保持空输出行为：{diags:?}"));
    }
}

#[test]
fn zero_size_text_and_math_do_not_emit_backdrops() {
    for source in [
        "draw text([0, 0],\"x\") | size(0) | bg('warm');",
        "draw math([0, 0],\"x\") | size(0) | bg('warm');",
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
    let message = match compile(r#"draw text([0, 0],"[x]{color=nosuch}") | size(0);"#) {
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
    let message =
        match compile("draw text([0, 0],\"x\") | size(0) | rotate(30) | bg('warm');") {
            Ok(_) => panic!("旋转文字仍不能配 `bg`"),
            Err(diags) => diags
                .iter()
                .map(|diag| diag.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        };
    assert!(
        message.contains("`bg` only works on unturned text"),
        "{message}"
    );
}

#[test]
fn zero_size_rows_emit_no_items_and_need_no_glyphs() {
    for source in [
        "draw row([0,0],[\"字\"]) | size(0);",
        "draw row([0,0],[\"[字]{cut=bold color=warm}\",formula(\"x^2\")]) | size(0);",
    ] {
        let source = format!("page options() | bbox([[0,0],[100,100]]); {source}");
        let figure = compile(&source).unwrap_or_else(|diags| panic!("{diags:?}"));
        assert!(figure.items.is_empty(), "{source}: {:?}", figure.items);
        assert!(!svg::to_svg(&figure).contains("<text"));
        helixlang::pdf::to_pdf(&figure).expect("零字号不应要求字形");
    }
}

#[test]
fn zero_size_rows_still_validate_their_contents() {
    for source in [
        r#"draw row([0,0],["[x]{color=nosuch}"]) | size(0);"#,
        r#"draw row([0,0],["a\nb"]) | size(0);"#,
        r#"draw row([0,0],[formula("\color{red}x")]) | size(0);"#,
    ] {
        assert!(compile(source).is_err(), "{source}");
    }
}
