//! Repeating a block (`docs/DESIGN.md`).
//!
//! TikZ's `\foreach`: the one place the manual's examples save lines by writing
//! a rule instead of its instances. It belongs where `let` lives — in the pass
//! that runs before the parser — because a loop is a rule about the source, not
//! something the picture has to know.
//!
//! Two things are guarded here. The body is copied with the values pasted in,
//! numbers as written and strings without their quotes. And the line table still
//! points at the file: a copy makes the text longer than the source, so a
//! diagnostic on the next statement would otherwise drift.

use helixlang::{Item, Var, Vars, compile, compile_with};

fn ok(src: &str) -> helixlang::Figure {
    match compile(src) {
        Ok(figure) => figure,
        Err(diags) => panic!(
            "{}",
            diags
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        ),
    }
}

fn err(src: &str) -> String {
    match compile(src) {
        Ok(_) => panic!("这份源码应该报错：{src}"),
        Err(diags) => diags
            .iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn lines(fig: &helixlang::Figure) -> Vec<Vec<helixlang::P>> {
    fig.items
        .iter()
        .filter_map(|i| match i {
            Item::Line { pts, .. } => Some(pts.clone()),
            _ => None,
        })
        .collect()
}

/// Three values, three copies, in the order they were written.
#[test]
fn a_loop_copies_its_body() {
    let fig = ok("each $x in (10, 50, 90) {\n  line ($x, 0) ($x, 20) stroke=text;\n}");
    let drawn = lines(&fig);
    assert_eq!(drawn.len(), 3);
    for (i, pts) in drawn.iter().enumerate() {
        let want = [10.0, 50.0, 90.0][i];
        assert!(
            (pts[0].x - want).abs() < 1e-3,
            "第 {} 条在 x = {want}：{pts:?}",
            i + 1
        );
    }
}

/// A body may be several statements: they all repeat, and they repeat together.
#[test]
fn every_statement_in_the_body_repeats() {
    let fig = ok("each $x in (10, 20) {\n\
           line ($x, 0) ($x, 20) stroke=text;\n\
           circle ($x, 40) r=3 stroke=text;\n\
         }");
    assert_eq!(lines(&fig).len(), 2, "两条线");
    let circles = fig
        .items
        .iter()
        .filter(|i| matches!(i, Item::Circle { .. }))
        .count();
    assert_eq!(circles, 2, "跟着两条线各一个圆");
}

/// Two variables take one value each out of every row, and a string arrives
/// without its quotes — the body wrote `"$t"`, so the run is quoted once.
#[test]
fn a_row_carries_a_number_and_a_word() {
    let fig = ok("each $x, $t in (10, \"-\"), (90, \"+\\frac{1}{2}\") {\n\
           math ($x, 0) \"$t\" size=12;\n\
         }");
    let latex: Vec<&str> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Math { latex, .. } => Some(latex.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(latex, vec!["-", "+\\frac{1}{2}"], "文字原样落进公式");
}

/// The row form may be written with or without a bracket around the list.
#[test]
fn brackets_around_the_list_are_a_list_not_a_row() {
    let fig = ok("each $x in (10, 20, 30) {\n  line ($x, 0) ($x, 5) stroke=text;\n}");
    assert_eq!(lines(&fig).len(), 3, "三个值，不是一组三个");

    let fig =
        ok("each $x, $y in ((10, 20), (30, 40)) {\n  text ($x, $y) \"a\" size=8;\n}");
    let spots: Vec<helixlang::P> = fig
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Text { pos, .. } => Some(*pos),
            _ => None,
        })
        .collect();
    assert_eq!(spots.len(), 2, "两行，两段字");
    assert!(
        (spots[0].x - 10.0).abs() < 1e-3 && (spots[1].y - 40.0).abs() < 1e-3,
        "{spots:?}"
    );
}

/// A copy is longer than the file, so the line table has to be carried through:
/// the statement after the loop is still on the line the author wrote it on.
#[test]
fn the_line_after_a_loop_is_the_line_of_the_file() {
    let source = "layer 0;\neach $x in (10, 20, 30) {\n  line ($x, 0) ($x, 5) stroke=text;\n}\nbogus (1, 2);\n";
    let message = err(source);
    assert!(
        message.starts_with("5:"),
        "`bogus` 在原文第 5 行，报的是：{message}"
    );
}

/// `$k` is not a prefix: a body that mentions `$kk` means the variable `kk`,
/// which nothing bound.
#[test]
fn a_longer_name_is_another_name() {
    let message = err("each $k in (1, 2) {\n  line ($kk, 0) ($kk, 5) stroke=text;\n}");
    assert!(message.contains("kk"), "{message}");
}

/// A hole shorter than the loop variable's name is a different (unbound) name.
/// The rename pass used to cut the tail at the name's byte length, which ran
/// past the end of `$l` and panicked.
#[test]
fn a_shorter_hole_is_not_the_loop_variable() {
    let message = err("each $label in (1, 2) {\n  text (0, 0) $l;\n}");
    assert!(message.contains("variable `l`"), "{message}");
}

/// A row that does not carry one value per variable says so, with both numbers.
#[test]
fn a_row_of_the_wrong_length_says_so() {
    let message =
        err("each $x, $y in (1, 2, 3) {\n  line ($x, 0) ($y, 5) stroke=text;\n}");
    assert!(message.contains("2 variables were listed"), "{message}");
    assert!(
        message.contains("write pairs"),
        "两个变量的列表要成对：{message}"
    );
}

/// The `}` and the next statement can arrive in one piece, because a segment
/// ends at a `;` — the statement after the loop must not be swallowed.
#[test]
fn the_statement_after_the_brace_is_still_read() {
    let fig = ok(
        "each $x in (10) {\n  line ($x, 0) ($x, 5) stroke=text;\n}\nline (0, 0) (5, 5) stroke=text;",
    );
    assert_eq!(lines(&fig).len(), 2, "循环一条，后面还有一条");
}

#[test]
fn grouped_loops_preserve_transform_scope_and_source_lines() {
    let fig = ok(
        "group rotate=90 { // first\n each $x in (10,20) { line ($x,0) ($x,5); } group {each $x in (30,40) {line ($x,0) ($x,5);} } } line (0,0) (5,0);",
    );
    assert_eq!(fig.items.len(), 5);
    for (i, item) in fig.items.iter().take(4).enumerate() {
        let Item::Line { pts, .. } = item else {
            panic!()
        };
        assert!((pts[0].y - (i + 1) as f32 * 10.).abs() < 0.001);
        assert!((pts[1].x + 5.).abs() < 0.001);
    }
    let errors=compile("group { each $x in (1,2) {\n line ($x,0) (0,1) badkey=2;\n } }\nline (0,0) (1,1) badkey=2;").unwrap_err();
    assert_eq!(errors.iter().map(|e| e.line).collect::<Vec<_>>(), [2, 2, 4]);
}

/// A loop with no `in` says what it wants, and so does one with no braces.
#[test]
fn the_shape_of_the_statement_is_checked() {
    let message = err("each $x (10, 20) {\n  line (0, 0) (1, 1) stroke=text;\n}");
    assert!(message.contains("in"), "{message}");
    let message = err("each $x in (10, 20)\n  line (0, 0) (1, 1) stroke=text;");
    assert!(message.contains("{ … }"), "{message}");
}

#[test]
fn a_list_value_can_be_a_defined_variable() {
    let fig =
        ok("let n = 10; each $x in ($n, 2) {\n  line ($x, 0) ($x, 5) stroke=text;\n}");
    let drawn = lines(&fig);
    assert_eq!(drawn.len(), 2);
    assert!((drawn[0][0].x - 10.0).abs() < 1e-3, "{drawn:?}");
    assert!((drawn[1][0].x - 2.0).abs() < 1e-3, "{drawn:?}");

    let missing =
        err("each $x in ($missing, 2) {\n  line ($x, 0) ($x, 5) stroke=text;\n}");
    assert!(
        missing.contains("No value was given for `$` variable `missing`"),
        "{missing}"
    );

    let run = err(
        "let n = 3 for 2; each $x in ($n, 2) {\n  line ($x, 0) ($x, 5) stroke=text;\n}",
    );
    assert!(run.contains("is not a single value"), "{run}");
}

#[test]
fn each_in_strings_and_comments_is_not_a_loop() {
    for src in [
        r#"text (0, 0) "刻度是 each 展开的";"#,
        "// each is only a comment\ntext (0, 0) \"x\";",
    ] {
        let fig = ok(src);
        assert!(
            fig.items
                .iter()
                .any(|item| matches!(item, Item::Text { .. }))
        );
    }
}

#[test]
fn let_definitions_belong_to_each_copy() {
    let fig = ok("each $x in (10), (20) { let y=$( $x + 5 ); circle ($x,$y) r=2; }");
    let centers: Vec<_> = fig
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Circle { center, .. } => Some((center.x, center.y)),
            _ => None,
        })
        .collect();
    assert_eq!(centers, vec![(10.0, 15.0), (20.0, 25.0)]);
    assert!(
        fig.number("y").is_none(),
        "local lets are not page definitions"
    );
    let msg =
        err("each $x in (10) { let y=15; circle ($x,$y) r=2; } circle (0,$y) r=2;");
    assert!(
        msg.contains("No value was given for `$` variable `y`"),
        "{msg}"
    );
}

