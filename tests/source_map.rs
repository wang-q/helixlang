use helixlang::{Font, Item, SourceOrigin, Vars, compile, compile_with_source_map, svg};

fn leaf(line: u32, each_copy: Option<usize>) -> SourceOrigin {
    SourceOrigin::leaf(line, each_copy)
}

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
            leaf(3, Some(1)),
            leaf(3, Some(1)),
            leaf(3, Some(2)),
            leaf(3, Some(2)),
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

#[test]
fn top_level_clip_keeps_child_origins() {
    let source = concat!(
        "rect (0, 0) (20, 20) name=window fill=none stroke=none;\n",
        "circle (5, 5) r=2;\n",
        "clip (window);\n",
        "line (0, 0) (10, 10);\n",
        "circle (10, 10) r=1;",
    );
    let plain = compile(source).expect("source should compile");
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(svg::to_svg(&plain), svg::to_svg(mapped.figure()));
    assert_eq!(
        mapped.origins(),
        [
            leaf(1, None),
            leaf(2, None),
            SourceOrigin {
                line: 3,
                each_copy: None,
                children: vec![leaf(4, None), leaf(5, None)],
            },
        ]
    );
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins())
        .expect("map should match the figure");
    assert_eq!(traced.matches("data-hxs-line=").count(), 5);
    assert!(traced.contains("data-hxs-line=\"3\""));
    assert!(traced.contains("data-hxs-line=\"4\""));
    assert!(traced.contains("data-hxs-line=\"5\""));
}

#[test]
fn group_clip_keeps_child_origins_and_shadow_copies() {
    let source = concat!(
        "rect (0, 0) (20, 20) name=window fill=none stroke=none;\n",
        "group clip=window {\n",
        "  line (0, 0) (10, 10);\n",
        "  circle (10, 10) r=1 shadow;\n",
        "}",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(
        mapped.origins(),
        [
            leaf(1, None),
            SourceOrigin {
                line: 2,
                each_copy: None,
                children: vec![leaf(3, None), leaf(4, None), leaf(4, None)],
            },
        ]
    );
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins())
        .expect("map should match the figure");
    assert_eq!(traced.matches("data-hxs-line=\"4\"").count(), 2);
}

#[test]
fn nested_clips_keep_each_level_origins() {
    let source = concat!(
        "rect (0, 0) (20, 20) name=outer fill=none stroke=none;\n",
        "rect (2, 2) (18, 18) name=inner fill=none stroke=none;\n",
        "group clip=outer {\n",
        "  line (0, 0) (5, 5);\n",
        "  group clip=inner {\n",
        "    circle (10, 10) r=1;\n",
        "  }\n",
        "}",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(
        mapped.origins(),
        [
            leaf(1, None),
            leaf(2, None),
            SourceOrigin {
                line: 3,
                each_copy: None,
                children: vec![
                    leaf(4, None),
                    SourceOrigin {
                        line: 5,
                        each_copy: None,
                        children: vec![leaf(6, None)],
                    },
                ],
            },
        ]
    );
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins())
        .expect("map should match the figure");
    assert_eq!(traced.matches("data-hxs-line").count(), 6);
    assert_eq!(traced.matches("<g clip-path=").count(), 2);
}

#[test]
fn clip_children_keep_each_copy_numbers() {
    let source = concat!(
        "rect (0, 0) (20, 20) name=window fill=none stroke=none;\n",
        "clip (window);\n",
        "each $x in (2, 8) {\n",
        "  circle ($x, 5) r=1;\n",
        "}",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");

    assert_eq!(
        mapped.origins(),
        [
            leaf(1, None),
            SourceOrigin {
                line: 2,
                each_copy: None,
                children: vec![leaf(4, Some(1)), leaf(4, Some(2))],
            },
        ]
    );
    let traced = svg::to_svg_with_source_map(mapped.figure(), mapped.origins())
        .expect("map should match the figure");
    assert!(traced.contains("data-hxs-line=\"4\" data-hxs-each-copy=\"1\""));
    assert!(traced.contains("data-hxs-line=\"4\" data-hxs-each-copy=\"2\""));
}

#[test]
fn traced_svg_rejects_a_map_with_missing_clip_children() {
    let source = concat!(
        "rect (0, 0) (20, 20) name=window fill=none stroke=none;\n",
        "clip (window);\n",
        "circle (10, 10) r=1;",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin())
        .expect("source should compile");
    let mut origins = mapped.origins().to_vec();
    let clip = origins
        .iter_mut()
        .find(|origin| matches!(origin, SourceOrigin { children, .. } if !children.is_empty()))
        .expect("one clip origin");
    clip.children.pop();
    assert!(
        matches!(mapped.figure().items.last(), Some(Item::Clip { .. })),
        "the last item should be the clip"
    );
    assert_eq!(
        svg::to_svg_with_source_map(mapped.figure(), &origins),
        Err("source map must match the items inside each clip")
    );
}

#[test]
fn grouped_copies_keep_their_origins_inside_compound_clips() {
    let source = concat!(
        "paths name=p { circle (0,0) r=20; circle (0,0) r=5; };\n",
        "group clip=p { each $y in (5,10) {\n",
        "    line (0,$y) (20,$y);\n",
        "} }\n",
        "circle (10,20) r=2;",
    );
    let mapped = compile_with_source_map(source, &Vars::new(), Font::builtin()).unwrap();
    assert_eq!(
        mapped.origins()[1].children,
        [leaf(3, Some(1)), leaf(3, Some(2))]
    );
    assert_eq!(mapped.origins()[2], leaf(5, None));
}
