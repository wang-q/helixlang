use helixlang::{Font, Vars, compile, compile_with_source_map, svg};

#[test]
fn source_map_tracks_each_copies_and_shadow_items() {
    let source =
        "let radius = 2;\neach $x in (10, 20) {\n  circle ($x, 0) r=$radius shadow;\n}";
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(mapped.figure().items.len(), 4);
    assert_eq!(
        mapped.origins(),
        [
            helixlang::SourceOrigin {
                line: 4,
                each_copy: Some(1),
            },
            helixlang::SourceOrigin {
                line: 4,
                each_copy: Some(1),
            },
            helixlang::SourceOrigin {
                line: 4,
                each_copy: Some(2),
            },
            helixlang::SourceOrigin {
                line: 4,
                each_copy: Some(2),
            },
        ]
    );
}

#[test]
fn source_map_keeps_original_lines_after_consecutive_let_bindings() {
    let source = concat!(
        "// Controls\n",
        "line (0, 0) (4, 0);\n",
        "line (0, 0) (0, 4);\n",
        "\n",
        "let radius = 4;\n",
        "let offset = 2;\n",
        "\n",
        "circle (0, 0) r=$radius;\n",
        "line (0, 0) ($offset, 0);",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(
        mapped
            .origins()
            .iter()
            .map(|origin| origin.line)
            .collect::<Vec<_>>(),
        [2, 3, 8, 9]
    );
}

#[test]
fn source_map_tracks_default_playground_lines() {
    let source = concat!(
        "// Controls\n",
        "layer 0;\n",
        "\n",
        "style axis = stroke=text_secondary width=1 arrow=end;\n",
        "style slice = fill=accent@0.18 stroke=accent width=1.4;\n",
        "\n",
        "line (-132, 0) (132, 0) style=axis;\n",
        "line (0, -118) (0, 118) style=axis;\n",
        "\n",
        "let r = 84;\n",
        "let deg = 42;\n",
        "\n",
        "wedge center=(0,0) inner=0 outer=$r from=0 to=$deg style=slice;\n",
        "circle (0, 0) r=$r stroke=accent width=1.6;\n",
        "\n",
        "math (-64, 46) \"\\sin\\theta\" size=16 color=accent;",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(
        mapped
            .origins()
            .iter()
            .map(|origin| origin.line)
            .collect::<Vec<_>>(),
        [7, 8, 13, 14, 16]
    );
}

#[test]
fn traced_svg_adds_item_origins_without_changing_plain_svg() {
    let source = "circle (0, 0) r=2;\nline (0, 0) (4, 0);";
    let plain = compile(source).expect("source should compile");
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(svg::to_svg(&plain), svg::to_svg(mapped.figure()));
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins())
        .expect("map should match the figure");
    assert_eq!(traced.matches("data-hxs-line=").count(), 2);
    assert!(traced.contains("data-hxs-line=\"1\""));
    assert!(traced.contains("data-hxs-line=\"2\""));
}

#[test]
fn traced_svg_rejects_a_map_with_the_wrong_item_count() {
    let figure = compile("circle (0, 0) r=2;").expect("source should compile");
    assert_eq!(
        svg::to_svg_with_source_map(&figure, &[]),
        Err("source map length must match the figure item count")
    );
}