#[test]
fn a_local_let_cannot_shadow_a_caller_variable() {
    let mut vars = Vars::new();
    vars.insert("y".to_string(), Var::Num(2.0));
    let diagnostics =
        compile_with("each $x in (10) { let y=15; circle ($x,$y) r=2; }", &vars)
            .unwrap_err();
    assert!(
        diagnostics[0]
            .msg
            .contains("`y` was already defined earlier"),
        "{diagnostics:?}"
    );
}

#[test]
fn errors_in_each_copies_keep_source_lines_and_expansion_order() {
    let source = "each $x in (1, 2) {\n\
                     circle ($missing_a,0) r=1;\n\
                     circle ($missing_b,0) r=1;\n\
                   }\n\
                   let later = $missing_tail;";
    let diagnostics = helixlang::compile(source).expect_err("循环体与后续语句都有错");
    let lines: Vec<_> = diagnostics.iter().map(|diag| diag.line).collect();
    assert_eq!(lines, [2, 3, 2, 3, 5], "{diagnostics:?}");
    assert!(diagnostics[0].msg.contains("missing_a"));
    assert!(diagnostics[1].msg.contains("missing_b"));
    assert!(diagnostics[4].msg.contains("missing_tail"));
}

#[test]
fn commas_and_braces_in_each_list_comments_do_not_change_the_values() {
    let source = "each $x in (1, // } and , are comment text\n2) {\n  line ($x,0) ($x,5) stroke=text;\n}";
    let figure = ok(source);
    assert_eq!(lines(&figure).len(), 2);

    let source = "each $x in (\"a, } // literal\", \"b; { literal\") {\n\
                     text (0,0) \"$x\";\n\
                   }";
    let figure = ok(source);
    let values: Vec<_> = figure
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(values, ["a, } // literal", "b; { literal"]);
}

