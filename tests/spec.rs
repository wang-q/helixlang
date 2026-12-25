//! Run the short conformance tables and the multi-line diagnostic examples.

use helixlang::{
    Execution, Font, Vars, compile, compile_with_source_map, execute, expr::Value,
};

fn cases<const N: usize>(heading: &str, count: usize) -> Vec<[&'static str; N]> {
    let section = include_str!("../docs/spec/cases.md")
        .split_once(heading)
        .unwrap_or_else(|| panic!("missing {heading}"))
        .1
        .split("\n## ")
        .next()
        .unwrap();
    let rows: Vec<_> = section
        .lines()
        .filter(|line| line.starts_with('|'))
        .skip(2)
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().trim_matches('`'))
                .collect::<Vec<_>>()
                .try_into()
                .unwrap_or_else(|_| panic!("expected {N} cells in {line}"))
        })
        .collect();
    assert_eq!(rows.len(), count, "{heading}");
    rows
}

fn first_error(source: &str, line: u32, column: &str, reason: &str) {
    let err = execute(source).expect_err(source);
    let d = &err[0];
    assert_eq!(
        (d.line, d.col),
        (line, column.parse().unwrap()),
        "{source}: {d}"
    );
    assert!(d.msg.contains(reason), "{source}: {d} (expected {reason})");
}

fn check_result(
    source: &str,
    kind: &str,
    text: &str,
    drawing: &str,
    count: &str,
) -> Execution {
    let run = execute(source).expect(source);
    let ty = run.result.as_ref().map_or("—", |v| v.type_name());
    let display = run.result_text().unwrap();
    assert_eq!(
        (ty, display.as_deref().unwrap_or("—")),
        (kind, text),
        "{source}"
    );
    assert_eq!(
        if run.has_drawing() { "有" } else { "无" },
        drawing,
        "{source}"
    );
    assert_eq!(
        run.figure.items.len(),
        count.parse::<usize>().unwrap(),
        "{source}"
    );
    run
}

#[test]
fn values_bindings_and_drawings_are_independent() {
    for [src, kind, text, drawing, count, bindings] in cases("## 返回值与图元", 25)
    {
        let run = check_result(src, kind, text, drawing, count);
        // The table lists only integer bindings.
        let expected = bindings
            .split(',')
            .filter(|pair| *pair != "—")
            .map(|pair| {
                let (name, value) = pair.trim().split_once('=').unwrap();
                (name.to_owned(), Value::Int(value.parse().unwrap()))
            })
            .collect();
        assert_eq!(run.bindings(), &expected, "{src}");
    }
}

#[test]
fn inserting_a_drawing_preserves_the_computation() {
    for [before, after, kind, text, column] in cases("## 插入绘图指令", 5) {
        for (middle, drawing, count) in
            [("", "无", "0"), ("draw circle([0,0],1);", "有", "1")]
        {
            let source = format!("{before}\n{middle}\n{after}");
            if column == "—" {
                check_result(&source, kind, text, drawing, count);
            } else {
                first_error(&source, 3, column, kind);
            }
        }
    }
}

#[test]
fn empty_and_single_iteration_loops_keep_the_original_position() {
    for [body, empty, once, column] in cases("## 循环次数与检查时机", 9) {
        for (input, expected) in [("[]", empty), ("[1]", once)] {
            let source = format!("each {input} as @i {{\n  {body}\n}}");
            match expected {
                "0" | "1" => {
                    check_result(&source, "—", "—", "有", expected);
                }
                reason => first_error(&source, 2, column, reason),
            }
        }
    }
}

#[test]
fn single_line_failures_report_the_documented_column_and_reason() {
    for [src, column, reason] in cases("## 单行错误", 38) {
        first_error(src, 1, column, reason);
    }
}

#[test]
fn errors_in_the_original_source_agree_across_compilation_modes() {
    let examples = include_str!("../docs/spec/diagnostics.md")
        .split("```hxs-error\n")
        .skip(1);
    let mut count = 0;
    for example in examples {
        let (src, output) = example.split_once("\n```\n\n```text\n").unwrap();
        let expected = output.split_once("\n```").unwrap().0;
        let errors = execute(src).expect_err(src);
        let d = &errors[0];
        assert!(d.to_string().starts_with(expected), "{src}: {d}");
        assert_eq!(&compile(src).expect_err(src)[0], d, "{src}");
        let mapped = compile_with_source_map(src, &Vars::new(), Font::builtin());
        assert_eq!(&mapped.expect_err(src)[0], d, "{src}");
        count += 1;
    }
    assert_eq!(count, 11);
}
