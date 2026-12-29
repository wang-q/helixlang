//! Array iteration, lexical scope and original source positions.

use helixlang_engine::{Item, Var, Vars, compile, compile_with};

fn ok(src: &str) -> helixlang_engine::Figure {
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

fn lines(fig: &helixlang_engine::Figure) -> Vec<Vec<helixlang_engine::P>> {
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
    let fig = ok(
        "each [10, 50, 90] as @x {\n  draw line([@x, 0],[@x, 20], stroke='text');\n}",
    );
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
    let fig = ok("each [10, 20] as @x {
 draw line([@x, 0],[@x, 20], stroke='text');
 draw circle([@x, 40],3, stroke='text');
 }");
    assert_eq!(lines(&fig).len(), 2, "两条线");
    let circles = fig
        .items
        .iter()
        .filter(|i| matches!(i, Item::Circle { .. }))
        .count();
    assert_eq!(circles, 2, "跟着两条线各一个圆");
}

/// Destructuring preserves string values, including TeX commands.
#[test]
fn a_row_carries_a_number_and_a_word() {
    let fig = ok("each [[10,\"-\"],[90,\"+\\frac{1}{2}\"]] as [@x,@t] {
 draw math([@x, 0],@t, size=12);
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

/// An array of rows can be destructured item by item.
#[test]
fn brackets_around_the_list_are_a_list_not_a_row() {
    let fig =
        ok("each [10, 20, 30] as @x {\n  draw line([@x, 0],[@x, 5], stroke='text');\n}");
    assert_eq!(lines(&fig).len(), 3, "三个值，不是一组三个");

    let fig = ok(
        "each [[10,20],[30,40]] as [@x,@y] {\n  draw text([@x, @y],\"a\", size=8);\n}",
    );
    let spots: Vec<helixlang_engine::P> = fig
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
    let source = "layer 0;\neach [10, 20, 30] as @x {\n  draw line([@x, 0],[@x, 5], stroke='text');\n}\nbogus [1, 2];\n";
    let message = err(source);
    assert!(
        message.starts_with("5:"),
        "`bogus` 在原文第 5 行，报的是：{message}"
    );
}

/// `@k` is not a prefix: a body that mentions `@kk` means the variable `kk`,
/// which nothing bound.
#[test]
fn a_longer_name_is_another_name() {
    let message =
        err("each [1, 2] as @k {\n  draw line([@kk, 0],[@kk, 5], stroke='text');\n}");
    assert!(message.contains("kk"), "{message}");
}

/// Prefixes of a binding remain unbound.
#[test]
fn a_shorter_hole_is_not_the_loop_variable() {
    let message = err("each [1, 2] as @label {\n  draw text([0, 0],@l);\n}");
    assert!(message.contains("@l"), "{message}");
}

/// A row that does not carry one value per variable says so, with both numbers.
#[test]
fn a_row_of_the_wrong_length_says_so() {
    let message = err(
        "each [[1,2,3]] as [@x,@y] {\n  draw line([@x, 0],[@y, 5], stroke='text');\n}",
    );
    assert!(message.contains("exactly 2 elements"), "{message}");
    assert!(
        message.contains("item 1"),
        "两个变量的列表要成对：{message}"
    );
}

/// The `}` and the next statement can arrive in one piece, because a segment
/// ends at a `;` — the statement after the loop must not be swallowed.
#[test]
fn the_statement_after_the_brace_is_still_read() {
    let fig = ok(
        "each [10] as @x {\n  draw line([@x, 0],[@x, 5], stroke='text');\n}\ndraw line([0, 0],[5, 5], stroke='text');",
    );
    assert_eq!(lines(&fig).len(), 2, "循环一条，后面还有一条");
}

#[test]
fn grouped_loops_preserve_transform_scope_and_source_lines() {
    let fig = ok(
        "draw group(rotate=90) { // first\n each [10,20] as @x { draw line([@x,0],[@x,5]); } draw group() {each [30,40] as @x {draw line([@x,0],[@x,5]);} } } draw line([0,0],[5,0]);",
    );
    assert_eq!(fig.items.len(), 5);
    for (i, item) in fig.items.iter().take(4).enumerate() {
        let Item::Line { pts, .. } = item else {
            panic!()
        };
        assert!((pts[0].y - (i + 1) as f32 * 10.).abs() < 0.001);
        assert!((pts[1].x + 5.).abs() < 0.001);
    }
    let errors=compile("draw group() { each [1,2] as @x {\n draw line([@x,0],[0,1]) | badkey(2);\n } }\ndraw line([0,0],[1,1]) | badkey(2);").unwrap_err();
    assert_eq!(errors.iter().map(|e| e.line).collect::<Vec<_>>(), [2, 2, 4]);
}

/// A loop with no `as` says what it wants, and so does one with no braces.
#[test]
fn the_shape_of_the_statement_is_checked() {
    let message = err("each @x (10, 20) {\n  draw line([0,0],[1,1], stroke='text');\n}");
    assert!(message.contains("as @item"), "{message}");
    let message = err("each [10,20] as @x\n  draw line([0,0],[1,1], stroke='text');");
    assert!(message.contains("{ ... }"), "{message}");
}

#[test]
fn a_list_value_can_be_a_defined_variable() {
    let fig = ok(
        "10 as @n; each [@n, 2] as @x {\n  draw line([@x, 0],[@x, 5], stroke='text');\n}",
    );
    let drawn = lines(&fig);
    assert_eq!(drawn.len(), 2);
    assert!((drawn[0][0].x - 10.0).abs() < 1e-3, "{drawn:?}");
    assert!((drawn[1][0].x - 2.0).abs() < 1e-3, "{drawn:?}");

    let missing = err(
        "each [@missing, 2] as @x {\n  draw line([@x, 0],[@x, 5], stroke='text');\n}",
    );
    assert!(missing.contains("@missing"), "{missing}");

    let run = err(
        "[3,3] as @n; each [@n, 2] as @x {\n  draw line([@x, 0],[@x, 5], stroke='text');\n}",
    );
    assert!(run.contains("Point 2: Expected a point"), "{run}");
}

#[test]
fn each_in_strings_and_comments_is_not_a_loop() {
    for src in [
        r#"draw text([0, 0],"刻度是 each 展开的");"#,
        "// each is only a comment\ndraw text([0, 0],\"x\");",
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
fn bindings_belong_to_each_copy() {
    let fig = ok("each [10,20] as @x { @x + 5 as @y; draw circle([@x,@y],2); }");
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
    let msg = err(
        "each [10] as @x { 15 as @y; draw circle([@x,@y],2); } draw circle([0,@y],2);",
    );
    assert!(msg.contains("@y"), "{msg}");
}

#[test]
fn a_local_binding_shadows_an_input_for_one_iteration() {
    let vars = Vars::from([("y".into(), Var::Num(2.))]);
    let fig = compile_with(
        "each [10] as @x { 15 as @y; draw circle([@x,@y],2); } draw circle([0,@y],2);",
        &vars,
    )
    .unwrap();
    assert!(
        matches!(&fig.items[..], [Item::Circle{center:a,..},Item::Circle{center:b,..}] if a.y==15. && b.y==2.)
    );
    assert_eq!(fig.number("y"), None);
}

#[test]
fn errors_in_each_copies_keep_source_lines_and_expansion_order() {
    let source = "each [1, 2] as @x {
 draw circle([@missing_a,0],1);
 draw circle([@missing_b,0],1);
 }
 draw circle([@missing_tail,0],1);";
    let diagnostics =
        helixlang_engine::compile(source).expect_err("循环体与后续语句都有错");
    let lines: Vec<_> = diagnostics.iter().map(|diag| diag.line).collect();
    assert_eq!(lines, [2, 3, 2, 3, 5], "{diagnostics:?}");
    assert!(diagnostics[0].msg.contains("missing_a"));
    assert!(diagnostics[1].msg.contains("missing_b"));
    assert!(diagnostics[4].msg.contains("missing_tail"));
}

#[test]
fn commas_and_braces_in_each_list_comments_do_not_change_the_values() {
    let source = "each [1, // } and , are comment text\n2] as @x {\n  draw line([@x,0],[@x,5], stroke='text');\n}";
    let figure = ok(source);
    assert_eq!(lines(&figure).len(), 2);

    let source = "each [\"a, } // literal\", \"b; { literal\"] as @x {
 draw text([0,0],@x);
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
    let header = "\n  each @x (1,2) {\n  draw line([0,0],[1,1], stroke='text');\n}";
    let diagnostics = helixlang_engine::compile(header).unwrap_err();
    assert_eq!((diagnostics[0].line, diagnostics[0].col), (2, 3));

    let groups = "  each [[1,2], // comma , and brace }\n        [3]] as [@x,@y] {\n  draw text([@x,0],@y);\n}";
    let diagnostics = helixlang_engine::compile(groups).unwrap_err();
    let col = groups.lines().nth(1).unwrap().find("[@x").unwrap() as u32 + 1;
    assert_eq!((diagnostics[0].line, diagnostics[0].col), (2, col));
    assert!(diagnostics[0].msg.contains("item 2"));
}

#[test]
fn a_tail_after_the_closing_brace_keeps_its_original_line_and_column() {
    for source in [
        "each [1] as @x { draw line([@x,0],[@x,1], stroke='text'); } @missing as @bad;"
            .to_string(),
        "each [1] as @x { draw line([@x,0],[@x,1], stroke='text'); }\n    @missing as @bad;"
            .to_string(),
        "each [1] as @x { draw line([@x,0],[@x,1], stroke='text'); }\r\n    @missing as @bad;"
            .to_string(),
    ] {
        let diagnostics = helixlang_engine::compile(&source).unwrap_err();
        let diagnostic = diagnostics.last().unwrap();
        let before = &source[..source.find("@missing").unwrap()];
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
        let source = format!(
            "each [\"{value}\"] as @x {{\n  draw text([0,0],@x, size=true);\n}}"
        );
        let diagnostics = helixlang_engine::compile(&source).unwrap_err();
        let diagnostic = diagnostics.first().unwrap();
        let line = source.lines().nth(1).unwrap();
        let expected = line.find("size").unwrap() as u32 + 1;
        assert_eq!(
            (diagnostic.line, diagnostic.col),
            (2, expected),
            "{source}: {diagnostic}"
        );
        assert!(diagnostic.msg.contains("number"), "{diagnostic}");
    }
}

#[test]
fn expansion_diagnostics_after_long_loop_values_map_to_original_columns() {
    let source = "each [\"longer Unicode 中文\"] as @x {\n  draw text([0,0],@x, size=@missing);\n}";
    let diagnostics = helixlang_engine::compile(source).unwrap_err();
    let diagnostic = diagnostics.first().unwrap();
    let line = source.lines().nth(1).unwrap();
    let expected = line.find("@missing").unwrap() as u32 + 1;
    assert_eq!(
        (diagnostic.line, diagnostic.col),
        (2, expected),
        "{diagnostic}"
    );
}

#[test]
fn lines_after_multiline_loop_values_map_to_the_original_source() {
    let source = "each [\"first\nsecond\"] as @x {\n  draw text([0,0],@x);\n  draw text([0,0],\"later\", size=true);\n}";
    let diagnostics = helixlang_engine::compile(source).unwrap_err();
    let diagnostic = diagnostics.first().unwrap();
    let original = source.lines().nth(3).unwrap();
    assert_eq!(diagnostic.line, 4, "{diagnostic}");
    assert_eq!(
        diagnostic.col,
        original.find("size").unwrap() as u32 + 1,
        "{diagnostic}"
    );
}

#[test]
fn multiline_loop_values_keep_source_lines_even_when_their_width_matches() {
    let source = "each [\"\na\"] as @x {\n  draw text([0,0],@x);\n  draw text([0,0],\"later\", size=true);\n}";
    let diagnostics = helixlang_engine::compile(source).unwrap_err();
    let diagnostic = diagnostics.first().unwrap();
    let original = source.lines().nth(3).unwrap();
    assert_eq!(diagnostic.line, 4, "{diagnostic}");
    assert_eq!(
        diagnostic.col,
        original.find("size").unwrap() as u32 + 1,
        "{diagnostic}"
    );
}

#[test]
fn nested_each_keeps_the_inner_binding_local() {
    let source = "each [1] as @a { each [2] as @b { draw line([@a,@b],[1,1]); } }";
    assert_eq!(lines(&ok(source))[0][0], helixlang_engine::P::new(1., 2.));
    let diagnostics =
        compile(&format!("{source} draw line([@b,0],[0,0]);")).unwrap_err();
    assert!(diagnostics[0].msg.contains("@b"));
}