#[test]
fn each_header_diagnostics_point_at_the_keyword_or_bad_value_group() {
    let header = "\n  each $x (1,2) {\n  line (0,0) (1,1) stroke=text;\n}";
    let diagnostics = helixlang::compile(header).unwrap_err();
    assert_eq!((diagnostics[0].line, diagnostics[0].col), (2, 3));

    let groups = "  each $x,$y in (1,2), // 注释逗号 , 和括号 }\n        (3) {\n  text (0,0) \"$x $y\";\n}";
    let diagnostics = helixlang::compile(groups).unwrap_err();
    assert_eq!((diagnostics[0].line, diagnostics[0].col), (2, 9));
    assert!(diagnostics[0].msg.contains("This group has 1 values"));
}

#[test]
fn a_tail_after_the_closing_brace_keeps_its_original_line_and_column() {
    for source in [
        "each $x in (1) { line ($x,0) ($x,1) stroke=text; } let bad = $missing;"
            .to_string(),
        "each $x in (1) { line ($x,0) ($x,1) stroke=text; }\n    let bad = $missing;"
            .to_string(),
        "each $x in (1) { line ($x,0) ($x,1) stroke=text; }\r\n    let bad = $missing;"
            .to_string(),
    ] {
        let diagnostics = helixlang::compile(&source).unwrap_err();
        let diagnostic = diagnostics.last().unwrap();
        let before = &source[..source.find("$missing").unwrap()];
        let expected_line = before.matches('\n').count() as u32 + 1;
        let expected_col =
            before.rsplit('\n').next().unwrap().chars().count() as u32 + 1;
        assert_eq!(
            (diagnostic.line, diagnostic.col),
            (expected_line, expected_col),
            "{source:?}: {diagnostic}"
        );
    }
}

