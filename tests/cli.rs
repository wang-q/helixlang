//! The `hxs` binary, run for real.
//!
//! The unit tests in `src/bin/hxs.rs` cover destination selection. These
//! tests exercise the batch behavior specified in `docs/spec/output.md`.
//!
//! Every case works in its own directory under the system temp dir, so the
//! tests can run in parallel and leave no files behind.

#![cfg(feature = "cli")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const HXS: &str = env!("CARGO_BIN_EXE_hxs");

/// A figure that compiles, and a broken one that must not take the batch down
/// with it.
const GOOD: &str = "draw line([0, 0],[10, 10], stroke='text');\n";
const BROKEN: &str = "draw line([0, 0]);\n";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hxs-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("建不了临时目录");
    dir
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(HXS)
        .current_dir(dir)
        .args(args)
        .output()
        .expect("hxs 起不来")
}

#[test]
fn calculations_print_values_without_writing_an_implicit_svg() {
    let dir = scratch("program-values");
    for (source, value) in [
        ("10 as @x; @x + 1 // ;", "11\n"),
        ("10 as @x; @x + 1;", ""),
        ("null", "null\n"),
        ("null;", ""),
        ("''", "\n"),
        ("'茶'", "茶\n"),
        (
            "[9007199254740993, null, ['x',true]]",
            "[9007199254740993,null,[\"x\",true]]\n",
        ),
        ("x => @x", "<lambda>\n"),
        ("range(0,3) | map(x=>pow(@x,2))", "[0,1,4]\n"),
    ] {
        fs::write(dir.join("program.hxs"), source).unwrap();
        let out = run(&dir, &["program.hxs"]);
        assert!(out.status.success(), "{source}: {out:?}");
        assert_eq!(String::from_utf8(out.stdout).unwrap(), value, "{source}");
        assert!(out.stderr.is_empty(), "{source}");
        assert!(!dir.join("program.svg").exists());
    }
    fs::write(dir.join("program.svg"), "keep").unwrap();
    fs::write(dir.join("program.hxs"), "count(@rows)").unwrap();
    fs::write(dir.join("rows.tsv"), "x\n1\n2\n").unwrap();
    let out = run(&dir, &["program.hxs", "--data", "rows.tsv"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"2\n");
    assert_eq!(fs::read(dir.join("program.svg")).unwrap(), b"keep");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn mixed_programs_send_only_the_requested_payload_to_stdout() {
    let dir = scratch("mixed-program");
    fs::write(dir.join("mixed.hxs"), format!("{GOOD} 42")).unwrap();
    let out = run(&dir, &["mixed.hxs"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"42\n");
    assert!(String::from_utf8(out.stderr).unwrap().contains("mixed.svg"));
    let svg = fs::read(dir.join("mixed.svg")).unwrap();
    let out = run(&dir, &["mixed.hxs", "--stdout"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, svg);
    assert!(out.stderr.is_empty());
    let out = run(&dir, &["mixed.hxs", "--terminal"]);
    assert!(out.status.success(), "{out:?}");
    assert!(!String::from_utf8(out.stdout).unwrap().contains("42"));
    fs::write(dir.join("plain.hxs"), "2 + 3").unwrap();
    let out = run(&dir, &["plain.hxs", "-o", "empty.svg"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"5\n");
    assert!(
        fs::read_to_string(dir.join("empty.svg"))
            .unwrap()
            .starts_with("<svg")
    );
    fs::write(dir.join("picture.hxs"), GOOD).unwrap();
    let out = run(&dir, &["picture.hxs", "plain.hxs", "mixed.hxs"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"5\n42\n");
    let summaries = String::from_utf8(out.stderr).unwrap();
    assert!(summaries.contains("picture.svg") && summaries.contains("mixed.svg"));
    assert!(!dir.join("plain.svg").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn documented_exports_keep_the_result_separate_from_the_drawing() {
    let dir = scratch("spec-output");
    let mut sources = include_str!("../docs/spec/output.md")
        .split("```hxs\n")
        .skip(1)
        .map(|block| block.split_once("\n```").unwrap().0);
    for name in ["span.hxs", "sum.hxs"] {
        fs::write(dir.join(name), sources.next().unwrap()).unwrap();
    }
    assert!(sources.next().is_none());

    let out = run(&dir, &["span.hxs", "sum.hxs"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"48\n60\n");
    assert!(String::from_utf8(out.stderr).unwrap().contains("span.svg"));
    assert!(!dir.join("sum.svg").exists());
    let svg = fs::read_to_string(dir.join("span.svg")).unwrap();
    assert!(svg.contains(r#"viewBox="-12 -42.5 72.25 36.5""#));
    let out = run(&dir, &["span.hxs", "-s", "-H"]);
    assert!(out.status.success(), "{out:?}");
    let html = String::from_utf8(out.stdout).unwrap();
    assert!(html.starts_with("<!doctype html>") && html.contains(&svg));

    for name in ["span.png", "span.pdf"] {
        let out = run(&dir, &["span.hxs", "-o", name]);
        assert!(out.status.success(), "{out:?}");
        assert_eq!(out.stdout, b"48\n");
    }
    let png = tiny_skia::Pixmap::load_png(dir.join("span.png")).unwrap();
    assert_eq!((png.width(), png.height()), (145, 73));
    let pdf = fs::read(dir.join("span.pdf")).unwrap();
    let pdf = String::from_utf8_lossy(&pdf);
    let (_, page) = pdf.split_once("/MediaBox [").unwrap();
    let bounds: Vec<f32> = page
        .split_once(']')
        .unwrap()
        .0
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    assert_eq!(&bounds[..2], &[0., 0.]);
    assert!((bounds[2] - 34.134).abs() < 0.001);
    assert!((bounds[3] - 17.244).abs() < 0.001);

    let out = run(
        &dir,
        &[
            "span.hxs",
            "--terminal",
            "--ascii",
            "--cols",
            "12",
            "--rows",
            "3",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"            \n  --------  \n            \n");

    let out = run(&dir, &["sum.hxs", "-o", "sum.svg"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"60\n");
    let blank = fs::read_to_string(dir.join("sum.svg")).unwrap();
    assert!(blank.contains(r#"width="1" height="1""#));
    for name in ["sum.png", "sum.pdf", "sum.txt", "sum.ansi"] {
        let out = run(&dir, &["sum.hxs", "-o", name]);
        assert!(!out.status.success(), "{out:?}");
        assert!(out.stdout.is_empty() && !dir.join(name).exists());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn drawings_between_expressions_keep_results_and_diagnostics_separate() {
    let dir = scratch("expression-ranges");
    let path = dir.join("mixed.hxs");
    let image = dir.join("mixed.svg");
    let source = "10 as @x; (n => @x + @n) as @f;
        draw circle([@x,0],2); 30 as @x;
        draw circle([@x,0],2); [@f(1),@x]";
    fs::write(&path, source).unwrap();
    let out = run(&dir, &["mixed.hxs"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(out.stdout, b"[11,30]\n");
    let svg = fs::read_to_string(&image).unwrap();
    assert_eq!(svg.matches("<circle ").count(), 2);
    for (src, kind, position) in [
        (
            "(n=>@n) as @f;\ndraw circle([0,0],1);\nif(true,1,@f())",
            "Arity",
            "3:11",
        ),
        (
            "item([],0);\ndraw circle([0,0],1);\n@缺失",
            "UnknownName",
            "3:1",
        ),
        (
            "each [] as @项 {\n  draw circle([@项,0],abs());\n}",
            "Arity",
            "2:22",
        ),
    ] {
        fs::write(&path, src).unwrap();
        let out = run(&dir, &["mixed.hxs"]);
        assert!(
            !out.status.success() && out.stdout.is_empty(),
            "{src}: {out:?}"
        );
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(
            err.contains(kind) && err.contains(&format!("mixed.hxs:{position} ")),
            "{err}"
        );
        assert_eq!(fs::read_to_string(&image).unwrap(), svg);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn failed_returns_do_not_overwrite_drawings_or_print_a_partial_value() {
    let dir = scratch("failed-result");
    fs::write(dir.join("bad.svg"), "keep").unwrap();
    for (expr, expected) in [("item([],0)", "Bounds"), ("range(0,200000)", "Limit")] {
        fs::write(dir.join("bad.hxs"), format!("{GOOD}{expr}")).unwrap();
        let out = run(&dir, &["bad.hxs"]);
        assert!(!out.status.success() && out.stdout.is_empty(), "{out:?}");
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(err.contains(expected) && err.contains("bad.hxs"), "{err}");
        assert_eq!(fs::read(dir.join("bad.svg")).unwrap(), b"keep");
    }
    let out = run(&dir, &["bad.hxs", "--stdout"]);
    assert!(
        out.status.success() && out.stdout.starts_with(b"<svg"),
        "{out:?}"
    );
    let out = run(&dir, &["bad.hxs", "--scale", "2"]);
    assert!(!out.status.success() && out.stdout.is_empty(), "{out:?}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_batch_writes_one_file_per_input() {
    let dir = scratch("batch");
    fs::write(dir.join("one.hxs"), GOOD).unwrap();
    fs::write(dir.join("two.hxs"), GOOD).unwrap();

    let out = run(&dir, &["one.hxs", "two.hxs", "-o", "out"]);
    assert!(out.status.success(), "批量应该成功：{out:?}");
    assert!(dir.join("out").join("one.svg").is_file());
    assert!(dir.join("out").join("two.svg").is_file());
    let _ = fs::remove_dir_all(&dir);
}

/// Without `-o`, each input keeps its own directory as the output location.
#[test]
fn a_batch_defaults_to_each_source_directory() {
    let dir = scratch("default-output");
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::create_dir_all(dir.join("b")).unwrap();
    fs::write(dir.join("a/one.hxs"), GOOD).unwrap();
    fs::write(dir.join("b/two.hxs"), GOOD).unwrap();

    let out = run(&dir, &["a/one.hxs", "b/two.hxs"]);
    assert!(out.status.success(), "默认位置按源文件分开：{out:?}");
    assert!(dir.join("a/one.svg").is_file());
    assert!(dir.join("b/two.svg").is_file());
    let _ = fs::remove_dir_all(&dir);
}

/// A file path cannot be the destination for more than one batch input.
#[test]
fn a_batch_refuses_one_shared_file_destination() {
    let dir = scratch("shared-output");
    fs::write(dir.join("one.hxs"), GOOD).unwrap();
    fs::write(dir.join("two.hxs"), GOOD).unwrap();

    let out = run(&dir, &["one.hxs", "two.hxs", "-o", "out.svg"]);
    assert!(!out.status.success(), "不能让后一张覆盖前一张：{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("With multiple inputs, `-o` must name a directory"),
        "要说明批量输出需要目录：{out:?}"
    );
    assert!(!dir.join("out.svg").exists(), "拒绝时不能留下半批结果");
    let _ = fs::remove_dir_all(&dir);
}

/// Directory outputs still collide when two input files have the same stem.
#[test]
fn a_batch_refuses_duplicate_stems_in_one_output_directory() {
    let dir = scratch("duplicate-stems");
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::create_dir_all(dir.join("b")).unwrap();
    fs::write(dir.join("a/fig.hxs"), GOOD).unwrap();
    fs::write(dir.join("b/fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["a/fig.hxs", "b/fig.hxs", "-o", "out"]);
    assert!(!out.status.success(), "同名输出不能静默覆盖：{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("Multiple inputs share the same output path"),
        "要指出目标冲突：{out:?}"
    );
    assert!(
        !dir.join("out/fig.svg").exists(),
        "检测冲突应发生在开始写出之前"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn one_broken_source_leaves_the_rest_written() {
    let dir = scratch("broken");
    fs::write(dir.join("good.hxs"), GOOD).unwrap();
    fs::write(dir.join("bad.hxs"), BROKEN).unwrap();

    let out = run(&dir, &["bad.hxs", "good.hxs", "-o", "out"]);
    assert!(!out.status.success(), "有一个坏文件，退出码要非零");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("bad.hxs"),
        "诊断要带文件名，批量里才知道是哪一份：{stderr}"
    );
    assert!(
        dir.join("out").join("good.svg").is_file(),
        "坏文件不该连累后面的"
    );
    assert!(!dir.join("out").join("bad.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

/// A write failure is isolated to that input; later batch outputs still land.
#[test]
fn one_failed_output_does_not_stop_the_batch() {
    let dir = scratch("write-failure");
    fs::write(dir.join("one.hxs"), GOOD).unwrap();
    fs::write(dir.join("two.hxs"), GOOD).unwrap();
    fs::create_dir_all(dir.join("out/one.svg")).unwrap();

    let out = run(&dir, &["one.hxs", "two.hxs", "-o", "out"]);
    assert!(!out.status.success(), "一个输出失败后退出码非零：{out:?}");
    let expected = format!(
        "Cannot write {}",
        Path::new("out").join("one.svg").display()
    );
    assert!(
        String::from_utf8_lossy(&out.stderr).contains(&expected),
        "要指出失败的输出路径：{out:?}"
    );
    assert!(
        dir.join("out/two.svg").is_file(),
        "前一个输出失败不应阻止后一个"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn stdout_refuses_more_than_one_input() {
    let dir = scratch("stdout");
    fs::write(dir.join("one.hxs"), GOOD).unwrap();
    fs::write(dir.join("two.hxs"), GOOD).unwrap();

    let out = run(&dir, &["one.hxs", "two.hxs", "-s"]);
    assert!(!out.status.success(), "两个输入不能都塞进 stdout");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("`--stdout` takes only one input"),
        "要说清为什么拒绝"
    );
    assert!(out.stdout.is_empty(), "被拒绝时不该写半截 SVG");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn stdout_cannot_be_combined_with_an_output_path() {
    let dir = scratch("stdout-out");
    fs::write(dir.join("one.hxs"), GOOD).unwrap();

    let out = run(&dir, &["one.hxs", "-s", "-o", "out.svg"]);
    assert!(
        !out.status.success(),
        "stdout and -o are exclusive: {out:?}"
    );
    assert!(
        out.stdout.is_empty(),
        "conflicting output modes write nothing"
    );
    assert!(!dir.join("out.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_out_with_an_html_extension_is_one_page() {
    let dir = scratch("html");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "-o", "page.html", "-H"]);
    assert!(out.status.success(), "{out:?}");
    let page = fs::read_to_string(dir.join("page.html")).unwrap();
    assert!(page.contains("<svg"), "HTML 里要嵌着那张 SVG");
    assert!(page.contains("<!doctype html>"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_pdf_flag_writes_one_page() {
    let dir = scratch("pdf");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "--pdf"]);
    assert!(out.status.success(), "{out:?}");
    let bytes = fs::read(dir.join("fig.pdf")).unwrap();
    assert!(bytes.starts_with(b"%PDF-"), "写的要是 PDF");
    let _ = fs::remove_dir_all(&dir);
}

/// A directory output keeps the input stem and adds the selected PDF suffix.
#[test]
fn a_pdf_flag_with_an_output_directory_adds_the_input_stem() {
    let dir = scratch("pdf-directory");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "--pdf", "-o", "out/"]);
    assert!(out.status.success(), "{out:?}");
    assert!(
        fs::read(dir.join("out/fig.pdf"))
            .unwrap()
            .starts_with(b"%PDF-")
    );
    let _ = fs::remove_dir_all(&dir);
}

/// An HTML directory output follows the same rule as PDF and SVG.
#[test]
fn an_html_flag_with_an_output_directory_adds_the_input_stem() {
    let dir = scratch("html-directory");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "-H", "-o", "out"]);
    assert!(out.status.success(), "{out:?}");
    let page = fs::read_to_string(dir.join("out/fig.html")).unwrap();
    assert!(page.contains("<!doctype html>"), "{page}");
    let _ = fs::remove_dir_all(&dir);
}

/// A `.pdf` destination selects the same writer as `--pdf`.
#[test]
fn a_pdf_extension_selects_the_pdf_writer() {
    let dir = scratch("pdf-extension");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "-o", "fig.pdf"]);
    assert!(out.status.success(), "{out:?}");
    let bytes = fs::read(dir.join("fig.pdf")).unwrap();
    assert!(bytes.starts_with(b"%PDF-"), "写的要是 PDF");
    let _ = fs::remove_dir_all(&dir);
}

/// `--pdf` 不能悄悄写出一份 SVG。
#[test]
fn a_pdf_flag_with_an_svg_name_is_an_error() {
    let dir = scratch("pdf-name");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "--pdf", "-o", "fig.svg"]);
    assert!(!out.status.success(), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--pdf"), "{stderr}");
    let _ = fs::remove_dir_all(&dir);
}

/// An explicit HTML request must not turn into a PDF because of the suffix.
#[test]
fn an_html_flag_with_a_pdf_name_is_an_error() {
    let dir = scratch("html-pdf-name");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "-H", "-o", "fig.pdf"]);
    assert!(!out.status.success(), "`-H` 不该被扩展名静默覆盖：{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("`-H` cannot write a `.pdf` file"),
        "要指出格式冲突：{out:?}"
    );
    assert!(!dir.join("fig.pdf").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_html_flag_with_an_svg_name_is_an_error() {
    let dir = scratch("html-svg-name");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "-H", "-o", "fig.svg"]);
    assert!(
        !out.status.success(),
        "HTML must not be written as SVG: {out:?}"
    );
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("`-H` requires a `.html` output path"),
        "要指出扩展名冲突：{out:?}"
    );
    assert!(!dir.join("fig.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn html_extension_selects_a_page() {
    let dir = scratch("svg-html-name");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();
    assert!(run(&dir, &["fig.hxs", "-o", "fig.html"]).status.success());
    assert!(
        fs::read_to_string(dir.join("fig.html"))
            .unwrap()
            .contains("<!doctype html>")
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_data_file_becomes_a_table_the_figure_can_read() {
    let dir = scratch("data");
    fs::write(dir.join("t.tsv"), "pos\tdepth\n0\t12.5\n").unwrap();
    fs::write(
        dir.join("fig.hxs"),
        "each @t as @r { draw text([0, 0],@r:depth); }\n",
    )
    .unwrap();

    let out = run(&dir, &["fig.hxs", "--data", "t.tsv", "-o", "fig.svg"]);
    assert!(out.status.success(), "{out:?}");
    let svg = fs::read_to_string(dir.join("fig.svg")).unwrap();
    assert!(svg.contains("12.5"), "表里的数要印在图上：{svg}");
    let _ = fs::remove_dir_all(&dir);
}

/// 表坏了就停在表上，带文件名与行号，不写半截 SVG。
#[test]
fn a_broken_table_stops_before_the_figure() {
    let dir = scratch("bad-table");
    fs::write(dir.join("t.tsv"), "pos\tdepth\n0\t12\n1\n").unwrap();
    fs::write(
        dir.join("fig.hxs"),
        "each @t as @r { draw text([0, 0],@r:depth); }\n",
    )
    .unwrap();

    let out = run(&dir, &["fig.hxs", "--data", "t.tsv"]);
    assert!(!out.status.success(), "表坏了就不该出图");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("t.tsv"), "要说清是哪张表：{stderr}");
    assert!(stderr.contains("3"), "要说清是第几行：{stderr}");
    assert!(stderr.contains("the header has 2 columns"), "{stderr}");
    assert!(!dir.join("fig.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_missing_data_file_is_named() {
    let dir = scratch("no-table");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "--data", "nope.tsv"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("nope.tsv"),
        "{out:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_data_read_does_not_stop_the_batch() {
    let dir = scratch("batch-no-table");
    fs::write(dir.join("one.hxs"), GOOD).unwrap();
    fs::write(dir.join("two.hxs"), GOOD).unwrap();

    let out = run(
        &dir,
        &["one.hxs", "two.hxs", "--data", "nope.tsv", "-o", "out"],
    );
    assert!(!out.status.success(), "表读入失败应使批次失败：{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        stderr.matches("nope.tsv").count(),
        2,
        "两个输入都尝试读表：{stderr}"
    );
    assert!(!dir.join("out/one.svg").exists());
    assert!(!dir.join("out/two.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

/// 文件名不是标识符：图里写不出 `$2x`，所以整张表都不收。
#[test]
fn a_table_name_the_language_cannot_spell_is_refused() {
    let dir = scratch("bad-name");
    fs::write(dir.join("2x.tsv"), "pos\n0\n").unwrap();
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "--data", "2x.tsv"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("is not an identifier"), "{stderr}");
    assert!(stderr.contains("2x"), "{stderr}");
    let _ = fs::remove_dir_all(&dir);
}

/// 两张表算出一个名字：后一张不覆盖前一张。
#[test]
fn two_files_with_one_stem_are_refused() {
    let dir = scratch("two-tables");
    fs::write(dir.join("a.tsv"), "pos\n0\n").unwrap();
    fs::write(dir.join("a.txt"), "pos\n1\n").unwrap();
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();

    let out = run(&dir, &["fig.hxs", "--data", "a.tsv", "--data", "a.txt"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("is already in use"),
        "{out:?}"
    );
    assert!(!dir.join("fig.svg").exists(), "数据预检失败时不输出图");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn table_name_collisions_are_reported_before_either_table_is_read() {
    let dir = scratch("duplicate-table-before-read");
    fs::write(dir.join("a.tsv"), "malformed header\n").unwrap();
    fs::write(dir.join("a.txt"), "also malformed\n").unwrap();
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();
    let out = run(&dir, &["fig.hxs", "--data", "a.tsv", "--data", "a.txt"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("is already in use"), "{stderr}");
    assert!(
        !stderr.contains("not an identifier"),
        "先检查重名，再读表：{stderr}"
    );
    assert!(!dir.join("fig.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn output_collision_preflight_precedes_missing_inputs() {
    let dir = scratch("output-preflight-order");
    fs::create_dir_all(dir.join("one")).unwrap();
    fs::create_dir_all(dir.join("missing")).unwrap();
    fs::write(dir.join("one/fig.hxs"), GOOD).unwrap();
    let out = run(&dir, &["one/fig.hxs", "missing/fig.hxs", "-o", "out"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("Multiple inputs share the same output path"),
        "{stderr}"
    );
    assert!(
        !stderr.contains("missing.hxs"),
        "路径预检先于读取：{stderr}"
    );
    assert!(!dir.join("out/fig.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn relative_and_absolute_sources_cannot_share_an_output() {
    let dir = scratch("relative-absolute-output");
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();
    let absolute = dir.join("fig.hxs");
    let out = run(&dir, &["fig.hxs", absolute.to_str().unwrap()]);
    assert!(!out.status.success(), "同一目标的两种路径应当冲突：{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("Multiple inputs share the same output path")
    );
    assert!(!dir.join("fig.svg").exists(), "检查必须发生在写入前");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_pdf_export_failure_names_its_source_and_keeps_the_batch_running() {
    let dir = scratch("pdf-export-batch");
    fs::write(dir.join("bad.hxs"), "draw text([0,0],\"字\");").unwrap();
    fs::write(dir.join("good.hxs"), GOOD).unwrap();
    let out = run(&dir, &["bad.hxs", "good.hxs", "--pdf"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{out:?}");
    assert!(stderr.contains("bad.hxs: PDF writer"), "{stderr}");
    assert!(!dir.join("bad.pdf").exists());
    assert!(
        fs::read(dir.join("good.pdf"))
            .unwrap()
            .starts_with(b"%PDF-")
    );
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn directory_aliases_cannot_hide_duplicate_outputs() {
    let dir = scratch("symlink-directory-output");
    fs::create_dir(dir.join("real")).unwrap();
    fs::write(dir.join("real/fig.hxs"), GOOD).unwrap();
    std::os::unix::fs::symlink("real", dir.join("alias")).unwrap();
    let out = run(&dir, &["real/fig.hxs", "alias/fig.hxs"]);
    assert!(!out.status.success(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("Multiple inputs share the same output path")
    );
    assert!(!dir.join("real/fig.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn output_file_aliases_are_checked_before_writing_even_if_dangling() {
    for existing in [false, true] {
        let dir = scratch(if existing {
            "symlink-file-output"
        } else {
            "dangling-output"
        });
        fs::write(dir.join("first.hxs"), GOOD).unwrap();
        fs::write(dir.join("second.hxs"), GOOD).unwrap();
        if existing {
            fs::write(dir.join("first.svg"), "existing asset").unwrap();
        }
        std::os::unix::fs::symlink("first.svg", dir.join("second.svg")).unwrap();
        let out = run(&dir, &["first.hxs", "second.hxs"]);
        assert!(!out.status.success(), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr)
                .contains("Multiple inputs share the same output path")
        );
        if existing {
            assert_eq!(
                fs::read_to_string(dir.join("first.svg")).unwrap(),
                "existing asset"
            );
        } else {
            assert!(!dir.join("first.svg").exists());
        }
        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(unix)]
#[test]
fn parent_components_follow_the_symlink_target_before_ascending() {
    let dir = scratch("symlink-parent-output");
    fs::create_dir_all(dir.join("actual/deep")).unwrap();
    fs::write(dir.join("actual/fig.hxs"), GOOD).unwrap();
    fs::write(dir.join("fig.hxs"), GOOD).unwrap();
    std::os::unix::fs::symlink("actual/deep", dir.join("alias")).unwrap();
    let out = run(&dir, &["alias/../fig.hxs", "fig.hxs"]);
    assert!(out.status.success(), "不同输出不应误报冲突：{out:?}");
    assert!(dir.join("actual/fig.svg").exists());
    assert!(dir.join("fig.svg").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn svg_outline_applies_to_html_and_stdout_but_never_pdf() {
    let dir = scratch("svg-outline");
    fs::write(dir.join("a.hxs"), r#"draw text([0,0],"test");"#).unwrap();
    for args in [
        vec!["a.hxs", "--svg-outline", "--stdout"],
        vec!["a.hxs", "--svg-outline", "--stdout", "-H"],
    ] {
        let out = run(&dir, &args);
        assert!(out.status.success(), "{:?}", out.stderr);
        let s = String::from_utf8(out.stdout).unwrap();
        assert!(s.contains("<use ") && !s.contains("<text"));
        assert_eq!(s.contains("<!doctype html>"), args.contains(&"-H"));
    }
    for args in [
        vec!["a.hxs", "--svg-outline", "--pdf"],
        vec!["a.hxs", "--svg-outline", "-o", "a.pdf"],
    ] {
        assert!(!run(&dir, &args).status.success());
        assert!(!dir.join("a.pdf").exists());
    }
    assert!(run(&dir, &["a.hxs", "--svg-outline"]).status.success());
    let saved = fs::read_to_string(dir.join("a.svg")).unwrap();
    assert!(saved.contains("<use "));
    fs::write(dir.join("a.hxs"), r#"draw text([0,0],"树");"#).unwrap();
    let missing = run(&dir, &["a.hxs", "--svg-outline"]);
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("U+6811"));
    assert_eq!(fs::read_to_string(dir.join("a.svg")).unwrap(), saved);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn svg_embed_keeps_text_and_rejects_conflicts() {
    let dir = scratch("svg-embed");
    fs::write(dir.join("a.hxs"), r#"draw text([0,0],"Test");"#).unwrap();
    for arg in ["--svg-outline", "--pdf"] {
        assert!(!run(&dir, &["a.hxs", "--svg-embed", arg]).status.success());
    }
    assert!(
        !run(&dir, &["a.hxs", "--svg-embed", "-o", "a.pdf"])
            .status
            .success()
    );
    assert!(!dir.join("a.pdf").exists());
    let out = run(&dir, &["a.hxs", "--svg-embed", "--stdout", "-H"]);
    assert!(out.status.success());
    let html = String::from_utf8(out.stdout).unwrap();
    assert!(
        html.contains("<!doctype html>")
            && html.contains("@font-face")
            && html.contains(">Test</text>")
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn pdf_metadata_requires_pdf_output() {
    let dir = scratch("pdf-metadata");
    fs::write(dir.join("one.hxs"), GOOD).unwrap();
    for flag in ["--pdf-title", "--pdf-author", "--pdf-subject", "--pdf-alt"] {
        for mode in [vec![], vec!["--stdout"], vec!["-H"]] {
            let mut args = vec!["one.hxs", flag, "Tree"];
            args.extend(mode);
            let out = run(&dir, &args);
            assert!(!out.status.success() && out.stdout.is_empty());
            assert!(
                String::from_utf8_lossy(&out.stderr).contains("requires PDF output")
            );
        }
    }
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    let out = run(
        &dir,
        &[
            "one.hxs",
            "-o",
            "one.pdf",
            "--pdf-title",
            "树",
            "--pdf-author",
            "Ada",
            "--pdf-subject",
            "Trees",
            "--pdf-alt",
            "Four leaves",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let bytes = fs::read(dir.join("one.pdf")).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Title <FEFF6811>"));
    assert!(text.contains("/Alt (Four leaves)"));
    assert!(text.contains("/Author (Ada)") && text.contains("/Subject (Trees)"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn subset_is_exclusive_and_works_in_html() {
    let dir = scratch("svg-subset");
    fs::write(dir.join("one.hxs"), "draw text([0,0],\"Test\");").unwrap();
    for arg in ["--svg-embed", "--svg-outline", "--pdf"] {
        assert!(
            !run(&dir, &["one.hxs", "--svg-subset", arg])
                .status
                .success()
        );
    }
    let out = run(&dir, &["one.hxs", "--svg-subset", "-H", "--stdout"]);
    assert!(out.status.success());
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("data:font/ttf;base64,")
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn png_extension_and_batch_scale() {
    let dir = scratch("png");
    for name in ["a.hxs", "b.hxs"] {
        fs::write(
            dir.join(name),
            "page options(bbox=[[0,0],[10,20]]); draw circle([5,5],2, fill='accent');",
        )
        .unwrap();
    }
    assert!(run(&dir, &["a.hxs", "-o", "a.PNG"]).status.success());
    assert!(
        run(
            &dir,
            &["a.hxs", "b.hxs", "--png", "--scale", "3", "-o", "batch"]
        )
        .status
        .success()
    );
    for (name, w) in [("a.PNG", 20), ("batch/a.png", 30), ("batch/b.png", 30)] {
        let p = tiny_skia::Pixmap::load_png(dir.join(name)).unwrap();
        assert_eq!((p.width(), p.height()), (w, w * 2));
    }
    for args in [
        ["--scale", "0", "-o", "bad.png"],
        ["--scale", "2", "-o", "bad.svg"],
        ["--svg-outline", "--scale=2", "-o", "bad.png"],
        ["--png", "--scale=2", "-o", "bad.pdf"],
    ] {
        assert!(
            !run(&dir, &[&["a.hxs"][..], &args].concat())
                .status
                .success()
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn batch_keeps_dots_in_source_stems() {
    let dir = scratch("versioned-stems");
    for name in ["sample.v1.hxs", "sample.v2.hxs"] {
        fs::write(dir.join(name), GOOD).unwrap();
    }
    let out = run(
        &dir,
        &["sample.v1.hxs", "sample.v2.hxs", "--png", "-o", "out"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for name in ["sample.v1.png", "sample.v2.png"] {
        assert!(dir.join("out").join(name).is_file());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn invalid_drawing_text_does_not_write_svg() {
    let dir = scratch("xml-text");
    fs::write(dir.join("bad.hxs"), "draw text([0,0],'A\u{ffff}B');").unwrap();
    let output = run(&dir, &["bad.hxs", "-o", "bad.svg"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("U+FFFF"));
    assert!(!dir.join("bad.svg").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn project_files_are_isolated_from_output() {
    let dir = scratch("imports");
    fs::create_dir(dir.join("lib")).unwrap();
    fs::write(
        dir.join("main.hxs"),
        "import('lib/a.hxs') as @f; draw @f(2);",
    )
    .unwrap();
    fs::write(dir.join("lib/a.hxs"), "import('../dot.hxs') as @dot; @dot").unwrap();
    let dot = dir.join("dot.hxs");
    let source = "r=>circle([0,0],@r)";
    fs::write(&dot, source).unwrap();
    let out = run(&dir, &["main.hxs"]);
    assert!(out.status.success(), "{out:?}");
    let svg = fs::read(dir.join("main.svg")).unwrap();
    fs::hard_link(&dot, dir.join("alias.svg")).unwrap();
    for name in ["dot.hxs", "alias.svg", "main.hxs"] {
        assert!(!run(&dir, &["main.hxs", "-o", name]).status.success());
        assert_eq!(fs::read_to_string(&dot).unwrap(), source);
    }
    fs::write(&dot, "int('bad')").unwrap();
    assert!(!run(&dir, &["main.hxs"]).status.success());
    assert_eq!(fs::read(dir.join("main.svg")).unwrap(), svg);
    #[cfg(unix)]
    {
        fs::write(dir.join("lib/main.hxs"), "import('./link.hxs') as @x; @x").unwrap();
        std::os::unix::fs::symlink("../dot.hxs", dir.join("lib/link.hxs")).unwrap();
        fs::write(dot, "1").unwrap();
        assert!(!run(&dir, &["lib/main.hxs"]).status.success());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn project_and_standard_marks_can_be_compared_in_one_drawing() {
    let dir = scratch("marks-namesake");
    let lesson = include_str!("../docs/LESSONS.md")
        .split_once("## 改了图稿旁的库，出图没有变化")
        .unwrap()
        .1
        .split_once("```hxs\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let local = helixlang_engine::test_support::bundled_source("geom/marks.hxs")
        .unwrap()
        .replace(r#"stroke="text""#, r#"stroke="accent""#);
    fs::write(dir.join("plot.hxs"), local).unwrap();
    fs::write(dir.join("main.hxs"), lesson).unwrap();
    let output = run(&dir, &["main.hxs", "--profile"]);
    assert!(output.status.success(), "{output:?}");
    let profile = String::from_utf8(output.stderr).unwrap();
    assert!(
        profile.contains(" std:geom/marks.hxs:") && profile.contains(" plot.hxs:"),
        "{profile}"
    );
    let svg = fs::read_to_string(dir.join("main.svg")).unwrap();
    let bars: Vec<_> = svg
        .lines()
        .filter(|line| line.starts_with("<path "))
        .collect();
    assert_eq!(bars.len(), 2);
    assert!(bars[0].contains(r##"stroke="#f2f7ff""##));
    assert!(bars[1].contains(r##"stroke="#73d9ff""##));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn project_table_matches_virtual_files() {
    let dir = scratch("library-table");
    let main =
        "import('./dot.hxs') as @dot;\neach @rows as @row {\ndraw @dot(@row:x);\n}";
    let tsv = "x\n3\n";
    fs::write(dir.join("main.hxs"), main).unwrap();
    fs::write(dir.join("rows.tsv"), tsv).unwrap();
    let vars = helixlang::Vars::from([(
        "rows".into(),
        helixlang::table::read(tsv).unwrap().rows,
    )]);
    for radius in [2, 4] {
        let dot = format!("x => circle([@x,0],{radius})");
        fs::write(dir.join("dot.hxs"), &dot).unwrap();
        let out = run(&dir, &["main.hxs", "--data", "rows.tsv"]);
        assert!(out.status.success(), "{out:?}");
        let files = [("main.hxs".into(), main.into()), ("dot.hxs".into(), dot)].into();
        let mapped = helixlang::compile_files(
            "main.hxs",
            &files,
            &vars,
            helixlang::Font::builtin(),
        )
        .unwrap();
        let actual = fs::read_to_string(dir.join("main.svg")).unwrap();
        assert_eq!(actual, helixlang::svg::to_svg(mapped.figure()));
        assert_eq!(
            actual,
            helixlang::svg::to_svg(
                &helixlang::compile(&format!("draw circle([3,0],{radius});")).unwrap()
            )
        );
    }
    fs::write(dir.join("dot.hxs"), "x =>\n  int('bad')").unwrap();
    let out = run(&dir, &["main.hxs", "--data", "rows.tsv"]);
    let err = String::from_utf8(out.stderr).unwrap();
    for part in ["dot.hxs:2:3", "Type", "main.hxs:3:6"] {
        assert!(err.contains(part), "{err}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn profile_keeps_payloads_and_combines_loop_visits() {
    let dir = scratch("profile-loop");
    fs::write(
        dir.join("loop.hxs"),
        "each [1,2,3] as @x {\n  draw circle([@x,0],1);\n}",
    )
    .unwrap();
    let plain = run(&dir, &["loop.hxs", "--stdout"]);
    let out = run(&dir, &["loop.hxs", "--stdout", "--profile"]);
    let report = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{report}");
    assert_eq!(plain.stdout, out.stdout);
    assert!(report.contains("loop.hxs:2:8  visits=3"), "{report}");
    assert!(report.contains("budgets=4"), "{report}");
    fs::write(dir.join("calc.hxs"), "'private-value' as @名; str:len(@名)").unwrap();
    let out = run(&dir, &["calc.hxs", "--profile"]);
    let report = String::from_utf8(out.stderr).unwrap();
    assert_eq!(out.stdout, b"13\n");
    assert!(report.contains("calc.hxs:1:24"), "{report}");
    assert!(!report.contains("private-value"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn profile_includes_library_initialization_and_failed_calls() {
    let dir = scratch("profile-lib");
    let file = dir.join("lib.hxs");
    fs::write(
        dir.join("main.hxs"),
        "import('./lib.hxs') as @f; map([2,3],x => @f(@x))",
    )
    .unwrap();
    fs::write(&file, "x => len(range(0,@x))").unwrap();
    let out = run(&dir, &["main.hxs", "--profile"]);
    let report = String::from_utf8(out.stderr).unwrap();
    assert!(out.status.success(), "{report}");
    assert!(report.contains("lib.hxs:1:6  visits=2"), "{report}");
    assert!(report.contains("budgets=1"), "{report}");
    for body in ["int('secret')", "x => int('secret')", "range(0,1000001)"] {
        fs::write(&file, body).unwrap();
        let plain = run(&dir, &["main.hxs"]);
        let out = run(&dir, &["main.hxs", "--profile"]);
        assert!(!plain.status.success());
        assert_eq!(plain.status, out.status);
        assert_eq!(plain.stdout, out.stdout);
        assert!(out.stderr.ends_with(&plain.stderr));
        let report = String::from_utf8(out.stderr).unwrap();
        assert!(
            report.contains("lib.hxs:1:") && report.contains("visits=1"),
            "{report}"
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn profiling_preserves_independent_and_shared_limits() {
    let dir = scratch("profile-limits");
    let mut blocks = include_str!("../docs/spec/output.md")
        .split_once("### 求值工作量")
        .unwrap()
        .1
        .split("```text\n")
        .skip(1)
        .map(|part| part.split_once("```").unwrap().0);
    let circles = blocks.next().unwrap();
    let documented = blocks.next().unwrap();
    fs::write(dir.join("main.hxs"), circles).unwrap();
    fs::write(
        dir.join("imported.hxs"),
        format!("import('./lib.hxs') as @lib;\n{circles}"),
    )
    .unwrap();
    fs::write(dir.join("lib.hxs"), "1").unwrap();
    for (input, success, budgets) in [("main.hxs", true, 2), ("imported.hxs", false, 1)]
    {
        assert!(run(&dir, &[input, "--stdout"]).status.success());
        let plain = run(&dir, &[input, "--stdout", "--work-limit", "1000000"]);
        let profiled = run(
            &dir,
            &[input, "--stdout", "--profile", "--work-limit", "1000000"],
        );
        assert_eq!(plain.status.success(), success);
        assert_eq!(profiled.status, plain.status);
        assert_eq!(profiled.stdout, plain.stdout);
        assert!(profiled.stderr.ends_with(&plain.stderr));
        let report = String::from_utf8(profiled.stderr).unwrap();
        assert!(report.contains(&format!("budgets={budgets}")), "{report}");
        if success {
            assert!(report.starts_with(documented), "{report}");
        } else {
            assert!(report.contains("work budget exhausted"), "{report}");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn work_limit_controls_plain_and_profiled_inputs() {
    let dir = scratch("work-limit");
    fs::write(dir.join("main.hxs"), "abs(7)").unwrap();
    for limit in ["0", "1", "-1", "18446744073709551616", "oops"] {
        let out = run(&dir, &["main.hxs", "--work-limit", limit]);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        let err = String::from_utf8(out.stderr).unwrap();
        assert!(
            err.contains(if matches!(limit, "0" | "1") {
                "work budget exhausted"
            } else {
                "--work-limit"
            }),
            "{err}"
        );
    }
    let out = run(&dir, &["main.hxs", "--work-limit", "2", "--profile"]);
    assert!(out.status.success(), "{:?}", out);
    assert_eq!(out.stdout, b"7\n");
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("charged=2 ")
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn work_limit_is_per_input_and_can_exceed_the_native_default() {
    let dir = scratch("work-per-input");
    for name in ["a.hxs", "b.hxs"] {
        fs::write(dir.join(name), "len(range(0,10000000))").unwrap();
    }
    let out = run(&dir, &["a.hxs"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("work budget exhausted"));
    let out = run(
        &dir,
        &["a.hxs", "b.hxs", "--work-limit", "10000004", "--profile"],
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stderr)
            .matches("charged=10000004 ")
            .count(),
        2
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn show_bounds_overlays_the_original_page_items_and_named_positions() {
    let dir = scratch("show-bounds");
    let file = "page options(bbox=[[0,0],[40,30]]);
        draw point([4,7],'in<&>');
        draw group(name='unit') { draw line([-12,0],[48,10]); }
        draw text([60,20],'Outside');";
    fs::write(dir.join("frame.hxs"), file).unwrap();
    for opts in [
        vec![],
        vec!["--svg-outline"],
        vec!["--svg-subset"],
        vec!["-H"],
    ] {
        let mut args = vec!["frame.hxs", "--stdout"];
        args.extend(opts.clone());
        let plain = run(&dir, &args);
        args.push("--show-bounds");
        let output = run(&dir, &args);
        assert!(
            output.status.success(),
            "{:?}",
            String::from_utf8_lossy(&output.stderr)
        );
        let original = String::from_utf8(plain.stdout).unwrap();
        let debug = String::from_utf8(output.stdout).unwrap();
        assert!(original.contains("viewBox=\"0 -30 40 30\""));
        assert!(!original.contains("data-hxs-bounds"));
        assert!(!debug.contains("viewBox=\"0 -30 40 30\""));
        for role in ["item", "page", "name"] {
            assert!(debug.contains(&format!("data-hxs-bounds=\"{role}\"")));
        }
        assert!(debug.contains("in&lt;&amp;&gt;") && debug.contains("unit"));
        assert_eq!(debug.matches("</svg>").count(), 1);
        assert_eq!(debug.contains("type=\"checkbox\""), opts.contains(&"-H"));
        args.pop();
        assert_eq!(run(&dir, &args).stdout, original.as_bytes());
    }
    for out in ["bad.pdf", "bad.png", "bad.txt", "bad.ansi"] {
        let output = run(&dir, &["frame.hxs", "--show-bounds", "-o", out]);
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--show-bounds"));
        assert!(!dir.join(out).exists());
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn show_bounds_keeps_an_unpainted_position_visible_on_an_empty_page() {
    let dir = scratch("empty-bounds");
    fs::write(dir.join("point.hxs"), "draw point([210,70],'x');").unwrap();
    let output = run(&dir, &["point.hxs", "--stdout", "--show-bounds"]);
    assert!(output.status.success());
    let doc = String::from_utf8(output.stdout).unwrap();
    assert!(doc.contains("<title>x [210, 70]</title>"));
    assert!(doc.contains("<title>Page [0, 0] – [0, 0]</title>"));
    assert!(!doc.contains("NaN") && !doc.contains("inf"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn column_bins_use_the_file_stem_and_return_the_complete_matrix() {
    let dir = scratch("column-bins");
    fs::write(dir.join("values.tsv"), "x\ty\n0\t0\n2\t2\n1\t0\n").unwrap();
    fs::write(
        dir.join("bins.hxs"),
        "bin_counts(@values,'x',[0,1,2],'y',[0,1,2])",
    )
    .unwrap();
    let output = run(&dir, &["bins.hxs", "--columns", "values.tsv"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"[[1,1],[0,1]]\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bounds_inspection_reports_the_first_pair_of_overlapping_data_labels() {
    let dir = scratch("chart-labels");
    let src = "import('plot.hxs') as @plot;
        draw chart([0,0],[200,100],x_axis=options(categorical=true))
          | bar(x=['East','West'],y=[3,4],labels=['A','B'])
          | scatter(x=['West'],y=[4],r=2,labels=['C']);";
    fs::write(dir.join("chart.hxs"), src).unwrap();
    let plain = run(&dir, &["chart.hxs", "--stdout"]);
    assert!(plain.status.success());
    assert!(!String::from_utf8_lossy(&plain.stderr).contains("overlap"));
    let inspect = run(&dir, &["chart.hxs", "--stdout", "--show-bounds"]);
    let err = String::from_utf8_lossy(&inspect.stderr);
    assert!(inspect.status.success(), "{err}");
    assert!(
        err.contains("series 1 row 2")
            && err.contains("series 2 row 1")
            && err.contains("overlap"),
        "{err}"
    );
    let svg = String::from_utf8(inspect.stdout).unwrap();
    for text in [">A</text>", ">B</text>", ">C</text>"] {
        assert!(svg.contains(text));
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn svg_alternative_text_is_independent_of_font_mode_and_page_title() {
    let dir = scratch("svg-alt");
    fs::write(dir.join("a.hxs"), r#"draw text([0,0],"A");"#).unwrap();
    let alt = "增长 \"A\" < 4 & 6 > 5\n第二行";
    let attribute = " role=\"img\" aria-label=\"增长 &quot;A&quot; &lt; 4 &amp; 6 &gt; 5&#10;第二行\"";
    for mode in [
        "",
        "--svg-outline",
        "--svg-embed",
        "--svg-subset",
        "--show-bounds",
    ] {
        for html in [false, true] {
            let mut args = vec!["a.hxs", "--stdout"];
            if !mode.is_empty() {
                args.push(mode);
            }
            if html {
                args.push("-H");
            }
            let plain = run(&dir, &args);
            assert!(plain.status.success());
            args.extend(["--svg-alt", alt]);
            let out = run(&dir, &args);
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            let body = String::from_utf8(out.stdout).unwrap();
            assert_eq!(body.matches(attribute).count(), 1, "{args:?}");
            assert_eq!(body.contains("<title>a.hxs</title>"), html);
            assert_eq!(body.replace(attribute, "").into_bytes(), plain.stdout);
        }
    }
    for name in ["a.svg", "a.html"] {
        let out = run(&dir, &["a.hxs", "-o", name, "--svg-alt", alt]);
        assert!(out.status.success());
        assert!(
            fs::read_to_string(dir.join(name))
                .unwrap()
                .contains(attribute)
        );
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn svg_alt_fails_before_overwriting_files_or_printing_other_formats() {
    let dir = scratch("svg-alt-invalid");
    fs::write(dir.join("a.hxs"), GOOD).unwrap();
    fs::write(dir.join("a.svg"), "keep").unwrap();
    for bad in ["", " \t\n", "x\u{0001}y"] {
        let out = run(&dir, &["a.hxs", "--svg-alt", bad]);
        assert!(!out.status.success() && out.stdout.is_empty());
        assert_eq!(fs::read_to_string(dir.join("a.svg")).unwrap(), "keep");
    }
    for options in [
        &["--pdf"][..],
        &["--png"],
        &["--terminal"],
        &["-o", "a.pdf"],
        &["-o", "a.txt"],
        &["-o", "a.ansi"],
        &["-o", "a.png"],
    ] {
        let mut args = vec!["a.hxs", "--svg-alt", "Description"];
        args.extend_from_slice(options);
        let out = run(&dir, &args);
        assert!(!out.status.success() && out.stdout.is_empty(), "{args:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("--svg-alt"),
            "{args:?}"
        );
    }
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn raster_scatter_defaults_apply_to_libraries_columns_and_standard_output() {
    let dir = scratch("raster-scatter");
    let series = "scatter(data=@points,x='x',y='y',r=5,fill='accent')";
    let chart =
        "chart([0,0],[140,80],x_axis=options(min=0,max=4),y_axis=options(min=0,max=4))";
    fs::write(dir.join("points.tsv"), "x\ty\n1\t1\n2\t3\n3\t2\n").unwrap();
    fs::write(dir.join("main.hxs"), format!("draw {chart} | {series};")).unwrap();
    fs::write(
        dir.join("figure.hxs"),
        format!("t=>{chart} | {}", series.replace("@points", "@t")),
    )
    .unwrap();
    fs::write(
        dir.join("import.hxs"),
        "import('./figure.hxs') as @f;draw @f(@points);",
    )
    .unwrap();
    let output = |file, scale| {
        let result = run(
            &dir,
            &[
                file,
                "--columns",
                "points.tsv",
                "--raster-scatter",
                scale,
                "--stdout",
            ],
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        String::from_utf8(result.stdout).unwrap()
    };
    let svg = output("main.hxs", "2");
    assert_eq!(svg.matches("<image ").count(), 1);
    assert!(!svg.contains("<circle "));
    assert_eq!(svg, output("import.hxs", "2"));
    assert_ne!(svg, output("main.hxs", "1"));
    fs::write(
        dir.join("explicit.hxs"),
        format!(
            "draw {chart} | {};",
            series.replace("scatter(", "scatter(raster=2,")
        ),
    )
    .unwrap();
    assert_eq!(svg, output("explicit.hxs", "3"));
    let html = run(
        &dir,
        &[
            "main.hxs",
            "--columns",
            "points.tsv",
            "--raster-scatter",
            "2",
            "-H",
            "--stdout",
            "--svg-alt",
            "Three points",
        ],
    );
    assert!(html.status.success());
    let text = String::from_utf8(html.stdout).unwrap();
    assert!(text.contains("<title>main.hxs</title>"));
    assert!(text.contains("aria-label=\"Three points\"") && text.contains("<image "));
    for ext in ["html", "pdf"] {
        let name = format!("figure.{ext}");
        let result = run(
            &dir,
            &[
                "main.hxs",
                "--columns",
                "points.tsv",
                "--raster-scatter",
                "2",
                "-o",
                &name,
                if ext == "pdf" {
                    "--pdf-alt"
                } else {
                    "--svg-alt"
                },
                "Three points",
            ],
        );
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let bytes = fs::read(dir.join(name)).unwrap();
        let doc = String::from_utf8_lossy(&bytes);
        assert!(doc.contains(if ext == "pdf" {
            "/Alt (Three points)"
        } else {
            "aria-label=\"Three points\""
        }));
        assert!(doc.contains(if ext == "pdf" {
            "/Subtype /Image"
        } else {
            "data:image/png;base64,"
        }));
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn raster_scatter_errors_leave_existing_files_alone() {
    let dir = scratch("raster-errors");
    fs::write(dir.join("line.hxs"), GOOD).unwrap();
    fs::write(
        dir.join("points.hxs"),
        "draw chart([0,0],[200,120]) | scatter(x=[0,1],y=[1,0]);",
    )
    .unwrap();
    for (src, dest, scale, reason) in [
        ("line.hxs", "out.svg", "2", "scatter"),
        ("points.hxs", "out.png", "2", "SVG"),
        ("points.hxs", "out.ansi", "2", "SVG"),
        ("points.hxs", "out.svg", "0", "--raster-scatter"),
        ("points.hxs", "out.svg", "0.5", "--raster-scatter"),
        ("points.hxs", "out.svg", "1000000", "64 megapixels"),
    ] {
        let file = dir.join(dest);
        fs::write(&file, "old").unwrap();
        let result = run(&dir, &[src, "--raster-scatter", scale, "-o", dest]);
        assert!(!result.status.success());
        let err = String::from_utf8_lossy(&result.stderr);
        assert!(err.contains(reason), "{err}");
        assert_eq!(fs::read_to_string(file).unwrap(), "old");
    }
    let batch = run(&dir, &["line.hxs", "points.hxs", "--raster-scatter", "2"]);
    assert!(!batch.status.success());
    let err = String::from_utf8(batch.stderr).unwrap();
    assert!(err.contains("line.hxs") && err.contains("scatter"), "{err}");
    assert!(!dir.join("line.svg").exists());
    assert!(
        fs::read_to_string(dir.join("points.svg"))
            .unwrap()
            .contains("<image ")
    );
    fs::remove_dir_all(dir).unwrap();
}