#[test]
fn parser_columns_after_long_loop_values_map_back_to_the_reference() {
    for value in ["a", "longer Unicode 中文"] {
        let source =
            format!("each $x in (\"{value}\") {{\n  text (0,0) \"$x\" size=;\n}}");
        let diagnostics = helixlang::compile(&source).unwrap_err();
        let diagnostic = diagnostics.first().unwrap();
        let line = source.lines().nth(1).unwrap();
        let expected = line.find(';').unwrap() as u32 + 1;
        assert_eq!(
            (diagnostic.line, diagnostic.col),
            (2, expected),
            "{source}: {diagnostic}"
        );
        assert!(
            diagnostic.msg.contains("Invalid syntax here"),
            "{diagnostic}"
        );
    }
}

#[test]
fn expansion_diagnostics_after_long_loop_values_map_to_original_columns() {
    let source =
        "each $x in (\"longer Unicode 中文\") {\n  text (0,0) \"$x\" size=$missing;\n}";
    let diagnostics = helixlang::compile(source).unwrap_err();
    let diagnostic = diagnostics.first().unwrap();
    let line = source.lines().nth(1).unwrap();
    let expected = line.find("$missing").unwrap() as u32 + 1;
    assert_eq!(
        (diagnostic.line, diagnostic.col),
        (2, expected),
        "{diagnostic}"
    );
}

#[test]
fn lines_after_multiline_loop_values_map_to_the_original_source() {
    let source = "each $x in (\"first\nsecond\") {\n  text (0,0) \"$x\";\n  text (0,0) \"later\" size=;\n}";
    let diagnostics = helixlang::compile(source).unwrap_err();
    let diagnostic = diagnostics.first().unwrap();
    let original = source.lines().nth(3).unwrap();
    assert_eq!(diagnostic.line, 4, "{diagnostic}");
    assert_eq!(
        diagnostic.col,
        original.find(';').unwrap() as u32 + 1,
        "{diagnostic}"
    );
}

#[test]
fn multiline_loop_values_keep_source_lines_even_when_their_width_matches() {
    let source =
        "each $x in (\"\na\") {\n  text (0,0) \"$x\";\n  text (0,0) \"later\" size=;\n}";
    let diagnostics = helixlang::compile(source).unwrap_err();
    let diagnostic = diagnostics.first().unwrap();
    let original = source.lines().nth(3).unwrap();
    assert_eq!(diagnostic.line, 4, "{diagnostic}");
    assert_eq!(
        diagnostic.col,
        original.find(';').unwrap() as u32 + 1,
        "{diagnostic}"
    );
}

#[test]
fn nested_each_is_not_expanded_and_reports_the_inner_variable() {
    let source = "each $a in (1) {\n  each $b in (2) {\n    line ($a,$b) (1,1) stroke=text;\n  }\n}";
    let diagnostics = helixlang::compile(source).unwrap_err();
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic
            .msg
            .contains("No value was given for `$` variable `b`")),
        "{diagnostics:?}"
    );
}
